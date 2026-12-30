//! 1133 Magnolia St: two paved lots with marked bays on the College Street side and a grass bank between them.
//!
//! Sources are in `notes/magnolia-open-grounds.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0576"],
    address: "1133 Magnolia St",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Asphalt yards, grass islands, trees, hedge and walk",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Yellow parking lines",
            known: Known::Measured,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Edges beneath trees, hedge height and length of faded stripes",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-870.9, 326.1), true);

pub static HOME: Home = Home {
    at: [-813.10, 348.23, -105.1],
    floor: 20.25,
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[1.0, 80.0], [65.0, 80.0], [65.0, 98.4], [1.0, 98.4]]),
            (Mat::Asphalt, &[[1.0, 59.0], [65.0, 59.0], [65.0, 76.9], [1.0, 76.9]]),
            (
                Mat::Asphalt,
                &[[65.0, 59.0], [71.0, 59.0], [71.0, 100.0], [65.0, 100.0]],
            ),
            (Mat::Asphalt, &[[2.0, 4.0], [26.5, 4.0], [26.5, 53.0], [2.0, 53.0]]),
            (Mat::Asphalt, &[[27.0, 49.0], [29.0, 49.0], [29.0, 53.0], [27.0, 53.0]]),
        ],
        paths: &[
            (Mat::YellowPaint, &[[1.9, 92.7], [1.9, 98.2]], 0.12),
            (Mat::YellowPaint, &[[6.0, 92.7], [6.0, 98.2]], 0.12),
            (Mat::YellowPaint, &[[8.8, 92.7], [8.8, 98.2]], 0.12),
            (Mat::YellowPaint, &[[14.3, 92.7], [14.3, 98.2]], 0.12),
            (Mat::YellowPaint, &[[17.0, 92.7], [17.0, 98.2]], 0.12),
            (Mat::YellowPaint, &[[19.7, 92.7], [19.7, 98.2]], 0.12),
            (Mat::YellowPaint, &[[22.5, 92.7], [22.5, 98.2]], 0.12),
            (Mat::YellowPaint, &[[25.3, 92.7], [25.3, 98.2]], 0.12),
            (Mat::YellowPaint, &[[30.8, 92.7], [30.8, 98.2]], 0.12),
            (Mat::YellowPaint, &[[33.4, 92.7], [33.4, 98.2]], 0.12),
            (Mat::YellowPaint, &[[37.2, 92.7], [37.2, 98.2]], 0.12),
            (Mat::YellowPaint, &[[39.7, 92.7], [39.7, 98.2]], 0.12),
            (Mat::YellowPaint, &[[42.2, 92.7], [42.2, 98.2]], 0.12),
            (Mat::YellowPaint, &[[44.9, 92.7], [44.9, 98.2]], 0.12),
            (Mat::YellowPaint, &[[47.4, 92.7], [47.4, 98.2]], 0.12),
            (Mat::YellowPaint, &[[50.0, 92.7], [50.0, 98.2]], 0.12),
            (Mat::YellowPaint, &[[55.3, 92.7], [55.3, 98.2]], 0.12),
            (Mat::YellowPaint, &[[2.2, 80.0], [2.2, 85.4]], 0.12),
            (Mat::YellowPaint, &[[4.9, 80.0], [4.9, 85.4]], 0.12),
            (Mat::YellowPaint, &[[7.5, 80.0], [7.5, 85.4]], 0.12),
            (Mat::YellowPaint, &[[10.2, 80.0], [10.2, 85.4]], 0.12),
            (Mat::YellowPaint, &[[13.0, 80.0], [13.0, 85.4]], 0.12),
            (Mat::YellowPaint, &[[15.8, 80.0], [15.8, 85.4]], 0.12),
            (Mat::YellowPaint, &[[19.6, 80.0], [19.6, 85.4]], 0.12),
            (Mat::YellowPaint, &[[22.3, 80.0], [22.3, 85.4]], 0.12),
            (Mat::YellowPaint, &[[25.1, 80.0], [25.1, 85.4]], 0.12),
            (Mat::YellowPaint, &[[27.8, 80.0], [27.8, 85.4]], 0.12),
            (Mat::YellowPaint, &[[30.6, 80.0], [30.6, 85.4]], 0.12),
            (Mat::YellowPaint, &[[33.3, 80.0], [33.3, 85.4]], 0.12),
            (Mat::YellowPaint, &[[37.3, 80.0], [37.3, 85.4]], 0.12),
            (Mat::YellowPaint, &[[39.8, 80.0], [39.8, 85.4]], 0.12),
            (Mat::YellowPaint, &[[42.3, 80.0], [42.3, 85.4]], 0.12),
            (Mat::YellowPaint, &[[45.0, 80.0], [45.0, 85.4]], 0.12),
            (Mat::YellowPaint, &[[47.6, 80.0], [47.6, 85.4]], 0.12),
            (Mat::YellowPaint, &[[50.1, 80.0], [50.1, 85.4]], 0.12),
            (Mat::YellowPaint, &[[52.8, 80.0], [52.8, 85.4]], 0.12),
            (Mat::YellowPaint, &[[4.9, 71.0], [4.9, 76.7]], 0.12),
            (Mat::YellowPaint, &[[7.7, 71.0], [7.7, 76.7]], 0.12),
            (Mat::YellowPaint, &[[10.5, 71.0], [10.5, 76.7]], 0.12),
            (Mat::YellowPaint, &[[13.2, 71.0], [13.2, 76.7]], 0.12),
            (Mat::YellowPaint, &[[15.9, 71.0], [15.9, 76.7]], 0.12),
            (Mat::YellowPaint, &[[18.7, 71.0], [18.7, 76.7]], 0.12),
            (Mat::YellowPaint, &[[21.4, 71.0], [21.4, 76.7]], 0.12),
            (Mat::YellowPaint, &[[24.1, 71.0], [24.1, 76.7]], 0.12),
            (Mat::YellowPaint, &[[26.9, 71.0], [26.9, 76.7]], 0.12),
            (Mat::YellowPaint, &[[29.6, 71.0], [29.6, 76.7]], 0.12),
            (Mat::YellowPaint, &[[32.4, 71.0], [32.4, 76.7]], 0.12),
            (Mat::YellowPaint, &[[35.1, 71.0], [35.1, 76.7]], 0.12),
            (Mat::YellowPaint, &[[37.6, 71.0], [37.6, 76.7]], 0.12),
            (Mat::YellowPaint, &[[40.2, 71.0], [40.2, 76.7]], 0.12),
            (Mat::YellowPaint, &[[42.9, 71.0], [42.9, 76.7]], 0.12),
            (Mat::YellowPaint, &[[45.7, 71.0], [45.7, 76.7]], 0.12),
            (Mat::YellowPaint, &[[48.5, 71.0], [48.5, 76.7]], 0.12),
            (Mat::YellowPaint, &[[51.2, 71.0], [51.2, 76.7]], 0.12),
            (Mat::YellowPaint, &[[53.9, 71.0], [53.9, 76.7]], 0.12),
            (Mat::YellowPaint, &[[56.6, 71.0], [56.6, 76.7]], 0.12),
            (Mat::YellowPaint, &[[59.4, 71.0], [59.4, 76.7]], 0.12),
            (Mat::YellowPaint, &[[62.2, 71.0], [62.2, 76.7]], 0.12),
            (Mat::Concrete, &[[35.2, 98.4], [35.2, 102.4]], 1.2),
        ],
        hedges: &[
            (&[[4.0, 99.0], [34.2, 99.0]], 0.85, 1.0),
            (&[[36.2, 99.0], [60.0, 99.0]], 0.85, 1.0),
        ],
        trees: &[
            [-892.0, 294.0, 6.0, 17.0],
            [-873.5, 329.5, 3.5, 16.0],
            [-870.0, 332.0, 6.0, 16.7],
            [-872.0, 319.5, 6.5, 14.8],
            [-878.0, 323.0, 6.5, 15.0],
            [-865.0, 331.0, 4.5, 11.0],
            [-836.5, 353.5, 4.0, 10.5],
            [-845.5, 356.0, 3.5, 9.8],
            [-830.0, 351.0, 3.0, 9.1],
            [-819.5, 328.5, 3.0, 4.5],
        ],
        lot: &[
            [-884.9, 291.6],
            [-928.6, 303.4],
            [-909.2, 374.1],
            [-813.1, 348.2],
            [-820.7, 320.7],
            [-864.2, 331.9],
            [-868.6, 318.2],
            [-877.5, 320.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
