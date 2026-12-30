//! 973 Cherry St: a yellow house of 1900 at the corner of Nisbet Place with a pedimented gable, a blue door, a porch on slender posts and red brick steps with white rails.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0229"],
    address: "973 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Yellow boards, cream trim, gable with its round panel, chimneys, porch, blue door with its lights, pink base, brick steps, bank with a second flight, magnolia",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "A listing tells of 4 bedrooms",
            known: Known::Seen,
            from: "Summary of a sale listing",
        },
        Evidence {
            what: "The sides and the back",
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

crate::home_detail!(Vec2::new(-629.5, 124.6));

pub static HOME: Home = Home {
    at: [-633.43, 135.22, -12.0],
    floor: 21.43,
    coat: Coat {
        wall: C(0xe5cb6c),
        boards: Some(0.14),
        base: C(0xcf9a92),
        trim: C(0xf4ecd4),
        shutter: C(0x2a302e),
        roof: C(0x82868a),
        door: C(0x2f5f8c),
    },
    parts: &[
        Part::new([1.6, 3.0, 9.06, 19.8], 5.8, 0.35, Crown::Hip(8.1)),
        Part::new([2.73, 19.8, 9.83, 22.7], 2.4, 0.12, Crown::Flat(0.0)),
        Part::new([1.6, 2.9, 6.4, 8.0], 5.8, 0.35, Crown::Deep(8.0)).on(5.5),
    ],
    walls: &[
        (On::Front(3.0), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (On::Back(19.8), &[sash(&[3.47, 7.2], 0.46, [3.65, 5.35])]),
        (
            On::Left(1.6),
            &[
                sash(&[4.68, 8.04, 11.4, 14.76, 18.12], 0.46, [0.65, 2.5]),
                sash(&[4.68, 8.04, 11.4, 14.76, 18.12], 0.46, [3.65, 5.35]),
            ],
        ),
        (
            On::Right(9.06),
            &[
                sash(&[4.68, 8.04, 11.4, 14.76, 18.12], 0.46, [0.65, 2.5]),
                sash(&[4.68, 8.04, 11.4, 14.76, 18.12], 0.46, [3.65, 5.35]),
            ],
        ),
        (
            On::Back(22.7),
            &[
                hole(Kind::Glazed, &[8.05], 0.45, [0.0, 2.1]),
                sash(&[4.5], 0.42, [0.65, 2.05]),
            ],
        ),
        (On::Left(2.73), &[sash(&[21.25], 0.42, [0.65, 2.05])]),
        (On::Right(9.83), &[sash(&[21.25], 0.42, [0.65, 2.05])]),
        (
            On::Front(3.0),
            &[
                sash(&[3.6], 0.5, [0.4, 2.4]),
                sash(&[2.9, 5.0], 0.46, [3.8, 5.4]),
                sash(&[7.7], 0.38, [4.1, 5.4]),
            ],
        ),
        (On::Front(2.9), &[hole(Kind::Fixed([1, 1]), &[4.0], 0.32, [6.3, 6.9])]),
    ],
    porches: &[
        Porch {
            deck: [1.6, 0.3, 9.06, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[
                [1.9, 0.6],
                [4.19, 0.6],
                [6.47, 0.6],
                [8.76, 0.6],
                [1.9, 2.9],
                [8.76, 2.9],
            ],
            rails: &[
                &[[2.1, 0.6], [3.99, 0.6]],
                &[[4.39, 0.6], [6.27, 0.6]],
                &[[1.9, 0.8], [1.9, 2.7]],
                &[[8.76, 0.8], [8.76, 2.7]],
            ],
            steps: &[([7.6, 0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.25, 22.7, 8.86, 23.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.05, 23.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.0, 8.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.8, 12.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.2], [7.6, -7.85]], 1.4)],
        lot: &[[-627.0, 109.3], [-641.3, 114.1], [-627.1, 136.3], [-621.9, 136.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
