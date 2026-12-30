//! 1680 Lawton Avenue: a house of 1900 with two storeys in grey-brown boards at the corner of Johnson Avenue, now flats, with a porch round both front corners.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0580"],
    address: "1680 Lawton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, front and side gables, tall red brick chimney, porch with square posts and plain rail, grey block base and steps, windows, doors, back wall and shrubs",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025, looked at only",
        },
        Evidence {
            what: "Heights: the lidar has none for this house, so they are counted from the storeys in the photos",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: the county counts 2 to 4 flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1466.5, 1443.7));

pub static HOME: Home = Home {
    at: [-1461.79, 1433.74, -179.9],
    floor: 30.98,
    coat: Coat {
        wall: C(0x77706c),
        boards: Some(0.14),
        base: C(0x8a8a8a),
        trim: C(0xf4f4f2),
        shutter: C(0x2a302e),
        roof: C(0x4e4a48),
        door: C(0x1d1f22),
    },
    parts: &[
        Part::new([1.6, 2.7, 8.0, 12.5], 6.6, 0.35, Crown::Hip(9.4)),
        Part::new([1.9, 12.5, 8.0, 18.5], 6.3, 0.35, Crown::Deep(8.4)),
        Part::new([3.2, 2.9, 6.4, 7.0], 6.9, 0.3, Crown::Deep(9.1)),
    ],
    walls: &[
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[3.0], 0.48, [0.0, 2.15]),
                sash(&[6.4], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(1.6),
            &[
                sash(&[4.33, 7.6, 10.87], 0.46, [0.65, 2.55]),
                sash(&[8.0, 11.0], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(8.0),
            &[
                sash(&[4.33, 7.6, 10.87], 0.46, [0.65, 2.55]),
                sash(&[8.0, 11.0], 0.46, [4.05, 5.8]),
            ],
        ),
        (On::Front(12.5), &[sash(&[4.95], 0.36, [6.65, 7.46])]),
        (
            On::Back(18.5),
            &[
                hole(Kind::Glazed, &[6.47], 0.45, [0.0, 2.1]),
                sash(&[3.42], 0.46, [0.65, 2.55]),
                sash(&[3.42, 6.47], 0.46, [3.9, 5.65]),
                sash(&[4.95], 0.36, [6.65, 7.46]),
            ],
        ),
        (
            On::Left(1.9),
            &[
                sash(&[14.0, 17.0], 0.46, [0.65, 2.55]),
                sash(&[14.0, 17.0], 0.46, [3.9, 5.65]),
            ],
        ),
        (
            On::Right(8.0),
            &[
                sash(&[14.0, 17.0], 0.46, [0.65, 2.55]),
                sash(&[14.0, 17.0], 0.46, [3.9, 5.65]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 9.6, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[
                [0.3, 0.3],
                [1.95, 0.3],
                [4.05, 0.3],
                [6.3, 0.3],
                [9.3, 0.3],
                [0.3, 2.6],
                [9.3, 2.6],
            ],
            rails: &[
                &[[0.5, 0.3], [1.75, 0.3]],
                &[[4.25, 0.3], [6.1, 0.3]],
                &[[6.5, 0.3], [9.1, 0.3]],
                &[[0.3, 0.5], [0.3, 2.4]],
                &[[9.3, 0.5], [9.3, 2.4]],
            ],
            steps: &[([3.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 2.7, 1.6, 6.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[[0.3, 3.0], [0.3, 6.5], [1.3, 6.3]],
            rails: &[&[[0.3, 3.2], [0.3, 6.3]], &[[0.5, 6.3], [1.1, 6.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.0, 2.7, 9.6, 6.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[[9.3, 3.0], [9.3, 6.5], [8.3, 6.3]],
            rails: &[&[[9.3, 3.2], [9.3, 6.3]], &[[8.5, 6.3], [9.1, 6.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.67, 18.5, 7.27, 19.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.47, 19.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [5.6, 6.8],
        half: [0.5, 0.4],
        top: 11.0,
        ink: C(0x8e4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        coolers: &[[-1.4, 12.3], [-1.4, 6.8]],
        trees: &[[-1465.5, 1462.5, 7.0, 22.8], [-1474.0, 1444.5, 5.0, 21.4]],
        lot: &[
            [-1458.9, 1430.7],
            [-1475.1, 1430.8],
            [-1474.5, 1467.5],
            [-1458.7, 1467.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1680",
    storeys: &[[0.0, 3.1], [3.45, 6.15]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [1.6, 2.7, 3.9, 12.5],
        }, // hall
        Section {
            level: 0,
            plan: [3.9, 2.7, 8.0, 6.36],
        }, // living
        Section {
            level: 0,
            plan: [3.9, 6.36, 8.0, 9.57],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.9, 9.57, 8.0, 12.5],
        }, // bed
        Section {
            level: 0,
            plan: [1.9, 12.5, 8.0, 18.5],
        }, // bed
        Section {
            level: 1,
            plan: [1.6, 2.7, 3.9, 10.3],
        }, // landing
        Section {
            level: 1,
            plan: [3.9, 2.7, 8.0, 6.36],
        }, // living
        Section {
            level: 1,
            plan: [3.9, 6.36, 8.0, 9.57],
        }, // kitchen
        Section {
            level: 1,
            plan: [3.9, 9.57, 8.0, 12.5],
        }, // bed
        Section {
            level: 1,
            plan: [1.9, 12.5, 8.0, 18.5],
        }, // bed
        Section {
            level: 1,
            plan: [1.6, 10.3, 3.9, 12.5],
        }, // store
    ],
};
