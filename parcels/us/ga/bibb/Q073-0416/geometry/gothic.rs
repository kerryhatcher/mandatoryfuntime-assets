//! What the table of a house cannot say of this church: pointed windows, the rose, the timbers of the gable, the vents, the spire and the lamps.

use std::f32::consts::{FRAC_PI_4, SQRT_2, TAU};

use glam::Vec3;

use super::HOME;
use crate::city::{
    world::{
        home::On,
        parcels::st_joseph_church::shapes::{
            Ink::{self, C, M},
            *,
        },
    },
    *,
};

const STONE: Ink = C(0xdad6cb);
const WHITE: Ink = C(0xeceae3);
const GLASS: Ink = C(0x2c3440);
const SPIRE: Ink = C(0x7d6750);
/// The tower: its middle, half its width and its top over the floor.
const TOWER: [f32; 2] = [16.6, 4.2];
const HALF: f32 = 2.3;
const TOP: f32 = 14.0;

fn pointed(u: f32, half: f32, foot: f32, spring: f32) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(arch(u, half, spring, half * 1.4, 6))
        .chain([[u + half, foot]])
        .collect()
}

/// A pointed window with a frame of stone and a sill. Heights are over the floor.
fn lancet(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    let (foot, spring) = (HOME.floor + foot, HOME.floor + top - half * 1.4);
    poly(s, GLASS, f, &pointed(u, half, foot, spring), 0.03);
    band(
        s,
        STONE,
        f,
        &pointed(u, half - 0.01, foot, spring),
        &pointed(u, half + 0.1, foot, spring),
        [0.0, 0.07],
    );
    slab(s, LEAD, f, [u - 0.015, u + 0.015], [foot, spring + half], [0.03, 0.05]);
    slab(
        s,
        STONE,
        f,
        [u - half - 0.18, u + half + 0.18],
        [foot - 0.18, foot],
        [0.0, 0.12],
    );
}

pub fn draw(s: &mut Scene) {
    gable(s);
    sides(s);
    tower(s);
    lamps(s);
}

fn gable(s: &mut Scene) {
    let (f, y) = (HOME.face(On::Front(1.9)).0, HOME.floor);
    let middle = 8.1;
    for u in [4.2, 6.15, 8.1, 10.05, 12.0] {
        lancet(s, f, u, 0.33, [1.3, 2.5]);
    }
    slab(s, STONE, f, [2.6, 14.0], [y + 0.55, y + 0.75], [0.0, 0.06]);
    let rose = [middle, y + 5.7];
    disc(s, GLASS, f, rose, 0.8, 0.04);
    ring(s, STONE, f, rose, 0.8, 1.36, [0.0, 0.09]);
    for i in 0..12 {
        let (sin, cos) = (i as f32 * TAU / 12.0).sin_cos();
        disc(s, GLASS, f, [rose[0] + 1.08 * cos, rose[1] + 1.08 * sin], 0.17, 0.1);
    }
    lancet(s, f, middle, 0.36, [8.6, 9.7]);
    // Boards along the edges of the roof, the timbers that cross under its point, and the arch between them.
    let slope = |u: f32| y + 12.62 - (u - middle).abs() * 7.7 / 5.9;
    for way in [-1.0, 1.0] {
        let [low, high] = [middle + way * 6.2, middle].map(|u| [u, slope(u) - 0.12]);
        bar(s, WHITE, f, low, high, 0.3, [0.3, 0.42]);
        let count = 26;
        for i in 0..count {
            let u = middle + way * (2.7 + 3.3 * i as f32 / count as f32);
            slab(
                s,
                WHITE,
                f,
                [u - 0.035, u + 0.035],
                [slope(u) - 0.5, slope(u) - 0.28],
                [0.0, 0.3],
            );
        }
        let curve: Vec<[f32; 2]> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                [
                    middle + way * 2.5 * (1.0 - t),
                    y + 9.05 + 1.35 * (1.0 - (1.0 - t) * (1.0 - t)),
                ]
            })
            .collect();
        curve
            .windows(2)
            .for_each(|w| bar(s, WHITE, f, w[0], w[1], 0.2, [0.3, 0.42]));
    }
    slab(
        s,
        WHITE,
        f,
        [middle - 0.08, middle + 0.08],
        [y + 10.4, y + 12.4],
        [0.3, 0.41],
    );
    let p = HOME.site().at(2.1, 1.75);
    lathe(
        s,
        WHITE,
        [p.x, p.y],
        &[(y + 5.8, 0.62), (y + 6.9, 0.03)],
        4,
        HOME.at[2].to_radians() + FRAC_PI_4,
    );
}

