//! 991 Magnolia St: a house of about 1880, one storey and a half under a grey roof in cross gables, with two sheds behind it.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0269"],
    address: "991 Magnolia St",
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

crate::home_detail!(Vec2::new(-674.2, 244.3));

pub static HOME: Home = Home {
    at: [-673.65, 259.68, -31.6],
    floor: 19.47,
    coat: Coat {
        wall: C(0xe4dfcf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xa2a4a4),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.0, 2.6, 13.3, 14.0], 3.6, 0.35, Crown::Wide(7.4)),
        Part::new([1.0, 14.0, 8.6, 24.7], 2.9, 0.35, Crown::Deep(4.8)),
        Part::new([8.6, 14.0, 14.7, 22.6], 2.8, 0.35, Crown::Shed(On::Left(0.0), 4.0)),
        Part::new([-2.13, 25.72, 3.38, 31.22], 2.75, 0.35, Crown::Wide(3.6)),
        Part::new([11.99, 29.94, 15.22, 34.44], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15]),
                sash(&[2.54, 5.61, 8.69, 11.76], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                sash(&[4.03, 6.88, 9.72, 12.57], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[8.3], 0.36, [3.95, 5.05]).panes([2, 1]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[4.03, 6.88, 9.72, 12.57], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[8.3], 0.36, [3.95, 5.05]).panes([2, 1]),
            ],
        ),
        (
            On::Back(24.7),
            &[
                hole(Kind::Glazed, &[6.7], 0.45, [0.0, 2.1]),
                sash(&[2.9], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.0),
            &[sash(&[15.78, 19.35, 22.92], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (On::Right(8.6), &[sash(&[23.65], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Front(14.0), &[sash(&[13.95], 0.46, [0.65, 2.45]).panes([2, 1])]),
        (
            On::Back(22.6),
            &[sash(&[10.12, 13.17], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
        (
            On::Right(14.7),
            &[sash(&[15.43, 18.3, 21.17], 0.46, [0.65, 2.45]).panes([2, 1])],
        ),
        (On::Front(25.72), &[hole(Kind::Garage, &[0.62], 1.25, [-2.62, -0.47])]),
        (On::Front(29.94), &[hole(Kind::Garage, &[13.61], 1.25, [-2.62, -0.47])]),
    ],
    porches: &[
        Porch {
            deck: [5.4, -0.2, 9.0, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(4.4),
            post: Post::Square(0.12),
            posts: &[[5.7, 0.1], [8.7, 0.1], [5.7, 2.5], [8.7, 2.5]],
            rails: &[&[[5.7, 0.3], [5.7, 2.3]], &[[8.7, 0.3], [8.7, 2.3]]],
            steps: &[([7.2, -0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.9, 24.7, 7.5, 25.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.7, 25.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.2, -1.7], [7.2, -11.85]], 1.4)],
        coolers: &[[-3.2, 14.8]],
        trees: &[
            [-690.0, 240.0, 3.5, 22.2],
            [-694.5, 231.0, 7.0, 21.1],
            [-685.0, 230.5, 2.5, 20.7],
            [-690.0, 219.5, 2.0, 18.1],
            [-700.5, 222.0, 7.0, 14.8],
            [-680.5, 256.5, 3.0, 12.1],
            [-692.0, 216.0, 4.0, 7.8],
            [-683.0, 251.5, 1.5, 7.4],
        ],
        lot: &[[-685.0, 211.1], [-704.5, 222.1], [-676.3, 266.7], [-656.9, 255.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
