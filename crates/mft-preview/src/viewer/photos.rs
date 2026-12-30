//! Private field photos. Only a submitted reference leaves the research cache
//! for the local feedback store. GIS queries run on demand, off the GL thread.
use super::{World, point, vector};
use anyhow::{Context as _, Result, ensure};
use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
use mft_movement::{Controller, Vec3 as Point};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread::{self, JoinHandle},
};
use three_d::{
    Camera, ColorMaterial, Context, CpuMaterial, CpuMesh, CpuTexture, FrameInput, Gm, Mat4, Mesh,
    Srgba, TextureData, Vec3, degrees, egui, vec3,
};

#[derive(Clone, Deserialize, Serialize)]
struct Photo {
    walk: String,
    file: String,
    object_key: String,
    taken: String,
    lat: f64,
    lon: f64,
    heading_deg: Option<f64>,
    error_m: Option<f64>,
    east: f64,
    north: f64,
}

#[derive(Clone, Copy)]
struct Map([f64; 6]);
impl Map {
    fn load(context: &Value) -> Result<Self> {
        let assets = context["assets"].as_array().context("No assets")?;
        ensure!(
            assets.len() == 1,
            "Open a whole parcel or terrain to place GPS photos."
        );
        let path = Path::new(assets[0]["path"].as_str().context("No scene path")?)
            .with_file_name("placement.json");
        let data: Value = serde_json::from_slice(
            &fs::read(path).context("Open a local game pack with placement.json")?,
        )?;
        let mut map = Self(serde_json::from_value(
            data["scene_xz_to_epsg2240"].clone(),
        )?);
        let id = assets[0]["id"].as_str().context("No asset ID")?;
        let [east_x, east_z, east_origin, north_x, north_z, north_origin] = map.0;
        if !matches!(id, "scene" | "terrain") {
            let m: [[f64; 4]; 4] = serde_json::from_value(data[id].clone())
                .context("No asset placement. Open the whole parcel.")?;
            let project = |i: usize| {
                [
                    east_x * m[0][i] + east_z * m[2][i],
                    north_x * m[0][i] + north_z * m[2][i],
                ]
            };
            let [xx, zx] = project(0);
            let [xz, zz] = project(2);
            let [east, north] = project(3);
            map = Self([xx, xz, east_origin + east, zx, zz, north_origin + north]);
        }
        let [a, b, _, d, e, _] = map.0;
        ensure!((a * e - b * d).abs() > 1e-9, "Invalid scene transform");
        Ok(map)
    }

    #[allow(clippy::cast_possible_truncation)]
    fn delta(self, east: f64, north: f64) -> [f32; 2] {
        let [a, b, _, d, e, _] = self.0;
        let det = a * e - b * d;
        [
            ((east * e - north * b) / det) as f32,
            ((a * north - d * east) / det) as f32,
        ]
    }
    fn position(self, p: &Photo) -> [f32; 2] {
        self.delta(p.east - self.0[2], p.north - self.0[5])
    }
    fn yaw(self, heading: f64) -> f32 {
        let (east, north) = heading.to_radians().sin_cos();
        let [x, z] = self.delta(east, north);
        (-x).atan2(-z).to_degrees()
    }
}

fn query() -> Result<Vec<Photo>> {
    let sql="SELECT json_build_object('walk',walk,'file',file,'object_key',object_key,
        'taken',taken,'lat',lat,'lon',lon,'error_m',error_m,'heading_deg',heading_deg,
        'east',ST_X(geom),'north',ST_Y(geom))
        FROM walks.photos WHERE object_key IS NOT NULL AND ST_SRID(geom)=2240 AND NOT ST_IsEmpty(geom)";
    let output=Command::new("podman").args(["exec","mandatoryfuntime-gis","sh","-c",
        r#"PGOPTIONS="-c default_transaction_read_only=on -c statement_timeout=10000" exec psql -XAt -v ON_ERROR_STOP=1 -U "${POSTGRES_USER:-postgres}" -d gis -c "$1""#,
        "psql",sql]).output().context("Cannot run podman for the local GIS database")?;
    ensure!(
        output.status.success(),
        "GIS unavailable. {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let rows = std::str::from_utf8(&output.stdout)?
        .lines()
        .map(serde_json::from_str)
        .collect::<serde_json::Result<Vec<Photo>>>()?;
    ensure!(!rows.is_empty(), "No geocoded walk photos found");
    Ok(rows)
}

