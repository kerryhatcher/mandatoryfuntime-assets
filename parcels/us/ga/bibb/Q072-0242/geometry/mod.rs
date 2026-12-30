//! 155 College Street: a low flat-roofed office building in the slope behind a lawn, with a car park at its back.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0242"],
    address: "155 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Lawn, low walls, court with a blue and green canopy, car park with its lines, and machines on the roof",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "All walls, windows and doors: no photo was found",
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

crate::home_detail!(Vec2::new(-1140.0, -234.0));

pub static HOME: Home = Home {
    at: [-1128.9, -228.5, -104.9],
    floor: 28.5,
    coat: Coat {
        wall: C(0xb9a58c),
        boards: None,
        base: C(0x8d7a66),
        trim: C(0xe8e4d8),
        shutter: C(0x2a302e),
        roof: C(0x9a9b9a),
        door: C(0x3a3c40),
    },
    parts: &[
        Part::new([0.0, 0.0, 15.0, 27.1], 3.1, 0.02, Crown::Flat(0.3)),
        Part::new([15.0, 13.1, 21.5, 27.0], 3.1, 0.02, Crown::Flat(0.3)),
        Part::new([1.6, 27.1, 7.6, 32.0], 2.0, 0.05, Crown::Shed(On::Front(0.0), 2.6)),
    ],
    // Machines on the roof.
    lumps: &[
        ([4.4, 7.4, 6.4, 8.8], 3.1, 4.3, C(0xa9acac)),
        ([9.6, 18.6, 11.6, 20.0], 3.1, 4.3, C(0xa9acac)),
        ([3.0, 18.0, 4.8, 19.6], 3.1, 4.2, C(0xa9acac)),
        ([8.0, 7.6, 11.0, 8.6], 3.1, 4.2, C(0xa9acac)),
        ([14.4, 22.0, 16.2, 23.4], 3.1, 4.2, C(0xa9acac)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[hole(Kind::Fixed([2, 1]), &[2.6, 6.0, 9.4, 12.8], 0.8, [0.9, 2.3])],
        ),
        (
            On::Front(13.1),
            &[
                hole(Kind::Glazed, &[17.4], 0.5, [0.0, 2.2]),
                hole(Kind::Fixed([1, 1]), &[18.8], 0.6, [0.0, 2.2]),
            ],
        ),
        (
            On::Right(15.0),
            &[hole(Kind::Fixed([2, 1]), &[3.0, 7.0, 11.0], 0.8, [0.9, 2.3])],
        ),
        (
            On::Right(21.5),
            &[hole(Kind::Fixed([2, 1]), &[15.6, 19.6, 23.8], 0.8, [0.9, 2.3])],
        ),
        (On::Back(27.0), &[hole(Kind::Door, &[19.2], 0.5, [0.0, 2.1])]),
        (
            On::Back(27.1),
            &[hole(Kind::Fixed([2, 1]), &[10.4, 13.6], 0.8, [1.0, 2.3])],
        ),
    ],
    porches: &[Porch {
        deck: [15.1, 9.4, 21.4, 13.1],
        y: [-0.1, 2.45],
        beam: 0.35,
        over: 0.05,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.08),
        posts: &[[15.5, 9.8], [21.0, 9.8]],
        steps: &[([18.4, 9.4], On::Front(0.0), 3.0, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    yard: Yard {
        lawns: &[&[
            [-2.2, -13.0],
            [15.4, -13.4],
            [15.6, 0.0],
            [15.2, 9.0],
            [15.0, 0.0],
            [0.0, 0.0],
            [0.0, 27.0],
            [-1.4, 27.0],
        ]],
        paved: &[
            (Mat::Concrete, &[[15.4, 3.0], [21.6, 3.0], [21.6, 9.4], [15.4, 9.4]]),
            (Mat::Asphalt, &[[0.4, 32.4], [22.2, 28.0], [22.2, 56.6], [-0.9, 57.0]]),
            (Mat::Asphalt, &[[16.2, -13.0], [21.6, -13.0], [21.6, 3.0], [16.2, 3.0]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[0.4, 35.0], [5.2, 35.0]], 0.1),
            (Mat::WhitePaint, &[[0.3, 37.62], [5.1, 37.62]], 0.1),
            (Mat::WhitePaint, &[[0.2, 40.25], [5.0, 40.25]], 0.1),
            (Mat::WhitePaint, &[[0.1, 42.88], [4.9, 42.88]], 0.1),
            (Mat::WhitePaint, &[[0.0, 45.5], [4.8, 45.5]], 0.1),
            (Mat::WhitePaint, &[[-0.1, 48.12], [4.7, 48.12]], 0.1),
            (Mat::WhitePaint, &[[-0.2, 50.75], [4.6, 50.75]], 0.1),
            (Mat::WhitePaint, &[[-0.3, 53.38], [4.5, 53.38]], 0.1),
            (Mat::WhitePaint, &[[-0.4, 56.0], [4.4, 56.0]], 0.1),
            (Mat::WhitePaint, &[[11.6, 31.0], [16.4, 31.0]], 0.1),
            (Mat::WhitePaint, &[[11.56, 33.8], [16.36, 33.8]], 0.1),
            (Mat::WhitePaint, &[[11.52, 36.6], [16.32, 36.6]], 0.1),
            (Mat::WhitePaint, &[[11.48, 39.4], [16.28, 39.4]], 0.1),
            (Mat::WhitePaint, &[[11.44, 42.2], [16.24, 42.2]], 0.1),
            (Mat::WhitePaint, &[[11.4, 45.0], [16.2, 45.0]], 0.1),
            (Mat::Concrete, &[[18.4, 3.0], [18.4, 8.4]], 1.8),
        ],
        walls: &[
            (&[[15.8, 1.6], [15.7, -12.8], [1.6, -13.0]], 0.25, 0.5, Mat::TanBrick),
            (&[[-1.0, 33.0], [-1.2, 44.0], [-1.0, 56.0]], 0.3, 0.7, Mat::Concrete),
        ],
        beds: &[&[[15.2, 3.2], [16.6, 3.2], [16.6, 8.6], [15.2, 8.6]]],
        shrubs: &[
            ([15.9, 4.4], 0.6, 1.1, Mat::DarkLeaf),
            ([15.9, 7.2], 0.6, 1.1, Mat::DarkLeaf),
        ],
        trees: &[[-1159.4, -218.6, 2.0, 7.8]],
        lot: &[
            [-1189.3, -235.4],
            [-1183.8, -213.0],
            [-1115.4, -229.6],
            [-1121.1, -252.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
