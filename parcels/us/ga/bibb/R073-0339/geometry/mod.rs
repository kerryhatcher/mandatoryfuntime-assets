//! 565 Poplar Street: Ocmulgee Outfitters, two storeys of red brick with white stone over a black shop front.
//!
//! Its own axes have `u` to the east along Poplar Street, from the gated passage at its west side, and `v` in from the
//! street to the north. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/poplar-st-565.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        facade::*,
        house::Site,
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0339"],
    address: "565 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the slope of the roof, the metal rooms on it, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The open entry, 10 feet wide and 8 deep",
            known: Known::Measured,
            from: "Bibb County tax assessor's sketch",
        },
        Evidence {
            what: "Poplar Street front: brick, white stone, windows, cornice, letters, lamps, marble piers, shop windows, and the gate at the side",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 7 December 2021, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "What stands in the windows, the door in the entry, and the walls of the rooms on the roof",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(75.0, 287.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || {
        [(SITE.plan([0.02, 0.0, WIDE, REAR]), 10.5)]
            .into_iter()
            .chain(ROOMS.map(|(plan, top)| (SITE.plan(plan), top + 0.1)))
            .collect()
    },

    contents: |s| {
        front(s);
        rest(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -2.4;
const STOOP: f32 = -0.66;
const WIDE: f32 = 18.53;
const REAR: f32 = 25.05;
const TOP: f32 = 10.45;
/// The open entry, which stands well back.
const ENTRY: [f32; 2] = [3.05, 6.1];
const RECESS: f32 = 2.45;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: STOOP,
    roof: [8.6, 10.05],
    over: 0.35,
    doorways: &[(ENTRY, [3.1, 6.05], RECESS)],
};
/// Rooms of grey metal on the roof, and their heights.
const ROOMS: [([f32; 4], f32); 7] = [
    ([2.7, 21.6, 5.4, 24.6], 11.8),
    ([2.75, 17.4, 5.5, 20.4], 12.0),
    ([0.35, 9.2, 2.95, 13.7], 12.4),
    ([3.15, 10.5, 6.6, 13.6], 12.0),
    ([11.7, 10.4, 15.1, 13.4], 12.0),
    ([13.0, 17.2, 15.8, 20.1], 12.05),
    ([8.6, 20.3, 18.2, 24.7], 13.3),
];

const BRICK: Ink = C(0x8f3a2a);
const DARK: Ink = C(0x742f24);
const STONE: Ink = C(0xd6d3c9);
const BLACK: Ink = C(0x232426);
const FRAME: Ink = C(0x46464a);
const GLASS: Ink = C(0x4b5966);
const METAL: Ink = C(0xaab2b6);
/// The marble piers of the shop front, and the heights of the board over it.
const PIERS: [[f32; 2]; 3] = [[0.02, 0.5], [8.98, 9.55], [18.05, WIDE]];
const BOARD: [f32; 2] = [2.55, 3.95];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(66.0, 299.6, 0.0));

fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let places = [1.75, 3.65, 5.6, 7.65, 10.95, 12.9, 14.85, 16.85];
    let windows = places.map(|u| Gap::new(u, 0.62, [5.35, 7.75], 0.0));
    brickwork(s, BRICK, f, [0.02, WIDE], [BOARD[1], TOP - 0.1], 0.3, &windows);
    for w in &windows {
        casing(s, FRAME, f, w, 0.1);
        glazed(
            s,
            f,
            &w.inset(0.1),
            0.15,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        slab(
            s,
            STONE,
            f,
            [w.u - 0.8, w.u + 0.8],
            [w.foot - 0.15, w.foot],
            [0.0, 0.09],
        );
        slab(
            s,
            STONE,
            f,
            [w.u - 0.78, w.u + 0.78],
            [w.spring + 0.02, w.spring + 0.24],
            [0.0, 0.035],
        );
    }
    // The white stone steps down between the heads of the windows.
    for half in places.chunks(4) {
        let mut from = half[0] - 1.05;
        for u in half {
            slab(s, STONE, f, [from, u - 0.78], [7.63, 7.84], [0.0, 0.035]);
            from = u + 0.78;
        }
        slab(s, STONE, f, [from, from + 0.27], [7.63, 7.84], [0.0, 0.035]);
    }
    // Small blocks of stone in the brick beside the windows.
    for u in [0.55, 8.75, 9.75, 18.0] {
        for y in [4.55, 5.0, 7.25, 8.3] {
            slab(s, STONE, f, [u - 0.06, u + 0.06], [y, y + 0.13], [0.0, 0.02]);
        }
    }
    // Lines of the brickwork, which shows its dark joints.
    for i in 0..24 {
        let y = 4.1 + 0.24 * i as f32;
        if !(5.1..8.05).contains(&y) {
            slab(s, DARK, f, [0.04, WIDE - 0.02], [y, y + 0.02], [0.0, 0.006]);
        }
    }
    // The black cornice, then a low wall with three piers.
    for (y, d) in [
        ([8.78, 8.95], 0.1),
        ([8.95, 9.2], 0.22),
        ([9.2, 9.32], 0.42),
        ([9.32, 9.4], 0.48),
    ] {
        slab(s, C(0x33353a), f, [-0.03, WIDE + 0.03], y, [-0.05, d]);
    }
    slab(s, STONE, f, [0.02, WIDE], [TOP - 0.1, TOP], [-0.33, 0.06]);
    for u in [[0.0, 0.5], [9.0, 9.52], [WIDE - 0.5, WIDE + 0.02]] {
        slab(s, BRICK, f, u, [9.4, TOP + 0.2], [-0.34, 0.08]);
        slab(
            s,
            STONE,
            f,
            [u[0] - 0.04, u[1] + 0.04],
            [TOP + 0.2, TOP + 0.31],
            [-0.38, 0.12],
        );
    }
    shop(s, f);
    for u in [1.4, 4.2, 6.9, 10.6, 13.0, 15.3, 17.4] {
        lamp(s, f, u, 4.25);
    }
    side(s);
}

/// A silver lamp on a bent neck.
fn lamp(s: &mut Scene, f: Face, u: f32, y: f32) {
    let silver = C(0xb9bdbf);
    slab(s, silver, f, [u - 0.06, u + 0.06], [y - 0.06, y + 0.06], [0.0, 0.05]);
    slab(s, silver, f, [u - 0.015, u + 0.015], [y - 0.015, y + 0.4], [0.05, 0.08]);
    slab(s, silver, f, [u - 0.015, u + 0.015], [y + 0.37, y + 0.4], [0.08, 0.6]);
    let p = f.p(u, 0.0, 0.58);
    lathe(
        s,
        silver,
        [p.x, p.z],
        &[(y - 0.06, 0.24), (y + 0.06, 0.2), (y + 0.16, 0.07), (y + 0.38, 0.03)],
        12,
        0.0,
    );
    lathe(
        s,
        M(Mat::SignGlow),
        [p.x, p.z],
        &[(y - 0.08, 0.02), (y - 0.07, 0.14), (y - 0.02, 0.15)],
        10,
        0.0,
    );
}

fn shop(s: &mut Scene, f: Face) {
    for [a, b] in PIERS {
        slab(s, STONE, f, [a, b], [FOOT, BOARD[1] - 0.2], [-0.3, 0.06]);
        slab(
            s,
            STONE,
            f,
            [a - 0.02, b + 0.02],
            [BOARD[1] - 0.2, BOARD[1] + 0.08],
            [-0.3, 0.13],
        );
        for y in [0.2, 1.3, 2.4] {
            slab(s, C(0xaeaaa0), f, [a, b], [y, y + 0.015], [0.06, 0.066]);
        }
    }
    for [a, b] in [[PIERS[0][1], PIERS[1][0]], [PIERS[1][1], PIERS[2][0]]] {
        slab(s, BLACK, f, [a, b], [BOARD[0], BOARD[1] - 0.02], [-0.3, 0.02]);
    }
    s.letters(Mat::Trim, "OCMULGEE", f.p(4.75, 3.2, 0.05), f.right, f.out, 0.078);
    s.letters(Mat::Trim, "OUTFITTERS", f.p(13.8, 3.2, 0.05), f.right, f.out, 0.078);
    let coat = Coat {
        post: BLACK,
        frame: BLACK,
        field: BLACK,
        line: BLACK,
        rim: BLACK,
        glass: GLASS,
    };
    let y = Levels {
        foot: STOOP - 0.02,
        sill: 0.3,
        bar: BOARD[0],
        head: BOARD[0],
    };
    let set = -0.1;
    let [a, b] = ENTRY;
    // The west shop: a window on each side of the open entry, and the doors far inside.
    shopfront(
        s,
        f,
        [0.5, set],
        y,
        coat,
        &[(Bay::Glass, 1.6, set), (Bay::Glass, a - 2.1, set)],
    );
    shopfront(s, f, [a, set], y, coat, &[(Bay::Glass, 0.05, -RECESS)]);
    shopfront(
        s,
        f,
        [a + 0.05, -RECESS],
        Levels { bar: 1.55, ..y },
        coat,
        &[
            (Bay::Glass, 0.6, -RECESS),
            (Bay::Pair, 1.75, -RECESS),
            (Bay::Glass, 0.6, -RECESS),
        ],
    );
    shopfront(s, f, [b - 0.05, -RECESS], y, coat, &[(Bay::Glass, 0.05, set)]);
    shopfront(s, f, [b, set], y, coat, &[(Bay::Glass, 2.88, set)]);
    slab(s, BLACK, f, [a, b], [BOARD[0], BOARD[0] + 0.05], [-RECESS - 0.1, -0.3]);
    // The east shop, with a door of its own.
    let east = Levels {
        foot: STOOP - 0.55,
        ..y
    };
    shopfront(
        s,
        f,
        [9.55, set],
        east,
        coat,
        &[(Bay::Glass, 1.65, set), (Bay::Glass, 1.75, set), (Bay::Glass, 1.1, set)],
    );
    shopfront(
        s,
        f,
        [14.05, set],
        Levels { bar: 1.35, ..east },
        coat,
        &[(Bay::Door, 1.1, set)],
    );
    shopfront(
        s,
        f,
        [15.15, set],
        east,
        coat,
        &[(Bay::Glass, 1.45, set), (Bay::Glass, 1.45, set)],
    );
    slab(s, BLACK, f, [9.55, 18.05], [FOOT, STOOP - 0.54], [-0.3, -0.06]);
    // White boards behind the glass, and small trees and coats in the light of the windows.
    for u in [[0.62, 2.0], [6.25, 8.85], [9.7, 11.1], [11.3, 12.85], [15.3, 16.45]] {
        slab(s, C(0xc9c9c6), f, u, [2.15, 2.5], [-0.095, -0.08]);
    }
    for (u, ink) in [
        (1.2, C(0x3e5a74)),
        (2.5, C(0x7a4a3a)),
        (7.0, C(0x4c4f55)),
        (8.2, C(0x5b6b4d)),
        (12.2, C(0x2a8fa0)),
    ] {
        slab(s, ink, f, [u - 0.2, u + 0.2], [0.95, 1.65], [-0.088, -0.078]);
        slab(s, ink, f, [u - 0.09, u + 0.09], [1.7, 1.93], [-0.088, -0.078]);
    }
    for u in [10.4, 11.7, 12.7] {
        poly(
            s,
            C(0x2f5038),
            f,
            &[[u - 0.28, 0.45], [u + 0.28, 0.45], [u, 1.6]],
            -0.082,
        );
    }
}

/// The gated passage between this and the building at the corner.
fn side(s: &mut Scene) {
    let f = SITE.facing(0.25);
    brickwork(s, BRICK, f, [-2.4, 0.0], [2.5, 4.1], 0.3, &[]);
    slab(s, STONE, f, [-2.4, 0.0], [4.1, 4.18], [-0.33, 0.04]);
    let iron = C(0x2d2622);
    slab(s, C(0x14110f), f, [-2.4, 0.0], [FOOT, 2.5], [-0.3, -0.2]);
    for i in 0..17 {
        let u = -2.36 + 0.145 * i as f32;
        slab(s, iron, f, [u - 0.012, u + 0.012], [STOOP, 2.45], [-0.12, -0.09]);
    }
    for y in [-0.45, 0.7, 1.6, 2.42] {
        slab(s, iron, f, [-2.4, 0.0], [y, y + 0.05], [-0.13, -0.08]);
    }
    for u in [-1.8, -0.6] {
        ring(s, iron, f, [u, 1.15], 0.3, 0.34, [-0.11, -0.08]);
    }
    // The black pipe down from the roof.
    let front = SITE.facing(0.0);
    slab(s, BLACK, front, [0.06, 0.17], [2.6, 8.5], [0.0, 0.1]);
    slab(s, BLACK, front, [0.0, 0.32], [8.5, 8.75], [0.0, 0.24]);
}

fn rest(s: &mut Scene) {
    ROW.draw(
        s,
        &SITE,
        &Paints {
            brick: DARK,
            cap: C(0xb9b6ac),
            roof: C(0xd6d2c6),
            frame: FRAME,
            glass: GLASS,
        },
        TOP,
        &[],
    );
    for ([u0, v0, u1, v1], top) in ROOMS {
        SITE.cuboid(s, C(0x8d979c), [u0, u1], [8.5, top - 0.12], [v0, v1]);
        SITE.cuboid(
            s,
            METAL,
            [u0 - 0.08, u1 + 0.08],
            [top - 0.12, top],
            [v0 - 0.08, v1 + 0.08],
        );
        for i in 1..((u1 - u0) / 0.6) as usize {
            let u = u0 + 0.6 * i as f32;
            SITE.cuboid(
                s,
                C(0x98a1a5),
                [u - 0.02, u + 0.02],
                [top, top + 0.03],
                [v0 - 0.08, v1 + 0.08],
            );
        }
        // Glass that looks to the street.
        let f = SITE.facing(v0);
        slab(s, FRAME, f, [u0 + 0.2, u1 - 0.2], [10.35, top - 0.3], [0.0, 0.03]);
        slab(s, GLASS, f, [u0 + 0.28, u1 - 0.28], [10.43, top - 0.38], [0.03, 0.045]);
    }
    for [u, v] in [[5.9, 17.9], [7.6, 17.9], [5.9, 19.6], [7.6, 19.6]] {
        let y = ROW.at(v);
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - 0.4, u + 0.4],
            [y - 0.05, y + 0.85],
            [v - 0.4, v + 0.4],
        );
        let at = SITE.at(u, v);
        drum(s, C(0x4b5052), [at.x, at.y], (y + 0.85, 0.3), (y + 0.87, 0.3), 12, 0.0);
    }
}
