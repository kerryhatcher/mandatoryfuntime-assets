//! 195 College Street: a white house of 1886 behind a deep porch of fluted Corinthian columns, at the corner of Woodliff Street.
//!
//! Its parts stand one behind another: the front under a hip roof, a middle under a gable, and low wings behind. Sources are
//! in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0147"],
    address: "195 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, the carriage house and the shed, the walks and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The porch: smooth floor near the ground, fluted columns, balcony at its left end, boxes with flowers, front door with glass, tall sashes in pairs",
            known: Known::Seen,
            from: "Photos in a sales listing, looked at only",
        },
        Evidence {
            what: "How many columns there are, and the windows and doors of the sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The hall of two storeys with its gallery and white balusters, white panelling, wide openings to the parlor and behind, mantels, the kitchen with sage green cupboards and an island",
            known: Known::Seen,
            from: "Six photos of a sale listing",
        },
        Evidence {
            what: "The plan: the photos do not show how all the rooms join, so many of the walls, the stair, the upper rooms and the five flats behind, which stay shut, are our own",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The hall of two storeys with its gallery and white balusters, white panelling, wide openings to the parlor and behind, mantels, the kitchen with sage green cupboards and an island",
            known: Known::Seen,
            from: "Six photos of a sale listing",
        },
        Evidence {
            what: "The plan: the photos do not show how all the rooms join, so many of the walls, the stair, the upper rooms and the five flats behind, which stay shut, are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1151.0, -139.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1108.0, -130.0));

const WHITE: u32 = 0xe9e8e2;

pub static HOME: Home = Home {
    at: [-1094.51, -124.37, -104.3],
    floor: 34.1,
    coat: Coat {
        wall: C(WHITE),
        boards: Some(0.16),
        base: C(0x8c5a48),
        trim: C(0xf0efe9),
        shutter: C(0x2a302e),
        roof: C(0x55565a),
        door: C(0xe6e4dc),
    },
    parts: &[
        Part::new([2.3, 4.3, 16.7, 12.4], 7.5, 0.0, Crown::Bare),
        // What the columns carry, with the roof over it.
        Part::new([2.1, 0.2, 16.9, 12.4], 8.4, 0.35, Crown::Hip(12.2))
            .on(7.3)
            .brackets(),
        Part::new([3.1, 12.4, 11.9, 21.3], 8.6, 0.4, Crown::Deep(11.9)),
        Part::new([11.9, 13.6, 16.5, 21.3], 8.6, 0.4, Crown::Wide(11.2)),
        Part::new([5.0, 21.3, 10.6, 31.2], 8.9, 0.1, Crown::Deep(10.4)),
        Part::new([2.6, 21.3, 5.0, 30.6], 8.4, 0.12, Crown::Flat(0.0)),
        Part::new([10.6, 21.3, 15.9, 32.6], 8.4, 0.12, Crown::Flat(0.0)),
        Part::new([5.0, 31.2, 12.1, 36.0], 6.6, 0.3, Crown::Hip(7.6)),
        // The carriage house, and the shed on the side street.
        Part::new([24.7, 46.0, 32.1, 57.7], 6.0, 0.4, Crown::Hip(7.6)),
        Part::new([1.2, 55.6, 8.1, 58.9], 3.25, 0.2, Crown::Wide(4.2)),
    ],
    walls: &[
        (
            On::Front(4.3),
            &[
                hole(Kind::Entrance, &[9.6], 0.7, [0.0, 2.6]).head(Head::Cornice),
                sash(&[4.0, 5.2, 13.8, 15.0], 0.48, [0.5, 2.9]).head(Head::Cornice),
                sash(&[4.0, 5.2, 9.0, 10.2, 13.8, 15.0], 0.48, [4.5, 6.5]),
            ],
        ),
        (
            On::Right(16.7),
            &[
                sash(&[6.0, 7.2, 10.0], 0.48, [0.5, 2.9]).head(Head::Cornice),
                sash(&[6.0, 7.2, 10.0], 0.48, [4.5, 6.5]),
            ],
        ),
        (
            On::Right(16.5),
            &[
                sash(&[15.6, 16.8, 19.2], 0.48, [0.6, 2.9]),
                sash(&[15.6, 16.8, 19.2], 0.48, [4.5, 6.5]),
                sash(&[17.3], 0.4, [8.4, 9.6]),
            ],
        ),
        (
            On::Right(15.9),
            &[
                sash(&[23.0, 25.6, 28.2, 30.8], 0.48, [0.8, 2.7]),
                sash(&[23.0, 25.6, 28.2, 30.8], 0.48, [4.5, 6.4]),
            ],
        ),
        (
            On::Left(2.3),
            &[
                sash(&[9.6, 10.8], 0.48, [0.5, 2.9]).head(Head::Cornice),
                sash(&[9.6, 10.8], 0.48, [4.5, 6.5]),
                hole(Kind::Glazed, &[5.6], 0.5, [0.0, 2.4]),
                hole(Kind::Glazed, &[5.6], 0.5, [3.95, 6.3]),
            ],
        ),
        (
            On::Left(3.1),
            &[
                sash(&[14.2, 16.8, 19.4], 0.48, [0.6, 2.9]),
                sash(&[14.2, 16.8, 19.4], 0.48, [4.5, 6.5]),
            ],
        ),
        (
            On::Left(2.6),
            &[
                sash(&[23.0, 25.6, 28.4], 0.48, [0.8, 2.7]),
                sash(&[23.0, 25.6, 28.4], 0.48, [4.5, 6.4]),
            ],
        ),
        (On::Left(5.0), &[hole(Kind::Glazed, &[33.4], 0.45, [0.4, 2.5])]),
        (
            On::Back(36.0),
            &[
                sash(&[6.8, 10.2], 0.48, [0.9, 2.7]),
                sash(&[6.8, 8.6, 10.2], 0.45, [4.2, 5.9]),
            ],
        ),
        (On::Back(32.6), &[sash(&[14.0], 0.48, [4.5, 6.4])]),
        (
            On::Front(46.0),
            &[
                hole(Kind::Garage, &[26.8, 30.0], 1.2, [0.75, 2.9]),
                sash(&[26.6, 30.2], 0.45, [4.0, 5.4]),
            ],
        ),
        (
            On::Left(24.7),
            &[
                sash(&[49.0, 52.0, 55.0], 0.45, [1.6, 3.0]),
                sash(&[49.0, 52.0, 55.0], 0.45, [4.0, 5.4]),
            ],
        ),
        (On::Front(55.6), &[hole(Kind::Door, &[4.6], 0.5, [0.75, 2.7])]),
    ],
    porches: &[
        Porch {
            deck: [2.1, 0.0, 16.9, 4.3],
            y: [-0.04, 7.3],
            roof: Crown::Bare,
            post: Post::Corinthian(0.34),
            posts: &[
                [2.7, 0.7],
                [5.4, 0.7],
                [8.1, 0.7],
                [10.9, 0.7],
                [13.6, 0.7],
                [16.3, 0.7],
                [2.7, 3.7],
                [16.3, 3.7],
            ],
            steps: &[([9.5, 0.0], On::Front(0.0), 3.0, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        // Open below for a car, with a balcony over it.
        Porch {
            deck: [0.1, 3.6, 2.3, 7.4],
            y: [-0.04, 3.2],
            beam: 0.6,
            over: 0.05,
            post: Post::Corinthian(0.2),
            posts: &[[0.4, 3.9], [0.4, 7.1]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.1, 3.6, 2.3, 7.4],
            y: [3.92, 7.28],
            beam: 1.0,
            over: 0.2,
            post: Post::Corinthian(0.17),
            posts: &[[0.4, 3.9], [0.4, 7.1]],
            rails: &[&[[2.2, 7.3], [0.3, 7.3], [0.3, 3.7], [2.2, 3.7]]],
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.4, 32.2, 5.0, 34.6],
            y: [0.34, 2.8],
            beam: 0.25,
            over: 0.15,
            post: Post::Square(0.09),
            posts: &[[3.6, 32.4], [3.6, 34.4]],
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [10.3, 17.6],
            half: [0.75, 0.4],
            top: 13.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.9, 14.8],
            half: [0.4, 0.6],
            top: 11.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [3.9, 19.0],
            half: [0.4, 0.6],
            top: 11.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [7.6, 26.2],
            half: [0.6, 0.4],
            top: 11.9,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [15.8, 8.6],
            half: [0.4, 0.6],
            top: 11.0,
            ink: C(0x8a4a38),
        },
    ],
    // The boxes with flowers at the edge of the porch.
    lumps: &[
        ([3.4, 0.15, 4.7, 0.5], 0.0, 0.32, C(0xe2dfd4)),
        ([14.3, 0.15, 15.6, 0.5], 0.0, 0.32, C(0xe2dfd4)),
    ],
    urns: &[([7.6, 3.6], 0.0, 0.6), ([11.6, 3.6], 0.0, 0.6)],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[3.0, -1.1], [6.8, -1.1], [6.8, -0.1], [3.0, -0.1]],
            &[[12.4, -1.1], [16.4, -1.1], [16.4, -0.1], [12.4, -0.1]],
        ],
        paved: &[
            (Mat::Concrete, &[[7.0, -2.6], [12.4, -2.6], [11.4, -4.2], [8.2, -4.2]]),
            (Mat::Dirt, &[[3.0, 37.6], [22.0, 37.6], [22.0, 54.0], [3.0, 54.0]]),
            (Mat::RedPaver, &[[2.2, 31.0], [4.8, 31.0], [4.8, 37.4], [2.2, 37.4]]),
        ],
        paths: &[(Mat::Concrete, &[[9.7, -4.0], [9.9, -10.4]], 2.6)],
        shrubs: &[
            ([3.6, -0.7], 0.45, 0.7, Mat::DarkLeaf),
            ([5.0, -0.7], 0.45, 0.7, Mat::DarkLeaf),
            ([13.4, -0.7], 0.45, 0.7, Mat::DarkLeaf),
            ([14.8, -0.7], 0.45, 0.7, Mat::DarkLeaf),
            ([1.2, 9.4], 0.6, 1.3, Mat::DarkLeaf),
            ([1.3, 11.2], 0.6, 1.3, Mat::DarkLeaf),
            ([1.4, 13.2], 0.6, 1.3, Mat::DarkLeaf),
            ([1.4, 15.2], 0.6, 1.3, Mat::DarkLeaf),
            ([1.4, 17.2], 0.6, 1.3, Mat::DarkLeaf),
            ([1.4, 19.2], 0.6, 1.3, Mat::DarkLeaf),
        ],
        walls: &[
            (&[[0.7, 24.6], [0.7, 32.2]], 0.35, 1.0, Mat::Stone),
            (&[[0.7, 34.6], [0.7, 37.6]], 0.35, 1.0, Mat::Stone),
        ],
        trees: &[
            [-1103.5, -151.5, 8.0, 20.9],
            [-1092.0, -127.0, 6.0, 20.5],
            [-1134.5, -134.0, 6.0, 17.8],
            [-1159.0, -130.5, 5.0, 16.3],
            [-1156.0, -117.5, 5.5, 12.7],
            [-1163.0, -139.5, 4.0, 12.4],
            [-1139.0, -142.5, 5.0, 9.4],
            [-1152.5, -121.5, 3.0, 9.3],
            [-1141.0, -115.5, 3.5, 7.0],
            [-1136.0, -115.8, 3.5, 6.7],
            [-1117.0, -148.5, 3.0, 5.5],
            [-1118.5, -142.0, 3.5, 14.0],
        ],
        lot: &[
            [-1097.8, -156.1],
            [-1163.3, -140.6],
            [-1154.7, -110.6],
            [-1090.5, -126.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_195",
    storeys: &[[0.0, 3.55], [3.9, 7.2]],
    trim: C(0xf4f3ef),
    rooms: &[
        Section {
            level: 0,
            plan: [2.3, 4.3, 11.2, 12.4],
        }, // living
        Section {
            level: 0,
            plan: [11.2, 4.3, 16.7, 12.4],
        }, // parlor
        Section {
            level: 0,
            plan: [3.1, 12.4, 8.8, 21.3],
        }, // dining
        Section {
            level: 0,
            plan: [8.8, 12.4, 11.9, 21.3],
        }, // hall
        Section {
            level: 0,
            plan: [11.9, 13.6, 16.5, 21.3],
        }, // study
        Section {
            level: 0,
            plan: [5.0, 21.3, 10.6, 31.2],
        }, // kitchen
        Section {
            level: 1,
            plan: [2.3, 4.3, 11.2, 12.4],
        }, // landing
        Section {
            level: 1,
            plan: [11.2, 4.3, 16.7, 8.6],
        }, // bed
        Section {
            level: 1,
            plan: [11.2, 8.6, 16.7, 12.4],
        }, // bath
        Section {
            level: 1,
            plan: [3.1, 12.4, 8.8, 21.3],
        }, // bed
        Section {
            level: 1,
            plan: [8.8, 12.4, 11.9, 21.3],
        }, // landing
        Section {
            level: 1,
            plan: [11.9, 13.6, 16.5, 21.3],
        }, // bed
        Section {
            level: 1,
            plan: [5.0, 21.3, 10.6, 24.3],
        }, // bath
        Section {
            level: 1,
            plan: [5.0, 24.3, 10.6, 31.2],
        }, // study
    ],
};
