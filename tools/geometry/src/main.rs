//! Independent mesh writer for the MIT-licensed parcel recipes.
//! No renderer or game executable is required.
#![forbid(unsafe_code)]
use batch::{Batch, contains};
use glam::*;
use kit::wound;
use serde_json::json;
use std::{
    collections::BTreeMap,
    io::{BufWriter, Write},
    sync::LazyLock,
};
mod batch;
mod civic;
#[path = "../../gameplay.rs"]
mod gameplay;
mod public_sites;
use civic::Model as GameplayModel;
use kit::Slab as GameplaySlab;
#[path = "../../../parcels/us/ga/bibb/Q073-0248/geometry/mod.rs"]
mod library;
mod masonry;
mod shapes;
#[path = "../../../shared/mod.rs"]
mod shared;
#[path = "../../../parcels/us/ga/bibb/Q073-0606/geometry/mod.rs"]
mod usps;
static GRID: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
mod kit;
mod map;
mod outdoors;
#[path = "../../../parcels/us/ga/bibb/Q073-0648/geometry/mod.rs"]
mod park;
mod rough;
mod sign;

type Model = Scene;
type Plan = Vec<[f32; 2]>;

#[derive(Clone, Copy)]
struct LinearRgba([f32; 4]);
impl LinearRgba {
    const WHITE: Self = Self([1.; 4]);
    fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self::new(r, g, b, 1.)
    }
    fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self([r, g, b, a])
    }
    fn to_f32_array(self) -> [f32; 4] {
        self.0
    }
}
struct Transform {
    translation: Vec3,
    rotation: Quat,
}
impl Transform {
    fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            rotation: Quat::IDENTITY,
        }
    }
    fn with_rotation(mut self, q: Quat) -> Self {
        self.rotation = q;
        self
    }
    fn transform_point(&self, v: Vec3) -> Vec3 {
        self.rotation * v + self.translation
    }
}

// Portable base colours for materials whose game shaders cannot be embedded in glTF.
macro_rules! palette{
    ($($key:ident=$value:expr),*)=>{
        #[derive(PartialEq,Eq,PartialOrd,Ord,Clone,Copy,Debug)]
        enum Mat{$($key),*}
        impl Mat {fn rgb(self)->u32{match self{$(Self::$key=>$value),*}}}
    }
}
palette!(
    BlueCloth = 0x3872A1,
    BrownShingle = 0x695045,
    Charcoal = 0x393637,
    Concrete = 0xB5AB99,
    DarkLeaf = 0x38502A,
    FreshLeaf = 0x617D38,
    Ivy = 0x365134,
    LampWhite = 0xFFF5D7,
    Metal = 0x292C2B,
    OakFloor = 0x98683F,
    OrangeLeaf = 0xBA631C,
    RealRedStucco = 0xAD4424,
    RealLanding = 0x767268,
    RealCapBrick = 0xA1553C,
    RealMyrtle = 0x908781,
    LampPale = 0xFFF4D4,
    FloodlitStone = 0xD9C9B0,
    RealBark = 0x614637,
    RealConcrete = 0xBCB5A2,
    RealFall = 0xAFD4D8,
    RealGranite = 0xA49A8C,
    RealGrass = 0x6D853F,
    RealLeaves = 0x718855,
    RealLitter = 0x856442,
    RealPaving = 0xAD6846,
    RealRock = 0x897966,
    RealRubble = 0x887865,
    RealWalk = 0x9E573C,
    RealWater = 0x377B86,
    RedBrick = 0x923F2A,
    RedCloth = 0xAB3833,
    RedLeaf = 0x8D3427,
    Rose = 0xD48881,
    Rubber = 0x222225,
    Sage = 0x91A792,
    Steel = 0x86878A,
    Stone = 0x918D82,
    Terracotta = 0xAB5941,
    TowerWall = 0x999995,
    Trim = 0xF3EADA,
    WhitePaint = 0xF5F0E6,
    TailLight = 0xe74138,
    Lawn = 0x70894f,
    Asphalt = 0x525354,
    BlackCar = 0x222327,
    BlueCar = 0x375880,
    Butter = 0xF1DF9C,
    ClearGlass = 0x91AEBB,
    Copper = 0x916147,
    Coral = 0xDA7767,
    Cream = 0xF5EACE,
    Dirt = 0x8D6C51,
    Glass = 0x506978,
    Gold = 0xD4AD57,
    Green = 0x3A775A,
    GreyBrick = 0x99948B,
    Lemon = 0xECDF68,
    LitGlass = 0xFFEFCE,
    LitWindow = 0xFFEBBE,
    Maroon = 0x782638,
    Mulch = 0x624539,
    Navy = 0x253A62,
    Olive = 0x71713C,
    PaintGrey = 0x737679,
    PaleBlue = 0x94BAD2,
    Pine = 0xB58753,
    Purple = 0x644880,
    Putty = 0xBEAF99,
    Roof = 0x555452,
    Shingle = 0x70675B,
    SignGlow = 0xFFD97D,
    SilverCar = 0xAFB2B6,
    Slate = 0x565F6D,
    Stucco = 0xDDCDAE,
    Sunny = 0xF1AF49,
    Teal = 0x288180,
    WhiteCar = 0xF1F2EF,
    Yellow = 0xF7BE38,
    YellowPaint = 0xE6BB42,
    Paint = 0xFFFFFF
);

