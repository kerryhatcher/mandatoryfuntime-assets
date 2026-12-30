//! 902 High Street: a brick house of 1905 with two storeys under one gable, a porch on posts of rough stone round its corner,
//! and all its rooms.
//!
//! Its own axes have `u` to the west along the street, from the eastern corner of the front wall, and `v` in from there to the
//! south. Heights are above the lab's floor, 103.0 m above sea level. The rooms are empty, as in the photos: nothing of those
//! who live or lived here is shown. Sources are in `docs/research/high-st-902.md`.

mod outside;
pub mod rooms;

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
    numbers: &["Q074-0624"],
    address: "902 High St",
    evidence: &[
        Evidence {
            what: "Main outline, roofs, chimneys and the slope of the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.4 m. A great tree hides the eastern side",
        },
        Evidence {
            what: "Back wing and its gable, the former back porch, its doors, the outline of bay and porch, drive, fences and oaks",
            known: Known::Seen,
            from: "Site plan at 1 inch to 10 feet and rear view at 1/4 inch to the foot, with photos, in the county's Design Review Board packet of 4 December 2023",
        },
        Evidence {
            what: "Landing, stair and glass door at the back, and the pairs of windows of the former porch",
            known: Known::Seen,
            from: "The approved drawings in the same packet. The roof of the landing is in the county aerial photo of 2025; the rest is taken to be built with it",
        },
        Evidence {
            what: "Front: brick, gable, round window, porch with its stone posts, rails and steps, windows, door",
            known: Known::Seen,
            from: "Photos of the listing MLS 171939, 2023",
        },
        Evidence {
            what: "Looks of the eastern side and the back",
            known: Known::Seen,
            from: "Photos in the packet of 2023",
        },
        Evidence {
            what: "Rooms: which leads to which, floors, wood, stair, mantels, coloured windows, kitchen, pantry and baths",
            known: Known::Seen,
            from: "Photos of the listing MLS 171939, 2023",
        },
        Evidence {
            what: "Sizes of the rooms, where pantry and baths lie, and which bedroom is which. No plan of the rooms was found",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Western side, which no photo shows. The basement is left out, and its door stays shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-532.0, 533.0),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || {
        vec![
            (SITE.plan([-OVER, -0.6, WIDE + OVER, NOTCH[1] + 0.6]), RIDGE),
            (SITE.plan([NOTCH[0] - OVER, NOTCH[1], WIDE + OVER, REAR + 0.5]), 39.3),
            (SITE.plan(PORCH_FRONT), 32.8),
            (SITE.plan(PORCH_CORNER), 33.6),
            (SITE.plan(PORCH_SIDE), 32.8),
            (SITE.plan(LOW), 32.45),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        outside::draw(s);
    },
    ground: |s, tile| {
        for plan in [WALK, DRIVE] {
            s.lay(tile, Mat::Concrete, &SITE.plan(plan), 2);
        }
    },
};

const WIDE: f32 = 10.4;
const REAR: f32 = 16.45;
const MIDDLE: f32 = WIDE / 2.0;
/// West of the first of these the house goes on behind the second, as a wing with its own gable.
const NOTCH: [f32; 2] = [5.2, 13.4];
/// The former back porch, now a room, `[u0, v0, u1, v1]`.
const LOW: [f32; 4] = [0.0, NOTCH[1] + 0.07, NOTCH[0], REAR];
/// The landing and the stair behind it, the landing's height, and the middle of the door to it.
const BACK_STAIR: [f32; 4] = [3.55, REAR, 9.1, REAR + 1.55];
const LANDING_END: f32 = 5.15;
const BACK_STOOP: f32 = 28.7;
const BACK_DOOR: f32 = 4.35;
/// The bay on the eastern side, from the back to the front.
const BAY: [[f32; 2]; 4] = [[0.0, 12.25], [-1.2, 11.1], [-1.2, 8.15], [0.0, 7.05]];
const PORCH_FRONT: [f32; 4] = [-3.95, -3.5, WIDE, 0.0];
const PORCH_CORNER: [f32; 4] = [-3.95, 0.0, 0.0, 2.15];
const PORCH_SIDE: [f32; 4] = [-3.35, 2.15, 0.0, 6.4];
/// The walk of flat stones from the street to the steps.
const WALK: [f32; 4] = [6.2, -15.8, 8.9, -4.7];
/// The drive from the street to the east.
const DRIVE: [f32; 4] = [-9.6, 27.2, 5.1, 29.9];

const FOOT: f32 = 26.0;
const STOOP: f32 = 28.6;
const FLOOR: f32 = 28.75;
const CEILING: f32 = 32.2;
const SECOND: f32 = 32.5;
const TOP: f32 = 35.3;
const EAVE: f32 = 35.25;
const RIDGE: f32 = 39.25;
/// How far the roof reaches past the walls, and how steep it is.
const OVER: f32 = 0.7;
const PITCH: f32 = (RIDGE - EAVE) / (MIDDLE + OVER);
/// The outer walls.
const THICK: f32 = 0.3;
/// The middle of the front door, half its width, and its height.
const DOOR: f32 = 7.9;
const HALF: f32 = 0.52;
const HIGH: f32 = 2.15;

/// The side of the house that a window is in.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Front,
    East,
    West,
    Back,
}
use Side::*;

