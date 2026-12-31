//! The standard material remains the fallback. Only the bundled shader is executed.
use anyhow::{Context as _, Result, ensure};
use gltf::{
    Semantic,
    accessor::{DataType, Dimensions, Iter},
};
use std::{collections::HashMap, sync::LazyLock};
use three_d::{
    Context, CpuTexture, Geometry, Mesh, Program, RenderStates, Texture2DRef, Vec3, Vec4,
    VertexBuffer, Viewer, vec4,
};
use three_d_asset::Node;

#[derive(serde::Deserialize)]
struct Recipe {
    form: [f32; 4],
    substrate: [f32; 4],
    solid_srgb: [u8; 3],
    over: String,
    under: String,
}

impl Recipe {
    fn is_water(&self) -> bool {
        matches!(self.form[2], 3.0 | 4.0)
    }
}

static RECIPES: LazyLock<HashMap<String, Recipe>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../surfaces/recipes.json")).expect("bundled recipes")
});

pub struct Inputs {
    recipe: &'static Recipe,
    place: Vec<Vec3>,
    tint: Vec<Vec4>,
}

type Batches = HashMap<String, Vec<Option<Inputs>>>;

pub fn has_recipe(name: &str) -> bool {
    RECIPES.contains_key(name.strip_suffix(".solid").unwrap_or(name))
}

// three-d-asset reads standard attributes only. Pair the custom streams with
// each named mesh before the scene loader flattens the node transforms.
pub fn read(bytes: &[u8]) -> Result<Batches> {
    let mut result = Batches::new();
    if !bytes[..bytes.len().min(256)]
        .windows(15)
        .any(|s| s == b"mft-surfaces/1\"")
    {
        return Ok(result);
    }
    let glb = gltf::Gltf::from_slice(bytes)?;
    let bin = glb.blob.as_deref().context("missing surface buffers")?;
    for node in glb.nodes() {
        let Some(mesh) = node.mesh() else { continue };
        let mut inputs = vec![];
        for prim in mesh.primitives() {
            let Some(tint) = prim.get(&Semantic::Extras("MFT_TINT".into())) else {
                inputs.push(None);
                continue;
            };
            let place = prim
                .get(&Semantic::Extras("MFT_POSITION".into()))
                .context("missing game coordinates")?;
            let name = prim.material().name().context("missing recipe")?;
            let Some(recipe) = RECIPES.get(name.strip_suffix(".solid").unwrap_or(name)) else {
                inputs.push(None);
                continue;
            };
            let count = prim
                .get(&Semantic::Positions)
                .context("missing positions")?
                .count();
            for (attr, dims) in [(&place, Dimensions::Vec3), (&tint, Dimensions::Vec4)] {
                ensure!(
                    attr.data_type() == DataType::F32
                        && attr.dimensions() == dims
                        && attr.count() == count
                        && count > 0
                        && attr.sparse().is_none(),
                    "invalid MFT attributes"
                );
            }
            let place = Iter::<[f32; 3]>::new(place, |_| Some(bin))
                .context("bad game coordinates")?
                .map(Into::into)
                .collect();
            let tint = Iter::<[f32; 4]>::new(tint, |_| Some(bin))
                .context("bad paint")?
                .map(Into::into)
                .collect();
            inputs.push(Some(Inputs {
                recipe,
                place,
                tint,
            }));
        }
        result.insert(node.name().context("unnamed surface")?.to_owned(), inputs);
    }
    Ok(result)
}

pub fn ordered(nodes: &[Node], mut batches: Batches) -> Vec<Option<Inputs>> {
    fn visit(node: &Node, map: &mut Batches, ordered: &mut Vec<Option<Inputs>>) {
        if let Some(parts) = map.remove(&node.name) {
            ordered.extend(parts);
        }
        for child in &node.children {
            visit(child, map, ordered);
        }
    }
    let mut output = vec![];
    for node in nodes {
        visit(node, &mut batches, &mut output);
    }
    output
}

fn jpeg(name: &str, relief: bool) -> &'static [u8] {
    macro_rules! jpg {
        ($($id:literal),*)=>{ match name { $(
            $id=>if relief{include_bytes!(concat!("../../../surfaces/",$id,"-relief.jpg"))}else{include_bytes!(concat!("../../../surfaces/",$id,".jpg"))},
        )* _=>unreachable!("unknown bundled picture")}}
    }
    jpg!(
        "rock", "rubble", "concrete", "grass", "litter", "paving", "walk", "bark", "leaves",
        "granite"
    )
}

pub struct Buffers {
    recipe: &'static Recipe,
    place: VertexBuffer<Vec3>,
    tint: VertexBuffer<Vec4>,
}

