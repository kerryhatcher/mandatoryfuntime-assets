//! 975 Walnut Street: a low house in dark grey-blue boards with two red doors under a deep porch with square white posts, and two sheds behind.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0079"],
    address: "975 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark grey-blue boards, two red doors with panes above, sidelights, window, white square posts and rail, concrete steps with an urn beside them, brick base",
            known: Known::Seen,
            from: "Photo in a county planning packet of 2024",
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

crate::home_detail!(Vec2::new(-650.6, -237.9));

pub static HOME: Home = Home {
    at: [-655.74, -227.55, -0.5],
    floor: 13.66,
    coat: Coat {
        wall: C(0x4a5560),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf4f4f1),
        shutter: C(0x2a302e),
        roof: C(0x7d7f80),
        door: C(0xa3202c),
    },
    parts: &[
        Part::new([0.0, 3.0, 9.81, 20.65], 2.9, 0.35, Crown::Hip(6.0)),
        Part::new([2.42, 22.75, 4.86, 28.06], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([-0.84, 27.8, 2.18, 32.94], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[3.9], 0.48, [0.0, 2.15]),
                sash(&[1.64, 8.18], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(20.65),
            &[
                hole(Kind::Glazed, &[4.91], 0.45, [0.0, 2.1]),
                sash(&[1.64, 8.18], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[4.47, 7.41, 10.35, 13.3, 16.24, 19.18], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(9.81),
            &[sash(&[4.47, 7.41, 10.35, 13.3, 16.24, 19.18], 0.46, [0.65, 2.55])],
        ),
        (
            On::Front(22.75),
            &[hole(Kind::Garage, &[3.64], 0.9700000000000002, [-0.65, 1.5])],
        ),
        (On::Front(27.8), &[hole(Kind::Garage, &[0.67], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.4, 9.81, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [0.3, 0.7],
                [1.35, 0.7],
                [3.45, 0.7],
                [6.44, 0.7],
                [9.51, 0.7],
                [0.3, 2.9],
                [9.51, 2.9],
            ],
            rails: &[
                &[[0.5, 0.7], [1.15, 0.7]],
                &[[3.65, 0.7], [6.24, 0.7]],
                &[[6.64, 0.7], [9.31, 0.7]],
                &[[0.3, 0.9], [0.3, 2.7]],
                &[[9.51, 0.9], [9.51, 2.7]],
            ],
            steps: &[([2.4, 0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.11, 20.65, 5.71, 21.75],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.91, 21.75], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.1, 5.3],
            half: [0.5, 0.4],
            top: 6.9,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.8, 11.7],
            half: [0.5, 0.4],
            top: 6.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.4, -1.1], [2.4, -8.0]], 1.4)],
        trees: &[[-653.5, -262.5, 3.0, 15.1]],
        lot: &[[-647.8, -262.4], [-658.1, -262.6], [-658.1, -226.2], [-647.3, -226.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
