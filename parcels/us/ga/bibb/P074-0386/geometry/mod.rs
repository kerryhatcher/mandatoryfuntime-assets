//! 1163 Adams St: a house of about 1884 under a tall roof of pale standing metal with a gable to each side, and a wide porch with a gable of its own.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0386"],
    address: "1163 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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
    also: &[Vec2::new(-1324.5, 1370.8), Vec2::new(-1317.1, 1349.7)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1302.2, 1358.0));

pub static HOME: Home = Home {
    at: [-1291.85, 1365.60, -90.6],
    floor: 32.90,
    coat: Coat {
        wall: C(0xe3dfcf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xc9ccce),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.2, 3.0, 14.5, 17.0], 7.2, 0.35, Crown::Hip(11.4)),
        Part::new([1.4, 5.5, 3.2, 11.3], 6.6, 0.35, Crown::Shed(On::Left(0.0), 8.2)),
        Part::new([5.2, 17.0, 9.4, 22.7], 6.4, 0.35, Crown::Deep(8.6)),
        Part::new([1.3, 17.0, 5.2, 22.7], 2.6, 0.35, Crown::Shed(On::Left(0.0), 4.4)),
        Part::new(
            [10.98, 22.64, 19.26, 29.22],
            5.16,
            0.35,
            Crown::Shed(On::Left(0.0), 5.9),
        ),
        Part::new(
            [-7.22, 30.35, -0.81, 36.78],
            2.52,
            0.35,
            Crown::Shed(On::Right(0.0), 3.63),
        ),
        Part::new(
            [-7.4, 29.07, -3.59, 30.35],
            2.49,
            0.35,
            Crown::Shed(On::Right(0.0), 3.14),
        ),
        Part::new([6.0, 2.6, 11.2, 10.0], 7.2, 0.4, Crown::Deep(10.7)).on(3.7),
        Part::new([11.0, 7.4, 14.54, 12.4], 7.2, 0.35, Crown::Wide(10.0)).on(7.0),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[8.6], 0.48, [0.0, 2.15]),
                sash(&[4.61, 7.44, 10.26, 13.09], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(17.0),
            &[
                sash(&[10.67, 13.22], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[10.67, 13.22], 0.46, [4.35, 6.3]).panes([2, 1]),
            ],
        ),
        (
            On::Left(3.2),
            &[
                sash(&[4.2, 12.65, 15.55], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.2, 12.65, 15.55], 0.46, [4.35, 6.3]).panes([2, 1]),
            ],
        ),
        (
            On::Right(14.5),
            &[
                sash(&[4.4, 7.2, 10.0, 12.8, 15.6], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.2, 15.8], 0.46, [4.35, 6.3]).panes([2, 1]),
            ],
        ),
        (
            On::Front(5.5),
            &[
                sash(&[2.3], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.3], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Back(11.3),
            &[
                sash(&[2.3], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.3], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.4),
            &[
                sash(&[6.95, 9.85], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[6.95, 9.85], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Back(22.7),
            &[
                hole(Kind::Glazed, &[7.3], 0.45, [0.0, 2.1]),
                sash(&[7.3], 0.46, [3.95, 5.7]).panes([2, 1]),
                sash(&[7.3], 0.36, [6.75, 7.61]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.4),
            &[
                sash(&[18.43, 21.27], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[18.43, 21.27], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (On::Front(17.0), &[sash(&[2.2], 0.42, [0.65, 2.25]).panes([2, 1])]),
        (On::Back(22.7), &[sash(&[3.25], 0.42, [0.65, 2.25]).panes([2, 1])]),
        (
            On::Left(1.3),
            &[sash(&[18.43, 21.27], 0.42, [0.65, 2.25]).panes([2, 1])],
        ),
        (
            On::Front(22.64),
            &[
                hole(Kind::Garage, &[13.05], 1.25, [-1.62, 0.53]),
                hole(Kind::Garage, &[17.19], 1.25, [-1.62, 0.53]),
            ],
        ),
        (On::Front(30.35), &[hole(Kind::Garage, &[-4.01], 1.25, [-1.62, 0.53])]),
        (On::Front(29.07), &[hole(Kind::Garage, &[-5.5], 1.25, [-1.62, 0.53])]),
        (On::Front(2.6), &[sash(&[7.4, 9.8], 0.45, [4.3, 6.3])]),
    ],
    porches: &[
        Porch {
            deck: [3.2, 0.0, 14.5, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.11),
            posts: &[
                [3.5, 0.3],
                [6.18, 0.3],
                [7.55, 0.3],
                [9.65, 0.3],
                [11.52, 0.3],
                [14.2, 0.3],
                [3.5, 2.9],
                [14.2, 2.9],
            ],
            rails: &[
                &[[3.7, 0.3], [5.98, 0.3]],
                &[[6.38, 0.3], [7.35, 0.3]],
                &[[9.85, 0.3], [11.32, 0.3]],
                &[[11.72, 0.3], [14.0, 0.3]],
                &[[3.5, 0.5], [3.5, 2.7]],
                &[[14.2, 0.5], [14.2, 2.7]],
            ],
            steps: &[([8.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.5, 5.5, 17.0, 14.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.11),
            posts: &[
                [14.8, 5.8],
                [16.7, 5.8],
                [16.7, 8.73],
                [16.7, 11.67],
                [16.7, 14.6],
                [14.8, 14.4],
            ],
            rails: &[
                &[[15.0, 5.8], [16.5, 5.8]],
                &[[16.7, 6.0], [16.7, 8.53]],
                &[[16.7, 8.93], [16.7, 11.47]],
                &[[16.7, 11.87], [16.7, 14.4]],
                &[[15.0, 14.4], [16.5, 14.4]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.5, 22.7, 8.1, 23.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.3, 23.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [11.36, 15.23],
        half: [0.5, 0.4],
        top: 11.71,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.6, -1.5], [8.6, -22.65]], 1.4)],
        shrubs: &[
            ([5.4, -1.0], 0.9, 1.8, Mat::DarkLeaf),
            ([11.4, -1.0], 0.9, 1.8, Mat::DarkLeaf),
            ([3.6, -0.8], 0.5, 0.8, Mat::DarkLeaf),
            ([13.6, -0.8], 0.5, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-1297.5, 1346.5, 3.0, 19.5],
            [-1326.0, 1347.5, 7.0, 17.7],
            [-1287.5, 1350.0, 4.0, 17.5],
            [-1295.0, 1370.0, 4.0, 17.4],
            [-1317.5, 1357.5, 3.0, 15.6],
            [-1329.0, 1358.0, 7.0, 14.0],
            [-1313.0, 1354.5, 1.5, 10.8],
        ],
        lot: &[
            [-1277.9, 1343.8],
            [-1330.1, 1343.1],
            [-1329.1, 1373.9],
            [-1277.7, 1373.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
