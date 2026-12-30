//! 501 College Street: a big red brick house of 1870 at the corner of Forsyth Street, now offices, with a white porch on tall fluted columns that swells out in a half round before its door, a round bay over it and a gable with an arched window on top.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0239"],
    address: "501 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white trim, round porch with fluted columns and turned rail, bay, gable with its arched window, steps between white cheeks, rail, hedge, letter boxes",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Iron fence, brick walk, magnolia",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "White flat middle of the roof with a hatch, five chimneys, garden path at the back",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 44 feet, 59 feet deep",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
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

crate::home_detail!(Vec2::new(-932.8, 485.8));

pub static HOME: Home = Home {
    at: [-917.06, 488.53, -105.9],
    floor: 34.62,
    coat: Coat {
        wall: C(0xa8452f),
        boards: None,
        base: C(0x9b9a94),
        trim: C(0xf5f3ee),
        shutter: C(0x2a302e),
        roof: C(0x565b61),
        door: C(0x2c2320),
    },
    parts: &[
        Part::new(
            [0.3, 5.0, 13.3, 23.2],
            8.1,
            0.35,
            Crown::Deck([4.8, 9.2, 9.6, 20.6], 11.8),
        ),
        Part::new([1.8, 23.2, 13.3, 28.5], 4.1, 0.35, Crown::Shed(On::Front(0.0), 4.8)),
        Part::new([-0.6, 14.8, 0.3, 19.6], 8.1, 0.02, Crown::Bare),
        Part::new([13.3, 12.6, 14.6, 17.2], 8.1, 0.02, Crown::Bare),
        Part::new([5.3, 4.4, 8.5, 8.6], 9.8, 0.45, Crown::Deep(11.6)).on(7.6),
        Part::new([-0.6, 14.8, 5.0, 19.6], 8.1, 0.4, Crown::Wide(11.0)).on(7.7),
        Part::new([9.6, 12.6, 14.6, 17.2], 8.1, 0.4, Crown::Wide(11.0)).on(7.7),
    ],
    turrets: &[
        Turret {
            middle: [6.9, 2.2],
            r: 2.75,
            sides: 24,
            from: Some(3.55),
            eaves: 4.32,
            peak: 4.3,
            windows: &[],
        },
        Turret {
            middle: [6.9, 5.0],
            r: 1.95,
            sides: 12,
            from: Some(4.32),
            eaves: 8.15,
            peak: 8.1,
            windows: &[(0, [4.95, 6.95]), (1, [4.95, 6.95]), (11, [4.95, 6.95])],
        },
    ],
    walls: &[
        (On::Front(5.0), &[hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15])]),
        (
            On::Back(23.2),
            &[
                sash(&[1.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.3),
            &[
                sash(&[6.6, 9.8, 13.0, 21.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.6, 9.8, 13.0, 21.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[6.85, 10.55, 18.7, 21.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.85, 10.55, 18.7, 21.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(28.5),
            &[
                hole(Kind::Glazed, &[8.99], 0.45, [0.0, 2.1]),
                sash(&[3.24, 6.11, 11.86], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.8),
            &[sash(&[24.52, 27.18], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(13.3),
            &[sash(&[24.52, 27.18], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Left(-0.6),
            &[
                sash(&[16.0, 18.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[16.0, 18.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(12.6),
            &[
                sash(&[13.95], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[13.95], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.2),
            &[
                sash(&[13.95], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[13.95], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(14.6),
            &[
                sash(&[14.9], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[14.9], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                sash(&[2.6, 11.2], 0.62, [0.35, 2.8]).panes([1, 1]),
                sash(&[1.6, 3.9, 9.9, 12.2], 0.5, [4.9, 6.9]).panes([1, 1]),
            ],
        ),
        (
            On::Front(4.4),
            &[
                hole(Kind::Arched(1), &[6.9], 0.38, [8.7, 9.5]),
                sash(&[6.05, 7.75], 0.2, [8.7, 9.6]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.5, -0.2, 9.3, 1.2],
            y: [-0.06, 3.95],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[[4.8, 0.1], [5.85, 0.1], [7.95, 0.1], [9.0, 0.1], [4.8, 1.1], [9.0, 1.1]],
            rails: &[
                &[[5.0, 0.1], [5.65, 0.1]],
                &[[8.15, 0.1], [8.8, 0.1]],
                &[[4.8, 0.3], [4.8, 0.9]],
                &[[9.0, 0.3], [9.0, 0.9]],
            ],
            steps: &[([6.9, -0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 1.2, 13.6, 5.0],
            y: [-0.06, 3.95],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[
                [0.5, 1.5],
                [4.53, 1.5],
                [9.37, 1.5],
                [13.3, 1.5],
                [0.5, 4.9],
                [13.3, 4.9],
            ],
            rails: &[
                &[[0.7, 1.5], [4.33, 1.5]],
                &[[9.57, 1.5], [13.1, 1.5]],
                &[[0.5, 1.7], [0.5, 4.7]],
                &[[13.3, 1.7], [13.3, 4.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.19, 28.5, 9.79, 29.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.99, 29.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 9.4],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.2, 15.0],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.6, 21.0],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.6, 9.0],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.8, 21.6],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[
            (Mat::Concrete, &[[6.9, -1.7], [6.9, -5.52]], 2.4),
            (
                Mat::RedPaver,
                &[[-3.0, 31.0], [2.0, 33.5], [6.0, 37.5], [12.0, 38.5]],
                1.3,
            ),
        ],
        shrubs: &[
            ([0.6, 0.2], 0.7, 1.1, Mat::DarkLeaf),
            ([1.9, 0.2], 0.7, 1.1, Mat::DarkLeaf),
            ([3.2, 0.2], 0.7, 1.1, Mat::DarkLeaf),
            ([10.6, 0.2], 0.7, 1.1, Mat::DarkLeaf),
            ([11.9, 0.2], 0.7, 1.1, Mat::DarkLeaf),
            ([13.2, 0.2], 0.7, 1.1, Mat::DarkLeaf),
        ],
        lot: &[[-916.0, 471.8], [-961.0, 484.3], [-955.9, 500.9], [-911.4, 488.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
