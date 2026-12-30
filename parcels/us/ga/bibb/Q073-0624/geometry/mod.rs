//! 544 Orange Street: the Lamar House: a white wooden house with six white columns two floors high, a door in the middle, black shutters, and brick steps with iron rails. It is divided into homes now, two lots wide and two deep.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0624", "Q073-0625", "Q073-0626", "Q073-0627"],
    address: "544 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, six columns on square feet, deep plain entablature, door in the middle with a square hood, tall windows with shutters, brick steps with iron rails, wing at the left behind",
            known: Known::Seen,
            from: "Photo of the county assessor of 2021",
        },
        Evidence {
            what: "Two flights of steps with a small brick arch between, lawn, low concrete wall, brick sidewalk",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Pale hipped roof, white strip along the front, vents, machines behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Two halves of 25 feet each, porch of 11 feet, parts behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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

crate::home_detail!(Vec2::new(-738.5, 499.0));

pub static HOME: Home = Home {
    at: [-753.49, 494.36, 74.8],
    floor: 36.50,
    coat: Coat {
        wall: C(0xf0f0ed),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xf7f7f5),
        shutter: C(0x1c1f21),
        roof: C(0xb4b5b2),
        door: C(0x24282a),
    },
    parts: &[
        Part::new([0.4, 4.6, 15.9, 18.0], 9.88, 0.02, Crown::Bare),
        Part::new([0.4, 1.1, 15.9, 18.0], 9.9, 0.35, Crown::Hip(12.4)).on(9.5),
        Part::new([-0.3, 18.0, 18.2, 23.0], 8.9, 0.12, Crown::Flat(0.0)),
        Part::new([0.9, 23.0, 12.6, 28.9], 8.1, 0.35, Crown::Deep(9.3)),
    ],
    lumps: &[
        ([6.95, 4.3, 9.35, 4.6], 3.1, 3.45, C(0xf7f7f5)),
        ([7.0, 4.45, 7.3, 4.6], 0.0, 3.1, C(0xf7f7f5)),
        ([9.0, 4.45, 9.3, 4.6], 0.0, 3.1, C(0xf7f7f5)),
    ],
    walls: &[
        (On::Front(4.6), &[hole(Kind::Glazed, &[8.15], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.4),
            &[
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(15.9),
            &[
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[6.27, 9.62, 12.97, 16.32], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Back(23.0),
            &[
                sash(&[13.92, 16.77], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[13.92, 16.77], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.3),
            &[
                sash(&[19.25, 21.75], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[19.25, 21.75], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(18.2),
            &[
                sash(&[19.25, 21.75], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[19.25, 21.75], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Back(28.9),
            &[
                hole(Kind::Glazed, &[8.21], 0.45, [0.0, 2.1]),
                sash(&[2.36, 5.29, 11.14], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[2.36, 5.29, 8.21, 11.14], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.9),
            &[
                sash(&[24.48, 27.42], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[24.48, 27.42], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(12.6),
            &[
                sash(&[24.48, 27.42], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[24.48, 27.42], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Front(4.6),
            &[
                sash(&[2.3, 5.2, 11.1, 14.0], 0.5, [0.2, 3.0]).panes([3, 3]).shutters(),
                sash(&[2.3, 5.2, 8.15, 11.1, 14.0], 0.48, [5.0, 7.2]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.4, 1.1, 15.9, 4.6],
            y: [-0.06, 9.5],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Doric(0.34),
            posts: &[
                [0.7, 1.4],
                [3.68, 1.4],
                [6.66, 1.4],
                [9.64, 1.4],
                [12.62, 1.4],
                [15.6, 1.4],
                [0.7, 4.5],
                [15.6, 4.5],
            ],
            steps: &[([11.1, 1.1], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.41, 28.9, 9.01, 30.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.21, 30.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.2, 0.2, 6.2, 1.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.2, 0.2], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::RedPaver,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.3, 9.6],
            half: [0.5, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.8, 9.4],
            half: [0.5, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[11.1, -0.4], [11.1, -3.05]], 1.6)],
        shrubs: &[
            ([1.6, -0.55], 0.8, 1.0, Mat::DarkLeaf),
            ([3.2, -0.55], 0.8, 1.0, Mat::DarkLeaf),
            ([8.2, -0.55], 0.8, 1.0, Mat::DarkLeaf),
            ([13.4, -0.55], 0.8, 1.0, Mat::DarkLeaf),
            ([15.0, -0.55], 0.8, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-741.5, 510.5, 2.5, 14.7],
            [-747.5, 513.0, 3.5, 11.9],
            [-725.5, 503.5, 2.5, 7.9],
        ],
        lot: &[[-758.4, 495.9], [-751.9, 516.8], [-707.3, 498.8], [-713.0, 482.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
