//! 1003 and 995 Washington Avenue: a pale blue wooden house with a porch at the pavement, and beside it a shop under a
//! wide gable. Both have one storey and one number in the county's list. Nothing shows the inside, so they stay shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-1003.md`.

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::vents,
            house::{self, Paint, Sash, Site, flight, iron_rail, leaf, window},
            kit::Model,
            lot::Lot,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0315"],
    address: "1003 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its wing, the shop, and their roofs",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front of the house: boards, porch with white posts on brick piers, windows with bars, red door. Front of the shop: gable with a louvre, awning on brackets, windows over red brick, steps with rails",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Dark roofs, the white strip over the porch, the white roof of the court, the vents, the drive and the bare ground behind",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.5 m. The street photo of 2023 still has a roof of grey metal",
        },
        Evidence {
            what: "Colour of the awning of the shop, which may have been changed with the roofs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and the wing at the west but for its awning",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-657.5, 388.5),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(HOUSE), 35.3),
            (SITE.plan(WING), 34.3),
            (SITE.plan(SHOP), 34.95),
            (SITE.plan(COURT), 31.9),
            (SITE.plan(PORCH), 33.0),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        dwelling(s);
        shop(s);
        back(s);
        roofs(s);
        LOT.draw(s);
        cabinet(s);
    },
    ground: |s, tile| LOT.lay(s, tile),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-662.0, 396.0, -20.5));

const BLUE: Ink = C(0xa9c9d2);
const WHITE: Ink = C(0xe3e4e0);
const ROOF: Ink = C(0x3c4047);
const BRICK: Ink = M(Mat::RedBrick);
const PIER: Ink = C(0xa5614a);
const RUST: Ink = C(0x8a4538);
const PAINT: Paint = Paint {
    trim: WHITE,
    shade: C(0xbfc4c2),
    shutter: WHITE,
};
const PANES: Sash = Sash {
    panes: [2, 1],
    shutters: false,
    cornice: false,
};

