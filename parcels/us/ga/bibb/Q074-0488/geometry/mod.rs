//! 561 New Street: a plain car park that climbs from the street along a lane, with trees on its south side.
//!
//! Sources are in `notes/dt-walton-way-509-581.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0488"],
    address: "561 New St",
    evidence: &[
        Evidence {
            what: "Edge of the asphalt and the green strip beside it, to about 0.4 m",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Asphalt without painted lines",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-380.0, 434.0), true);

pub static HOME: Home = Home {
    at: [-420.0, 450.0, 0.0],
    floor: 18.0,
    yard: Yard {
        beds: &[&[[55.0, 7.1], [75.4, 7.5], [75.4, 5.9], [55.0, 5.6]]],
        paved: &[(
            Mat::Asphalt,
            &[
                [5.8, 26.0],
                [75.4, 26.4],
                [75.4, 7.6],
                [55.0, 7.2],
                [24.0, 7.2],
                [5.8, 6.0],
            ],
        )],
        shrubs: &[
            ([57.0, 6.3], 0.46, 1.2, Mat::DarkLeaf),
            ([60.6, 6.4], 0.46, 1.1, Mat::DarkLeaf),
            ([64.4, 6.6], 0.46, 1.2, Mat::DarkLeaf),
            ([68.2, 6.7], 0.46, 1.0, Mat::DarkLeaf),
            ([72.0, 6.7], 0.46, 1.1, Mat::DarkLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
