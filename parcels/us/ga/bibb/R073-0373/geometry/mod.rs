//! 516 Poplar Street: Kudzu Seafood, two storeys of red brick with a black cornice over a teal shop front.
//!
//! Its own axes have `u` to the west along Poplar Street from number 512, and `v` in from the street to the south.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/poplar-st-516.md`.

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
    numbers: &["R073-0373"],
    address: "516 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the slope of the roof, the deck behind, and their heights",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Poplar Street front: cornice, vents, windows, marble piers, shop front with a set-back door, letters",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 22 January 2026, with sizes scaled from the measured height and width",
        },
        Evidence {
            what: "The deck behind, with its rail and tables, and the air conditioners on the roof",
            known: Known::Seen,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "The back wall, and the storey under the deck",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(149.0, 370.0),
    open_ground: false,

    cellars: || ROW.cellars(&SITE),
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.02, 0.0, WIDE, REAR]), 7.9),
            (SITE.plan([0.02, REAR, WIDE, END]), 2.6),
        ]
    },

    contents: |s| {
        front(s);
        rest(s);
    },
    ground: |_, _| {},
};

const FOOT: f32 = -4.0;
const STOOP: f32 = -3.22;
const WIDE: f32 = 7.9;
/// Where the upper storey and the deck behind it end.
const REAR: f32 = 24.55;
const END: f32 = 32.0;
/// How far the doors stand back.
const RECESS: f32 = 1.15;
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: STOOP,
    roof: [7.55, 5.95],
    over: 0.3,
    doorways: &[([2.55, 5.25], [3.05, 4.75], RECESS)],
};

const BRICK: Ink = C(0x8e4334);
const DARK_BRICK: Ink = C(0x6d342b);
const BLACK: Ink = C(0x24272b);
const TEAL: Ink = C(0x3a6673);
const MARBLE: Ink = C(0xc3c2bd);
const GLASS: Ink = C(0x2f3a42);
const ORANGE: Ink = C(0xd2532b);

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(153.9, 353.75, 180.0));

fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let windows = [1.28, 2.97, 4.75, 6.52].map(|u| Gap::new(u, 0.55, [2.44, 4.65], 0.18));
    brickwork(s, BRICK, f, [0.02, WIDE], [1.95, 7.0], 0.3, &windows);
    for w in &windows {
        casing(s, TEAL, f, w, 0.1);
        glazed(
            s,
            f,
            &w.inset(0.1),
            0.15,
            Sash {
                frame: C(0x8fa3a6),
                glass: GLASS,
                panes: [2, 1],
                blind: Some((C(0x8a8c88), 0.96)),
            },
        );
        hood(s, DARK_BRICK, f, w, 0.2, 0.0, 0.03);
        slab(s, C(0x8f8a80), f, [w.u - 0.68, w.u + 0.68], [2.27, 2.43], [0.0, 0.1]);
        // A sunk panel over each, with a small vent.
        let u = w.u;
        for (us, ys) in [
            ([u - 0.56, u + 0.56], [6.4, 6.5]),
            ([u - 0.56, u - 0.48], [5.8, 6.4]),
            ([u + 0.48, u + 0.56], [5.8, 6.4]),
        ] {
            slab(s, DARK_BRICK, f, us, ys, [0.0, 0.035]);
        }
        slab(s, BLACK, f, [u - 0.17, u + 0.17], [5.98, 6.24], [0.0, 0.025]);
    }
    panelled_cornice(
        s,
        f,
        [0.04, WIDE - 0.02],
        [7.0, 7.74],
        3,
        [BLACK, C(0x2d3135), C(0x3a3f44), BLACK],
    );
    shop(s, f);
}