#[derive(Default)]
struct Scene {
    gameplay: gameplay::Gameplay,
    name: String,
    shared_models: BTreeMap<String, &'static str>,
    meshes: BTreeMap<String, BTreeMap<Mat, Batch>>,
    surfaces: Vec<serde_json::Value>,
    grades: Vec<serde_json::Value>,
    tops: Vec<(Plan, f32)>,
    cuts: Vec<(Plan, f32)>,
    felt: Vec<(Plan, f32, f32)>,
    house: [f32; 4],
    lawn: Plan,
    seed: u32,
}
impl Scene {
    fn indoors(&mut self, draw: impl FnOnce(&mut Scene)) {
        let name = self.name.clone();
        self.group(format!("{name}-interior"));
        draw(self);
        self.group(name);
    }
    fn group(&mut self, id: impl Into<String>) {
        self.name = id.into();
    }
    /// Return to the parent group after placing one independently selectable object.
    fn instance(&mut self, id: String, draw: impl FnOnce(&mut Self)) {
        assert!(!self.meshes.contains_key(&id), "duplicate object {id}");
        let parent = std::mem::replace(&mut self.name, id);
        draw(self);
        assert!(self.shared_models.contains_key(&self.name));
        self.name = parent;
    }
    fn shared_model(&mut self, model: &'static str) {
        assert!(
            !self.name.is_empty(),
            "select a group before placing a shared model"
        );
        if let Some(previous) = self.shared_models.insert(self.name.clone(), model) {
            assert_eq!(previous, model, "conflicting models for {}", self.name);
        }
    }
    fn mat(&mut self, mat: Mat) -> &mut Batch {
        self.meshes
            .entry(self.name.clone())
            .or_default()
            .entry(mat)
            .or_default()
    }
    fn real(&mut self, mat: Mat, rgb: [f32; 3], way: Vec2, draw: impl FnOnce(&mut Batch)) {
        let batch = self.mat(mat);
        batch.tint(LinearRgba::WHITE);
        let n = batch.positions.len();
        draw(batch);
        let turn = (way.to_angle() / std::f32::consts::TAU)
            .rem_euclid(1.)
            .min(0.949);
        let tint = LinearRgba::new(rgb[0], rgb[1], rgb[2], turn);
        batch.tint(tint);
        // A lay operation is triangulated later, in Python. Carry its paint too.
        if n == batch.positions.len()
            && let Some(last) = self.surfaces.last_mut()
            && last[0] == self.name
            && last[4] == format!("{mat:?}")
        {
            last[5] = json!(tint.0);
        }
    }
    fn tinted(&mut self, rgb: u32, draw: impl FnOnce(&mut Batch)) {
        let [_, r, g, b] = rgb.to_be_bytes();
        self.real(
            Mat::Paint,
            [r, g, b].map(|v| (v as f32 / 255.).powf(2.2)),
            Vec2::X,
            draw,
        );
    }
    fn single(&mut self, mat: Mat, mut colour: LinearRgba, draw: impl FnOnce(&mut Batch)) {
        let batch = self.mat(mat);
        batch.tint(LinearRgba::WHITE);
        colour.0[3] = 2.;
        draw(batch);
        batch.tint(colour);
    }
    fn lay(&mut self, _tile: IVec2, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        self.surfaces.push(json!([
            self.name,
            mat.rgb(),
            outline,
            layer,
            format!("{mat:?}"),
            [1., 1., 1., 1.]
        ]));
    }
}

fn main() -> std::io::Result<()> {
    let dir = std::path::PathBuf::from(std::env::args_os().nth(1).expect("output directory"));
    let mut scene = Scene {
        seed: (sign::chance(ivec2(-4, 1), 77) * 1e9) as u32,
        ..Default::default()
    };
    GRID.set(std::fs::read(std::env::args_os().nth(2).expect("grid"))?)
        .unwrap();
    match std::env::args().nth(3).as_deref() {
        Some("library") => library::collect(&mut scene),
        Some("usps") => usps::collect(&mut scene),
        Some("park") => park::collect(&mut scene),
        _ => panic!("unknown site"),
    }
    let gameplay = scene.gameplay_data();
    let mut index = vec![];
    let mut stream = BufWriter::new(std::fs::File::create(dir.join("geometry.bin"))?);
    for (name, mats) in scene.meshes {
        for (mat, mut b) in mats {
            if b.indices.is_empty() {
                continue;
            }
            b.tint(LinearRgba::WHITE);
            index.push(json!([
                name,
                format!("{mat:?}"),
                mat.rgb(),
                b.positions.len(),
                b.indices.len()
            ]));
            for p in b.positions.iter().chain(&b.normals) {
                for v in p {
                    stream.write_all(&v.to_le_bytes())?;
                }
            }
            for rgba in b.colours {
                for v in rgba {
                    stream.write_all(&v.to_le_bytes())?;
                }
            }
            for i in b.indices {
                stream.write_all(&i.to_le_bytes())?;
            }
        }
    }
    stream.flush()?;
    let metadata = json!({
        "gameplay": gameplay,
        "shared_models": scene.shared_models,
        "tops": scene.tops,
        "batches": index,
        "surfaces": scene.surfaces,
        "grades": scene.grades,
        "cuts": scene.cuts,
        "lawn": scene.lawn,
        "house": scene.house,
    });
    std::fs::write(dir.join("geometry.json"), metadata.to_string())
}
