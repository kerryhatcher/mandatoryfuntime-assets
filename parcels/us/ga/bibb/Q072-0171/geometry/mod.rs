//! 215 Orange Street: a large house of 1870 with two storeys under a grey hip roof with gables, with a brick walk, now flats.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0171"],
    address: "215 Orange St",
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
            what: "Grey roof with three brick chimneys, the brick walk, the clipped shrubs, the pale drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of a flat of one bedroom, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-987.5, -181.3));

pub static HOME: Home = Home {
    at: [-974.47, -176.59, -105.4],
    floor: 28.79,
    coat: Coat {
        wall: C(0xe4dfcf),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8c8e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.73, 1.18, 14.13, 21.49], 5.4, 0.35, Crown::Hip(10.2)),
        Part::new([14.13, 13.45, 17.76, 21.15], 5.0, 0.35, Crown::Hip(6.8)),
        Part::new([14.13, 3.91, 16.88, 8.61], 3.4, 0.12, Crown::Flat(0.0)),
        Part::new([10.0, 0.9, 13.6, 8.0], 5.42, 0.35, Crown::Deep(7.8)),
    ],
    walls: &[
        (
            On::Front(1.18),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[2.41, 5.76, 9.11], 0.46, [0.65, 2.3]),
                sash(&[2.63], 0.46, [3.45, 4.95]),
            ],
        ),
        (
            On::Front(0.9),
            &[sash(&[12.46], 0.46, [0.65, 2.3]), sash(&[12.03], 0.46, [3.45, 4.95])],
        ),
        (
            On::Back(21.49),
            &[
                hole(Kind::Glazed, &[9.11], 0.45, [0.0, 2.1]),
                sash(&[2.41, 5.76, 12.46], 0.46, [0.65, 2.3]),
                sash(&[2.41, 5.76, 9.11, 12.46], 0.46, [3.45, 4.95]),
            ],
        ),
        (
            On::Left(0.73),
            &[
                sash(&[2.63, 5.53, 8.43, 11.33, 14.24, 17.14, 20.04], 0.46, [0.65, 2.3]),
                sash(&[2.63, 5.53, 8.43, 11.33, 14.24, 17.14, 20.04], 0.46, [3.45, 4.95]),
            ],
        ),
        (
            On::Right(14.13),
            &[
                sash(&[2.48, 9.78, 12.18], 0.46, [0.65, 2.3]),
                sash(&[2.7, 5.75, 8.8, 11.85], 0.46, [3.45, 4.95]),
            ],
        ),
        (
            On::Front(13.45),
            &[sash(&[15.95], 0.42, [0.65, 2.1]), sash(&[15.95], 0.42, [3.25, 4.55])],
        ),
        (
            On::Back(21.15),
            &[sash(&[15.95], 0.42, [0.65, 2.1]), sash(&[15.95], 0.42, [3.25, 4.55])],
        ),
        (
            On::Right(17.76),
            &[
                sash(&[15.38, 19.22], 0.42, [0.65, 2.1]),
                sash(&[15.38, 19.22], 0.42, [3.25, 4.55]),
            ],
        ),
        (On::Front(3.91), &[sash(&[15.5], 0.46, [0.65, 2.75])]),
        (On::Back(8.61), &[sash(&[15.5], 0.46, [0.65, 2.75])]),
        (On::Right(16.88), &[sash(&[5.08, 7.43], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [4.6, -1.0, 10.0, 1.18],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.2),
            post: Post::Doric(0.17),
            posts: &[
                [4.9, -0.7],
                [6.55, -0.7],
                [8.65, -0.7],
                [9.7, -0.7],
                [4.9, 1.08],
                [9.7, 1.08],
            ],
            rails: &[
                &[[5.1, -0.7], [6.35, -0.7]],
                &[[8.85, -0.7], [9.5, -0.7]],
                &[[4.9, -0.5], [4.9, 0.88]],
                &[[9.7, -0.5], [9.7, 0.88]],
            ],
            steps: &[([7.6, -1.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.3, 21.49, 9.91, 22.59],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.11, 22.59], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.8, 7.1],
            half: [0.5, 0.4],
            top: 10.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.4, 16.2],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.6, 14.4],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -2.5], [7.6, -9.65]], 1.4)],
        shrubs: &[
            ([2.0, 0.3], 0.6, 1.0, Mat::DarkLeaf),
            ([3.4, 0.3], 0.6, 1.0, Mat::DarkLeaf),
            ([11.4, 0.0], 0.6, 1.0, Mat::DarkLeaf),
            ([13.0, 0.0], 0.6, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-1012.0, -161.5, 7.0, 17.4],
            [-1005.5, -166.0, 5.0, 13.4],
            [-998.5, -168.5, 2.5, 14.4],
            [-993.5, -167.0, 4.5, 13.4],
            [-977.0, -171.0, 2.0, 11.0],
            [-983.0, -169.5, 3.0, 4.2],
        ],
        lot: &[[-975.9, -197.6], [-1021.4, -183.5], [-1013.7, -157.2], [-967.2, -171.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_215",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.65, 1.18, 8.45, 21.49],
        }, // hall
        Section {
            level: 0,
            plan: [0.73, 1.18, 6.65, 7.69],
        }, // living
        Section {
            level: 0,
            plan: [0.73, 7.69, 6.65, 13.42],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.73, 13.42, 6.65, 16.28],
        }, // bath
        Section {
            level: 0,
            plan: [0.73, 16.28, 6.65, 21.49],
        }, // bed
        Section {
            level: 0,
            plan: [8.45, 1.18, 14.13, 7.69],
        }, // living
        Section {
            level: 0,
            plan: [8.45, 7.69, 14.13, 13.42],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.45, 13.42, 14.13, 16.28],
        }, // bath
        Section {
            level: 0,
            plan: [8.45, 16.28, 14.13, 21.49],
        }, // bed
        Section {
            level: 0,
            plan: [14.13, 13.45, 17.76, 21.15],
        }, // bed
        Section {
            level: 0,
            plan: [14.13, 3.91, 16.88, 8.61],
        }, // bed
        Section {
            level: 0,
            plan: [10.0, 0.9, 13.6, 1.18],
        }, // nook
    ],
};
