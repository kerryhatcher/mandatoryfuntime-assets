//! 873 Washington Avenue: a plain white building of two floors, with doors along an open gallery on its eastern side.
//!
//! Its own axes have `u` to the north from the end at the street, and `v` in to the west from the edge of the gallery. Heights
//! are above the lab's floor, 103.0 m above sea level. The gallery can be walked on, the rooms are closed. Sources are in
//! `docs/research/washington-ave-873.md`.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::Model,
            outdoors::{self, handrail, shrub, steps},
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0345"],
    address: "873 Washington Ave",
    evidence: &[
        Evidence {
            what: "Outline, height, flat roof and the place of the stair",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Eastern side: gallery, iron rail, stair, doors, windows and colours",
            known: Known::Seen,
            from: "A street picture from the owner of the game, from the side and partly behind trees",
        },
        Evidence {
            what: "End at the street: pattern of diamonds and chevrons, windows, black awnings with a Q, air conditioner in a window, pipes and meter box, and the machine on the roof there",
            known: Known::Seen,
            from: "The owner's photo IMG_7499 of 28 December 2026. Places worked out from the corners of the building, to about 0.2 m. The photo ends 8 m from the eastern corner: what is beyond is not known",
        },
        Evidence {
            what: "The northern half of the gallery, the northern and the western side, and all sizes of doors and windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Machines and vents on the roof, concrete round the building, hedge and bush",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Two vending machines, air conditioners in the windows, two red bins",
            known: Known::Seen,
            from: "The same street picture. Their exact places are to about 1 m",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-465.5, 285.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([-0.2, -0.1, LONG + 0.2, DEEP + 0.2]), ROOF)],

    contents: |s| {
        MODEL.draw(s);
        draw(s);
    },
    ground: |s, tile| {
        for plan in YARD {
            s.lay(tile, Mat::Concrete, &SITE.plan(plan), 1);
        }
        s.lay(tile, Mat::Mulch, &SITE.plan([-7.6, 0.2, -6.0, 5.8]), 2);
        s.lay(tile, Mat::Mulch, &SITE.plan([16.4, -1.4, 21.4, -0.1]), 2);
    },
};

const WHITE: Ink = C(0xe6e4dd);
const TRIM: Ink = C(0xf4f3ef);
const DARK: Ink = C(0x33302f);
const IRON: Ink = C(0x2b2b2d);
const GLASS: Ink = C(0x8a969c);

const BLACK: Ink = C(0x1b1b1e);
const SEAM: Ink = C(0xcfc8ae);
const SEA: Ink = C(0x5f9a98);
const BLUE: Ink = C(0x3c5a94);
const LEAF: Ink = C(0x2f8f63);
const NIGHT: Ink = C(0x2b2d42);
const SLATE: Ink = C(0x5a5a5f);
/// The windows of the end at the street: the middle, half the width, from the sill to the top, and half the width of the awning.
const ENDS: [(f32, f32, [f32; 2], f32); 4] = [
    (2.76, 0.62, [26.6, 27.8], 0.94),
    (5.8, 0.3, [26.95, 27.8], 0.45),
    (2.76, 0.62, [23.6, 24.95], 0.94),
    (5.8, 0.3, [23.95, 24.95], 0.45),
];
/// How far an awning stands out, and how far it comes down.
const OVER: f32 = 0.5;
const DROP: f32 = 0.62;
/// The middles of the fours of diamonds on the upper floor.
const FOURS: [[f32; 2]; 5] = [[4.44, 27.55], [5.85, 26.25], [2.75, 25.86], [7.29, 27.5], [1.55, 27.52]];
/// The single ones below.
const SINGLES: [([f32; 2], Ink); 18] = [
    ([7.45, 24.99], BLUE),
    ([7.23, 24.59], SEA),
    ([7.42, 24.16], SEA),
    ([7.02, 24.17], SEA),
    ([7.21, 23.77], LEAF),
    ([7.4, 23.34], SEA),
    ([7.0, 23.34], SLATE),
    ([6.43, 24.59], BLACK),
    ([5.01, 24.18], BLUE),
    ([5.19, 23.78], NIGHT),
    ([5.19, 24.6], BLACK),
    ([4.18, 23.36], SLATE),
    ([4.0, 24.6], LEAF),
    ([4.19, 24.16], NIGHT),
    ([1.5, 24.2], BLUE),
    ([5.41, 24.18], SLATE),
    ([7.62, 23.69], NIGHT),
    ([1.3, 24.55], SEA),
];

