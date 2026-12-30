//! 1225 Linden Avenue: a wide low house under grey roofs with many gables, with a garden and a small shed behind.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0574"],
    address: "1225 Linden Ave",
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
            what: "The rooms: a listing tells of 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1383.3, 1478.7));

pub static HOME: Home = Home {
    at: [-1373.64, 1484.74, -90.5],
    floor: 33.95,
    coat: Coat {
        wall: C(0xe4dfd0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x74787c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.18, 3.0, 12.33, 18.2], 4.1, 0.35, Crown::Hip(7.8)),
        Part::new([3.6, 18.2, 13.7, 20.7], 2.9, 0.35, Crown::Shed(On::Right(0.0), 4.3)),
        Part::new([9.1, 33.8, 13.6, 40.3], 2.3, 0.35, Crown::Wide(3.6)),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15]),
                sash(&[1.7, 7.77, 10.81], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(18.2), &[sash(&[1.78], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.18),
            &[sash(&[4.52, 7.56, 10.6, 13.64, 16.68], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(12.33),
            &[sash(&[4.52, 7.56, 10.6, 13.64, 17.21], 0.46, [0.65, 2.75])],
        ),
        (On::Front(18.2), &[sash(&[12.95], 0.46, [0.65, 2.55])]),
        (On::Back(20.7), &[sash(&[5.28, 8.65, 12.02], 0.46, [0.65, 2.55])]),
        (On::Left(3.6), &[sash(&[19.45], 0.46, [0.65, 2.55])]),
        (On::Right(13.7), &[sash(&[19.45], 0.46, [0.65, 2.55])]),
        (On::Back(40.3), &[hole(Kind::Glazed, &[11.35], 0.45, [0.0, 2.1])]),
        (On::Left(9.1), &[sash(&[35.42, 38.67], 0.42, [0.65, 1.95])]),
        (On::Right(13.6), &[sash(&[35.42, 38.67], 0.42, [0.65, 1.95])]),
        (On::Front(33.8), &[hole(Kind::Garage, &[11.34], 1.25, [-0.68, 1.47])]),
    ],
    porches: &[
        Porch {
            deck: [0.18, 0.2, 12.33, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [0.48, 0.5],
                [3.37, 0.5],
                [6.25, 0.5],
                [9.14, 0.5],
                [12.03, 0.5],
                [0.48, 2.9],
                [12.03, 2.9],
            ],
            rails: &[
                &[[0.68, 0.5], [3.17, 0.5]],
                &[[6.45, 0.5], [8.94, 0.5]],
                &[[9.34, 0.5], [11.83, 0.5]],
                &[[0.48, 0.7], [0.48, 2.7]],
                &[[12.03, 0.7], [12.03, 2.7]],
            ],
            steps: &[([5.0, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.55, 40.3, 12.15, 41.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.35, 41.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.0, -1.3], [5.0, -4.7]], 1.4)],
        coolers: &[[-0.5, 9.7], [-0.5, 3.8]],
        trees: &[
            [-1399.5, 1471.5, 5.0, 14.1],
            [-1412.5, 1486.0, 4.5, 8.9],
            [-1395.0, 1483.0, 2.0, 5.6],
        ],
        lot: &[
            [-1371.8, 1470.6],
            [-1422.1, 1471.0],
            [-1421.9, 1486.1],
            [-1371.5, 1486.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1225",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.05, 3.0, 5.95, 18.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.18, 3.0, 4.05, 8.23],
        }, // dining
        Section {
            level: 0,
            plan: [0.18, 8.23, 4.05, 12.97],
        }, // bed
        Section {
            level: 0,
            plan: [0.18, 12.97, 4.05, 18.2],
        }, // bed
        Section {
            level: 0,
            plan: [5.95, 3.0, 12.33, 6.8],
        }, // living
        Section {
            level: 0,
            plan: [5.95, 6.8, 12.33, 9.94],
        }, // kitchen
        Section {
            level: 0,
            plan: [5.95, 9.94, 12.33, 12.98],
        }, // bed
        Section {
            level: 0,
            plan: [5.95, 12.98, 12.33, 14.86],
        }, // bath
        Section {
            level: 0,
            plan: [5.95, 14.86, 12.33, 16.53],
        }, // bath
        Section {
            level: 0,
            plan: [5.95, 16.53, 12.33, 18.2],
        }, // bath
    ],
};
