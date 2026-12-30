//! 761 Poplar Street: an office of the 1960s with two floors of dark glass between walls of white brick.
//!
//! Its own axes have `u` to the east along Poplar Street, from the corner of the front, and `v` in from the street to the
//! north. Heights are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in
//! `docs/research/poplar-st-761.md`.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{house::Site, kit::Model, outdoors, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0372"],
    address: "761 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, heights, terrace, canopy, the places to park with their lines, arrows and hedges",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, the assessor's sketch and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: glass, pale bands, brick, canopy with its number, planters, letter boxes",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 13 May 2026",
        },
        Evidence {
            what: "The back, which no photo shows. The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-259.3, 287.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([0.0, 0.0, WIDE, REAR]), TOP),
            (SITE.plan([CANOPY[0], -2.4, CANOPY[1], 0.0]), 16.6),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        draw(s);
    },
    ground,
};

const WIDE: f32 = 20.5;
const REAR: f32 = 17.3;
const FOOT: f32 = 10.0;
const TOP: f32 = 20.75;
const FLOOR: f32 = 13.25;
const CANOPY: [f32; 2] = [8.9, 12.3];
/// Pots with a small cypress, and low troughs between them.
const TREES: [f32; 4] = [3.6, 7.4, 13.4, 16.6];
const TROUGHS: [f32; 4] = [1.6, 5.5, 15.0, 18.6];
const MAIL: [f32; 4] = [-1.75, -1.0, -0.2, -0.5];
/// The lines of the places to park.
const STOPS: [f32; 6] = [-6.6, -9.3, -12.0, -14.7, -17.4, -20.1];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-269.6, 295.0, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(SITE.plan([0.0, -2.75, WIDE, 0.0]), FLOOR, 2.6, Mat::Putty, Mat::Putty);
    outdoors::steps(
        &mut m,
        SITE.at(10.6, -3.75),
        SITE.at(10.6, -2.74),
        1.5,
        [13.05, FLOOR],
        Mat::Putty,
    );
    m
});

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &SITE.plan([1.0, -22.0, WIDE - 0.5, -2.7]), 1);
    for v in STOPS.into_iter().chain([-3.9]) {
        for u in [[1.0, 5.6], [14.8, 19.2]] {
            s.lay(tile, Mat::YellowPaint, &SITE.plan([u[0], v - 1.36, u[1], v - 1.26]), 2);
        }
    }
    // An arrow with two heads at the way out.
    let arrow = |points: &[[f32; 2]]| {
        points
            .iter()
            .map(|&[u, v]| SITE.at(u, v).into())
            .collect::<Vec<[f32; 2]>>()
    };
    s.lay(
        tile,
        Mat::YellowPaint,
        &arrow(&[[10.7, -21.8], [11.3, -21.8], [11.3, -20.8], [10.7, -20.8]]),
        2,
    );
    for way in [-1.0, 1.0] {
        let mut limb = vec![
            [11.0, -21.0],
            [11.0 + way * 1.1, -20.3],
            [11.0 + way * 1.0, -19.95],
            [11.0, -20.6],
        ];
        let mut head = vec![
            [11.0 + way * 0.95, -20.75],
            [11.0 + way * 2.0, -19.9],
            [11.0 + way * 0.7, -19.6],
        ];
        if way < 0.0 {
            limb.reverse();
            head.reverse();
        }
        s.lay(tile, Mat::YellowPaint, &arrow(&limb), 2);
        s.lay(tile, Mat::YellowPaint, &arrow(&head), 2);
    }
}

const BRICK: Ink = C(0xdedbd2);
const JOINT: Ink = C(0xa9a59b);
const PALE: Ink = C(0xd9cfb6);
const GLASS: Ink = C(0x2d2b2b);
const BLIND: Ink = C(0x4a423b);
const BAR: Ink = C(0x5b5148);
const COPING: Ink = C(0x77808a);

fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    // The front of glass, set back a little between the ends of both walls.
    let (a, b, set) = (0.4, WIDE - 0.4, -0.35);
    let rows = [
        ([FLOOR, 16.2], GLASS),
        ([16.2, 17.1], PALE),
        ([17.1, 19.8], GLASS),
        ([19.8, 20.5], PALE),
    ];
    for (y, paint) in rows {
        slab(s, paint, f, [a, b], y, [set - 0.1, set]);
    }
    let count = 22;
    let wide = (b - a) / count as f32;
    for i in 0..=count {
        let u = a + wide * i as f32;
        slab(
            s,
            BAR,
            f,
            [(u - 0.03).max(a), (u + 0.03).min(b)],
            [FLOOR, 20.5],
            [set, set + 0.07],
        );
        // Behind some of the panes a blind can be seen.
        if i < count && i * 7 % 5 < 2 {
            for y in [[FLOOR + 0.1, 16.1], [17.2, 19.7]] {
                panel(s, BLIND, f, [u + 0.1, u + wide - 0.1], y, set + 0.004);
            }
        }
    }
    for y in [FLOOR + 0.05, 16.2, 17.1, 19.8] {
        slab(s, BAR, f, [a, b], [y - 0.04, y + 0.04], [set, set + 0.06]);
    }
    slab(s, BAR, f, [a, b], [17.75, 17.8], [set, set + 0.055]);
    // The doors under the canopy.
    let c = 10.6;
    for x in [-0.46, 0.46] {
        slab(
            s,
            C(0x3a332d),
            f,
            [c + x - 0.45, c + x + 0.45],
            [FLOOR + 0.005, FLOOR + 2.15],
            [set, set + 0.09],
        );
        slab(
            s,
            C(0x23262a),
            f,
            [c + x - 0.36, c + x + 0.36],
            [FLOOR + 0.2, FLOOR + 2.05],
            [set, set + 0.096],
        );
        slab(
            s,
            C(0xb9b9b4),
            f,
            [c + x * 0.25 - 0.02, c + x * 0.25 + 0.02],
            [FLOOR + 0.8, FLOOR + 1.3],
            [set + 0.096, set + 0.14],
        );
    }
    SITE.cuboid(s, PALE, CANOPY, [16.2, 16.6], [-2.4, -set]);
    SITE.cuboid(
        s,
        C(0xe8e2d0),
        [CANOPY[0] + 0.1, CANOPY[1] - 0.1],
        [16.17, 16.2],
        [-2.3, -set],
    );
    for u in [9.9, 11.3] {
        slab(
            s,
            M(Mat::SignGlow),
            SITE.facing(-1.2),
            [u - 0.12, u + 0.12],
            [16.15, 16.17],
            [-0.12, 0.12],
        );
    }
    let edge = SITE.facing(-2.4);
    s.letters(Mat::Charcoal, "761", edge.p(c, 16.4, 0.01), edge.right, edge.out, 0.045);
    // The walls of white brick, the back and the roof.
    for (own, span) in [(SITE.left(0.0), [-REAR, 0.0]), (SITE.right(WIDE), [0.0, REAR])] {
        slab(s, BRICK, own, span, [FOOT, TOP - 0.12], [-0.4, 0.0]);
        courses(s, own, span);
    }
    for u in [[0.0, a], [b, WIDE]] {
        courses(s, f, u);
    }
    let back = SITE.behind(REAR);
    slab(s, BRICK, back, [-WIDE + 0.4, -0.4], [FOOT, TOP - 0.12], [-0.3, 0.0]);
    courses(s, back, [-WIDE, 0.0]);
    for u in [2.6, 6.2, 13.8, 17.6] {
        for y in [[14.4, 15.8], [17.9, 19.3]] {
            slab(s, BAR, back, [-u - 0.75, -u + 0.75], y, [0.0, 0.03]);
            slab(
                s,
                GLASS,
                back,
                [-u - 0.68, -u + 0.68],
                [y[0] + 0.07, y[1] - 0.07],
                [0.0, 0.04],
            );
        }
    }
    slab(s, C(0x5d5a55), back, [-10.6, -9.6], [11.6, 13.75], [0.0, 0.04]);
    SITE.cuboid(s, COPING, [-0.03, WIDE + 0.03], [TOP - 0.25, TOP], [-0.03, 0.4]);
    SITE.cuboid(
        s,
        COPING,
        [0.4, WIDE - 0.4],
        [TOP - 0.12, TOP],
        [REAR - 0.35, REAR + 0.03],
    );
    for u in [[-0.03, 0.4], [WIDE - 0.4, WIDE + 0.03]] {
        SITE.cuboid(s, COPING, u, [TOP - 0.12, TOP], [0.4, REAR + 0.03]);
    }
    SITE.level(
        s,
        C(0x6d6c69),
        &[
            [0.4, 0.3],
            [WIDE - 0.4, 0.3],
            [WIDE - 0.4, REAR - 0.3],
            [0.4, REAR - 0.3],
        ],
        TOP - 0.35,
        true,
    );
    for [u, v] in [[9.2, 12.6], [14.0, 12.8]] {
        SITE.cuboid(
            s,
            C(0x9a9c98),
            [u - 0.4, u + 0.4],
            [TOP - 0.35, TOP + 0.35],
            [v - 0.35, v + 0.35],
        );
    }
    yard(s);
}

