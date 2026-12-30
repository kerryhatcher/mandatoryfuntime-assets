//! 1030 Magnolia Street: a red wooden cottage of 1872 with a gray hipped roof, two tall chimneys and a small pointed gable over the middle of its porch. Pale steps lead up through a garden of tall grasses.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0303"],
    address: "1030 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red boards, porch on tan posts, small gable, two brick chimneys, roof over a parking place at the left, walk, two flights of steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2017",
        },
        Evidence {
            what: "Two windows at each side of the middle door, lamps, pale walk",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Hipped roof with a flat top, solar panels, low wing behind, drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch narrower than the house, wing behind, roof over the parking place of 12 by 20 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Red shed in the back yard, 14 by 12 feet: its place is not known, so it is left out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Openings on sides hidden from view",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-688.6, 326.1));

pub static HOME: Home = Home {
    at: [-686.16, 311.15, 148.7],
    floor: 19.28,
    coat: Coat {
        wall: C(0x9c4434),
        boards: Some(0.14),
        base: C(0x833a2e),
        trim: C(0xead9b8),
        shutter: C(0x2a302e),
        roof: C(0x9a9c9f),
        door: C(0x2c2420),
    },
    parts: &[
        Part::new(
            [3.9, 2.8, 15.1, 14.0],
            3.8,
            0.35,
            Crown::Deck([7.4, 7.4, 11.4, 11.6], 7.2),
        ),
        Part::new([7.4, 14.0, 15.1, 22.2], 2.7, 0.35, Crown::Deep(3.8)),
        Part::new([11.3, 22.2, 14.7, 25.3], 2.9, 0.12, Crown::Flat(0.0)),
        Part::new([7.5, 1.4, 11.3, 6.4], 3.9, 0.3, Crown::Deep(5.2)).on(3.7),
    ],
    walls: &[
        (On::Front(2.8), &[hole(Kind::Glazed, &[9.4], 0.48, [0.0, 2.15])]),
        (On::Back(14.0), &[sash(&[5.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(3.9),
            &[sash(&[4.2, 7.0, 9.8, 12.6], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(15.1),
            &[sash(&[4.2, 7.0, 9.8, 12.6], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(22.2), &[sash(&[9.3], 0.46, [0.65, 2.35]).panes([1, 1])]),
        (
            On::Left(7.4),
            &[sash(&[15.37, 18.1, 20.83], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Right(15.1),
            &[sash(&[15.37, 18.1, 20.83], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (On::Back(25.3), &[hole(Kind::Glazed, &[13.0], 0.45, [0.0, 2.1])]),
        (On::Left(11.3), &[sash(&[23.75], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(14.7), &[sash(&[23.75], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Front(2.8),
            &[sash(&[5.7, 7.2, 11.7, 13.2], 0.48, [0.4, 2.6]).panes([1, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.7, 0.2, 14.3, 2.8],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [5.0, 0.5],
                [7.25, 0.5],
                [8.35, 0.5],
                [10.45, 0.5],
                [11.75, 0.5],
                [14.0, 0.5],
                [5.0, 2.7],
                [14.0, 2.7],
            ],
            rails: &[
                &[[5.2, 0.5], [7.05, 0.5]],
                &[[7.45, 0.5], [8.15, 0.5]],
                &[[10.65, 0.5], [11.55, 0.5]],
                &[[11.95, 0.5], [13.8, 0.5]],
                &[[5.0, 0.7], [5.0, 2.5]],
                &[[14.0, 0.7], [14.0, 2.5]],
            ],
            steps: &[([9.4, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.2, 25.3, 13.8, 26.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.0, 26.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 5.4, 3.9, 12.2],
            y: [-1.1, 2.6],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.1),
            posts: &[[0.4, 5.7], [0.4, 8.8], [0.4, 11.9], [3.6, 5.7]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.1, 8.8],
            half: [0.5, 0.4],
            top: 8.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.0, 8.4],
            half: [0.5, 0.4],
            top: 8.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[0.7, -12.5], [3.3, -12.5], [3.3, 5.4], [0.7, 5.4]])],
        paths: &[(Mat::Concrete, &[[9.4, -1.3], [9.4, -10.7]], 2.0)],
        shrubs: &[
            ([5.2, -1.2], 1.3, 1.7, Mat::DarkLeaf),
            ([6.7, -1.8], 1.1, 1.5, Mat::DarkLeaf),
            ([12.2, -1.5], 1.3, 1.8, Mat::DarkLeaf),
            ([13.8, -1.0], 1.1, 1.5, Mat::DarkLeaf),
            ([6.2, -6.0], 1.2, 1.3, Mat::DarkLeaf),
            ([12.6, -6.0], 1.2, 1.4, Mat::DarkLeaf),
        ],
        trees: &[
            [-676.5, 339.0, 6.5, 19.9],
            [-680.5, 344.0, 5.5, 13.0],
            [-685.0, 314.0, 2.5, 9.7],
            [-668.5, 351.0, 3.5, 6.9],
        ],
        lot: &[[-676.8, 358.1], [-661.9, 351.2], [-688.2, 307.2], [-701.6, 315.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
