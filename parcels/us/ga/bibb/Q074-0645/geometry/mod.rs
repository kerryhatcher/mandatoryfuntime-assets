//! 821 Poplar Street: one of a row of five townhouses in white boards, with a wide gable over a bay of two floors.
//!
//! Its own axes have `u` to the east along Poplar Street, from the western edge of the house, and `v` in from the street to
//! the north. Heights are above the lab's floor, 103.0 m above sea level. People live here: it is closed, and nothing is
//! known or shown of the inside. The row is drawn by `poplar_st_811::row`; sources are in `docs/research/poplar-st-801-821.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::poplar_st_811::row::{self, *};
use crate::city::world::parcel::*;

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0645"],
    address: "821 Poplar St",
    evidence: &[
        Evidence {
            what: "Outline, the ridge, the eaves, the chimney and the ground on both sides",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, the assessor's sketch and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: boards, windows, bay, door with its small roof, steps with rails",
            known: Known::Seen,
            from: "Sketch of the Bibb County tax assessor for this house, and the photo of number 811 of 8 June 2025, whose edge shows it",
        },
        Evidence {
            what: "Dormer and porch at the back",
            known: Known::Measured,
            from: "The county aerial photo of 2025 and the assessor's sketch",
        },
        Evidence {
            what: "Doors and windows at the back, which no photo shows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = row::detail!(UNIT, MODEL, Vec2::new(-375.25, 296.15));

static UNIT: LazyLock<Unit> = LazyLock::new(|| Unit {
    site: Site::new(-378.3, 301.15, 0.0),
    wide: 6.1,
    floor: 19.5,
    ground: [18.45, 16.2],
    kind: Kind::Gable,
    door: GREEN,
    ends: [true, false],
    deck: false,
    wall: false,
    side_bay: false,
    number: "",
});

static MODEL: LazyLock<Model> = LazyLock::new(|| UNIT.model());
