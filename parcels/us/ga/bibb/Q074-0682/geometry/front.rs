//! What is seen of it.

use super::*;

const BRICK: Ink = C(0x6e3a30);
const DARK: Ink = C(0x552c25);
const WHITE: Ink = C(0xd2cdc0);
const FRAME: Ink = C(0xb9ab8c);
const GLASS: Ink = C(0x3c464e);
const BLACK: Ink = C(0x2b2c2e);
const ROOF: Ink = C(0xd6d3c9);
const TAR: Ink = C(0x4c4e50);
/// The sills and the heads of the windows on the two upper floors.
const FLOORS: [[f32; 2]; 2] = [[5.55, 8.15], [9.75, 12.45]];
/// Where the brick starts to step out under the top.
const EAVES: f32 = 13.75;
/// The level of the doors.
const SILL: f32 = 0.2;

pub fn draw(s: &mut Scene) {
    let poplar = SITE.facing(0.0);
    let second = SITE.right(WIDE);
    let (corner, half) = SITE.between([WIDE - CUT[0], 0.0], [WIDE, CUT[1]]);
    let end = WIDE - CUT[0];

    // Poplar Street: a white door, and a shop window under a long dark board.
    let door = Gap::new(1.0, 0.55, [SILL, 3.75], 0.0);
    let shop = Gap::new(3.9, 1.95, [SILL, 3.75], 0.0);
    front(s, poplar, [0.0, end], &[1.2, 2.95, 4.75], &[door, shop]);
    white_door(s, poplar, &door);
    let coat = Coat {
        post: BLACK,
        frame: BLACK,
        field: BLACK,
        line: C(0x3a3b3d),
        rim: BLACK,
        glass: GLASS,
    };
    let y = Levels {
        foot: SILL,
        sill: 0.85,
        bar: 2.95,
        head: 3.75,
    };
    shopfront(
        s,
        poplar,
        [shop.u - shop.half, -0.12],
        y,
        coat,
        &[
            (Bay::Glass, 1.3, -0.12),
            (Bay::Glass, 1.3, -0.12),
            (Bay::Glass, 1.3, -0.12),
        ],
    );
    slab(s, BLACK, poplar, [0.3, end - 0.25], [3.85, 4.2], [0.0, 0.16]);
    slab(s, BLACK, poplar, [0.25, end - 0.2], [4.2, 4.28], [0.0, 0.24]);

    // The cut corner: a door under an arch with five white stones round it.
    let arch = Gap::new(0.0, 0.8, [SILL, 3.3], 0.8);
    front(s, corner, [-half, half], &[0.0], &[arch]);
    slab(s, DARK, corner, [-0.8, 0.8], [2.75, 4.1], [-0.3, -0.16]);
    for u in [-0.4, 0.4] {
        slab(s, BLACK, corner, [u - 0.39, u + 0.39], [SILL, 2.72], [-0.24, -0.18]);
        slab(s, GLASS, corner, [u - 0.24, u + 0.24], [1.15, 2.5], [-0.18, -0.17]);
    }
    for side in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            corner,
            [side * 1.08 - 0.27, side * 1.08 + 0.27],
            [3.12, 3.34],
            [0.0, 0.05],
        );
        slab(
            s,
            C(0x9d8a4a),
            corner,
            [side * 0.09 - 0.02, side * 0.09 + 0.02],
            [1.2, 1.5],
            [-0.18, -0.13],
        );
        // The slanted ones, from the arch outwards.
        let (sin, cos) = (side * 42.0_f32).to_radians().sin_cos();
        let at = |r: f32, across: f32| [r * sin + across * cos, 3.3 + r * cos - across * sin];
        poly(
            s,
            WHITE,
            corner,
            &[at(0.84, -0.13), at(0.84, 0.13), at(1.38, 0.15), at(1.38, -0.15)],
            0.04,
        );
    }
    poly(
        s,
        WHITE,
        corner,
        &[[-0.12, 4.12], [0.12, 4.12], [0.17, 4.75], [-0.17, 4.75]],
        0.05,
    );

    // Second Street: two windows and a pair, and doors to the stair and to the back.
    let (tall, back) = (
        Gap::new(3.7, 0.5, [SILL, 3.4], 0.0),
        Gap::new(12.0, 0.5, [SILL, 3.2], 0.0),
    );
    front(s, second, [CUT[1], REAR], &[4.0, 7.3, 11.35, 12.45], &[tall, back]);
    for d in [&tall, &back] {
        white_door(s, second, d);
    }
    slab(s, C(0x8b8f90), second, [9.6, 10.1], [1.0, 1.9], [0.0, 0.14]);
    slab(s, C(0x8b8f90), second, [10.25, 10.6], [1.1, 1.7], [0.0, 0.12]);
    behind(s);
}

