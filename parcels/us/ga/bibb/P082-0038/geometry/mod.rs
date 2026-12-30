//! 1640 Coleman Avenue: a car park for the shops of Mercer Village, on an empty lot.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0038"],
    address: "1640 Coleman Avenue",
    evidence: &[
        Evidence {
            what: "Asphalt, painted spaces and hatched areas, and that no building stands here",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1410.0, 1610.0), true);

pub static HOME: Home = Home {
    at: [-1420.0, 1632.0, 0.0],
    floor: 33.5,
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [0.0, 44.5],
                [2.5, 45.5],
                [2.5, 49.0],
                [15.0, 49.0],
                [15.0, 44.5],
                [15.4, 44.5],
                [15.4, 0.0],
                [0.0, 0.0],
            ],
        )],
        paths: &[
            (Mat::WhitePaint, &[[1.4, 44.1], [7.0, 44.1]], 0.1),
            (Mat::WhitePaint, &[[1.4, 41.4], [7.0, 41.4]], 0.1),
            (Mat::WhitePaint, &[[1.4, 38.7], [7.0, 38.7]], 0.1),
            (Mat::WhitePaint, &[[1.4, 36.0], [7.0, 36.0]], 0.1),
            (Mat::WhitePaint, &[[1.4, 33.3], [7.0, 33.3]], 0.1),
            (Mat::WhitePaint, &[[1.4, 30.6], [7.0, 30.6]], 0.1),
            (Mat::WhitePaint, &[[1.4, 27.9], [7.0, 27.9]], 0.1),
            (Mat::WhitePaint, &[[1.4, 25.2], [7.0, 25.2]], 0.1),
            (Mat::WhitePaint, &[[1.4, 22.5], [7.0, 22.5]], 0.1),
            (Mat::WhitePaint, &[[1.4, 19.8], [7.0, 19.8]], 0.1),
            (Mat::WhitePaint, &[[1.4, 17.1], [7.0, 17.1]], 0.1),
            (Mat::WhitePaint, &[[1.4, 14.4], [7.0, 14.4]], 0.1),
            (Mat::WhitePaint, &[[1.4, 11.7], [7.0, 11.7]], 0.1),
            (Mat::WhitePaint, &[[1.4, 9.0], [7.0, 9.0]], 0.1),
            (Mat::WhitePaint, &[[1.4, 6.3], [7.0, 6.3]], 0.1),
            (Mat::WhitePaint, &[[1.4, 3.6], [7.0, 3.6]], 0.1),
            (
                Mat::YellowPaint,
                &[[2.1, 3.1], [7.0, 3.1], [7.0, 0.3], [2.1, 0.3], [2.1, 3.1]],
                0.12,
            ),
            (Mat::YellowPaint, &[[2.1, 0.3], [2.92, 3.1]], 0.12),
            (Mat::YellowPaint, &[[2.92, 0.3], [3.73, 3.1]], 0.12),
            (Mat::YellowPaint, &[[3.73, 0.3], [4.55, 3.1]], 0.12),
            (Mat::YellowPaint, &[[4.55, 0.3], [5.37, 3.1]], 0.12),
            (Mat::YellowPaint, &[[5.37, 0.3], [6.18, 3.1]], 0.12),
            (Mat::YellowPaint, &[[6.18, 0.3], [7.0, 3.1]], 0.12),
        ],
        trees: &[
            [-1420.3, 1623.2, 2.0, 4.3],
            [-1420.1, 1611.6, 2.0, 4.2],
            [-1420.1, 1617.1, 2.0, 4.2],
            [-1420.3, 1606.8, 1.5, 3.7],
        ],
        lot: &[
            [-1404.63, 1588.75],
            [-1420.07, 1588.91],
            [-1419.66, 1631.89],
            [-1404.24, 1631.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
