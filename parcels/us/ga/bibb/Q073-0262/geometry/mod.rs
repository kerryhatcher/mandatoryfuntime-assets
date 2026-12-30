//! 538 Orange Street: a white wooden house of 1890: a gable with a toothed edge over a bay at its left, and a deep porch with a flat roof on four red brick piers above red steps.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0262"],
    address: "538 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, gable with its toothed edge, bay upstairs, porch with a deep white edge on brick piers, dark door, red steps, tall chimney with pots, hedges",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Low brick wall, bank, long steps with green rails, drive at the right",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Gray roof with cross gables, low roof along the right side",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 36 feet, porch of 12 feet, small parts",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-744.8, 480.9));

pub static HOME: Home = Home {
    at: [-758.71, 475.88, 76.3],
    floor: 36.62,
    coat: Coat {
        wall: C(0xf2f2ee),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xf7f7f3),
        shutter: C(0x2a302e),
        roof: C(0x6c6e70),
        door: C(0x2a2624),
    },
    parts: &[
        Part::new([3.0, 4.3, 13.4, 23.6], 7.8, 0.35, Crown::Hip(11.2)),
        Part::new([1.2, 10.3, 3.0, 15.0], 7.5, 0.35, Crown::Shed(On::Right(0.0), 8.8)),
        Part::new([4.5, 3.6, 8.1, 4.3], 7.8, 0.05, Crown::Bare).on(4.2),
        Part::new([3.9, 3.6, 8.7, 10.5], 7.8, 0.4, Crown::Deep(10.3)).on(7.5),
    ],
    walls: &[
        (On::Front(4.3), &[hole(Kind::Glazed, &[8.9], 0.48, [0.0, 2.15])]),
        (
            On::Back(23.6),
            &[
                hole(Kind::Glazed, &[8.2], 0.45, [0.0, 2.1]),
                sash(&[4.73, 11.67], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.73, 8.2, 11.67], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(3.0),
            &[
                sash(&[5.75, 8.65, 16.35, 19.25, 22.15], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.75, 8.65, 16.35, 19.25, 22.15], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(13.4),
            &[
                sash(&[5.91, 9.12, 12.34, 15.56, 18.78, 21.99], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.91, 9.12, 12.34, 15.56, 18.78, 21.99], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(10.3),
            &[
                sash(&[2.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.1], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(15.0),
            &[
                sash(&[2.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.1], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.2),
            &[
                sash(&[11.48, 13.82], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[11.48, 13.82], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(4.3),
            &[
                sash(&[4.7, 6.6, 11.6], 0.48, [0.4, 2.7]).panes([1, 1]),
                sash(&[10.2, 12.2], 0.46, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (On::Front(3.6), &[sash(&[5.2, 6.3, 7.4], 0.4, [4.9, 7.1]).panes([1, 1])]),
    ],
    porches: &[
        Porch {
            deck: [2.6, 0.4, 13.4, 4.3],
            y: [-0.06, 3.25],
            beam: 0.55,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.3),
            posts: &[
                [2.9, 0.7],
                [6.3, 0.7],
                [7.85, 0.7],
                [9.95, 0.7],
                [13.1, 0.7],
                [2.9, 4.2],
                [13.1, 4.2],
            ],
            steps: &[([8.9, 0.4], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.4, 23.6, 9.0, 24.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.2, 24.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [11.1, 10.0],
        half: [0.5, 0.4],
        top: 13.3,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.9, -1.1], [8.9, -3.5]], 1.4)],
        shrubs: &[
            ([3.2, -0.5], 1.1, 1.5, Mat::DarkLeaf),
            ([4.8, -0.5], 1.1, 1.5, Mat::DarkLeaf),
            ([6.4, -0.5], 1.1, 1.5, Mat::DarkLeaf),
            ([11.2, -0.5], 1.1, 1.5, Mat::DarkLeaf),
            ([12.8, -0.5], 1.1, 1.5, Mat::DarkLeaf),
        ],
        trees: &[[-729.0, 481.5, 2.5, 3.9]],
        lot: &[[-719.2, 468.1], [-763.3, 479.6], [-759.3, 492.3], [-714.5, 480.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
