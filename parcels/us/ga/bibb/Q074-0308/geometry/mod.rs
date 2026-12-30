//! 1088 Magnolia Street: a pale Folk Victorian house with sage trim, a rust-red door, turned porch posts and a decorated front gable.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0308"],
    address: "1088 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Front gable, trim, porch and broad stair",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Pale siding, sage and rust trim, turned posts, brick base, planting",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Drive to the east and wooded rear",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Unseen openings, exact spacing of posts, sizes of planting and roof fittings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-767.0, 362.8));

pub static HOME: Home = Home {
    at: [-766.09, 352.21, 147.9],
    floor: 21.12,
    coat: Coat {
        wall: C(0xf0e8d3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0x98a28c),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x954736),
    },
    parts: &[
        Part::new([0.5, 4.0, 12.8, 16.1], 3.8, 0.35, Crown::Wide(7.4)),
        Part::new([1.0, 16.1, 4.0, 19.0], 3.5, 0.12, Crown::Flat(0.0)),
        Part::new([4.0, 3.7, 9.4, 9.8], 4.1, 0.35, Crown::Deep(7.45))
            .on(3.5)
            .brackets(),
    ],
    skins: &[
        Skin(On::Front(3.7), [4.1, 9.3], [3.98, 4.16], 0.04, C(0x954736)),
        Skin(On::Front(3.7), [4.83, 4.97], [4.1, 4.92], 0.04, C(0x954736)),
        Skin(On::Front(3.7), [5.73, 5.87], [4.1, 6.03], 0.04, C(0x954736)),
        Skin(On::Front(3.7), [6.63, 6.77], [4.1, 7.15], 0.04, C(0x954736)),
        Skin(On::Front(3.7), [7.53, 7.67], [4.1, 6.03], 0.04, C(0x954736)),
        Skin(On::Front(3.7), [8.43, 8.57], [4.1, 4.92], 0.04, C(0x954736)),
    ],
    walls: &[
        (
            On::Front(4.0),
            &[
                hole(Kind::Glazed, &[6.65], 0.48, [0.0, 2.15]),
                sash(&[2.04, 5.11, 8.19, 11.26], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(16.1), &[sash(&[5.38, 8.35, 11.32], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.5),
            &[
                sash(&[5.51, 8.54, 11.56, 14.59], 0.46, [0.65, 2.75]),
                sash(&[10.05], 0.36, [4.15, 5.25]),
            ],
        ),
        (
            On::Right(12.8),
            &[
                sash(&[5.51, 8.54, 11.56, 14.59], 0.46, [0.65, 2.75]),
                sash(&[10.05], 0.36, [4.15, 5.25]),
            ],
        ),
        (On::Back(19.0), &[hole(Kind::Glazed, &[2.5], 0.45, [0.0, 2.1])]),
        (On::Left(1.0), &[sash(&[17.55], 0.46, [0.65, 2.75])]),
        (On::Right(4.0), &[sash(&[17.55], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.5, 1.4, 12.8, 4.0],
            y: [-0.06, 2.95],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.13),
            posts: &[
                [0.8, 1.7],
                [3.72, 1.7],
                [5.6, 1.7],
                [7.7, 1.7],
                [9.57, 1.7],
                [12.5, 1.7],
                [0.8, 3.9],
                [12.5, 3.9],
            ],
            rails: &[
                &[[1.0, 1.7], [3.52, 1.7]],
                &[[3.92, 1.7], [5.4, 1.7]],
                &[[7.9, 1.7], [9.38, 1.7]],
                &[[9.77, 1.7], [12.3, 1.7]],
                &[[0.8, 1.9], [0.8, 3.7]],
                &[[12.5, 1.9], [12.5, 3.7]],
            ],
            steps: &[([6.65, 1.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.7, 19.0, 3.3, 20.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.5, 20.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Dirt, &[[-2.4, -8.0], [0.1, -8.0], [0.1, 21.0], [-2.4, 21.0]])],
        paths: &[(Mat::Concrete, &[[6.65, -0.1], [6.65, -4.5]], 2.0)],
        shrubs: &[
            ([1.6, 0.6], 0.56, 0.8, Mat::DarkLeaf),
            ([3.0, 0.6], 0.56, 0.8, Mat::DarkLeaf),
            ([4.4, 0.6], 0.56, 0.8, Mat::DarkLeaf),
            ([8.9, 0.6], 0.56, 0.8, Mat::DarkLeaf),
            ([10.4, 0.6], 0.56, 0.8, Mat::DarkLeaf),
            ([11.8, 0.6], 0.56, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-765.5, 373.5, 4.8, 18.3],
            [-745.0, 391.0, 6.5, 13.9],
            [-752.5, 378.0, 6.0, 12.1],
            [-756.5, 390.5, 1.5, 19.9],
            [-760.5, 386.5, 3.5, 14.1],
            [-756.0, 382.5, 7.0, 10.8],
        ],
        lot: &[
            [-762.6, 353.2],
            [-775.4, 361.0],
            [-756.2, 394.1],
            [-749.8, 391.7],
            [-747.3, 395.9],
            [-737.8, 393.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
