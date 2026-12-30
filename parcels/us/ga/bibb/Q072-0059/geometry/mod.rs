//! 1047 Walnut Street: a low house of 1890 under a dark hip roof, with a rounded bay to the side street.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0059"],
    address: "1047 Walnut St",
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

crate::home_detail!(Vec2::new(-839.4, -235.1));

pub static HOME: Home = Home {
    at: [-846.47, -225.32, 1.0],
    floor: 22.95,
    coat: Coat {
        wall: C(0xd8d3c3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x505357),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.94, 2.6, 12.59, 17.74], 3.2, 0.35, Crown::Hip(6.6)),
        Part::new([2.21, 17.74, 10.48, 20.0], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.1)),
    ],
    turrets: &[Turret {
        middle: [1.3, 10.1],
        r: 1.5,
        sides: 16,
        from: None,
        eaves: 3.2,
        peak: 5.0,
        windows: &[],
    }],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[6.7], 0.48, [0.0, 2.15]),
                sash(&[2.4, 5.31, 8.22, 11.13], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(17.74), &[sash(&[11.46], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.94),
            &[sash(&[4.11, 7.14, 10.17, 13.2, 16.23], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(12.59),
            &[sash(&[4.11, 7.14, 10.17, 13.2, 16.23], 0.46, [0.65, 2.55])],
        ),
        (
            On::Back(20.0),
            &[
                hole(Kind::Glazed, &[6.34], 0.45, [0.0, 2.1]),
                sash(&[3.59, 9.1], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(2.21), &[sash(&[18.87], 0.46, [0.65, 2.55])]),
        (On::Right(10.48), &[sash(&[18.87], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [0.94, 0.1, 12.59, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [1.24, 0.4],
                [4.0, 0.4],
                [5.65, 0.4],
                [7.75, 0.4],
                [9.53, 0.4],
                [12.29, 0.4],
                [1.24, 2.5],
                [12.29, 2.5],
            ],
            rails: &[
                &[[1.44, 0.4], [3.8, 0.4]],
                &[[4.2, 0.4], [5.45, 0.4]],
                &[[7.95, 0.4], [9.33, 0.4]],
                &[[9.73, 0.4], [12.09, 0.4]],
                &[[1.24, 0.6], [1.24, 2.3]],
                &[[12.29, 0.6], [12.29, 2.3]],
            ],
            steps: &[([6.7, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.54, 20.0, 7.14, 21.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.34, 21.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.0, 11.6],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.4, 7.6],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.7, -1.4], [6.7, -5.05]], 1.4)],
        lot: &[[-837.2, -254.2], [-846.9, -253.8], [-847.2, -227.2], [-836.5, -226.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
