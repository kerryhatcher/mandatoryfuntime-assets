//! 675 Arlington Place: a wide house of 1890 under one large hip roof.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0349"],
    address: "675 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-1023.8, 784.8));

pub static HOME: Home = Home {
    at: [-1012.33, 788.49, -100.7],
    floor: 34.36,
    coat: Coat {
        wall: C(0xe7e0cc),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x74777b),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.54, 2.6, 12.67, 21.2], 3.73, 0.02, Crown::Bare),
        Part::new([0.54, 0.0, 6.4, 2.6], 3.73, 0.02, Crown::Bare),
        Part::new([0.54, 0.0, 12.67, 21.2], 3.75, 0.35, Crown::Hip(5.54)).on(3.35),
        Part::new([6.5, 21.2, 12.67, 23.4], 3.78, 0.12, Crown::Flat(0.0)),
        Part::new([8.66, 31.61, 12.18, 35.01], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[11.09], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(21.2), &[sash(&[1.99, 4.89], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.54),
            &[sash(&[4.15, 7.25, 10.35, 13.45, 16.55, 19.65], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(12.67),
            &[sash(&[4.15, 7.25, 10.35, 13.45, 16.55, 19.65], 0.46, [0.65, 2.75])],
        ),
        (On::Front(0.0), &[sash(&[2.0, 4.94], 0.46, [0.65, 2.75])]),
        (On::Left(0.54), &[sash(&[1.3], 0.46, [0.65, 2.75])]),
        (On::Right(6.4), &[sash(&[1.3], 0.46, [0.65, 2.75])]),
        (
            On::Back(23.4),
            &[
                hole(Kind::Glazed, &[11.13], 0.45, [0.0, 2.1]),
                sash(&[8.04], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(6.5), &[sash(&[22.3], 0.46, [0.65, 2.75])]),
        (On::Right(12.67), &[sash(&[22.3], 0.46, [0.65, 2.75])]),
        (On::Front(31.61), &[hole(Kind::Garage, &[10.42], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [6.4, 0.0, 12.67, 2.6],
            y: [-0.06, 3.35],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[6.7, 0.3], [9.54, 0.3], [12.37, 0.3], [12.37, 2.5]],
            rails: &[&[[9.74, 0.3], [12.17, 0.3]], &[[12.37, 0.5], [12.37, 2.3]]],
            steps: &[([7.6, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.33, 23.4, 11.93, 24.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.13, 24.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.6, -1.5], [7.6, -6.9]], 1.4)],
        shrubs: &[
            ([12.1, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([13.2, -1.1], 0.5, 1.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-1042.5, 780.0, 3.0, 13.9],
            [-1046.5, 788.5, 4.5, 8.0],
            [-1037.5, 796.0, 3.0, 7.3],
        ],
        lot: &[
            [-1050.0, 780.5],
            [-1045.6, 799.5],
            [-1009.7, 790.0],
            [-1013.9, 774.3],
            [-1039.1, 780.3],
            [-1039.7, 777.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "arlington_pl_675",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.65, 2.6, 8.55, 21.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.54, 2.6, 6.65, 8.56],
        }, // living
        Section {
            level: 0,
            plan: [0.54, 8.56, 6.65, 14.11],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.54, 14.11, 6.65, 15.88],
        }, // bath
        Section {
            level: 0,
            plan: [0.54, 15.88, 6.65, 21.2],
        }, // bed
        Section {
            level: 0,
            plan: [8.55, 2.6, 12.67, 9.66],
        }, // dining
        Section {
            level: 0,
            plan: [8.55, 9.66, 12.67, 14.1],
        }, // bath
        Section {
            level: 0,
            plan: [8.55, 14.1, 12.67, 21.2],
        }, // bed
        Section {
            level: 0,
            plan: [0.54, 0.0, 6.4, 2.6],
        }, // bed
        Section {
            level: 0,
            plan: [6.5, 21.2, 12.67, 23.4],
        }, // laundry
    ],
};
