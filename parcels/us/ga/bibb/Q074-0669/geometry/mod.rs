//! 963 and 971 Washington Avenue: two old houses behind one front of brick and boards, all painted dark grey, with a yard between them.
//!
//! Its own axes have `u` to the east along the street and `v` in from the front wall to the north. Heights are above the
//! lab's floor, 103.0 m above sea level. The ways to the doors and the deck behind can be walked on, and the main floor of
//! number 971 is an office to walk into. The other rooms are closed.
//! Sources are in `docs/research/washington-ave-963-971.md`, and in `notes/washington-ave-853-971.md` in the research cache.

mod behind;
mod front;
mod rooms;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::{Gap, brickwork},
            house::Site,
            kit::Model,
            outdoors::{handrail, shrub, steps},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0669", "Q074-0317"],
    address: "971 Washington Ave",
    also: &[Vec2::new(-613.9, 363.4)],
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges, wings and the slope of the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: brick, doors, garage, low walls, boards and gables, and their colours",
            known: Known::Seen,
            from: "Three photos in the planning packet of June 2024, and the owner's photos of 28 December 2026",
        },
        Evidence {
            what: "Dark grey paint, long roof of ribbed black metal, lamps, pots with grasses, signs in two frames, and the western side with its two windows, meter and wooden fence",
            known: Known::Seen,
            from: "The owner's photos of 28 December 2026. Places on the western side and of the fence are worked out from one photo, to about 0.5 m",
        },
        Evidence {
            what: "Back: two wings, windows, low doors and broad steps between them",
            known: Known::Seen,
            from: "A photo in the planning packet of June 2024",
        },
        Evidence {
            what: "Sizes of doors and low walls, the deck, and the eastern side",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The front has no windows upstairs",
            known: Known::Seen,
            from: "The owner's photos of 28 December 2026. They were asked for in 2024",
        },
        Evidence {
            what: "Office in 971: reception, eight offices, conference room, two shared work rooms, two restrooms, plank floor, fluorescent lights",
            known: Known::Seen,
            from: "A lease listing of June 2022, 1,728 square feet",
        },
        Evidence {
            what: "How these rooms lie, their colours and furniture. Number 963 and the floors above and below are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-623.8, 368.7),
    open_ground: false,

    cellars: Vec::new,
    doors: rooms::doors,

    tops: || {
        vec![
            (SITE.plan([-1.4, -0.5, 6.9, 11.2]), 38.8),
            (SITE.plan([9.9, -0.5, 18.2, 11.1]), 39.0),
            (SITE.plan([-1.4, 11.2, 6.6, 18.2]), 33.45),
            (SITE.plan([10.3, 11.1, 17.9, 18.2]), 33.5),
            (SITE.plan([-1.6, -1.5, 18.6, -0.5]), 31.5),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
        behind::draw(s);
    },
    ground: |s, tile| {
        s.lay(tile, Mat::Concrete, &SITE.plan([4.9, -5.0, 13.4, -1.0]), 1);
        for plan in [[-1.3, -4.9, 4.3, -2.5], [13.9, -4.9, 18.3, -2.5]] {
            s.lay(tile, Mat::Lawn, &SITE.plan(plan), 1);
        }
    },
};

const GREY: Ink = C(0x52555c);
const LINE: Ink = C(0x35373d);
const BLACK: Ink = C(0x1d1e22);
const BRICK: Ink = C(0x4d515a);
const JOINT: Ink = C(0x3b3e46);
/// The shingles of the western house and of the eastern one.
const SHINGLES: [Ink; 2] = [C(0xa3a29c), C(0x7d7263)];
const GLASS: Ink = C(0x39434b);

const FOOT: f32 = 24.8;
/// The ground in front, the floor of the houses, and the eaves.
const YARD: f32 = 27.8;
const FLOOR: f32 = 28.25;
const EAVES: f32 = 35.1;
/// The front: its two ends, and the face of the brick.
const ENDS: [f32; 2] = [-1.1, 17.95];
const BRICKS: f32 = -1.0;
/// The two houses and the wings behind them.
const HOUSES: [[f32; 4]; 2] = [[-1.1, 0.0, 6.6, 11.0], [10.15, 0.0, 17.95, 10.9]];
const WINGS: [[f32; 4]; 2] = [[-1.1, 11.0, 6.3, 18.0], [10.6, 10.9, 17.6, 18.0]];
const WING_EAVES: f32 = 31.35;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-623.3, 375.3, -28.5));

/// The wooden fence from the back of the western house along the car park beside it, on the map.
pub static FENCE: LazyLock<[Vec2; 2]> = LazyLock::new(|| [SITE.at(-1.15, 10.65), SITE.at(FENCE_END[0], FENCE_END[1])]);
const FENCE_END: [f32; 2] = [-3.4, 30.5];
const FENCE_TALL: f32 = 2.2;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    front::build(&mut m);
    behind::build(&mut m);

    for door in rooms::doors() {
        m.stops(&door, true);
    }
    m
});

/// Boards along a wall, between two heights.
fn boards(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    let mut y = low + 0.2;
    while y < high - 0.05 {
        panel(s, LINE, f, [a, b], [y - 0.012, y + 0.012], 0.004);
        y += 0.2;
    }
}
