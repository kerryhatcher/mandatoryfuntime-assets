//! 555 Poplar Street, the Johnson Lofts: a furniture store of 1908 with a marble front, now flats over the offices of
//! NewTown Macon.
//!
//! Its own axes have `u` to the east along Poplar Street, from number 565 to the alley, and `v` in from the street to the
//! north. Heights are above the lab's floor, 103.0 m above sea level. The offices, both stairs, the corridors and five of
//! the twelve flats can be gone into. Sources are in `docs/research/poplar-st-555.md`.

mod flats;
mod front;
mod halls;

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0340"],
    address: "555 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the roof, the front's top, and the brick tower at the back",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Rooms, walls and doors of the ground floor, and both stairs",
            known: Known::Measured,
            from: "NewTown Macon's plan of its offices at 1/8 inch to the foot, 2016, scaled to the lidar outline",
        },
        Evidence {
            what: "Poplar Street front, and the windows, lamps and painted corner on the alley",
            known: Known::Seen,
            from: "NewTown Macon's photos of 2016 to 2022 and the Bibb County tax assessor's photo, 4 April 2025, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The long table, the bar at the window, glass rooms in frames of oak",
            known: Known::Seen,
            from: "NewTown Macon's photo of its coworking space",
        },
        Evidence {
            what: "The flats: which side the brick is on, kitchens, passages, bedrooms, bathrooms",
            known: Known::Seen,
            from: "NewTown Macon's photos of flats 201 to 206 and 302 to 306",
        },
        Evidence {
            what: "Lines of the walls upstairs, worked out from the photos, the windows and the plan below",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Other furniture, and all behind the doors that stay shut",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Windows at the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(94.0, 287.0),
    open_ground: false,

    cellars: || vec![(SITE.plan([0.3, 0.02, WIDE - 0.02, REAR - 0.3]), FLOOR)],
    doors: || front::doors().into_iter().chain(flats::doors()).collect(),

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 11.0), (SITE.plan(TOWER), 14.7)],

    contents: |s| {
        MODEL.draw(s);
        front::draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 18.65;
const REAR: f32 = 24.85;
const FOOT: f32 = -3.0;
/// The three floors, and the ceilings over them.
const FLOOR: f32 = -1.62;
const UP: f32 = 3.1;
const TOP: f32 = 6.75;

const ROOF: f32 = 10.4;
/// The brick tower at the back corner.
const TOWER: [f32; 4] = [15.1, 20.5, 18.65, 24.85];

const EAST: f32 = 18.29;

/// The brick wall down the middle: its line and its thickness.
const SPINE: f32 = 9.55;
const STOUT: f32 = 0.4;
/// The windows upstairs, by the middle of each along the street.
const WINDOWS: [f32; 8] = [1.85, 3.87, 5.89, 7.9, 10.75, 12.77, 14.79, 16.8];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(84.6, 299.35, 0.0));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for door in front::doors() {
        m.stops(&door, true);
    }

    m
});
