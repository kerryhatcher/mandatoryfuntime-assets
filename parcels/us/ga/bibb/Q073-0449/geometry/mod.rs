//! 827 Tatnall St: a cottage of 1940 in painted brick under one hip roof, with six round white columns on its porch, high over a wall of rubble stone.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0449"],
    address: "827 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, brick, porch, columns, door, wide pane, brick steps, rubble wall and shrubs",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025 and 2026, looked at only",
        },
        Evidence {
            what: "Wood floors, white walls, ceiling fans, an open living room, a white kitchen with wood counters and dark machines, a bedroom with a blue wall, two baths and a laundry",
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

crate::home_detail!(Vec2::new(-1136.6, 973.9));

pub static HOME: Home = Home {
    at: [-1129.72, 975.35, -104.5],
    floor: 25.05,
    coat: Coat {
        wall: C(0xc9a987),
        boards: None,
        base: C(0xd8c8a8),
        trim: C(0xf3f1ea),
        shutter: C(0x2a302e),
        roof: C(0x45484c),
        door: C(0xa5d8bf),
    },
    parts: &[
        Part::new([0.0, 2.5, 7.2, 15.4], 2.93, 0.02, Crown::Bare),
        Part::new([0.0, 0.0, 7.2, 15.4], 2.95, 0.35, Crown::Hip(5.6)).on(2.55),
        Part::new([7.2, 9.6, 9.1, 15.4], 2.7, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.5), &[hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(15.4),
            &[
                hole(Kind::Glazed, &[5.4], 0.45, [0.0, 2.1]),
                sash(&[1.8], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.0), &[sash(&[4.11, 7.34, 10.56, 13.79], 0.46, [0.65, 2.55])]),
        (On::Right(7.2), &[sash(&[4.25, 7.75], 0.46, [0.65, 2.55])]),
        (On::Front(9.6), &[sash(&[8.15], 0.46, [0.65, 2.35])]),
        (On::Back(15.4), &[sash(&[8.15], 0.46, [0.65, 2.35])]),
        (On::Right(9.1), &[sash(&[11.05, 13.95], 0.46, [0.65, 2.35])]),
        (
            On::Front(2.5),
            &[
                hole(Kind::Fixed([1, 1]), &[1.55], 0.75, [0.55, 2.1]),
                sash(&[5.5], 0.5, [0.55, 2.1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 7.2, 2.5],
            y: [-0.06, 2.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Doric(0.13),
            posts: &[[0.3, 0.3], [2.35, 0.3], [4.45, 0.3], [6.9, 0.3], [0.3, 2.4], [6.9, 2.4]],
            steps: &[([3.4, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.6, 15.4, 6.2, 16.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.4, 16.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[3.4, -1.5], [3.4, -3.4]], 1.4)],
        trees: &[
            [-1149.5, 974.0, 4.5, 14.0],
            [-1155.0, 976.5, 4.5, 13.0],
            [-1137.0, 979.0, 2.5, 11.3],
            [-1125.5, 980.5, 2.0, 6.7],
        ],
        lot: &[
            [-1127.6, 966.2],
            [-1157.0, 969.4],
            [-1154.4, 979.4],
            [-1123.4, 981.0],
            [-1126.0, 971.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "tatnall_st_827",
    storeys: &[[0.0, 2.52]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 2.5, 4.15, 15.4],
        }, // hall
        Section {
            level: 0,
            plan: [4.15, 2.5, 7.2, 6.63],
        }, // living
        Section {
            level: 0,
            plan: [4.15, 6.63, 7.2, 10.27],
        }, // kitchen
        Section {
            level: 0,
            plan: [4.15, 10.27, 7.2, 13.58],
        }, // bed
        Section {
            level: 0,
            plan: [4.15, 13.58, 7.2, 15.4],
        }, // bath
        Section {
            level: 0,
            plan: [7.2, 9.6, 9.1, 15.4],
        }, // laundry
    ],
};
