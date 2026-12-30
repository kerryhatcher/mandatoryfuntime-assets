use crate::Source;
use anyhow::{Context, Result, ensure};
use three_d::{
    AxisAlignedBoundingBox as Bounds, CpuGeometry, CpuModel, Mat4, SquareMatrix, Vec3, vec3,
};
use three_d_asset::{Node, Scene};

pub struct Item {
    pub shader_inputs: Vec<Option<crate::surfaces::Inputs>>,
    pub label: String,
    pub cpu: CpuModel,
    pub surfaces: Vec<Surface>,
    pub bounds: Bounds,
    pub shift: Vec3,
    pub count: usize,
    pub triangles: Vec<[Vec3; 3]>,
}

fn find(nodes: &[Node], name: &str) -> Option<Node> {
    for node in nodes {
        if node.name == name {
            return Some(node.clone());
        }
        if let Some(mut child) = find(&node.children, name) {
            child.transformation = node.transformation * child.transformation;
            return Some(child);
        }
    }
    None
}

// glTF primitives are anonymous children of the named scene nodes. Preserve
// the owning node in the same traversal order as Scene -> CpuModel.
#[derive(Clone, Default)]
pub struct Surface {
    pub name: String,
    pub water: bool,
    pub ground: bool,
    pub exterior: bool,
}

fn surfaces(nodes: &[Node], parent: &Surface, shells: &[String], output: &mut Vec<Surface>) {
    for node in nodes {
        if node.geometry.is_some() {
            output.push(parent.clone());
            continue;
        }
        let surface = Surface {
            name: node.name.clone(),
            exterior: parent.exterior || shells.contains(&node.name),
            water: parent.water || node.name.strip_suffix(".water").is_some(),
            ground: parent.ground
                || node.name == "terrain"
                || node.name.ends_with("-terrain")
                || node.name.ends_with("-paths")
                || node.name.ends_with("-stairs")
                || matches!(
                    node.name.as_str(),
                    "brick-steps" | "pool-crossing" | "brick-bridge" | "bridge-01"
                ),
        };
        surfaces(&node.children, &surface, shells, output);
    }
}

// glTF COLOR_0 is linear. The loader hands those bytes to a renderer expecting sRGB.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn srgb(byte: u8) -> u8 {
    let v = f32::from(byte) / 255.;
    let encoded = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1. / 2.4) - 0.055
    };
    (encoded * 255.).round() as u8
}

fn append_interiors(
    file: &Source,
    cpu: &mut CpuModel,
    roles: &mut Vec<Surface>,
    shader_inputs: &mut Vec<Option<crate::surfaces::Inputs>>,
) -> Result<()> {
    for layer in &file.layers {
        let bytes = std::fs::read(&layer.path)
            .with_context(|| format!("opening {}", layer.path.display()))?;
        let extra: Scene = three_d_asset::io::deserialize("interior.glb", bytes)?;
        let extra: CpuModel = extra.into();
        let [x, y, z] = layer.link.translation_m;
        for mut part in extra.geometries {
            part.transformation = Mat4::from_translation(vec3(x, y, z)) * part.transformation;
            if let Some(index) = &mut part.material_index {
                *index += cpu.materials.len();
            }
            roles.push(Surface {
                name: layer.link.asset.clone(),
                ..Surface::default()
            });
            shader_inputs.push(None);
            cpu.geometries.push(part);
        }
        cpu.materials.extend(extra.materials);
    }
    Ok(())
}

// Only resolve sibling digest names. An imported GLB cannot request arbitrary
// paths or URLs. The catalog client verifies image hashes before returning.
fn decode(path: &std::path::Path, bytes: Vec<u8>) -> Result<Scene> {
    let mut assets = three_d_asset::io::RawAssets::new();
    let glb = gltf::binary::Glb::from_slice(&bytes)?;
    let header: serde_json::Value = serde_json::from_slice(&glb.json)?;
    if let Some(images) = header["images"].as_array() {
        for image in images {
            let Some(uri) = image["uri"].as_str() else {
                continue;
            };
            if uri.starts_with("data:") {
                continue;
            }
            ensure!(
                uri.split_once('.')
                    .is_some_and(|(hash, ext)| hash.len() == 64
                        && hash.bytes().all(|b| b.is_ascii_hexdigit())
                        && matches!(ext, "jpg" | "png")),
                "unsupported texture URI {uri}"
            );
            let texture = path.with_file_name(uri);
            assets.insert(
                uri,
                std::fs::read(&texture)
                    .with_context(|| format!("opening {}", texture.display()))?,
            );
        }
    }
    assets.insert("asset.glb", bytes);
    Ok(assets.deserialize("asset.glb")?)
}

