//! Tattnall Square Park: sixteen acres between College Street and Mercer University, with a great cast-iron fountain
//! where its walks meet, 26 pickleball courts, a pavilion and playgrounds.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! The walks lie on the surveyed ground. Sources are in `docs/research/tattnall-square-park.md`.

mod buildings;
mod courts;
mod drinking;
mod features;
mod inside;
pub mod plaza;

mod playground;
mod trees;
mod walks;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    batch::contains,
    city::{
        world::{
            kit::Model,
            outdoors::{self, boulder, from_line, rect, round, up},
            parcel::*,
            park_equipment,
        },
        *,
    },
    map,
};
pub use trees::TREES;

pub static PARCEL: Parcel = Parcel {
    address: "Tattnall Square Park, College Street and Oglethorpe Street",
    evidence: &[
        Evidence {
            what: "Lines of the walks, plaza, courts, playgrounds, car park and buildings",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Heights of the ground, the three buildings, and the place and size of each large tree",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Fountain: four tiers of cast iron, over 17 feet tall and 12 feet across, with shells and frogs, and benches and hedges round it",
            known: Known::Seen,
            from: "Photos on visitmacon.org, and Robinson Iron's account of its making in 2015",
        },
        Evidence {
            what: "East entrance: pillars, arch with the park's name, plaques, paving and flower bed",
            known: Known::Seen,
            from: "Photo on macon-newsroom.com, and the aerial of 2025",
        },
        Evidence {
            what: "26 pickleball courts with their fences, nets and lights, and the pickleball house",
            known: Known::Seen,
            from: "Photos on macon-newsroom.com and visitmacon.org, and the aerial of 2025",
        },
        Evidence {
            what: "Stone bridge and council ring",
            known: Known::Seen,
            from: "Photos on visitmacon.org, and the aerial of 2025",
        },
        Evidence {
            what: "Bottle filler and two bowls by the south courts",
            known: Known::Seen,
            from: "Owner photo and county aerials of 2025 and 2026",
        },
        Evidence {
            what: "Drinking fountain dimensions and precise position of the bicycle rack",
            known: Known::Guess,
            from: "Owner photo and bend of the walk",
        },
        Evidence {
            what: "Two decks, tube, open chutes and two four-seat swing frames",
            known: Known::Seen,
            from: "County commission packet of May 20, 2025, pages 380–384, and county aerial of 2026",
        },
        Evidence {
            what: "Play equipment colors, seat order and hidden frame details",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Shapes of the fountain's tiers, and heights of pillars, fences, lamps and climbing frames",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Doors and windows of the pickleball house and the restrooms, and the colours of the pavilion",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Exact places of lamps, benches and litter bins, and the kinds of the trees",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All of the insides of the pickleball house and the restrooms",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1093.0, 1455.0), Vec2::new(-1070.0, 1485.0)],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-1068.0, 1352.0),
    open_ground: false,

    cellars: || {
        vec![
            (rect(buildings::HOUSE), inside::HOUSE_FLOOR),
            (rect(buildings::RESTROOMS), inside::WASH_FLOOR),
        ]
    },
    doors: inside::doors,

    tops: buildings::tops,

    contents: |s| {
        plaza::draw(s);
        buildings::draw(s);

        courts::draw(s);
        features::draw(s);
        drinking::draw(s);
        walks::draw(s);
    },
    ground: |s, tile| {
        walks::paint(s, tile);
        courts::paint(s, tile);
        features::paint(s, tile);
        drinking::paint(s, tile);
        plaza::paint(s, tile);
    },
};

const BRICK_RED: Ink = M(Mat::RedBrick);
const STONE: Ink = C(0xc9c2ae);
