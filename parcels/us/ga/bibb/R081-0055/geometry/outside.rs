//! The outer walls: openings, frieze, piers, parapets, and the platform on Fifth Street.

use super::*;
use crate::city::world::outdoors::handrail;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    East,
    North,
    West,
}

/// An opening with a low arch: which side, its middle, half its width, its foot and its top.
type Opening = (Side, f32, f32, [f32; 2]);

/// Of the lofts, which can be seen through.
const UPPER: [Opening; 9] = [
    (Side::East, -6.03, 0.47, [0.34, 2.55]),
    (Side::East, -0.95, 0.5, [0.34, 2.55]),
    (Side::East, 0.84, 0.5, [0.34, 2.55]),
    (Side::North, 5.4, 0.5, [0.34, 2.55]),
    (Side::North, 11.6, 0.5, [0.34, 2.55]),
    (Side::North, 18.5, 0.5, [0.34, 2.55]),
    (Side::North, 20.2, 0.5, [0.34, 2.55]),
    (Side::West, -5.6, 0.5, [0.34, 2.55]),
    (Side::West, -1.9, 0.5, [0.34, 2.55]),
];
/// Of the floor at the platform's level.
const LOWER: [Opening; 7] = [
    (Side::East, -0.95, 0.5, [-4.3, -1.5]),
    (Side::East, 0.84, 0.5, [-4.3, -1.5]),
    (Side::North, 2.2, 0.5, [-4.3, -1.7]),
    (Side::North, 5.4, 0.5, [-4.3, -1.7]),
    (Side::North, 11.6, 0.5, [-4.3, -1.7]),
    (Side::North, 18.5, 0.5, [-4.3, -1.7]),
    (Side::North, 20.2, 0.5, [-4.3, -1.7]),
];
/// Filled with newer brick.
const FILLED: [Opening; 2] = [
    (Side::East, 5.98, 0.6, [0.3, 2.6]),
    (Side::North, 2.2, 0.5, [0.34, 2.55]),
];
/// The two freight doors: the middle and half the width.
const FREIGHT: [[f32; 2]; 2] = [[-3.46, 1.2], [3.58, 1.12]];
/// The door to the lofts: its middle, half its width, and the head of the door and of the glass over it.
pub const ENTRANCE: [f32; 4] = [-6.03, 0.55, -3.0, -1.45];

/// The platform: how far north and out it goes. The stair takes its outer part from `STAIR[0]` on.
const PLATFORM: [f32; 2] = [5.0, -2.8];
const STAIR: [f32; 2] = [0.3, 5.6];
/// Bricks along Poplar Street.
pub const BRICKS: [f32; 4] = [NORTH, 0.0, 14.4, WEST];

fn face(side: Side) -> Face {
    match side {
        Side::East => SITE.facing(0.0),
        Side::North => SITE.right(NORTH),
        Side::West => SITE.behind(WEST),
    }
}

pub fn build(m: &mut Model) {
    let half = THICK / 2.0;
    let holes = |side: Side, from: f32| {
        let mut holes: Vec<[f32; 4]> = UPPER
            .iter()
            .filter(|w| w.0 == side)
            .map(|w| [w.1 - w.2 - from, w.1 + w.2 - from, w.3[0], w.3[1]])
            .collect();
        if side == Side::East {
            holes.push([
                ENTRANCE[0] - ENTRANCE[1] - from,
                ENTRANCE[0] + ENTRANCE[1] - from,
                FIRST - 0.06,
                ENTRANCE[3],
            ]);
        }
        holes
    };
    m.wall(
        Mat::RedBrick,
        SITE.at(SOUTH, half),
        SITE.at(NORTH, half),
        THICK,
        FOOT,
        5.2,
        &holes(Side::East, SOUTH),
    );
    m.wall(
        Mat::RedBrick,
        SITE.at(NORTH - half, THICK),
        SITE.at(NORTH - half, WEST),
        THICK,
        FOOT,
        5.1,
        &holes(Side::North, THICK),
    );
    m.wall(
        Mat::RedBrick,
        SITE.at(SOUTH, WEST - half),
        SITE.at(NORTH - THICK, WEST - half),
        THICK,
        FOOT,
        4.55,
        &holes(Side::West, SOUTH),
    );
    m.wall(
        Mat::RedBrick,
        SITE.at(SOUTH + half, THICK),
        SITE.at(SOUTH + half, WEST - THICK),
        THICK,
        FOOT,
        4.3,
        &[],
    );
    // The south parapet: level, then down in a curve from the front, and lower again past the middle.
    let parts = 10;
    firm(m, Mat::RedBrick, [SOUTH, THICK, SOUTH + THICK, 3.4], [4.3, 5.2]);
    for i in 0..parts {
        let t = (i as f32 + 0.5) / parts as f32;
        let at = |i: usize| 3.4 + 1.6 * i as f32 / parts as f32;
        firm(
            m,
            Mat::RedBrick,
            [SOUTH, at(i), SOUTH + THICK, at(i + 1)],
            [4.3, 4.78 + 0.21 * (1.0 + (t * std::f32::consts::PI).cos())],
        );
    }
    firm(m, Mat::RedBrick, [SOUTH, 5.0, SOUTH + THICK, 18.9], [4.3, 4.78]);
    for (side, at, half, [low, high]) in UPPER {
        let (a, b) = (at - half, at + half);
        let plan = match side {
            Side::East => [a, 0.1, b, 0.12],
            Side::North => [NORTH - 0.12, a, NORTH - 0.1, b],
            Side::West => [a, WEST - 0.12, b, WEST - 0.1],
        };
        firm(m, Mat::ClearGlass, plan, [low, high]);
    }
    let [at, half, head, top] = ENTRANCE;
    firm(m, Mat::ClearGlass, [at - half, 0.1, at + half, 0.12], [head + 0.1, top]);
    firm(m, Mat::Cream, [at - half, 0.06, at + half, 0.16], [head, head + 0.1]);
    platform(m);
}