fn path(key: &str) -> Result<PathBuf> {
    let dir = env::var_os("MFT_RESEARCH_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME").map(|s| PathBuf::from(s).join(".cache/mandatoryfuntime/research"))
        })
        .context("Set MFT_RESEARCH_DIR")?
        .canonicalize()
        .context("Research cache missing")?;
    let file = dir
        .join(key)
        .canonicalize()
        .context("Photo missing from the research cache")?;
    ensure!(
        file.starts_with(dir) && file.is_file(),
        "Invalid photo path"
    );
    Ok(file)
}

struct Image {
    rgb: Arc<RgbImage>,
    altitude: Option<f64>,
}

fn decode(key: &str) -> Result<Image> {
    let file = path(key)?;
    let mut decoder = ImageReader::open(&file)?.into_decoder()?;
    let orientation = decoder.orientation()?;
    let mut image = DynamicImage::from_decoder(decoder)?;
    image.apply_orientation(orientation);
    let altitude = Command::new("exiftool")
        .args(["-n", "-s3", "-Composite:GPSAltitude"])
        .arg(file)
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok()?.trim().parse().ok());
    Ok(Image {
        rgb: Arc::new(image.into_rgb8()),
        altitude,
    })
}

#[derive(Clone, Copy, Serialize)]
struct Pose {
    xyz_m: [f32; 3],
    rotation_xyz_deg: [f32; 3],
    width_m: f32,
    opacity: u8,
}

impl Pose {
    fn rotation(self) -> Mat4 {
        let [x, y, z] = self.rotation_xyz_deg;
        Mat4::from_angle_y(degrees(y))
            * Mat4::from_angle_x(degrees(x))
            * Mat4::from_angle_z(degrees(z))
    }
    fn center(self) -> Vec3 {
        vec3(self.xyz_m[0], self.xyz_m[1], self.xyz_m[2])
    }
}

// IMG_7110 shows both the lower left of the red nameplate and the foot
// of the fan. Match their baseline without warping the rest of the photo.
fn sign_pose(left: Vec3, foot: Vec3) -> Pose {
    let baseline = foot - left;
    let yaw = (-baseline.z).atan2(baseline.x);
    let dx = 647_f32 - 116.;
    let dy = 552_f32 - 440.;
    let scale = baseline.x.hypot(baseline.z) / dx.hypot(dy);
    let mut pose = Pose {
        xyz_m: [0.; 3],
        rotation_xyz_deg: [0., yaw.to_degrees(), dy.atan2(dx).to_degrees()],
        width_m: 880. * scale,
        opacity: 145,
    };
    let r = pose.rotation();
    // Bring the plane just in front of the face for a readable overlay.
    pose.xyz_m = point(
        left + r.x.truncate() * (324. * scale)
            + r.y.truncate() * (110. * scale)
            + r.z.truncate() * 0.08,
    )
    .to_array();
    pose
}

fn sign_endpoints(vertices: &[Vec3]) -> Option<(Vec3, Vec3)> {
    let bottom = vertices.iter().map(|v| v.y).min_by(f32::total_cmp)?;
    let base = || vertices.iter().filter(|v| v.y < bottom + 0.055);
    let span = |axis: fn(&Vec3) -> f32| {
        let min = base().map(axis).min_by(f32::total_cmp)?;
        let max = base().map(axis).max_by(f32::total_cmp)?;
        Some((min, max))
    };
    let (xmin, xmax) = span(|v| v.x)?;
    let (zmin, zmax) = span(|v| v.z)?;
    let project: fn(&Vec3) -> f32 = if zmax - zmin > xmax - xmin {
        |v| v.z
    } else {
        |v| v.x
    };
    let (min, max) = span(project)?;
    let average = |at: f32| {
        let (sum, count) = base()
            .filter(|v| (project(v) - at).abs() < 0.08)
            .fold((vec3(0., 0., 0.), 0.0_f32), |(sum, count), v| {
                (sum + *v, count + 1.)
            });
        (count > 0.).then(|| sum / count)
    };
    Some((average(min)?, average(max)?))
}

fn sign_in(world: &World) -> Option<Pose> {
    let item = &world.items[0];
    let mut vertices = Vec::new();
    for (surface, part) in item.surfaces.iter().zip(&item.cpu.geometries) {
        if (surface.name == "park-sign" || item.label == "park-sign")
            && let three_d::CpuGeometry::Triangles(mesh) = &part.geometry
        {
            vertices.extend(mesh.positions.to_f32());
        }
    }
    let (left, foot) = sign_endpoints(&vertices)?;
    Some(sign_pose(left, foot))
}

