//! 1156 Appleton Avenue: a red brick house of 1920 with a porch upon a porch under a half-timbered gable: three low arches below, wooden arches between brick piers above.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0518"],
    address: "1156 Appleton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, arches, parapets, piers, gable with grey-green panels between white boards, finial, small-paned doors, side entrance with its hood, walk, lawn, drive, picket fence",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Grey roof with cross gables, chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-842.4, 1057.8));

pub static HOME: Home = Home {
    at: [-834.71, 1052.75, -152.6],
    floor: 36.29,
    coat: Coat {
        wall: C(0x964a38),
        boards: None,
        base: C(0x8a4334),
        trim: C(0xf2efe6),
        shutter: C(0x2a302e),
        roof: C(0x7a7e82),
        door: C(0xece9e0),
    },
    parts: &[
        Part::new([0.0, 2.8, 7.7, 17.6], 6.8, 0.35, Crown::Hip(10.0)),
        Part::new([7.7, 2.7, 12.0, 9.1], 6.8, 0.35, Crown::Hip(8.8)),
        Part::new([7.7, 9.1, 10.0, 12.6], 6.4, 0.12, Crown::Flat(0.0)),
        Part::new([0.2, -0.1, 7.9, 5.0], 6.8, 0.55, Crown::Deep(9.4))
            .on(6.5)
            .ink(C(0x8d9a8c)),
    ],
    walls: &[
        (
            On::Back(17.6),
            &[
                hole(Kind::Glazed, &[5.78], 0.45, [0.0, 2.1]),
                sash(&[1.93], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[1.93, 5.78], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.28, 7.24, 10.2, 13.16, 16.12], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.28, 7.24, 10.2, 13.16, 16.12], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Right(7.7),
            &[
                sash(&[13.85, 16.35], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[13.85, 16.35], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (On::Front(2.7), &[hole(Kind::Glazed, &[9.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(9.1),
            &[
                sash(&[10.95], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[10.95], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.0),
            &[
                sash(&[4.3, 7.5], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.3, 7.5], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Back(12.6),
            &[
                sash(&[8.85], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[8.85], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Right(10.0),
            &[
                sash(&[10.85], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[10.85], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Front(2.8),
            &[
                hole(Kind::Glazed, &[2.0, 4.1, 6.2], 0.5, [0.0, 2.6]).panes([3, 5]),
                hole(Kind::Glazed, &[2.0, 4.1, 6.2], 0.5, [3.65, 6.1]).panes([3, 5]),
            ],
        ),
        (On::Front(2.7), &[sash(&[9.8], 0.5, [4.3, 6.0])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.0, 7.7, 2.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.28),
            posts: &[[0.7, 0.3], [4.05, 0.3], [7.4, 0.3], [0.7, 2.7], [7.4, 2.7]],
            rails: &[
                &[[0.9, 0.3], [3.85, 0.3]],
                &[[4.25, 0.3], [7.2, 0.3]],
                &[[0.7, 0.5], [0.7, 2.5]],
                &[[7.4, 0.5], [7.4, 2.5]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.98, 17.6, 6.58, 18.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.78, 18.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 9.4],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.6, 12.8],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[9.0, 1.2], [9.0, -1.45]], 1.4)],
        shrubs: &[
            ([1.4, -0.9], 0.6, 0.8, Mat::DarkLeaf),
            ([2.8, -0.9], 0.6, 0.8, Mat::DarkLeaf),
            ([4.2, -0.9], 0.6, 0.8, Mat::DarkLeaf),
            ([5.6, -0.9], 0.6, 0.8, Mat::DarkLeaf),
            ([11.2, -1.0], 0.9, 1.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-830.5, 1056.0, 5.0, 14.0],
            [-830.5, 1062.0, 5.5, 13.4],
            [-842.5, 1074.0, 7.0, 12.8],
        ],
        lot: &[[-849.6, 1078.8], [-839.0, 1083.5], [-827.4, 1055.5], [-849.1, 1043.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
