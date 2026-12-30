//! 196 College Street: a large house of about 1890 under steep dark roofs, with a porch across its front and low wings behind.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0161"],
    address: "196 College St",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1047.0, -156.0));

pub static HOME: Home = Home {
    at: [-1061.19, -157.81, 74.6],
    floor: 31.8,
    coat: Coat {
        wall: C(0xdfe0da),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4d5054),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 3.0, 13.0, 12.5], 7.9, 0.4, Crown::Hip(11.6)),
        Part::new([4.8, 2.2, 8.4, 6.0], 7.9, 0.3, Crown::Deep(10.4)),
        Part::new([0.4, 12.5, 8.8, 19.8], 7.5, 0.3, Crown::Hip(9.6)),
        Part::new([8.8, 13.8, 12.8, 19.8], 5.1, 0.2, Crown::Flat(0.0)),
        Part::new([1.7, 19.8, 12.8, 27.2], 3.4, 0.3, Crown::Wide(4.9)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                sash(&[2.6, 10.8], 0.48, [0.5, 2.6]),
                sash(&[2.6, 10.8], 0.48, [4.6, 6.5]),
            ],
        ),
        (
            On::Front(2.2),
            &[
                hole(Kind::Entrance, &[6.6], 0.48, [0.0, 2.3]),
                sash(&[5.9, 7.3], 0.42, [4.6, 6.5]),
                hole(Kind::Fixed([2, 2]), &[6.6], 0.35, [8.4, 9.2]),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[5.03, 7.9, 10.77], 0.48, [0.6, 2.6]),
                sash(&[5.03, 7.9, 10.77], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[5.03, 7.9, 10.77], 0.48, [0.6, 2.6]),
                sash(&[5.03, 7.9, 10.77], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[14.6, 17.8], 0.48, [0.6, 2.6]),
                sash(&[14.6, 17.8], 0.48, [4.5, 6.4]),
            ],
        ),
        (On::Right(12.8), &[sash(&[15.9, 18.9, 21.9, 24.9], 0.48, [0.6, 2.4])]),
        (On::Left(1.7), &[sash(&[22.0, 25.2], 0.48, [0.6, 2.4])]),
        (On::Back(27.2), &[sash(&[3.45, 5.95, 8.45, 10.95], 0.48, [0.7, 2.4])]),
        (On::Back(19.8), &[sash(&[2.27, 4.8, 7.33], 0.42, [5.4, 6.9])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.2, 12.8, 2.2],
            y: [-0.06, 3.0],
            beam: 0.45,
            over: 0.3,
            roof: Crown::Shed(On::Back(0.0), 4.35),
            post: Post::Turned(0.09),
            posts: &[[0.8, 0.5], [3.4, 0.5], [5.2, 0.5], [8.0, 0.5], [9.8, 0.5], [12.4, 0.5]],
            rails: &[
                &[[1.0, 0.5], [3.2, 0.5]],
                &[[3.6, 0.5], [5.0, 0.5]],
                &[[8.2, 0.5], [9.6, 0.5]],
                &[[10.0, 0.5], [12.2, 0.5]],
                &[[0.8, 2.1], [0.8, 0.7]],
                &[[12.4, 0.7], [12.4, 2.1]],
            ],
            steps: &[([6.6, 0.2], On::Front(0.0), 2.0, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.4, 2.2, 4.8, 3.0],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.4, 2.2, 12.8, 3.0],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.2, 8.6],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.8, 8.8],
            half: [0.4, 0.5],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.4, 13.0],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.6, 4.6],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[
            &[[0.6, -0.9], [5.4, -0.9], [5.4, 0.1], [0.6, 0.1]],
            &[[7.8, -0.9], [12.6, -0.9], [12.6, 0.1], [7.8, 0.1]],
        ],
        paths: &[(Mat::Concrete, &[[6.6, -0.9], [6.6, -6.0]], 1.7)],
        hedges: &[
            (&[[0.9, -0.4], [5.1, -0.4]], 0.7, 0.7),
            (&[[8.1, -0.4], [12.3, -0.4]], 0.7, 0.7),
        ],
        coolers: &[[14.1, 18.6]],
        trees: &[[-1059.4, -143.6, 2.0, 5.0], [-1040.8, -164.4, 1.6, 3.6]],
        lot: &[
            [-1017.7, -170.9],
            [-1063.2, -156.9],
            [-1058.9, -142.3],
            [-1013.5, -156.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
