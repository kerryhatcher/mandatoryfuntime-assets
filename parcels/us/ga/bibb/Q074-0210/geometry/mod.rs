//! 384 Spring St: a house of about 1900 under a hipped roof of pale metal, with a porch in front and a round bed in its lawn.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0210"],
    address: "384 Spring St",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-480.2, 105.0));

pub static HOME: Home = Home {
    at: [-492.89, 100.04, 90.0],
    floor: 12.47,
    coat: Coat {
        wall: C(0xe3dfd2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xc6c9ca),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 4.0, 8.3, 21.7], 6.6, 0.35, Crown::Hip(10.2)),
        Part::new([4.0, 3.9, 8.34, 10.0], 6.6, 0.35, Crown::Deep(9.4)).on(6.2),
    ],
    walls: &[
        (
            On::Front(4.0),
            &[
                hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15]),
                sash(&[4.35, 6.98], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Back(21.7),
            &[
                hole(Kind::Glazed, &[4.35], 0.45, [0.0, 2.1]),
                sash(&[1.72, 6.98], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[1.72, 4.35, 6.98], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[5.47, 8.43, 11.38, 14.32, 17.27, 20.22], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[5.47, 8.43, 11.38, 14.32, 17.27, 20.22], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Right(8.3),
            &[
                sash(&[5.47, 8.43, 11.38, 14.32, 17.27, 20.22], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[5.47, 8.43, 11.38, 14.32, 17.27, 20.22], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 1.0, 8.3, 4.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Square(0.12),
            posts: &[
                [0.7, 1.3],
                [1.35, 1.3],
                [3.45, 1.3],
                [5.57, 1.3],
                [8.0, 1.3],
                [0.7, 3.9],
                [8.0, 3.9],
            ],
            rails: &[
                &[[3.65, 1.3], [5.37, 1.3]],
                &[[5.77, 1.3], [7.8, 1.3]],
                &[[0.7, 1.5], [0.7, 3.7]],
                &[[8.0, 1.5], [8.0, 3.7]],
            ],
            steps: &[([2.4, 1.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.55, 21.7, 5.15, 22.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.35, 22.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.4, -0.5], [2.4, -3.9]], 1.4)],
        shrubs: &[([5.6, -2.6], 0.7, 0.7, Mat::DarkLeaf)],
        lot: &[[-463.2, 99.0], [-491.3, 99.1], [-491.4, 109.4], [-463.0, 109.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
