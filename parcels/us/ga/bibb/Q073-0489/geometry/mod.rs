//! 980 College Street: a house of two storeys under a grey roof with a gabled wing at its right, on a wide lawn by the railway, now three flats.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0489"],
    address: "980 College St",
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
            what: "The rooms: a listing tells of three dwellings, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-967.5, 1141.6));

pub static HOME: Home = Home {
    at: [-969.75, 1130.54, 125.0],
    floor: 34.49,
    coat: Coat {
        wall: C(0xe0dccd),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x86898b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.46, 2.27, 8.0, 14.35], 6.9, 0.35, Crown::Wide(10.2)),
        Part::new([8.0, 0.0, 14.2, 14.35], 6.9, 0.35, Crown::Deep(10.6)),
    ],
    walls: &[
        (
            On::Front(2.27),
            &[
                hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15]),
                sash(&[2.35], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(14.35),
            &[
                hole(Kind::Glazed, &[6.12], 0.45, [0.0, 2.1]),
                sash(&[2.35], 0.46, [0.65, 2.75]),
                sash(&[2.35, 6.12], 0.46, [4.2, 6.15]),
            ],
        ),
        (
            On::Left(0.46),
            &[
                sash(&[3.78, 6.8, 9.82, 12.84], 0.46, [0.65, 2.75]),
                sash(&[3.78, 6.8, 9.82, 12.84], 0.46, [4.2, 6.15]),
                sash(&[8.31], 0.36, [7.25, 8.35]),
            ],
        ),
        (On::Right(8.0), &[sash(&[8.31], 0.36, [7.25, 8.35])]),
        (
            On::Front(0.0),
            &[
                sash(&[9.55, 12.65], 0.46, [0.65, 2.75]),
                sash(&[9.55, 12.65], 0.46, [4.2, 6.15]),
                sash(&[11.1], 0.36, [7.25, 8.35]),
            ],
        ),
        (
            On::Back(14.35),
            &[
                sash(&[9.55, 12.65], 0.46, [0.65, 2.75]),
                sash(&[9.55, 12.65], 0.46, [4.2, 6.15]),
                sash(&[11.1], 0.36, [7.25, 8.35]),
            ],
        ),
        (On::Left(8.0), &[sash(&[1.1], 0.46, [0.65, 2.75])]),
        (
            On::Right(14.2),
            &[
                sash(&[1.44, 4.3, 7.17, 10.04, 12.92], 0.46, [0.65, 2.75]),
                sash(&[1.44, 4.3, 7.17, 10.04, 12.92], 0.46, [4.2, 6.15]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.46, 0.0, 8.0, 2.27],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.09),
            posts: &[[0.76, 0.3], [3.07, 0.3], [5.39, 0.3], [7.7, 0.3], [0.76, 2.17]],
            rails: &[
                &[[0.96, 0.3], [2.87, 0.3]],
                &[[3.27, 0.3], [5.19, 0.3]],
                &[[0.76, 0.5], [0.76, 1.97]],
            ],
            steps: &[([6.4, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.32, 14.35, 6.92, 15.45],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.12, 15.45], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.8, 7.3],
        half: [0.5, 0.4],
        top: 12.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.4, -1.5], [6.4, -12.9]], 1.4)],
        coolers: &[[-0.5, 8.5]],
        trees: &[[-965.0, 1126.5, 7.0, 19.3], [-948.5, 1139.0, 7.0, 11.4]],
        lot: &[
            [-948.9, 1126.6],
            [-953.8, 1130.4],
            [-964.3, 1117.7],
            [-969.7, 1122.8],
            [-976.3, 1129.9],
            [-979.0, 1134.7],
            [-980.4, 1138.1],
            [-982.1, 1143.4],
            [-982.8, 1147.4],
            [-932.3, 1151.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_980",
    storeys: &[[0.0, 3.4], [3.75, 6.45]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.2, 2.27, 8.0, 14.35],
        }, // hall
        Section {
            level: 0,
            plan: [0.46, 2.27, 5.2, 6.14],
        }, // living
        Section {
            level: 0,
            plan: [0.46, 6.14, 5.2, 9.15],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.46, 9.15, 5.2, 11.25],
        }, // bath
        Section {
            level: 0,
            plan: [0.46, 11.25, 5.2, 14.35],
        }, // bed
        Section {
            level: 0,
            plan: [8.0, 0.0, 14.2, 14.35],
        }, // bed
        Section {
            level: 1,
            plan: [5.2, 2.27, 8.0, 12.15],
        }, // landing
        Section {
            level: 1,
            plan: [0.46, 2.27, 5.2, 6.14],
        }, // living
        Section {
            level: 1,
            plan: [0.46, 6.14, 5.2, 9.15],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.46, 9.15, 5.2, 11.25],
        }, // bath
        Section {
            level: 1,
            plan: [0.46, 11.25, 5.2, 14.35],
        }, // bed
        Section {
            level: 1,
            plan: [8.0, 0.0, 14.2, 14.35],
        }, // bed
        Section {
            level: 1,
            plan: [5.2, 12.15, 8.0, 14.35],
        }, // store
    ],
};
