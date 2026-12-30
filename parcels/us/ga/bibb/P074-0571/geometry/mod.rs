//! 1275 Linden Avenue: a large low house under steep roofs with many gables, partly of white metal.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0571"],
    address: "1275 Linden Ave",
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
            what: "White and grey roofs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-1382.2, 1523.2));

pub static HOME: Home = Home {
    at: [-1372.15, 1530.58, -90.6],
    floor: 35.70,
    coat: Coat {
        wall: C(0xe6e2d6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xd2d3cf),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.6, 3.4, 14.4, 23.2], 3.8, 0.35, Crown::Hip(8.6)),
        Part::new([9.19, 31.85, 12.43, 35.42], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([3.9, 1.2, 10.3, 9.0], 3.9, 0.35, Crown::Deep(7.7)).on(2.82),
    ],
    walls: &[
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15]),
                sash(&[3.2, 9.6, 12.8], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(23.2),
            &[
                hole(Kind::Glazed, &[9.6], 0.45, [0.0, 2.1]),
                sash(&[3.2, 6.4, 12.8], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.6),
            &[sash(&[5.05, 8.35, 11.65, 14.95, 18.25, 21.55], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(14.4),
            &[sash(&[5.05, 8.35, 11.65, 14.95, 18.25, 21.55], 0.46, [0.65, 2.75])],
        ),
        (On::Front(31.85), &[hole(Kind::Garage, &[10.81], 1.25, [-1.47, 0.68])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.2, 14.4, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.3, 0.5],
                [3.06, 0.5],
                [5.55, 0.5],
                [7.65, 0.5],
                [8.58, 0.5],
                [11.34, 0.5],
                [14.1, 0.5],
                [0.3, 3.3],
                [14.1, 3.3],
            ],
            rails: &[
                &[[0.5, 0.5], [2.86, 0.5]],
                &[[3.26, 0.5], [5.35, 0.5]],
                &[[7.85, 0.5], [8.38, 0.5]],
                &[[8.78, 0.5], [11.14, 0.5]],
                &[[11.54, 0.5], [13.9, 0.5]],
                &[[0.3, 0.7], [0.3, 3.1]],
                &[[14.1, 0.7], [14.1, 3.1]],
            ],
            steps: &[([6.6, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.8, 23.2, 10.4, 24.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.6, 24.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.4, 8.0],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.1, 8.3],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.3], [6.6, -3.7]], 1.4)],
        coolers: &[[0.5, 17.2]],
        trees: &[[-1406.0, 1528.5, 3.0, 22.9], [-1399.5, 1530.5, 3.5, 21.4]],
        lot: &[
            [-1371.0, 1516.6],
            [-1421.7, 1515.8],
            [-1421.6, 1532.7],
            [-1370.6, 1533.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1275",
    storeys: &[[0.0, 2.79]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.65, 3.4, 7.55, 23.2],
        }, // hall
        Section {
            level: 0,
            plan: [1.6, 3.4, 5.65, 10.0],
        }, // dining
        Section {
            level: 0,
            plan: [1.6, 10.0, 5.65, 16.29],
        }, // bed
        Section {
            level: 0,
            plan: [1.6, 16.29, 5.65, 19.74],
        }, // bath
        Section {
            level: 0,
            plan: [1.6, 19.74, 5.65, 23.2],
        }, // bath
        Section {
            level: 0,
            plan: [7.55, 3.4, 14.4, 9.09],
        }, // living
        Section {
            level: 0,
            plan: [7.55, 9.09, 14.4, 14.1],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.55, 14.1, 14.4, 18.95],
        }, // bed
        Section {
            level: 0,
            plan: [7.55, 18.95, 14.4, 23.2],
        }, // bed
    ],
};
