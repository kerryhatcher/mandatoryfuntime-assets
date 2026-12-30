//! 169 Lamar Street: the John B. Brooks House of 1915, one storey of red-pink boards under a high hipped roof with a small gable, and a porch on slim white columns with brick feet and wide brick steps.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P072-0767"],
    address: "169 Lamar St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Rooms, doors, windows and outside walls",
            known: Known::Measured,
            from: "Measured plan of 5 August 2021 in the county packet of July 2023, sizes only",
        },
        Evidence {
            what: "Heights of the front, gable, porch, side porch",
            known: Known::Seen,
            from: "Elevations in the same packet, sizes only",
        },
        Evidence {
            what: "Pink boards, white trim, small blocks under the porch roof, columns, brick feet, brick foundation with pierced vents, steps with pipe rails, doors with two panels, magnolia",
            known: Known::Seen,
            from: "Photos in the same packet, looked at only",
        },
        Evidence {
            what: "Shown as it was planned in 2023: with the side porch opened again and two homes inside. Whether that was built is not known",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms with their walls, doors and windows",
            known: Known::Seen,
            from: "Measured plans of the house and of the two homes in it, of August 2021, in the county packet of July 2023, sizes only",
        },
        Evidence {
            what: "The furniture, and the homes as they were planned in 2023: whether they were built is not known",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2318.5, 525.4));

pub static HOME: Home = Home {
    at: [-2328.84, 520.66, 83.2],
    floor: 45.03,
    coat: Coat {
        wall: C(0xc4848a),
        boards: Some(0.14),
        base: C(0x8f4636),
        trim: C(0xf1eee6),
        shutter: C(0x2a302e),
        roof: C(0x74797c),
        door: C(0xd9dcd6),
    },
    parts: &[
        Part::new([0.75, 8.0, 11.75, 17.55], 4.0, 0.35, Crown::Hip(8.4)),
        Part::new([3.9, 3.2, 11.75, 8.0], 4.0, 0.12, Crown::Flat(0.0)),
        Part::new([0.75, 17.55, 8.7, 19.3], 3.4, 0.35, Crown::Shed(On::Front(0.0), 4.0)),
        Part::new([4.2, 2.0, 8.9, 9.0], 4.0, 0.3, Crown::Deep(6.2)).on(3.9),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[6.56], 0.48, [0.0, 2.15])]),
        (On::Left(3.9), &[sash(&[4.4, 6.8], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(8.7), &[sash(&[18.43], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(3.2), &[sash(&[4.75, 9.9], 0.45, [0.5, 2.5])]),
        (On::Front(8.0), &[hole(Kind::Glazed, &[2.7], 0.46, [0.0, 2.15])]),
        (On::Left(0.75), &[sash(&[9.6, 11.1, 14.4, 15.9], 0.42, [0.5, 2.5])]),
        (
            On::Right(11.75),
            &[sash(&[4.7, 6.3, 9.7, 11.2, 14.9, 16.2], 0.42, [0.5, 2.5])],
        ),
        (
            On::Back(19.3),
            &[sash(&[1.9], 0.3, [1.4, 2.3]), sash(&[6.3], 0.4, [1.5, 2.3])],
        ),
        (On::Back(17.55), &[sash(&[10.0], 0.42, [0.5, 2.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.75, 0.3, 11.75, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.1),
            post: Post::Raised(0.1, 0.8),
            posts: &[
                [1.05, 0.6],
                [3.65, 0.6],
                [5.51, 0.6],
                [7.61, 0.6],
                [8.85, 0.6],
                [11.45, 0.6],
                [1.05, 3.1],
                [11.45, 3.1],
            ],
            rails: &[
                &[[1.25, 0.6], [3.45, 0.6]],
                &[[3.85, 0.6], [5.31, 0.6]],
                &[[7.81, 0.6], [8.65, 0.6]],
                &[[9.05, 0.6], [11.25, 0.6]],
                &[[1.05, 0.8], [1.05, 2.9]],
                &[[11.45, 0.8], [11.45, 2.9]],
            ],
            steps: &[([6.56, 0.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.75, 3.2, 3.9, 8.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.1),
            post: Post::Raised(0.1, 0.8),
            posts: &[[1.05, 3.5], [1.05, 5.7], [1.05, 7.9]],
            rails: &[&[[1.05, 3.7], [1.05, 5.5]], &[[1.05, 5.9], [1.05, 7.7]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [7.4, 8.3],
            half: [0.5, 0.4],
            top: 8.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.8, 12.6],
            half: [0.5, 0.4],
            top: 8.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.56, -1.2], [6.56, -3.6]], 1.5)],
        trees: &[
            [-2287.5, 528.5, 7.0, 16.3],
            [-2307.5, 528.0, 3.0, 12.5],
            [-2279.5, 513.5, 7.0, 12.1],
            [-2331.0, 524.0, 3.0, 11.1],
            [-2273.5, 516.0, 7.0, 10.4],
            [-2271.0, 523.5, 7.0, 10.2],
            [-2291.0, 515.0, 7.0, 10.2],
            [-2265.5, 526.0, 7.0, 9.8],
            [-2282.0, 520.5, 7.0, 9.4],
        ],
        lot: &[[-2266.7, 510.6], [-2333.0, 518.2], [-2331.1, 534.1], [-2264.5, 526.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lamar_st_169",
    storeys: &[[0.0, 3.35]],
    trim: C(0xf1eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [3.9, 3.2, 7.2, 8.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [5.3, 8.0, 7.2, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [5.3, 12.6, 7.2, 17.55],
        }, // hall
        Section {
            level: 0,
            plan: [7.2, 3.2, 11.75, 8.0],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 8.0, 11.75, 12.6],
        }, // bed
        Section {
            level: 0,
            plan: [7.2, 12.6, 11.75, 13.9],
        }, // store
        Section {
            level: 0,
            plan: [7.2, 13.9, 11.75, 17.55],
        }, // bed
        Section {
            level: 0,
            plan: [5.3, 17.55, 8.7, 19.3],
        }, // bath
        Section {
            level: 0,
            plan: [0.75, 8.0, 5.3, 12.6],
        }, // living
        Section {
            level: 0,
            plan: [0.75, 12.6, 5.3, 17.55],
        }, // bed
        Section {
            level: 0,
            plan: [0.75, 17.55, 3.7, 19.3],
        }, // bath
        Section {
            level: 0,
            plan: [3.7, 17.55, 5.3, 19.3],
        }, // store
    ],
};
