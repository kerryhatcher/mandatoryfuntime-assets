//! 879 Cherry St: a house of about 1900 in two flats, with olive green scalloped shingles above, drab boards below, a wide front gable with lattice windows and a porch on white columns.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0213"],
    address: "879 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Shingles, boards, gable with its arched group of lattice windows, brick chimney, porch, columns, rail, two doors side by side, wide steps, street tree",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Four chimneys, flat pale roof of the porch",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-468.5, 121.9));

pub static HOME: Home = Home {
    at: [-475.47, 132.00, -0.9],
    floor: 10.16,
    coat: Coat {
        wall: C(0x757a4f),
        boards: Some(0.2),
        base: C(0xd8d3c4),
        trim: C(0xf4f2ea),
        shutter: C(0x2a302e),
        roof: C(0x4d5054),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.53, 3.4, 12.85, 21.1], 7.0, 0.35, Crown::Deep(10.3))],
    walls: &[
        (On::Front(3.4), &[hole(Kind::Glazed, &[5.9], 0.48, [0.0, 2.15])]),
        (
            On::Back(21.1),
            &[
                hole(Kind::Glazed, &[8.23], 0.45, [0.0, 2.1]),
                sash(&[2.07, 5.15, 11.31], 0.46, [0.65, 2.75]),
                sash(&[2.07, 5.15, 8.23, 11.31], 0.46, [4.25, 6.2]),
                sash(&[6.69], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Left(0.53),
            &[
                sash(&[4.88, 7.83, 10.78, 13.73, 16.68, 19.63], 0.46, [0.65, 2.75]),
                sash(&[4.88, 7.83, 10.78, 13.73, 16.68, 19.63], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(12.85),
            &[
                sash(&[4.88, 7.83, 10.78, 13.73, 16.68, 19.63], 0.46, [0.65, 2.75]),
                sash(&[4.88, 7.83, 10.78, 13.73, 16.68, 19.63], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[7.3], 0.45, [0.0, 2.15]),
                sash(&[2.8, 10.6], 0.55, [0.5, 2.5]),
                sash(&[3.2, 10.2], 0.5, [4.1, 5.9]),
                hole(Kind::Arched(3), &[6.7], 0.45, [7.7, 8.7]),
                hole(Kind::Fixed([3, 4]), &[5.6, 7.8], 0.34, [7.7, 8.7]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.0, 12.85, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [0.8, 0.3],
                [3.74, 0.3],
                [5.55, 0.3],
                [7.65, 0.3],
                [9.61, 0.3],
                [12.55, 0.3],
                [0.8, 3.3],
                [12.55, 3.3],
            ],
            rails: &[
                &[[1.0, 0.3], [3.54, 0.3]],
                &[[3.94, 0.3], [5.35, 0.3]],
                &[[7.85, 0.3], [9.41, 0.3]],
                &[[9.81, 0.3], [12.35, 0.3]],
                &[[0.8, 0.5], [0.8, 3.1]],
                &[[12.55, 0.5], [12.55, 3.1]],
            ],
            steps: &[([6.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.43, 21.1, 9.03, 22.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.23, 22.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.2, 9.0],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.2, 16.0],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.2, 9.0],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.2, 16.0],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.5], [6.6, -4.9]], 2.0)],
        lot: &[[-463.0, 109.0], [-477.3, 109.2], [-476.7, 130.7], [-462.4, 130.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