/// The long walls, and the small vents in both slopes over them.
fn sides(s: &mut Scene) {
    let (left, flip) = HOME.face(On::Left(2.2));
    for v in [8.1, 11.1, 14.1, 17.1] {
        lancet(s, left, v * flip, 0.42, [1.4, 3.9]);
    }
    let y = HOME.floor;
    for (u, way) in [(4.9, -1.0), (11.3, 1.0)] {
        let (f, flip) = HOME.face(if way < 0.0 { On::Left(u) } else { On::Right(u) });
        let foot = y + 12.7 - (u - 8.1_f32).abs() * 7.7 / 5.9 - 0.02;
        let back = -0.9 * 5.9 / 7.7;
        for v in [3.4, 6.6, 9.8, 13.0, 16.2] {
            // The transept has the last two on the north side under its own roof.
            if way > 0.0 && v > 11.0 {
                continue;
            }
            let v = v * flip;
            let [a, b, c, end] = [
                f.p(v - 0.55, foot, 0.0),
                f.p(v + 0.55, foot, 0.0),
                f.p(v, foot + 0.9, 0.0),
                f.p(v, foot + 0.9, back),
            ];
            tri(s, STONE, [a, b, c], f.out);
            tri(s, C(0x5f646a), [a, c, end], Vec3::Y - f.right);
            tri(s, C(0x5f646a), [b, c, end], Vec3::Y + f.right);
        }
    }
    let ridge = HOME.site();
    ridge.cuboid(s, C(0x8f4a3c), [7.95, 8.25], [y + 12.6, y + 12.8], [1.5, 19.0]);
    ridge.cuboid(s, C(0x8f4a3c), [11.8, 19.0], [y + 7.93, y + 8.1], [15.02, 15.28]);
}

