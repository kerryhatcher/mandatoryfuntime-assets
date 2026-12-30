//! 982 Magnolia St: a tall narrow white house of about 1890 with a steep roof and a porch that swings out round a bay with many sides. It is let as flats.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0299"],
    address: "982 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, windows, porch with its bay",
            known: Known::Seen,
            from: "Edges of photos of the houses beside it, of the tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "The door and the back",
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

crate::home_detail!(Vec2::new(-628.3, 290.3));

pub static HOME: Home = Home {
    at: [-631.11, 276.01, 148.7],
    floor: 17.34,
    coat: Coat {
        wall: C(0xf0f0ec),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf7f6f2),
        shutter: C(0x2a302e),
        roof: C(0x73767a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.2, 5.0, 9.2, 24.3], 7.0, 0.35, Crown::Hip(10.3)),
        Part::new([4.6, 4.96, 9.0, 10.0], 7.0, 0.35, Crown::Deep(9.8)).on(6.6),
    ],
    walls: &[
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15]),
                sash(&[5.2, 7.87], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(24.3),
            &[
                hole(Kind::Glazed, &[5.2], 0.45, [0.0, 2.1]),
                sash(&[2.53, 7.87], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.53, 5.2, 7.87], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.2),
            &[
                sash(&[6.61, 9.82, 13.04, 16.26, 19.48, 22.69], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[6.61, 9.82, 13.04, 16.26, 19.48, 22.69], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.2),
            &[
                sash(&[6.61, 9.82, 13.04, 16.26, 19.48, 22.69], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[6.61, 9.82, 13.04, 16.26, 19.48, 22.69], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.2, 2.2, 9.2, 5.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[1.5, 2.5], [4.05, 2.5], [6.43, 2.5], [8.9, 2.5], [1.5, 4.9], [8.9, 4.9]],
            rails: &[
                &[[4.25, 2.5], [6.23, 2.5]],
                &[[6.63, 2.5], [8.7, 2.5]],
                &[[1.5, 2.7], [1.5, 4.7]],
                &[[8.9, 2.7], [8.9, 4.7]],
            ],
            steps: &[([3.0, 2.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.4, 24.3, 6.0, 25.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.2, 25.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.8, 17.4],
        half: [0.5, 0.4],
        top: 11.4,
        ink: C(0xa8553f),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.0, 0.7], [3.0, -9.45]], 1.4)],
        trees: &[
            [-609.0, 320.0, 7.0, 21.6],
            [-625.0, 307.0, 3.0, 17.3],
            [-620.0, 305.0, 7.0, 17.6],
            [-615.5, 309.0, 7.0, 15.7],
        ],
        lot: &[[-613.2, 327.3], [-603.0, 322.1], [-634.9, 273.8], [-644.6, 279.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
