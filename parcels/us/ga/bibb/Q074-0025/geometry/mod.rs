//! 286 College Street: a long house of two storeys from 1910 under a dark hip roof, with a flat-roofed porch across its front.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0025"],
    address: "286 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, windows, doors and porch posts of all sides: no photo was found, so they follow the houses beside it",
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
    also: &[Vec2::new(-978.5, -26.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1006.0, -17.5));

pub static HOME: Home = Home {
    at: [-1020.41, -18.84, 73.4],
    floor: 39.2,
    coat: Coat {
        wall: C(0xbda684),
        boards: Some(0.13),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4f5154),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.2, 4.0, 10.7, 22.3], 7.0, 0.7, Crown::Hip(9.7)),
        Part::new([1.1, 22.3, 8.2, 29.1], 2.9, 0.2, Crown::Shed(On::Front(0.0), 3.6)),
        Part::new([-1.2, 38.3, 11.6, 45.8], 2.0, 0.05, Crown::Wide(3.4)),
    ],
    walls: &[
        (
            On::Front(4.0),
            &[
                hole(Kind::Glazed, &[3.0], 0.5, [0.0, 2.2]),
                hole(Kind::Fixed([3, 1]), &[7.2], 0.95, [0.6, 2.3]),
                sash(&[2.8, 5.4, 8.2], 0.5, [4.3, 6.0]),
            ],
        ),
        (
            On::Right(10.7),
            &[
                sash(&[6.03, 8.9, 11.77, 14.63, 17.5, 20.37], 0.48, [0.6, 2.3]),
                sash(&[6.03, 8.9, 11.77, 14.63, 17.5, 20.37], 0.48, [4.3, 6.0]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[6.03, 8.9, 11.77, 14.63, 17.5, 20.37], 0.48, [0.6, 2.3]),
                sash(&[6.03, 8.9, 11.77, 14.63, 17.5, 20.37], 0.48, [4.3, 6.0]),
            ],
        ),
        (On::Back(22.3), &[sash(&[2.5, 5.5, 8.5], 0.48, [4.3, 6.0])]),
        (
            On::Back(29.1),
            &[
                hole(Kind::Glazed, &[4.6], 0.48, [0.0, 2.1]),
                sash(&[2.4, 6.8], 0.45, [0.8, 2.2]),
            ],
        ),
        (On::Right(8.2), &[sash(&[23.85, 25.75, 27.65], 0.48, [0.8, 2.2])]),
        (On::Left(1.1), &[sash(&[23.85, 25.75, 27.65], 0.48, [0.8, 2.2])]),
        (
            On::Front(38.3),
            &[
                hole(Kind::Garage, &[1.4], 1.3, [-0.9, 1.4]),
                hole(Kind::Garage, &[5.2], 1.3, [-0.9, 1.4]),
                hole(Kind::Garage, &[9.0], 1.3, [-0.9, 1.4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.2, 9.6, 4.0],
            y: [-0.06, 2.85],
            beam: 0.6,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.28),
            posts: &[[0.8, 0.5], [4.6, 0.5], [6.8, 0.5], [9.2, 0.5]],
            rails: &[
                &[[1.0, 0.5], [2.1, 0.5]],
                &[[3.9, 0.5], [4.4, 0.5]],
                &[[4.8, 0.5], [6.6, 0.5]],
                &[[7.0, 0.5], [9.0, 0.5]],
                &[[0.8, 3.9], [0.8, 0.7]],
                &[[9.2, 0.7], [9.2, 3.9]],
            ],
            steps: &[([3.0, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.6, 29.1, 5.8, 30.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.6, 30.4], On::Back(0.0), 1.3, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.0, 7.4],
            half: [0.35, 0.55],
            top: 10.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.4, 17.2],
            half: [0.5, 0.4],
            top: 10.9,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[&[[4.4, -0.9], [9.4, -0.9], [9.4, 0.1], [4.4, 0.1]]],
        paved: &[
            (Mat::Dirt, &[[-1.4, 31.6], [10.6, 31.6], [10.6, 38.0], [-1.4, 38.0]]),
            (Mat::Concrete, &[[-4.0, -5.6], [-1.4, -5.6], [-1.4, 31.6], [-4.0, 31.6]]),
        ],
        paths: &[(Mat::Concrete, &[[3.0, -1.4], [3.0, -5.8]], 1.5)],
        hedges: &[(&[[4.8, -0.4], [9.0, -0.4]], 0.7, 0.7)],
        trees: &[
            [-1027.0, -24.4, 7.0, 18.3],
            [-982.2, -23.9, 2.5, 13.4],
            [-1002.4, -28.5, 1.8, 6.1],
            [-998.75, -29.5, 1.8, 6.4],
        ],
        lot: &[
            [-977.3, -37.1],
            [-1027.5, -22.9],
            [-1023.8, -7.6],
            [-993.6, -17.0],
            [-993.2, -15.5],
            [-972.8, -22.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
