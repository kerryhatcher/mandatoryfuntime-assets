//! A part of Bowden Golf Course: the 13th, 14th and 17th holes, the pond with its spillway and the steps up from it. `bowden_golf_course` has all that is known of it.

use glam::Vec2;

use super::bowden_golf_course::course::{self, part_of_the_course};
use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Bowden Golf Course, the 13th, 14th and 17th holes, the pond with its spillway and the steps up from it",
    evidence: &[
        Evidence {
            what: "The greens, tees, bunkers and ways",
            known: Known::Measured,
            from: "Traced on the county's aerial photo of 2025",
        },
        Evidence {
            what: "The stones with the number of each hole, the benches and what is by the pond",
            known: Known::Seen,
            from: "National Register nomination 15000024, with its photos",
        },
        Evidence {
            what: "Where the stones and benches stand at each tee, and the pins of the day",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

part_of_the_course!(EAST, Vec2::new(3700.0, -5400.0));