/// One of the fronts between `from` and `to`, with a window on both floors at each of `places`.
fn front(s: &mut Scene, f: Face, [from, to]: [f32; 2], places: &[f32], below: &[Gap]) {
    let windows: Vec<_> = FLOORS
        .iter()
        .flat_map(|y| places.iter().map(|u| Gap::new(*u, 0.47, *y, 0.0)))
        .collect();
    let all: Vec<_> = windows.iter().chain(below).copied().collect();
    brickwork(s, BRICK, f, [from, to], [FOOT, TOP - 0.1], 0.3, &all);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.13,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        slab(
            s,
            WHITE,
            f,
            [w.u - 0.56, w.u + 0.56],
            [w.foot - 0.17, w.foot],
            [0.0, 0.09],
        );
        hood(s, WHITE, f, w, 0.18, 0.34, 0.07);
    }
    // The brick steps out to the top, over a row of sunk panels and one of teeth.
    for (y, d) in [
        ([4.95, 5.07], 0.04),
        ([13.05, 13.15], 0.04),
        ([EAVES, 13.9], 0.06),
        ([14.15, 14.3], 0.12),
        ([14.3, 14.45], 0.18),
        ([14.45, TOP - 0.1], 0.1),
        ([TOP - 0.1, TOP], 0.16),
    ] {
        slab(s, if d > 0.11 { DARK } else { BRICK }, f, [from, to], y, [-0.3, d]);
    }
    let count = ((to - from) / 0.3).round() as usize;
    for i in 0..count {
        let u = from + (to - from) * (i as f32 + 0.5) / count as f32;
        slab(s, DARK, f, [u - 0.07, u + 0.07], [13.9, 14.15], [0.0, 0.1]);
    }
    let panels = ((to - from) / 1.9).round().max(1.0) as usize;
    let wide = (to - from) / panels as f32;
    for i in 0..panels {
        let u = from + wide * (i as f32 + 0.5);
        slab(
            s,
            DARK,
            f,
            [u - wide * 0.36, u + wide * 0.36],
            [13.27, 13.62],
            [0.0, 0.012],
        );
        for y in [[13.22, 13.27], [13.62, 13.67]] {
            slab(s, BRICK, f, [u - wide * 0.38, u + wide * 0.38], y, [0.0, 0.04]);
        }
    }
}

/// A door with a light over it, and white boards round both.
fn white_door(s: &mut Scene, f: Face, g: &Gap) {
    let bar = g.spring - 0.85;
    let (a, b) = (g.u - g.half, g.u + g.half);
    slab(s, WHITE, f, [a, b], [bar, bar + 0.1], [-0.26, -0.1]);
    slab(s, GLASS, f, [a, b], [bar + 0.1, g.spring], [-0.26, -0.2]);
    slab(s, WHITE, f, [a, b], [g.foot, bar], [-0.26, -0.18]);
    for u in [[a, a + 0.08], [b - 0.08, b]] {
        slab(s, WHITE, f, u, [bar + 0.1, g.spring], [-0.2, -0.1]);
    }
    slab(
        s,
        GLASS,
        f,
        [a + 0.18, b - 0.18],
        [g.foot + 0.95, bar - 0.2],
        [-0.18, -0.17],
    );
    slab(
        s,
        C(0xb7b1a2),
        f,
        [a + 0.18, b - 0.18],
        [g.foot + 0.2, g.foot + 0.75],
        [-0.18, -0.165],
    );
    slab(
        s,
        C(0x9d8a4a),
        f,
        [b - 0.14, b - 0.1],
        [g.foot + 0.95, g.foot + 1.1],
        [-0.18, -0.12],
    );
}