const FOOT: f32 = 21.4;
const LONG: f32 = 22.1;
const DEEP: f32 = 11.5;
/// Where the gallery begins, and how deep it is.
const START: f32 = 4.5;
const RECESS: f32 = 1.4;
const GROUND: f32 = 22.75;
const UPPER: f32 = 25.4;
const ROOF: f32 = 28.3;
/// The stair, along the gallery: from the ground to the landing.
const STAIR: [f32; 2] = [8.6, 12.6];
const LANDING: f32 = 13.8;
const OUT: f32 = -1.1;
/// The hedge at the street, and the round bush at the northern end of the gallery, each with its size.
const SHRUBS: [([f32; 2], f32); 5] = [
    ([-6.8, 1.0], 0.7),
    ([-6.7, 2.2], 0.75),
    ([-6.8, 3.5], 0.75),
    ([-6.9, 4.8], 0.65),
    ([20.2, -1.0], 0.95),
];
/// The concrete: before the southern end, the lane along the gallery, and the yard behind.
const YARD: [[f32; 4]; 4] = [
    [-5.6, -1.4, 0.0, 15.2],
    [0.0, -5.8, LONG, RECESS],
    [LONG, -5.8, 29.6, 15.2],
    [-10.5, -5.8, 0.0, -1.4],
];
/// Vending machines under the gallery, `[u, v]`, and their colours.
const MACHINES: [([f32; 2], u32); 2] = [([7.55, 1.0], 0xb23a38), ([8.46, 1.0], 0x2c4f8f)];
const BINS: [[f32; 2]; 2] = [[-7.9, 6.6], [-8.0, 7.5]];
/// The pale skip in the yard behind.
const SKIP: [f32; 2] = [27.6, 13.7];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-459.8, 296.3, -90.0));

/// The rails of the gallery and the landing.
fn rails() -> [[[f32; 2]; 2]; 5] {
    [
        [[START, 0.06], [STAIR[1], 0.06]],
        [[LANDING, 0.06], [LONG - 0.06, 0.06]],
        [[LONG - 0.06, 0.06], [LONG - 0.06, RECESS]],
        [[STAIR[1], OUT + 0.05], [LANDING - 0.05, OUT + 0.05]],
        [[LANDING - 0.05, OUT + 0.05], [LANDING - 0.05, 0.06]],
    ]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(
        SITE.plan([START, 0.0, LONG, RECESS]),
        UPPER,
        0.18,
        Mat::Concrete,
        Mat::Cream,
    );
    m.floor(
        SITE.plan([STAIR[1], OUT, LANDING, 0.0]),
        UPPER,
        0.18,
        Mat::Concrete,
        Mat::Cream,
    );
    let middle = OUT / 2.0;
    let (foot, head) = (SITE.at(STAIR[0], middle), SITE.at(STAIR[1], middle));
    let y = [map::ground(foot), UPPER];
    steps(&mut m, foot, head, 1.05, y, Mat::Concrete);
    for v in [OUT + 0.03, -0.03] {
        handrail(&mut m, SITE.at(STAIR[0], v), SITE.at(STAIR[1], v), y, Mat::Charcoal);
    }
    m
});

fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.07, u + half + 0.07],
        [low - 0.07, high + 0.07],
        [0.0, 0.03],
    );
    let middle = (low + high) / 2.0;
    slab(s, GLASS, f, [u - half, u + half], [low, middle - 0.02], [0.0, 0.037]);
    slab(s, GLASS, f, [u - half, u + half], [middle + 0.02, high], [0.0, 0.037]);
}

fn door(s: &mut Scene, f: Face, u: f32, floor: f32) {
    slab(s, TRIM, f, [u - 0.53, u + 0.53], [floor, floor + 2.13], [0.0, 0.03]);
    slab(
        s,
        DARK,
        f,
        [u - 0.45, u + 0.45],
        [floor + 0.01, floor + 2.05],
        [0.0, 0.037],
    );
    slab(
        s,
        C(0xb8b2a2),
        f,
        [u + 0.32, u + 0.38],
        [floor + 0.98, floor + 1.04],
        [0.0, 0.08],
    );
}

