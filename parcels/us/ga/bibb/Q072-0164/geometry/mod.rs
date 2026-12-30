//! 244 College Street: a house of red painted brick from 1908 with a red hip roof, on the corner of Bond Street.
//!
//! The front looks over College Street and the long right side over Bond Street, where the photo was taken from. Sources are
//! in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0164"],
    address: "244 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridge and chimneys, the flat roofs over the front and the left side, the pool and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The side to Bond Street: colours, windows with keyed lintels, arched windows, portico, terrace and ramp",
            known: Known::Seen,
            from: "Photo of 2019, University of North Florida, historical_architecture_main/7624",
        },
        Evidence {
            what: "That the porch to College Street has two storeys: its roof is as high as the eaves",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Posts, doors and windows of the front to College Street, the left side and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1036.0, -104.0));

pub static HOME: Home = Home {
    at: [-1051.0, -109.0, 73.9],
    floor: 35.05,
    coat: Coat {
        wall: C(0x9a2f2a),
        boards: None,
        base: C(0x8a2a26),
        trim: C(0xeeece4),
        shutter: C(0x2a302e),
        roof: C(0x7d3431),
        door: C(0x2b2320),
    },
    parts: &[
        Part::new([2.4, 5.2, 16.7, 23.1], 7.4, 0.55, Crown::Hip(11.05)).brackets(),
        Part::new([0.8, 14.8, 2.4, 22.0], 6.8, 0.1, Crown::Flat(0.0)),
        Part::new([2.4, 23.1, 4.6, 24.4], 3.0, 0.15, Crown::Shed(On::Front(0.0), 3.5)),
        Part::new([11.9, 23.1, 15.3, 24.9], 3.0, 0.15, Crown::Shed(On::Front(0.0), 3.6)),
    ],
    walls: &[
        (
            On::Right(16.7),
            &[
                sash(&[7.2, 10.0, 12.5, 15.7, 18.3, 20.9], 0.5, [4.55, 6.45]).head(Head::Keyed),
                hole(Kind::Arched(3), &[8.5, 19.6], 1.35, [0.55, 2.0]).head(Head::Keyed),
                hole(Kind::Entrance, &[13.2], 0.5, [0.0, 2.25]),
            ],
        ),
        (
            On::Front(5.2),
            &[
                hole(Kind::Entrance, &[9.55], 0.5, [0.0, 2.25]),
                sash(&[4.6, 6.9, 12.2, 14.5], 0.5, [0.6, 2.6]).head(Head::Keyed),
                hole(Kind::Glazed, &[9.55], 0.5, [3.72, 5.95]),
                sash(&[4.6, 6.9, 12.2, 14.5], 0.5, [4.55, 6.35]),
            ],
        ),
        (
            On::Left(2.4),
            &[
                sash(&[7.2, 10.2, 13.2], 0.5, [0.6, 2.6]).head(Head::Keyed),
                sash(&[7.2, 10.2, 13.2], 0.5, [4.55, 6.45]).head(Head::Keyed),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[16.0, 17.6, 19.2, 20.8], 0.45, [0.8, 2.6]),
                sash(&[16.0, 17.6, 19.2, 20.8], 0.45, [4.4, 6.2]),
            ],
        ),
        (
            On::Back(23.1),
            &[
                sash(&[6.4, 8.4, 10.4], 0.5, [0.9, 2.6]),
                sash(&[4.6, 7.2, 9.8, 13.2, 15.3], 0.5, [4.55, 6.45]),
            ],
        ),
        (On::Back(24.9), &[hole(Kind::Glazed, &[13.6], 0.45, [0.0, 2.1])]),
    ],
    porches: &[
        Porch {
            deck: [2.7, 1.2, 16.4, 5.2],
            y: [-0.06, 3.1],
            beam: 0.35,
            over: 0.1,
            post: Post::Doric(0.19),
            posts: &[
                [3.0, 1.5],
                [5.6, 1.5],
                [8.2, 1.5],
                [10.9, 1.5],
                [13.5, 1.5],
                [16.1, 1.5],
            ],
            rails: &[
                &[[3.2, 1.5], [5.4, 1.5]],
                &[[5.8, 1.5], [8.0, 1.5]],
                &[[11.1, 1.5], [13.3, 1.5]],
                &[[13.7, 1.5], [15.9, 1.5]],
                &[[2.9, 5.1], [2.9, 1.7]],
                &[[16.2, 1.7], [16.2, 5.1]],
            ],
            steps: &[([9.55, 1.2], On::Front(0.0), 2.4, Mat::Concrete)],
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.7, 1.2, 16.4, 5.2],
            y: [3.68, 6.75],
            beam: 0.5,
            over: 0.35,
            post: Post::Doric(0.16),
            posts: &[
                [3.0, 1.5],
                [5.6, 1.5],
                [8.2, 1.5],
                [10.9, 1.5],
                [13.5, 1.5],
                [16.1, 1.5],
            ],
            rails: &[&[[2.9, 5.1], [2.9, 1.5], [16.2, 1.5], [16.2, 5.1]]],
            ..Porch::EMPTY
        },
        // The portico on Bond Street, between two halves of a terrace.
        Porch {
            deck: [16.7, 9.9, 18.9, 16.5],
            y: [-0.06, 3.0],
            beam: 0.55,
            over: 0.3,
            post: Post::Doric(0.17),
            posts: &[[18.6, 10.2], [18.6, 12.0], [18.6, 14.4], [18.6, 16.2]],
            steps: &[([18.9, 13.2], On::Right(0.0), 2.0, Mat::Stone)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [16.7, 4.6, 18.5, 9.9],
            y: [-0.06, 3.0],
            roof: Crown::Bare,
            rails: &[&[[16.8, 4.7], [18.4, 4.7], [18.4, 8.5]]],
            ramps: &[([19.15, 3.4], [19.15, 8.6], 1.2)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [18.5, 8.6, 19.8, 9.9],
            y: [-0.06, 3.0],
            roof: Crown::Bare,
            rails: &[&[[19.7, 8.7], [19.7, 9.8]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [16.7, 16.5, 18.5, 22.9],
            y: [-0.06, 3.0],
            roof: Crown::Bare,
            rails: &[&[[18.4, 16.6], [18.4, 22.8], [16.8, 22.8]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [16.2, 14.1],
            half: [0.35, 0.6],
            top: 11.5,
            ink: C(0x9a3a32),
        },
        Stack {
            at: [13.4, 22.7],
            half: [0.6, 0.35],
            top: 11.5,
            ink: C(0x9a3a32),
        },
        Stack {
            at: [5.9, 22.7],
            half: [0.6, 0.35],
            top: 11.3,
            ink: C(0x9a3a32),
        },
        Stack {
            at: [5.8, 6.2],
            half: [0.6, 0.35],
            top: 11.3,
            ink: C(0x9a3a32),
        },
        Stack {
            at: [12.9, 6.2],
            half: [0.6, 0.35],
            top: 11.3,
            ink: C(0x9a3a32),
        },
    ],
    yard: Yard {
        beds: &[
            &[[19.9, 5.0], [19.9, 11.6], [21.0, 11.6], [21.0, 5.0]],
            &[[18.6, 14.8], [18.6, 22.6], [20.2, 22.6], [20.2, 14.8]],
        ],
        paved: &[
            (Mat::Concrete, &[[-10.5, 2.3], [-11.0, 25.4], [-4.9, 25.8], [-4.7, 2.6]]),
            (Mat::Water, &[[-9.3, 3.4], [-10.0, 24.1], [-6.3, 24.2], [-5.8, 3.6]]),
            (Mat::RedPaver, &[[0.5, 25.1], [0.4, 31.7], [10.6, 31.7], [10.5, 25.1]]),
            (Mat::Concrete, &[[10.9, 25.4], [11.0, 31.8], [18.4, 31.9], [18.4, 25.1]]),
        ],
        paths: &[(Mat::Concrete, &[[9.1, -8.2], [9.0, -1.2]], 2.4)],
        shrubs: &[
            ([20.4, 10.8], 0.5, 1.5, Mat::DarkLeaf),
            ([20.4, 9.2], 0.45, 0.9, Mat::DarkLeaf),
            ([19.4, 17.4], 0.5, 0.9, Mat::DarkLeaf),
            ([19.5, 15.6], 0.5, 1.5, Mat::DarkLeaf),
            ([19.4, 19.4], 0.5, 0.8, Mat::DarkLeaf),
            ([-14.8, 6.8], 0.9, 2.4, Mat::DarkLeaf),
            ([-14.9, 9.7], 0.9, 2.4, Mat::DarkLeaf),
            ([-14.9, 12.6], 0.9, 2.3, Mat::DarkLeaf),
            ([-15.0, 15.6], 0.9, 2.4, Mat::DarkLeaf),
            ([-15.0, 18.5], 0.9, 2.3, Mat::DarkLeaf),
            ([-15.1, 21.4], 0.9, 2.4, Mat::DarkLeaf),
        ],
        walls: &[(
            &[
                [0.2, 22.3],
                [0.1, 20.5],
                [-1.4, 18.5],
                [-1.7, 16.2],
                [-1.2, 14.2],
                [-1.9, 12.9],
                [-3.1, 12.5],
                [-5.6, 12.8],
            ],
            0.6,
            0.8,
            Mat::Cream,
        )],
        coolers: &[[8.1, 25.9]],
        trees: &[
            [-1046.0, -126.0, 3.5, 7.9],
            [-1050.0, -124.5, 3.5, 7.5],
            [-1021.0, -128.5, 3.0, 6.3],
            [-1021.5, -121.0, 3.2, 5.9],
            [-1023.5, -125.5, 3.2, 5.9],
            [-1009.0, -123.5, 2.5, 4.2],
        ],
        lot: &[
            [-1053.6, -124.5],
            [-1012.0, -137.3],
            [-1006.6, -121.0],
            [-1020.0, -116.8],
            [-1014.4, -99.8],
            [-1043.7, -90.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