/// How high the roof is, so far in from Poplar Street.
fn roof(v: f32) -> f32 {
    14.6 - 0.115 * v
}

/// The walls to the neighbours, the roof and what stands on it.
fn behind(s: &mut Scene) {
    // The roof, white at the front and dark at the back.
    let inner = [
        [0.3, 0.3],
        [WIDE - CUT[0] - 0.1, 0.3],
        [WIDE - 0.3, CUT[1] + 0.1],
        [WIDE - 0.3, 10.1],
        [0.3, 10.1],
    ];
    SITE.slope(s, [ROOF; 2], &inner.map(|[u, v]| [u, roof(v), v]));
    SITE.slope(
        s,
        [TAR; 2],
        &[
            [0.3, 10.1],
            [WIDE - 0.3, 10.1],
            [WIDE - 0.3, REAR - 0.02],
            [0.3, REAR - 0.02],
        ]
        .map(|[u, v]| [u, roof(v), v]),
    );
    // The eastern wall steps down with it.
    let east = SITE.left(0.0);
    for i in 0..4 {
        let (a, b) = (0.31 + 3.52 * i as f32, 0.31 + 3.52 * (i + 1) as f32);
        let top = roof(a) + 0.45;
        slab(s, BRICK, east, [-b, -a], [FOOT, top], [-0.3, 0.0]);
        slab(s, WHITE, east, [-b, -a], [top, top + 0.07], [-0.33, 0.04]);
    }
    let south = SITE.behind(REAR);
    let windows: Vec<_> = [[8.6, 10.4], [11.0, 12.2]]
        .iter()
        .flat_map(|y| [-6.6, -2.4].map(|u| Gap::new(u, 0.42, *y, 0.0)))
        .collect();
    brickwork(
        s,
        BRICK,
        south,
        [0.31 - WIDE, -0.31],
        [FOOT, roof(REAR) + 0.05],
        0.3,
        &windows,
    );
    for w in &windows {
        glazed(
            s,
            south,
            w,
            0.12,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, WHITE, south, w);
    }
    slab(
        s,
        WHITE,
        south,
        [0.33 - WIDE, -0.35],
        [roof(REAR) + 0.05, roof(REAR) + 0.13],
        [-0.32, 0.06],
    );
    // A hatch, the machines and the vents.
    for (paint, [u, v], [w, d], tall) in [
        (C(0xa9aaa6), [2.9, 2.9], [0.75, 0.6], 0.45),
        (C(0x8f9391), [6.0, 7.5], [0.4, 0.4], 0.95),
        (C(0x8f9391), [4.9, 7.5], [0.4, 0.4], 0.95),
        (C(0xa9aaa6), [3.1, 7.6], [0.45, 0.6], 0.8),
        (C(0x6f665c), [8.3, 10.5], [0.3, 0.25], 0.4),
        (C(0x6f665c), [5.7, 11.2], [0.35, 0.3], 0.4),
        (C(0x6f665c), [3.6, 12.4], [0.35, 0.3], 0.4),
        (C(0x6f665c), [2.3, 11.9], [0.35, 0.3], 0.4),
    ] {
        SITE.cuboid(
            s,
            paint,
            [u - w, u + w],
            [roof(v) - 0.1, roof(v) + tall],
            [v - d, v + d],
        );
    }
    // Two pots on the wall on Second Street.
    for v in [10.6, 11.0] {
        let p = SITE.at(WIDE - 0.16, v);
        lathe(
            s,
            C(0xb08a62),
            [p.x, p.y],
            &[
                (TOP - 0.02, 0.13),
                (TOP + 0.45, 0.1),
                (TOP + 0.47, 0.14),
                (TOP + 0.55, 0.14),
            ],
            10,
            0.0,
        );
    }
}