const HOUSE: [f32; 4] = [-0.4, -0.7, 8.5, 9.6];
const WING: [f32; 4] = [-2.3, 2.9, 2.4, 14.4];
const SHOP: [f32; 4] = [8.5, -1.5, 16.4, 14.6];
/// The yard between the wings, with a flat white roof over its front half.
const COURT: [f32; 4] = [2.4, 9.6, 8.5, 12.6];
const PORCH: [f32; 4] = [-0.4, -2.55, 8.5, -0.7];
/// Below the lowest ground, which falls to the back.
const FOOT: f32 = 26.2;
const FLOOR: f32 = 29.5;
/// The ridge of the house along the street, and that of the shop from the street inward.
const RIDGE: [f32; 2] = [4.0, 35.2];
const SHOP_RIDGE: [f32; 2] = [12.45, 34.85];
const SHOP_EAVES: f32 = 32.75;
const POSTS: [f32; 4] = [0.0, 2.8, 5.5, 8.25];
/// The front door of the shop, and the stoop before it.
const SHOP_DOOR: f32 = 12.45;
const STOOP: [f32; 4] = [8.7, -2.75, 16.4, -1.5];
/// A pale green cabinet at the edge of the lawn.
const CABINET: ([f32; 2], [f32; 3]) = ([-664.3, 399.6], [0.95, 0.6, 1.0]);

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Dirt,
            &[
                [-677.0, 376.0],
                [-668.0, 371.0],
                [-655.4, 369.6],
                [-653.6, 375.4],
                [-670.4, 382.4],
                [-674.6, 384.0],
            ],
            false,
        ),
        (
            Mat::Asphalt,
            &[
                [-650.4, 374.8],
                [-643.6, 389.0],
                [-647.0, 390.8],
                [-651.4, 381.0],
                [-653.8, 376.0],
            ],
            true,
        ),
    ],
    lines: &[],
    edges: &[],
    hedges: &[],
    shrubs: &[],
};

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let pale = Mat::Cream;
    for (part, top) in [(HOUSE, 32.55), (WING, 32.15), (SHOP, SHOP_EAVES - 0.08)] {
        m.solid(pale, SITE.plan(part), FOOT, top);
    }
    m.solid(pale, SITE.plan(COURT), FOOT, 31.6);
    m.floor(SITE.plan(PORCH), FLOOR, 0.14, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::RedBrick,
        SITE.plan([PORCH[0] + 0.12, PORCH[1] + 0.12, PORCH[2], PORCH[3]]),
        FOOT,
        FLOOR - 0.14,
    );
    m.floor(SITE.plan(STOOP), FLOOR - 0.06, 0.9, Mat::Concrete, Mat::Concrete);
    // One brick step to the red door, and a few of concrete to the shop.
    let ground = |u: f32, v: f32| map::ground(SITE.at(u, v));
    let low = ground(6.7, PORCH[1] - 0.6);
    if FLOOR - low > 0.24 {
        m.floor(
            SITE.plan([5.85, PORCH[1] - 0.38, 7.55, PORCH[1]]),
            (low + FLOOR) / 2.0,
            0.5,
            Mat::RedBrick,
            Mat::RedBrick,
        );
    }
    let (foot, head) = (SITE.at(SHOP_DOOR, STOOP[1] - 0.75), SITE.at(SHOP_DOOR, STOOP[1]));
    flight(
        &mut m,
        foot,
        head,
        2.0,
        [map::ground(foot), FLOOR - 0.06],
        Mat::Concrete,
    );
    // Nobody steps off the porch and the stoop but at their steps.
    let [u0, v0, u1, v1] = PORCH;
    let [_, w0, w1, w2] = STOOP;
    for (a, b) in [
        ([u0, v1], [u0, v0]),
        ([u0, v0], [5.85, v0]),
        ([7.55, v0], [u1, v0]),
        ([STOOP[0], w0], [SHOP_DOOR - 1.0, w0]),
        ([SHOP_DOOR + 1.0, w0], [w1, w0]),
        ([w1, w0], [w1, w2]),
    ] {
        m.edge(SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), 0.06, 27.5, FLOOR + 0.6);
    }
    for u in POSTS {
        m.solid(
            Mat::RedBrick,
            SITE.plan([u - 0.2, PORCH[1] - 0.02, u + 0.2, PORCH[1] + 0.38]),
            27.5,
            FLOOR + 0.6,
        );
    }
    m
});

/// Blue boards on a wall, with white at its corners and top, over a foot of brick.
fn siding(s: &mut Scene, f: Face, across: [f32; 2], [low, high]: [f32; 2]) {
    house::siding(s, [BLUE, C(0x9fc0ca), WHITE, PIER], f, across, [FOOT, low, high]);
}