fn platform(m: &mut Model) {
    let ([north, out], [from, to]) = (PLATFORM, STAIR);
    let mat = Mat::Charcoal;
    m.floor(SITE.plan([SOUTH + 0.05, out, from, -0.02]), FIRST, 0.22, mat, mat);
    m.floor(SITE.plan([from, out + 1.25, north, -0.02]), FIRST, 0.22, mat, mat);
    m.floor(
        SITE.plan([ENTRANCE[0] - ENTRANCE[1], -0.02, ENTRANCE[0] + ENTRANCE[1], 0.35]),
        FIRST,
        0.1,
        mat,
        mat,
    );
    let middle = out + 0.62;
    let ground = map::ground(SITE.at(to, middle));
    m.ramp(
        SITE.at(to, middle),
        SITE.at(from, middle),
        1.15,
        ground,
        FIRST,
        0.05,
        mat,
        mat,
    );
    let count = 14;
    for i in 0..count {
        let at = |i: usize| to + (from - to) * i as f32 / count as f32;
        let y = ground + (FIRST - ground) * (i + 1) as f32 / count as f32;
        show(m, mat, [at(i + 1), middle - 0.57, at(i), middle + 0.57], [y - 0.04, y]);
    }
    // The end of the next building's loading dock, which fills the low south end under the platform.
    firm(
        m,
        Mat::Concrete,
        [SOUTH - 0.35, out - 0.1, -3.9, -0.02],
        [FOOT, FIRST - 0.23],
    );
    for v in [out + 0.02, out + 1.22] {
        handrail(m, SITE.at(to, v), SITE.at(from, v), [ground, FIRST], mat);
    }
    let level = [FIRST, FIRST];
    handrail(
        m,
        SITE.at(SOUTH + 0.1, out + 0.05),
        SITE.at(from, out + 0.05),
        level,
        mat,
    );
    handrail(
        m,
        SITE.at(SOUTH + 0.1, out + 0.05),
        SITE.at(SOUTH + 0.1, -0.05),
        level,
        mat,
    );
    handrail(
        m,
        SITE.at(north - 0.05, out + 1.3),
        SITE.at(north - 0.05, -0.05),
        level,
        mat,
    );
    // Thin cables under the rails.
    for i in 1..8 {
        let y = FIRST + 0.1 * i as f32;
        for r in [
            [SOUTH + 0.1, out + 0.045, from, out + 0.055],
            [SOUTH + 0.095, out + 0.05, SOUTH + 0.105, -0.05],
            [north - 0.055, out + 1.3, north - 0.045, -0.05],
        ] {
            show(m, mat, r, [y, y + 0.01]);
        }
    }
    for u in [SOUTH + 0.2, -3.6, from - 0.1] {
        firm(
            m,
            mat,
            [u - 0.06, out + 0.08, u + 0.06, out + 0.2],
            [FOOT, FIRST - 0.22],
        );
    }
    firm(
        m,
        mat,
        [north - 0.2, out + 1.35, north - 0.08, out + 1.47],
        [FOOT, FIRST - 0.22],
    );
}

