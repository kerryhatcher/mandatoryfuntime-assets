//! 1650 Hardeman Ave: a wide building of one storey under a flat grey roof with some twenty machines on it, with a gabled entrance of dark ribbed metal between two car parks.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0631"],
    address: "1650 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roof with its machines, gabled entrance, awnings along the back, walks, shrubs, marked bays",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1471.0, 748.8));

pub static HOME: Home = Home {
    at: [-1449.64, 724.04, 179.9],
    floor: 24.76,
    coat: Coat {
        wall: C(0x9a5c48),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xe9e4da),
        shutter: C(0x2a302e),
        roof: C(0x9d9fa0),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.6, 11.8, 37.8, 46.3], 3.2, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 21.4, 3.6, 46.9], 3.18, 0.12, Crown::Flat(0.0)),
        Part::new([27.7, 8.2, 41.6, 11.8], 3.16, 0.12, Crown::Flat(0.0)),
        Part::new([3.4, 8.2, 16.0, 11.8], 3.16, 0.12, Crown::Flat(0.0)),
        Part::new([37.8, 11.8, 41.6, 19.6], 3.14, 0.12, Crown::Flat(0.0)),
        Part::new([17.8, 5.0, 26.1, 20.0], 3.4, 0.12, Crown::Deep(5.6)),
    ],
    walls: &[
        (On::Front(11.8), &[sash(&[16.8, 26.8], 0.46, [0.65, 2.55])]),
        (
            On::Back(46.3),
            &[sash(
                &[5.15, 8.26, 11.37, 14.48, 17.59, 20.7, 23.81, 26.92, 30.03, 33.14, 36.25],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (On::Left(3.6), &[sash(&[13.37, 16.5, 19.63], 0.46, [0.65, 2.55])]),
        (
            On::Right(37.8),
            &[sash(
                &[21.08, 24.05, 27.02, 29.98, 32.95, 35.92, 38.88, 41.85, 44.82],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (On::Front(21.4), &[sash(&[1.8], 0.46, [0.65, 2.55])]),
        (On::Back(46.9), &[hole(Kind::Glazed, &[1.8], 0.45, [0.0, 2.1])]),
        (
            On::Left(0.0),
            &[sash(
                &[22.99, 26.18, 29.37, 32.56, 35.74, 38.93, 42.12, 45.31],
                0.46,
                [0.65, 2.55],
            )],
        ),
        (
            On::Front(8.2),
            &[sash(&[29.44, 32.91, 36.39, 39.86], 0.46, [0.65, 2.55])],
        ),
        (On::Left(27.7), &[sash(&[10.0], 0.46, [0.65, 2.55])]),
        (On::Right(41.6), &[sash(&[10.0], 0.46, [0.65, 2.55])]),
        (On::Front(8.2), &[sash(&[4.97, 8.12, 11.28, 14.43], 0.46, [0.65, 2.55])]),
        (On::Left(3.4), &[sash(&[10.0], 0.46, [0.65, 2.55])]),
        (On::Right(16.0), &[sash(&[10.0], 0.46, [0.65, 2.55])]),
        (On::Back(19.6), &[sash(&[39.7], 0.46, [0.65, 2.55])]),
        (On::Right(41.6), &[sash(&[13.1, 15.7, 18.3], 0.46, [0.65, 2.55])]),
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[22.0], 0.48, [0.0, 2.15]),
                sash(&[19.18, 24.72], 0.46, [0.65, 2.75]),
                sash(&[21.95], 0.36, [3.75, 4.61]),
            ],
        ),
        (On::Back(20.0), &[sash(&[21.95], 0.36, [3.75, 4.61])]),
        (On::Left(17.8), &[sash(&[6.65, 9.95], 0.46, [0.65, 2.75])]),
        (On::Right(26.1), &[sash(&[6.65, 9.95], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [21.2, 3.9, 22.8, 5.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([22.0, 3.9], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.0, 46.9, 2.6, 48.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([1.8, 48.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.8, -0.2, 26.1, 5.0],
            y: [-0.1, 3.1],
            beam: 0.4,
            over: 0.3,
            roof: Crown::Deep(5.5),
            post: Post::Pier(0.22, 1.2),
            posts: &[[18.3, 0.3], [25.6, 0.3]],
            steps: &[([22.0, -0.2], On::Front(0.0), 3.0, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[[-4.0, -36.0], [38.0, -36.0], [38.0, -5.0], [-4.0, -5.0]],
        )],
        paths: &[
            (Mat::WhitePaint, &[[0.0, -6.0], [0.0, -10.8]], 0.1),
            (Mat::WhitePaint, &[[2.77, -6.0], [2.77, -10.8]], 0.1),
            (Mat::WhitePaint, &[[5.54, -6.0], [5.54, -10.8]], 0.1),
            (Mat::WhitePaint, &[[8.31, -6.0], [8.31, -10.8]], 0.1),
            (Mat::WhitePaint, &[[11.08, -6.0], [11.08, -10.8]], 0.1),
            (Mat::WhitePaint, &[[13.85, -6.0], [13.85, -10.8]], 0.1),
            (Mat::WhitePaint, &[[16.62, -6.0], [16.62, -10.8]], 0.1),
            (Mat::WhitePaint, &[[19.38, -6.0], [19.38, -10.8]], 0.1),
            (Mat::WhitePaint, &[[22.15, -6.0], [22.15, -10.8]], 0.1),
            (Mat::WhitePaint, &[[24.92, -6.0], [24.92, -10.8]], 0.1),
            (Mat::WhitePaint, &[[27.69, -6.0], [27.69, -10.8]], 0.1),
            (Mat::WhitePaint, &[[30.46, -6.0], [30.46, -10.8]], 0.1),
            (Mat::WhitePaint, &[[33.23, -6.0], [33.23, -10.8]], 0.1),
            (Mat::WhitePaint, &[[36.0, -6.0], [36.0, -10.8]], 0.1),
        ],
        shrubs: &[
            ([4.4, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([6.6, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([8.8, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([11.0, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([13.2, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([15.4, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([28.6, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([30.8, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([33.0, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([35.2, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([37.4, 7.2], 0.5, 0.9, Mat::DarkLeaf),
            ([39.6, 7.2], 0.5, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1492.5, 688.5, 7.0, 13.6],
            [-1493.5, 700.0, 6.0, 12.2],
            [-1492.5, 679.0, 7.0, 10.1],
            [-1493.0, 674.0, 3.0, 8.5],
            [-1495.0, 721.0, 4.5, 7.2],
            [-1477.0, 678.5, 3.0, 7.0],
            [-1494.5, 733.0, 2.0, 7.1],
            [-1464.5, 661.5, 2.0, 5.5],
            [-1475.5, 786.5, 2.0, 3.0],
        ],
        lot: &[
            [-1461.5, 655.4],
            [-1490.8, 666.8],
            [-1496.2, 671.7],
            [-1494.0, 768.9],
            [-1491.7, 768.2],
            [-1489.3, 787.9],
            [-1487.8, 787.7],
            [-1441.5, 787.7],
            [-1441.7, 694.7],
            [-1461.5, 694.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
