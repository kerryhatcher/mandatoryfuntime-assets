//! 967 Magnolia St: a tall house of about 1890 with a long hipped roof, a wing to its side and low parts behind, parted into four flats.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0272"],
    address: "967 Magnolia St",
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

crate::home_detail!(Vec2::new(-634.8, 222.5));

pub static HOME: Home = Home {
    at: [-637.22, 237.43, -32.2],
    floor: 17.77,
    coat: Coat {
        wall: C(0xe5e0d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7c7f83),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([4.1, 2.7, 15.9, 15.4], 6.9, 0.35, Crown::Hip(10.6)),
        Part::new([0.0, 10.3, 4.1, 15.0], 6.2, 0.35, Crown::Hip(7.6)),
        Part::new([4.1, 15.4, 15.9, 21.2], 3.2, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
    ],
    walls: &[
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[9.8], 0.48, [0.0, 2.15]),
                sash(&[5.57, 8.53, 11.47, 14.43], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(4.1),
            &[
                sash(&[4.55, 8.25], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.55, 8.25], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Right(15.9),
            &[
                sash(&[4.29, 7.46, 10.64, 13.81], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.29, 7.46, 10.64, 13.81], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Front(10.3),
            &[
                sash(&[2.05], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.05], 0.46, [3.85, 5.6]).panes([2, 1]),
            ],
        ),
        (
            On::Back(15.0),
            &[
                sash(&[2.05], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.05], 0.46, [3.85, 5.6]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[11.48, 13.82], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[11.48, 13.82], 0.46, [3.85, 5.6]).panes([2, 1]),
            ],
        ),
        (
            On::Back(21.2),
            &[
                hole(Kind::Glazed, &[11.47], 0.45, [0.0, 2.1]),
                sash(&[5.57, 8.53, 14.43], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Left(4.1),
            &[sash(&[16.85, 19.75], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (
            On::Right(15.9),
            &[sash(&[16.85, 19.75], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [4.1, 0.0, 15.9, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[
                [4.4, 0.3],
                [7.2, 0.3],
                [8.75, 0.3],
                [10.85, 0.3],
                [12.8, 0.3],
                [15.6, 0.3],
                [4.4, 2.6],
                [15.6, 2.6],
            ],
            rails: &[
                &[[4.6, 0.3], [7.0, 0.3]],
                &[[7.4, 0.3], [8.55, 0.3]],
                &[[11.05, 0.3], [12.6, 0.3]],
                &[[13.0, 0.3], [15.4, 0.3]],
                &[[4.4, 0.5], [4.4, 2.4]],
                &[[15.6, 0.5], [15.6, 2.4]],
            ],
            steps: &[([9.8, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.67, 21.2, 12.28, 22.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.47, 22.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[9.8, -1.5], [9.8, -11.65]], 1.4)],
        shrubs: &[([13.2, -2.2], 0.5, 1.6, Mat::DarkLeaf)],
        trees: &[
            [-648.0, 220.5, 3.0, 25.3],
            [-650.5, 215.0, 5.5, 25.6],
            [-645.0, 211.0, 2.0, 22.2],
            [-640.5, 212.0, 2.0, 21.4],
            [-643.0, 194.0, 7.0, 18.1],
            [-633.0, 205.5, 6.0, 17.6],
            [-622.5, 226.0, 5.1, 11.0],
            [-659.0, 198.5, 3.0, 8.3],
            [-630.0, 238.0, 3.0, 6.2],
            [-640.5, 229.0, 2.0, 3.4],
        ],
        lot: &[
            [-643.3, 186.5],
            [-663.9, 199.3],
            [-636.4, 242.7],
            [-614.8, 229.7],
            [-630.2, 205.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
