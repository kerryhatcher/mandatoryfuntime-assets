//! The Johnston-Felton-Hay House at 934 Georgia Avenue: an Italian villa in red brick of the 1850s, with a white porch, a
//! curved stair of marble, and an eight-sided cupola on the roof.
//!
//! It stands square to the block, and places are in the block coordinates of the map. Heights are above the lab's floor,
//! 103.0 m above sea level. One can walk through it from the wine cellar to the lookout in the cupola. Sources are in
//! `docs/research/hay-house.md`.

mod grounds;
mod porch;
mod roofs;
mod rooms;
mod stairs;

mod walls;
mod west;

use std::{
    borrow::Cow,
    f32::consts::{FRAC_PI_2, FRAC_PI_4, FRAC_PI_8, PI},
    sync::LazyLock,
};

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look},
            kit::Model,
            outdoors::{rect, round, shrub, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Hay House, 934 Georgia Avenue",
    evidence: &[
        Evidence {
            what: "Outline of each part, eaves, roofs and chimneys",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Front, with the porch, the stair and the cupola",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, and Carol M. Highsmith's in the Library of Congress",
        },
        Evidence {
            what: "East side, with the round bay and the glazed porch",
            known: Known::Seen,
            from: "SAH Archipedia, GA-01-021-0023, second photo",
        },
        Evidence {
            what: "West side of the main part, with its bay of three sides",
            known: Known::Seen,
            from: "Two photos of the north-west corner on Wikimedia Commons, and the museum's plans of three floors",
        },
        Evidence {
            what: "The round end of the west wing, Ruth's room and the piers under it",
            known: Known::Measured,
            from: "The museum's plans, laid over the lidar survey, to about 0.5 m",
        },
        Evidence {
            what: "The brick walls that hold back the lawns, and the steps on the east",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, the county aerial photo of 2025 and the museum's plan of the ground floor",
        },
        Evidence {
            what: "Front of the east wing, and part of the back",
            known: Known::Seen,
            from: "National Register photos of 1971, 71000259",
        },
        Evidence {
            what: "Height of the cupola, scaled from photos: the lidar went through its glass",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Most windows at the back, those of the west wing's round end and of Ruth's room, and the south side of the glazed porch",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms, walls and doors of the ground, main and bedroom floors",
            known: Known::Measured,
            from: "The museum's own floor plans, by the measured width of the main part, to about 0.3 m",
        },
        Evidence {
            what: "Looks of the halls, parlors, dining room, ballroom, Ruth's room, bedrooms, great stair and cupola",
            known: Known::Seen,
            from: "A film round the house, a guide's film, and photos by Brian Brown and in the Library of Congress",
        },
        Evidence {
            what: "The linen closet behind the west niche of the landing",
            known: Known::Seen,
            from: "The museum's plan of the mezzanine, and films by C-SPAN and of a guide",
        },
        Evidence {
            what: "Heights of the ceilings, steps in each stair, sizes of the inner doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Attic rooms, the way from there to the cupola, kitchens, offices, back rooms and wine cellar inside",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Where most of the furniture stands",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-566.0, 54.0),
    open_ground: false,

    cellars: rooms::cellars,
    doors: rooms::doors,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        walls::draw(s);
        west::draw(s);
        roofs::draw(s);

        porch::MODEL.draw(s);
        porch::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

const BRICK: Ink = C(0x96402f);
const WHITE: Ink = C(0xf3f0e7);
const STONE: Ink = C(0xb8ab97);
const COPPER: Ink = C(0x94604a);
const PANE: Ink = C(0x2c3640);
const BAR: Ink = C(0x17191c);
const FOOT: f32 = 16.8;

/// Each part as its lowest x and z and its highest.
const MAIN: [f32; 4] = [-575.7, 47.5, -558.4, 60.6];
const WEST: [f32; 4] = [-583.0, 60.9, -572.3, 69.2];
const MID: [f32; 4] = [-572.3, 60.6, -562.3, 72.2];
const EAST: [f32; 4] = [-562.3, 61.2, -551.5, 69.9];
const GLAZED: [f32; 4] = [-561.6, 69.9, -551.9, 76.3];
/// The round ends of the wings: the middle of each, how far out it goes and which way it looks, in radians round from the x axis. The dining room is
/// in the east wing and the ballroom in the west one.
const BAYS: [([f32; 2], f32, f32); 2] = [([-551.5, 65.5], 2.1, 0.0), ([-583.0, 65.1], 2.1, PI)];

const MAIN_EAVE: f32 = 35.6;
const WING_EAVE: f32 = 29.5;
const MID_EAVE: f32 = 33.3;
const GLAZED_EAVE: f32 = 26.8;
/// The main floor, and the white belt under it.
const FLOOR: f32 = 22.9;
const BELT: f32 = 22.6;

const fn corners([x0, z0, x1, z1]: [f32; 4]) -> [[f32; 2]; 4] {
    [[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

static PLANS: [[[f32; 2]; 4]; 5] = [
    corners(MAIN),
    corners(WEST),
    corners(MID),
    corners(EAST),
    corners(GLAZED),
];

const fn block(plan: &'static [[f32; 2]], top: f32) -> Block {
    Block {
        plan: Cow::Borrowed(plan),
        foot: FOOT,
        top,
        wall: BRICK,
        look: Look::Blank,
    }
}

static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let tops = [MAIN_EAVE, WING_EAVE, MID_EAVE, WING_EAVE, GLAZED_EAVE].map(|eave| eave - 0.25);
    let bays = BAYS.map(|(at, r, _)| Block {
        plan: Cow::Owned(round(at.into(), r, 24)),
        foot: FOOT,
        top: 28.2,
        wall: BRICK,
        look: Look::Blank,
    });
    PLANS
        .iter()
        .zip(tops)
        .map(|(plan, top)| block(plan, top))
        .chain(bays)
        .chain([block(&west::BAY3_PLAN, west::BAY3_TOP)])
        .collect()
});

/// A wall of a part, seen from outside, with its middle at zero, and half its width.
fn side([x0, z0, x1, z1]: [f32; 4], out: Vec3) -> (Face, f32) {
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let (at, half) = match out {
        Vec3::NEG_Z => ([x, z0], (x1 - x0) / 2.0),
        Vec3::Z => ([x, z1], (x1 - x0) / 2.0),
        Vec3::NEG_X => ([x0, z], (z1 - z0) / 2.0),
        _ => ([x1, z], (z1 - z0) / 2.0),
    };
    (Face::new(Vec3::new(at[0], 0.0, at[1]), out), half)
}

/// The flat pieces of a curve about `at`, from `from` to `to` radians round from the x axis: each faces out, with half its width.
fn curve(at: [f32; 2], r: f32, from: f32, to: f32, count: usize) -> impl Iterator<Item = (Face, f32)> {
    let step = (to - from) / count as f32;
    (0..count).map(move |i| {
        let a = from + (i as f32 + 0.5) * step;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        (
            Face::new(Vec3::new(at[0], 0.0, at[1]) + out * r * (step / 2.0).cos(), out),
            r * (step / 2.0).sin().abs(),
        )
    })
}

/// The outer rim of a slab round a part, `grow` metres out from it. What lies behind the walls stays free for the rooms.
fn rim(s: &mut Scene, paint: Ink, [x0, z0, x1, z1]: [f32; 4], grow: f32, y: [f32; 2]) {
    const IN: f32 = 0.3;
    for z in [[z0 - grow, z0 + IN], [z1 - IN, z1 + grow]] {
        cube(s, paint, [x0 - grow, x1 + grow], y, z);
    }
    for x in [[x0 - grow, x0 + IN], [x1 - IN, x1 + grow]] {
        cube(s, paint, x, y, [z0 + IN - 0.01, z1 - IN + 0.01]);
    }
}

/// Half of a turned shape about `at`, on the side `way` radians round from the x axis: heights and radii from its foot up.
fn half_round(s: &mut Scene, paint: Ink, at: [f32; 2], way: f32, profile: &[(f32, f32)], pieces: usize) {
    let place = |a: f32, (y, r): (f32, f32)| Vec3::new(at[0] + r * a.cos(), y, at[1] + r * a.sin());
    for pair in profile.windows(2) {
        let (dy, dr) = (pair[1].0 - pair[0].0, pair[1].1 - pair[0].1);
        for i in 0..pieces {
            let a = |i: usize| way - FRAC_PI_2 + PI * i as f32 / pieces as f32;
            let (a, b) = (a(i), a(i + 1));
            let out = Vec3::new(((a + b) / 2.0).cos(), 0.0, ((a + b) / 2.0).sin());
            let corners = [
                place(a, pair[0]),
                place(b, pair[0]),
                place(b, pair[1]),
                place(a, pair[1]),
            ];
            sheet3(
                s,
                paint,
                &corners,
                corners[0] + (out * dy - Vec3::Y * dr).normalize() * 900.0,
            );
        }
    }
}

/// A white balustrade that stands on `v`, with a pier at each end.
fn balustrade(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], v: f32, piers: bool) {
    slab(s, WHITE, f, [u0, u1], [v, v + 0.12], [-0.09, 0.09]);
    slab(s, WHITE, f, [u0, u1], [v + 0.74, v + 0.88], [-0.11, 0.11]);
    if piers {
        for u in [u0, u1] {
            slab(s, WHITE, f, [u - 0.15, u + 0.15], [v - 0.01, v + 0.95], [-0.15, 0.15]);
        }
    }
    let count = ((u1 - u0) / 0.27).round().max(1.0) as usize;
    let step = (u1 - u0) / count as f32;
    for i in 0..count {
        let u = u0 + (i as f32 + 0.5) * step;
        slab(
            s,
            WHITE,
            f,
            [u - 0.045, u + 0.045],
            [v + 0.12, v + 0.74],
            [-0.045, 0.045],
        );
        slab(
            s,
            WHITE,
            f,
            [u - 0.075, u + 0.075],
            [v + 0.24, v + 0.46],
            [-0.075, 0.075],
        );
    }
}

/// A scrolled bracket that stands out from a wall, from its foot up to its head.
fn bracket(s: &mut Scene, f: Face, u: f32, [foot, head]: [f32; 2], deep: f32) {
    let across = Face::new(f.p(u, 0.0, 0.0), f.right);
    let way = across.right.dot(f.out);
    let high = head - foot;
    let mut points = vec![
        [0.0, foot],
        [deep * 0.35, foot + high * 0.08],
        [deep * 0.45, foot + high * 0.4],
        [deep * 0.95, foot + high * 0.62],
        [deep, head],
        [0.0, head],
    ]
    .into_iter()
    .map(|[d, v]: [f32; 2]| [d * way, v])
    .collect::<Vec<_>>();
    if way < 0.0 {
        points.reverse();
    }
    prism(s, WHITE, across, &points, [-0.1, 0.1]);
}
