//! Approximate exterior massing from Macon-Bibb County GIS building 55785.
use crate::city::{Mat, Scene, on_ground, world::parcel::*};

pub static PARCEL: Parcel = Parcel {
    address: "1030 Georgia Avenue",
    numbers: &["UTIL102A"],
    extras: Some(draw),
    ..Parcel::EMPTY
};

const PLAN: &[[f32; 2]] = &[
    [-725.31, 111.88],
    [-703.65, 99.21],
    [-701.87, 102.26],
    [-693.91, 97.61],
    [-661.38, 153.21],
    [-687.94, 168.75],
    [-686.91, 170.49],
    [-698.73, 176.92],
    [-731.94, 120.16],
    [-723.39, 115.16],
];

fn draw(scene: &mut Scene) {
    let base = PLAN
        .iter()
        .map(|&p| on_ground(p).y)
        .fold(f32::INFINITY, f32::min);
    // County building height 108.15 US feet. Roof trim is illustrative.
    let roof = base + 32.96;
    scene.mat(Mat::Stone).walls(PLAN, base - 0.5, roof - 0.6);
    scene.mat(Mat::Concrete).walls(PLAN, roof - 0.6, roof);
    scene.mat(Mat::Concrete).sheet(PLAN, roof, true);
}
