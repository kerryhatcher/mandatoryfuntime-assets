//! A part of Bowden Golf Course: the green of the 10th hole and most of the 11th. `bowden_golf_course` has all that is known of it.

use glam::Vec2;

use super::bowden_golf_course::course::{self, part_of_the_course};
use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Bowden Golf Course, the green of the 10th hole and most of the 11th",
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

part_of_the_course!(NORTH, Vec2::new(3100.0, -5870.0));
