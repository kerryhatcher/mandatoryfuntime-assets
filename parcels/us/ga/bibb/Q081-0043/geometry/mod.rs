//! 954 Park Place: a teal-blue house of 1880 high on its lawn, with a gable over a bay of three tall windows, a diamond of slats, a flat white crest on its roof and a long grey stair to its porch.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0043"],
    address: "954 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, cream and tan trim, gable, diamond, bay with its cornice and panels, porch, turned posts, brackets, dark door with lights at its sides, long steps, lawn on a bank, concrete stair with iron rails, shrubs",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Pale roof of many gables, white flat parts",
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

crate::home_detail!(Vec2::new(-576.6, 1041.8));

pub static HOME: Home = Home {
    at: [-587.79, 1035.08, 77.3],
    floor: 39.65,
    coat: Coat {
        wall: C(0x2f5a70),
        boards: Some(0.14),
        base: C(0xb9b3a4),
        trim: C(0xe9e0c6),
        shutter: C(0x2a302e),
        roof: C(0xb9bdbf),
        door: C(0x33231e),
    },
    parts: &[
        Part::new(
            [1.7, 3.6, 15.4, 14.6],
            4.5,
            0.35,
            Crown::Deck([5.4, 5.6, 12.6, 11.4], 8.4),
        ),
        Part::new([8.8, 0.8, 14.8, 3.6], 4.5, 0.12, Crown::Flat(0.0)),
        Part::new([4.0, 14.6, 15.4, 19.0], 3.6, 0.35, Crown::Shed(On::Front(0.0), 5.0)),
        Part::new([0.0, 9.9, 1.7, 14.0], 3.9, 0.35, Crown::Shed(On::Right(0.0), 4.5)),
        Part::new([8.7, 0.7, 14.9, 9.0], 4.5, 0.45, Crown::Deep(8.4)).on(4.2),
    ],
    turrets: &[Turret {
        middle: [11.8, 0.8],
        r: 2.1,
        sides: 8,
        from: None,
        eaves: 3.6,
        peak: 4.0,
        windows: &[(0, [0.7, 3.0]), (1, [0.7, 3.0]), (7, [0.7, 3.0])],
    }],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15])]),
        (On::Back(14.6), &[sash(&[2.8], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(1.7), &[sash(&[5.15, 8.25], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Right(15.4),
            &[sash(&[4.97, 7.72, 10.47, 13.22], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Left(8.8), &[sash(&[2.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(14.8), &[sash(&[2.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Back(19.0),
            &[
                hole(Kind::Glazed, &[11.12], 0.45, [0.0, 2.1]),
                sash(&[5.42, 8.28, 13.97], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (On::Left(4.0), &[sash(&[16.8], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(15.4), &[sash(&[16.8], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(9.9), &[sash(&[0.85], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(14.0), &[sash(&[0.85], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(0.0), &[sash(&[11.95], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(3.6), &[sash(&[3.2, 5.2], 0.5, [0.2, 2.9])]),
        (On::Front(0.7), &[hole(Kind::Louvre, &[11.8], 0.36, [6.1, 6.9])]),
    ],
    porches: &[
        Porch {
            deck: [1.7, 1.0, 8.8, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Turned(0.1),
            posts: &[[2.0, 1.3], [5.25, 1.3], [8.5, 1.3], [2.0, 3.5]],
            rails: &[&[[2.2, 1.3], [5.05, 1.3]], &[[2.0, 1.5], [2.0, 3.3]]],
            steps: &[([7.4, 1.0], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.32, 19.0, 11.93, 20.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.12, 20.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [11.8, 6.4],
            half: [0.5, 0.4],
            top: 9.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.3, 8.9],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.4, -0.5], [7.4, -9.4]], 1.4)],
        shrubs: &[
            ([9.4, -1.8], 0.8, 1.0, Mat::DarkLeaf),
            ([11.2, -2.0], 0.8, 1.0, Mat::DarkLeaf),
            ([13.4, -1.8], 0.8, 1.0, Mat::DarkLeaf),
            ([3.0, -0.2], 0.7, 0.9, Mat::DarkLeaf),
            ([4.6, -0.2], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-569.0, 1049.0, 3.0, 14.9],
            [-566.0, 1037.5, 2.5, 9.9],
            [-583.0, 1031.0, 4.0, 9.0],
            [-582.5, 1024.5, 2.0, 3.5],
        ],
        lot: &[
            [-561.8, 1033.9],
            [-595.0, 1018.6],
            [-583.9, 1056.4],
            [-559.8, 1051.1],
            [-557.8, 1040.6],
            [-536.8, 1050.0],
            [-535.7, 1047.5],
            [-562.5, 1035.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
