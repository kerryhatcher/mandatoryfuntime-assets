//! 1116 Bond Street: a red-brown brick house of about 1920 in the plain old style, with dark shutters and a white hood on brackets over its door, high above the street at the top of a brick stair.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0181"],
    address: "1116 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white windows, dark shutters, hood, lawn, brick stair with its rail and flower pots, weeping willow",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Grey hipped roof, chimneys, porch at the side",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The year: the county says 1890, the look is later",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-952.4, -90.9));

pub static HOME: Home = Home {
    at: [-944.43, -99.86, 163.2],
    floor: 35.83,
    coat: Coat {
        wall: C(0x8a5244),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xf2efe6),
        shutter: C(0x24282c),
        roof: C(0x5e6064),
        door: C(0xe9e6dc),
    },
    parts: &[
        Part::new([2.9, 3.2, 17.4, 11.5], 5.9, 0.35, Crown::Hip(9.0)),
        Part::new([1.9, 0.0, 12.7, 3.2], 5.9, 0.35, Crown::Hip(8.0)),
        Part::new([0.0, 3.2, 2.9, 11.5], 3.0, 0.35, Crown::Shed(On::Right(0.0), 3.6)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                sash(&[13.87, 16.22], 0.46, [0.65, 2.55]).panes([3, 2]).shutters(),
                sash(&[13.87, 16.22], 0.46, [3.7, 5.45]).panes([3, 2]).shutters(),
            ],
        ),
        (
            On::Back(11.5),
            &[
                hole(Kind::Glazed, &[10.15], 0.45, [0.0, 2.1]),
                sash(&[4.35, 7.25, 13.05, 15.95], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.35, 7.25, 10.15, 13.05, 15.95], 0.46, [3.7, 5.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(2.9),
            &[sash(&[4.58, 7.35, 10.12], 0.46, [3.7, 5.45]).panes([3, 2])],
        ),
        (
            On::Right(17.4),
            &[
                sash(&[4.58, 7.35, 10.12], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.58, 7.35, 10.12], 0.46, [3.7, 5.45]).panes([3, 2]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Glazed, &[10.5], 0.48, [0.0, 2.15])]),
        (
            On::Left(1.9),
            &[
                sash(&[1.6], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.6], 0.46, [3.7, 5.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(12.7),
            &[
                sash(&[1.6], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.6], 0.46, [3.7, 5.45]).panes([3, 2]),
            ],
        ),
        (
            On::Front(3.2),
            &[sash(&[0.9], 0.46, [0.65, 2.55]).panes([3, 2]).shutters()],
        ),
        (On::Back(11.5), &[sash(&[1.45], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (
            On::Left(0.0),
            &[sash(&[4.58, 7.35, 10.12], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Front(0.0),
            &[
                sash(&[4.4, 7.4], 0.5, [0.7, 2.3]).panes([3, 2]).shutters(),
                sash(&[4.4, 7.4, 10.5], 0.46, [3.7, 5.2]).panes([3, 2]).shutters(),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [9.6, -1.2, 11.4, 0.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Square(0.07),
            posts: &[[9.9, -0.9], [11.1, -0.9], [9.9, -0.1], [11.1, -0.1]],
            steps: &[([10.5, -1.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.35, 11.5, 10.95, 12.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.15, 12.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.9, 8.4],
            half: [0.5, 0.4],
            top: 10.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.4, 2.5],
            half: [0.5, 0.4],
            top: 10.0,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[10.5, -2.7], [10.5, -3.85]], 1.4)],
        shrubs: &[
            ([8.6, -0.9], 0.8, 1.6, Mat::DarkLeaf),
            ([12.4, -0.9], 0.8, 1.4, Mat::DarkLeaf),
            ([3.2, -0.9], 0.8, 1.4, Mat::DarkLeaf),
            ([5.8, -0.9], 0.7, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-961.5, -89.5, 2.0, 13.2],
            [-963.0, -84.5, 3.0, 12.4],
            [-964.5, -94.0, 4.0, 9.8],
        ],
        lot: &[[-949.4, -101.8], [-966.9, -96.7], [-963.3, -84.0], [-945.3, -90.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
