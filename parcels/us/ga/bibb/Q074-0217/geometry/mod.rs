//! 843 Cherry St: a house of about 1900 in sage green boards with cream trim, a gable with a diamond window, a bay with brackets on its upper floor and a porch on square columns.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0217"],
    address: "843 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with its diamond window, dark green shutters, upper bay, brick chimney, porch, double door and a second door, steps, great tree",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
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

crate::home_detail!(Vec2::new(-407.9, 120.4));

pub static HOME: Home = Home {
    at: [-414.66, 132.76, -0.6],
    floor: 8.42,
    coat: Coat {
        wall: C(0x9aa88c),
        boards: Some(0.14),
        base: C(0x7d4636),
        trim: C(0xf0e9d3),
        shutter: C(0x22382c),
        roof: C(0x6b6e70),
        door: C(0x22382c),
    },
    parts: &[
        Part::new([0.96, 3.57, 13.15, 18.5], 6.6, 0.35, Crown::Hip(10.4)),
        Part::new([0.43, 18.5, 9.25, 23.5], 5.2, 0.35, Crown::Hip(7.6)),
        Part::new([1.0, 3.5, 6.4, 9.0], 6.6, 0.4, Crown::Deep(9.8)).on(6.2),
    ],
    turrets: &[Turret {
        middle: [10.6, 4.0],
        r: 1.5,
        sides: 8,
        from: Some(3.9),
        eaves: 6.4,
        peak: 7.3,
        windows: &[(0, [4.5, 5.9]), (1, [4.5, 5.9]), (7, [4.5, 5.9])],
    }],
    walls: &[
        (On::Front(3.57), &[hole(Kind::Glazed, &[7.5], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.5),
            &[sash(&[11.16], 0.46, [0.65, 2.55]), sash(&[11.16], 0.46, [4.05, 5.8])],
        ),
        (
            On::Left(0.96),
            &[
                sash(&[5.06, 8.05, 11.04, 14.02, 17.01], 0.46, [0.65, 2.55]),
                sash(&[5.06, 8.05, 11.04, 14.02, 17.01], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(13.15),
            &[
                sash(&[5.06, 8.05, 11.04, 14.02, 17.01], 0.46, [0.65, 2.55]),
                sash(&[5.06, 8.05, 11.04, 14.02, 17.01], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Back(23.5),
            &[
                hole(Kind::Glazed, &[4.84], 0.45, [0.0, 2.1]),
                sash(&[1.9, 7.78], 0.42, [0.65, 2.2]),
                sash(&[1.9, 4.84, 7.78], 0.42, [3.35, 4.75]),
            ],
        ),
        (
            On::Left(0.43),
            &[
                sash(&[19.75, 22.25], 0.42, [0.65, 2.2]),
                sash(&[19.75, 22.25], 0.42, [3.35, 4.75]),
            ],
        ),
        (
            On::Right(9.25),
            &[
                sash(&[19.75, 22.25], 0.42, [0.65, 2.2]),
                sash(&[19.75, 22.25], 0.42, [3.35, 4.75]),
            ],
        ),
        (
            On::Front(3.57),
            &[
                sash(&[2.4, 4.6], 0.5, [0.4, 2.5]),
                hole(Kind::Door, &[9.0], 0.42, [0.0, 2.1]),
                sash(&[2.6, 4.9], 0.48, [4.2, 6.0]).shutters(),
            ],
        ),
        (On::Front(3.5), &[hole(Kind::Fixed([2, 2]), &[3.7], 0.3, [7.7, 8.3])]),
    ],
    porches: &[
        Porch {
            deck: [0.7, 0.9, 9.4, 3.57],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.16),
            posts: &[[1.0, 1.2], [3.7, 1.2], [6.4, 1.2], [9.1, 1.2], [1.0, 3.47], [9.1, 3.47]],
            rails: &[
                &[[1.2, 1.2], [3.5, 1.2]],
                &[[3.9, 1.2], [6.2, 1.2]],
                &[[1.0, 1.4], [1.0, 3.27]],
                &[[9.1, 1.4], [9.1, 3.27]],
            ],
            steps: &[([7.5, 0.9], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.04, 23.5, 5.64, 24.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.84, 24.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.6, 8.0],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.5, -0.6], [7.5, -4.0]], 1.4)],
        shrubs: &[([1.6, -0.2], 0.7, 1.1, Mat::DarkLeaf)],
        trees: &[
            [-405.5, 104.5, 5.5, 15.5],
            [-398.0, 130.0, 2.0, 12.8],
            [-400.0, 125.0, 1.5, 9.4],
        ],
        lot: &[[-398.5, 100.0], [-414.0, 100.5], [-413.9, 132.6], [-397.7, 132.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
