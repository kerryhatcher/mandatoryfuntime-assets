//! 1687 Lawton Avenue: a pale yellow house of 1900 with two storeys, a patterned front gable and a porch with turned posts and a frieze of spindles.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0430"],
    address: "1687 Lawton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale yellow boards, white trim, front gable with a small square window, porch with turned posts, spindle frieze and brackets, brick base and steps, lawn and large shrub",
            known: Known::Seen,
            from: "Photo of a sales listing, looked at only",
        },
        Evidence {
            what: "The rooms: a listing tells of four flats, plank floors, pine floors upstairs, a shared laundry and four fireplaces, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1470.0, 1400.8));

pub static HOME: Home = Home {
    at: [-1476.35, 1409.66, -0.9],
    floor: 30.71,
    coat: Coat {
        wall: C(0xefe3b0),
        boards: Some(0.14),
        base: C(0x8a4534),
        trim: C(0xf6f5f0),
        shutter: C(0x2a302e),
        roof: C(0x4a4d50),
        door: C(0x25282a),
    },
    parts: &[
        Part::new([1.32, 2.2, 8.75, 13.4], 6.6, 0.35, Crown::Deep(9.8)).brackets(),
        Part::new([1.32, 13.4, 8.75, 19.0], 5.8, 0.35, Crown::Deep(7.6)).brackets(),
    ],
    walls: &[
        (
            On::Front(2.2),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15]),
                sash(&[3.18, 6.89], 0.46, [0.65, 2.55]),
                sash(&[5.04], 0.36, [6.95, 8.05]),
            ],
        ),
        (On::Back(13.4), &[sash(&[5.04], 0.36, [6.95, 8.05])]),
        (
            On::Left(1.32),
            &[
                sash(&[3.6, 6.4, 9.2, 12.0], 0.46, [0.65, 2.55]),
                sash(&[3.6, 6.4, 9.2, 12.0], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(8.75),
            &[
                sash(&[3.6, 6.4, 9.2, 12.0], 0.46, [0.65, 2.55]),
                sash(&[12.0], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Back(19.0),
            &[
                hole(Kind::Glazed, &[6.89], 0.45, [0.0, 2.1]),
                sash(&[3.18], 0.46, [0.65, 2.5]),
                sash(&[3.18, 6.89], 0.46, [3.65, 5.35]),
            ],
        ),
        (
            On::Left(1.32),
            &[
                sash(&[14.8, 17.6], 0.46, [0.65, 2.5]),
                sash(&[14.8, 17.6], 0.46, [3.65, 5.35]),
            ],
        ),
        (
            On::Right(8.75),
            &[
                sash(&[14.8, 17.6], 0.46, [0.65, 2.5]),
                sash(&[14.8, 17.6], 0.46, [3.65, 5.35]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.32, 0.0, 10.88, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.08),
            posts: &[
                [1.62, 0.3],
                [4.61, 0.3],
                [7.59, 0.3],
                [10.58, 0.3],
                [1.62, 2.1],
                [10.58, 2.1],
            ],
            rails: &[
                &[[4.81, 0.3], [7.39, 0.3]],
                &[[7.79, 0.3], [10.38, 0.3]],
                &[[1.62, 0.5], [1.62, 1.9]],
                &[[10.58, 0.5], [10.58, 1.9]],
            ],
            steps: &[([2.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.75, 2.2, 10.88, 10.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.08),
            posts: &[[10.58, 2.5], [10.58, 5.17], [10.58, 7.83], [10.58, 10.5], [9.05, 10.3]],
            rails: &[
                &[[10.58, 2.7], [10.58, 4.97]],
                &[[10.58, 5.37], [10.58, 7.63]],
                &[[10.58, 8.03], [10.58, 10.3]],
                &[[9.25, 10.3], [10.38, 10.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.09, 19.0, 7.69, 20.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.89, 20.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.4, 7.6],
        half: [0.5, 0.4],
        top: 10.8,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[2.4, -1.5], [2.4, -6.9]], 1.4)],
        shrubs: &[([12.0, -0.6], 1.3, 2.8, Mat::DarkLeaf)],
        trees: &[
            [-1465.0, 1393.0, 3.5, 13.8],
            [-1477.5, 1406.5, 2.0, 13.9],
            [-1469.5, 1388.0, 2.0, 12.2],
            [-1477.0, 1388.5, 4.5, 10.5],
            [-1477.5, 1393.0, 2.5, 11.2],
        ],
        lot: &[
            [-1464.7, 1375.3],
            [-1478.9, 1375.3],
            [-1478.1, 1412.1],
            [-1463.3, 1412.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1687",
    storeys: &[[0.0, 2.85], [3.2, 5.95]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.2, 2.2, 8.75, 13.4],
        }, // hall
        Section {
            level: 0,
            plan: [1.32, 2.2, 4.2, 5.73],
        }, // living
        Section {
            level: 0,
            plan: [1.32, 5.73, 4.2, 10.06],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.32, 10.06, 4.2, 13.4],
        }, // bed
        Section {
            level: 0,
            plan: [1.32, 13.4, 8.75, 19.0],
        }, // bed
        Section {
            level: 1,
            plan: [4.2, 2.2, 8.75, 11.2],
        }, // landing
        Section {
            level: 1,
            plan: [1.32, 2.2, 4.2, 5.73],
        }, // living
        Section {
            level: 1,
            plan: [1.32, 5.73, 4.2, 10.06],
        }, // kitchen
        Section {
            level: 1,
            plan: [1.32, 10.06, 4.2, 13.4],
        }, // bed
        Section {
            level: 1,
            plan: [4.2, 11.2, 8.75, 13.4],
        }, // store
    ],
};
