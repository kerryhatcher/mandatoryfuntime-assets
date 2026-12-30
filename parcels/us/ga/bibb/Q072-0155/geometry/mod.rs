//! 158 College Street: a car park with no building.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0155"],
    address: "158 College St",
    evidence: &[
        Evidence {
            what: "The lot, the paving, the rows of places, islands, walls and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The lamp: only its shadow shows",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1058.0, -245.0), true);

pub static HOME: Home = Home {
    at: [-1084.53, -245.61, 75.2],
    floor: 24.0,
    yard: Yard {
        lawns: &[&[[-6.0, -10.0], [14.7, -10.0], [14.7, 0.0], [-6.0, 0.0]]],
        paved: &[(Mat::Asphalt, &[[0.0, 0.0], [14.7, 0.0], [14.8, 50.0], [-0.4, 50.0]])],
        beds: &[
            &[[7.8, 38.0], [13.6, 38.0], [13.6, 40.0], [7.8, 40.0]],
            &[[-0.2, 48.0], [3.0, 48.0], [3.0, 50.0], [-0.2, 50.0]],
        ],
        paths: &[
            (Mat::WhitePaint, &[[0.2, 1.6], [5.4, 1.6]], 0.1),
            (Mat::WhitePaint, &[[0.18, 4.1], [5.38, 4.1]], 0.1),
            (Mat::WhitePaint, &[[0.17, 6.6], [5.37, 6.6]], 0.1),
            (Mat::WhitePaint, &[[0.15, 9.1], [5.35, 9.1]], 0.1),
            (Mat::WhitePaint, &[[0.13, 11.6], [5.33, 11.6]], 0.1),
            (Mat::WhitePaint, &[[0.12, 14.1], [5.32, 14.1]], 0.1),
            (Mat::WhitePaint, &[[0.1, 16.6], [5.3, 16.6]], 0.1),
            (Mat::WhitePaint, &[[0.08, 19.1], [5.28, 19.1]], 0.1),
            (Mat::WhitePaint, &[[0.07, 21.6], [5.27, 21.6]], 0.1),
            (Mat::WhitePaint, &[[0.05, 24.1], [5.25, 24.1]], 0.1),
            (Mat::WhitePaint, &[[0.03, 26.6], [5.23, 26.6]], 0.1),
            (Mat::WhitePaint, &[[0.02, 29.1], [5.22, 29.1]], 0.1),
            (Mat::WhitePaint, &[[-0.0, 31.6], [5.2, 31.6]], 0.1),
            (Mat::WhitePaint, &[[-0.02, 34.1], [5.18, 34.1]], 0.1),
            (Mat::WhitePaint, &[[-0.03, 36.6], [5.17, 36.6]], 0.1),
            (Mat::WhitePaint, &[[-0.05, 39.1], [5.15, 39.1]], 0.1),
            (Mat::WhitePaint, &[[-0.07, 41.6], [5.13, 41.6]], 0.1),
            (Mat::WhitePaint, &[[-0.08, 44.1], [5.12, 44.1]], 0.1),
            (Mat::WhitePaint, &[[-0.1, 46.6], [5.1, 46.6]], 0.1),
            (Mat::WhitePaint, &[[14.6, 10.4], [9.4, 10.4]], 0.1),
            (Mat::WhitePaint, &[[14.6, 12.92], [9.4, 12.92]], 0.1),
            (Mat::WhitePaint, &[[14.6, 15.44], [9.4, 15.44]], 0.1),
            (Mat::WhitePaint, &[[14.6, 17.96], [9.4, 17.96]], 0.1),
            (Mat::WhitePaint, &[[14.6, 20.48], [9.4, 20.48]], 0.1),
            (Mat::WhitePaint, &[[14.6, 23.0], [9.4, 23.0]], 0.1),
            (Mat::WhitePaint, &[[14.6, 25.52], [9.4, 25.52]], 0.1),
            (Mat::WhitePaint, &[[14.6, 28.04], [9.4, 28.04]], 0.1),
            (Mat::WhitePaint, &[[14.6, 30.56], [9.4, 30.56]], 0.1),
            (Mat::WhitePaint, &[[14.6, 33.08], [9.4, 33.08]], 0.1),
            (Mat::WhitePaint, &[[14.6, 35.6], [9.4, 35.6]], 0.1),
            (Mat::WhitePaint, &[[14.4, 5.0], [9.4, 5.0]], 0.1),
            (Mat::WhitePaint, &[[14.4, 7.3], [9.4, 7.3]], 0.1),
            (Mat::WhitePaint, &[[14.4, 9.6], [9.4, 9.6]], 0.1),
            (Mat::WhitePaint, &[[14.4, 6.0], [9.4, 7.6]], 0.1),
            (Mat::WhitePaint, &[[14.4, 6.5], [9.4, 8.1]], 0.1),
            (Mat::WhitePaint, &[[14.4, 7.0], [9.4, 8.6]], 0.1),
        ],
        walls: &[(&[[0.0, 23.0], [-0.3, 47.0]], 0.3, 0.7, Mat::Concrete)],
        trees: &[
            [-1087.6, -233.4, 5.0, 11.6],
            [-1044.0, -241.0, 2.0, 5.7],
            [-1088.6, -247.6, 1.5, 4.8],
            [-1037.9, -258.4, 1.8, 3.5],
        ],
        lot: &[
            [-1035.5, -258.9],
            [-1084.5, -245.6],
            [-1080.8, -231.4],
            [-1031.5, -244.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