fn dwelling(s: &mut Scene) {
    let f = SITE.facing(HOUSE[1]);
    siding(s, f, [HOUSE[0], HOUSE[2]], [FLOOR, 32.5]);
    for u in [1.9, 4.2] {
        window(s, &PAINT, f, [u, 0.45], [30.15, 32.1], PANES);
        // A black grille over the lower half.
        let iron = C(0x24262a);
        for y in [30.2, 30.62, 31.05] {
            slab(s, iron, f, [u - 0.46, u + 0.46], [y - 0.012, y + 0.012], [0.1, 0.12]);
        }
        for i in 0..=8 {
            let at = u - 0.46 + i as f32 * 0.115;
            slab(s, iron, f, [at - 0.008, at + 0.008], [30.2, 31.05], [0.102, 0.118]);
        }
    }
    // The red door, its upper half of glass, under a light.
    let u = 6.7;
    slab(s, WHITE, f, [u - 0.62, u + 0.62], [FLOOR, FLOOR + 2.62], [0.0, 0.05]);
    slab(
        s,
        C(0xa8323a),
        f,
        [u - 0.46, u + 0.46],
        [FLOOR + 0.02, FLOOR + 2.05],
        [0.05, 0.066],
    );
    slab(
        s,
        WHITE,
        f,
        [u - 0.32, u + 0.32],
        [FLOOR + 1.12, FLOOR + 1.88],
        [0.066, 0.074],
    );
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - 0.28, u + 0.28],
        [FLOOR + 1.16, FLOOR + 1.84],
        0.078,
    );
    for at in [u - 0.19, u + 0.19] {
        slab(
            s,
            C(0x8e2830),
            f,
            [at - 0.13, at + 0.13],
            [FLOOR + 0.2, FLOOR + 0.92],
            [0.066, 0.074],
        );
    }
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - 0.46, u + 0.46],
        [FLOOR + 2.15, FLOOR + 2.52],
        0.056,
    );
    slab(
        s,
        C(0x4b2a22),
        f,
        [u - 0.4, u + 0.4],
        [FLOOR + 0.001, FLOOR + 0.012],
        [0.12, 0.6],
    );
    for (i, word) in ["1", "0", "0", "3"].into_iter().enumerate() {
        s.letters(
            Mat::Charcoal,
            word,
            f.p(u + 0.9 + i as f32 * 0.17, FLOOR + 1.3, 0.03),
            f.right,
            f.out,
            0.014,
        );
    }
    // The posts of the porch, with small brackets under the beam.
    SITE.cuboid(
        s,
        WHITE,
        [PORCH[0], PORCH[2]],
        [31.78, 31.98],
        [PORCH[1] + 0.1, PORCH[1] + 0.26],
    );
    let g = SITE.facing(PORCH[1] + 0.18);
    for u in POSTS {
        let p = SITE.at(u, PORCH[1] + 0.18);
        lathe(
            s,
            WHITE,
            [p.x, p.y],
            &[
                (FLOOR + 0.6, 0.075),
                (FLOOR + 0.72, 0.075),
                (FLOOR + 0.76, 0.05),
                (FLOOR + 1.0, 0.062),
                (FLOOR + 1.75, 0.045),
                (FLOOR + 1.8, 0.07),
                (31.78, 0.07),
            ],
            8,
            0.0,
        );
        for way in [-1.0, 1.0] {
            let end = u + way * 0.34;
            if end > PORCH[0] && end < PORCH[2] {
                bar(s, WHITE, g, [u + way * 0.05, 31.46], [end, 31.76], 0.05, [-0.02, 0.02]);
            }
        }
    }
    // The wing at the west: its front with a door under a striped awning.
    let f = SITE.facing(WING[1]);
    siding(s, f, [WING[0], HOUSE[0]], [29.0, 32.15]);
    let ground = map::ground(SITE.at(-1.35, WING[1] - 0.4));
    slab(s, WHITE, f, [-1.95, -0.85], [ground - 0.1, ground + 2.12], [0.0, 0.055]);
    leaf(s, f, [-1.4, 0.44], [ground, ground + 2.03], [C(0xd9dcda), C(0xc3c8c6)]);
    for i in 0..8 {
        let a = -2.1 + i as f32 * 0.175;
        let (near, far, top) = (WING[1] - 0.75, WING[1] - 0.02, ground + 2.6);
        SITE.slope(
            s,
            [if i % 2 == 0 { C(0x2f5f9b) } else { WHITE }, WHITE],
            &[
                [a, top - 0.38, near],
                [a + 0.175, top - 0.38, near],
                [a + 0.175, top, far],
                [a, top, far],
            ],
        );
    }
}

