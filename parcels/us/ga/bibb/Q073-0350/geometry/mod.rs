//! 669 Arlington Place: a house of about 1885 to 1890 with a gable at its left, a porch beside it and a long low wing behind.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0350"],
    address: "669 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Crisp white horizontal clapboard, white trim, steep left front gable bay with diamond attic louver and brick chimney behind the ridge",
            known: Known::Seen,
            from: "Ground-level photo of July 2020",
        },
        Evidence {
            what: "Porch details, side and rear windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms, 1 bath, pine floors and a fireplace, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1028.4, 770.0));

pub static HOME: Home = Home {
    at: [-1016.88, 774.24, -103.1],
    floor: 34.47,
    coat: Coat {
        wall: C(0xf0efe9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf6f5f0),
        shutter: C(0x2a302e),
        roof: C(0x52555a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 1.7, 5.7, 13.2], 3.87, 0.35, Crown::Deep(7.31)),
        Part::new([5.7, 3.0, 12.6, 15.6], 4.1, 0.35, Crown::Hip(6.64)),
        Part::new([5.7, 15.6, 12.6, 24.0], 4.08, 0.12, Crown::Flat(0.0)),
        Part::new([3.4, 13.2, 5.7, 15.8], 3.3, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.7),
            &[
                sash(&[1.43, 4.28], 0.46, [0.65, 2.75]),
                hole(Kind::Louvre, &[2.85], 0.44, [5.15, 5.95]),
            ],
        ),
        (On::Back(13.2), &[sash(&[1.6], 0.46, [0.65, 2.75])]),
        (On::Left(0.0), &[sash(&[3.14, 6.01, 8.89, 11.76], 0.46, [0.65, 2.75])]),
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[10.88], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Right(12.6),
            &[sash(&[4.58, 7.72, 10.88, 14.03], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[10.88], 0.45, [0.0, 2.1]),
                sash(&[7.42], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(5.7), &[sash(&[17.17, 19.9, 22.63], 0.46, [0.65, 2.75])]),
        (On::Right(12.6), &[sash(&[17.0, 19.8, 22.6], 0.46, [0.65, 2.75])]),
        (On::Back(15.8), &[sash(&[4.55], 0.46, [0.65, 2.55])]),
        (On::Left(3.4), &[sash(&[14.5], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [5.7, 0.1, 12.6, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[6.0, 0.4], [9.15, 0.4], [12.3, 0.4], [6.0, 2.9], [12.3, 2.9]],
            rails: &[
                &[[9.35, 0.4], [12.1, 0.4]],
                &[[6.0, 0.6], [6.0, 2.7]],
                &[[12.3, 0.6], [12.3, 2.7]],
            ],
            steps: &[([7.0, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.07, 24.0, 11.68, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.88, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [10.08, 6.51],
            half: [0.5, 0.4],
            top: 8.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.64, 6.42],
            half: [0.5, 0.4],
            top: 8.5,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.4], [7.0, -8.05]], 1.4)],
        shrubs: &[
            ([4.4, -1.1], 0.5, 0.94, Mat::DarkLeaf),
            ([3.3, -1.1], 0.5, 0.83, Mat::DarkLeaf),
        ],
        trees: &[
            [-1050.5, 777.0, 4.5, 13.8],
            [-1038.5, 778.5, 3.0, 13.6],
            [-1042.0, 775.5, 2.0, 12.7],
            [-1046.0, 770.0, 3.0, 5.0],
            [-1032.5, 775.5, 2.0, 4.3],
        ],
        lot: &[
            [-1050.0, 780.5],
            [-1039.7, 777.6],
            [-1039.1, 780.3],
            [-1013.9, 774.3],
            [-1017.1, 761.1],
            [-1052.5, 770.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "arlington_pl_669",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.7, 3.0, 7.75, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [7.75, 3.0, 12.6, 7.04],
        }, // living
        Section {
            level: 0,
            plan: [7.75, 7.04, 12.6, 10.21],
        }, // bed
        Section {
            level: 0,
            plan: [7.75, 10.21, 12.6, 12.28],
        }, // bath
        Section {
            level: 0,
            plan: [7.75, 12.28, 12.6, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 1.7, 5.7, 13.2],
        }, // bed
        Section {
            level: 0,
            plan: [5.7, 15.6, 12.6, 21.7],
        }, // kitchen
        Section {
            level: 0,
            plan: [5.7, 21.7, 12.6, 24.0],
        }, // laundry
        Section {
            level: 0,
            plan: [3.4, 13.2, 5.7, 15.8],
        }, // store
    ],
};
