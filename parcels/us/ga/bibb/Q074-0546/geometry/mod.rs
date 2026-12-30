//! 801 Forsyth St: the triangular lot beside the mural at 807, with brick paving beside the wall.
//!
//! Sources are in `notes/forsyth-open-lots.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0546"],
    address: "801 Forsyth St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Angled parking, brick strip, tree cover and asphalt",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Edges under trees, inferred stripe positions beneath vehicles and small changes in level",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-353.5, 518.8), true);

pub static HOME: Home = Home {
    at: [-359.54, 540.58, -53.0],
    floor: 14.76,
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[
                    [0.8, 1.9],
                    [5.4, 22.4],
                    [14.0, 27.4],
                    [28.0, 9.0],
                    [27.0, 3.0],
                    [5.6, 0.6],
                ],
            ),
            (Mat::RedPaver, &[[0.65, 2.29], [5.18, 22.5], [7.13, 22.06], [2.6, 1.85]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[3.4, 3.9], [7.5, 2.8]], 0.11),
            (Mat::WhitePaint, &[[4.0, 6.6], [8.1, 5.5]], 0.11),
            (Mat::WhitePaint, &[[4.6, 9.3], [8.7, 8.2]], 0.11),
            (Mat::WhitePaint, &[[5.2, 12.0], [9.3, 10.9]], 0.11),
            (Mat::WhitePaint, &[[5.8, 14.7], [9.9, 13.6]], 0.11),
            (Mat::WhitePaint, &[[6.4, 17.4], [10.5, 16.3]], 0.11),
            (Mat::WhitePaint, &[[7.0, 20.1], [11.1, 19.0]], 0.11),
        ],
        lot: &[
            [-361.6, 512.8],
            [-373.3, 512.6],
            [-373.9, 522.5],
            [-360.6, 539.8],
            [-356.2, 536.1],
            [-343.1, 517.2],
            [-342.6, 515.5],
            [-343.0, 513.8],
            [-343.7, 512.8],
            [-344.7, 512.1],
            [-345.8, 511.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
