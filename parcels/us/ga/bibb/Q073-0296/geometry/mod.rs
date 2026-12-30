//! 638 College Street: a narrow red-brown brick house of 1913 with a temple gable: a fan window in a white pediment, four short windows with black shutters, and under them a full porch on fluted white columns with its door at the right.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0296"],
    address: "638 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, pediment and fan window, short upper windows, porch with four fluted columns, iron rail, door between lights and its number, brick steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026 and photos of a listing, looked at only",
        },
        Evidence {
            what: "Brick carriage house: arched window over white doors with cross braces",
            known: Known::Seen,
            from: "Photos of the county assessor of 2023 and of a listing",
        },
        Evidence {
            what: "Roof, chimneys at both sides",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Carriage house of 19 by 32 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "That Neel Reid drew it: only a listing says so",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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
    also: &[Vec2::new(-784.4, 663.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-815.6, 670.6));

pub static HOME: Home = Home {
    at: [-829.03, 667.64, 74.2],
    floor: 39.00,
    coat: Coat {
        wall: C(0x9b5c47),
        boards: None,
        base: C(0x7f4536),
        trim: C(0xf4f2ec),
        shutter: C(0x1f2324),
        roof: C(0x5d5f63),
        door: C(0xb9c4c8),
    },
    parts: &[
        Part::new([2.7, 4.8, 11.5, 23.6], 7.3, 0.35, Crown::Deep(9.9)),
        Part::new([4.7, 39.0, 11.4, 46.8], 2.9, 0.3, Crown::Deep(4.7)),
    ],
    walls: &[
        (
            On::Front(4.8),
            &[
                hole(Kind::Glazed, &[10.3], 0.48, [0.0, 2.15]),
                sash(&[7.1], 0.36, [7.65, 8.73]).panes([3, 2]),
            ],
        ),
        (
            On::Back(23.6),
            &[
                hole(Kind::Glazed, &[7.1], 0.45, [0.0, 2.1]),
                sash(&[4.17, 10.03], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[4.17, 7.1, 10.03], 0.46, [4.4, 6.35]).panes([3, 2]),
                sash(&[7.1], 0.36, [7.65, 8.73]).panes([3, 2]),
            ],
        ),
        (
            On::Left(2.7),
            &[
                sash(&[6.37, 9.5, 12.63, 15.77, 18.9, 22.03], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.37, 9.5, 12.63, 15.77, 18.9, 22.03], 0.46, [4.4, 6.35]).panes([3, 2]),
            ],
        ),
        (
            On::Right(11.5),
            &[
                sash(&[6.37, 9.5, 12.63, 15.77, 18.9, 22.03], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.37, 9.5, 12.63, 15.77, 18.9, 22.03], 0.46, [4.4, 6.35]).panes([3, 2]),
            ],
        ),
        (
            On::Front(4.8),
            &[
                sash(&[4.7, 7.6], 0.5, [0.3, 2.6]).panes([3, 3]).shutters(),
                sash(&[4.2, 6.1, 8.1, 10.0], 0.42, [5.3, 6.5]).panes([3, 1]).shutters(),
                hole(Kind::Louvre, &[7.1], 0.6, [8.9, 9.05]),
            ],
        ),
        (
            On::Front(39.0),
            &[
                hole(Kind::Garage, &[8.1], 2.4, [-1.6, 0.7]),
                hole(Kind::Arched(5), &[8.1], 0.8, [1.9, 3.5]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.6, 0.1, 11.8, 4.8],
            y: [-0.06, 3.5],
            beam: 0.75,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.2),
            posts: &[
                [2.9, 0.4],
                [5.77, 0.4],
                [8.63, 0.4],
                [11.5, 0.4],
                [2.9, 4.7],
                [11.5, 4.7],
            ],
            rails: &[
                &[[3.1, 0.4], [5.57, 0.4]],
                &[[5.97, 0.4], [8.43, 0.4]],
                &[[2.9, 0.6], [2.9, 4.5]],
                &[[11.5, 0.6], [11.5, 4.5]],
            ],
            steps: &[([10.3, 0.1], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.3, 23.6, 7.9, 24.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.1, 24.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.2, 13.6],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.0, 17.0],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[10.3, -1.4], [10.3, -4.8]], 1.8)],
        shrubs: &[
            ([3.4, -0.9], 1.1, 1.0, Mat::DarkLeaf),
            ([5.0, -1.3], 1.2, 1.9, Mat::DarkLeaf),
            ([6.8, -0.9], 1.2, 1.1, Mat::DarkLeaf),
            ([8.4, -1.1], 1.0, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-802.0, 672.5, 2.0, 8.4],
            [-797.0, 671.0, 3.0, 6.7],
            [-785.5, 668.0, 2.0, 6.0],
            [-791.5, 669.5, 3.0, 3.6],
            [-785.5, 656.5, 3.5, 3.5],
        ],
        lot: &[[-782.5, 655.5], [-831.8, 668.9], [-828.9, 679.8], [-779.5, 666.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
