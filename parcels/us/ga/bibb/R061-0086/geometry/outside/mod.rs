//! What is outside on the west: the way in at the north-west door with its steps, ramp and rails, the playground, the yards of the
//! machines, the retaining wall, and the brick steps up to the side door.
//!
//! Places are `a` and `b` as in the rest of the church. Heights here are above the lab's floor, as the ground's are.

mod entry;
mod playground;
mod yards;

use std::sync::LazyLock;

use super::*;
use crate::city::world::{
    kit::Model,
    outdoors::{self, up},
    yard,
};

/// A place as `a`, `b` and a height.
type Place = [f32; 3];

const GALVANISED: u32 = 0x9da3a6;
const FENCE: u32 = 0x1f3d2b;

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    entry::build(&mut m);
    playground::build(&mut m);
    yards::build(&mut m);
    m
});

pub fn draw(s: &mut Scene) {
    MODEL.draw(s);
    entry::draw(s);
    playground::draw(s);
    yards::draw(s);
}

/// Where the ground is cut away: the yard of the sanctuary's machines, and the gap behind the retaining wall.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    yards::cellars()
}

/// Brick, concrete and bark that lie on the ground: the material, the layer and the outline.
pub fn paint(s: &mut Scene, tile: IVec2) {
    let area = bounds(&outline([67.0, 120.0, 31.0, 45.0]));
    let (low, high) = (tile.as_vec2() * map::TILE, (tile + 1).as_vec2() * map::TILE);
    if area[0] > high.x || area[2] < low.x || area[1] > high.y || area[3] < low.y {
        return;
    }
    let boxes = entry::PAVED.iter().chain(playground::PAVED).chain(yards::PAVED);
    for &(mat, layer, plan) in boxes {
        s.paint_in(tile, mat, &outline(plan), layer);
    }
}

fn at([a, b, y]: Place) -> Vec3 {
    let p = place(a, b);
    Vec3::new(p.x, y, p.y)
}

/// A straight bar of any slope.
fn bar(s: &mut Scene, rgb: u32, from: Vec3, to: Vec3, thick: f32) {
    let along = (to - from).normalize();
    let above = if along.y.abs() > 0.99 {
        flat(BACK)
    } else {
        (Vec3::Y - along * along.y).normalize()
    };
    s.tinted(rgb, |batch| {
        batch.tilted_block(
            (from + to) / 2.0,
            along,
            above,
            Vec3::new(from.distance(to), thick, thick),
        )
    });
}

/// A rail along a path from `from` to `to`, whose heights are those of the path: a bar on top, a second one to hold on to, one at the
/// foot, and thin uprights between posts.
fn railing(s: &mut Scene, rgb: u32, from: Place, to: Place) {
    let (from, to) = (at(from), at(to));
    let long = from.xz().distance(to.xz());
    for (y, thick) in [(0.95, 0.05), (0.74, 0.042), (0.12, 0.035)] {
        bar(s, rgb, from + Vec3::Y * y, to + Vec3::Y * y, thick);
    }
    let posts = (long / 1.6).ceil().max(1.0) as usize;
    for i in 0..=posts {
        let p = from.lerp(to, i as f32 / posts as f32);
        bar(s, rgb, p - Vec3::Y * 0.12, p + Vec3::Y * 0.95, 0.046);
    }
    let count = (long / 0.13) as usize;
    for i in 1..count {
        let p = from.lerp(to, i as f32 / count as f32);
        bar(s, rgb, p + Vec3::Y * 0.12, p + Vec3::Y * 0.93, 0.016);
    }
}

/// What a player feels of such a rail.
fn hold(m: &mut Model, from: Place, to: Place) {
    let (from, to) = (at(from), at(to));
    let parts = (from.xz().distance(to.xz()) / 0.5).ceil().max(1.0) as usize;
    for i in 0..parts {
        let (p, q) = (
            from.lerp(to, i as f32 / parts as f32),
            from.lerp(to, (i + 1) as f32 / parts as f32),
        );
        m.edge(p.xz(), q.xz(), 0.05, p.y.min(q.y) - 0.1, p.y.max(q.y) + 0.98);
    }
}