fn tower(s: &mut Scene) {
    let (y, [u, v]) = (HOME.floor, TOWER);
    let p = HOME.site().at(u, v);
    let turn = HOME.at[2].to_radians() + FRAC_PI_4;
    let round = |half: f32| half * SQRT_2;
    lathe(
        s,
        C(0x3b3f43),
        [p.x, p.y],
        &[
            (y + TOP - 0.25, round(HALF + 0.02)),
            (y + TOP - 0.05, round(HALF + 0.2)),
            (y + TOP + 0.1, round(HALF + 0.26)),
        ],
        4,
        turn,
    );
    lathe(
        s,
        SPIRE,
        [p.x, p.y],
        &[(y + TOP + 0.1, round(HALF + 0.26)), (y + 25.4, 0.1)],
        4,
        turn,
    );
    lathe(
        s,
        VERDIGRIS,
        [p.x, p.y],
        &[(y + 25.3, 0.14), (y + 25.7, 0.04), (y + 26.1, 0.03)],
        4,
        turn,
    );
    for (on, middle) in [
        (On::Front(v - HALF), u),
        (On::Right(u + HALF), v),
        (On::Back(v + HALF), u),
        (On::Left(u - HALF), v),
    ] {
        let (f, flip) = HOME.face(on);
        let u = middle * flip;
        // The open arch of the belfry, dark inside, and the brick round its head.
        let (foot, spring) = (y + 9.7, y + 11.0);
        poly(s, C(0x1b1d20), f, &pointed(u, 0.92, foot, spring), 0.02);
        band(
            s,
            C(0x7f3a2d),
            f,
            &pointed(u, 0.92, foot, spring),
            &pointed(u, 1.2, foot, spring),
            [0.0, 0.06],
        );
        slab(s, STONE, f, [u - 1.1, u + 1.1], [foot - 0.2, foot], [0.0, 0.14]);
        slab(s, STONE, f, [u - 0.16, u + 0.16], [y + 12.32, y + 12.7], [0.0, 0.1]);
        slab(
            s,
            C(0x7f3a2d),
            f,
            [u - HALF, u + HALF],
            [y + 13.2, y + 13.5],
            [0.0, 0.06],
        );
        // The nave hides what is lower on its side.
        if matches!(on, On::Left(_)) {
            continue;
        }
        for by in [-0.55, 0.55] {
            slab(
                s,
                GLASS,
                f,
                [u + by - 0.13, u + by + 0.13],
                [y + 7.3, y + 8.7],
                [0.0, 0.02],
            );
        }
        slab(s, STONE, f, [u - 0.95, u + 0.95], [y + 8.7, y + 8.88], [0.0, 0.08]);
        slab(s, STONE, f, [u - 0.95, u + 0.95], [y + 7.12, y + 7.3], [0.0, 0.08]);
        slab(s, STONE, f, [u - 1.5, u + 1.5], [y + 6.5, y + 6.68], [0.0, 0.08]);
        slab(s, GLASS, f, [u - 0.36, u + 0.36], [y + 4.3, y + 6.3], [0.0, 0.03]);
        slab(s, STONE, f, [u - 0.5, u + 0.5], [y + 4.12, y + 4.3], [0.0, 0.1]);
        // A gable with a four-leaved hole on each side of the spire.
        let foot = y + 16.6;
        let deep = -(foot - y - TOP) * HALF / 11.4;
        prism(
            s,
            WHITE,
            f,
            &[[u - 0.75, foot], [u + 0.75, foot], [u, foot + 2.5]],
            [deep - 0.7, deep + 0.32],
        );
        for [a, b] in [[-0.14, 0.0], [0.14, 0.0], [0.0, -0.14], [0.0, 0.14]] {
            disc(s, GLASS, f, [u + a, foot + 0.75 + b], 0.15, deep + 0.34);
        }
    }
    // The hood over the door, with a light of colored glass under it.
    let f = HOME.face(On::Front(v - HALF)).0;
    slab(s, GLASS, f, [u - 0.72, u + 0.72], [y + 2.6, y + 3.0], [0.0, 0.04]);
    band(
        s,
        C(0x5a4a3e),
        f,
        &[[u - 0.95, y + 2.95], [u, y + 3.3], [u + 0.95, y + 2.95]],
        &[[u - 1.15, y + 3.05], [u, y + 3.55], [u + 1.15, y + 3.05]],
        [0.0, 0.45],
    );
}

/// Black posts with a white globe at both sides of the walk, on feet of stone.
fn lamps(s: &mut Scene) {
    for u in [15.2, 19.0] {
        let p = HOME.site().at(u, -1.6);
        let y = HOME.floor + 0.1;
        lathe(
            s,
            M(Mat::Metal),
            [p.x, p.y],
            &[
                (y, 0.16),
                (y + 0.3, 0.12),
                (y + 0.4, 0.06),
                (y + 1.7, 0.05),
                (y + 1.8, 0.12),
                (y + 1.88, 0.12),
            ],
            8,
            0.0,
        );
        lathe(
            s,
            M(Mat::SignGlow),
            [p.x, p.y],
            &[
                (y + 1.88, 0.1),
                (y + 1.98, 0.2),
                (y + 2.12, 0.24),
                (y + 2.26, 0.2),
                (y + 2.36, 0.02),
            ],
            10,
            0.0,
        );
    }
}
