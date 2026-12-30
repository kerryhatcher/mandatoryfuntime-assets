//! 575 College Street: a trim red brick house of 1875 with dark shutters, arched window heads and panels of brick between its floors, and in the middle a square tower over the door, with a row of little windows under a steep red roof.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0234"],
    address: "575 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, cornice, tower with its red pyramid roof, arched door and windows, shutters, brick panels, lamps, double brick steps, clipped shrubs; house in the yard, garage with two doors, carport",
            known: Known::Seen,
            from: "Photo of the county assessor of 2017",
        },
        Evidence {
            what: "Tall hedges at the sidewalk, cypress, red metal roof",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Roofs, large tree behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 35 feet, 40 feet deep",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Place and size of the carport beside the garage, 5.6 by 6.9 m",
            known: Known::Measured,
            from: "Building outlines of the county map of 2022; the county assessor's record says 20 by 20 feet",
        },
        Evidence {
            what: "Heights of the buildings in the yard: trees hide them from the lidar",
            known: Known::Guess,
            from: "",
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
    also: &[Vec2::new(-961.4, 589.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-911.0, 573.2));

pub static HOME: Home = Home {
    at: [-902.29, 575.18, -104.6],
    floor: 36.32,
    coat: Coat {
        wall: C(0xa9523a),
        boards: None,
        base: C(0x9a4632),
        trim: C(0xf3f1ec),
        shutter: C(0x262b2b),
        roof: C(0x9c3a35),
        door: C(0xf0eee8),
    },
    parts: &[
        Part::new([-0.4, 1.3, 10.5, 13.3], 8.6, 0.35, Crown::Hip(11.2)),
        Part::new([-0.2, 13.3, 6.6, 16.4], 3.4, 0.35, Crown::Shed(On::Front(0.0), 4.8)),
        Part::new([-1.74, 56.94, 6.01, 66.1], 2.8, 0.35, Crown::Wide(5.6)).ink(C(0xeceae4)),
        Part::new([-1.07, 25.19, 6.4, 31.87], 5.2, 0.35, Crown::Shed(On::Right(0.0), 6.2)).ink(C(0xeceae4)),
        Part::new([3.6, 0.0, 7.2, 3.8], 9.9, 0.35, Crown::Hip(12.3)),
    ],
    walls: &[
        (
            On::Back(13.3),
            &[
                sash(&[8.55], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[8.55], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.4),
            &[
                sash(&[2.8, 5.8, 8.8, 11.8], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[2.8, 5.8, 8.8, 11.8], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(10.5),
            &[
                sash(&[2.8, 5.8, 8.8, 11.8], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[2.8, 5.8, 8.8, 11.8], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (On::Back(16.4), &[sash(&[1.5, 4.9], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Left(-0.2), &[sash(&[14.85], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (On::Right(6.6), &[sash(&[14.85], 0.46, [0.65, 2.75]).panes([3, 2])]),
        (
            On::Front(56.94),
            &[
                hole(Kind::Garage, &[0.2], 1.25, [-0.66, 1.49]),
                hole(Kind::Garage, &[4.07], 1.25, [-0.66, 1.49]),
            ],
        ),
        (
            On::Front(25.19),
            &[
                sash(&[0.8, 4.53], 0.42, [0.65, 2.2]).panes([3, 2]).shutters(),
                sash(&[0.8, 4.53], 0.42, [3.35, 4.75]).panes([3, 2]).shutters(),
            ],
        ),
        (
            On::Back(31.87),
            &[
                hole(Kind::Glazed, &[4.53], 0.45, [0.0, 2.1]),
                sash(&[0.8], 0.42, [0.65, 2.2]).panes([3, 2]),
                sash(&[0.8, 4.53], 0.42, [3.35, 4.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-1.07),
            &[
                sash(&[26.86, 30.2], 0.42, [0.65, 2.2]).panes([3, 2]),
                sash(&[26.86, 30.2], 0.42, [3.35, 4.75]).panes([3, 2]),
            ],
        ),
        (
            On::Right(6.4),
            &[
                sash(&[26.86, 30.2], 0.42, [0.65, 2.2]).panes([3, 2]),
                sash(&[26.86, 30.2], 0.42, [3.35, 4.75]).panes([3, 2]),
            ],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Arched(3), &[5.4], 0.62, [0.0, 2.35]),
                hole(Kind::Arched(2), &[4.85, 5.95], 0.36, [4.6, 6.5]),
                sash(&[4.0, 4.68, 5.36, 6.04, 6.72], 0.22, [8.75, 9.6]).panes([1, 1]),
            ],
        ),
        (
            On::Front(1.3),
            &[
                sash(&[1.5, 9.0], 0.72, [0.6, 2.9]).panes([2, 2]).shutters(),
                sash(&[1.5, 9.0], 0.72, [4.6, 6.8]).panes([2, 2]).shutters(),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.4, -1.6, 7.4, 0.0],
            y: [-0.06, 2.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.05),
            posts: &[[3.7, -1.3], [7.1, -1.3], [3.7, -0.1], [7.1, -0.1]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.73, 31.87, 5.33, 32.97],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.53, 32.97], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.8, 61.3, 12.4, 68.2],
            y: [-0.7, 1.75],
            beam: 0.2,
            over: 0.3,
            roof: Crown::Deep(2.85),
            post: Post::Square(0.07),
            posts: &[
                [7.0, 61.5],
                [10.7, 61.5],
                [12.2, 61.5],
                [7.0, 64.75],
                [12.2, 64.75],
                [7.0, 68.0],
                [12.2, 68.0],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [0.6, 8.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.5, 8.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.4, -3.2], [5.4, -13.0]], 1.5)],
        shrubs: &[
            ([1.2, -1.0], 1.1, 1.6, Mat::DarkLeaf),
            ([9.4, -1.0], 1.1, 1.6, Mat::DarkLeaf),
            ([5.4, -2.4], 0.6, 0.9, Mat::DarkLeaf),
        ],
        hedges: &[
            (&[[-3.6, -12.6], [3.9, -12.8]], 1.6, 1.9),
            (&[[6.9, -12.9], [11.6, -13.0]], 1.6, 1.9),
        ],
        trees: &[
            [-937.5, 576.0, 3.5, 25.7],
            [-941.0, 576.5, 5.0, 24.8],
            [-940.0, 580.5, 6.0, 25.9],
            [-953.0, 590.5, 6.8, 23.8],
            [-919.5, 583.0, 7.0, 22.3],
            [-931.0, 587.0, 3.0, 20.9],
            [-896.0, 563.0, 2.5, 7.4],
            [-903.6, 577.0, 1.5, 5.9],
        ],
        lot: &[[-892.2, 560.0], [-965.3, 579.6], [-961.0, 595.7], [-887.9, 575.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