fn shop(s: &mut Scene) {
    let f = SITE.facing(SHOP[1]);
    let [u0, _, u1, _] = SHOP;
    // Red brick under the windows, and white frames round large panes, with a row of small ones above.
    slab(s, WHITE, f, [u0, u1], [FLOOR - 0.06, 32.4], [0.0, 0.03]);
    for [a, b] in [[8.85, 11.35], [13.55, 16.1]] {
        slab(
            s,
            BRICK,
            f,
            [a - 0.12, b + 0.12],
            [FLOOR - 0.06, FLOOR + 0.62],
            [0.03, 0.12],
        );
        slab(
            s,
            WHITE,
            f,
            [a - 0.12, b + 0.12],
            [FLOOR + 0.62, FLOOR + 0.7],
            [0.03, 0.15],
        );
        let middle = (a + b) / 2.0;
        for [a, b] in [[a, middle - 0.05], [middle + 0.05, b]] {
            panel(s, M(Mat::Glass), f, [a, b], [FLOOR + 0.76, FLOOR + 1.95], 0.035);
            panel(s, M(Mat::Glass), f, [a, b], [FLOOR + 2.08, FLOOR + 2.55], 0.035);
        }
    }
    panel(s, M(Mat::Glass), f, [11.75, 13.15], [FLOOR + 2.15, FLOOR + 2.55], 0.035);
    // A glazed door in a frame of pale metal, and a narrow light beside it.
    let metal = C(0xb9bcb8);
    slab(s, metal, f, [11.75, 12.8], [FLOOR - 0.05, FLOOR + 2.08], [0.03, 0.07]);
    panel(s, M(Mat::Glass), f, [11.86, 12.69], [FLOOR + 0.12, FLOOR + 1.98], 0.075);
    slab(s, metal, f, [11.8, 12.75], [FLOOR + 0.95, FLOOR + 1.0], [0.07, 0.1]);
    panel(s, M(Mat::Glass), f, [12.88, 13.2], [FLOOR + 0.12, FLOOR + 1.98], 0.035);
    s.letters(Mat::Gold, "995", f.p(14.2, FLOOR + 1.7, 0.042), f.right, f.out, 0.014);
    // The boards of the gable, with a square louvre.
    let [middle, top] = SHOP_RIDGE;
    let (low, half) = (32.4, (u1 - u0) / 2.0);
    let edge = |u: f32| SHOP_EAVES - 0.08 + (top - SHOP_EAVES) * (1.0 - (u - middle).abs() / half);
    poly(
        s,
        BLUE,
        f,
        &[
            [u0, low],
            [u1, low],
            [u1, edge(u1)],
            [middle, edge(middle)],
            [u0, edge(u0)],
        ],
        0.02,
    );
    for i in 1..18 {
        let y = low + i as f32 * 0.13;
        let wide = if y < edge(u0) {
            half
        } else {
            half * (1.0 - (y - edge(u0)) / (top - SHOP_EAVES))
        };
        if wide > 0.1 {
            slab(
                s,
                C(0x9fc0ca),
                f,
                [middle - wide, middle + wide],
                [y - 0.012, y],
                [0.02, 0.032],
            );
        }
    }
    slab(
        s,
        WHITE,
        f,
        [middle - 0.42, middle + 0.42],
        [33.05, 33.95],
        [0.02, 0.06],
    );
    vents(
        s,
        [C(0x70767a), C(0xc9cecd)],
        f.moved(0.0, 0.0, 0.06),
        &[middle],
        33.5,
        [0.32, 0.36],
    );
    for way in [-1.0, 1.0] {
        let end = middle + way * (half + 0.35);
        let slope = (top - SHOP_EAVES) / half;
        bar(
            s,
            WHITE,
            f,
            [end, top - slope * (half + 0.35) - 0.1],
            [middle, top - 0.1],
            0.2,
            [0.3, 0.36],
        );
    }
    // The awning of ribbed metal on wooden brackets.
    let (near, high) = (SHOP[1] - 1.75, 32.45);
    SITE.slope(
        s,
        [RUST, C(0x5d4a42)],
        &[
            [u0, 31.95, near],
            [u1 + 0.1, 31.95, near],
            [u1 + 0.1, high, SHOP[1]],
            [u0, high, SHOP[1]],
        ],
    );
    for i in 0..=40 {
        let u = u0 + 0.02 + i as f32 * (u1 + 0.06 - u0) / 40.0;
        SITE.slope(
            s,
            [C(0x9d5546), RUST],
            &[
                [u, 31.975, near],
                [u + 0.05, 31.975, near],
                [u + 0.05, high + 0.025, SHOP[1]],
                [u, high + 0.025, SHOP[1]],
            ],
        );
    }
    for u in [u0 + 0.2, 11.5, 13.4, u1 - 0.2] {
        let g = SITE.right(u);
        bar(
            s,
            C(0x8d9aa0),
            g,
            [SHOP[1] - 0.02, 31.55],
            [near + 0.5, 32.02],
            0.08,
            [-0.04, 0.04],
        );
    }
    for u in [SHOP_DOOR - 1.05, SHOP_DOOR + 1.05] {
        let (foot, y) = (STOOP[1] - 0.68, FLOOR - 0.06);
        iron_rail(
            s,
            &SITE,
            &[
                [u, map::ground(SITE.at(u, foot)), foot],
                [u, y, STOOP[1]],
                [u, y, STOOP[1] + 0.35],
            ],
        );
    }
}

