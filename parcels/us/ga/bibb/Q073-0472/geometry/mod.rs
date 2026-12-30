//! 992 Tatnall St: a raised cottage of 1859 in pale yellow boards, five windows wide, with a flat porch on slim posts, a lattice rail and brown shutters, and a yellow garage behind.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0472"],
    address: "992 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, porch, posts, rail, steps, door with side lights, windows, shutters, shrubs, garage and back fence",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025 and 2026, looked at only",
        },
        Evidence {
            what: "The height of the garage, which is newer than the lidar",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Very high ceilings, wood floors, wide openings, white mantels, a claw-foot tub, a kitchen with white cupboards and a laundry",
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

crate::home_detail!(Vec2::new(-1066.1, 1147.0));

pub static HOME: Home = Home {
    at: [-1075.76, 1137.94, 92.4],
    floor: 33.75,
    coat: Coat {
        wall: C(0xf0dfae),
        boards: Some(0.14),
        base: C(0x9a5a45),
        trim: C(0xf4f1e6),
        shutter: C(0x5a4636),
        roof: C(0x86807c),
        door: C(0x4a2a20),
    },
    parts: &[
        Part::new([0.0, 2.0, 15.1, 13.7], 4.2, 0.35, Crown::Hip(7.9)),
        Part::new([4.1, 13.7, 17.0, 17.8], 3.1, 0.35, Crown::Shed(On::Back(0.0), 4.3)),
        Part::new([15.1, 4.0, 17.0, 13.7], 3.1, 0.12, Crown::Flat(0.0)),
        Part::new([14.7, 18.8, 20.7, 26.6], 2.3, 0.35, Crown::Deep(3.9)),
    ],
    walls: &[
        (On::Front(2.0), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (On::Back(13.7), &[sash(&[2.0], 0.46, [0.65, 2.75]).panes([3, 3])]),
        (
            On::Left(0.0),
            &[sash(&[3.46, 6.39, 9.31, 12.24], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (On::Right(15.1), &[sash(&[2.9], 0.46, [0.65, 2.75]).panes([3, 3])]),
        (
            On::Back(17.8),
            &[sash(&[5.71, 8.94, 12.16, 15.39], 0.46, [0.65, 2.55]).panes([3, 3])],
        ),
        (On::Left(4.1), &[sash(&[15.75], 0.46, [0.65, 2.55]).panes([3, 3])]),
        (On::Right(17.0), &[sash(&[15.75], 0.46, [0.65, 2.55]).panes([3, 3])]),
        (
            On::Front(4.0),
            &[sash(&[16.05], 0.46, [0.65, 2.55]).panes([3, 3]).shutters()],
        ),
        (
            On::Right(17.0),
            &[sash(&[5.62, 8.85, 12.08], 0.46, [0.65, 2.55]).panes([3, 3])],
        ),
        (On::Front(18.8), &[hole(Kind::Garage, &[17.7], 2.4, [-0.79, 1.36])]),
        (
            On::Back(26.6),
            &[
                hole(Kind::Glazed, &[19.2], 0.45, [0.0, 2.1]),
                sash(&[16.2], 0.42, [0.65, 1.95]).panes([3, 3]),
            ],
        ),
        (
            On::Left(14.7),
            &[sash(&[20.1, 22.7, 25.3], 0.42, [0.65, 1.95]).panes([3, 3])],
        ),
        (
            On::Right(20.7),
            &[sash(&[20.1, 22.7, 25.3], 0.42, [0.65, 1.95]).panes([3, 3])],
        ),
        (
            On::Front(2.0),
            &[
                sash(&[1.9, 5.1, 10.1, 13.2], 0.5, [0.3, 2.75]).panes([3, 3]).shutters(),
                hole(Kind::Fixed([1, 4]), &[6.75, 8.45], 0.16, [0.3, 2.15]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.6, 0.0, 11.6, 2.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [3.9, 0.3],
                [6.37, 0.3],
                [8.83, 0.3],
                [11.3, 0.3],
                [3.9, 1.9],
                [11.3, 1.9],
            ],
            rails: &[
                &[[4.1, 0.3], [6.17, 0.3]],
                &[[9.03, 0.3], [11.1, 0.3]],
                &[[3.9, 0.5], [3.9, 1.7]],
                &[[11.3, 0.5], [11.3, 1.7]],
            ],
            steps: &[([7.6, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [18.4, 26.6, 20.0, 27.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([19.2, 27.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.5], [7.6, -13.15]], 1.4)],
        shrubs: &[
            ([3.2, -0.9], 0.7, 1.2, Mat::DarkLeaf),
            ([4.6, -0.9], 0.65, 1.1, Mat::DarkLeaf),
            ([6.0, -0.8], 0.6, 1.1, Mat::DarkLeaf),
            ([9.4, -0.8], 0.65, 1.1, Mat::DarkLeaf),
            ([10.9, -0.8], 0.6, 1.0, Mat::DarkLeaf),
            ([13.2, -1.2], 1.3, 2.4, Mat::DarkLeaf),
            ([1.0, -1.3], 1.0, 1.8, Mat::DarkLeaf),
        ],
        fences: &[(&[[-7.6, 27.0], [13.9, 27.9]], 1.6, Fence::Boards)],
        trees: &[
            [-1049.0, 1136.0, 7.0, 22.3],
            [-1068.0, 1160.0, 7.0, 21.6],
            [-1077.5, 1133.0, 7.0, 21.4],
            [-1071.5, 1134.0, 5.5, 19.6],
            [-1080.5, 1147.0, 6.0, 17.1],
        ],
        lot: &[
            [-1048.6, 1130.8],
            [-1081.1, 1131.2],
            [-1080.2, 1162.7],
            [-1048.5, 1161.8],
            [-1048.8, 1146.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "tatnall_st_992",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.35, 2.0, 8.8, 13.7],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.0, 6.35, 7.22],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 7.22, 6.35, 9.97],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 9.97, 6.35, 13.7],
        }, // bed
        Section {
            level: 0,
            plan: [8.8, 2.0, 15.1, 6.72],
        }, // dining
        Section {
            level: 0,
            plan: [8.8, 6.72, 15.1, 9.2],
        }, // bath
        Section {
            level: 0,
            plan: [8.8, 9.2, 15.1, 13.7],
        }, // bed
        Section {
            level: 0,
            plan: [10.29, 13.7, 17.0, 17.8],
        }, // kitchen
        Section {
            level: 0,
            plan: [4.1, 13.7, 10.29, 17.8],
        }, // bed
        Section {
            level: 0,
            plan: [15.1, 4.0, 17.0, 13.7],
        }, // laundry
    ],
};
