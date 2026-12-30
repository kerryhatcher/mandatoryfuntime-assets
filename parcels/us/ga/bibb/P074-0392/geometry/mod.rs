//! 1087 Linden Avenue: a low house under a brown-red roof at a corner, with a shed behind it in a yard.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0392"],
    address: "1087 Linden Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The shed at the west end is of this yard. The county's lot line to 1668 Dannenberg Avenue runs through its middle, so this was judged by the fence: the shed stands inside that of this yard, with its scrap and cars",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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
    also: &[Vec2::new(-1416.1, 1247.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1385.0, 1242.7));

pub static HOME: Home = Home {
    at: [-1375.68, 1248.98, -91.0],
    floor: 28.10,
    coat: Coat {
        wall: C(0xe0d8c6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x7c4e42),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.57, 2.6, 14.7, 15.6], 3.0, 0.35, Crown::Hip(7.2)),
        Part::new([1.6, 15.6, 11.6, 18.6], 2.7, 0.12, Crown::Flat(0.0)),
        Part::new([-0.8, 36.6, 6.8, 44.6], 1.6, 0.35, Crown::Deep(2.6)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[4.2], 0.48, [0.0, 2.15]),
                sash(&[1.98, 7.63, 10.46, 13.29], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Back(15.6), &[sash(&[13.13], 0.46, [0.65, 2.55])]),
        (On::Left(0.57), &[sash(&[4.22, 7.47, 10.72, 13.97], 0.46, [0.65, 2.55])]),
        (
            On::Right(14.7),
            &[sash(&[4.22, 7.47, 10.72, 13.97], 0.46, [0.65, 2.55])],
        ),
        (On::Back(18.6), &[sash(&[3.27, 6.6, 9.93], 0.46, [0.65, 2.35])]),
        (On::Left(1.6), &[sash(&[17.1], 0.46, [0.65, 2.35])]),
        (On::Right(11.6), &[sash(&[17.1], 0.46, [0.65, 2.35])]),
    ],
    porches: &[Porch {
        deck: [0.57, 0.0, 9.0, 2.6],
        y: [-0.06, 2.65],
        beam: 0.35,
        over: 0.35,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.13),
        posts: &[
            [0.87, 0.3],
            [3.15, 0.3],
            [5.25, 0.3],
            [6.09, 0.3],
            [8.7, 0.3],
            [0.87, 2.5],
            [8.7, 2.5],
        ],
        rails: &[
            &[[1.07, 0.3], [2.95, 0.3]],
            &[[5.45, 0.3], [5.89, 0.3]],
            &[[6.29, 0.3], [8.5, 0.3]],
            &[[0.87, 0.5], [0.87, 2.3]],
            &[[8.7, 0.5], [8.7, 2.3]],
        ],
        steps: &[([4.2, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
        floor: Mat::PaintGrey,
        ..Porch::EMPTY
    }],
    stacks: &[Stack {
        at: [8.5, 10.3],
        half: [0.5, 0.4],
        top: 8.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[4.2, -1.5], [4.2, -6.15]], 1.4)],
        trees: &[
            [-1382.5, 1231.5, 5.4, 21.8],
            [-1389.0, 1231.0, 6.0, 20.6],
            [-1387.5, 1225.5, 3.5, 20.5],
            [-1394.0, 1229.0, 5.0, 19.5],
            [-1373.0, 1229.0, 6.5, 19.5],
            [-1374.0, 1235.5, 7.0, 18.6],
            [-1368.7, 1223.0, 1.5, 11.4],
            [-1413.5, 1235.5, 3.5, 3.2],
        ],
        lot: &[
            [-1416.5, 1252.0],
            [-1368.5, 1251.4],
            [-1365.9, 1220.6],
            [-1396.4, 1221.3],
            [-1417.5, 1221.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1087",
    storeys: &[[0.0, 2.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [3.25, 2.6, 5.15, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.57, 2.6, 3.25, 9.26],
        }, // dining
        Section {
            level: 0,
            plan: [0.57, 9.26, 3.25, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [5.15, 2.6, 14.7, 6.77],
        }, // living
        Section {
            level: 0,
            plan: [5.15, 6.77, 14.7, 10.03],
        }, // kitchen
        Section {
            level: 0,
            plan: [5.15, 10.03, 14.7, 13.32],
        }, // bed
        Section {
            level: 0,
            plan: [5.15, 13.32, 14.7, 15.6],
        }, // bath
    ],
};