struct Placed {
    photo: Photo,
    image: Image,
    original: Pose,
    sign: Option<Pose>,
    pose: Pose,
    model: Gm<Mesh, ColorMaterial>,
}

impl Placed {
    fn new(gl: &Context, photo: Photo, image: Image, pose: Pose) -> Self {
        let rgb = &image.rgb;
        let texture = CpuTexture {
            width: rgb.width(),
            height: rgb.height(),
            data: TextureData::RgbU8(rgb.pixels().map(|p| p.0).collect()),
            ..Default::default()
        };
        let material = ColorMaterial::new_transparent(
            gl,
            &CpuMaterial {
                albedo_texture: Some(texture),
                albedo: Srgba::WHITE,
                ..Default::default()
            },
        );
        let model = Gm::new(Mesh::new(gl, &CpuMesh::square()), material);
        Self {
            photo,
            image,
            original: pose,
            sign: None,
            pose,
            model,
        }
    }
    #[allow(clippy::cast_precision_loss)]
    fn height(&self) -> f32 {
        self.pose.width_m * self.image.rgb.height() as f32 / self.image.rgb.width() as f32
    }
    fn report(&self) -> Value {
        let r = self.pose.rotation();
        json!({"source":self.photo,"exif_altitude_m":self.image.altitude,"space":"GLB",
            "initial":self.original,"matched_node":self.sign.map(|_|"park-sign"),"matched_pose":self.sign,"adjusted":self.pose,"height_m":self.height(),
            "rotation_order":"Ry * Rx * Rz","right":point(r.x.truncate()).to_array(),
            "up":point(r.y.truncate()).to_array(),"normal":point(r.z.truncate()).to_array(),
            "attachment":"reference.jpg"})
    }
    fn edit(
        &mut self,
        ui: &mut egui::Ui,
        player: &mut Controller,
        shift: Vec3,
        eye: Vec3,
        hit: Option<Vec3>,
    ) {
        ui.strong(&self.photo.file);
        if let Some(sign) = self.sign
            && ui.button("Restore sign match").clicked()
        {
            self.pose = sign;
            self.focus(player, shift);
        }
        ui.weak("Drag values or click to type · P to report");
        controls(ui, "Position · metres", &mut self.pose.xyz_m, 0.03);
        controls(
            ui,
            "Rotation · degrees",
            &mut self.pose.rotation_xyz_deg,
            0.5,
        );
        ui.horizontal(|ui| {
            ui.label("Width");
            ui.add(
                egui::DragValue::new(&mut self.pose.width_m)
                    .speed(0.02)
                    .range(0.05..=100.)
                    .suffix(" m"),
            );
        });
        ui.add(egui::Slider::new(&mut self.pose.opacity, 10..=255).text("Opacity"));
        ui.horizontal(|ui| {
            if ui.button("Reset GPS").clicked() {
                self.pose = self.original;
            }
            if ui.button("View photo").clicked() {
                self.focus(player, shift);
            }
        });
        ui.horizontal(|ui| {
            if ui.button("In front of me").clicked() {
                self.pose.xyz_m = point(eye + vector(player.direction()) * 3.).to_array();
                self.pose.rotation_xyz_deg =
                    [player.pitch.to_degrees(), player.yaw.to_degrees(), 0.];
            }
            if ui
                .add_enabled(hit.is_some(), egui::Button::new("To selection"))
                .clicked()
                && let Some(pos) = hit
            {
                self.pose.xyz_m = point(pos - shift).to_array();
            }
        });
    }

    fn focus(&self, player: &mut Controller, shift: Vec3) {
        let offset = self.pose.rotation().z.truncate();
        let center = self.pose.center() + shift;
        let distance = (self.pose.width_m.max(self.height()) * 1.35).max(1.);
        player.set_flying(true);
        player.feet = point(center + offset * distance) - Point::Y * player.settings.eye_height;
        player.yaw = offset.x.atan2(offset.z);
        player.pitch = (-offset.y).clamp(-1., 1.).asin().clamp(-1.4, 1.4);
    }
}

