// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
use std::{collections::HashMap, f32::consts::TAU};
/// Something between 0 and 1 for each point of a grid, the same each time.
fn dot_at(p: IVec3, seed: u32) -> f32 {
    let mut n = (p.x as u32).wrapping_mul(0x8DA6_B343)
        ^ (p.y as u32).wrapping_mul(0xD816_3841)
        ^ (p.z as u32).wrapping_mul(0xCB1A_B31F)
        ^ seed.wrapping_mul(0x9E37_79B9);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    ((n ^ (n >> 15)) & 0xFFFF) as f32 / 65535.0
}

/// Smooth noise from 0 to 1.
pub fn noise(p: Vec3, seed: u32) -> f32 {
    let (cell, f) = (p.floor(), p - p.floor());
    let u = f * f * (3.0 - 2.0 * f);
    let mut sum = 0.0;
    for k in 0..8 {
        let corner = IVec3::new(k & 1, k >> 1 & 1, k >> 2);
        let share = Vec3::select(
            BVec3::new(corner.x == 1, corner.y == 1, corner.z == 1),
            u,
            1.0 - u,
        );
        sum += dot_at(cell.as_ivec3() + corner, seed) * share.x * share.y * share.z;
    }
    sum
}

/// A ball of 128 faces.
static BALL: LazyLock<(Vec<Vec3>, Vec<u32>)> = LazyLock::new(|| {
    let mut faces: Vec<[Vec3; 3]> = Vec::new();
    for (x, y, z) in (0..8).map(|k| {
        (
            if k & 1 == 0 { Vec3::X } else { Vec3::NEG_X },
            if k & 2 == 0 { Vec3::Y } else { Vec3::NEG_Y },
            if k & 4 == 0 { Vec3::Z } else { Vec3::NEG_Z },
        )
    }) {
        faces.push(if x.cross(y).dot(z) > 0.0 {
            [x, y, z]
        } else {
            [x, z, y]
        });
    }
    for _ in 0..2 {
        faces = faces
            .iter()
            .flat_map(|&[a, b, c]| {
                let [ab, bc, ca] = [
                    (a + b).normalize(),
                    (b + c).normalize(),
                    (c + a).normalize(),
                ];
                [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
            })
            .collect();
    }
    let (mut corners, mut known) = (Vec::new(), HashMap::new());
    let index = faces.iter().flatten().map(|p| {
        *known
            .entry((*p * 1000.0).round().as_ivec3())
            .or_insert_with(|| {
                corners.push(*p);
                corners.len() as u32 - 1
            })
    });
    let index = index.collect();
    (corners, index)
});

/// The normal of each corner, as the mean of its faces.
fn smooth(places: &[Vec3], faces: &[u32]) -> Vec<Vec3> {
    let mut normals = vec![Vec3::ZERO; places.len()];
    for t in faces.chunks(3) {
        let [a, b, c] = [0, 1, 2].map(|i| places[t[i] as usize]);
        let area = (b - a).cross(c - a);
        t.iter().for_each(|&i| normals[i as usize] += area);
    }
    normals
        .into_iter()
        .map(|n| n.normalize_or(Vec3::Y))
        .collect()
}

/// A field stone: a ball from which flat pieces have broken off, with a rough skin. It stays within `radii`.
pub fn stone(batch: &mut Batch, at: Vec3, radii: Vec3, seed: u32) {
    let (ball, faces) = &*BALL;
    let any = |k: i32| dot_at(IVec3::new(k, 7, 3), seed);
    let cuts: Vec<(Vec3, f32)> = (0..7)
        .map(|k| {
            (
                Vec3::new(
                    any(k * 3) - 0.5,
                    (any(k * 3 + 1) - 0.4) * 0.9,
                    any(k * 3 + 2) - 0.5,
                )
                .normalize_or(Vec3::Y),
                0.62 + 0.28 * any(k + 40),
            )
        })
        .collect();
    let places: Vec<Vec3> = ball
        .iter()
        .map(|&p| {
            let whole = cuts
                .iter()
                .fold(1.0_f32, |least, (n, d)| least.min(d / p.dot(*n).max(0.01)));
            at + p * radii * (whole * (0.94 + 0.12 * noise(p * 2.7 + 9.0, seed))).min(1.0)
        })
        .collect();
    let normals = smooth(&places, faces);
    batch.net(places.into_iter().zip(normals), faces.iter().copied());
}

/// A stone in the face of a wall: `size` is along the wall, up, and out from it. Its edges are broken, and it has no back.
pub fn set_stone(batch: &mut Batch, at: Vec3, along: Vec3, out: Vec3, size: Vec3, seed: u32) {
    let any = |k: i32| dot_at(IVec3::new(k, 1, 5), seed) - 0.5;
    let ring = |share: f32, forward: f32, from: i32| {
        (0..6).map(move |k| {
            let turn = (k as f32 + 0.5 + any(from + k) * 0.5) * TAU / 6.0;
            // Between a circle and a square.
            let (x, y) = (turn.cos(), turn.sin());
            let square = 1.0 / x.abs().max(y.abs()).max(0.72);
            along * x * square * size.x * 0.5 * share
                + Vec3::Y * y * square * size.y * 0.5 * share
                + out * (forward + any(from + k + 9) * 0.12) * size.z
        })
    };
    let mut places: Vec<Vec3> = ring(1.0, 0.0, 0)
        .chain(ring(0.96, 0.62, 20))
        .chain(ring(0.62, 0.95, 40))
        .map(|p| at + p)
        .collect();
    places.push(at + out * size.z * (1.0 + any(70) * 0.2));
    let mut faces = Vec::new();
    for k in 0..6u32 {
        let next = (k + 1) % 6;
        for low in [0, 6] {
            faces.extend([
                low + k,
                low + next,
                low + 6 + k,
                low + next,
                low + 6 + next,
                low + 6 + k,
            ]);
        }
        faces.extend([12 + k, 12 + next, 18]);
    }
    if along.cross(Vec3::Y).dot(out) < 0.0 {
        faces.chunks_mut(3).for_each(|t| t.swap(1, 2));
    }
    let normals = smooth(&places, &faces);
    batch.net(places.into_iter().zip(normals), faces);
}

/// A round stem or branch through some places, each with its radius.
pub fn limb(batch: &mut Batch, line: &[(Vec3, f32)], sides: u32) {
    let mut corners = Vec::new();
    for (i, &(at, radius)) in line.iter().enumerate() {
        let along = (line[(i + 1).min(line.len() - 1)].0 - line[i.saturating_sub(1)].0)
            .normalize_or(Vec3::Y);
        let right = (if along.x.abs() > 0.9 {
            Vec3::Z
        } else {
            Vec3::X
        })
        .cross(along)
        .normalize();
        let ahead = along.cross(right);
        corners.extend((0..sides).map(|k| {
            let turn = k as f32 * TAU / sides as f32;
            let out = right * turn.cos() + ahead * turn.sin();
            (at + out * radius, out)
        }));
    }
    let faces = (0..line.len() as u32 - 1).flat_map(|i| {
        (0..sides).flat_map(move |k| {
            let next = (k + 1) % sides;
            let (a, b, c, d) = (
                i * sides + k,
                i * sides + next,
                (i + 1) * sides + k,
                (i + 1) * sides + next,
            );
            [a, b, c, b, d, c]
        })
    });
    batch.net(corners, faces);
}

/// The trunk of a tree, wider at its foot and never quite straight.
pub fn trunk(batch: &mut Batch, foot: Vec3, height: f32, radius: f32, seed: u32) {
    let line: Vec<(Vec3, f32)> = (0..=6)
        .map(|i| {
            let share = i as f32 / 6.0;
            let bend = Vec3::new(
                noise(Vec3::new(share * 2.0, 0.0, 0.0), seed) - 0.5,
                0.0,
                noise(Vec3::new(share * 2.0, 5.0, 0.0), seed) - 0.5,
            ) * share
                * height
                * 0.09;
            (
                foot + Vec3::Y * height * share + bend,
                radius * (1.0 - 0.45 * share + 0.9 * (1.0 - share * 6.0).max(0.0)),
            )
        })
        .collect();
    limb(batch, &line, 9);
}

/// One leaf, folded a little along its middle. The light falls on it as `lit` says, so that a crown looks round.
pub fn leaf(batch: &mut Batch, at: Vec3, along: Vec3, side: Vec3, lit: Vec3, long: f32, wide: f32) {
    let fold = side.cross(along) * wide * 0.18;
    let corners = [
        at,
        at + along * long * 0.45 + side * wide / 2.0 + fold,
        at + along * long,
        at + along * long * 0.45 - side * wide / 2.0 + fold,
    ];
    batch.net(corners.map(|p| (p, lit)), [0, 1, 2, 0, 2, 3]);
}

/// A blade of grass or a long narrow leaf that bends over: 5 corners.
pub fn blade(batch: &mut Batch, foot: Vec3, way: Vec2, long: f32, wide: f32, bend: f32) {
    let (over, side) = (
        Vec3::new(way.x, 0.0, way.y),
        Vec3::new(-way.y, 0.0, way.x) * wide / 2.0,
    );
    let half = foot + (Vec3::Y * (1.0 - bend * 0.25) + over * bend * 0.35) * long * 0.55;
    let tip = foot + (Vec3::Y * (1.0 - bend * 0.7) + over * bend) * long;
    let lit = (Vec3::Y + over * 0.35).normalize();
    batch.net(
        [
            foot - side,
            foot + side,
            half - side * 0.8,
            half + side * 0.8,
            tip,
        ]
        .map(|p| (p, lit)),
        [0, 1, 2, 1, 3, 2, 2, 3, 4],
    );
}

/// The stretches of a line `wide` metres across, each with the way it goes. They meet at the bends without lying over each other, so that each can
/// have bricks that lie its own way.
pub fn ribbon(line: &[Vec2], wide: f32) -> Vec<(Vec2, Vec<[f32; 2]>)> {
    let edge = |i: usize| {
        let before = (line[i] - line[i.saturating_sub(1)]).normalize_or_zero();
        let after = (line[(i + 1).min(line.len() - 1)] - line[i]).normalize_or_zero();
        let along = (before + after).normalize_or(after);
        let near = if after == Vec2::ZERO { before } else { after };
        along.perp() * wide / 2.0 / along.dot(near).max(0.4)
    };
    (0..line.len() - 1)
        .map(|i| {
            let (a, b, from, to) = (line[i], line[i + 1], edge(i), edge(i + 1));
            (
                (b - a).normalize(),
                vec![
                    (a - from).into(),
                    (b - to).into(),
                    (b + to).into(),
                    (a + from).into(),
                ],
            )
        })
        .collect()
}

/// How far a place is along a line, in metres, and how far to one side of it.
pub fn along(line: &[Vec2], p: Vec2) -> [f32; 2] {
    let (mut best, mut before) = ((f32::MAX, [0.0; 2]), 0.0);
    for w in line.windows(2) {
        let (long, way) = (w[0].distance(w[1]), (w[1] - w[0]).normalize());
        let on = (p - w[0]).dot(way).clamp(0.0, long);
        let off = p - w[0] - way * on;
        if off.length() < best.0 {
            best = (
                off.length(),
                [before + on, off.length() * way.perp().dot(off).signum()],
            );
        }
        before += long;
    }
    best.1
}

impl Scene {
    /// A walk whose bricks turn with it.
    pub fn lay_real(
        &mut self,
        tile: IVec2,
        mat: Mat,
        rgb: [f32; 3],
        line: &[Vec2],
        wide: f32,
        layer: i32,
    ) {
        for (way, plan) in ribbon(line, wide) {
            self.lay(tile, mat, &plan, layer);
            self.real(mat, rgb, way, |_| {});
        }
    }
}
