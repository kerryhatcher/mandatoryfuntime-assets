//! 644 College Street: a red brick house of 1890 with two floors under a dark hipped roof and four chimneys. It hides behind a maple, with a porch that has dark screens. A white garage with two doors stands behind.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0297"],
    address: "644 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, dark porch with screens, tall dark door; white garage with a gable, two doors with small lights, shutters",
            known: Known::Seen,
            from: "Photo of the county assessor of 2015",
        },
        Evidence {
            what: "Wall and steps at the sidewalk, drive, maple",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Roof, red chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch across the front, parts at the back",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Windows of the upper floor: the maple hides them",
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
    also: &[Vec2::new(-778.2, 673.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-810.6, 681.7));

pub static HOME: Home = Home {
    at: [-826.43, 679.94, 74.4],
    floor: 38.91,
    coat: Coat {
        wall: C(0x9c4a38),
        boards: None,
        base: C(0x7c3c30),
        trim: C(0xe9e4da),
        shutter: C(0x2a302e),
        roof: C(0x54565a),
        door: C(0x2e2624),
    },
    parts: &[
        Part::new([1.5, 5.4, 11.7, 24.3], 7.4, 0.35, Crown::Hip(9.7)),
        Part::new([3.9, 24.3, 6.5, 26.4], 5.8, 0.35, Crown::Shed(On::Front(0.0), 7.0)),
        Part::new([6.5, 24.3, 11.4, 28.4], 3.8, 0.35, Crown::Shed(On::Front(0.0), 4.9)),
        Part::new([11.7, 9.0, 12.4, 15.2], 7.4, 0.02, Crown::Bare),
        Part::new([5.2, 42.3, 10.4, 51.6], 1.3, 0.3, Crown::Deep(2.6)).ink(C(0xeeeeea)),
        Part::new([2.2, 46.5, 5.2, 52.3], 1.1, 0.2, Crown::Shed(On::Right(0.0), 1.9)).ink(C(0xeeeeea)),
    ],
    walls: &[
        (On::Front(5.4), &[hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(24.3),
            &[
                sash(&[2.6], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.6], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.5),
            &[
                sash(&[6.98, 10.12, 13.28, 16.42, 19.57, 22.73], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.98, 10.12, 13.28, 16.42, 19.57, 22.73], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Right(11.7),
            &[
                sash(&[7.1, 16.72, 19.75, 22.78], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[7.1, 16.72, 19.75, 22.78], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Back(26.4),
            &[
                sash(&[5.2], 0.46, [0.65, 2.5]).panes([1, 1]),
                sash(&[5.2], 0.46, [3.65, 5.35]).panes([1, 1]),
            ],
        ),
        (
            On::Left(3.9),
            &[
                sash(&[25.35], 0.46, [0.65, 2.5]).panes([1, 1]),
                sash(&[25.35], 0.46, [3.65, 5.35]).panes([1, 1]),
            ],
        ),
        (
            On::Back(28.4),
            &[
                hole(Kind::Glazed, &[10.18], 0.45, [0.0, 2.1]),
                sash(&[7.72], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (On::Left(6.5), &[sash(&[27.35], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(11.4), &[sash(&[26.35], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Right(12.4),
            &[
                sash(&[10.55, 13.65], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.55, 13.65], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Front(5.4),
            &[
                sash(&[3.0, 7.6, 9.8], 0.5, [0.3, 2.8]).panes([1, 1]),
                sash(&[3.0, 5.2, 7.8, 10.0], 0.48, [4.7, 6.7]).panes([1, 1]),
            ],
        ),
        (On::Front(42.3), &[hole(Kind::Garage, &[7.9], 1.35, [-1.7, 0.5])]),
        (On::Front(46.5), &[hole(Kind::Garage, &[3.7], 1.2, [-1.7, 0.4])]),
    ],
    porches: &[
        Porch {
            deck: [1.7, 1.6, 11.5, 5.4],
            y: [-0.06, 3.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.24),
            posts: &[
                [2.0, 1.9],
                [3.95, 1.9],
                [6.05, 1.9],
                [8.13, 1.9],
                [11.2, 1.9],
                [2.0, 5.3],
                [11.2, 5.3],
            ],
            steps: &[([5.0, 1.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.38, 28.4, 10.98, 29.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.18, 29.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.6, 8.9],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.8, 18.0],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.8, 16.0],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.9, 19.4],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.0, 0.1], [5.0, -3.3]], 1.6)],
        shrubs: &[([0.0, -1.1], 0.5, 1.6, Mat::DarkLeaf)],
        lot: &[[-775.4, 665.4], [-828.9, 679.8], [-825.8, 690.8], [-772.5, 676.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
