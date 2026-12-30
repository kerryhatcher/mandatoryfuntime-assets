//! 294 College Street: a bungalow of dark red brick from about 1911, with timbers in its two front gables.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0026"],
    address: "294 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimney of all parts, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: brick, timbered gables, porch on brick piers, arched door, window with shutters, chimney, hedges and steps",
            known: Known::Seen,
            from: "Photo of 2019, University of North Florida, and photos of 2026 in a packet of the planning commission",
        },
        Evidence {
            what: "Windows and doors of the sides and the back",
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

crate::home_detail!(Vec2::new(-1004.0, -5.0));

pub static HOME: Home = Home {
    at: [-1016.88, -5.90, 73.5],
    floor: 39.6,
    coat: Coat {
        wall: C(0x7b3d30),
        boards: None,
        base: C(0x6c372c),
        trim: C(0x7d6650),
        shutter: C(0x4b5a66),
        roof: C(0x4b4a4a),
        door: C(0x2a2320),
    },
    parts: &[
        Part::new([0.4, 3.9, 9.3, 13.2], 3.5, 0.45, Crown::Deep(7.3)),
        // The upper rooms behind.
        Part::new([1.7, 13.2, 9.5, 22.8], 6.2, 0.35, Crown::Deep(7.35)),
        Part::new([0.2, 13.2, 1.7, 22.8], 3.3, 0.15, Crown::Shed(On::Right(0.0), 4.2)),
        // The open car port at the back.
        Part::new([6.6, 43.8, 9.0, 44.2], 2.2, 0.1, Crown::Bare),
    ],
    walls: &[
        (
            On::Front(3.9),
            &[
                hole(Kind::Arched(2), &[3.1], 0.85, [0.0, 2.05]).head(Head::Keyed),
                hole(Kind::Fixed([4, 3]), &[7.6], 0.55, [0.45, 2.45]).shutters(),
                hole(Kind::Fixed([4, 1]), &[4.3, 5.4], 0.42, [5.15, 5.5]),
            ],
        ),
        (On::Right(9.3), &[sash(&[5.8, 9.8, 12.0], 0.48, [0.6, 2.3])]),
        (
            On::Right(9.5),
            &[
                sash(&[15.0, 18.0, 21.0], 0.48, [0.6, 2.3]),
                sash(&[15.0, 18.0, 21.0], 0.45, [3.9, 5.5]),
            ],
        ),
        (On::Left(0.4), &[sash(&[6.4, 9.2, 12.0], 0.48, [0.6, 2.3])]),
        (On::Left(0.2), &[sash(&[15.4, 18.4, 21.0], 0.45, [0.7, 2.2])]),
        (On::Left(1.7), &[sash(&[15.4, 18.4, 21.0], 0.4, [4.6, 5.8])]),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[4.4], 0.45, [0.0, 2.1]),
                sash(&[6.4, 8.2], 0.48, [0.7, 2.2]),
                sash(&[3.6, 5.6, 7.6], 0.45, [3.9, 5.5]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.3, 5.9, 3.9],
            y: [-0.06, 2.45],
            beam: 0.45,
            over: 0.45,
            roof: Crown::Deep(5.9),
            post: Post::Brick(0.32),
            posts: &[[0.75, 0.65], [5.55, 0.65]],
            rails: &[&[[1.1, 0.6], [2.0, 0.6]], &[[4.2, 0.6], [5.2, 0.6]]],
            steps: &[([3.1, 0.3], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.4, 22.8, 7.4, 25.6],
            y: [-0.06, 2.4],
            roof: Crown::Bare,
            rails: &[
                &[[2.5, 22.9], [2.5, 25.5], [4.4, 25.5]],
                &[[5.8, 25.5], [7.3, 25.5], [7.3, 22.9]],
            ],
            steps: &[([5.1, 25.6], On::Back(0.0), 1.2, Mat::Pine)],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.6, 38.8, 9.0, 43.8],
            y: [-0.5, 2.0],
            beam: 0.2,
            over: 0.15,
            roof: Crown::Deep(3.0),
            post: Post::Square(0.08),
            posts: &[[6.8, 39.0], [8.8, 39.0]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.6, 7.7],
            half: [0.35, 0.55],
            top: 8.6,
            ink: C(0x7b3d30),
        },
        Stack {
            at: [5.4, 13.0],
            half: [0.5, 0.35],
            top: 8.2,
            ink: C(0x7b3d30),
        },
    ],
    lumps: &[
        ([2.0, 0.35, 2.35, 0.95], 0.0, 0.95, C(0x7b3d30)),
        ([3.85, 0.35, 4.2, 0.95], 0.0, 0.95, C(0x7b3d30)),
    ],
    timber: &[
        Timber {
            on: On::Front(0.3),
            middle: 3.15,
            half: 2.75,
            y: [3.15, 5.7],
            inks: [C(0xe9e4d6), C(0x6a5646)],
        },
        Timber {
            on: On::Front(3.9),
            middle: 4.85,
            half: 1.6,
            y: [5.6, 7.0],
            inks: [C(0xe9e4d6), C(0x6a5646)],
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-2.6, -8.0], [-0.4, -8.0], [-0.4, 2.0], [-2.6, 2.0]])],
        paths: &[(Mat::Stone, &[[3.1, -1.6], [3.1, -7.0]], 1.5)],
        hedges: &[
            (&[[4.3, -3.6], [9.2, -3.6]], 0.8, 0.8),
            (&[[0.4, -3.6], [1.9, -3.6]], 0.8, 0.8),
            (&[[6.4, 2.9], [9.0, 2.9]], 0.7, 0.8),
        ],
        walls: &[(&[[9.6, -6.6], [9.6, 2.0]], 0.3, 0.7, Mat::RedBrick)],
        coolers: &[[1.0, 25.4]],
        trees: &[[-981.0, -14.5, 4.5, 16.2], [-988.0, -5.5, 1.5, 3.8]],
        lot: &[
            [-992.9, -14.2],
            [-1023.2, -5.0],
            [-1020.5, 5.0],
            [-969.4, -10.5],
            [-972.8, -22.2],
            [-993.2, -15.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