pub fn draw(s: &mut Scene) {
    for (list, open) in [(&UPPER[..], true), (&LOWER[..], false)] {
        for &(side, at, half, y) in list {
            let u = if side == Side::West { -at } else { at };
            window(s, face(side), [u, half], y, open);
        }
    }
    for (side, at, half, [low, high]) in FILLED {
        let f = face(side);
        panel(s, C(0xb5552f), f, [at - half, at + half], [low, high], 0.025);
        poly(s, C(0xb5552f), f, &arch(at, half, high - 0.01, 0.16, 8), 0.025);
        head(s, f, [at, half], high);
        slab(
            s,
            M(Mat::Concrete),
            f,
            [at - half - 0.1, at + half + 0.1],
            [low - 0.14, low],
            [0.0, 0.08],
        );
    }
    let f = face(Side::East);
    let [at, half, _, top] = ENTRANCE;
    for x in [
        [at - half - 0.09, at - half + 0.03],
        [at + half - 0.03, at + half + 0.09],
    ] {
        slab(s, CREAM, f, x, [FIRST + 0.01, top + 0.08], [-0.13, 0.04]);
    }
    slab(
        s,
        CREAM,
        f,
        [at - half + 0.03, at + half - 0.03],
        [top - 0.03, top + 0.08],
        [-0.13, 0.04],
    );
    slab(s, CREAM, f, [at - 0.02, at + 0.02], [-2.9, top - 0.03], [-0.095, -0.06]);
    poly(s, CREAM, f, &arch(at, half + 0.09, top + 0.07, 0.15, 8), 0.03);
    head(s, f, [at, half + 0.06], top + 0.08);
    freight(s, f);
    // A sign painted on the bricks, and mostly gone.
    panel(s, C(0xc2ab9b), f, [5.5, 6.55], [-4.3, -1.5], 0.025);
    for (y, word) in [(-1.95, "ALL"), (-3.2, "ALL")] {
        s.letters(Mat::RedBrick, word, f.p(6.02, y, 0.04), f.right, f.out, 0.045);
    }
    slab(s, M(Mat::Concrete), f, [5.4, 6.65], [-4.44, -4.3], [0.0, 0.08]);
    // The door at the ground, and the mailboxes by the entrance.
    slab(s, C(0x3a2822), f, [5.25, 6.9], [-8.2, -5.75], [0.0, 0.05]);
    slab(s, C(0xb9b39d), f, [-7.7, -6.95], [-4.4, -3.6], [0.0, 0.3]);
    slab(s, M(Mat::Steel), f, [-5.35, -5.15], [-4.1, -3.6], [0.0, 0.06]);
    piers(s);
}

/// The boards in the freight doors are laid in a V.
fn freight(s: &mut Scene, f: Face) {
    let (door, line) = (C(0xc4bda3), C(0x9d977f));
    for (i, [at, half]) in FREIGHT.into_iter().enumerate() {
        let (low, top) = (FIRST + 0.02, -1.5);
        let split = if i == 0 { -3.4 } else { -3.0 };
        slab(
            s,
            CREAM,
            f,
            [at - half - 0.1, at + half + 0.1],
            [low, top + 0.06],
            [0.0, 0.03],
        );
        poly(s, CREAM, f, &arch(at, half + 0.1, top + 0.05, 0.22, 10), 0.03);
        head(s, f, [at, half + 0.08], top + 0.06);
        slab(s, door, f, [at - half, at + half], [split, top], [0.03, 0.06]);
        for k in 0..6 {
            let drop = split + 0.1 + k as f32 * 0.24;
            for way in [-1.0, 1.0] {
                bar(
                    s,
                    line,
                    f,
                    [at + way * 0.06, drop],
                    [at + way * (half - 0.1), (drop + half * 0.75).min(top - 0.05)],
                    0.025,
                    [0.06, 0.075],
                );
            }
        }
        for way in [-1.0, 1.0] {
            let (a, b) = (at + way * (half + 0.04) / 2.0, half / 2.0 - 0.05);
            let ink = if i == 0 { door } else { C(0x3a2822) };
            slab(s, ink, f, [a - b, a + b], [low, split - 0.06], [0.03, 0.08]);
            if i == 0 {
                for y in [[-5.0, -4.35], [-4.2, -3.6]] {
                    slab(s, line, f, [a - b + 0.12, a + b - 0.12], y, [0.08, 0.095]);
                }
            }
        }
    }
}

