//! 1013 Walnut Street: a wide low house under a broad dark hip roof.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0210"],
    address: "1013 Walnut St",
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
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-715.1, -239.7));

pub static HOME: Home = Home {
    at: [-721.83, -231.03, -1.1],
    floor: 15.51,
    coat: Coat {
        wall: C(0xdad8ce),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x505357),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.27, 2.6, 13.7, 15.81], 2.9, 0.35, Crown::Hip(6.1))],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[6.9], 0.48, [0.0, 2.15]),
                sash(&[1.95, 5.31, 8.66, 12.02], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(15.81),
            &[
                hole(Kind::Glazed, &[8.66], 0.45, [0.0, 2.1]),
                sash(&[1.95, 5.31, 12.02], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.27), &[sash(&[4.25, 7.55, 10.86, 14.16], 0.46, [0.65, 2.55])]),
        (
            On::Right(13.7),
            &[sash(&[4.25, 7.55, 10.86, 14.16], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.4, 0.2, 10.6, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.4),
            post: Post::Square(0.14),
            posts: &[
                [3.7, 0.5],
                [5.85, 0.5],
                [7.95, 0.5],
                [10.3, 0.5],
                [3.7, 2.5],
                [10.3, 2.5],
            ],
            rails: &[
                &[[3.9, 0.5], [5.65, 0.5]],
                &[[8.15, 0.5], [10.1, 0.5]],
                &[[3.7, 0.7], [3.7, 2.3]],
                &[[10.3, 0.7], [10.3, 2.3]],
            ],
            steps: &[([6.9, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.86, 15.81, 9.46, 16.91],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.66, 16.91], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.9, -1.3], [6.9, -11.45]], 1.4)],
        shrubs: &[([0.0, -2.2], 0.5, 1.39, Mat::DarkLeaf)],
        fences: &[(&[[-0.5, 18.8], [-0.7, 9.6]], 1.6, Fence::Boards)],
        trees: &[[-718.5, -250.5, 4.0, 14.5]],
        lot: &[
            [-711.5, -253.8],
            [-726.5, -254.3],
            [-726.8, -234.9],
            [-726.5, -228.9],
            [-725.7, -228.9],
            [-725.5, -226.0],
            [-711.0, -226.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