/// The windows that are not in the bay or the low part: side, middle along it, half the width, foot and top.
const WINDOWS: [(Side, f32, f32, f32, f32); 16] = [
    (Front, 2.87, 0.47, SECOND + 0.55, SECOND + 2.3),
    (Front, 7.83, 0.47, SECOND + 0.55, SECOND + 2.3),
    (East, 1.75, 0.4, FLOOR + 0.8, FLOOR + 2.75),
    (East, 4.85, 0.4, FLOOR + 0.8, FLOOR + 2.75),
    (East, 1.75, 0.42, SECOND + 0.55, SECOND + 2.3),
    (East, 4.85, 0.42, SECOND + 0.55, SECOND + 2.3),
    (West, 1.4, 0.45, FLOOR + 0.8, FLOOR + 2.75),
    (West, 8.8, 0.45, FLOOR + 0.95, FLOOR + 2.75),
    (West, 11.05, 0.35, FLOOR + 1.2, FLOOR + 2.6),
    (West, 14.1, 0.5, FLOOR + 1.05, FLOOR + 2.85),
    (West, 1.4, 0.45, SECOND + 0.55, SECOND + 2.3),
    (West, 8.9, 0.42, SECOND + 0.8, SECOND + 2.3),
    (West, 11.1, 0.4, SECOND + 0.8, SECOND + 2.3),
    (West, 14.1, 0.47, SECOND + 0.55, SECOND + 2.3),
    (Back, 9.4, 0.45, FLOOR + 0.7, FLOOR + 2.6),
    (Back, 9.4, 0.45, SECOND + 0.55, SECOND + 2.3),
];
/// The window over the low part in the back of the main house, by its `u`, and the one in the wing, by its `v`.
const UPPER_BACK: f32 = 0.95;
const UPPER_WING: f32 = 14.4;
const UPPER: [f32; 2] = [SECOND + 0.55, SECOND + 2.3];
/// The pairs of windows of the low part: the middle of the one in its eastern wall, and of the one at the back.
const PAIRS: [f32; 2] = [14.6, 2.05];

/// The window of three parts at the front.
const TRIPLE: (f32, f32, [f32; 2]) = (2.94, 1.25, [FLOOR + 0.75, FLOOR + 2.95]);

/// The top of the roof at a place across the house.
fn slope(u: f32) -> f32 {
    RIDGE - PITCH * (u - MIDDLE).abs()
}

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-527.15, 527.2, 180.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    outside::build(&mut m);

    m
});

const BRICK: Ink = C(0x9c4436);
const CREAM: Ink = C(0xe0cc92);
const CREAM_SHADE: Ink = C(0xc4b078);
const BAND: Ink = C(0xb7a184);
const GREYSTONE: Ink = M(Mat::Stone);
const SHINGLE: Ink = C(0x47464a);
const PANES: Ink = C(0x4a565e);
const SASH: Ink = C(0x2c2a2b);