fn shop(s: &mut Scene, f: Face) {
    // Marble piers, the teal board with its cornice, and the black band.
    for u in [[0.03, 0.33], [WIDE - 0.31, WIDE - 0.01]] {
        slab(s, MARBLE, f, u, [FOOT, 0.95], [-0.3, 0.04]);
        for y in [-2.2, -1.1, 0.0] {
            slab(s, C(0x9a9a96), f, u, [y - 0.01, y + 0.01], [0.04, 0.047]);
        }
        slab(s, TEAL, f, [u[0], u[1]], [0.95, 1.7], [-0.3, 0.16]);
    }
    slab(s, BLACK, f, [0.33, WIDE - 0.31], [0.97, 1.7], [-0.3, 0.06]);
    slab(s, TEAL, f, [0.03, WIDE - 0.01], [1.7, 1.86], [-0.3, 0.2]);
    slab(s, C(0x4b7d8b), f, [0.03, WIDE - 0.01], [1.86, 1.96], [-0.3, 0.28]);
    // Dark panes behind the letters.
    slab(s, GLASS, f, [0.33, WIDE - 0.31], [0.0, 0.97], [-0.3, -0.08]);
    for u in [0.37, 2.6, 5.2, WIDE - 0.35] {
        slab(s, TEAL, f, [u - 0.035, u + 0.035], [0.0, 0.97], [-0.08, -0.02]);
    }
    slab(s, C(0x8fb0ba), f, [0.33, WIDE - 0.31], [-0.1, 0.0], [-0.3, 0.05]);
    slab(s, C(0x3b3e40), f, [0.4, WIDE - 0.4], [-0.16, -0.105], [-1.45, -0.02]);
    let levels = Levels {
        foot: STOOP - 0.02,
        sill: -2.65,
        bar: -0.75,
        head: -0.12,
    };
    let coat = Coat {
        post: C(0x9da3a6),
        frame: TEAL,
        field: TEAL,
        line: C(0x8fb0ba),
        rim: C(0x9da3a6),
        glass: GLASS,
    };
    let steel = Coat {
        frame: C(0x9da3a6),
        field: GLASS,
        line: C(0x9da3a6),
        ..coat
    };
    let whole = Levels { bar: -0.12, ..levels };
    shopfront(
        s,
        f,
        [0.33, -0.1],
        whole,
        coat,
        &[
            (Bay::Glass, 1.1, -0.1),
            (Bay::Glass, 1.12, -0.1),
            (Bay::Glass, 0.5, -RECESS),
        ],
    );
    shopfront(
        s,
        f,
        [3.05, -RECESS],
        levels,
        steel,
        &[
            (Bay::Tall, 0.2, -RECESS),
            (Bay::Pair, 1.3, -RECESS),
            (Bay::Tall, 0.2, -RECESS),
        ],
    );
    shopfront(
        s,
        f,
        [4.75, -RECESS],
        whole,
        coat,
        &[
            (Bay::Glass, 0.5, -0.1),
            (Bay::Glass, 1.17, -0.1),
            (Bay::Glass, 1.17, -0.1),
        ],
    );
    // The name: orange letters, then letters with bulbs in a frame of rods.
    for (i, letter) in ["K", "U", "D", "Z", "U"].iter().enumerate() {
        s.letters(
            Mat::Orange,
            letter,
            f.p(2.65 + 0.65 * i as f32, 1.28, 0.12),
            f.right,
            f.out,
            0.066,
        );
        slab(
            s,
            ORANGE,
            f,
            [2.61 + 0.65 * i as f32, 2.69 + 0.65 * i as f32],
            [0.99, 1.06],
            [0.06, 0.11],
        );
    }
    let rod = C(0xb9bcbc);
    for y in [0.22, 0.86] {
        slab(s, rod, f, [1.2, 6.7], [y - 0.02, y + 0.02], [0.1, 0.14]);
    }
    for i in 0..8 {
        let u = 1.2 + 5.5 * i as f32 / 7.0;
        slab(s, rod, f, [u - 0.02, u + 0.02], [0.24, 0.84], [0.1, 0.14]);
    }
    for (i, letter) in ["S", "E", "A", "F", "O", "O", "D"].iter().enumerate() {
        let u = 1.593 + 0.786 * i as f32;
        slab(s, BLACK, f, [u - 0.27, u + 0.27], [0.27, 0.81], [0.105, 0.15]);
        s.letters(Mat::LitSign, letter, f.p(u, 0.54, 0.16), f.right, f.out, 0.062);
    }
    // A string of small lamps under the board, and a round lamp over the door.
    for i in 0..26 {
        let u = 0.5 + 0.27 * i as f32;
        slab(
            s,
            M(if i % 3 == 0 { Mat::Yellow } else { Mat::SignGlow }),
            f,
            [u, u + 0.05],
            [-0.235, -0.185],
            [-0.06, -0.02],
        );
    }
    let at = f.p(3.95, -0.3, -0.6);
    lathe(
        s,
        M(Mat::SignGlow),
        [at.x, at.z],
        &[(-0.4, 0.02), (-0.35, 0.1), (-0.27, 0.13), (-0.19, 0.1), (-0.165, 0.03)],
        10,
        0.0,
    );
    // Fences of white pickets inside the windows.
    for from in [1.55, 5.45] {
        for i in 0..7 {
            let u = from + 0.12 * i as f32;
            slab(s, MARBLE, f, [u, u + 0.05], [-2.6, -1.9], [-0.155, -0.14]);
        }
        slab(s, MARBLE, f, [from - 0.03, from + 0.8], [-1.95, -1.9], [-0.14, -0.13]);
    }
}

