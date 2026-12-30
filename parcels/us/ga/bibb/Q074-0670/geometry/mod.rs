//! 617 Poplar Street: a narrow brick shop with round vents under its cornice, and the door 619 to the flat upstairs.
//!
//! Its own axes have `u` to the east along Poplar Street, from the car park to the corner building, and `v` in from the
//! street to the north. Heights are above the lab's floor, 103.0 m above sea level. The shop and the flat can be gone into. Sources are
//! in `docs/research/poplar-st-617.md`.

mod flat;
mod front;
mod shop;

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
        kit::Model,
        parcel::*,
        row::{Paints, Row},
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0670"],
    address: "617 Poplar St",
    evidence: &[
        Evidence {
            what: "Place, height of the wall on the street, and the slope of the roof",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "Walls, rooms, stair, doors, windows, fixtures and counter, and all sizes of the front and the back",
            known: Known::Seen,
            from: "Drawings of the renovation in the application to Macon-Bibb County Planning & Zoning for the hearing of 20 May 2024",
        },
        Evidence {
            what: "Brick, stone and the row of vents",
            known: Known::Seen,
            from: "The street photo in that application, which shows the front before the renovation",
        },
        Evidence {
            what: "That the work was done as drawn; the shop is offered to let in 2026",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Colours of the doors and of the inside, its lamps and the height of its ceiling",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Rooms of the flat, its doorways, stair, fixtures and where its furniture stands",
            known: Known::Seen,
            from: "The plan of the second floor in the same drawings",
        },
        Evidence {
            what: "The flat's doors, left out of their doorways, its colours, the height of its ceiling, and the platform under the water heater",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-24.0, 294.5),
    open_ground: false,

    cellars: || vec![(SITE.plan(FLOORED), FLOOR)],
    doors: || vec![front::door(), flat::door(), shop::restroom(), shop::storage()],

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 11.6)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

/// The front is 8.28 m wide. The rest is the wall that it shares with the corner building.
const WIDE: f32 = 8.5;
const REAR: f32 = 11.1;
const FOOT: f32 = 0.6;
const FLOOR: f32 = 1.57;

/// Where the rooms begin behind the front, and where they end.
const INNER: [f32; 2] = [0.7, 10.63];
const FLOORED: [f32; 4] = [0.5, 0.02, 8.2, 10.68];
static ROW: Row = Row {
    wide: WIDE,
    rear: REAR,
    foot: FOOT,
    stoop: FLOOR,
    roof: [11.5, 10.65],
    over: 0.35,
    doorways: &[],
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-28.0, 300.0, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in [front::door(), flat::door(), shop::restroom(), shop::storage()] {
        m.stops(&door, false);
    }
    m
});
