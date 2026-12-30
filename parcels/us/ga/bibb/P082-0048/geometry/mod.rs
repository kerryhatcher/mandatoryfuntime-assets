//! 1525 Coleman Avenue: a long low house under a brown roof, with a gabled front.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0048"],
    address: "1525 Coleman Ave",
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
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1301.6, 1554.6));

pub static HOME: Home = Home {
    at: [-1308.37, 1565.78, -0.7],
    floor: 35.22,
    coat: Coat {
        wall: C(0xd8cfb4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7a5a46),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.96, 3.8, 11.1, 20.3], 2.98, 0.35, Crown::Deep(4.94))],
    walls: &[
        (
            On::Front(3.8),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[2.65, 9.41], 0.46, [0.65, 2.55]),
                sash(&[6.03], 0.36, [3.33, 4.06]),
            ],
        ),
        (
            On::Back(20.3),
            &[
                hole(Kind::Glazed, &[6.03], 0.45, [0.0, 2.1]),
                sash(&[2.65, 9.41], 0.46, [0.65, 2.55]),
                sash(&[6.03], 0.36, [3.33, 4.06]),
            ],
        ),
        (
            On::Left(0.96),
            &[sash(&[5.45, 8.75, 12.05, 15.35, 18.65], 0.46, [0.65, 2.55])],
        ),
        (
            On::Right(11.1),
            &[sash(&[5.45, 8.75, 12.05, 15.35, 18.65], 0.46, [0.65, 2.55])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.96, 0.0, 8.3, 3.8],
            y: [-0.06, 2.1],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Deep(4.4),
            post: Post::Pier(0.12, 0.8),
            posts: &[[1.26, 0.3], [4.63, 0.3], [8.0, 0.3], [1.26, 3.7], [8.0, 3.7]],
            rails: &[
                &[[1.46, 0.3], [4.43, 0.3]],
                &[[1.26, 0.5], [1.26, 3.5]],
                &[[8.0, 0.5], [8.0, 3.5]],
            ],
            steps: &[([6.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.23, 20.3, 6.83, 21.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.03, 21.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.6, 10.6],
        half: [0.5, 0.4],
        top: 5.6,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -1.5], [6.2, -6.4]], 1.4)],
        trees: &[
            [-1307.5, 1539.0, 7.0, 20.9],
            [-1301.5, 1539.0, 7.0, 20.0],
            [-1298.0, 1565.0, 2.0, 13.0],
            [-1299.0, 1569.5, 4.5, 13.3],
        ],
        lot: &[
            [-1295.8, 1531.8],
            [-1308.6, 1531.9],
            [-1308.3, 1569.9],
            [-1294.8, 1569.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "coleman_ave_1525",
    storeys: &[[0.0, 2.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.25, 3.8, 7.15, 20.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.96, 3.8, 5.25, 9.43],
        }, // living
        Section {
            level: 0,
            plan: [0.96, 9.43, 5.25, 13.57],
        }, // bed
        Section {
            level: 0,
            plan: [0.96, 13.57, 5.25, 16.01],
        }, // bath
        Section {
            level: 0,
            plan: [0.96, 16.01, 5.25, 20.3],
        }, // bed
        Section {
            level: 0,
            plan: [7.15, 3.8, 11.1, 8.08],
        }, // dining
        Section {
            level: 0,
            plan: [7.15, 8.08, 11.1, 13.39],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.15, 13.39, 11.1, 16.04],
        }, // bath
        Section {
            level: 0,
            plan: [7.15, 16.04, 11.1, 20.3],
        }, // bed
    ],
};
