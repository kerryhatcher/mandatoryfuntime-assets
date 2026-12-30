//! 1087 Bond Street: a narrow slate-blue house of 1911 with a flat-topped gabled front, a porch on columns in pairs and grey steps, behind trees.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0186"],
    address: "1087 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Walls, columns, steps, cornice, dormer, walk, trees",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "White porch roof, grey roof",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-921.5, -135.9));

pub static HOME: Home = Home {
    at: [-922.24, -124.81, -16.2],
    floor: 35.28,
    coat: Coat {
        wall: C(0x6d7387),
        boards: Some(0.14),
        base: C(0x6a6d74),
        trim: C(0xb9bcc6),
        shutter: C(0x2a302e),
        roof: C(0x6d7276),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 5.2, 7.2, 20.9], 7.2, 0.35, Crown::Hip(9.6)),
        Part::new([7.2, 8.8, 8.1, 15.7], 7.0, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 20.9, 7.2, 23.7], 2.9, 0.35, Crown::Shed(On::Front(0.0), 3.5)),
        Part::new([2.2, 6.2, 5.0, 9.4], 9.0, 0.25, Crown::Deep(10.2)).on(7.8),
    ],
    walls: &[
        (
            On::Front(5.2),
            &[
                hole(Kind::Glazed, &[2.0], 0.48, [0.0, 2.15]),
                sash(&[5.4], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (On::Back(20.9), &[sash(&[1.8, 5.4], 0.46, [4.35, 6.3]).panes([1, 1])]),
        (
            On::Left(0.0),
            &[
                sash(&[6.77, 9.91, 13.05, 16.19, 19.33], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.77, 9.91, 13.05, 16.19, 19.33], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Right(7.2),
            &[
                sash(&[6.9, 16.92, 19.57], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.9, 16.92, 19.57], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Right(8.1),
            &[
                sash(&[10.53, 13.97], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.53, 13.97], 0.46, [4.25, 6.2]).panes([1, 1]),
            ],
        ),
        (
            On::Back(23.7),
            &[
                hole(Kind::Glazed, &[5.4], 0.45, [0.0, 2.1]),
                sash(&[1.8], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (On::Left(0.0), &[sash(&[22.3], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(7.2), &[sash(&[22.3], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Front(6.2), &[sash(&[3.6], 0.36, [8.2, 9.0])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 7.2, 5.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.3, 0.3],
                [2.15, 0.3],
                [4.25, 0.3],
                [6.9, 0.3],
                [0.3, 2.7],
                [0.3, 5.1],
                [6.9, 2.7],
                [6.9, 5.1],
            ],
            rails: &[
                &[[0.5, 0.3], [1.95, 0.3]],
                &[[4.45, 0.3], [6.7, 0.3]],
                &[[0.3, 0.5], [0.3, 2.5]],
                &[[0.3, 2.9], [0.3, 4.9]],
                &[[6.9, 0.5], [6.9, 2.5]],
                &[[6.9, 2.9], [6.9, 4.9]],
            ],
            steps: &[([3.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.6, 23.7, 6.2, 24.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.4, 24.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.4, 9.0],
        half: [0.5, 0.4],
        top: 10.8,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.2, -1.5], [3.2, -5.65]], 1.4)],
        lot: &[[-923.3, -158.8], [-932.4, -158.8], [-922.4, -123.7], [-913.3, -123.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