impl Inputs {
    pub fn upload(&self, gl: &Context) -> Buffers {
        Buffers {
            recipe: self.recipe,
            place: VertexBuffer::new_with_data(gl, &self.place),
            tint: VertexBuffer::new_with_data(gl, &self.tint),
        }
    }
}

type Pictures = HashMap<String, [Texture2DRef; 2]>;

pub struct Renderer {
    program: Program,
    pictures: Pictures,
}

impl Renderer {
    pub fn new<'a>(gl: &Context, inputs: impl Iterator<Item = &'a Inputs>) -> Result<Option<Self>> {
        let mut pictures = Pictures::new();
        for input in inputs {
            for id in [&input.recipe.over, &input.recipe.under] {
                if pictures.contains_key(id) {
                    continue;
                }
                let load = |packed| -> Result<_> {
                    let mut cpu: CpuTexture =
                        three_d_asset::io::deserialize("map.jpg", jpeg(id, packed).to_vec())?;
                    if !packed {
                        cpu.data.to_linear_srgb();
                    }
                    Ok(Texture2DRef::from_cpu_texture(gl, &cpu))
                };
                pictures.insert(id.clone(), [load(false)?, load(true)?]);
            }
        }
        if pictures.is_empty() {
            return Ok(None);
        }
        let program = Program::from_source(
            gl,
            VERTEX,
            concat!(
                include_str!("../../../surfaces/surfaces.glsl"),
                include_str!("surface.frag")
            ),
        )?;
        Ok(Some(Self { program, pictures }))
    }

    pub fn draw(&self, viewer: &dyn Viewer, mesh: &Mesh, batch: &Buffers, seconds: f32) {
        let r = batch.recipe;
        let p = &self.program;
        p.use_uniform("relief.mean", vec4(1., 1., 1., 0.));
        p.use_uniform("relief.form", Vec4::from(r.form));
        p.use_uniform("relief.under", Vec4::from(r.substrate));
        p.use_uniform("relief.sky", vec4(0.42, 0.63, 0.88, 0.));
        p.use_uniform("seconds", seconds);
        p.use_uniform("cameraPosition", viewer.position());
        let [over, detail] = &self.pictures[&r.over];
        let [under, lower] = &self.pictures[&r.under];
        p.use_texture("colour_picture", over);
        p.use_texture("relief_picture", detail);
        p.use_texture("under_colour", under);
        p.use_texture("under_relief", lower);
        p.use_vertex_attribute("gamePosition", &batch.place);
        p.use_vertex_attribute("mftTint", &batch.tint);
        mesh.draw(viewer, p, RenderStates::default());
    }
}

const VERTEX: &str = r"
uniform mat4 viewProjection, modelMatrix, normalMatrix;
in vec3 position, normal, gamePosition;
in vec4 mftTint;
out vec3 pos, nor, gamePoint;
out vec4 tintValue;
void main(){
    vec4 world = modelMatrix * vec4(position,1.);
    pos = world.xyz;
    gl_Position = viewProjection * world;
    nor = mat3(normalMatrix) * normal;
    tintValue = mftTint;
    gamePoint = gamePosition;
}";

// The custom shader uses the lossless streams. Leave COLOR_0 available to
// the ordinary, textureless material for a faithful pre-photo view.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn solid_colors(item: &mut crate::models::Item) -> Result<()> {
    for (part, input) in item.cpu.geometries.iter_mut().zip(&item.shader_inputs) {
        let (three_d::CpuGeometry::Triangles(mesh), Some(input)) = (&mut part.geometry, input)
        else {
            continue;
        };
        ensure!(
            input.tint.len() == mesh.positions.len() && input.place.len() == input.tint.len(),
            "surface vertex count mismatch"
        );
        let base = input
            .recipe
            .solid_srgb
            .map(|v| (f32::from(v) / 255.).powf(2.2));
        let water = input.recipe.is_water();
        mesh.colors = Some(
            input
                .tint
                .iter()
                .map(|t| {
                    let color = std::array::from_fn::<_, 3, _>(|i| {
                        let value = if t.w >= 2. {
                            t[i]
                        } else if water {
                            base[i]
                        } else {
                            base[i] * t[i]
                        };
                        super::models::srgb((value.clamp(0., 1.) * 255.).round() as u8)
                    });
                    three_d::Srgba::new_opaque(color[0], color[1], color[2])
                })
                .collect(),
        );
    }
    Ok(())
}

#[test]
fn weathered_masonry_and_stucco_use_solid_color_fallbacks() {
    for name in ["RealCapBrick", "RealLanding", "RealRedStucco", "RealMyrtle"] {
        assert!(!RECIPES[name].is_water(), "{name}");
    }
    for name in ["RealWater", "RealFall"] {
        assert!(RECIPES[name].is_water(), "{name}");
    }
}
