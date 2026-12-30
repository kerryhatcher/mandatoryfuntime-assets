//! 1147 Adams St: a white house of 1900 with a broad porch on fluted columns with leafy heads, a deck with a balustrade on its roof, white steps between hedges and a walk of large flat stones.
//!
//! Sources are in `notes/adams-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0387"],
    address: "1147 Adams St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, porch, columns, balustrades, steps, door, windows, gables, hedges, walk, chimneys and the back with its patio",
            known: Known::Seen,
            from: "Photos of a sales listing, looked at only",
        },
        Evidence {
            what: "A stair with landings and a stained-glass window, arches, pine floors, many white mantels, a grey-green kitchen with an island and claw-foot tubs",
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

crate::home_detail!(Vec2::new(-1295.0, 1334.2));

pub static HOME: Home = Home {
    at: [-1287.10, 1339.92, -91.0],
    floor: 32.00,
    coat: Coat {
        wall: C(0xf3f2ee),
        boards: Some(0.14),
        base: C(0xb9b6ae),
        trim: C(0xf6f5f1),
        shutter: C(0x2a302e),
        roof: C(0x63666b),
        door: C(0x202226),
    },
    parts: &[
        Part::new([0.0, 1.95, 11.3, 13.5], 6.9, 0.35, Crown::Hip(11.2)),
        Part::new([0.0, 13.5, 11.3, 18.5], 2.3, 0.35, Crown::Shed(On::Back(0.0), 3.6)),
        Part::new([11.3, 8.5, 14.2, 13.5], 6.7, 0.35, Crown::Shed(On::Right(0.0), 8.6)),
        Part::new([11.3, 13.5, 14.2, 21.1], 2.4, 0.35, Crown::Deep(3.8)),
        Part::new([2.2, 1.9, 7.0, 9.0], 6.9, 0.4, Crown::Deep(10.7)).on(6.6),
    ],
    walls: &[
        (On::Front(1.95), &[hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15])]),
        (On::Back(13.5), &[sash(&[1.41, 4.24, 7.06, 9.89], 0.46, [4.2, 6.15])]),
        (
            On::Left(0.0),
            &[
                sash(&[3.39, 6.28, 9.17, 12.06], 0.46, [0.65, 2.75]),
                sash(&[3.39, 6.28, 9.17, 12.06], 0.46, [4.2, 6.15]),
            ],
        ),
        (On::Right(11.3), &[sash(&[3.55, 6.75], 0.46, [0.65, 2.75])]),
        (On::Back(18.5), &[sash(&[1.41, 4.24, 7.06, 9.89], 0.42, [0.65, 1.95])]),
        (On::Left(0.0), &[sash(&[14.75, 17.25], 0.42, [0.65, 1.95])]),
        (On::Front(8.5), &[sash(&[12.75], 0.46, [0.65, 2.55])]),
        (On::Back(13.5), &[sash(&[12.75], 0.46, [4.1, 5.85])]),
        (
            On::Right(14.2),
            &[
                sash(&[9.75, 12.25], 0.46, [0.65, 2.55]),
                sash(&[9.75, 12.25], 0.46, [4.1, 5.85]),
            ],
        ),
        (On::Back(21.1), &[hole(Kind::Glazed, &[12.75], 0.45, [0.0, 2.1])]),
        (On::Left(11.3), &[sash(&[19.8], 0.42, [0.65, 2.05])]),
        (On::Right(14.2), &[sash(&[15.4, 19.2], 0.42, [0.65, 2.05])]),
        (
            On::Front(1.95),
            &[
                sash(&[2.0, 4.2], 0.5, [0.3, 2.6]),
                sash(&[4.1, 5.1], 0.44, [4.2, 6.3]),
                sash(&[8.84], 0.42, [4.4, 6.1]),
            ],
        ),
        (On::Front(1.9), &[hole(Kind::Louvre, &[4.6], 0.4, [8.2, 9.2])]),
    ],
    porches: &[
        Porch {
            deck: [-0.1, -0.6, 11.4, 1.95],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[
                [0.2, -0.3],
                [2.92, -0.3],
                [5.65, -0.3],
                [8.38, -0.3],
                [11.1, -0.3],
                [0.2, 1.85],
                [11.1, 1.85],
            ],
            rails: &[
                &[[0.4, -0.3], [2.72, -0.3]],
                &[[3.13, -0.3], [5.45, -0.3]],
                &[[8.57, -0.3], [10.9, -0.3]],
                &[[0.2, -0.1], [0.2, 1.65]],
                &[[11.1, -0.1], [11.1, 1.65]],
            ],
            crest: &[&[[0.05, 1.85], [0.05, -0.45], [11.25, -0.45], [11.25, 1.85]]],
            steps: &[([7.2, -0.6], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.3, 1.0, 13.4, 8.5],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[[11.6, 1.3], [13.1, 1.3], [13.1, 3.67], [13.1, 6.03], [13.1, 8.4]],
            rails: &[
                &[[11.8, 1.3], [12.9, 1.3]],
                &[[13.1, 1.5], [13.1, 3.47]],
                &[[13.1, 3.87], [13.1, 5.83]],
                &[[13.1, 6.23], [13.1, 8.2]],
            ],
            crest: &[&[[11.45, 8.4], [11.45, 1.15], [13.25, 1.15], [13.25, 8.4]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.95, 21.1, 13.55, 22.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.75, 22.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.0, 6.2],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x57504c),
        },
        Stack {
            at: [9.6, 9.0],
            half: [0.5, 0.4],
            top: 11.8,
            ink: C(0x57504c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[0.0, 18.8], [8.2, 18.8], [8.2, 23.6], [0.0, 23.6]])],
        paths: &[(Mat::Stone, &[[7.2, -2.1], [7.2, -18.0]], 2.0)],
        shrubs: &[
            ([0.6, -1.5], 0.8, 1.2, Mat::DarkLeaf),
            ([2.1, -1.5], 0.8, 1.2, Mat::DarkLeaf),
            ([3.6, -1.5], 0.8, 1.2, Mat::DarkLeaf),
            ([5.0, -1.5], 0.8, 1.2, Mat::DarkLeaf),
            ([9.4, -1.5], 0.8, 1.2, Mat::DarkLeaf),
            ([10.8, -1.5], 0.8, 1.2, Mat::DarkLeaf),
        ],
        fences: &[(&[[13.6, 38.7], [-1.4, 38.9]], 1.6, Fence::Boards)],
        walls: &[(&[[10.5, 32.7], [0.5, 32.9]], 0.3, 0.6, Mat::RedBrick)],
        trees: &[
            [-1278.5, 1343.0, 7.0, 24.2],
            [-1322.0, 1333.5, 7.0, 19.8],
            [-1313.5, 1339.0, 6.5, 17.2],
            [-1292.5, 1342.5, 2.5, 18.4],
            [-1311.0, 1338.0, 2.5, 18.9],
        ],
        lot: &[
            [-1278.0, 1325.5],
            [-1330.7, 1325.0],
            [-1330.1, 1343.1],
            [-1277.9, 1343.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "adams_st_1147",
    storeys: &[[0.0, 3.3], [3.65, 6.45]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.8, 1.95, 8.2, 13.5],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 1.95, 5.8, 8.47],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 8.47, 5.8, 13.5],
        }, // study
        Section {
            level: 0,
            plan: [8.2, 1.95, 11.3, 7.42],
        }, // dining
        Section {
            level: 0,
            plan: [8.2, 7.42, 11.3, 9.11],
        }, // half
        Section {
            level: 0,
            plan: [8.2, 9.11, 11.3, 13.5],
        }, // study
        Section {
            level: 0,
            plan: [11.3, 8.5, 14.2, 13.5],
        }, // kitchen
        Section {
            level: 1,
            plan: [5.8, 1.95, 8.2, 11.3],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 1.95, 5.8, 6.93],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 6.93, 5.8, 8.47],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 8.47, 5.8, 13.5],
        }, // bed
        Section {
            level: 1,
            plan: [8.2, 1.95, 11.3, 4.54],
        }, // bath
        Section {
            level: 1,
            plan: [8.2, 4.54, 11.3, 9.26],
        }, // bed
        Section {
            level: 1,
            plan: [8.2, 9.26, 11.3, 13.5],
        }, // study
        Section {
            level: 1,
            plan: [11.3, 8.5, 14.2, 13.5],
        }, // bed
        Section {
            level: 1,
            plan: [5.8, 11.3, 8.2, 13.5],
        }, // bath
    ],
};