/// A brick wall with a coping, from one place to the next.
fn brick_wall(m: &mut Model, line: &[[f32; 2]], foot: f32, top: f32) {
    for ends in line.windows(2) {
        let [p, q] = [ends[0], ends[1]].map(|[a, b]| place(a, b));
        let on = (q - p).normalize() * 0.125;
        m.solid(Mat::RedBrick, Model::band(p - on, q + on, 0.25), foot, top - 0.07);
        m.show(
            Mat::Stone,
            Model::band(p - on * 1.2, q + on * 1.2, 0.31),
            top - 0.07,
            top,
        );
    }
}

/// A black lantern on the brick beside a door on the west, on its curved arm.
fn wall_lantern(s: &mut Scene, a: f32, face: f32, y: f32) {
    let west = flat(BACK.perp());
    let foot = at([a, face, y]);
    s.mat(Mat::Metal)
        .block(foot + west * 0.02, flat(BACK), Vec3::new(0.09, 0.3, 0.04));
    bar(
        s,
        0x141416,
        foot + west * 0.02 - Vec3::Y * 0.1,
        foot + west * 0.2 + Vec3::Y * 0.02,
        0.03,
    );
    let lamp = foot + west * 0.2 + Vec3::Y * 0.24;
    s.mat(Mat::SignGlow).block(lamp, flat(BACK), Vec3::new(0.15, 0.3, 0.15));
    for (x, z) in [(-0.08, -0.08), (0.08, -0.08), (0.08, 0.08), (-0.08, 0.08)] {
        s.mat(Mat::Metal).block(
            lamp + flat(BACK) * x + west * z,
            flat(BACK),
            Vec3::new(0.02, 0.36, 0.02),
        );
    }
    s.mat(Mat::Metal)
        .block(lamp - Vec3::Y * 0.18, flat(BACK), Vec3::new(0.19, 0.04, 0.19));
    s.mat(Mat::Metal).cone(lamp + Vec3::Y * 0.17, 0.15, 0.17);
}

/// The white frame round a door in a wall that looks west: posts, a beam and a cornice.
fn door_frame(m: &mut Model, middle: f32, half: f32, face: f32, foot: f32, top: f32) {
    let mut part = |a0: f32, a1: f32, out: f32, low: f32, high: f32| {
        m.solid(
            Mat::Putty,
            outline([middle + a0, middle + a1, face - 0.01, face + out]),
            low,
            high,
        )
    };
    part(-half - 0.26, -half, 0.14, foot, top);
    part(half, half + 0.26, 0.14, foot, top);
    part(-half - 0.3, half + 0.3, 0.18, top, top + 0.32);
    part(-half - 0.42, half + 0.42, 0.32, top + 0.32, top + 0.44);
}

/// A crape myrtle without leaves: a few smooth trunks that part near the ground, and thin branches.
fn myrtle(s: &mut Scene, a: f32, b: f32, tall: f32) {
    let foot = up(place(a, b), -0.1);
    for i in 0..5 {
        let way = Quat::from_rotation_y(i as f32 * 1.26 + a) * Vec3::X;
        let fork = foot + way * tall * 0.13 + Vec3::Y * tall * 0.42;
        bar(s, 0x9a6b4c, foot + way * 0.1, fork, 0.095);
        for k in 0..3 {
            let side = Quat::from_rotation_y(i as f32 * 1.26 + a + (k as f32 - 1.0) * 0.8) * Vec3::X;
            let end = fork + side * tall * 0.2 + Vec3::Y * tall * (0.36 + 0.06 * k as f32);
            bar(s, 0x8a6249, fork, end, 0.045);
            for turn in [-0.7, 0.7] {
                let twig = Quat::from_rotation_y(turn) * side;
                bar(s, 0x7d6252, end, end + twig * tall * 0.1 + Vec3::Y * tall * 0.12, 0.022);
            }
        }
    }
}

fn shrub_felt(m: &mut Model, a: f32, b: f32, size: f32) {
    let wall = outdoors::bush(place(a, b), size);
    m.felt.push((wall.plan, wall.low, wall.high));
}