/// The sides and the back: plain boards, with windows whose number is made up.
fn back(s: &mut Scene) {
    let low = 29.0;
    let west = SITE.left(WING[0]);
    siding(s, west, [-WING[3], -WING[1]], [low, 32.15]);
    for v in [6.4, 11.2] {
        window(s, &PAINT, west, [-v, 0.42], [29.9, 31.6], PANES);
    }
    siding(s, SITE.left(HOUSE[0]), [-WING[1], -HOUSE[1]], [low, 32.5]);
    let east = SITE.right(SHOP[2]);
    siding(s, east, [SHOP[1], SHOP[3]], [low, SHOP_EAVES - 0.08]);
    for v in [2.4, 6.6, 11.0] {
        window(s, &PAINT, east, [v, 0.42], [30.0, 31.7], PANES);
    }
    siding(s, SITE.behind(WING[3]), [-WING[2], -WING[0]], [low, 32.15]);
    let f = SITE.behind(SHOP[3]);
    siding(s, f, [-SHOP[2], -SHOP[0]], [low, SHOP_EAVES - 0.08]);
    for u in [-14.6, -10.4] {
        window(s, &PAINT, f, [u, 0.42], [30.0, 31.7], PANES);
    }
    window(s, &PAINT, SITE.behind(WING[3]), [0.0, 0.42], [29.9, 31.6], PANES);
    siding(s, SITE.behind(COURT[3]), [-COURT[2], -COURT[0]], [low, 31.6]);
    let ground = map::ground(SITE.at(5.4, COURT[3] + 0.5));
    let f = SITE.behind(COURT[3]);
    slab(s, WHITE, f, [-6.0, -4.9], [ground - 0.1, ground + 2.12], [0.0, 0.055]);
    leaf(s, f, [-5.45, 0.45], [ground, ground + 2.03], [C(0xd9dcda), C(0xc3c8c6)]);
    siding(s, SITE.right(WING[2]), [COURT[3], WING[3]], [low, 32.15]);
    siding(s, SITE.left(SHOP[0]), [-SHOP[3], -COURT[3]], [low, SHOP_EAVES - 0.08]);
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, WHITE];
    let [ridge, top] = RIDGE;
    let (a, b) = (HOUSE[0] - 0.3, HOUSE[2] + 0.02);
    let knee = 32.62;
    // Steep from the ridge to the wall, then flatter over the porch, whose edge is white.
    SITE.slope(
        s,
        paint,
        &[
            [a, knee, HOUSE[1] - 0.1],
            [b, knee, HOUSE[1] - 0.1],
            [b, top, ridge],
            [a, top, ridge],
        ],
    );
    SITE.slope(
        s,
        [C(0xe9eae8), WHITE],
        &[
            [a, 32.02, PORCH[1] - 0.35],
            [b, 32.02, PORCH[1] - 0.35],
            [b, knee, HOUSE[1] - 0.1],
            [a, knee, HOUSE[1] - 0.1],
        ],
    );
    SITE.cuboid(s, WHITE, [a, b], [31.9, 32.0], [PORCH[1] - 0.36, PORCH[1] - 0.31]);
    SITE.slope(
        s,
        paint,
        &[
            [a, top, ridge],
            [b, top, ridge],
            [b, 33.95, HOUSE[3] + 0.3],
            [a, 33.95, HOUSE[3] + 0.3],
        ],
    );
    // The end of the house over the wing and the drive, and the wall over the court.
    let f = SITE.left(HOUSE[0]);
    poly(
        s,
        BLUE,
        f,
        &[
            [-HOUSE[3], 32.4],
            [-HOUSE[1], 32.4],
            [-HOUSE[1], 32.6],
            [-ridge, top - 0.06],
            [-HOUSE[3], 33.9],
        ],
        0.014,
    );
    let f = SITE.behind(HOUSE[3]);
    slab(s, BLUE, f, [-SHOP[0], -WING[2]], [31.6, 33.9], [0.0, 0.014]);
    SITE.gable(
        s,
        [ROOF, WHITE, BLUE],
        [WING[0] - 0.3, WING[1] - 0.3, WING[2] + 0.3, WING[3] + 0.3],
        true,
        [32.1, 34.15],
        0.3,
    );
    let [middle, top] = SHOP_RIDGE;
    let half = (SHOP[2] - SHOP[0]) / 2.0;
    let fall = (top - SHOP_EAVES) / half;
    let out = half + 0.35;
    for way in [-1.0, 1.0] {
        let (u, y) = (middle + way * out, top - fall * out);
        SITE.slope(
            s,
            paint,
            &[
                [middle, top, SHOP[1] - 0.36],
                [middle, top, SHOP[3] + 0.3],
                [u, y, SHOP[3] + 0.3],
                [u, y, SHOP[1] - 0.36],
            ],
        );
    }
    let f = SITE.behind(SHOP[3]);
    poly(
        s,
        BLUE,
        f,
        &[
            [-SHOP[2], SHOP_EAVES - 0.1],
            [-SHOP[0], SHOP_EAVES - 0.1],
            [-middle, top - 0.06],
        ],
        0.014,
    );
    SITE.cuboid(
        s,
        C(0xe9eae8),
        [COURT[0], COURT[2]],
        [31.6, 31.75],
        [COURT[1], COURT[3] + 0.15],
    );
    for [x, z, y] in [
        [-662.6, 386.1, 34.0],
        [-658.9, 387.8, 34.5],
        [-657.5, 381.9, 31.75],
        [-658.0, 383.4, 31.75],
    ] {
        lathe(
            s,
            C(0x8e9294),
            [x, z],
            &[(y - 0.4, 0.06), (y + 0.35, 0.06), (y + 0.36, 0.11), (y + 0.45, 0.02)],
            8,
            0.0,
        );
    }
}

fn cabinet(s: &mut Scene) {
    let ([x, z], [wide, deep, tall]) = CABINET;
    let y = map::ground(Vec2::new(x, z));
    let along = SITE.turned(Vec2::X);
    block(
        s,
        C(0x9aa79d),
        Vec3::new(x, y - 0.05, z),
        along,
        Vec3::new(wide + 0.15, 0.3, deep + 0.15),
    );
    block(
        s,
        C(0x8fb3a4),
        Vec3::new(x, y + 0.1 + (tall - 0.1) / 2.0, z),
        along,
        Vec3::new(wide, tall - 0.1, deep),
    );
}
