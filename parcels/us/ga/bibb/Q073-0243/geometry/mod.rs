//! 1262 Hardeman Ave: a tall narrow house of about 1880 in pale green boards under a bright metal roof, with two small gables in its front slope and a brick chimney.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0243"],
    address: "1262 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale green boards of the back, metal roof, small gables, chimney, porch roof, walk",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The front with its door, windows and posts",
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

crate::home_detail!(Vec2::new(-1017.7, 519.0));

pub static HOME: Home = Home {
    at: [-1015.40, 506.45, 163.7],
    floor: 31.34,
    coat: Coat {
        wall: C(0xbccdb4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xd2d5d6),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.2, 3.4, 9.8, 19.8], 7.4, 0.35, Crown::Hip(10.6)),
        Part::new([9.8, 3.4, 11.5, 13.2], 7.0, 0.35, Crown::Hip(8.2)),
        Part::new([2.4, 3.36, 5.0, 8.0], 7.4, 0.3, Crown::Deep(9.2)).on(7.0),
        Part::new([6.2, 3.36, 8.8, 8.0], 7.4, 0.3, Crown::Deep(9.2)).on(7.0),
    ],
    walls: &[
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[3.2], 0.48, [0.0, 2.15]),
                sash(&[5.5, 8.37], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(19.8),
            &[
                hole(Kind::Glazed, &[5.5], 0.45, [0.0, 2.1]),
                sash(&[2.63, 8.37], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.63, 5.5, 8.37], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.2),
            &[
                sash(&[5.04, 8.32, 11.6, 14.88, 18.16], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.04, 8.32, 11.6, 14.88, 18.16], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.8),
            &[
                sash(&[14.85, 18.15], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[14.85, 18.15], 0.46, [4.45, 6.4]).panes([2, 1]),
            ],
        ),
        (
            On::Front(3.4),
            &[
                sash(&[10.65], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[10.65], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Back(13.2),
            &[
                sash(&[10.65], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[10.65], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Right(11.5),
            &[
                sash(&[5.03, 8.3, 11.57], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.03, 8.3, 11.57], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.2, 0.1, 9.8, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [1.5, 0.4],
                [2.15, 0.4],
                [4.25, 0.4],
                [6.83, 0.4],
                [9.5, 0.4],
                [1.5, 3.3],
                [9.5, 3.3],
            ],
            rails: &[
                &[[4.45, 0.4], [6.63, 0.4]],
                &[[7.03, 0.4], [9.3, 0.4]],
                &[[1.5, 0.6], [1.5, 3.1]],
                &[[9.5, 0.6], [9.5, 3.1]],
            ],
            steps: &[([3.2, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.7, 19.8, 6.3, 20.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.5, 20.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.8, 8.2],
        half: [0.5, 0.4],
        top: 11.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.2, -1.4], [3.2, -7.3]], 1.4)],
        trees: &[[-1022.0, 505.5, 2.5, 7.8]],
        lot: &[[-1011.5, 498.3], [-1024.9, 501.9], [-1014.6, 539.0], [-1001.5, 535.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
