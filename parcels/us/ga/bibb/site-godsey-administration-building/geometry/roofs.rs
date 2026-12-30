//! The slate roofs, with their gables, dormers, chimneys and crests of iron.

use super::walls::lancet;
use super::*;

/// A gable over the end of a wing, with a white coping, corbels at its feet, and a cross of leaves on top.
fn gable(s: &mut Scene, f: Face, half: f32, eave: f32, ridge: f32) {
    let lift = 0.28;
    prism(
        s,
        BRICK,
        f,
        &[
            [-half, eave - 0.01],
            [half, eave - 0.01],
            [half, eave + lift],
            [0.0, ridge + lift],
            [-half, eave + lift],
        ],
        [-0.4, 0.0],
    );
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [way * (half + 0.15), eave + lift - 0.1],
            [0.0, ridge + lift + 0.08],
            0.32,
            [-0.45, 0.16],
        );
        slab(
            s,
            WHITE,
            f,
            [way * half - 0.34, way * half + 0.34],
            [eave - 0.75, eave + lift],
            [-0.42, 0.24],
        );
        slab(
            s,
            WHITE,
            f,
            [way * half - 0.44, way * half + 0.44],
            [eave + lift, eave + lift + 0.12],
            [-0.45, 0.32],
        );
    }
    finial(s, f.p(0.0, ridge + 0.4, -0.12), 1.9);
}

/// A leafy cross on a stem.
pub fn finial(s: &mut Scene, at: Vec3, high: f32) {
    lathe(
        s,
        WHITE,
        [at.x, at.z],
        &[
            (at.y, 0.2),
            (at.y + high * 0.15, 0.12),
            (at.y + high * 0.4, 0.1),
            (at.y + high * 0.45, 0.2),
            (at.y + high * 0.5, 0.09),
            (at.y + high * 0.85, 0.08),
            (at.y + high, 0.02),
        ],
        8,
        0.0,
    );
    let y = at.y + high * 0.68;
    for (x, z) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        ink(s, WHITE, |batch| {
            batch.tuft(
                Vec3::new(at.x + x * high * 0.13, y, at.z + z * high * 0.13),
                Vec3::splat(high * 0.085),
            )
        });
    }
}

/// The slopes of a roof whose ridge runs along z.
fn slopes(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], eave: f32, ridge: f32) {
    let x = (x0 + x1) / 2.0;
    let above = Vec3::new(x, 300.0, (z0 + z1) / 2.0);
    for (edge, way) in [(x0, -1.0), (x1, 1.0)] {
        let lip = edge + way * 0.3;
        let low = eave + 0.02;
        sheet3(
            s,
            SLATE,
            &[
                Vec3::new(lip, low, z0),
                Vec3::new(lip, low, z1),
                Vec3::new(x, ridge, z1),
                Vec3::new(x, ridge, z0),
            ],
            above,
        );
    }
}

/// White eaves with small blocks under them.
pub fn eaves(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], v: f32) {
    slab(s, WHITE, f, [u0, u1], [v - 0.95, v - 0.75], [0.0, 0.1]);
    slab(s, WHITE, f, [u0, u1], [v - 0.25, v], [0.0, 0.42]);
    let count = ((u1 - u0) / 0.42).max(1.0) as usize;
    for i in 0..=count {
        let u = u0 + 0.1 + (u1 - u0 - 0.2) * i as f32 / count as f32;
        slab(s, WHITE, f, [u - 0.09, u + 0.09], [v - 0.75, v - 0.25], [0.0, 0.24]);
    }
}

