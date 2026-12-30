//! 496 Second Street: Oliver's Corner Bistro, two storeys of painted brick at the corner of Poplar Street, with Perch,
//! its private dining room, upstairs.
//!
//! Its own axes have `u` to the east along Poplar Street, from the corner, and `v` in from that street to the north.
//! Heights are above the lab's floor, 103.0 m above sea level. The stair from Poplar Street, Perch and its bar can be gone
//! into; the restaurant below is closed. Sources are in `docs/research/second-st-496.md`.

mod front;

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, furniture, house::Site, kit::Model, outdoors, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0418"],
    address: "496 Second St",
    evidence: &[
        Evidence {
            what: "Outline, the low ridge of the roof, the room on it, and how far the awnings and the canopy stand out",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Second Street: black shop front, gold letters, striped awning, black double door",
            known: Known::Seen,
            from: "Photo at modernsouth.co",
        },
        Evidence {
            what: "Second Street upstairs: cream brick, four windows, tall red cornice with posts",
            known: Known::Seen,
            from: "KartaView photos of 30 December 2020, sequence 3396665",
        },
        Evidence {
            what: "East end on Poplar Street: cream painted brick, arched windows, red door, pipe",
            known: Known::Seen,
            from: "Edge of the Bibb County tax assessor's photo of 565 Poplar Street, 7 December 2021",
        },
        Evidence {
            what: "Perch, with its lamps, table, curtains, painting and chimney breasts, the hall and the green bar",
            known: Known::Seen,
            from: "Photos at oliversmacon.com/perch",
        },
        Evidence {
            what: "Sizes of the rooms upstairs, the stair, and which door leads to it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The other windows on Poplar Street",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The restaurant on the ground floor is left out: no usable photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(51.0, 294.5),
    open_ground: false,

    cellars: || vec![(SITE.plan([STAIR[0], 0.02, STAIR[1], NORTH]), ENTRY)],
    doors: || vec![front::door()],

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 9.8), (SITE.plan(PLANT), 11.9)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 24.85;
const REAR: f32 = 9.55;
const FOOT: f32 = -2.0;
/// The floor inside the door on Poplar Street, the floor upstairs, and the ceiling over that.
const ENTRY: f32 = -0.3;
const UP: f32 = 4.6;

const NORTH: f32 = 9.23;

const STAIR: [f32; 2] = [17.85, 19.05];

/// The grey room on the roof.
const PLANT: [f32; 4] = [21.4, 6.3, 24.4, 9.3];
/// The windows upstairs on Poplar Street that belong to Perch, and those at its east end.
const WINDOWS: [f32; 4] = [14.9, 16.9, 19.0, 23.5];
const ENDS: [f32; 2] = [1.45, 3.7];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(38.65, 299.3, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.stops(&front::door(), true);
    front::terrace(&mut m);
    m
});