struct Assembly {
    cpu: CpuModel,
    roles: Vec<Surface>,
    inputs: Vec<Option<crate::surfaces::Inputs>>,
}

impl Assembly {
    fn append(
        &mut self,
        path: &std::path::Path,
        node: Option<&str>,
        placed: Option<&crate::groups::Placed>,
        root: &Surface,
        shells: &[String],
    ) -> Result<()> {
        let bytes = std::fs::read(path).with_context(|| format!("opening {}", path.display()))?;
        ensure!(bytes.starts_with(b"glTF"), "expected a binary GLB");
        let batches = crate::surfaces::read(&bytes)?;
        let mut scene = decode(path, bytes)?;
        if let Some(name) = node.filter(|name| placed.is_none_or(|part| part.name != *name)) {
            scene.children =
                vec![find(&scene.children, name).with_context(|| format!("no node named {name}"))?];
        }
        let mut inputs = crate::surfaces::ordered(&scene.children, batches);
        let mut roles = Vec::new();
        surfaces(&scene.children, root, shells, &mut roles);
        let model: CpuModel = scene.into();
        if inputs.is_empty() {
            inputs.resize_with(roles.len(), || None);
        }
        ensure!(
            roles.len() == model.geometries.len() && inputs.len() == roles.len(),
            "primitive metadata mismatch in {}",
            path.display()
        );
        // A recipe has the same PBR fallback across all members in this pack.
        // Keep one copy of its decoded textures and upload it only once.
        let shared = placed.is_some() && inputs.iter().any(Option::is_some);
        let mut material_indices = Vec::new();
        for material in model.materials {
            let known = shared && crate::surfaces::has_recipe(&material.name);
            let existing = self
                .cpu
                .materials
                .iter()
                .position(|m| known && m.name == material.name);
            material_indices.push(existing.unwrap_or_else(|| {
                self.cpu.materials.push(material);
                self.cpu.materials.len() - 1
            }));
        }
        for (mut part, mut role) in model.geometries.into_iter().zip(roles) {
            if let Some(placed) = placed {
                part.transformation = placed.matrix * part.transformation;
                if !role.water {
                    role.name.clone_from(&placed.name);
                    role.exterior = shells.contains(&role.name);
                    role.ground |= role.name == "terrain"
                        || role.name.ends_with("-terrain")
                        || role.name.ends_with("-paths");
                }
            }
            if let Some(index) = &mut part.material_index {
                *index = *material_indices
                    .get(*index)
                    .context("invalid material index")?;
            }
            self.cpu.geometries.push(part);
            self.roles.push(role);
        }
        self.inputs.extend(inputs);
        Ok(())
    }
}

