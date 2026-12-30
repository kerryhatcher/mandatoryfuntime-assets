//! 844 College Street: a pale yellow house of 1900 with two storeys, a gable to the street and a bay at its right.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0507"],
    address: "844 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale yellow boards and the front porch",
            known: Known::Seen,
            from: "Edge of a photo of the house next door in a county planning packet",
        },
        Evidence {
            what: "The faceted bay and the car park behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Windows, doors and posts",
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

crate::home_detail!(Vec2::new(-901.0, 1060.7));

pub static HOME: Home = Home {
    at: [-905.76, 1050.68, 117.5],
    floor: 35.81,
    coat: Coat {
        wall: C(0xeee2ae),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86888b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.52, 2.9, 12.03, 17.8], 7.1, 0.35, Crown::Deep(11.4)),
        Part::new([12.03, 6.77, 13.07, 9.75], 6.9, 0.35, Crown::Hip(8.6)),
    ],
    walls: &[
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[9.4], 0.48, [0.0, 2.15]),
                sash(&[3.27, 6.78], 0.46, [0.65, 2.75]),
                sash(&[6.77], 0.36, [7.45, 8.55]),
            ],
        ),
        (
            On::Back(17.8),
            &[
                hole(Kind::Glazed, &[6.78], 0.45, [0.0, 2.1]),
                sash(&[3.27, 10.28], 0.46, [0.65, 2.75]),
                sash(&[3.27, 6.78, 10.28], 0.46, [4.3, 6.25]),
                sash(&[6.77], 0.36, [7.45, 8.55]),
            ],
        ),
        (
            On::Left(1.52),
            &[
                sash(&[4.39, 7.37, 10.35, 13.33, 16.31], 0.46, [0.65, 2.75]),
                sash(&[4.39, 7.37, 10.35, 13.33, 16.31], 0.46, [4.3, 6.25]),
            ],
        ),
        (
            On::Right(12.03),
            &[
                sash(&[4.8, 11.05, 13.75, 16.45], 0.46, [0.65, 2.75]),
                sash(&[4.8, 11.05, 13.75, 16.45], 0.46, [4.3, 6.25]),
            ],
        ),
        (
            On::Right(13.07),
            &[sash(&[8.26], 0.46, [0.65, 2.75]), sash(&[8.26], 0.46, [4.2, 6.15])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.52, 0.1, 12.03, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Turned(0.1),
            posts: &[
                [1.82, 0.4],
                [4.3, 0.4],
                [6.78, 0.4],
                [8.35, 0.4],
                [10.45, 0.4],
                [11.73, 0.4],
                [1.82, 2.8],
                [11.73, 2.8],
            ],
            rails: &[
                &[[2.02, 0.4], [4.1, 0.4]],
                &[[4.5, 0.4], [6.57, 0.4]],
                &[[6.98, 0.4], [8.15, 0.4]],
                &[[10.65, 0.4], [11.53, 0.4]],
                &[[1.82, 0.6], [1.82, 2.6]],
                &[[11.73, 0.6], [11.73, 2.6]],
            ],
            steps: &[([9.4, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.98, 17.8, 7.58, 18.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.78, 18.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [7.1, 5.6],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.3, 15.4],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[9.4, -1.4], [9.4, -14.55]], 1.4)],
        trees: &[
            [-889.5, 1073.5, 4.5, 16.4],
            [-885.0, 1070.5, 3.5, 16.3],
            [-900.5, 1071.5, 4.0, 14.7],
            [-882.5, 1062.5, 6.0, 14.7],
        ],
        lot: &[[-890.3, 1082.4], [-880.4, 1063.5], [-912.0, 1047.3], [-918.9, 1060.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
