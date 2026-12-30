//! Independent mesh writer for the MIT-licensed Washington Park recipes.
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
    Paint = 0xFFFFFF
);

#[derive(Default)]
struct Scene {
    name: String,
    meshes: BTreeMap<String, BTreeMap<Mat, Batch>>,
    surfaces: Vec<serde_json::Value>,
    cuts: Vec<(Plan, f32)>,
    felt: Vec<(Plan, f32, f32)>,
    house: [f32; 4],
    lawn: Plan,
    seed: u32,
}
impl Scene {
    fn group(&mut self, id: impl Into<String>) {
        self.name = id.into();
    }
    fn mat(&mut self, mat: Mat) -> &mut Batch {
        self.meshes
            .entry(self.name.clone())
            .or_default()
            .entry(mat)
            .or_default()
    }
    fn real(&mut self, mat: Mat, rgb: [f32; 3], _: Vec2, draw: impl FnOnce(&mut Batch)) {
        let batch = self.mat(mat);
        batch.tint(LinearRgba::WHITE);
        draw(batch);
        batch.tint(LinearRgba::rgb(rgb[0], rgb[1], rgb[2]));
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
    fn single(&mut self, _mat: Mat, colour: LinearRgba, draw: impl FnOnce(&mut Batch)) {
        let batch = self.mat(Mat::Paint);
        draw(batch);
        batch.tint(colour);
    }
    fn lay(&mut self, _tile: IVec2, mat: Mat, outline: &[[f32; 2]], layer: i32) {
        self.surfaces
            .push(json!([self.name, mat.rgb(), outline, layer]));
    }
}

fn main() -> std::io::Result<()> {
    let dir = std::path::PathBuf::from(std::env::args_os().nth(1).expect("output directory"));
    let mut scene = Scene {
        seed: (sign::chance(ivec2(-4, 1), 77) * 1e9) as u32,
        ..Default::default()
    };
    park::collect(&mut scene);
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
    std::fs::write(dir.join("geometry.json"),json!({"batches":index,"surfaces":scene.surfaces,"cuts":scene.cuts,"lawn":scene.lawn,"house":scene.house}).to_string())
}
