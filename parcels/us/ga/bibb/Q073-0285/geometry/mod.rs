//! 567 Arlington Place: a tall house of 1880 with steep roofs in many gables and a porch that bows out at one corner, now offices.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0285"],
    address: "567 Arlington Pl",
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

crate::home_detail!(Vec2::new(-1074.9, 611.0));

pub static HOME: Home = Home {
    at: [-1059.55, 614.79, -104.0],
    floor: 31.77,
    coat: Coat {
        wall: C(0xdcd8c8),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x6d7074),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.8, 4.6, 14.5, 18.0], 8.0, 0.35, Crown::Hip(13.0)),
        Part::new([1.2, 18.0, 12.2, 25.5], 3.0, 0.35, Crown::Hip(5.5)),
        Part::new([12.2, 18.0, 14.5, 23.8], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([9.4, 4.4, 14.3, 9.0], 8.0, 0.35, Crown::Deep(11.6)),
    ],
    turrets: &[Turret {
        middle: [12.4, 3.2],
        r: 2.9,
        sides: 20,
        from: Some(3.0),
        eaves: 3.35,
        peak: 3.35,
        windows: &[],
    }],
    walls: &[
        (
            On::Front(4.6),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[2.51, 9.36], 0.46, [0.65, 2.75]).head(Head::Cornice),
            ],
        ),
        (
            On::Front(4.4),
            &[sash(&[12.79], 0.46, [0.65, 2.75]).head(Head::Cornice)],
        ),
        (
            On::Back(18.0),
            &[sash(&[2.51, 5.94, 9.36, 12.79], 0.46, [4.5, 6.45]).head(Head::Cornice)],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [0.65, 2.75]).head(Head::Cornice),
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [4.5, 6.45]).head(Head::Cornice),
            ],
        ),
        (
            On::Right(14.5),
            &[
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [0.65, 2.75]).head(Head::Cornice),
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [4.5, 6.45]).head(Head::Cornice),
            ],
        ),
        (
            On::Back(25.5),
            &[
                hole(Kind::Glazed, &[8.07], 0.45, [0.0, 2.1]),
                sash(&[2.58, 5.33, 10.82], 0.46, [0.65, 2.55]).head(Head::Cornice),
            ],
        ),
        (
            On::Left(1.2),
            &[sash(&[19.88, 23.62], 0.46, [0.65, 2.55]).head(Head::Cornice)],
        ),
        (
            On::Right(12.2),
            &[sash(&[24.65], 0.46, [0.65, 2.55]).head(Head::Cornice)],
        ),
        (
            On::Back(23.8),
            &[sash(&[13.35], 0.46, [0.65, 2.75]).head(Head::Cornice)],
        ),
        (
            On::Right(14.5),
            &[sash(&[19.45, 22.35], 0.46, [0.65, 2.75]).head(Head::Cornice)],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.2, 1.6, 14.5, 4.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.16),
            posts: &[
                [1.5, 1.9],
                [4.04, 1.9],
                [5.95, 1.9],
                [8.05, 1.9],
                [9.12, 1.9],
                [11.66, 1.9],
                [14.2, 1.9],
                [1.5, 4.5],
                [14.2, 4.5],
            ],
            rails: &[
                &[[1.7, 1.9], [3.84, 1.9]],
                &[[4.24, 1.9], [5.75, 1.9]],
                &[[8.25, 1.9], [8.92, 1.9]],
                &[[9.32, 1.9], [11.46, 1.9]],
                &[[11.86, 1.9], [14.0, 1.9]],
                &[[1.5, 2.1], [1.5, 4.3]],
                &[[14.2, 2.1], [14.2, 4.3]],
            ],
            steps: &[([7.0, 1.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.27, 25.5, 8.88, 26.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.07, 26.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.5, 15.6],
        half: [0.5, 0.4],
        top: 13.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, 0.1], [7.0, -9.55]], 1.4)],
        trees: &[
            [-1100.5, 617.0, 7.0, 21.0],
            [-1121.0, 614.0, 7.0, 11.8],
            [-1122.0, 621.5, 6.5, 8.6],
            [-1074.5, 622.0, 2.5, 5.0],
        ],
        lot: &[[-1063.1, 597.8], [-1125.8, 614.5], [-1119.9, 636.3], [-1057.2, 619.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
