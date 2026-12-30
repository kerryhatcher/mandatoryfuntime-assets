//! 273 Orange St: a large grey house of about 1880 with many gables in patterned shingles and lattice, two small hipped dormers, a bay of tall windows at its left and a porch with a rail of round-sawn panels.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0023"],
    address: "273 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Grey boards and shingles, white trim, gable with lattice, dormers, bay, shutters, porch with its pediment, turned posts, rail, brick steps, chimney, iron fence on a low brick wall",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "Brick walk, white flat roofs behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 5 bedrooms and 4 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-948.2, -49.4));

pub static HOME: Home = Home {
    at: [-934.42, -43.69, -106.1],
    floor: 39.46,
    coat: Coat {
        wall: C(0xa7adb3),
        boards: Some(0.14),
        base: C(0x86493a),
        trim: C(0xf3f3ef),
        shutter: C(0xf0f0ec),
        roof: C(0x85888c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 3.0, 16.6, 15.2], 7.2, 0.35, Crown::Hip(12.8)),
        Part::new([1.4, 1.2, 5.6, 3.0], 7.2, 0.12, Crown::Flat(0.0)),
        Part::new([0.6, 15.2, 16.6, 20.4], 6.4, 0.12, Crown::Flat(0.0)),
        Part::new([2.0, 20.4, 10.6, 22.8], 3.4, 0.35, Crown::Shed(On::Front(0.0), 4.6)),
        Part::new([0.9, 1.1, 6.0, 8.0], 7.2, 0.35, Crown::Hip(10.6)).on(6.8),
        Part::new([8.2, 2.9, 14.6, 9.0], 7.2, 0.35, Crown::Deep(12.0)).on(6.8),
        Part::new([3.0, 4.6, 4.6, 7.4], 9.4, 0.2, Crown::Hip(10.6)).on(8.2),
        Part::new([6.4, 5.4, 7.8, 8.4], 10.2, 0.2, Crown::Hip(11.2)).on(8.6),
    ],
    walls: &[
        (On::Front(3.0), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.6),
            &[
                sash(&[4.53, 7.57, 10.62, 13.67], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.53, 7.57, 10.62, 13.67], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Right(16.6),
            &[
                sash(&[4.53, 7.57, 10.62, 13.67], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.53, 7.57, 10.62, 13.67], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.4),
            &[
                sash(&[2.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.1], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (On::Right(5.6), &[sash(&[2.1], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Back(20.4),
            &[
                sash(&[12.1, 15.1], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[12.1, 15.1], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[16.5, 19.1], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[16.5, 19.1], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Right(16.6),
            &[
                sash(&[16.5, 19.1], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[16.5, 19.1], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[6.3], 0.45, [0.0, 2.1]),
                sash(&[3.43, 9.17], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (On::Left(2.0), &[sash(&[21.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(10.6), &[sash(&[21.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Front(3.0),
            &[
                sash(&[10.4, 13.2], 0.5, [0.3, 2.6]),
                sash(&[8.0, 12.2, 14.2], 0.5, [4.3, 6.2]).shutters(),
            ],
        ),
        (
            On::Front(1.2),
            &[sash(&[2.6, 4.4], 0.45, [0.4, 2.8]), sash(&[2.6, 4.4], 0.45, [4.2, 6.4])],
        ),
        (On::Front(2.9), &[hole(Kind::Louvre, &[11.4], 0.6, [8.9, 9.8])]),
    ],
    porches: &[
        Porch {
            deck: [5.6, 0.2, 18.2, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Turned(0.1),
            posts: &[
                [5.9, 0.5],
                [8.9, 0.5],
                [11.9, 0.5],
                [14.9, 0.5],
                [17.9, 0.5],
                [17.9, 2.9],
            ],
            rails: &[
                &[[9.1, 0.5], [11.7, 0.5]],
                &[[12.1, 0.5], [14.7, 0.5]],
                &[[15.1, 0.5], [17.7, 0.5]],
                &[[17.9, 0.7], [17.9, 2.7]],
            ],
            steps: &[([7.6, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.5, 22.8, 7.1, 23.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.3, 23.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [15.2, 12.6],
        half: [0.5, 0.4],
        top: 13.4,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.3], [7.6, -7.7]], 1.8)],
        shrubs: &[
            ([19.8, 0.0], 0.5, 1.15, Mat::DarkLeaf),
            ([18.7, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([17.6, -2.2], 0.5, 0.64, Mat::DarkLeaf),
        ],
        trees: &[
            [-966.5, -56.5, 5.5, 30.1],
            [-965.0, -51.0, 7.0, 28.2],
            [-972.5, -52.5, 3.0, 27.4],
            [-967.5, -41.5, 7.0, 17.4],
            [-946.5, -62.5, 2.5, 15.6],
            [-942.0, -64.5, 2.5, 14.7],
            [-978.0, -40.5, 3.0, 5.7],
        ],
        lot: &[[-938.7, -68.9], [-982.7, -55.5], [-976.1, -33.1], [-931.5, -46.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_273",
    storeys: &[[0.0, 3.15], [3.5, 6.55]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.4, 3.0, 8.8, 15.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.6, 3.0, 6.4, 9.57],
        }, // dining
        Section {
            level: 0,
            plan: [0.6, 9.57, 6.4, 15.2],
        }, // study
        Section {
            level: 0,
            plan: [8.8, 3.0, 16.6, 8.93],
        }, // living
        Section {
            level: 0,
            plan: [8.8, 8.93, 16.6, 11.28],
        }, // half
        Section {
            level: 0,
            plan: [8.8, 11.28, 16.6, 15.2],
        }, // study
        Section {
            level: 0,
            plan: [0.6, 15.2, 16.6, 20.4],
        }, // bed
        Section {
            level: 0,
            plan: [4.3, 20.4, 10.6, 22.8],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.0, 20.4, 4.3, 22.8],
        }, // laundry
        Section {
            level: 0,
            plan: [1.4, 1.2, 5.6, 3.0],
        }, // store
        Section {
            level: 1,
            plan: [6.4, 3.0, 8.8, 13.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.6, 3.0, 6.4, 8.23],
        }, // bed
        Section {
            level: 1,
            plan: [0.6, 8.23, 6.4, 9.92],
        }, // bath
        Section {
            level: 1,
            plan: [0.6, 9.92, 6.4, 15.2],
        }, // bed
        Section {
            level: 1,
            plan: [8.8, 3.0, 16.6, 6.89],
        }, // bed
        Section {
            level: 1,
            plan: [8.8, 6.89, 16.6, 11.27],
        }, // bed
        Section {
            level: 1,
            plan: [8.8, 11.27, 16.6, 12.99],
        }, // bath
        Section {
            level: 1,
            plan: [8.8, 12.99, 16.6, 15.2],
        }, // bath
        Section {
            level: 1,
            plan: [6.4, 13.0, 8.8, 15.2],
        }, // bath
    ],
};
