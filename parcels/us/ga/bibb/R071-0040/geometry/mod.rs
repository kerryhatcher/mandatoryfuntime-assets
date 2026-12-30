//! 763 Boulevard: a pale pink bungalow of 1916 with two gables one before the other and a deep porch on tapered white columns over brick piers, high above the street on a bank of lawn.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R071-0040"],
    address: "763 Boulevard",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, gables with brackets, three small windows of diamond panes, porch, columns, piers, white rail, fan, dark door with a pane over it, windows, white steps between piers, long steps up the bank with low side walls, shrubs, flagpole, drive",
            known: Known::Seen,
            from: "Street picture of March 2022, looked at only",
        },
        Evidence {
            what: "Heights: under trees, but the lidar saw both slopes of the roof, 2.5 m west of the county outline",
            known: Known::Measured,
            from: "Lidar of 2019-20",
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
    also: &[Vec2::new(-612.9, -1570.3), Vec2::new(-612.8, -1581.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-605.9, -1549.5));

pub static HOME: Home = Home {
    at: [-615.90, -1541.54, 10.7],
    floor: 18.19,
    coat: Coat {
        wall: C(0xe6c3bb),
        boards: Some(0.14),
        base: C(0x9a4c3a),
        trim: C(0xf7f5f1),
        shutter: C(0x2a302e),
        roof: C(0x6b6a68),
        door: C(0x4a2f22),
    },
    parts: &[
        Part::new([2.4, 1.0, 14.4, 20.2], 3.0, 0.35, Crown::Deep(7.8)),
        Part::new([-6.2, 25.71, 0.58, 32.12], 2.7, 0.12, Crown::Flat(0.0)),
        Part::new(
            [-7.43, 36.81, -1.28, 42.22],
            3.40,
            0.35,
            Crown::Shed(On::Right(0.0), 4.62),
        ),
        Part::new([17.06, 23.72, 20.31, 26.97], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([20.31, 24.97, 21.56, 27.47], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([18.67, 26.97, 20.31, 28.47], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.0),
            &[
                hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15]),
                sash(&[8.4], 0.36, [3.35, 4.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(20.2),
            &[
                hole(Kind::Glazed, &[9.9], 0.45, [0.0, 2.1]),
                sash(&[3.9, 6.9, 12.9], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[8.4], 0.36, [3.35, 4.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.4),
            &[sash(&[2.6, 5.8, 9.0, 12.2, 15.4, 18.6], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Right(14.4),
            &[sash(&[2.6, 5.8, 9.0, 12.2, 15.4, 18.6], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Front(25.71),
            &[
                hole(Kind::Garage, &[-4.5], 1.25, [-1.29, 0.86]),
                hole(Kind::Garage, &[-1.12], 1.25, [-1.29, 0.86]),
            ],
        ),
        (On::Front(36.81), &[hole(Kind::Garage, &[-4.36], 1.25, [-1.29, 0.86])]),
        (On::Front(23.72), &[hole(Kind::Garage, &[18.68], 1.25, [-1.29, 0.86])]),
        (On::Front(26.97), &[hole(Kind::Door, &[19.49], 0.42, [-1.29, 0.66])]),
        (
            On::Front(1.0),
            &[
                sash(&[6.0], 0.5, [0.5, 2.4]).panes([4, 4]),
                sash(&[10.0, 10.9, 11.8], 0.38, [0.5, 2.4]).panes([1, 1]),
                sash(&[7.6, 8.5, 9.4], 0.3, [6.2, 6.8]).panes([3, 3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.6, -2.0, 12.6, 1.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(6.2),
            post: Post::Pier(0.24, 0.9),
            posts: &[
                [4.9, -1.7],
                [7.15, -1.7],
                [9.25, -1.7],
                [9.83, -1.7],
                [12.3, -1.7],
                [4.9, 0.9],
                [12.3, 0.9],
            ],
            rails: &[
                &[[5.1, -1.7], [6.95, -1.7]],
                &[[10.03, -1.7], [12.1, -1.7]],
                &[[4.9, -1.5], [4.9, 0.7]],
                &[[12.3, -1.5], [12.3, 0.7]],
            ],
            steps: &[([8.2, -2.0], On::Front(0.0), 1.8, Mat::Trim)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.1, 20.2, 10.7, 21.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.9, 21.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [12.6, 9.0],
        half: [0.5, 0.4],
        top: 8.8,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.2, -3.4], [8.2, -16.0]], 1.6)],
        shrubs: &[
            ([3.4, -0.6], 0.8, 1.1, Mat::DarkLeaf),
            ([4.0, -2.6], 0.8, 1.1, Mat::DarkLeaf),
            ([13.2, -2.6], 0.8, 1.1, Mat::DarkLeaf),
            ([14.0, -0.6], 0.8, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-582.5, -1544.5, 7.0, 28.4],
            [-599.5, -1536.5, 7.0, 27.0],
            [-619.0, -1535.0, 7.0, 23.5],
            [-592.5, -1551.5, 7.0, 23.0],
            [-591.0, -1559.5, 3.0, 22.8],
            [-616.5, -1550.0, 2.5, 22.5],
            [-614.5, -1565.5, 2.0, 18.9],
            [-616.5, -1563.0, 2.5, 18.1],
            [-610.0, -1564.0, 2.0, 18.9],
            [-605.5, -1563.0, 2.0, 17.6],
            [-580.0, -1557.0, 7.0, 8.5],
        ],
        lot: &[
            [-614.3, -1592.7],
            [-615.0, -1592.8],
            [-617.6, -1556.1],
            [-619.7, -1529.5],
            [-612.8, -1528.5],
            [-604.7, -1527.0],
            [-596.8, -1525.1],
            [-586.7, -1522.2],
            [-576.9, -1552.8],
            [-573.3, -1561.4],
            [-586.0, -1553.6],
            [-605.9, -1581.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