/// The joints of the brick: long lines, and short ones here and there.
fn courses(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let mut y = 12.0;
    while y < TOP - 0.2 {
        panel(s, JOINT, f, [a, b], [y - 0.008, y + 0.008], 0.004);
        y += 0.2;
    }
}

fn yard(s: &mut Scene) {
    for u in TREES {
        let p = SITE.at(u, -1.3);
        lathe(
            s,
            C(0xb7b2a5),
            [p.x, p.y],
            &[
                (FLOOR, 0.2),
                (FLOOR + 0.08, 0.2),
                (FLOOR + 0.12, 0.15),
                (FLOOR + 0.55, 0.32),
                (FLOOR + 0.65, 0.36),
                (FLOOR + 0.7, 0.3),
            ],
            12,
            0.0,
        );
        for (y, r) in [(0.95, 0.34), (1.25, 0.28), (1.55, 0.2), (1.82, 0.12)] {
            s.mat(Mat::DarkLeaf)
                .tuft(Vec3::new(p.x, FLOOR + y, p.y), Vec3::new(r, 0.26, r));
        }
    }
    for u in TROUGHS {
        SITE.cuboid(s, C(0xc9c5ba), [u - 0.5, u + 0.5], [FLOOR, FLOOR + 0.3], [-1.0, -0.6]);
        SITE.cuboid(
            s,
            C(0x5a4a3a),
            [u - 0.44, u + 0.44],
            [FLOOR + 0.3, FLOOR + 0.31],
            [-0.95, -0.65],
        );
    }
    // Letter boxes at the western corner, and the meter at the eastern one.
    let [u0, v0, u1, v1] = MAIL;
    SITE.cuboid(s, C(0xb8b5aa), [u0, u1], [13.6, 14.9], [v0, v1]);
    for u in [u0 + 0.3, u1 - 0.3] {
        SITE.cuboid(
            s,
            C(0x9a978d),
            [u - 0.08, u + 0.08],
            [11.5, 13.6],
            [v0 + 0.15, v1 - 0.15],
        );
    }
    let f = SITE.facing(v0);
    for i in 1..8 {
        let u = u0 + (u1 - u0) * i as f32 / 8.0;
        panel(s, C(0x86837a), f, [u - 0.008, u + 0.008], [13.65, 14.85], 0.004);
    }
    for i in 1..5 {
        let y = 13.6 + 1.3 * i as f32 / 5.0;
        panel(s, C(0x86837a), f, [u0, u1], [y - 0.008, y + 0.008], 0.006);
    }
    SITE.cuboid(s, C(0xb7bec2), [19.6, 20.3], [FLOOR + 0.35, 14.75], [-2.4, -1.65]);
    SITE.cuboid(s, C(0x9ba0a2), [19.55, 20.35], [FLOOR, FLOOR + 0.35], [-2.45, -1.6]);
    // Yellow blocks before the wheels, on the slope of the ground.
    for (i, v) in STOPS.into_iter().enumerate() {
        let p = SITE.at(19.25, v);
        let y = map::ground(p);
        block(
            s,
            C(if i % 3 == 2 { 0xb9b092 } else { 0xc9a63a }),
            Vec3::new(p.x, y + 0.07, p.y),
            Vec3::Z,
            Vec3::new(1.8, 0.14, 0.16),
        );
    }
    // The hedge along the eastern edge.
    for i in 0..20 {
        let p = SITE.at(20.6, -3.6 - 0.95 * i as f32);
        let y = map::ground(p);
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, y + 0.5, p.y), Vec3::new(0.5, 0.65, 0.62));
    }
}
