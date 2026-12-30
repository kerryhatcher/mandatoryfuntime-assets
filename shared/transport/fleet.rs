//! Box trucks and buses along the X axis. Dimensions adapted from 321 Poplar Street.
use crate::{Mat, Scene, outdoors::up};
use glam::{Vec2, Vec3};

/// A box over the ground at `p`: along x, up, and along z.
fn part(s: &mut Scene, mat: Mat, p: Vec2, x: [f32; 2], y: [f32; 2], z: [f32; 2]) {
    let middle =
        up(p, (y[0] + y[1]) / 2.0) + Vec3::new((x[0] + x[1]) / 2.0, 0.0, (z[0] + z[1]) / 2.0);
    s.mat(mat).block(
        middle,
        Vec3::X,
        Vec3::new(x[1] - x[0], y[1] - y[0], z[1] - z[0]),
    );
}

pub fn truck(s: &mut Scene, p: Vec2) {
    s.shared_model("transport/fleet/box-truck");
    part(
        s,
        Mat::WhiteCar,
        p,
        [-3.3, 1.35],
        [0.85, 3.25],
        [-1.15, 1.15],
    );
    part(s, Mat::Charcoal, p, [-3.2, 2.9], [0.55, 0.84], [-0.5, 0.5]);
    part(s, Mat::WhiteCar, p, [1.5, 2.75], [0.6, 2.1], [-0.95, 0.95]);
    part(s, Mat::WhiteCar, p, [2.75, 3.3], [0.6, 1.3], [-0.95, 0.95]);
    part(s, Mat::Glass, p, [2.7, 2.79], [1.38, 2.0], [-0.85, 0.85]);
    part(s, Mat::Glass, p, [1.8, 2.55], [1.35, 2.0], [-0.98, 0.98]);
    for x in [-2.1, 2.4] {
        for z in [-0.88, 0.88] {
            part(
                s,
                Mat::Rubber,
                p,
                [x - 0.4, x + 0.4],
                [0.02, 0.8],
                [z - 0.13, z + 0.13],
            );
        }
    }
    for z in [-0.9, 0.9] {
        part(
            s,
            Mat::TailLight,
            p,
            [-3.33, -3.29],
            [0.95, 1.15],
            [z - 0.1, z + 0.1],
        );
    }
}

pub fn bus(s: &mut Scene, p: Vec2, long: f32, brown: bool) {
    s.shared_model("transport/fleet/bus");
    let h = long / 2.0;
    let body = if brown { Mat::Maroon } else { Mat::WhiteCar };
    part(s, body, p, [-h, h], [0.35, 1.45], [-1.27, 1.27]);
    part(
        s,
        Mat::Glass,
        p,
        [-h + 0.05, h - 0.05],
        [1.45, 2.55],
        [-1.22, 1.22],
    );
    part(s, Mat::WhiteCar, p, [-h, h], [2.55, 3.0], [-1.27, 1.27]);
    let posts = (long / 1.7) as usize;
    for i in 0..=posts {
        let x = -h + 0.06 + (long - 0.12) * i as f32 / posts as f32;
        part(
            s,
            body,
            p,
            [x - 0.06, x + 0.06],
            [1.44, 2.56],
            [-1.25, 1.25],
        );
    }
    for x in [-h + 2.6, h - 3.2] {
        for z in [-1.18, 1.18] {
            part(
                s,
                Mat::Rubber,
                p,
                [x - 0.48, x + 0.48],
                [0.02, 0.98],
                [z - 0.13, z + 0.13],
            );
        }
    }
    part(s, Mat::PaintGrey, p, [-1.2, 1.2], [3.0, 3.22], [-0.8, 0.8]);
}
