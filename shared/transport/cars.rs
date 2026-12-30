//! Parked passenger cars, shared by civic parcels, exteriors and streets.
// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{Mat, Scene};
use glam::{Quat, Vec3};

/// The caller samples paint from the parent scene before opening an instance.
pub fn passenger(s: &mut Scene, base: Vec3, up: Vec3, heading: f32, sample: f32) {
    s.shared_model("transport/cars/passenger");
    let paint = [
        Mat::WhiteCar,
        Mat::SilverCar,
        Mat::BlackCar,
        Mat::BlueCar,
        Mat::WhiteCar,
    ][(sample * 5.0) as usize % 5];
    let ahead = (Quat::from_rotation_y(heading.to_radians()) * Vec3::Z)
        .reject_from_normalized(up)
        .normalize();
    let side = ahead.cross(up);
    s.mat(paint)
        .tilted_block(base + up * 0.58, ahead, up, Vec3::new(4.4, 0.55, 1.8));
    s.mat(Mat::Glass).tilted_block(
        base - ahead * 0.25 + up * 1.08,
        ahead,
        up,
        Vec3::new(2.3, 0.48, 1.55),
    );
    s.mat(paint).tilted_block(
        base - ahead * 0.25 + up * 1.35,
        ahead,
        up,
        Vec3::new(1.9, 0.07, 1.5),
    );
    for (x, z) in [(1.35, 0.8), (1.35, -0.8), (-1.35, 0.8), (-1.35, -0.8)] {
        s.mat(Mat::Rubber).tilted_block(
            base + ahead * x + side * z + up * 0.32,
            ahead,
            up,
            Vec3::new(0.62, 0.62, 0.24),
        );
    }
    for z in [-0.65, 0.65] {
        s.mat(Mat::Trim).tilted_block(
            base + ahead * 2.2 + side * z + up * 0.65,
            ahead,
            up,
            Vec3::new(0.04, 0.16, 0.35),
        );
        s.mat(Mat::TailLight).tilted_block(
            base - ahead * 2.2 + side * z + up * 0.65,
            ahead,
            up,
            Vec3::new(0.04, 0.16, 0.35),
        );
    }
}
