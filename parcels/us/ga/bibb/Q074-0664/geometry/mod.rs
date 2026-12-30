//! 454 Spring St: a square of lawn in an edging of concrete, with paving and lawns behind.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0664"],
    address: "454 Spring St",
    evidence: &[Evidence {
        what: "The lot and its trees",
        known: Known::Measured,
        from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-451.4, 250.8), true);

pub static HOME: Home = Home {
    at: [-415.75, 265.10, -90.2],
    floor: 11.86,
    yard: Yard {
        paved: &[(Mat::Concrete, &[[29.3, 64.2], [29.3, 50.2], [1.5, 50.2], [1.5, 64.2]])],
        paths: &[
            (
                Mat::Concrete,
                &[
                    [29.34, 75.96],
                    [29.3, 65.16],
                    [1.1, 65.25],
                    [1.14, 76.05],
                    [29.34, 75.96],
                ],
                0.3,
            ),
            (Mat::Concrete, &[[28.26, 50.16], [28.18, 24.16]], 1.6),
        ],
        trees: &[
            [-459.0, 239.0, 3.0, 8.8],
            [-439.0, 257.5, 3.5, 8.5],
            [-443.0, 259.5, 4.5, 7.6],
            [-435.0, 257.5, 4.0, 7.4],
            [-461.5, 243.5, 2.5, 6.9],
            [-449.5, 261.0, 4.0, 6.6],
            [-447.5, 229.5, 3.5, 6.3],
            [-454.0, 261.0, 5.0, 5.0],
            [-425.0, 257.5, 5.0, 4.8],
            [-480.0, 261.0, 3.0, 4.3],
            [-462.0, 253.0, 3.0, 4.2],
            [-460.5, 261.5, 2.5, 3.9],
            [-491.0, 264.5, 3.0, 3.4],
        ],
        lot: &[
            [-492.8, 234.7],
            [-492.9, 265.3],
            [-478.0, 265.1],
            [-439.8, 264.0],
            [-439.9, 262.1],
            [-418.4, 262.3],
            [-415.9, 262.5],
            [-415.9, 228.8],
            [-460.1, 228.7],
            [-460.1, 234.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