/// The roof, the sides, the back, and the deck behind.
fn rest(s: &mut Scene) {
    let old = C(0x86503f);
    let windows = [4.3, 6.3].map(|u| Gap::new(-u, 0.55, [2.3, 4.2], 0.0));
    ROW.draw(
        s,
        &SITE,
        &Paints {
            brick: old,
            cap: C(0x8f8a80),
            roof: C(0xc2c3c0),
            frame: TEAL,
            glass: GLASS,
        },
        7.72,
        &windows,
    );
    slab(
        s,
        C(0x4b5258),
        SITE.behind(REAR),
        [-2.1, -1.1],
        [1.5, 3.65],
        [0.0, 0.05],
    );
    slab(
        s,
        old,
        SITE.left(0.02),
        [-(END - 0.31), -REAR],
        [FOOT, 1.36],
        [-0.3, 0.0],
    );
    slab(s, old, SITE.right(WIDE), [REAR, END - 0.31], [FOOT, 1.36], [-0.3, 0.0]);
    let lower = SITE.behind(END);
    brickwork(s, C(0x86503f), lower, [-WIDE, -0.02], [FOOT, 1.36], 0.3, &[]);
    slab(s, C(0x4b5258), lower, [-3.0, -1.9], [-3.4, -1.1], [0.0, 0.04]);
    // The deck of boards, its rail, and what stands on it.
    let (grey, iron) = (C(0x9a8b7c), C(0x3a3d40));
    SITE.cuboid(s, grey, [0.02, WIDE], [1.37, 1.5], [REAR + 0.01, END + 0.02]);
    for i in 0..5 {
        let y = 1.65 + 0.2 * i as f32;
        SITE.cuboid(s, iron, [0.1, WIDE - 0.1], [y, y + 0.04], [END - 0.12, END - 0.08]);
    }
    for i in 0..6 {
        let u = 0.12 + (WIDE - 0.24) * i as f32 / 5.0;
        SITE.cuboid(s, iron, [u - 0.03, u + 0.03], [1.5, 2.55], [END - 0.13, END - 0.07]);
    }
    for [u, v] in [[2.2, 27.0], [2.2, 29.2], [4.2, 28.3], [2.2, 30.8]] {
        SITE.cuboid(s, C(0x6e5a48), [u - 0.8, u + 0.8], [2.2, 2.26], [v - 0.38, v + 0.38]);
        SITE.cuboid(s, C(0x57483b), [u - 0.06, u + 0.06], [1.5, 2.2], [v - 0.25, v + 0.25]);
    }
    for [u, v] in [[5.9, 27.4], [6.4, 29.0], [6.2, 30.6]] {
        SITE.cuboid(s, MARBLE, [u - 0.35, u + 0.35], [1.5, 1.92], [v - 0.35, v + 0.35]);
        SITE.cuboid(s, MARBLE, [u - 0.35, u + 0.35], [1.92, 2.35], [v + 0.2, v + 0.35]);
    }
    // On the roof: five air conditioners in a row, and vents.
    for i in 0..5 {
        let v = 14.2 + 1.45 * i as f32;
        let y = ROW.at(v);
        SITE.cuboid(s, C(0x8f9391), [2.0, 2.8], [y - 0.05, y + 0.85], [v - 0.4, v + 0.4]);
        let at = SITE.at(2.4, v);
        drum(s, C(0x4b5052), [at.x, at.y], (y + 0.85, 0.3), (y + 0.87, 0.3), 12, 0.0);
    }
    for [u, v] in [[5.2, 9.8], [5.6, 12.4], [6.0, 21.6]] {
        let y = ROW.at(v);
        SITE.cuboid(
            s,
            C(0x74797b),
            [u - 0.2, u + 0.2],
            [y - 0.05, y + 0.45],
            [v - 0.2, v + 0.2],
        );
    }
}
