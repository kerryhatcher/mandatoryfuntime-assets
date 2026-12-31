//! What stands in yards and on pavements beside a building: air conditioners, bins on wheels, low walls, guard rails, lamps
//! with a globe and vending machines. `out` is the way that the front of a thing looks.

use crate::types::*;

use super::{
    kit::{Model, wound},
    outdoors::{pieces, up},
    parcel::Wall,
};
use crate::{
    city::{Mat, Scene},
    map,
};

fn level(out: Vec2) -> Vec3 {
    let side = out.normalize().perp();
    Vec3::new(side.x, 0.0, side.y)
}

/// What a player feels of a thing on the ground that is `wide` along its front, `deep`, and `tall`.
pub fn felt(at: Vec2, out: Vec2, [wide, deep, tall]: [f32; 3]) -> Wall {
    let side = out.normalize().perp() * wide / 2.0;
    let ground = map::ground(at);
    Wall {
        plan: wound(Model::band(at - side, at + side, deep)),
        low: ground - 0.6,
        high: ground + tall,
    }
}

/// An air conditioner on a slab: a grey box with slits and a fan in its top. `y` is the height of what it stands on.
pub fn cooler(s: &mut Scene, at: Vec2, y: f32, out: Vec2) {
    s.place("ac-unit", "utilities/hvac/condenser", |s| {
        let (along, base) = (level(out), Vec3::new(at.x, y, at.y));
        s.mat(Mat::Concrete)
            .block(base + Vec3::Y * 0.0, along, Vec3::new(0.95, 0.16, 0.95));
        s.mat(Mat::PaintGrey)
            .block(base + Vec3::Y * 0.5, along, Vec3::new(0.76, 0.84, 0.76));
        for i in 0..6 {
            s.mat(Mat::Charcoal).block(
                base + Vec3::Y * (0.2 + 0.11 * i as f32),
                along,
                Vec3::new(0.785, 0.035, 0.785),
            );
        }
        s.mat(Mat::Charcoal)
            .block(base + Vec3::Y * 0.93, along, Vec3::new(0.56, 0.04, 0.56));
    });
}

/// A bin on wheels with a dark lid, as is put at the road for the lorry.
pub fn cart(s: &mut Scene, at: Vec2, out: Vec2, rgb: u32) {
    s.place("wheelie-bin", "utilities/bins/wheeled", |s| {
        let (along, back) = (level(out), -out.normalize());
        let back = Vec3::new(back.x, 0.0, back.y);
        s.tinted(rgb, |b| {
            b.block(up(at, 0.33), along, Vec3::new(0.48, 0.6, 0.52));
            b.block(up(at, 0.8), along, Vec3::new(0.56, 0.38, 0.62));
        });
        s.mat(Mat::Charcoal)
            .block(up(at, 1.03), along, Vec3::new(0.6, 0.08, 0.7));
        s.mat(Mat::Rubber)
            .block(up(at, 0.12) + back * 0.29, along, Vec3::new(0.6, 0.24, 0.16));
    });
}

/// A low wall that follows the ground, `deep` into it and `tall` above it.
pub fn low_wall(s: &mut Scene, line: &[Vec2], thick: f32, [deep, tall]: [f32; 2], mat: Mat) {
    for (seg_idx, (a, b)) in pieces(line, 1.2).into_iter().enumerate() {
        let (from, to) = (up(a, 0.0), up(b, 0.0));
        let along = (to - from).normalize();
        let above = (Vec3::Y - along * along.y).normalize();
        let dz = (seg_idx % 2) as f32 * 0.0004;
        s.mat(mat).tilted_block(
            (from + to) / 2.0 + Vec3::Y * (tall - deep) / 2.0,
            along,
            above,
            Vec3::new(from.distance(to) + 0.02, deep + tall + dz, thick + dz),
        );
    }
}

/// A guard rail of steel on posts, as beside a road.
pub fn guard_rail(s: &mut Scene, line: &[Vec2]) {
    for (seg_idx, (a, b)) in pieces(line, 1.9).into_iter().enumerate() {
        let (from, to) = (up(a, 0.6), up(b, 0.6));
        let along = (to - from).normalize();
        let above = (Vec3::Y - along * along.y).normalize();
        let dz = (seg_idx % 2) as f32 * 0.0006;
        s.mat(Mat::Steel).tilted_block(
            (from + to) / 2.0,
            along,
            above,
            Vec3::new(from.distance(to), 0.3 + dz, 0.05 + dz),
        );
        s.mat(Mat::Steel).tilted_block(
            (from + to) / 2.0,
            along,
            above,
            Vec3::new(from.distance(to), 0.07 + dz, 0.1 + dz),
        );
        s.mat(Mat::Steel).block(
            up(a, 0.2),
            Vec3::new(along.x, 0.0, along.z).normalize(),
            Vec3::new(0.1, 1.1, 0.16),
        );
    }
}

/// A street lamp with a globe like an acorn on a fluted post.
pub fn acorn(s: &mut Scene, at: Vec2) {
    s.place("acorn-post", "lighting/posts/tall-acorn", |s| {
        let batch = s.mat(Mat::Metal);
        batch.block(up(at, 0.2), Vec3::X, Vec3::new(0.42, 0.6, 0.42));
        batch.block(up(at, 0.65), Vec3::X, Vec3::new(0.24, 0.4, 0.24));
        batch.block(up(at, 2.3), Vec3::X, Vec3::new(0.13, 3.4, 0.13));
        batch.block(up(at, 4.04), Vec3::X, Vec3::new(0.3, 0.12, 0.3));
        s.mat(Mat::LampWhite).tuft(up(at, 4.38), Vec3::new(0.22, 0.32, 0.22));
        s.mat(Mat::Metal).cone(up(at, 4.62), 0.13, 0.16);
    });
}

/// What a player feels of a post or a lamp.
pub fn post(at: Vec2, half: f32, tall: f32) -> Wall {
    felt(at, Vec2::Y, [half * 2.0, half * 2.0, tall])
}

/// A vending machine with a lit front. It has no brand.
pub fn machine(s: &mut Scene, at: Vec2, y: f32, out: Vec2, rgb: u32) {
    s.place("vending-machine", "utilities/machines/vending", |s| {
        let (along, front) = (level(out), out.normalize());
        let (base, front) = (Vec3::new(at.x, y, at.y), Vec3::new(front.x, 0.0, front.y));
        s.tinted(rgb, |b| {
            b.block(base + Vec3::Y * 0.92, along, Vec3::new(0.84, 1.83, 0.74))
        });
        s.mat(Mat::LitGlass).block(
            base + front * 0.372 - along * 0.1 + Vec3::Y * 1.15,
            along,
            Vec3::new(0.5, 1.1, 0.02),
        );
        s.mat(Mat::Charcoal).block(
            base + front * 0.372 + along * 0.29 + Vec3::Y * 1.2,
            along,
            Vec3::new(0.14, 0.4, 0.024),
        );
        s.mat(Mat::Charcoal).block(
            base + front * 0.372 - along * 0.1 + Vec3::Y * 0.35,
            along,
            Vec3::new(0.5, 0.2, 0.024),
        );
    });
}
