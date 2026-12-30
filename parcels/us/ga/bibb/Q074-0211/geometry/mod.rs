//! 891 Cherry St: a corner house of two storeys in pale blue boards, with a grey hipped roof, a bay to the side street and a porch in front.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0211"],
    address: "891 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roof, bay, porch roof, walks and flowering trees",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The pale blue is that of the street walls that the game had here before, without a source; windows, door, posts and the back",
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

crate::home_detail!(Vec2::new(-490.6, 124.5));

pub static HOME: Home = Home {
    at: [-496.31, 133.24, -0.2],
    floor: 11.15,
    coat: Coat {
        wall: C(0xb9cbd6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf4f4f0),
        shutter: C(0x2a302e),
        roof: C(0x7d8386),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.6, 2.1, 9.9, 18.6], 6.6, 0.35, Crown::Hip(9.4)),
        Part::new([1.3, 10.3, 2.6, 14.8], 6.0, 0.35, Crown::Hip(7.2)),
    ],
    walls: &[
        (
            On::Front(2.1),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[4.43], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(18.6),
            &[
                hole(Kind::Glazed, &[8.08], 0.45, [0.0, 2.1]),
                sash(&[4.43], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.43, 8.08], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Left(2.6),
            &[
                sash(&[3.43, 6.1, 8.77, 16.65], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.43, 6.1, 8.77, 16.65], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.9),
            &[
                sash(&[3.75, 7.05, 10.35, 13.65, 16.95], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[3.75, 7.05, 10.35, 13.65, 16.95], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Front(10.3),
            &[
                sash(&[1.95], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[1.95], 0.46, [3.75, 5.5]).panes([2, 1]),
            ],
        ),
        (
            On::Back(14.8),
            &[
                sash(&[1.95], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[1.95], 0.46, [3.75, 5.5]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.3),
            &[
                sash(&[12.55], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[12.55], 0.46, [3.75, 5.5]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.4, -0.3, 9.9, 2.1],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [1.7, 0.0],
                [4.33, 0.0],
                [6.55, 0.0],
                [8.65, 0.0],
                [9.6, 0.0],
                [1.7, 2.0],
                [9.6, 2.0],
            ],
            rails: &[
                &[[1.9, 0.0], [4.13, 0.0]],
                &[[4.53, 0.0], [6.35, 0.0]],
                &[[8.85, 0.0], [9.4, 0.0]],
                &[[1.7, 0.2], [1.7, 1.8]],
                &[[9.6, 0.2], [9.6, 1.8]],
            ],
            steps: &[([7.6, -0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.28, 18.6, 8.88, 19.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.08, 19.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [9.3, 8.2],
        half: [0.5, 0.4],
        top: 10.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.8], [7.6, -5.2]], 1.4)],
        lot: &[[-486.3, 109.3], [-494.3, 109.4], [-493.4, 130.4], [-486.2, 130.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