#[derive(Default)]
pub(super) struct Photos {
    pub open: bool,
    browsing: bool,
    match_sign: bool,
    sign: Option<Pose>,
    map: Option<Map>,
    rows: Vec<Photo>,
    loading: Option<JoinHandle<Result<Vec<Photo>>>>,
    decoding: Option<(usize, JoinHandle<Result<Image>>)>,
    preview: Option<(usize, Image, egui::TextureHandle)>,
    filter: String,
    selected: usize,
    error: Option<String>,
    placed: Option<Placed>,
}

fn distance(map: Map, p: &Photo, eye: Vec3) -> f32 {
    let [x, z] = map.position(p);
    (eye.x - x).hypot(eye.z - z)
}

impl Photos {
    pub fn editing(&self) -> bool {
        self.open && !self.browsing && self.placed.is_some()
    }

    pub fn start(&mut self, context: &Value, world: &World) {
        self.open = true;
        self.sign = sign_in(world);
        self.browsing = self.placed.is_none();
        self.error = None;
        match Map::load(context) {
            Ok(map) => {
                self.map = Some(map);
                if self.browsing {
                    self.refresh();
                }
            }
            Err(err) => {
                self.map = None;
                self.error = Some(err.to_string());
            }
        }
    }

    fn refresh(&mut self) {
        self.match_sign = false;
        self.rows.clear();
        self.preview = None;
        self.decoding = None;
        self.selected = 0;
        self.filter.clear();
        self.error = None;
        self.loading = Some(thread::spawn(query));
    }

    pub fn report(&self) -> Option<Value> {
        self.placed.as_ref().map(Placed::report)
    }
    pub fn attachment(&self) -> Option<Arc<RgbImage>> {
        self.placed.as_ref().map(|p| p.image.rgb.clone())
    }

    pub fn draw(&mut self, frame: &FrameInput, cam: &Camera, shift: Vec3) {
        if let Some(p) = &mut self.placed {
            let pose = p.pose;
            p.model.material.color.a = pose.opacity;
            let height = p.height();
            p.model.set_transformation(
                Mat4::from_translation(shift + pose.center())
                    * pose.rotation()
                    * Mat4::from_nonuniform_scale(pose.width_m * 0.5, height * 0.5, 1.),
            );
            frame.screen().render(cam, &p.model, &[]);
        }
    }

