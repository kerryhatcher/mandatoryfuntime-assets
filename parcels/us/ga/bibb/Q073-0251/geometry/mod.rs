//! 562 College Street: a red brick house of 1905 with a giant white portico: four tall columns that carry a pediment with a half-round vent. An arched white door stands at its left. It looks down from a bank over the street.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0251"],
    address: "562 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, portico with four columns, pediment and its vent, arched door between lights, windows with white shutters and boxes, brick steps, lantern posts, clipped shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor without a date",
        },
        Evidence {
            what: "Long steps up the bank with rails, walk, wall at the sidewalk",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Red metal roof, brick court",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 37 feet, porch 13 feet deep",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "That Curran Ellis drew it: only a walking tour says so",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-844.2, 554.8));

pub static HOME: Home = Home {
    at: [-860.58, 550.75, 74.9],
    floor: 38.48,
    coat: Coat {
        wall: C(0x8f3b30),
        boards: None,
        base: C(0x7d3a30),
        trim: C(0xf4f2ee),
        shutter: C(0xf0eeea),
        roof: C(0xa8383a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.0, 4.0, 14.4, 21.0], 7.8, 0.02, Crown::Bare),
        Part::new([3.0, 21.0, 14.4, 27.0], 6.7, 0.35, Crown::Hip(8.4)),
        Part::new([3.0, 27.0, 14.4, 30.2], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([9.53, 37.43, 16.43, 45.08], 2.3, 0.35, Crown::Wide(4.0)),
        Part::new([2.9, 0.1, 14.5, 21.0], 7.8, 0.45, Crown::Deep(10.1))
            .on(7.3)
            .ink(C(0xf1efea)),
    ],
    walls: &[
        (
            On::Left(3.0),
            &[
                sash(&[5.7, 9.1, 12.5, 15.9, 19.3], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[5.7, 9.1, 12.5, 15.9, 19.3], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(14.4),
            &[
                sash(&[5.7, 9.1, 12.5, 15.9, 19.3], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[5.7, 9.1, 12.5, 15.9, 19.3], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Back(27.0),
            &[sash(&[4.42, 7.28, 10.12, 12.97], 0.46, [4.1, 5.85]).panes([3, 2])],
        ),
        (
            On::Left(3.0),
            &[
                sash(&[22.5, 25.5], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[22.5, 25.5], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Right(14.4),
            &[
                sash(&[22.5, 25.5], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[22.5, 25.5], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Back(30.2),
            &[
                hole(Kind::Glazed, &[10.12], 0.45, [0.0, 2.1]),
                sash(&[4.42, 7.28, 12.97], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (On::Left(3.0), &[sash(&[28.6], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Right(14.4), &[sash(&[28.6], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Front(37.43),
            &[
                hole(Kind::Garage, &[11.25], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[14.71], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(4.0),
            &[
                hole(Kind::Arched(3), &[4.9], 0.75, [0.0, 2.1]),
                sash(&[8.4, 11.9], 0.55, [0.35, 2.4]).panes([3, 3]).shutters(),
                sash(&[4.9, 8.3, 9.9, 12.4], 0.44, [4.6, 6.2]).panes([3, 2]).shutters(),
            ],
        ),
        (On::Front(0.1), &[hole(Kind::Louvre, &[8.7], 0.9, [8.3, 8.9])]),
    ],
    porches: &[
        Porch {
            deck: [3.0, 0.2, 14.4, 4.0],
            y: [-0.06, 6.7],
            beam: 0.6,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Corinthian(0.4),
            posts: &[
                [3.3, 0.5],
                [6.9, 0.5],
                [10.5, 0.5],
                [14.1, 0.5],
                [3.3, 3.9],
                [14.1, 3.9],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.32, 30.2, 10.93, 31.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.12, 31.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.9, -0.9, 5.9, 0.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.9, -0.9], On::Front(0.0), 2.0, Mat::RedBrick)],
            floor: Mat::RedBrick,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.2, 18.2],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.0, 18.2],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.9, -2.9], [4.9, -9.0]], 1.8)],
        shrubs: &[
            ([7.0, -0.85], 0.6, 0.7, Mat::DarkLeaf),
            ([8.2, -0.85], 0.6, 0.7, Mat::DarkLeaf),
            ([9.4, -0.85], 0.6, 0.7, Mat::DarkLeaf),
            ([10.6, -0.85], 0.6, 0.7, Mat::DarkLeaf),
            ([11.8, -0.85], 0.6, 0.7, Mat::DarkLeaf),
            ([13.0, -0.85], 0.6, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [-822.0, 544.5, 3.0, 22.5],
            [-820.5, 547.5, 4.5, 22.9],
            [-824.5, 549.5, 3.5, 22.2],
            [-823.5, 554.0, 3.0, 18.8],
        ],
        lot: &[[-815.3, 538.6], [-861.5, 551.7], [-857.4, 566.1], [-811.3, 553.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