/// An awning of black cloth over a window.
fn awning(s: &mut Scene, v: f32, half: f32, top: f32, words: &str) {
    let site = &*SITE;
    let (out, drop) = (OVER, DROP);
    let low = top - drop;
    site.slope(
        s,
        [BLACK, BLACK],
        &[
            [0.0, top, v - half],
            [-out, low, v - half],
            [-out, low, v + half],
            [0.0, top, v + half],
        ],
    );
    site.cuboid(
        s,
        BLACK,
        [-out - 0.008, -out + 0.008],
        [low - 0.16, low],
        [v - half, v + half],
    );
    poly(
        s,
        BLACK,
        site.facing(v - half),
        &[[0.0, top], [-out, low], [-out, low - 0.1], [0.0, low - 0.1]],
        0.0,
    );
    poly(
        s,
        BLACK,
        site.behind(v + half),
        &[[0.0, top], [out, low], [out, low - 0.1], [0.0, low - 0.1]],
        0.0,
    );
    let f = site.left(0.0);
    let up = (Vec3::Y * drop - f.out * out).normalize();
    let over = (Vec3::Y * out + f.out * drop).normalize();
    s.letters_along(
        Mat::Trim,
        words,
        f.p(-v, top - drop * 0.45, out * 0.45) + over * 0.02,
        (f.right, up),
        over,
        0.036,
    );
}

/// The painted end at the street.
fn painted_end(s: &mut Scene) {
    let site = &*SITE;
    let f = site.left(0.0);
    // Rows of chevrons on the seams of the panels.
    for row in 0..11 {
        let y = 27.62 - 0.42 * row as f32;
        panel(s, SEAM, f, [-DEEP, -0.6], [y - 0.006, y + 0.006], 0.004);
        for i in 0..32 {
            let u = -0.95 - 0.33 * i as f32 - 0.1 * (row % 2) as f32;
            for side in [-1.0, 1.0] {
                poly(
                    s,
                    SEAM,
                    f,
                    &[
                        [u + side * 0.075, y + 0.006],
                        [u + side * 0.055, y + 0.006],
                        [u, y + 0.115],
                        [u, y + 0.14],
                    ],
                    0.004,
                );
            }
        }
    }
    let mut diamond = |[v, y]: [f32; 2], ink: Ink| {
        poly(
            s,
            ink,
            f,
            &[[-v - 0.14, y], [-v, y - 0.23], [-v + 0.14, y], [-v, y + 0.23]],
            0.008,
        )
    };
    for [v, y] in FOURS {
        for (across, up) in [(0.0, 0.43), (-0.21, 0.0), (0.21, 0.0), (0.0, -0.42)] {
            diamond([v + across, y + up], SEA);
        }
    }
    for (at, ink) in SINGLES {
        diamond(at, ink);
    }
    for (v, half, y, wide) in ENDS {
        window(s, f, -v, half, y);
        awning(s, v, wide, y[1] + 0.27, if half > 0.5 { "Q" } else { "" });
    }
    // The air conditioner upstairs, and the board that fills the rest of its half of the window.
    slab(s, C(0xb79a72), f, [-3.36, -2.16], [26.62, 27.05], [0.03, 0.045]);
    slab(s, C(0xd5d3ca), f, [-3.2, -2.7], [26.64, 27.02], [0.04, 0.34]);
    slab(s, C(0x4d4c49), f, [-3.15, -2.75], [26.68, 26.98], [0.34, 0.346]);
    // Pipes and wires down the wall, and the box of the meter.
    slab(s, TRIM, f, [-7.77, -7.7], [24.46, 28.0], [0.0, 0.07]);
    slab(s, C(0xa9a9a4), f, [-7.92, -7.54], [24.0, 24.46], [0.0, 0.16]);
    slab(s, BLACK, f, [-6.83, -6.76], [23.4, 28.0], [0.0, 0.06]);
    slab(s, BLACK, f, [-7.7, -1.2], [26.03, 26.045], [0.012, 0.027]);
}

