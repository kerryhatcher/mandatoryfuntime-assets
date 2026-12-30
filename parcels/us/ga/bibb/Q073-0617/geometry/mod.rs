//! Atrium Health Navicent The Medical Center, 777 Hemlock Street: the towers between Spring, Pine, First and Hemlock
//! Streets, the parking decks round them, and the bridges that join them all.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level.
//! It is a working hospital, and none of it can be walked into. Sources are in
//! `docs/research/atrium-health-navicent.md`.

mod blocks;
mod entrances;
mod forsyth;
mod fronts;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            campus::{self, Block, Look, Rows},
            outdoors::{self, rect, round},
            parcel::*,
        },
        *,
    },
    map, square,
};
use blocks::BLOCKS;

pub static PARCEL: Parcel = Parcel {
    address: "777 Hemlock Street",
    numbers: &["Q073-0617"],
    evidence: &[
        Evidence {
            what: "1062 Forsyth Street, part of this campus. Fan banks, signs, cabinets, entrance loop, deck lighting and parking rows",
            known: Known::Measured,
            from: "County aerial of 2025 and winter 2019-20 lidar. See notes/forsyth-1062.md in the research cache",
        },
        Evidence {
            what: "Fan heights, trees within the island, covered portions of parking rows, cabinet sizes and roof details on the stairs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Outline and height of every building, deck and bridge, and of what stands on the roofs",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Which building is which, and the colour that each parking deck is named after",
            known: Known::Seen,
            from: "Campus map in the hospital's patient guide of January 2025",
        },
        Evidence {
            what: "Luce Tower: curved front of brick and pale stone, rows of windows, canopy, signs, blank stair tower",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons from the corner of First and Hemlock Streets",
        },
        Evidence {
            what: "Surgery Center: plain walls with five rows of small windows, glass front under a steel lattice, sign on the roof, helipad",
            known: Known::Seen,
            from: "Photo on Wikimedia Commons from the roof of the Red Deck, and the aerial of 2025",
        },
        Evidence {
            what: "Children's Hospital: glass corner in waves with dark bands, pale stair tower, brick wall beyond",
            known: Known::Seen,
            from: "Photo on robinsmorton.com, who built it",
        },
        Evidence {
            what: "Walls and windows of all the other buildings, and the backs of these three",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How many levels the decks have, and their columns",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Undersides of the bridges, the canopies' posts, and the places of signs and shrubs",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Emergency entrance under the corner by New Street, the children's canopy, the ambulances' lane, and the front of the Surgery Center",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "The insides are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &blocks::ALSO,
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-367.0, 712.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0x8b8d8e));
        fronts::draw(s);
        forsyth::draw(s);
        entrances::draw(s);
    },
    ground: |s, tile| {
        fronts::paint(s, tile);
        forsyth::ground(s, tile);
        entrances::PARK.ground(s, tile);
    },
};
