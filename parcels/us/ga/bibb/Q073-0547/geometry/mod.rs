//! 743 Orange Street: a pale blue wooden house of 1880 with white trim: a front gable, and a low porch on white columns that swings out in the middle and goes round its right side, above wide blue steps between low walls.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0547"],
    address: "743 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue boards, white trim, gable with an ornament, brackets, windows, porch with a curved edge on columns, dark door, blue steps with a rail in the middle and low walls at the sides",
            known: Known::Seen,
            from: "Photo of the county assessor of 2025",
        },
        Evidence {
            what: "Sloping lawn, big oak, walk, drive with a board fence at the right",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Brown roof, dark roof of the porch, white roof at the right, low parts behind, two chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 34 feet, porch of 10 feet with its middle 5 feet farther out, added part of 41 by 32 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1 m south of the outline in the county map",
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

crate::home_detail!(Vec2::new(-702.2, 807.5));

pub static HOME: Home = Home {
    at: [-689.49, 809.89, -110.1],
    floor: 30.40,
    coat: Coat {
        wall: C(0x9fb0c8),
        boards: Some(0.14),
        base: C(0x8b9db8),
        trim: C(0xf4f4f1),
        shutter: C(0x2a302e),
        roof: C(0x6b5a52),
        door: C(0x2a2422),
    },
    parts: &[
        Part::new([0.0, 3.9, 8.0, 9.4], 7.8, 0.35, Crown::Deep(9.8)),
        Part::new([8.0, 3.9, 12.2, 9.4], 7.7, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 9.4, 12.2, 16.2], 7.8, 0.35, Crown::Wide(9.6)),
        Part::new([-0.3, 16.2, 3.4, 25.9], 3.8, 0.35, Crown::Deep(4.7)),
        Part::new([3.4, 16.2, 8.0, 25.9], 3.1, 0.12, Crown::Flat(0.0)),
        Part::new([8.0, 16.2, 12.4, 23.5], 4.0, 0.35, Crown::Deep(5.1)),
        Part::new([8.0, 23.5, 12.4, 25.9], 2.9, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.9),
            &[
                hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15]),
                sash(&[4.0], 0.36, [8.15, 8.9]).panes([1, 1]),
            ],
        ),
        (On::Back(9.4), &[sash(&[4.0], 0.36, [8.15, 8.9]).panes([1, 1])]),
        (
            On::Left(0.0),
            &[
                sash(&[5.27, 8.03], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.27, 8.03], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.2),
            &[sash(&[5.27, 8.03], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Back(16.2),
            &[sash(&[1.52, 4.57, 7.62, 10.67], 0.46, [4.5, 6.45]).panes([1, 1])],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[11.1, 14.5], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[11.1, 14.5], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.2),
            &[
                sash(&[11.1, 14.5], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[11.4, 14.6], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Back(25.9), &[sash(&[1.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(-0.3),
            &[sash(&[17.82, 21.05, 24.28], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(25.9), &[hole(Kind::Glazed, &[5.7], 0.45, [0.0, 2.1])]),
        (
            On::Right(12.4),
            &[sash(&[18.02, 21.68], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(25.9), &[sash(&[10.2], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(12.4), &[sash(&[24.7], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Front(3.9),
            &[
                sash(&[1.6, 3.7, 9.2, 11.0], 0.5, [0.2, 2.9]).panes([1, 1]),
                sash(&[2.6, 5.4], 0.48, [4.9, 7.0]).panes([1, 1]),
                sash(&[10.1], 0.48, [4.9, 7.0]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.9, -0.3, 9.1, 1.3],
            y: [-0.06, 3.7],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[[4.2, 0.0], [5.35, 0.0], [7.45, 0.0], [8.8, 0.0], [4.2, 1.2], [8.8, 1.2]],
            rails: &[
                &[[4.4, 0.0], [5.15, 0.0]],
                &[[7.65, 0.0], [8.6, 0.0]],
                &[[4.2, 0.2], [4.2, 1.0]],
                &[[8.8, 0.2], [8.8, 1.0]],
            ],
            steps: &[([6.4, -0.3], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.2, 1.3, 13.7, 3.9],
            y: [-0.06, 3.7],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [0.1, 1.6],
                [3.93, 1.6],
                [9.17, 1.6],
                [11.28, 1.6],
                [13.4, 1.6],
                [0.1, 3.8],
                [13.4, 3.8],
            ],
            rails: &[
                &[[0.3, 1.6], [3.73, 1.6]],
                &[[9.37, 1.6], [11.08, 1.6]],
                &[[11.48, 1.6], [13.2, 1.6]],
                &[[0.1, 1.8], [0.1, 3.6]],
                &[[13.4, 1.8], [13.4, 3.6]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.2, 3.9, 13.7, 9.8],
            y: [-0.06, 3.7],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[[13.4, 4.2], [13.4, 6.95], [13.4, 9.7], [12.5, 9.5]],
            rails: &[
                &[[13.4, 4.4], [13.4, 6.75]],
                &[[13.4, 7.15], [13.4, 9.5]],
                &[[12.7, 9.5], [13.2, 9.5]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.9, 25.9, 6.5, 27.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.7, 27.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.3, 9.6],
            half: [0.5, 0.4],
            top: 11.3,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.3, 14.8],
            half: [0.5, 0.4],
            top: 11.3,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Concrete,
                &[[14.4, -19.0], [17.0, -19.0], [17.0, 26.0], [14.4, 26.0]],
            ),
            (Mat::Concrete, &[[-1.0, 27.4], [17.0, 27.4], [17.0, 33.0], [-1.0, 33.0]]),
        ],
        paths: &[(Mat::Concrete, &[[6.4, -1.8], [6.4, -17.2]], 1.8)],
        shrubs: &[
            ([3.0, -0.6], 1.0, 1.8, Mat::DarkLeaf),
            ([10.2, -0.6], 1.1, 1.7, Mat::DarkLeaf),
            ([1.4, 0.2], 0.8, 1.1, Mat::DarkLeaf),
        ],
        lot: &[
            [-687.5, 791.7],
            [-708.2, 797.9],
            [-721.2, 801.2],
            [-715.1, 821.2],
            [-683.3, 810.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