/// A window of two sashes in a painted frame, over a stone sill.
fn window(s: &mut Scene, f: Face, [u, half]: [f32; 2], [low, high]: [f32; 2], open: bool) {
    let back = if open { -0.14 } else { 0.0 };
    for x in [[u - half - 0.08, u - half + 0.04], [u + half - 0.04, u + half + 0.08]] {
        slab(s, CREAM, f, x, [low, high + 0.07], [back, 0.04]);
    }
    slab(
        s,
        CREAM,
        f,
        [u - half + 0.04, u + half - 0.04],
        [high - 0.04, high + 0.07],
        [back, 0.04],
    );
    slab(
        s,
        M(Mat::Concrete),
        f,
        [u - half - 0.14, u + half + 0.14],
        [low - 0.13, low + 0.02],
        [back, 0.09],
    );
    if !open {
        panel(s, M(Mat::Glass), f, [u - half, u + half], [low, high], 0.02);
    }
    let deep = if open { [-0.095, -0.05] } else { [0.022, 0.04] };
    slab(
        s,
        CREAM,
        f,
        [u - half + 0.04, u + half - 0.04],
        [(low + high) / 2.0 - 0.03, (low + high) / 2.0 + 0.03],
        deep,
    );
    slab(
        s,
        CREAM,
        f,
        [u - 0.014, u + 0.014],
        [low + 0.02, high - 0.04],
        [deep[0] + 0.005, deep[1] - 0.005],
    );
    poly(s, CREAM, f, &arch(u, half + 0.08, high + 0.06, 0.15, 8), 0.03);
    head(s, f, [u, half + 0.05], high + 0.07);
}

/// Bricks on end over an opening.
fn head(s: &mut Scene, f: Face, [u, half]: [f32; 2], y: f32) {
    band(
        s,
        BRICK,
        f,
        &arch(u, half + 0.03, y, 0.17, 8),
        &arch(u, half + 0.25, y, 0.42, 8),
        [0.0, 0.055],
    );
}

/// The piers, the courses between them, and the frieze under the edge of the roof.
fn piers(s: &mut Scene) {
    let sides: [(Face, &[f32], f32); 2] = [
        (face(Side::East), &[SOUTH + 0.35, NORTH - 0.35], 5.2),
        (face(Side::North), &[0.35, 7.75, 15.5, 23.25, WEST - 0.35], 5.1),
    ];
    for (i, (f, middles, top)) in sides.into_iter().enumerate() {
        for u in middles {
            slab(s, BRICK, f, [u - 0.35, u + 0.35], [FOOT, top - 0.9], [0.0, 0.1]);
        }
        let ends = [middles[0] - 0.35, middles[middles.len() - 1] + 0.35];
        for (k, y) in [-0.9, -0.62, -0.42, -0.22].into_iter().enumerate() {
            slab(
                s,
                BRICK,
                f,
                ends,
                [top + y, top + [-0.62, -0.42, -0.22, 0.0][k]],
                [0.0, 0.12 + 0.04 * k as f32],
            );
        }
        slab(
            s,
            C(0x5a3a33),
            f,
            [ends[0] - 0.02, ends[1] + 0.02],
            [top, top + 0.06],
            [-THICK - 0.02, 0.28],
        );
        for pair in middles.windows(2) {
            let (a, b) = (pair[0] + 0.35, pair[1] - 0.35);
            let count = ((b - a) / 1.5).round();
            let each = (b - a) / count;
            for k in 0..count as usize {
                let x = a + each * k as f32;
                panel(s, CREAM, f, [x + 0.42, x + each - 0.06], [top - 1.6, top - 0.95], 0.025);
                for r in [0.0, 0.26] {
                    slab(s, BRICK, f, [x + r, x + r + 0.13], [top - 1.75, top - 0.9], [0.0, 0.11]);
                }
            }
            slab(s, BRICK, f, [a, b], [top - 1.68, top - 1.6], [0.0, 0.07]);
            for y in [-1.05, 0.05] {
                slab(s, BRICK, f, [a, b], [y, y + 0.07], [0.0, 0.045]);
            }
        }
        if i == 0 {
            // What is left of a band of paint.
            panel(s, C(0x9a6557), f, [SOUTH + 0.7, NORTH - 0.7], [-0.95, 0.03], 0.025);
        }
    }
}