/// A white dormer with a pointed window under a steep gable.
fn dormer(s: &mut Scene, f: Face, u: f32, foot: f32, deep: f32) {
    let f = f.moved(u, 0.0, 0.0);
    slab(s, WHITE, f, [-0.72, 0.72], [foot, foot + 1.9], [-deep, 0.0]);
    prism(
        s,
        WHITE,
        f,
        &[[-0.72, foot + 1.89], [0.72, foot + 1.89], [0.0, foot + 3.35]],
        [-deep, 0.0],
    );
    lancet(s, f.moved(0.0, 0.0, 0.01), 0.0, 0.38, [foot + 0.3, foot + 2.2]);
    let above = f.p(0.0, 300.0, 0.0);
    for way in [-1.0, 1.0] {
        sheet3(
            s,
            SLATE,
            &[
                f.p(way * 1.0, foot + 1.5, 0.15),
                f.p(way * 1.0, foot + 1.5, -deep),
                f.p(0.0, foot + 3.55, -deep),
                f.p(0.0, foot + 3.55, 0.15),
            ],
            above,
        );
        bar(
            s,
            WHITE,
            f,
            [way * 1.05, foot + 1.42],
            [0.0, foot + 3.6],
            0.2,
            [0.02, 0.24],
        );
    }
    let top = f.p(0.0, foot + 3.6, 0.1);
    lathe(
        s,
        WHITE,
        [top.x, top.z],
        &[
            (top.y, 0.1),
            (top.y + 0.35, 0.05),
            (top.y + 0.4, 0.13),
            (top.y + 0.55, 0.03),
        ],
        6,
        0.0,
    );
}

/// A low crest of iron along the edge of a flat roof.
pub fn crest(s: &mut Scene, a: Vec3, b: Vec3, high: f32) {
    let way = (b - a).normalize();
    let out = way.cross(Vec3::Y);
    let f = Face::new(a, if out.length() > 0.5 { out } else { Vec3::Z });
    let long = a.distance(b) * f.right.dot(way).signum();
    let span = |p: f32, q: f32| [(p * long).min(q * long), (p * long).max(q * long)];
    slab(s, WHITE, f, span(0.0, 1.0), [0.0, 0.05], [-0.025, 0.025]);
    slab(
        s,
        WHITE,
        f,
        span(0.0, 1.0),
        [high * 0.55, high * 0.55 + 0.035],
        [-0.02, 0.02],
    );
    let count = (a.distance(b) / 0.3).max(1.0) as usize;
    for i in 0..=count {
        let u = long * i as f32 / count as f32;
        let tall = if i % 2 == 0 { high } else { high * 0.75 };
        slab(s, WHITE, f, [u - 0.018, u + 0.018], [0.05, tall], [-0.018, 0.018]);
        prism(
            s,
            WHITE,
            f,
            &[[u - 0.06, tall], [u, tall - 0.07], [u + 0.06, tall], [u, tall + 0.1]],
            [-0.015, 0.015],
        );
    }
}

fn chimney(s: &mut Scene, [x, z]: [f32; 2], top: f32) {
    cube(s, BRICK, [x - 0.65, x + 0.65], [DECK - 5.0, top], [z - 0.45, z + 0.45]);
    cube(
        s,
        DARK_BRICK,
        [x - 0.75, x + 0.75],
        [top - 0.75, top - 0.6],
        [z - 0.55, z + 0.55],
    );
    cube(s, DARK_BRICK, [x - 0.8, x + 0.8], [top - 0.2, top], [z - 0.6, z + 0.6]);
}