fn read(file: &Source, node: Option<&str>) -> Result<Item> {
    let (exterior, shells) = crate::interiors::shells(file);
    let root = Surface {
        exterior,
        ..Surface::default()
    };
    let mut assembly = Assembly {
        cpu: CpuModel {
            name: file.label.clone(),
            geometries: vec![],
            materials: vec![],
        },
        roles: vec![],
        inputs: vec![],
    };
    if file.layout.parts.is_empty() {
        assembly.append(&file.path, node, None, &root, &shells)?;
    } else {
        for placed in &file.layout.parts {
            assembly.append(&placed.path, node, Some(placed), &root, &shells)?;
        }
    }
    let Assembly {
        mut cpu,
        mut roles,
        inputs: mut shader_inputs,
    } = assembly;
    let parcel = node.is_none() && roles.iter().any(|role| role.name == "terrain");
    let mut count = 0;
    append_interiors(file, &mut cpu, &mut roles, &mut shader_inputs)?;
    let mut bounds = Bounds::EMPTY;
    let mut triangles = Vec::new();
    ensure!(
        roles.len() == cpu.geometries.len(),
        "missing primitive metadata"
    );
    ensure!(
        shader_inputs.len() == roles.len(),
        "surface stream count mismatch"
    );
    for (part, role) in cpu.geometries.iter_mut().zip(&roles) {
        let CpuGeometry::Triangles(mesh) = &mut part.geometry else {
            continue;
        };
        mesh.validate()?;
        if let Some(colors) = &mut mesh.colors {
            for color in colors {
                color.r = srgb(color.r);
                color.g = srgb(color.g);
                color.b = srgb(color.b);
            }
        }
        mesh.transform(part.transformation)?;
        part.transformation = Mat4::identity();
        part.animations.clear();
        let points = mesh.positions.to_f32();
        ensure!(
            points
                .iter()
                .all(|v| v.x.is_finite() && v.y.is_finite() && v.z.is_finite()),
            "invalid positions"
        );
        if mesh.normals.is_none() {
            mesh.compute_normals();
        }
        if mesh.uvs.is_some()
            && mesh.tangents.is_none()
            && part
                .material_index
                .and_then(|i| cpu.materials.get(i))
                .is_some_and(|m| m.normal_texture.is_some())
        {
            mesh.compute_tangents();
        }
        bounds.expand(&points);
        mesh.for_each_triangle(|a, b, c| {
            count += 1;
            if !role.water && (!parcel || role.ground) {
                triangles.push([points[a], points[b], points[c]]);
            }
        });
    }
    // A water-only selection is visible even though it has no collision floor.
    ensure!(count > 0, "model contains no triangle meshes");
    Ok(Item {
        shader_inputs,
        label: node.unwrap_or(&file.label).to_owned(),
        cpu,
        surfaces: roles,
        bounds,
        triangles,
        count,
        shift: vec3(0., 0., 0.),
    })
}

pub fn load(files: &[Source], node: Option<&str>) -> Result<Vec<Item>> {
    let mut items = Vec::new();
    let mut edge = 0.;
    for file in files {
        let mut item =
            read(file, node).with_context(|| format!("loading {}", file.path.display()))?;
        let b = item.bounds;
        // Translate whole models only. Keep relative node transforms and true metre scale.
        let shift = vec3(edge - b.min().x, -b.min().y, -b.center().z);
        item.shift = shift;
        for part in &mut item.cpu.geometries {
            part.transformation = Mat4::from_translation(shift);
        }
        for p in item.triangles.iter_mut().flatten() {
            *p += shift;
        }
        item.bounds = Bounds::new_with_positions(&[b.min() + shift, b.max() + shift]);
        edge = item.bounds.max().x + 1.;
        items.push(item);
    }
    ensure!(!items.is_empty(), "no assets selected");
    Ok(items)
}

impl Item {
    pub fn floor(&self, x: f32, z: f32) -> f32 {
        let (min, max) = (self.bounds.min(), self.bounds.max());
        if x < min.x || x > max.x || z < min.z || z > max.z {
            return 0.;
        }
        let mut floor = 0_f32;
        for &[a, b, c] in &self.triangles {
            if x < a.x.min(b.x).min(c.x)
                || x > a.x.max(b.x).max(c.x)
                || z < a.z.min(b.z).min(c.z)
                || z > a.z.max(b.z).max(c.z)
            {
                continue;
            }
            let (u, v) = (b - a, c - a);
            let det = u.x * v.z - u.z * v.x;
            if det.abs() < 1e-9 {
                continue;
            }
            let alpha = ((x - a.x) * v.z - (z - a.z) * v.x) / det;
            let beta = ((z - a.z) * u.x - (x - a.x) * u.z) / det;
            if alpha >= -1e-5 && beta >= -1e-5 && alpha + beta <= 1.00001 {
                floor = floor.max(a.y + alpha * u.y + beta * v.y);
            }
        }
        floor
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn height_uses_triangle_and_ignores_empty_space() {
        let triangle = [vec3(0., 0., 0.), vec3(1., 2., 0.), vec3(0., 1., 1.)];
        let item = Item {
            shader_inputs: vec![],
            label: "ramp".into(),
            bounds: Bounds::new_with_positions(&triangle),
            count: 1,
            shift: vec3(0., 0., 0.),
            triangles: vec![triangle],
            surfaces: vec![],
            cpu: CpuModel {
                name: String::new(),
                materials: vec![],
                geometries: vec![],
            },
        };
        assert!((item.floor(0.25, 0.25) - 0.75).abs() < 0.0001);
        assert!(item.floor(0.8, 0.8).abs() < 0.0001);
    }
}
