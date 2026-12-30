//! 910 High Street: a house of 1871 with blue boards, red shutters and a red metal roof, a porch with a fringe of fretwork, a
//! low part behind it, a sunroom on posts, and a garden within white walls.
//!
//! Its own axes have `u` to the west along the street, from the eastern corner of the front wall, and `v` in from there to the
//! south. Heights are above the lab's floor, 103.0 m above sea level. The rooms are empty: nothing of those who live or lived
//! here is shown. Sources are in `docs/research/high-st-910.md`.

mod outside;
mod rooms;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{facade::*, house::Site, kit::Model, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0635"],
    address: "910 High St",
    evidence: &[
        Evidence {
            what: "Outline, roofs, chimneys, sunroom, deck, garden and the slope of the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front, back, porch, deck, outside stair on the western side, garden walls",
            known: Known::Seen,
            from: "Photos of a listing at coldwellbankerhomes.com, 2025 or 2026",
        },
        Evidence {
            what: "Rooms: which leads to which, their colours, floors, ceilings, mantels, kitchen and stair",
            known: Known::Seen,
            from: "Photos of the same listing",
        },
        Evidence {
            what: "Sizes of the rooms, the second bath, where the outside stair reaches the upper floor, and what its door leads to. No plan was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Eastern and western walls, which photos show only from within or from an angle",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-545.7, 533.0),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || {
        vec![
            (SITE.plan([-OVER, -OVER, WIDE + OVER, MAIN + OVER]), RIDGE),
            (SITE.plan([-0.3, MAIN, WIDE + 0.3, REAR + 0.3]), 36.8),
            (SITE.plan(SUNROOM), 31.95),
            (SITE.plan(PORCH), 33.4),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::RedPaver, &SITE.plan(WALK), 2);
        s.lay(tile, Mat::Paver, &SITE.plan(PATH), 2);
        s.lay(tile, Mat::Paver, &oval(1.35), 2);
        s.lay(tile, Mat::Lawn, &oval(0.0), 3);
    },
};

const WIDE: f32 = 8.0;
/// The two storeys end at the first of these, and the low part behind them at the second.
const MAIN: f32 = 10.3;
const REAR: f32 = 17.1;
const SUNROOM: [f32; 4] = [3.9, REAR, 7.7, 20.7];
/// The deck, with a stair along its eastern edge.
const DECK: [f32; 4] = [0.45, REAR, 3.9, 20.3];
const WELL: [f32; 4] = [0.45, 18.0, 1.45, 21.1];
const PORCH: [f32; 4] = [-0.1, -1.75, WIDE + 0.1, 0.0];
/// The brick walk from the street, and the path of flat stones in the garden.
const WALK: [f32; 4] = [5.4, -17.4, 7.2, -2.75];
const PATH: [f32; 4] = [5.9, 20.9, 7.4, 28.6];

const FOOT: f32 = 26.4;
const STOOP: f32 = 29.15;
const FLOOR: f32 = 29.3;
const CEILING: f32 = 32.4;
const SECOND: f32 = 32.75;
const TOP: f32 = 35.9;
const EAVE: f32 = 36.6;
const RIDGE: f32 = 40.0;
const LOW_EAVE: f32 = 32.6;
const LOW_RIDGE: f32 = 35.9;
const OVER: f32 = 0.45;
const THICK: f32 = 0.15;
/// The middle of the front door, half its width and its height.
const DOOR: f32 = 6.35;
const HALF: f32 = 0.52;
const HIGH: f32 = 2.2;
/// The stair on the western side: foot of its concrete steps, their top, the end of the landing there, and the ends of the upper landing.
const SIDE_STAIR: [f32; 5] = [16.4, 14.1, 13.2, 7.7, 6.2];
const SIDE_LANDING: f32 = 28.85;
const SIDE: [f32; 2] = [WIDE + 0.12, WIDE + 1.12];
const UPPER_DOOR: f32 = 6.95;
const DECK_DOOR: f32 = 18.7;

#[derive(Clone, Copy, PartialEq)]
enum Wing {
    Front,
    East,
    West,
    Back,
}
use Wing::*;

/// The windows: wall, middle along it, half the width, foot and top.
const WINDOWS: [(Wing, f32, f32, f32, f32); 19] = [
    (Front, 1.6, 0.43, FLOOR + 0.08, FLOOR + 2.55),
    (Front, 2.95, 0.43, FLOOR + 0.08, FLOOR + 2.55),
    (Front, 1.6, 0.43, SECOND + 0.75, SECOND + 2.55),
    (Front, 2.95, 0.43, SECOND + 0.75, SECOND + 2.55),
    (Front, 6.35, 0.45, SECOND + 0.75, SECOND + 2.55),
    (East, 1.0, 0.42, FLOOR + 0.75, FLOOR + 2.5),
    (East, 3.9, 0.42, FLOOR + 0.75, FLOOR + 2.5),
    (East, 6.15, 0.42, FLOOR + 0.75, FLOOR + 2.5),
    (East, 9.15, 0.45, FLOOR + 0.75, FLOOR + 2.5),
    (East, 1.0, 0.42, SECOND + 0.75, SECOND + 2.55),
    (East, 3.9, 0.42, SECOND + 0.75, SECOND + 2.55),
    (East, 6.15, 0.45, SECOND + 0.75, SECOND + 2.55),
    (East, 9.15, 0.42, SECOND + 0.75, SECOND + 2.55),
    (East, 13.6, 0.45, FLOOR + 0.75, FLOOR + 2.4),
    (East, 15.8, 0.45, FLOOR + 0.75, FLOOR + 2.4),
    (West, 4.0, 0.45, SECOND + 0.75, SECOND + 2.55),
    (West, 14.6, 0.45, FLOOR + 1.1, FLOOR + 2.4),
    (Back, 1.0, 0.4, SECOND + 0.95, SECOND + 2.55),
    (Back, 2.35, 0.48, FLOOR + 0.6, FLOOR + 2.4),
];
/// The small coloured window of the bath, in the eastern wall.
const STAINED: (f32, f32, [f32; 2]) = (11.2, 0.13, [FLOOR + 1.35, FLOOR + 1.8]);

/// The lawn in the garden, or the stones round it, `more` wider.
fn oval(more: f32) -> Vec<[f32; 2]> {
    (0..20)
        .map(|i| {
            let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 20.0);
            SITE.at(4.5 + way.x * (1.9 + more), 33.2 + way.y * (3.4 + more)).into()
        })
        .collect()
}

/// The wall of a side, and which way its own `u` runs.
fn wall_of(wing: Wing, v: f32) -> (Face, f32) {
    match wing {
        Front => (SITE.facing(v), 1.0),
        Back => (SITE.behind(v), -1.0),
        East => (SITE.left(v), -1.0),
        West => (SITE.right(v), 1.0),
    }
}

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-541.7, 526.0, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});

const BLUE: Ink = C(0x8db4d0);
const BLUE_LINE: Ink = C(0x7599b4);
const WHITE: Ink = C(0xf1f0ec);
const SHADE: Ink = C(0xd6d5d0);
const RED: Ink = C(0xa3452e);
const RED_DARK: Ink = C(0x87351f);
const ROOF: Ink = C(0x9c4540);
const DARK: Ink = C(0x2b2624);
const PANES: Ink = C(0x5b6a74);