pub fn draw(s: &mut Scene) {
    let (nw, sw, se) = (59.9, 57.0, 57.05);
    slopes(
        s,
        [NORTH_WEST[0], NORTH_WEST[1] + 0.1, NORTH_WEST[2], NORTH_WEST[3]],
        NORTH_WEST_EAVES,
        nw,
    );
    slopes(
        s,
        [SOUTH_WEST[0], SOUTH_WEST[1], SOUTH_WEST[2], SOUTH_WEST[3] - 0.1],
        EAVES,
        sw,
    );
    slopes(
        s,
        [SOUTH_EAST[0], SOUTH_EAST[1], SOUTH_EAST[2], SOUTH_EAST[3] - 0.1],
        EAVES,
        se,
    );
    gable(s, side(NORTH_WEST, Vec3::NEG_Z), 3.8, NORTH_WEST_EAVES, nw);
    gable(s, side(NORTH_WEST, Vec3::Z), 3.8, NORTH_WEST_EAVES, nw);
    gable(s, side(SOUTH_WEST, Vec3::Z), 3.9, EAVES, sw);
    gable(s, side(SOUTH_EAST, Vec3::Z), 4.0, EAVES, se);

    // The flat roof in the middle, and the steep slopes up to it from the north and the south.
    let (north, south) = (1618.0, 1630.0);
    let above = Vec3::new(-1129.0, 300.0, 1624.0);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    sheet3(
        s,
        C(0x6d6f72),
        &[
            at(-1138.4, DECK, north),
            at(-1119.0, DECK, north),
            at(-1119.0, DECK, south),
            at(-1138.4, DECK, south),
        ],
        above,
    );
    for (low, high) in [(MIDDLE[1] - 0.35, north), (MIDDLE[3] + 0.35, south)] {
        sheet3(
            s,
            SLATE,
            &[
                at(-1136.4, EAVES + 0.02, low),
                at(-1120.8, EAVES + 0.02, low),
                at(-1120.8, DECK, high),
                at(-1136.4, DECK, high),
            ],
            above,
        );
    }
    crest(s, at(-1137.4, DECK, north + 0.1), at(-1121.2, DECK, north + 0.1), 0.75);
    crest(s, at(-1136.9, DECK, south - 0.1), at(-1120.9, DECK, south - 0.1), 0.75);

    // The gable over the north door, whose roof runs back into the slope.
    let x = (NORTH_BAY[0] + NORTH_BAY[2]) / 2.0;
    let half = (NORTH_BAY[2] - NORTH_BAY[0]) / 2.0;
    let top = 55.5;
    for way in [-1.0, 1.0] {
        sheet3(
            s,
            SLATE,
            &[
                at(x + way * (half + 0.25), EAVES + 0.02, NORTH_BAY[1] + 0.1),
                at(x + way * (half + 0.25), EAVES + 0.02, 1615.6),
                at(x, top, 1617.7),
                at(x, top, NORTH_BAY[1] + 0.1),
            ],
            above,
        );
    }
    gable(s, side(NORTH_BAY, Vec3::NEG_Z), half, EAVES, top);

    let span = |f: Face, x0: f32, x1: f32| {
        let (a, b) = ((x0 - f.at.x) * f.right.x, (x1 - f.at.x) * f.right.x);
        [a.min(b), a.max(b)]
    };
    let f = side(MIDDLE, Vec3::NEG_Z);
    for (x0, x1, dormer_at) in [(-1136.4, -1132.5, -1134.4), (-1126.1, -1120.9, -1123.7)] {
        eaves(s, f, span(f, x0, x1), EAVES);
        dormer(s, f, (dormer_at - f.at.x) * f.right.x, EAVES + 0.05, 1.7);
    }
    let f = side(MIDDLE, Vec3::Z);
    for (x0, x1, dormer_at) in [(-1134.2, -1131.8, -1133.0), (-1125.7, -1123.5, -1124.5)] {
        eaves(s, f, span(f, x0, x1), EAVES);
        dormer(s, f, (dormer_at - f.at.x) * f.right.x, EAVES + 0.05, 1.7);
    }
    let f = side(SOUTH_EAST, Vec3::X);
    let half = (SOUTH_EAST[3] - SOUTH_EAST[1]) / 2.0;
    eaves(s, f, [-half + 0.5, half - 0.1], EAVES);
    for z in [1624.4, 1630.4] {
        dormer(s, f, (z - f.at.z) * f.right.z, EAVES + 0.05, 2.0);
    }
    let f = side(NORTH_WEST, Vec3::NEG_X);
    let u = (1617.4 - f.at.z) * f.right.z;
    eaves(s, f, [u - 3.0, u + 3.6], NORTH_WEST_EAVES);
    dormer(s, f, u, NORTH_WEST_EAVES + 0.05, 2.0);
    // The bay beside the small tower has a roof of its own that leans on the wing.
    let [x0, z0, x1, z1] = WEST_BAY;
    let (low, high) = (NORTH_WEST_EAVES + 0.02, 57.2);
    sheet3(
        s,
        SLATE,
        &[
            at(x0 - 0.2, low, z0 - 0.2),
            at(x0 - 0.2, low, z1),
            at(x1 + 1.9, high, z1),
            at(x1 + 1.9, high, z0 - 0.2),
        ],
        above,
    );
    tri(
        s,
        BRICK,
        [
            at(x0 - 0.1, low, z0),
            at(x1 + 1.9, high - 0.05, z0),
            at(x1 + 1.9, low, z0),
        ],
        Vec3::NEG_Z,
    );

    for (at, top) in [
        ([-1134.0, 1629.4], 58.9),
        ([-1123.0, 1629.4], 58.9),
        ([-1135.6, 1620.4], 59.2),
        ([-1125.4, 1621.2], 59.2),
    ] {
        chimney(s, at, top);
    }
}
