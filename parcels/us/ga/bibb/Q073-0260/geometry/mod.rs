//! 518 Orange Street: a pale green wooden house of 1880 with white trim and dark green posts: a porch over a porch at its left, and at its right a bay with tall windows under two gables, one before the other.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0260"],
    address: "518 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Green boards, white trim, two porches one over the other with turned posts, bay with panels, two gables with a pointed vent, dark double door, red lattice, red steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2024",
        },
        Evidence {
            what: "Bank, low concrete wall, steps with an iron rail, shrubs, bird bath",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Gray roof with a flat white top, white roof of the porch",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 41 feet, porch of 27 by 10 feet, bay of 8 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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

crate::home_detail!(Vec2::new(-749.4, 459.0));

pub static HOME: Home = Home {
    at: [-761.57, 451.98, 77.3],
    floor: 35.14,
    coat: Coat {
        wall: C(0xa9bba4),
        boards: Some(0.14),
        base: C(0x8c4038),
        trim: C(0xf4f4ef),
        shutter: C(0x2a302e),
        roof: C(0x6e7072),
        door: C(0x24464a),
    },
    parts: &[
        Part::new(
            [2.9, 4.4, 14.4, 17.0],
            7.6,
            0.35,
            Crown::Deck([4.9, 7.0, 11.6, 12.4], 11.1),
        ),
        Part::new([9.7, 2.5, 14.4, 4.4], 7.6, 0.1, Crown::Bare),
        Part::new([9.7, 2.5, 14.4, 8.0], 7.6, 0.45, Crown::Deep(10.6)).on(7.2),
        Part::new([10.6, 1.0, 13.4, 2.5], 7.6, 0.4, Crown::Deep(9.6)),
    ],
    walls: &[
        (On::Front(4.4), &[hole(Kind::Glazed, &[8.5], 0.48, [0.0, 2.15])]),
        (
            On::Back(17.0),
            &[
                hole(Kind::Glazed, &[10.09], 0.45, [0.0, 2.1]),
                sash(&[4.34, 7.21, 12.96], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.34, 7.21, 10.09, 12.96], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Left(2.9),
            &[
                sash(&[5.98, 9.12, 12.28, 15.43], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[5.98, 9.12, 12.28, 15.43], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(14.4),
            &[
                sash(&[5.98, 9.12, 12.28, 15.43], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[5.98, 9.12, 12.28, 15.43], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Front(4.4),
            &[
                sash(&[4.4, 6.4], 0.45, [0.3, 2.6]).panes([2, 2]),
                sash(&[4.4, 6.4], 0.45, [4.5, 6.8]).panes([2, 2]),
                hole(Kind::Glazed, &[8.5], 0.45, [4.1, 6.4]),
            ],
        ),
        (
            On::Front(1.0),
            &[
                sash(&[11.45, 12.55], 0.42, [0.5, 2.8]).panes([2, 2]),
                sash(&[11.45, 12.55], 0.42, [4.6, 6.9]).panes([2, 2]),
                hole(Kind::Louvre, &[12.0], 0.3, [8.4, 9.1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.1, 1.3, 9.7, 4.4],
            y: [-0.06, 3.5],
            beam: 0.4,
            over: 0.12,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[3.4, 1.6], [5.4, 1.6], [7.4, 1.6], [9.4, 1.6], [3.4, 4.3], [9.4, 4.3]],
            rails: &[
                &[[3.6, 1.6], [5.2, 1.6]],
                &[[5.6, 1.6], [7.2, 1.6]],
                &[[3.4, 1.8], [3.4, 4.1]],
                &[[9.4, 1.8], [9.4, 4.1]],
            ],
            steps: &[([8.5, 1.3], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.1, 1.3, 9.7, 4.4],
            y: [4.07, 7.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[3.4, 1.6], [5.4, 1.6], [7.4, 1.6], [9.4, 1.6], [3.4, 4.3], [9.4, 4.3]],
            rails: &[
                &[[3.6, 1.6], [5.2, 1.6]],
                &[[5.6, 1.6], [7.2, 1.6]],
                &[[7.6, 1.6], [9.2, 1.6]],
                &[[3.4, 1.8], [3.4, 4.1]],
                &[[9.4, 1.8], [9.4, 4.1]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.29, 17.0, 10.89, 18.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.09, 18.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.2, 10.0],
            half: [0.5, 0.4],
            top: 12.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.2, 8.4],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.5, -0.2], [8.5, -6.85]], 1.4)],
        shrubs: &[
            ([10.9, -0.1], 0.9, 1.4, Mat::DarkLeaf),
            ([12.0, -0.1], 1.0, 1.6, Mat::DarkLeaf),
            ([13.6, 0.1], 0.9, 1.5, Mat::DarkLeaf),
        ],
        trees: &[[-762.5, 462.5, 2.0, 5.5]],
        lot: &[[-770.4, 456.6], [-766.0, 470.7], [-745.1, 465.5], [-748.2, 451.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
