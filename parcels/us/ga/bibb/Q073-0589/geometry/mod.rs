//! 925 Park Place: a white house in the Greek style at the corner of the park, with square columns two storeys high under a wide bracketed cornice, a red door above a red door, and a curved hedge of box round its lawn.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0589"],
    address: "925 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Walls, columns, cornice with brackets in pairs, balcony with its rail, red doors with panes above, lanterns, black shutters, hedge, steps with cheeks, lawn, roses, crape myrtle",
            known: Known::Seen,
            from: "Street picture of November 2021, looked at only",
        },
        Evidence {
            what: "Low hipped roof within a white rim, brick chimney, wings behind, pool with its brick deck, garden",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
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

crate::home_detail!(Vec2::new(-645.1, 1013.4));

pub static HOME: Home = Home {
    at: [-627.75, 1011.87, -122.1],
    floor: 39.84,
    coat: Coat {
        wall: C(0xf1f0ea),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf9f8f4),
        shutter: C(0x1f2326),
        roof: C(0x7b7f83),
        door: C(0xa3282a),
    },
    parts: &[
        Part::new([0.0, 2.6, 16.4, 14.6], 7.6, 0.35, Crown::Hip(10.2)).brackets(),
        Part::new([0.6, 15.2, 14.2, 30.1], 4.2, 0.35, Crown::Hip(5.8)),
        Part::new([14.2, 18.4, 16.3, 30.7], 3.4, 0.35, Crown::Shed(On::Left(0.0), 4.2)),
        Part::new([5.2, 14.6, 9.6, 15.2], 6.6, 0.12, Crown::Flat(0.0)),
        Part::new([-6.21, 4.38, -1.33, 12.82], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.6),
            &[
                sash(&[1.25, 3.75, 11.3, 14.7], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[1.25, 3.75, 11.3, 14.7], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.1, 7.1, 10.1, 13.1], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[4.1, 7.1, 10.1, 13.1], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Right(16.4),
            &[
                sash(&[4.1, 7.1, 10.1, 13.1], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[4.1, 7.1, 10.1, 13.1], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Front(15.2),
            &[sash(&[2.8, 11.9], 0.46, [0.65, 2.75]).panes([3, 3]).shutters()],
        ),
        (
            On::Back(30.1),
            &[sash(&[2.3, 5.7, 9.1, 12.5], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (
            On::Left(0.6),
            &[sash(&[16.69, 19.67, 22.65, 25.63, 28.61], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (On::Right(14.2), &[sash(&[16.7], 0.46, [0.65, 2.75]).panes([3, 3])]),
        (
            On::Front(18.4),
            &[sash(&[15.25], 0.46, [0.65, 2.75]).panes([3, 3]).shutters()],
        ),
        (On::Back(30.7), &[hole(Kind::Glazed, &[15.25], 0.45, [0.0, 2.1])]),
        (
            On::Right(16.3),
            &[sash(&[19.94, 23.01, 26.09, 29.16], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (On::Front(4.38), &[hole(Kind::Garage, &[-3.77], 1.25, [-0.65, 1.5])]),
        (
            On::Front(2.6),
            &[
                sash(&[2.6, 5.2, 11.2, 13.8], 0.52, [0.2, 2.8]).panes([3, 3]).shutters(),
                sash(&[2.6, 5.2, 11.2, 13.8], 0.52, [4.2, 6.6]).panes([3, 3]).shutters(),
                hole(Kind::Door, &[8.2], 0.55, [3.92, 6.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 16.4, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.24),
            posts: &[
                [0.3, 0.3],
                [2.93, 0.3],
                [5.57, 0.3],
                [7.15, 0.3],
                [9.25, 0.3],
                [10.83, 0.3],
                [13.47, 0.3],
                [16.1, 0.3],
                [0.3, 2.5],
                [16.1, 2.5],
            ],
            rails: &[
                &[[0.5, 0.3], [2.73, 0.3]],
                &[[3.13, 0.3], [5.37, 0.3]],
                &[[5.77, 0.3], [6.95, 0.3]],
                &[[9.45, 0.3], [10.63, 0.3]],
                &[[11.03, 0.3], [13.27, 0.3]],
                &[[13.67, 0.3], [15.9, 0.3]],
                &[[0.3, 0.5], [0.3, 2.3]],
                &[[16.1, 0.5], [16.1, 2.3]],
            ],
            steps: &[([8.2, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.45, 30.7, 16.05, 31.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([15.25, 31.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.6, 7.6],
        half: [0.5, 0.4],
        top: 11.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.2, -1.5], [8.2, -5.9]], 2.0)],
        shrubs: &[
            ([1.6, -1.2], 0.7, 0.9, Mat::DarkLeaf),
            ([3.4, -1.2], 0.7, 0.9, Mat::DarkLeaf),
            ([5.2, -1.2], 0.7, 0.9, Mat::DarkLeaf),
            ([11.2, -1.2], 0.7, 0.9, Mat::DarkLeaf),
            ([13.0, -1.2], 0.7, 0.9, Mat::DarkLeaf),
            ([14.8, -1.2], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-657.5, 1030.5, 3.5, 10.9],
            [-643.5, 997.5, 4.5, 7.5],
            [-640.0, 997.5, 4.8, 6.8],
            [-662.0, 1022.5, 3.0, 5.3],
            [-665.0, 1019.5, 3.5, 6.8],
        ],
        lot: &[[-620.5, 1016.4], [-635.4, 990.1], [-670.0, 1019.4], [-651.9, 1040.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
