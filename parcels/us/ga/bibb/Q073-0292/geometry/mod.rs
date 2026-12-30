//! 1360 Hardeman Ave: a yard where white vans of the post stand in rows, with a strip of grass to the street and trees behind.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0292"],
    address: "1360 Hardeman Ave",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1169.5, 570.5), true);

pub static HOME: Home = Home {
    at: [-1149.56, 593.06, -105.2],
    floor: 22.09,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[46.7, 23.0], [46.7, 5.9], [11.9, 5.5], [11.4, 22.7]])],
        trees: &[
            [-1157.5, 588.5, 6.5, 14.3],
            [-1152.5, 590.0, 6.0, 13.4],
            [-1176.0, 551.5, 3.5, 4.0],
            [-1171.0, 587.5, 3.0, 3.8],
            [-1175.0, 588.0, 5.0, 3.7],
            [-1180.5, 569.5, 4.5, 3.0],
        ],
        lot: &[[-1164.4, 541.3], [-1188.7, 547.9], [-1175.2, 599.9], [-1149.6, 593.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
