//! 745 Cherry St: a car park with marked places, with one way through from the lane behind to Cherry Street.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0193"],
    address: "745 Cherry St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Asphalt and marked places",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-236.5, 99.2), true);

pub static HOME: Home = Home {
    at: [-245.60, 131.30, 0.0],
    floor: 2.30,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[0.0, 64.0], [18.1, 64.0], [18.1, 0.0], [0.0, 0.0]])],
        paths: &[
            (Mat::WhitePaint, &[[0.3, 4.0], [5.5, 4.0]], 0.1),
            (Mat::WhitePaint, &[[0.3, 6.8], [5.5, 6.8]], 0.1),
            (Mat::WhitePaint, &[[0.3, 9.6], [5.5, 9.6]], 0.1),
            (Mat::WhitePaint, &[[0.3, 12.4], [5.5, 12.4]], 0.1),
            (Mat::WhitePaint, &[[0.3, 15.2], [5.5, 15.2]], 0.1),
            (Mat::WhitePaint, &[[0.3, 18.0], [5.5, 18.0]], 0.1),
            (Mat::WhitePaint, &[[0.3, 20.8], [5.5, 20.8]], 0.1),
            (Mat::WhitePaint, &[[0.3, 23.6], [5.5, 23.6]], 0.1),
            (Mat::WhitePaint, &[[0.3, 26.4], [5.5, 26.4]], 0.1),
            (Mat::WhitePaint, &[[0.3, 29.2], [5.5, 29.2]], 0.1),
            (Mat::WhitePaint, &[[0.3, 32.0], [5.5, 32.0]], 0.1),
            (Mat::WhitePaint, &[[0.3, 34.8], [5.5, 34.8]], 0.1),
            (Mat::WhitePaint, &[[0.3, 37.6], [5.5, 37.6]], 0.1),
            (Mat::WhitePaint, &[[0.3, 40.4], [5.5, 40.4]], 0.1),
            (Mat::WhitePaint, &[[0.3, 43.2], [5.5, 43.2]], 0.1),
            (Mat::WhitePaint, &[[0.3, 46.0], [5.5, 46.0]], 0.1),
            (Mat::WhitePaint, &[[0.3, 48.8], [5.5, 48.8]], 0.1),
            (Mat::WhitePaint, &[[0.3, 51.6], [5.5, 51.6]], 0.1),
            (Mat::WhitePaint, &[[0.3, 54.4], [5.5, 54.4]], 0.1),
            (Mat::WhitePaint, &[[0.3, 57.2], [5.5, 57.2]], 0.1),
            (Mat::WhitePaint, &[[0.3, 60.0], [5.5, 60.0]], 0.1),
            (Mat::WhitePaint, &[[17.8, 4.0], [12.6, 4.0]], 0.1),
            (Mat::WhitePaint, &[[17.8, 6.8], [12.6, 6.8]], 0.1),
            (Mat::WhitePaint, &[[17.8, 9.6], [12.6, 9.6]], 0.1),
            (Mat::WhitePaint, &[[17.8, 12.4], [12.6, 12.4]], 0.1),
            (Mat::WhitePaint, &[[17.8, 15.2], [12.6, 15.2]], 0.1),
            (Mat::WhitePaint, &[[17.8, 18.0], [12.6, 18.0]], 0.1),
            (Mat::WhitePaint, &[[17.8, 20.8], [12.6, 20.8]], 0.1),
            (Mat::WhitePaint, &[[17.8, 23.6], [12.6, 23.6]], 0.1),
            (Mat::WhitePaint, &[[17.8, 26.4], [12.6, 26.4]], 0.1),
            (Mat::WhitePaint, &[[17.8, 29.2], [12.6, 29.2]], 0.1),
            (Mat::WhitePaint, &[[17.8, 32.0], [12.6, 32.0]], 0.1),
            (Mat::WhitePaint, &[[17.8, 34.8], [12.6, 34.8]], 0.1),
            (Mat::WhitePaint, &[[17.8, 37.6], [12.6, 37.6]], 0.1),
            (Mat::WhitePaint, &[[17.8, 40.4], [12.6, 40.4]], 0.1),
            (Mat::WhitePaint, &[[17.8, 43.2], [12.6, 43.2]], 0.1),
            (Mat::WhitePaint, &[[17.8, 46.0], [12.6, 46.0]], 0.1),
            (Mat::WhitePaint, &[[17.8, 48.8], [12.6, 48.8]], 0.1),
            (Mat::WhitePaint, &[[17.8, 51.6], [12.6, 51.6]], 0.1),
            (Mat::WhitePaint, &[[17.8, 54.4], [12.6, 54.4]], 0.1),
            (Mat::WhitePaint, &[[17.8, 57.2], [12.6, 57.2]], 0.1),
            (Mat::WhitePaint, &[[17.8, 60.0], [12.6, 60.0]], 0.1),
        ],
        lot: &[[-227.8, 67.2], [-245.6, 67.3], [-245.2, 130.8], [-227.5, 131.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
