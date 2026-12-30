//! 276 College Street: a house of 1891 in the Queen Anne manner, with a corner tower in tiers, a slate roof and a porch that curves round its other corner.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0206"],
    address: "276 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tower with a row of small windows under its cap, slate, balconies with lattice, bay windows, porch with turned posts, a gable and a round corner, tall chimneys",
            known: Known::Seen,
            from: "Description in Macon Magazine; no straight photo of the front was found",
        },
        Evidence {
            what: "Colour of the walls",
            known: Known::Seen,
            from: "The street front that the game had before, whose source was not noted",
        },
        Evidence {
            what: "The places of doors and windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The plan: articles tell of oak, tiled fireplaces and stained glass, but no plan or photo was found, so walls, doors and stair are our own",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The plan: articles tell of oak, tiled fireplaces and stained glass, but no plan or photo was found, so walls, doors and stair are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1005.3, -26.0), Vec2::new(-982.5, -45.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1010.0, -36.0));

pub static HOME: Home = Home {
    at: [-1024.57, -38.81, 73.5],
    floor: 38.1,
    coat: Coat {
        wall: C(0xb99f7a),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xefe9d6),
        shutter: C(0x3a4438),
        roof: C(0x54585c),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.6, 6.2, 15.0, 16.6], 8.2, 0.4, Crown::Hip(13.7)),
        Part::new([7.2, 4.4, 14.4, 9.0], 8.2, 0.4, Crown::Deep(11.8)),
        Part::new([15.0, 10.4, 18.4, 16.2], 8.0, 0.4, Crown::Wide(10.6)),
        Part::new([3.2, 16.6, 16.6, 19.6], 5.4, 0.2, Crown::Shed(On::Front(0.0), 6.3)),
        Part::new([3.2, 19.6, 8.5, 28.5], 3.2, 0.15, Crown::Flat(0.0)),
        Part::new([8.5, 19.6, 14.0, 25.6], 5.2, 0.2, Crown::Deep(6.2)),
        Part::new([2.3, 38.3, 8.9, 44.2], 2.2, 0.3, Crown::Deep(3.4)),
    ],
    turrets: &[
        // The tower, with its ring of small windows and its cap, and the round corner of the porch.
        Turret {
            middle: [4.0, 4.0],
            r: 3.2,
            sides: 8,
            from: None,
            eaves: 8.6,
            peak: 10.9,
            windows: &[
                (0, [0.6, 2.8]),
                (1, [0.6, 2.8]),
                (7, [0.6, 2.8]),
                (0, [4.5, 6.8]),
                (1, [4.5, 6.8]),
                (7, [4.5, 6.8]),
                (6, [4.5, 6.8]),
            ],
        },
        Turret {
            middle: [4.0, 4.0],
            r: 1.7,
            sides: 8,
            from: Some(9.2),
            eaves: 11.2,
            peak: 13.4,
            windows: &[
                (0, [10.4, 11.0]),
                (1, [10.4, 11.0]),
                (7, [10.4, 11.0]),
                (6, [10.4, 11.0]),
                (2, [10.4, 11.0]),
            ],
        },
        Turret {
            middle: [14.9, 3.4],
            r: 2.6,
            sides: 16,
            from: Some(2.92),
            eaves: 3.25,
            peak: 5.6,
            windows: &[],
        },
    ],
    walls: &[
        (
            On::Front(4.4),
            &[
                hole(Kind::Entrance, &[9.1], 0.5, [0.0, 2.4]),
                hole(Kind::Fixed([3, 3]), &[12.4], 0.8, [0.5, 2.7]),
                sash(&[8.6, 13.0], 0.48, [4.5, 6.7]),
                hole(Kind::Fixed([2, 4]), &[10.8], 0.48, [4.2, 6.5]),
                hole(Kind::Fixed([3, 3]), &[10.8], 0.6, [8.5, 9.7]),
            ],
        ),
        (
            On::Right(15.0),
            &[sash(&[6.9, 9.0], 0.48, [0.6, 2.7]), sash(&[6.9, 9.0], 0.48, [4.5, 6.7])],
        ),
        (
            On::Right(18.4),
            &[
                sash(&[12.15, 14.45], 0.45, [0.6, 2.7]),
                sash(&[12.15, 14.45], 0.45, [4.5, 6.6]),
                hole(Kind::Fixed([3, 2]), &[13.3], 0.45, [8.3, 9.2]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[9.7, 12.3, 14.9], 0.48, [0.6, 2.7]),
                sash(&[9.7, 12.3, 14.9], 0.48, [4.5, 6.7]),
            ],
        ),
        (On::Left(3.2), &[sash(&[21.67, 24.2, 26.73], 0.48, [0.7, 2.5])]),
        (On::Back(28.5), &[sash(&[4.75, 7.05], 0.48, [0.7, 2.5])]),
        (
            On::Back(25.6),
            &[
                hole(Kind::Glazed, &[10.0], 0.48, [0.0, 2.1]),
                sash(&[12.4], 0.48, [0.7, 2.5]),
                sash(&[10.4, 12.4], 0.42, [3.5, 4.8]),
            ],
        ),
        (On::Back(16.6), &[sash(&[4.0, 8.0, 12.0], 0.42, [6.4, 7.7])]),
        (On::Front(38.3), &[hole(Kind::Garage, &[5.6], 1.4, [-0.9, 1.4])]),
    ],
    porches: &[
        Porch {
            deck: [7.2, 0.8, 14.4, 4.4],
            y: [-0.06, 2.9],
            beam: 0.35,
            over: 0.3,
            roof: Crown::Shed(On::Back(0.0), 4.1),
            post: Post::Turned(0.09),
            posts: &[[7.6, 1.1], [10.6, 1.1], [12.4, 1.1]],
            rails: &[&[[10.8, 1.1], [12.2, 1.1]]],
            steps: &[([9.1, 0.8], On::Front(0.0), 2.2, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.4, 0.2, 10.8, 2.2],
            y: [2.95, 2.95],
            beam: 0.3,
            over: 0.25,
            roof: Crown::Deep(4.5),
            floor: Mat::Trim,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.4, 1.6, 17.4, 10.4],
            y: [-0.06, 2.9],
            beam: 0.35,
            over: 0.25,
            roof: Crown::Shed(On::Left(0.0), 4.0),
            post: Post::Turned(0.09),
            posts: &[[17.1, 5.8], [17.1, 8.0], [17.1, 10.1]],
            rails: &[&[[17.1, 6.0], [17.1, 7.8]], &[[17.1, 8.2], [17.1, 9.9]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.8, 9.4],
            half: [0.4, 0.7],
            top: 13.4,
            ink: C(0x8a4636),
        },
        Stack {
            at: [8.4, 12.2],
            half: [0.6, 0.45],
            top: 14.6,
            ink: C(0x8a4636),
        },
        Stack {
            at: [14.0, 15.0],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4636),
        },
        Stack {
            at: [6.0, 16.2],
            half: [0.5, 0.4],
            top: 12.0,
            ink: C(0x8a4636),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[1.0, -0.9], [7.4, -0.9], [7.4, 0.4], [1.0, 0.4]],
            &[[10.8, -1.1], [16.0, -1.1], [16.0, 0.6], [10.8, 0.6]],
        ],
        paved: &[
            (Mat::RedPaver, &[[9.2, 31.0], [14.4, 31.0], [14.4, 36.4], [9.2, 36.4]]),
            (Mat::Concrete, &[[-3.0, -6.0], [-0.8, -6.0], [-0.8, 38.0], [-3.0, 38.0]]),
        ],
        paths: &[
            (Mat::RedPaver, &[[9.1, -1.6], [9.1, -6.4]], 1.7),
            (Mat::RedPaver, &[[8.0, 29.6], [11.0, 31.4]], 1.1),
        ],
        shrubs: &[
            ([2.0, -0.3], 0.55, 0.9, Mat::DarkLeaf),
            ([3.6, -0.4], 0.55, 0.9, Mat::DarkLeaf),
            ([5.2, -0.4], 0.55, 0.9, Mat::DarkLeaf),
            ([12.2, -0.45], 0.5, 0.8, Mat::DarkLeaf),
            ([13.8, -0.45], 0.5, 0.8, Mat::DarkLeaf),
            ([15.2, -0.45], 0.5, 0.8, Mat::DarkLeaf),
        ],
        walls: &[
            (&[[2.1, 31.3], [2.0, 37.6]], 0.3, 1.5, Mat::RedBrick),
            (&[[10.0, 43.7], [14.8, 44.0]], 0.3, 1.5, Mat::RedBrick),
        ],
        coolers: &[[12.4, 29.8], [13.8, 29.6]],
        trees: &[
            [-1030.2, -31.0, 5.5, 18.2],
            [-990.6, -40.4, 2.0, 7.0],
            [-1005.8, -45.2, 1.5, 4.5],
        ],
        lot: &[[-982.7, -55.5], [-1031.8, -40.5], [-1027.5, -22.9], [-977.3, -37.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_276",
    storeys: &[[0.0, 3.4], [3.8, 7.15]],
    trim: C(0x86592f),
    rooms: &[
        Section {
            level: 0,
            plan: [7.2, 4.4, 10.9, 16.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.6, 6.2, 7.2, 11.0],
        }, // parlor
        Section {
            level: 0,
            plan: [0.6, 11.0, 7.2, 16.6],
        }, // dining
        Section {
            level: 0,
            plan: [10.9, 4.4, 14.4, 6.2],
        }, // empty
        Section {
            level: 0,
            plan: [10.9, 6.2, 15.0, 11.2],
        }, // living
        Section {
            level: 0,
            plan: [10.9, 11.2, 15.0, 16.6],
        }, // study
        Section {
            level: 0,
            plan: [15.0, 10.4, 18.4, 16.2],
        }, // den
        Section {
            level: 0,
            plan: [3.2, 16.6, 8.5, 19.6],
        }, // store
        Section {
            level: 0,
            plan: [8.5, 16.6, 16.6, 19.6],
        }, // family
        Section {
            level: 0,
            plan: [8.5, 19.6, 14.0, 25.6],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.2, 4.4, 11.4, 16.6],
        }, // landing
        Section {
            level: 1,
            plan: [0.6, 6.2, 7.2, 11.0],
        }, // bed
        Section {
            level: 1,
            plan: [0.6, 11.0, 7.2, 16.6],
        }, // bed
        Section {
            level: 1,
            plan: [11.4, 4.4, 14.4, 6.2],
        }, // empty
        Section {
            level: 1,
            plan: [11.4, 6.2, 15.0, 11.2],
        }, // bed
        Section {
            level: 1,
            plan: [11.4, 11.2, 15.0, 16.6],
        }, // bath
        Section {
            level: 1,
            plan: [15.0, 10.4, 18.4, 16.2],
        }, // bed
    ],
};
