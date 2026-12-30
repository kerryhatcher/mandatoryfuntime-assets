//! 1535 Montpelier Avenue: the plaza of Mercer Village, with raised beds, a slanting walk and lamps.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0075"],
    address: "1535 Montpelier Ave",
    evidence: &[
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Paving, raised beds, slanting walk with its rail, lamps",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights of the lamps, the rail and the edges of the beds, and which shrubs grow in them",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1356.9, 1603.7), true);

pub static HOME: Home = Home {
    at: [-1354.21, 1652.57, -76.6],
    floor: 34.66,
    yard: Yard {
        beds: &[
            &[
                [54.14, 23.29],
                [52.87, 20.01],
                [48.22, 15.81],
                [41.99, 11.76],
                [35.53, 8.67],
                [31.25, 7.65],
                [33.33, 11.44],
                [38.91, 16.06],
                [45.69, 19.94],
            ],
            &[
                [50.29, 14.87],
                [52.85, 9.31],
                [51.37, 4.33],
                [48.38, 4.34],
                [47.12, 10.51],
            ],
            &[[42.82, 10.0], [45.05, 5.39], [42.92, 1.8], [40.19, 4.23]],
            &[[56.09, 17.28], [57.02, 13.39], [55.07, 12.93], [54.15, 16.82]],
            &[[36.18, 5.95], [34.6, 3.93], [32.29, 5.02]],
        ],
        paved: &[(
            Mat::Paver,
            &[
                [60.81, 22.21],
                [58.75, 30.37],
                [-0.0, 15.81],
                [35.37, 5.13],
                [46.22, 0.0],
                [53.33, 2.54],
                [59.88, 16.58],
                [60.58, 19.36],
            ],
        )],
        walls: &[
            (
                &[
                    [50.29, 14.87],
                    [52.85, 9.31],
                    [51.37, 4.33],
                    [48.38, 4.34],
                    [47.12, 10.51],
                    [50.29, 14.87],
                ],
                0.18,
                0.45,
                Mat::Steel,
            ),
            (
                &[[42.82, 10.0], [45.05, 5.39], [42.92, 1.8], [40.19, 4.23], [42.82, 10.0]],
                0.18,
                0.45,
                Mat::Steel,
            ),
        ],
        lamps: &[([53.81, 10.47], 4.0), ([38.14, 3.75], 4.0), ([22.5, 5.98], 4.0)],
        fences: &[(&[[55.28, 20.69], [44.65, 13.52], [31.96, 6.38]], 0.95, Fence::Iron)],
        paths: &[(Mat::Concrete, &[[59.47, 22.51], [45.62, 13.76], [30.36, 4.46]], 2.0)],
        shrubs: &[
            ([49.63, 11.63], 0.45, 0.6, Mat::DarkLeaf),
            ([50.81, 9.24], 0.45, 0.6, Mat::DarkLeaf),
            ([50.2, 6.63], 0.45, 0.6, Mat::DarkLeaf),
            ([42.52, 7.36], 0.45, 0.6, Mat::DarkLeaf),
            ([42.91, 4.88], 0.45, 0.6, Mat::DarkLeaf),
        ],
        lot: &[
            [-1361.7, 1588.3],
            [-1370.1, 1588.4],
            [-1369.6, 1648.9],
            [-1351.0, 1617.0],
            [-1343.5, 1607.6],
            [-1344.3, 1600.1],
            [-1356.4, 1590.5],
            [-1359.0, 1589.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
