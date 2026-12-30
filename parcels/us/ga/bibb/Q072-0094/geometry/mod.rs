//! 1055 Walnut Street: a house of 1890 with two storeys under a dark hip roof with two gables at the front, now flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0094"],
    address: "1055 Walnut St",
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
            what: "The rooms: a listing tells of flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-868.1, -235.7));

pub static HOME: Home = Home {
    at: [-874.61, -227.06, 0.6],
    floor: 24.28,
    coat: Coat {
        wall: C(0xddd8ca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x4f5256),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.53, 1.38, 12.48, 13.72], 6.0, 0.35, Crown::Hip(9.2)),
        Part::new([0.53, 13.72, 5.1, 17.84], 5.6, 0.35, Crown::Hip(7.6)),
        Part::new([12.48, 6.29, 13.78, 14.39], 5.8, 0.35, Crown::Wide(7.2)),
        Part::new([1.0, 1.0, 4.6, 7.0], 6.02, 0.3, Crown::Deep(8.2)),
        Part::new([8.4, 1.0, 12.0, 7.0], 6.02, 0.3, Crown::Deep(8.2)),
    ],
    walls: &[
        (
            On::Front(1.38),
            &[
                hole(Kind::Glazed, &[6.0], 0.48, [0.0, 2.15]),
                sash(&[8.0], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Front(1.0), &[sash(&[2.02, 10.99], 0.46, [0.65, 2.55])]),
        (
            On::Back(13.72),
            &[
                sash(&[6.52, 10.64], 0.46, [0.65, 2.55]),
                sash(&[6.52, 10.64], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Left(0.53),
            &[
                sash(&[2.92, 6.01, 9.09, 12.18], 0.46, [0.65, 2.55]),
                sash(&[2.92, 6.01, 9.09, 12.18], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Right(12.48),
            &[
                sash(&[2.58, 4.98], 0.46, [0.65, 2.55]),
                sash(&[2.58, 4.98], 0.46, [3.75, 5.5]),
            ],
        ),
        (
            On::Back(17.84),
            &[
                hole(Kind::Glazed, &[2.81], 0.45, [0.0, 2.1]),
                sash(&[2.81], 0.46, [3.55, 5.15]),
            ],
        ),
        (
            On::Left(0.53),
            &[sash(&[15.78], 0.46, [0.65, 2.4]), sash(&[15.78], 0.46, [3.55, 5.15])],
        ),
        (
            On::Right(5.1),
            &[sash(&[15.78], 0.46, [0.65, 2.4]), sash(&[15.78], 0.46, [3.55, 5.15])],
        ),
        (
            On::Front(6.29),
            &[sash(&[13.13], 0.46, [0.65, 2.5]), sash(&[13.13], 0.46, [3.65, 5.35])],
        ),
        (
            On::Back(14.39),
            &[sash(&[13.13], 0.46, [0.65, 2.5]), sash(&[13.13], 0.46, [3.65, 5.35])],
        ),
        (
            On::Right(13.78),
            &[
                sash(&[7.64, 10.34, 13.04], 0.46, [0.65, 2.5]),
                sash(&[7.64, 10.34, 13.04], 0.46, [3.65, 5.35]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.9, -0.6, 12.1, 1.38],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.5),
            post: Post::Turned(0.09),
            posts: &[
                [1.2, -0.3],
                [3.85, -0.3],
                [4.95, -0.3],
                [7.05, -0.3],
                [9.15, -0.3],
                [11.8, -0.3],
                [1.2, 1.28],
                [11.8, 1.28],
            ],
            rails: &[
                &[[1.4, -0.3], [3.65, -0.3]],
                &[[4.05, -0.3], [4.75, -0.3]],
                &[[7.25, -0.3], [8.95, -0.3]],
                &[[9.35, -0.3], [11.6, -0.3]],
                &[[1.2, -0.1], [1.2, 1.08]],
                &[[11.8, -0.1], [11.8, 1.08]],
            ],
            steps: &[([6.0, -0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.01, 17.84, 3.61, 18.94],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.81, 18.94], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.2, 16.0],
        half: [0.5, 0.4],
        top: 9.0,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.0, -2.1], [6.0, -7.0]], 1.4)],
        lot: &[
            [-861.8, -262.3],
            [-880.2, -262.0],
            [-878.8, -226.1],
            [-863.3, -226.2],
            [-862.4, -244.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1055",
    storeys: &[[0.0, 2.75], [3.1, 5.8]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.8, 1.38, 7.2, 13.72],
        }, // hall
        Section {
            level: 0,
            plan: [0.53, 1.38, 4.8, 4.29],
        }, // living
        Section {
            level: 0,
            plan: [0.53, 4.29, 4.8, 8.42],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.53, 8.42, 4.8, 10.56],
        }, // bath
        Section {
            level: 0,
            plan: [0.53, 10.56, 4.8, 13.72],
        }, // bed
        Section {
            level: 0,
            plan: [7.2, 1.38, 12.48, 4.29],
        }, // living
        Section {
            level: 0,
            plan: [7.2, 4.29, 12.48, 8.42],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.2, 8.42, 12.48, 10.56],
        }, // bath
        Section {
            level: 0,
            plan: [7.2, 10.56, 12.48, 13.72],
        }, // bed
        Section {
            level: 0,
            plan: [0.53, 13.72, 5.1, 17.84],
        }, // bed
        Section {
            level: 1,
            plan: [4.8, 1.38, 7.2, 11.52],
        }, // landing
        Section {
            level: 1,
            plan: [0.53, 1.38, 4.8, 4.29],
        }, // living
        Section {
            level: 1,
            plan: [0.53, 4.29, 4.8, 8.42],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.53, 8.42, 4.8, 10.56],
        }, // bath
        Section {
            level: 1,
            plan: [0.53, 10.56, 4.8, 13.72],
        }, // bed
        Section {
            level: 1,
            plan: [7.2, 1.38, 12.48, 4.29],
        }, // living
        Section {
            level: 1,
            plan: [7.2, 4.29, 12.48, 8.42],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.2, 8.42, 12.48, 10.56],
        }, // bath
        Section {
            level: 1,
            plan: [7.2, 10.56, 12.48, 13.72],
        }, // bed
        Section {
            level: 1,
            plan: [4.8, 11.52, 7.2, 13.72],
        }, // store
        Section {
            level: 0,
            plan: [1.0, 1.0, 4.6, 1.38],
        }, // nook
        Section {
            level: 1,
            plan: [1.0, 1.0, 4.6, 1.38],
        }, // nook
        Section {
            level: 0,
            plan: [8.4, 1.0, 12.0, 1.38],
        }, // nook
        Section {
            level: 1,
            plan: [8.4, 1.0, 12.0, 1.38],
        }, // nook
    ],
};
