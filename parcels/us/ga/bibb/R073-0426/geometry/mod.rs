//! 300 Cherry St: the lawn before the Tubman Museum, with a wide walk of concrete and brick to its doors, two benches and a row of trees.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0426"],
    address: "300 Cherry St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Lawn, walks, benches, bed and fence",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(498.0, 173.0), true);

pub static HOME: Home = Home {
    at: [459.60, 180.40, 0.0],
    floor: -5.51,
    lumps: &[
        ([3.47, 13.2, 3.93, 15.0], 0.42, 0.5, C(0x2f3234)),
        ([3.55, 13.28, 3.85, 14.92], 0.0, 0.42, C(0x3a3d3f)),
        ([3.47, 7.2, 3.93, 9.0], 0.42, 0.5, C(0x2f3234)),
        ([3.55, 7.28, 3.85, 8.92], 0.0, 0.42, C(0x3a3d3f)),
        ([71.5, 12.78, 73.3, 13.22], 0.42, 0.5, C(0x2f3234)),
        ([71.58, 12.86, 73.22, 13.14], 0.0, 0.42, C(0x3a3d3f)),
        ([13.0, 15.2, 13.8, 15.8], -0.05, 0.9, C(0x3f5b45)),
    ],
    yard: Yard {
        lawns: &[
            &[[0.0, 14.8], [4.8, 14.8], [4.8, 0.0], [0.0, 0.0]],
            &[[6.5, 14.8], [37.8, 14.8], [37.8, 0.0], [6.5, 0.0]],
            &[[53.5, 14.8], [76.4, 14.8], [76.4, 0.0], [53.5, 0.0]],
        ],
        paved: &[
            (Mat::Concrete, &[[37.9, 18.2], [53.4, 18.2], [53.4, -1.6], [37.9, -1.6]]),
            (Mat::RedPaver, &[[39.9, 17.4], [43.4, 17.4], [43.4, -0.6], [39.9, -0.6]]),
            (Mat::RedPaver, &[[47.9, 17.4], [51.4, 17.4], [51.4, -0.6], [47.9, -0.6]]),
            (Mat::Concrete, &[[4.9, 17.9], [6.4, 17.9], [6.4, 6.4], [4.9, 6.4]]),
            (Mat::RedPaver, &[[72.4, 18.2], [77.4, 18.2], [77.4, 13.5], [72.4, 13.5]]),
        ],
        beds: &[&[[27.0, 6.8], [29.8, 6.8], [29.8, 4.0], [27.0, 4.0]]],
        fences: &[(&[[-2.1, 14.9], [-2.1, -2.1]], 1.1, Fence::Iron)],
        trees: &[
            [461.0, 170.0, 5.0, 10.8],
            [491.0, 166.5, 4.0, 9.5],
            [497.4, 167.4, 4.5, 9.2],
            [516.5, 168.5, 4.0, 8.6],
            [527.0, 177.5, 2.5, 5.9],
            [532.5, 171.0, 4.5, 5.9],
            [469.0, 170.5, 4.0, 6.2],
            [527.0, 171.5, 3.5, 5.6],
            [533.0, 176.5, 4.5, 5.1],
            [488.0, 175.0, 2.0, 3.1],
        ],
        lot: &[[536.0, 165.6], [459.6, 165.6], [460.1, 180.3], [536.2, 180.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
