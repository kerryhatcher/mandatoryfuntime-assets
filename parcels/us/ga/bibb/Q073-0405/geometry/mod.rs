//! 1240 Forsyth St: the eastern end of the shared parking lot, under trees.
//!
//! Sources are in `notes/forsyth-open-lots.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0405"],
    address: "1240 Forsyth St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Asphalt with white and yellow stripes and a tree-covered entrance",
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

crate::home_detail!(Vec2::new(-896.5, 840.5), true);

pub static HOME: Home = Home {
    at: [-883.68, 852.39, -102.1],
    floor: 31.27,
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[0.2, 0.2], [27.8, 0.2], [27.8, 20.2], [0.2, 20.2]])],
        paths: &[
            (Mat::YellowPaint, &[[6.4, 4.4], [11.2, 1.1]], 0.11),
            (Mat::YellowPaint, &[[6.4, 8.4], [11.2, 5.1]], 0.11),
            (Mat::YellowPaint, &[[6.4, 12.4], [11.2, 9.1]], 0.11),
            (Mat::YellowPaint, &[[6.4, 16.4], [11.2, 13.1]], 0.11),
            (Mat::YellowPaint, &[[6.4, 20.4], [11.2, 17.1]], 0.11),
            (Mat::YellowPaint, &[[11.6, 4.2], [16.3, 1.0]], 0.11),
            (Mat::YellowPaint, &[[11.6, 8.2], [16.3, 5.0]], 0.11),
            (Mat::YellowPaint, &[[11.6, 12.2], [16.3, 9.0]], 0.11),
            (Mat::YellowPaint, &[[11.6, 16.2], [16.3, 13.0]], 0.11),
            (Mat::YellowPaint, &[[11.6, 20.2], [16.3, 17.0]], 0.11),
            (Mat::WhitePaint, &[[22.5, 1.0], [27.0, 4.15]], 0.11),
            (Mat::WhitePaint, &[[22.5, 4.25], [27.0, 7.4]], 0.11),
            (Mat::WhitePaint, &[[22.5, 7.5], [27.0, 10.65]], 0.11),
            (Mat::WhitePaint, &[[22.5, 10.75], [27.0, 13.9]], 0.11),
            (Mat::WhitePaint, &[[22.5, 14.0], [27.0, 17.15]], 0.11),
        ],
        lot: &[[-889.6, 824.5], [-909.5, 828.5], [-903.0, 856.5], [-883.9, 852.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
