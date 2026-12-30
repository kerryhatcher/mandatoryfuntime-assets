//! 1094 Georgia Avenue: a large house of 1900 with two storeys under a grey hip roof, with a porch along the avenue and round its right side.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0244"],
    address: "1094 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Grey roofs, red brick chimneys, the porch, walk, curved drive and car park",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-826.7, 195.5));

pub static HOME: Home = Home {
    at: [-825.04, 182.18, 153.5],
    floor: 35.76,
    coat: Coat {
        wall: C(0xd8dad2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x777a7d),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.18, 3.2, 13.74, 21.45], 6.9, 0.35, Crown::Hip(10.6)),
        Part::new([8.4, 2.9, 13.4, 10.0], 6.92, 0.35, Crown::Deep(10.0)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[1.88, 5.26], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Front(2.9), &[sash(&[9.01, 12.04], 0.46, [0.65, 2.75])]),
        (
            On::Back(21.45),
            &[
                hole(Kind::Glazed, &[8.65], 0.45, [0.0, 2.1]),
                sash(&[1.88, 5.26, 12.04], 0.46, [0.65, 2.75]),
                sash(&[1.88, 5.26, 8.65, 12.04], 0.46, [4.2, 6.15]),
            ],
        ),
        (
            On::Left(0.18),
            &[
                sash(&[4.72, 7.76, 10.8, 13.85, 16.89, 19.93], 0.46, [0.65, 2.75]),
                sash(&[4.72, 7.76, 10.8, 13.85, 16.89, 19.93], 0.46, [4.2, 6.15]),
            ],
        ),
        (
            On::Right(13.74),
            &[
                sash(&[4.72, 7.76, 10.8, 13.85, 16.89, 19.93], 0.46, [0.65, 2.75]),
                sash(&[10.91, 13.92, 16.93, 19.94], 0.46, [4.2, 6.15]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.13, 0.3, 13.74, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [1.43, 0.6],
                [4.43, 0.6],
                [5.95, 0.6],
                [8.05, 0.6],
                [10.44, 0.6],
                [13.44, 0.6],
                [1.43, 3.1],
            ],
            rails: &[
                &[[1.63, 0.6], [4.23, 0.6]],
                &[[4.63, 0.6], [5.75, 0.6]],
                &[[8.25, 0.6], [10.24, 0.6]],
                &[[10.64, 0.6], [13.24, 0.6]],
                &[[1.43, 0.8], [1.43, 2.9]],
            ],
            steps: &[([7.0, 0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.74, 0.3, 17.1, 9.49],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [14.04, 0.6],
                [16.8, 0.6],
                [16.8, 3.53],
                [16.8, 6.46],
                [16.8, 9.39],
                [14.04, 9.19],
            ],
            rails: &[
                &[[14.24, 0.6], [16.6, 0.6]],
                &[[16.8, 0.8], [16.8, 3.33]],
                &[[16.8, 3.73], [16.8, 6.26]],
                &[[16.8, 6.66], [16.8, 9.19]],
                &[[14.24, 9.19], [16.6, 9.19]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.85, 21.45, 9.46, 22.55],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.65, 22.55], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [11.0, 15.8],
            half: [0.5, 0.4],
            top: 12.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.8, 14.8],
            half: [0.5, 0.4],
            top: 12.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.0, 6.7],
            half: [0.5, 0.4],
            top: 11.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.2], [7.0, -8.35]], 1.4)],
        shrubs: &[([2.2, -1.1], 0.5, 0.8, Mat::DarkLeaf)],
        lot: &[
            [-818.1, 171.3],
            [-842.2, 189.4],
            [-834.9, 214.9],
            [-814.6, 208.8],
            [-810.7, 220.3],
            [-795.5, 215.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
