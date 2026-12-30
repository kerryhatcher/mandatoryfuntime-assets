//! 969 Walnut Street: a low pale blue house with its gable to the street, and a screened porch under a striped metal awning.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0080"],
    address: "969 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale blue boards, white trim, vent in three parts in the gable, striped awning, screens in white frames, blue brick base, grey steps with black rails, walk and lawn, blue shed",
            known: Known::Seen,
            from: "Photos of a rental listing of 2024, looked at only",
        },
        Evidence {
            what: "White walls, tall windows in moulded frames, a brown mantel with a tiled surround, white five-panel doors, ceiling fans and a claw-foot tub",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show several of the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-640.0, -236.9));

pub static HOME: Home = Home {
    at: [-645.11, -227.89, -0.6],
    floor: 13.55,
    coat: Coat {
        wall: C(0x9db0c4),
        boards: Some(0.14),
        base: C(0x24507e),
        trim: C(0xf4f5f3),
        shutter: C(0x2a302e),
        roof: C(0x8b8e90),
        door: C(0xf0f0ec),
    },
    parts: &[
        Part::new([0.0, 2.4, 9.68, 19.18], 3.1, 0.35, Crown::Deep(6.3)),
        Part::new([3.89, 29.95, 9.7, 36.56], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[4.84], 0.48, [0.0, 2.15]),
                sash(&[1.61, 8.07], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(19.18),
            &[
                hole(Kind::Glazed, &[4.84], 0.45, [0.0, 2.1]),
                sash(&[1.61, 8.07], 0.46, [0.65, 2.55]),
                sash(&[4.84], 0.36, [3.45, 4.55]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[4.08, 7.43, 10.79, 14.15, 17.5], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(9.68),
            &[sash(&[4.08, 7.43, 10.79, 14.15, 17.5], 0.46, [0.65, 2.55])],
        ),
        (On::Front(29.95), &[hole(Kind::Garage, &[6.79], 1.25, [-0.95, 1.2])]),
        (
            On::Front(2.4),
            &[hole(Kind::Louvre, &[4.05, 4.84, 5.63], 0.34, [3.7, 4.6])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.4, 9.68, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.0),
            post: Post::Square(0.08),
            posts: &[
                [0.3, -0.1],
                [3.33, -0.1],
                [6.35, -0.1],
                [9.38, -0.1],
                [0.3, 2.3],
                [9.38, 2.3],
            ],
            rails: &[
                &[[0.5, -0.1], [3.13, -0.1]],
                &[[6.55, -0.1], [9.18, -0.1]],
                &[[0.3, 0.1], [0.3, 2.1]],
                &[[9.38, 0.1], [9.38, 2.1]],
            ],
            steps: &[([4.84, -0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.04, 19.18, 5.64, 20.28],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.84, 20.28], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.84, -1.9], [4.84, -8.55]], 1.4)],
        shrubs: &[
            ([0.4, -1.6], 0.8, 1.3, Mat::DarkLeaf),
            ([9.2, -1.6], 0.8, 1.3, Mat::DarkLeaf),
        ],
        trees: &[
            [-647.5, -252.5, 3.5, 12.0],
            [-643.0, -257.0, 2.0, 12.1],
            [-644.5, -264.5, 2.5, 4.9],
        ],
        lot: &[
            [-657.5, -267.1],
            [-678.6, -266.0],
            [-678.6, -262.3],
            [-667.4, -262.9],
            [-647.8, -262.4],
            [-647.3, -226.2],
            [-637.4, -226.1],
            [-637.7, -267.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_969",
    storeys: &[[0.0, 2.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [3.89, 2.4, 5.79, 19.18],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.4, 3.89, 8.66],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 8.66, 3.89, 13.47],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 13.47, 3.89, 16.43],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 16.43, 3.89, 19.18],
        }, // bath
        Section {
            level: 0,
            plan: [5.79, 2.4, 9.68, 8.09],
        }, // dining
        Section {
            level: 0,
            plan: [5.79, 8.09, 9.68, 13.5],
        }, // kitchen
        Section {
            level: 0,
            plan: [5.79, 13.5, 9.68, 19.18],
        }, // bed
    ],
};
