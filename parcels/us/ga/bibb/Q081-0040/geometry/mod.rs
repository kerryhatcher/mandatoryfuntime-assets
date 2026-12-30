//! 916 Park Place: a small house of about 1900 with a brown roof of gables, hidden from the street by trees full of ivy.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0040"],
    address: "916 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Roof, brick walk, beds, hedge, trees",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Sloping lawn, trees with ivy, concrete steps, lamp post",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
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

crate::home_detail!(Vec2::new(-569.9, 986.1));

pub static HOME: Home = Home {
    at: [-577.99, 975.91, 115.1],
    floor: 38.18,
    coat: Coat {
        wall: C(0xdcd5c3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x6e5a4a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 3.0, 11.2, 21.3], 3.6, 0.35, Crown::Hip(7.4)),
        Part::new([2.0, 21.3, 6.9, 23.7], 2.6, 0.35, Crown::Shed(On::Front(0.0), 3.4)),
        Part::new([4.6, 0.6, 9.0, 3.0], 3.6, 0.12, Crown::Flat(0.0)),
        Part::new([4.4, 0.5, 9.2, 9.0], 3.6, 0.4, Crown::Deep(6.2)).on(3.3),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[2.6], 0.48, [0.0, 2.15]),
                sash(&[10.1], 0.46, [0.65, 2.75]).panes([3, 1]),
            ],
        ),
        (On::Back(21.3), &[sash(&[9.0], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (
            On::Left(0.6),
            &[sash(&[4.53, 7.58, 10.62, 13.67, 16.73, 19.78], 0.46, [0.65, 2.75]).panes([3, 1])],
        ),
        (
            On::Right(11.2),
            &[sash(&[4.53, 7.58, 10.62, 13.67, 16.73, 19.78], 0.46, [0.65, 2.75]).panes([3, 1])],
        ),
        (
            On::Back(23.7),
            &[
                hole(Kind::Glazed, &[5.68], 0.45, [0.0, 2.1]),
                sash(&[3.23], 0.42, [0.65, 2.25]).panes([3, 1]),
            ],
        ),
        (On::Left(2.0), &[sash(&[22.5], 0.42, [0.65, 2.25]).panes([3, 1])]),
        (On::Right(6.9), &[sash(&[22.5], 0.42, [0.65, 2.25]).panes([3, 1])]),
        (On::Front(0.6), &[sash(&[6.8], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (On::Left(4.6), &[sash(&[1.8], 0.46, [0.65, 2.75]).panes([3, 1])]),
        (On::Right(9.0), &[sash(&[1.8], 0.46, [0.65, 2.75]).panes([3, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 0.6, 4.6, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.5),
            post: Post::Pier(0.18, 0.5),
            posts: &[[0.9, 0.9], [4.3, 0.9], [0.9, 2.9]],
            rails: &[&[[0.9, 1.1], [0.9, 2.7]]],
            steps: &[([2.6, 0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.88, 23.7, 6.48, 24.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.68, 24.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.3, 9.6],
            half: [0.5, 0.4],
            top: 8.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.5, 16.0],
            half: [0.5, 0.4],
            top: 8.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[2.6, -0.9], [2.6, -6.3]], 1.4)],
        lot: &[[-555.6, 987.1], [-576.8, 977.3], [-581.7, 988.5], [-560.7, 998.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
