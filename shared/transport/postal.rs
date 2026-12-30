//! Postal fleet in the parcel's local frame. Positions belong to the site.
// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{
    civic::{Frame, Model},
    outdoors::up,
    shapes::{Ink, Ink::M, block},
    *,
};

/// The square vans of the postal service: white, with a stripe and no word on them.
pub fn van(s: &mut Scene, at: Vec2, heading: f32) {
    s.shared_model("transport/postal/van");
    let along = Vec2::from_angle((90.0 - heading).to_radians());
    let (long, side) = (
        Vec3::new(along.x, 0.0, along.y),
        Vec3::new(along.y, 0.0, -along.x),
    );
    let base = up(at, 0.0);
    let mut part = |paint: Ink, ahead: f32, y: f32, across: f32, size: [f32; 3]| {
        block(
            s,
            paint,
            base + long * ahead + side * across + Vec3::Y * y,
            long,
            size.into(),
        )
    };
    part(M(Mat::WhiteCar), -0.4, 1.32, 0.0, [3.3, 1.85, 1.86]);
    part(M(Mat::WhiteCar), 1.65, 0.82, 0.0, [0.85, 0.85, 1.8]);
    part(M(Mat::Glass), 1.28, 1.62, 0.0, [0.08, 0.72, 1.6]);
    for across in [-0.935, 0.935] {
        part(M(Mat::Glass), 0.8, 1.68, across, [0.8, 0.62, 0.03]);
        part(M(Mat::Navy), -0.9, 1.12, across, [2.2, 0.12, 0.02]);
        part(M(Mat::RedCloth), -0.9, 0.99, across, [2.2, 0.07, 0.02]);
        for ahead in [-1.35, 1.45] {
            part(
                M(Mat::Rubber),
                ahead,
                0.33,
                across * 0.93,
                [0.66, 0.66, 0.22],
            );
        }
    }
}

/// Long box truck with twin rear axles, facing the negative U direction.
pub fn garage(s: &mut Scene, frame: &Frame, footprint: [f32; 4]) {
    s.shared_model("transport/postal/garage");
    let boxed = |s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2]| {
        let p = frame.at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
        block(
            s,
            paint,
            Vec3::new(p.x, (low + high) / 2.0, p.y),
            Vec3::new(frame.u.x, 0.0, frame.u.y),
            Vec3::new(u1 - u0, high - low, v1 - v0),
        );
    };
    let [u0, v0, u1, v1] = footprint;
    let g = map::ground(frame.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
    boxed(
        s,
        M(Mat::WhiteCar),
        [u0 + 2.8, v0, u1, v1],
        [g + 1.0, g + 3.8],
    );
    boxed(
        s,
        M(Mat::WhiteCar),
        [u0 + 0.9, v0 + 0.15, u0 + 2.6, v1 - 0.15],
        [g + 0.5, g + 2.7],
    );
    boxed(
        s,
        M(Mat::WhiteCar),
        [u0, v0 + 0.25, u0 + 0.9, v1 - 0.25],
        [g + 0.5, g + 1.5],
    );
    boxed(
        s,
        M(Mat::Glass),
        [u0 + 0.84, v0 + 0.3, u0 + 0.9, v1 - 0.3],
        [g + 1.6, g + 2.4],
    );
    boxed(
        s,
        M(Mat::Metal),
        [u0 + 0.6, v0 + 0.5, u1 - 0.1, v1 - 0.5],
        [g + 0.55, g + 0.95],
    );
    for u in [0.9, 7.6, 8.8] {
        for v in [v0 + 0.05, v1 - 0.4] {
            boxed(
                s,
                M(Mat::Rubber),
                [u0 + u - 0.45, v, u0 + u + 0.45, v + 0.35],
                [g - 0.02, g + 0.9],
            );
        }
    }
}

/// Shorter striped box truck, facing the negative U direction.
pub fn dock(s: &mut Scene, frame: &Frame, u: f32, v: f32) {
    s.shared_model("transport/postal/dock");
    let mut model = Model::default();
    let ground = map::ground(frame.at(u, v));
    let part = |m: &mut Model, mat: Mat, [u0, v0, u1, v1]: [f32; 4], low: f32, high: f32| {
        m.solid(
            mat,
            frame.rect([u + u0, v + v0, u + u1, v + v1]),
            ground + low,
            ground + high,
        )
    };
    part(&mut model, Mat::WhiteCar, [-1.2, -1.2, 4.4, 1.2], 0.9, 3.6);
    part(
        &mut model,
        Mat::WhiteCar,
        [-3.2, -1.05, -1.3, 1.05],
        0.5,
        2.4,
    );
    part(&mut model, Mat::Glass, [-3.25, -0.9, -2.4, 0.9], 1.5, 2.2);
    for (u, side) in [(-2.3, -1.1), (-2.3, 0.8), (2.8, -1.1), (2.8, 0.8)] {
        part(
            &mut model,
            Mat::Rubber,
            [u - 0.45, side, u + 0.45, side + 0.3],
            -0.05,
            0.85,
        );
    }
    part(&mut model, Mat::Navy, [-1.22, -1.22, 4.42, 1.22], 1.6, 1.8);
    model.draw(s);
}