    fn poll(&mut self, ui: &egui::Ui, map: Map, eye: Vec3) {
        if self.loading.as_ref().is_some_and(JoinHandle::is_finished) {
            match self
                .loading
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("GIS task failed")))
            {
                Ok(mut rows) => {
                    rows.sort_by(|a, b| {
                        distance(map, a, eye)
                            .total_cmp(&distance(map, b, eye))
                            .then(a.file.cmp(&b.file))
                    });
                    self.rows = rows;
                }
                Err(err) => self.error = Some(err.to_string()),
            }
        }
        if self
            .decoding
            .as_ref()
            .is_some_and(|(_, job)| job.is_finished())
        {
            let (i, job) = self.decoding.take().unwrap();
            if self.selected != i {
                return;
            }
            match job
                .join()
                .unwrap_or_else(|_| Err(anyhow::anyhow!("Image task failed")))
            {
                Ok(image) => {
                    let rgb = &image.rgb;
                    let color = egui::ColorImage::from_rgb(
                        [rgb.width() as usize, rgb.height() as usize],
                        rgb.as_raw(),
                    );
                    self.preview = Some((
                        i,
                        image,
                        ui.ctx()
                            .load_texture("reference", color, egui::TextureOptions::LINEAR),
                    ));
                }
                Err(err) => self.error = Some(err.to_string()),
            }
        }
    }

    fn search(&mut self, ui: &mut egui::Ui) -> Vec<usize> {
        ui.horizontal(|ui| {
            ui.label("Nearest first");
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .hint_text("Photo number or date")
                        .desired_width(169.),
                )
                .changed()
            {
                self.match_sign = false;
            }
            if self.sign.is_some() && ui.button("Match park sign").clicked() {
                self.filter = "IMG_7110".into();
                self.match_sign = true;
            }
            if ui.button("Refresh").clicked() {
                self.refresh();
            }
        });
        let filter = self.filter.trim().to_ascii_lowercase();
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.file.to_ascii_lowercase().contains(&filter) || p.taken.contains(&filter)
            })
            .map(|(i, _)| i)
            .collect()
    }

    fn browse(&mut self, ui: &mut egui::Ui, map: Map, eye: Vec3) -> bool {
        self.poll(ui, map, eye);
        if self.loading.is_some() {
            ui.spinner();
            ui.label("Reading walk photos…");
            return false;
        }
        if self.rows.is_empty() {
            if ui.button("Retry").clicked() {
                self.refresh();
            }
            return false;
        }
        let matches = self.search(ui);
        if matches.is_empty() {
            ui.label("No matching photos");
            return false;
        }
        let mut index = matches
            .iter()
            .position(|i| *i == self.selected)
            .unwrap_or(0);
        let height = (ui.ctx().content_rect().height() - 198.).clamp(110., 425.);
        let mut place = false;
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(175.);
                egui::ScrollArea::vertical().max_height(height).show_rows(
                    ui,
                    ui.spacing().interact_size.y,
                    matches.len(),
                    |ui, range| {
                        for j in range {
                            let row = &self.rows[matches[j]];
                            let label = format!("{}    {:.1} m", row.file, distance(map, row, eye));
                            if ui.selectable_label(j == index, label).clicked() {
                                index = j;
                            }
                        }
                    },
                );
            });
            ui.vertical(|ui| {
                ui.set_width(353.);
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(index > 0, egui::Button::new("Previous"))
                        .clicked()
                    {
                        index -= 1;
                    }
                    if ui
                        .add_enabled(index + 1 < matches.len(), egui::Button::new("Next"))
                        .clicked()
                    {
                        index += 1;
                    }
                    ui.label(format!("{} of {}", index + 1, matches.len()));
                });
                if matches[index] != self.selected {
                    self.selected = matches[index];
                    self.error = None;
                    self.preview = None;
                }
                let p = &self.rows[self.selected];
                ui.strong(format!(
                    "{}   ·   {:.1} m away",
                    p.file,
                    distance(map, p, eye)
                ));
                ui.weak(p.taken.replace('T', "  "));
                if let Some((_, image, texture)) = &self.preview {
                    ui.add(
                        egui::Image::new(texture)
                            .max_size(egui::vec2(350., height - 58.))
                            .maintain_aspect_ratio(true),
                    );
                    let fmt = |v: Option<f64>| v.map_or("—".into(), |v| format!("{v:.1}"));
                    ui.label(format!(
                        "Heading {}°    GPS ±{} m    Altitude {} m",
                        fmt(p.heading_deg),
                        fmt(p.error_m),
                        fmt(image.altitude)
                    ));
                    place = ui.button("Place at camera location").clicked()
                        || (self.match_sign && p.file == "IMG_7110" && p.walk == "mf-walk-1");
                } else if self.error.is_none() {
                    ui.spinner();
                    if self.decoding.is_none() {
                        let key = p.object_key.clone();
                        self.decoding = Some((self.selected, thread::spawn(move || decode(&key))));
                    }
                }
            });
        });
        place
    }

    fn place(&mut self, gl: &Context, world: &World, map: Map, player: &mut Controller) {
        let Some((i, image, _)) = self.preview.take() else {
            return;
        };
        let photo = self.rows[i].clone();
        let [x, z] = map.position(&photo);
        let shift = world.items[0].shift;
        let y = world.floor(x + shift.x, z + shift.z, None) - shift.y + player.settings.eye_height;
        let pose = Pose {
            xyz_m: [x, y, z],
            rotation_xyz_deg: [0., photo.heading_deg.map_or(0., |h| map.yaw(h)), 0.],
            width_m: 3.,
            opacity: 220,
        };
        let mut placed = Placed::new(gl, photo, image, pose);
        if self.match_sign
            && placed.photo.file == "IMG_7110"
            && placed.photo.walk == "mf-walk-1"
            && let Some(sign) = self.sign
        {
            placed.sign = Some(sign);
            placed.pose = sign;
            placed.focus(player, shift);
        }
        self.match_sign = false;
        self.placed = Some(placed);
        self.browsing = false;
    }

    pub fn panel(
        &mut self,
        ui: &mut egui::Ui,
        gl: &Context,
        world: &World,
        player: &mut Controller,
        hit: Option<Vec3>,
    ) {
        let shift = world.items[0].shift;
        let eye = vector(player.eye()) - shift;
        let browse = self.browsing;
        let title = if browse {
            "Walk photos"
        } else {
            "Position reference"
        };
        let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .default_pos(if browse {
                ui.ctx().content_rect().center() - egui::vec2(280., 220.)
            } else {
                egui::pos2(18., 115.)
            })
            .show(ui.ctx(), |ui| {
                ui.set_width(if browse { 550. } else { 258. });
                if let Some(map) = self.map {
                    if browse {
                        if self.browse(ui, map, eye) {
                            self.place(gl, world, map, player);
                        }
                    } else if let Some(p) = &mut self.placed {
                        let mut remove = false;
                        let mut change = false;
                        egui::ScrollArea::vertical()
                            .max_height(ui.ctx().content_rect().height() - 125.)
                            .show(ui, |ui| {
                                p.edit(ui, player, shift, eye, hit);
                                ui.separator();
                                ui.horizontal(|ui| {
                                    change = ui.button("Change photo").clicked();
                                    remove = ui.button("Remove").clicked();
                                });
                            });
                        if change {
                            self.browsing = true;
                            self.refresh();
                        }
                        if remove {
                            self.placed = None;
                            close = true;
                        }
                    }
                }
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::LIGHT_RED, err);
                }
                if ui.button("Close").clicked() {
                    close = true;
                }
            });
        if close {
            self.open = false;
        }
    }
}

