//! 1713 Lawton Avenue: a red-orange cottage on a tall white base, with a gable at its front right, two brick chimneys and a porch across its front.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0429"],
    address: "1713 Lawton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red-orange boards, white trim and base, gable with a half-round vent, two chimneys, porch with white columns on pedestals and a reddish rail, centre steps with iron rails, door, windows and concrete walk",
            known: Known::Seen,
            from: "Photos in a packet of the design review of 2024",
        },
        Evidence {
            what: "The rooms: a listing and an application of 2024 tell of 8 or 9 bedrooms, a shared kitchen and a laundry, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1485.6, 1401.6));

pub static HOME: Home = Home {
    at: [-1492.56, 1410.35, -2.3],
    floor: 30.54,
    coat: Coat {
        wall: C(0xc2381f),
        boards: Some(0.14),
        base: C(0xf0efea),
        trim: C(0xf5f4ef),
        shutter: C(0x2a302e),
        roof: C(0x42464a),
        door: C(0x202224),
    },
    parts: &[
        Part::new([0.75, 2.6, 12.26, 15.6], 3.9, 0.35, Crown::Hip(7.6)),
        Part::new([6.4, 15.6, 12.26, 18.0], 3.4, 0.35, Crown::Hip(4.6)),
        Part::new([7.0, 0.4, 12.0, 6.0], 3.95, 0.3, Crown::Deep(6.6)).on(2.82),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[5.9], 0.48, [0.0, 2.15]),
                sash(&[2.19, 7.94, 10.82], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(15.6), &[sash(&[2.1, 4.8], 0.46, [0.65, 2.75])]),
        (On::Left(0.75), &[sash(&[4.22, 7.47, 10.72, 13.97], 0.46, [0.65, 2.75])]),
        (
            On::Right(12.26),
            &[sash(&[4.22, 7.47, 10.72, 13.97], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(18.0),
            &[
                hole(Kind::Glazed, &[10.79], 0.45, [0.0, 2.1]),
                sash(&[7.87], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(6.4), &[sash(&[16.8], 0.46, [0.65, 2.75])]),
        (On::Right(12.26), &[sash(&[16.8], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.0, 12.6, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.11, 0.8),
            posts: &[
                [0.7, 0.3],
                [3.6, 0.3],
                [4.85, 0.3],
                [6.95, 0.3],
                [9.4, 0.3],
                [12.33, 0.3],
                [0.7, 2.5],
                [12.33, 2.5],
            ],
            rails: &[
                &[[0.9, 0.3], [3.4, 0.3]],
                &[[3.8, 0.3], [4.65, 0.3]],
                &[[7.15, 0.3], [9.2, 0.3]],
                &[[9.6, 0.3], [12.1, 0.3]],
                &[[0.7, 0.5], [0.7, 2.3]],
                &[[12.3, 0.5], [12.3, 2.3]],
            ],
            steps: &[([5.9, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.99, 18.0, 11.6, 19.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.79, 19.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.6, 7.2],
            half: [0.5, 0.4],
            top: 9.2,
            ink: C(0xb0502f),
        },
        Stack {
            at: [9.6, 6.9],
            half: [0.5, 0.4],
            top: 8.9,
            ink: C(0xb0502f),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-4.6, 19.4], [12.6, 19.4], [12.6, 29.6], [-4.6, 29.6]])],
        paths: &[(Mat::Concrete, &[[5.9, -1.5], [5.9, -7.15]], 1.4)],
        trees: &[
            [-1498.5, 1394.5, 5.5, 19.7],
            [-1486.5, 1376.0, 6.5, 19.8],
            [-1485.5, 1391.2, 3.3, 15.7],
            [-1492.5, 1391.0, 6.2, 16.3],
            [-1478.5, 1399.0, 2.0, 14.2],
            [-1499.0, 1407.0, 7.0, 14.1],
            [-1480.0, 1384.0, 7.0, 11.5],
            [-1484.5, 1412.0, 2.0, 12.4],
        ],
        lot: &[
            [-1478.9, 1375.3],
            [-1499.7, 1375.4],
            [-1499.2, 1412.2],
            [-1478.1, 1412.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1713",
    storeys: &[[0.0, 2.79]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.1, 2.6, 6.85, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.75, 2.6, 4.1, 5.3],
        }, // dining
        Section {
            level: 0,
            plan: [0.75, 5.3, 4.1, 8.13],
        }, // bed
        Section {
            level: 0,
            plan: [0.75, 8.13, 4.1, 10.05],
        }, // bed
        Section {
            level: 0,
            plan: [0.75, 10.05, 4.1, 13.03],
        }, // bed
        Section {
            level: 0,
            plan: [0.75, 13.03, 4.1, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [6.85, 2.6, 12.26, 6.78],
        }, // living
        Section {
            level: 0,
            plan: [6.85, 6.78, 12.26, 10.05],
        }, // bed
        Section {
            level: 0,
            plan: [6.85, 10.05, 12.26, 13.27],
        }, // bed
        Section {
            level: 0,
            plan: [6.85, 13.27, 12.26, 15.6],
        }, // bath
        Section {
            level: 0,
            plan: [6.4, 15.6, 12.26, 18.0],
        }, // kitchen
    ],
};
