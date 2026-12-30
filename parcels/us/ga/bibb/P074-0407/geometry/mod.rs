//! 1691 Rembert Ave: a house of 1890 in ochre boards, low under a great hip roof with a fan of slats in its gable, two brick chimneys and a porch with six white columns on square bases.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0407"],
    address: "1691 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, white brick base, porch, columns, rail, door between carved brackets, windows, roof, vent, chimneys, trees and chairs",
            known: Known::Seen,
            from: "Photos of 2026 in papers of the county's design review, looked at only",
        },
        Evidence {
            what: "Size of the porch, 10.9 by 2.6 m, and of the roof",
            known: Known::Seen,
            from: "Roof drawing in the same papers",
        },
        Evidence {
            what: "The back wing and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a photo shows a hall with old boards behind the front door, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1465.2, 1304.4));

pub static HOME: Home = Home {
    at: [-1471.81, 1312.99, -1.1],
    floor: 27.45,
    coat: Coat {
        wall: C(0xc7a876),
        boards: Some(0.14),
        base: C(0xeae8e2),
        trim: C(0xf4f2ec),
        shutter: C(0x2a302e),
        roof: C(0x55534f),
        door: C(0x2e2a28),
    },
    parts: &[
        Part::new([0.2, 2.6, 12.5, 13.0], 4.0, 0.35, Crown::Hip(7.4)),
        Part::new([1.2, 13.0, 5.4, 18.5], 3.2, 0.35, Crown::Deep(5.4)),
        Part::new([4.6, 3.4, 8.1, 7.0], 4.7, 0.25, Crown::Deep(6.2)).on(4.2),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[6.35], 0.48, [0.0, 2.15])]),
        (On::Back(13.0), &[sash(&[7.18, 10.73], 0.46, [0.65, 2.75])]),
        (On::Left(0.2), &[sash(&[4.33, 7.8, 11.27], 0.46, [0.65, 2.75])]),
        (On::Right(12.5), &[sash(&[4.33, 7.8, 11.27], 0.46, [0.65, 2.75])]),
        (
            On::Back(18.5),
            &[
                hole(Kind::Glazed, &[3.3], 0.45, [0.0, 2.1]),
                sash(&[3.3], 0.36, [3.55, 4.41]),
            ],
        ),
        (On::Left(1.2), &[sash(&[14.38, 17.12], 0.46, [0.65, 2.55])]),
        (On::Right(5.4), &[sash(&[14.38, 17.12], 0.46, [0.65, 2.55])]),
        (On::Front(2.6), &[sash(&[1.9, 3.9, 8.8, 10.8], 0.5, [0.3, 2.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.9, 0.0, 11.8, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Raised(0.13, 0.95),
            posts: &[
                [1.2, 0.3],
                [3.78, 0.3],
                [5.3, 0.3],
                [7.4, 0.3],
                [8.93, 0.3],
                [11.5, 0.3],
                [1.2, 2.5],
                [11.5, 2.5],
            ],
            rails: &[
                &[[1.4, 0.3], [3.58, 0.3]],
                &[[3.98, 0.3], [5.1, 0.3]],
                &[[7.6, 0.3], [8.73, 0.3]],
                &[[9.12, 0.3], [11.3, 0.3]],
                &[[1.2, 0.5], [1.2, 2.3]],
                &[[11.5, 0.5], [11.5, 2.3]],
            ],
            steps: &[([6.35, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.5, 18.5, 4.1, 19.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.3, 19.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.9, 8.4],
            half: [0.5, 0.4],
            top: 8.6,
            ink: C(0xa3503a),
        },
        Stack {
            at: [10.0, 8.4],
            half: [0.5, 0.4],
            top: 8.6,
            ink: C(0xa3503a),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.35, -1.5], [6.35, -6.15]], 1.4)],
        coolers: &[[0.3, 15.2]],
        trees: &[
            [-1458.0, 1298.5, 5.3, 21.5],
            [-1472.5, 1285.5, 7.0, 20.4],
            [-1466.0, 1282.5, 7.0, 19.3],
            [-1467.5, 1290.5, 4.0, 15.3],
            [-1471.5, 1314.0, 4.1, 12.2],
        ],
        lot: &[
            [-1458.1, 1278.2],
            [-1476.2, 1278.6],
            [-1475.8, 1314.5],
            [-1457.7, 1314.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "rembert_ave_1691",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 2.6, 7.85, 13.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.2, 2.6, 5.4, 6.18],
        }, // dining
        Section {
            level: 0,
            plan: [0.2, 6.18, 5.4, 9.59],
        }, // bed
        Section {
            level: 0,
            plan: [0.2, 9.59, 5.4, 13.0],
        }, // bed
        Section {
            level: 0,
            plan: [7.85, 2.6, 12.5, 7.14],
        }, // living
        Section {
            level: 0,
            plan: [7.85, 7.14, 12.5, 9.29],
        }, // bath
        Section {
            level: 0,
            plan: [7.85, 9.29, 12.5, 13.0],
        }, // bed
        Section {
            level: 0,
            plan: [1.2, 13.0, 5.4, 18.5],
        }, // kitchen
    ],
};