fn controls(ui: &mut egui::Ui, title: &str, values: &mut [f32; 3], speed: f64) {
    ui.label(title);
    ui.horizontal(|ui| {
        for (value, axis) in values.iter_mut().zip(["X ", "Y ", "Z "]) {
            ui.add(
                egui::DragValue::new(value)
                    .speed(speed)
                    .prefix(axis)
                    .max_decimals(2)
                    .range(-100_000.0..=100_000.),
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use three_d::InnerSpace;

    #[test]
    fn placement_accounts_for_asset_pivot_and_heading() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let data = json!({"scene_xz_to_epsg2240":[3.,0.,100.,0.,-3.,200.],
            "bridge":[[0.,0.,1.,10.],[0.,1.,0.,0.],[-1.,0.,0.,20.],[0.,0.,0.,1.]]});
        fs::write(dir.path().join("placement.json"), data.to_string())?;
        let mut context = json!({"assets":[{"id":"scene","path":dir.path().join("scene.json")}]});
        let scene = Map::load(&context)?;
        assert_eq!(scene.delta(30., -60.), [10., 20.]);
        assert!(scene.yaw(0.).abs() < 0.001);
        assert!((scene.yaw(90.) + 90.).abs() < 0.001);
        context["assets"][0]["id"] = json!("bridge");
        let bridge = Map::load(&context)?;
        assert_eq!(
            bridge.delta(130. - bridge.0[2], 140. - bridge.0[5]),
            [0., 0.]
        );
        assert!((bridge.yaw(0.) + 90.).abs() < 0.001);
        Ok(())
    }

    #[test]
    fn sign_pose_handles_north_south_baseline() {
        let expected_left = vec3(60.751, 32.057, 18.995);
        let expected_foot = vec3(61.656, 32.057, 22.325);
        let out = vec3(-0.9649, 0., 0.2625) * 0.025;
        let vertices = [
            expected_left + out,
            expected_left - out,
            vec3(61.512, 32.057, 21.793),
            expected_foot + out,
            expected_foot - out,
            expected_foot + vec3(0.18, 0.9, 0.7),
        ];
        let (left, foot) = sign_endpoints(&vertices).expect("sign baseline endpoints");
        assert!((left - expected_left).magnitude() < 0.0001);
        assert!((foot - expected_foot).magnitude() < 0.0001);
        let pose = sign_pose(left, foot);
        let r = pose.rotation();
        for (x, y, target) in [(116., 440., left), (647., 552., foot)] {
            let on_photo = pose.center()
                + r.x.truncate() * (x - 440.) * pose.width_m / 880.
                + r.y.truncate() * (330. - y) * pose.width_m / 880.;
            assert!((on_photo - target - r.z.truncate() * 0.08).magnitude() < 0.0001);
        }
    }

    #[test]
    fn sign_anchors_land_on_baseline_without_altitude() {
        let left = vec3(59.5, 32.1, 22.6);
        let foot = vec3(62.95, 32.1, 22.84);
        let pose = sign_pose(left, foot);
        let r = pose.rotation();
        for (x, y, target) in [(116., 440., left), (647., 552., foot)] {
            let on_photo = pose.center()
                + r.x.truncate() * (x - 440.) * pose.width_m / 880.
                + r.y.truncate() * (330. - y) * pose.width_m / 880.;
            assert!((on_photo - target - r.z.truncate() * 0.08).magnitude() < 0.0001);
        }
    }
}
