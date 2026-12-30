//! 201 Spring Street: a house of about 1900 with two storeys under a steep dark roof with many gables, behind a broad lawn.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0058"],
    address: "201 Spring St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Dark roof, the concrete drive, the row of clipped shrubs along Spring Street, the bed with shrubs in the lawn",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-540.5, -183.6));

pub static HOME: Home = Home {
    at: [-532.59, -194.77, -179.4],
    floor: 6.30,
    coat: Coat {
        wall: C(0xd9d4c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x45484c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 3.2, 10.76, 18.35], 7.2, 0.35, Crown::Hip(11.0)),
        Part::new([4.6, 2.9, 9.4, 9.0], 7.22, 0.35, Crown::Deep(10.2)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[sash(&[2.21], 0.46, [0.65, 2.75]), sash(&[1.2], 0.46, [4.35, 6.3])],
        ),
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15]),
                sash(&[5.63, 8.79], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(18.35),
            &[
                hole(Kind::Glazed, &[5.63], 0.45, [0.0, 2.1]),
                sash(&[2.21, 9.05], 0.46, [0.65, 2.75]),
                sash(&[2.21, 5.63, 9.05], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[4.71, 7.75, 10.78, 13.8, 16.84], 0.46, [0.65, 2.75]),
                sash(&[4.71, 7.75, 10.78, 13.8, 16.84], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Right(10.76),
            &[
                sash(&[4.71, 7.75, 10.78, 13.8, 16.84], 0.46, [0.65, 2.75]),
                sash(&[4.71, 7.75, 10.78, 13.8, 16.84], 0.46, [4.35, 6.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.05, 0.1, 10.76, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [2.35, 0.4],
                [5.05, 0.4],
                [5.75, 0.4],
                [7.85, 0.4],
                [10.46, 0.4],
                [2.35, 3.1],
                [10.46, 3.1],
            ],
            rails: &[
                &[[2.55, 0.4], [4.85, 0.4]],
                &[[8.05, 0.4], [10.26, 0.4]],
                &[[2.35, 0.6], [2.35, 2.9]],
                &[[10.46, 0.6], [10.46, 2.9]],
            ],
            steps: &[([6.8, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.83, 18.35, 6.43, 19.45],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.63, 19.45], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.0, 6.0],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-5.2, 2.6], [-0.8, 2.6], [-0.8, 21.0], [-5.2, 21.0]])],
        paths: &[(Mat::Concrete, &[[6.8, -1.4], [6.8, -9.3]], 1.4)],
        trees: &[[-529.5, -194.0, 3.5, 5.9], [-545.5, -177.5, 1.5, 3.8]],
        lot: &[
            [-539.2, -205.6],
            [-548.1, -205.6],
            [-548.6, -194.0],
            [-547.4, -190.9],
            [-547.4, -172.7],
            [-526.6, -172.6],
            [-526.2, -206.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
