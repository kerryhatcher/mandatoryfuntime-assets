//! 423 Spring Street: a white two-story house with a steep gable, a blue double door and a detached garage.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0276"],
    address: "423 Spring St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Porch fretwork, blue double door, picket fence, corrugated garage with hinged doors",
            known: Known::Seen,
            from: "Photo of the county assessor of 2018",
        },
        Evidence {
            what: "White walls, vent in gable and hedge",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Paved drive, rear roof and white porch",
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

crate::home_detail!(Vec2::new(-567.4, 187.3));

pub static HOME: Home = Home {
    at: [-576.61, 184.85, 61.1],
    floor: 13.96,
    coat: Coat {
        wall: C(0xf1eee8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x294c71),
    },
    parts: &[
        Part::new([0.0, 2.36, 13.1, 13.6], 6.6, 0.35, Crown::Deep(10.7)).brackets(),
        Part::new([2.5, 13.6, 13.1, 15.4], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([2.21, -5.53, 3.66, -0.84], 2.3, 0.12, Crown::Flat(0.0)),
        Part::new([3.66, -5.53, 11.18, -0.84], 2.8, 0.35, Crown::Wide(5.7)),
        Part::new([-3.52, -8.77, 1.98, -5.15], 2.3, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.36),
            &[
                hole(Kind::Glazed, &[7.3], 0.48, [0.0, 2.15]),
                sash(&[1.64, 4.91, 11.46], 0.46, [0.65, 2.55]),
                sash(&[6.55], 0.36, [6.95, 8.05]),
            ],
        ),
        (
            On::Back(13.6),
            &[
                sash(&[1.2], 0.46, [0.65, 2.55]),
                sash(&[1.64, 4.91, 8.19, 11.46], 0.46, [4.05, 5.8]),
                sash(&[6.55], 0.36, [6.95, 8.05]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.76, 6.57, 9.38, 12.2], 0.46, [0.65, 2.55]),
                sash(&[3.76, 6.57, 9.38, 12.2], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(13.1),
            &[
                sash(&[3.76, 6.57, 9.38, 12.2], 0.46, [0.65, 2.55]),
                sash(&[3.76, 6.57, 9.38, 12.2], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Back(15.4),
            &[
                hole(Kind::Glazed, &[7.8], 0.45, [0.0, 2.1]),
                sash(&[4.27, 11.33], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(2.5), &[sash(&[14.5], 0.46, [0.65, 2.75])]),
        (On::Right(13.1), &[sash(&[14.5], 0.46, [0.65, 2.75])]),
        (
            On::Front(-5.53),
            &[
                hole(Kind::Garage, &[5.54], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[9.3], 1.25, [-0.65, 1.5]),
            ],
        ),
        (On::Front(-8.77), &[hole(Kind::Garage, &[-0.77], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 1.16, 13.08, 2.36],
            y: [-0.06, 3.15],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.12),
            posts: &[
                [0.3, 1.46],
                [2.8, 1.46],
                [5.29, 1.46],
                [6.25, 1.46],
                [8.35, 1.46],
                [10.28, 1.46],
                [12.78, 1.46],
                [0.3, 2.26],
                [12.78, 2.26],
            ],
            rails: &[
                &[[0.5, 1.46], [2.6, 1.46]],
                &[[3.0, 1.46], [5.09, 1.46]],
                &[[5.49, 1.46], [6.05, 1.46]],
                &[[8.55, 1.46], [10.08, 1.46]],
                &[[10.48, 1.46], [12.58, 1.46]],
            ],
            steps: &[([7.3, 1.16], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.0, 15.4, 8.6, 16.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.8, 16.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.72, 6.59],
        half: [0.5, 0.4],
        top: 11.67,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        lot: &[
            [-580.5, 183.2],
            [-586.5, 187.0],
            [-573.8, 204.5],
            [-551.6, 189.6],
            [-559.8, 176.8],
            [-579.1, 186.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