fn draw(s: &mut Scene) {
    let site = &*SITE;
    let y = [FOOT, ROOF - 0.25];
    let (end, side) = (site.facing(0.6), site.facing(RECESS));
    for (f, u) in [
        (end, [0.0, START]),
        (side, [START, LONG]),
        (site.right(START), [0.6, RECESS]),
        (site.right(LONG), [RECESS, DEEP]),
        (site.left(0.0), [-DEEP, -0.6]),
        (site.behind(DEEP), [-LONG, 0.0]),
    ] {
        slab(s, WHITE, f, u, y, [-0.2, 0.0]);
    }
    // The flat roof reaches over the gallery, with a white edge.
    site.cuboid(
        s,
        TRIM,
        [-0.2, LONG + 0.2],
        [ROOF - 0.25, ROOF - 0.01],
        [-0.1, DEEP + 0.2],
    );
    site.level(
        s,
        C(0x8c8c88),
        &[
            [-0.2, -0.1],
            [LONG + 0.2, -0.1],
            [LONG + 0.2, DEEP + 0.2],
            [-0.2, DEEP + 0.2],
        ],
        ROOF,
        true,
    );
    for floor in [GROUND, UPPER] {
        window(s, end, 2.9, 0.6, [floor + 0.95, floor + 2.05]);
        for u in [6.0, 11.0, 16.0] {
            door(s, side, u, floor);
            window(s, side, u + 1.6, 0.5, [floor + 1.0, floor + 2.05]);
            door(s, side, u + 3.4, floor);
        }
        for v in [3.2, 8.4] {
            window(s, site.right(LONG), v, 0.6, [floor + 0.95, floor + 2.05]);
        }
        for u in [3.0, 8.0, 13.0, 18.5] {
            window(s, site.behind(DEEP), -u, 0.6, [floor + 0.95, floor + 2.05]);
        }
    }
    painted_end(s);
    // The dark edge of the roof over the white board.
    site.cuboid(
        s,
        BLACK,
        [-0.23, -0.12],
        [ROOF - 0.04, ROOF + 0.05],
        [-0.13, DEEP + 0.23],
    );
    // The rails, of iron, and thin posts up to the roof.
    for [a, b] in rails() {
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let mut piece = |p: Vec2, q: Vec2, y: [f32; 2], half: f32| {
            site.cuboid(
                s,
                IRON,
                [p.x.min(q.x) - half, p.x.max(q.x) + half],
                y,
                [p.y.min(q.y) - half, p.y.max(q.y) + half],
            )
        };
        piece(a, b, [UPPER + 0.95, UPPER + 1.0], 0.02);
        piece(a, b, [UPPER + 0.1, UPPER + 0.13], 0.014);
        let count = (a.distance(b) / 0.13).ceil() as usize;
        for i in 0..=count {
            let p = a.lerp(b, i as f32 / count as f32);
            piece(p, p, [UPPER + 0.13, UPPER + 0.95], 0.008);
        }
    }
    for u in [START + 0.06, 8.4, 14.0, 18.0, LONG - 0.06] {
        site.cuboid(s, IRON, [u - 0.03, u + 0.03], [UPPER, ROOF - 0.25], [0.03, 0.09]);
    }
    for ([u, v], size) in SHRUBS {
        shrub(s, site.at(u, v), size, Mat::DarkLeaf);
    }
    for ([u, v], rgb) in MACHINES {
        let at = site.at(u, v);
        yard::machine(s, at, map::ground(at), -SITE.0.v, rgb);
    }
    for [u, v] in BINS {
        yard::cart(s, site.at(u, v), -SITE.0.u, 0xa02c36);
    }
    let at = site.at(SKIP[0], SKIP[1]);
    let along = site.turned(Vec2::Y);
    s.mat(Mat::Cream)
        .block(outdoors::up(at, 0.5), along, glam::Vec3::new(1.55, 1.2, 2.05));
    s.mat(Mat::Trim)
        .block(outdoors::up(at, 1.12), along, glam::Vec3::new(1.65, 0.06, 2.15));
    // Air conditioners in the windows upstairs, and machines and pipes on the roof.
    for u in [7.6, 12.6, 17.6] {
        slab(
            s,
            C(0xd5d3ca),
            side,
            [u - 0.33, u + 0.33],
            [UPPER + 1.0, UPPER + 1.42],
            [0.03, 0.3],
        );
        slab(
            s,
            C(0x7d7c76),
            side,
            [u - 0.28, u + 0.28],
            [UPPER + 1.05, UPPER + 1.37],
            [0.3, 0.306],
        );
    }
    for ([u, v], tall) in [([20.3, 5.9], 0.55), ([1.4, 6.4], 0.9)] {
        site.cuboid(
            s,
            C(0xb9b7ae),
            [u - 0.4, u + 0.4],
            [ROOF - 0.05, ROOF + tall],
            [v - 0.4, v + 0.4],
        );
        site.cuboid(
            s,
            DARK,
            [u - 0.28, u + 0.28],
            [ROOF + tall, ROOF + tall + 0.02],
            [v - 0.28, v + 0.28],
        );
    }
    for ([u, v], r, tall) in [
        ([20.4, 7.3], 0.35, 0.8),
        ([15.5, 3.7], 0.45, 0.3),
        ([15.9, 5.7], 0.12, 0.4),
        ([11.7, 5.7], 0.12, 0.4),
        ([10.1, 5.7], 0.12, 0.4),
        ([5.5, 5.7], 0.12, 0.4),
    ] {
        let p = site.at(u, v);
        lathe(
            s,
            C(0x8e8f8c),
            [p.x, p.y],
            &[
                (ROOF - 0.05, r),
                (ROOF + tall, r),
                (ROOF + tall + 0.03, r * 1.2),
                (ROOF + tall + 0.1, 0.0),
            ],
            12,
            0.0,
        );
    }
}
