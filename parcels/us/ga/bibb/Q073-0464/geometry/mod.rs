//! 853 Tatnall St: a cream house of 2001 in an old style, with a porch round its corner and a tall chimney of stucco at its side.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0464"],
    address: "853 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, gables, porch, windows, doors, chimney, steps, shrubs, beds and the back",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025 and 2026, looked at only",
        },
        Evidence {
            what: "Wood floors below and carpet above, a white mantel, an open stair with wood treads, a kitchen with white cupboards, green walls and a red tile floor; the listing also tells of rooms upstairs, which are left out",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show most of the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1130.1, 1014.7));

pub static HOME: Home = Home {
    at: [-1123.53, 1017.82, -97.7],
    floor: 25.51,
    coat: Coat {
        wall: C(0xf0ece0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf4f2ec),
        shutter: C(0x2a302e),
        roof: C(0x5b5d60),
        door: C(0x2f4a40),
    },
    parts: &[
        Part::new([0.2, 2.2, 5.1, 3.7], 5.2, 0.35, Crown::Deep(7.4)),
        Part::new([0.2, 3.7, 8.3, 13.4], 5.2, 0.35, Crown::Deep(7.8)),
        Part::new([0.3, 13.4, 2.4, 14.9], 2.1, 0.35, Crown::Shed(On::Back(0.0), 2.6)),
    ],
    walls: &[
        (
            On::Front(2.2),
            &[sash(&[2.65], 0.42, [0.65, 2.2]), sash(&[2.65], 0.36, [5.55, 6.41])],
        ),
        (On::Back(3.7), &[sash(&[2.65], 0.36, [5.55, 6.41])]),
        (
            On::Left(0.2),
            &[sash(&[2.95], 0.42, [0.65, 2.2]), sash(&[2.95], 0.42, [3.35, 4.75])],
        ),
        (On::Right(5.1), &[sash(&[2.95], 0.42, [0.65, 2.2])]),
        (
            On::Front(3.7),
            &[
                hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15]),
                sash(&[4.25], 0.36, [5.55, 6.63]),
            ],
        ),
        (
            On::Back(13.4),
            &[
                sash(&[3.88, 6.83], 0.42, [0.65, 2.2]),
                sash(&[1.55, 4.25, 6.95], 0.42, [3.35, 4.75]),
                sash(&[4.25], 0.36, [5.55, 6.63]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[5.32, 8.55, 11.78], 0.42, [0.65, 2.2]),
                sash(&[5.32, 8.55, 11.78], 0.42, [3.35, 4.75]),
            ],
        ),
        (
            On::Right(8.3),
            &[
                sash(&[5.32, 8.55, 11.78], 0.42, [0.65, 2.2]),
                sash(&[5.32, 8.55, 11.78], 0.42, [3.35, 4.75]),
            ],
        ),
        (On::Back(14.9), &[hole(Kind::Glazed, &[1.35], 0.45, [0.0, 2.1])]),
        (On::Left(0.3), &[sash(&[14.15], 0.42, [0.65, 1.75])]),
        (On::Right(2.4), &[sash(&[14.15], 0.42, [0.65, 1.75])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.0, 8.3, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[
                [0.5, 0.3],
                [3.0, 0.3],
                [5.15, 0.3],
                [7.25, 0.3],
                [8.0, 0.3],
                [0.5, 2.1],
                [8.0, 2.1],
            ],
            rails: &[
                &[[0.7, 0.3], [2.8, 0.3]],
                &[[3.2, 0.3], [4.95, 0.3]],
                &[[0.5, 0.5], [0.5, 1.9]],
                &[[8.0, 0.5], [8.0, 1.9]],
            ],
            steps: &[([6.2, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.1, 2.2, 8.3, 3.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[[8.0, 2.5], [8.0, 3.6]],
            rails: &[&[[8.0, 2.7], [8.0, 3.4]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.55, 14.9, 2.15, 16.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([1.35, 16.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [-0.25, 5.0],
        half: [0.5, 0.4],
        top: 9.0,
        ink: C(0xc9c2b2),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[[0.0, -1.3], [5.2, -1.3], [5.2, -0.2], [0.0, -0.2]]],
        paths: &[(Mat::RedPaver, &[[6.2, -1.5], [6.2, -5.4]], 1.4)],
        shrubs: &[
            ([0.9, -0.8], 0.45, 0.85, Mat::DarkLeaf),
            ([2.2, -0.8], 0.45, 0.85, Mat::DarkLeaf),
            ([3.5, -0.8], 0.45, 0.85, Mat::DarkLeaf),
            ([4.7, -0.8], 0.45, 0.8, Mat::DarkLeaf),
            ([-0.9, -1.6], 0.8, 1.5, Mat::DarkLeaf),
        ],
        fences: &[
            (&[[8.7, 29.6], [9.3, 16.0]], 1.6, Fence::Boards),
            (&[[-2.4, 16.9], [-2.7, -3.7]], 1.6, Fence::Boards),
        ],
        coolers: &[[-2.4, 7.4]],
        trees: &[
            [-1147.0, 1025.0, 6.0, 19.4],
            [-1152.0, 1022.0, 3.0, 16.9],
            [-1142.0, 1012.5, 2.0, 4.3],
            [-1155.0, 1015.0, 2.0, 4.0],
        ],
        lot: &[
            [-1119.3, 1005.7],
            [-1156.3, 1011.6],
            [-1154.2, 1027.7],
            [-1116.9, 1022.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "tatnall_st_853",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.25, 3.7, 8.3, 13.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.2, 3.7, 5.25, 6.81],
        }, // living
        Section {
            level: 0,
            plan: [0.2, 6.81, 5.25, 9.54],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.2, 9.54, 5.25, 11.13],
        }, // bed
        Section {
            level: 0,
            plan: [0.2, 11.13, 5.25, 13.4],
        }, // bath
        Section {
            level: 0,
            plan: [0.2, 2.2, 5.1, 3.7],
        }, // laundry
    ],
};
