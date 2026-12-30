//! 1593 Coleman Avenue: a house of two storeys from about 1900 with gables and a porch that turns the corner, behind a low brick wall at Linden Avenue.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0045"],
    address: "1593 Coleman Ave",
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
            what: "The rooms: a listing tells of 4 bedrooms, 2 baths and six fireplaces, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1345.2, 1560.0));

pub static HOME: Home = Home {
    at: [-1354.66, 1567.31, -0.8],
    floor: 35.52,
    coat: Coat {
        wall: C(0xdadcd2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x66696c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.74, 1.3, 5.8, 12.0], 7.0, 0.35, Crown::Deep(9.8)),
        Part::new([5.8, 3.4, 11.8, 12.0], 7.0, 0.35, Crown::Wide(10.4)),
        Part::new([11.8, 7.0, 14.5, 12.0], 6.8, 0.35, Crown::Hip(8.4)),
        Part::new([4.16, 17.63, 7.67, 21.13], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([10.79, 27.78, 14.09, 31.39], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.3),
            &[
                sash(&[2.0, 4.54], 0.46, [0.65, 2.75]),
                sash(&[2.0, 4.54], 0.46, [4.25, 6.2]),
                sash(&[3.27], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Back(12.0),
            &[
                sash(&[2.0, 4.54], 0.46, [0.65, 2.75]),
                sash(&[2.0, 4.54], 0.46, [4.25, 6.2]),
                sash(&[3.27], 0.36, [7.35, 8.45]),
            ],
        ),
        (
            On::Left(0.74),
            &[
                sash(&[3.08, 6.65, 10.22], 0.46, [0.65, 2.75]),
                sash(&[3.08, 6.65, 10.22], 0.46, [4.25, 6.2]),
            ],
        ),
        (On::Right(5.8), &[sash(&[2.3], 0.46, [0.65, 2.75])]),
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[9.6], 0.48, [0.0, 2.15]),
                sash(&[7.3], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(12.0),
            &[
                hole(Kind::Glazed, &[10.3], 0.45, [0.0, 2.1]),
                sash(&[7.3], 0.46, [0.65, 2.75]),
                sash(&[7.3, 10.3], 0.46, [4.25, 6.2]),
            ],
        ),
        (On::Left(5.8), &[sash(&[7.7], 0.36, [7.35, 8.45])]),
        (
            On::Right(11.8),
            &[sash(&[5.1], 0.46, [0.65, 2.75]), sash(&[7.7], 0.36, [7.35, 8.45])],
        ),
        (On::Front(7.0), &[sash(&[13.15], 0.46, [0.65, 2.55])]),
        (
            On::Back(12.0),
            &[sash(&[13.15], 0.46, [0.65, 2.55]), sash(&[13.15], 0.46, [4.15, 5.9])],
        ),
        (
            On::Right(14.5),
            &[
                sash(&[8.25, 10.75], 0.46, [0.65, 2.55]),
                sash(&[8.25, 10.75], 0.46, [4.15, 5.9]),
            ],
        ),
        (On::Front(17.63), &[hole(Kind::Garage, &[5.92], 1.25, [-0.65, 1.5])]),
        (On::Front(27.78), &[hole(Kind::Garage, &[12.44], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [5.8, 0.2, 14.5, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [6.1, 0.5],
                [8.55, 0.5],
                [10.65, 0.5],
                [11.5, 0.5],
                [14.2, 0.5],
                [14.2, 3.3],
            ],
            rails: &[
                &[[6.3, 0.5], [8.35, 0.5]],
                &[[10.85, 0.5], [11.3, 0.5]],
                &[[11.7, 0.5], [14.0, 0.5]],
                &[[14.2, 0.7], [14.2, 3.1]],
            ],
            steps: &[([9.6, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.8, 3.4, 14.5, 7.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[[14.2, 3.7], [14.2, 6.9]],
            rails: &[&[[14.2, 3.9], [14.2, 6.7]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.5, 12.0, 11.1, 13.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.3, 13.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [11.6, 10.9],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.4, 9.8],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[9.6, -1.3], [9.6, -5.7]], 1.4)],
        trees: &[
            [-1339.5, 1545.0, 7.0, 25.7],
            [-1339.5, 1551.0, 6.0, 25.4],
            [-1338.5, 1537.5, 5.0, 21.3],
            [-1353.5, 1569.5, 2.0, 6.3],
            [-1353.0, 1534.0, 2.0, 4.1],
        ],
        lot: &[
            [-1335.7, 1532.3],
            [-1353.6, 1532.5],
            [-1353.5, 1570.5],
            [-1334.4, 1570.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "coleman_ave_1593",
    storeys: &[[0.0, 3.35], [3.7, 6.4]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.45, 3.4, 11.8, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [5.8, 3.4, 8.45, 7.35],
        }, // living
        Section {
            level: 0,
            plan: [5.8, 7.35, 8.45, 10.67],
        }, // dining
        Section {
            level: 0,
            plan: [5.8, 10.67, 8.45, 12.0],
        }, // half
        Section {
            level: 0,
            plan: [0.74, 1.3, 5.8, 12.0],
        }, // study
        Section {
            level: 0,
            plan: [11.8, 7.0, 14.5, 12.0],
        }, // kitchen
        Section {
            level: 1,
            plan: [8.45, 3.4, 11.8, 12.0],
        }, // landing
        Section {
            level: 1,
            plan: [5.8, 3.4, 8.45, 6.77],
        }, // bed
        Section {
            level: 1,
            plan: [5.8, 6.77, 8.45, 8.63],
        }, // bath
        Section {
            level: 1,
            plan: [5.8, 8.63, 8.45, 12.0],
        }, // bed
        Section {
            level: 1,
            plan: [0.74, 1.3, 5.8, 12.0],
        }, // bed
        Section {
            level: 1,
            plan: [11.8, 7.0, 14.5, 12.0],
        }, // bed
    ],
};
