//! 1018 Magnolia Street: a gray wooden house of 1890 with two floors, divided into flats. Its deep porch goes round the left corner on white pillars of rough stone, and the red front door stands between two of them.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0302"],
    address: "1018 Magnolia St",
    evidence: &[
        Evidence {
            what: "Roof vent positions within a metre",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Vent sizes and finish",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray boards, white pillars of rough stone, red door with a pane, windows in pairs, porch rail, steps with an iron rail, red chimney",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Tall windows, drive at the right, low rock edge",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Dark roof with a second ridge to the front, three red chimneys, low wing behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch along the front and round the left corner, two floors",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Small gray block house behind, with a level more on its low side",
            known: Known::Seen,
            from: "Photos of the county assessor of 2014; its place is from the county map",
        },
        Evidence {
            what: "Openings on sides hidden from view",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-671.3, 315.0));

pub static HOME: Home = Home {
    at: [-671.55, 303.31, 149.0],
    floor: 19.15,
    coat: Coat {
        wall: C(0x8d8e8c),
        boards: Some(0.14),
        base: C(0xdedcd5),
        trim: C(0xf3f3ef),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0xb0323a),
    },
    parts: &[
        Part::new([0.6, 6.4, 12.8, 15.0], 6.8, 0.35, Crown::Wide(9.3)),
        Part::new([5.0, 3.4, 12.8, 6.4], 6.8, 0.02, Crown::Bare),
        Part::new([0.6, 15.0, 5.8, 22.4], 3.5, 0.35, Crown::Deep(5.0)),
        Part::new([11.49, 32.02, 16.01, 36.88], 3.9, 0.02, Crown::Flat(0.0)),
        Part::new([5.0, 3.4, 12.8, 11.0], 6.8, 0.45, Crown::Hip(9.6)).on(6.6),
    ],
    walls: &[
        (
            On::Back(15.0),
            &[
                sash(&[7.55, 11.05], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.12, 5.18, 8.23, 11.28], 0.46, [4.15, 5.9]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.6),
            &[
                sash(&[7.83, 10.7, 13.57], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[7.83, 10.7, 13.57], 0.46, [4.15, 5.9]).panes([2, 1]),
                sash(&[10.7], 0.36, [7.15, 8.18]).panes([2, 1]),
            ],
        ),
        (
            On::Right(12.8),
            &[
                sash(&[7.83, 10.7, 13.57], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[7.83, 10.7, 13.57], 0.46, [4.15, 5.9]).panes([2, 1]),
                sash(&[10.7], 0.36, [7.15, 8.18]).panes([2, 1]),
            ],
        ),
        (On::Front(3.4), &[hole(Kind::Glazed, &[6.7], 0.48, [0.0, 2.15])]),
        (On::Left(5.0), &[sash(&[4.9], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Right(12.8),
            &[
                sash(&[4.9], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.9], 0.46, [4.15, 5.9]).panes([2, 1]),
            ],
        ),
        (
            On::Back(22.4),
            &[
                hole(Kind::Glazed, &[4.5], 0.45, [0.0, 2.1]),
                sash(&[1.9], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.6),
            &[sash(&[16.85, 20.55], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(5.8),
            &[sash(&[16.85, 20.55], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Front(32.02), &[hole(Kind::Door, &[13.75], 0.42, [-1.69, 0.26])]),
        (
            On::Front(3.4),
            &[
                sash(&[9.4, 11.2], 0.48, [0.5, 2.6]).panes([2, 1]),
                sash(&[6.6, 9.0, 11.4], 0.46, [4.3, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Front(6.4),
            &[
                sash(&[2.2, 3.3], 0.46, [0.5, 2.6]).panes([2, 1]),
                sash(&[2.8], 0.46, [4.3, 6.2]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.2, 12.6, 3.4],
            y: [-0.06, 3.05],
            beam: 0.45,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.27),
            posts: &[
                [0.5, 0.5],
                [4.43, 0.5],
                [8.37, 0.5],
                [12.3, 0.5],
                [0.5, 3.3],
                [12.3, 3.3],
            ],
            rails: &[
                &[[0.7, 0.5], [4.23, 0.5]],
                &[[8.57, 0.5], [12.1, 0.5]],
                &[[0.5, 0.7], [0.5, 3.1]],
                &[[12.3, 0.7], [12.3, 3.1]],
            ],
            steps: &[([6.7, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 3.4, 5.0, 6.4],
            y: [-0.06, 3.05],
            beam: 0.45,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.27),
            posts: &[[0.5, 3.7], [0.5, 6.3]],
            rails: &[&[[0.5, 3.9], [0.5, 6.1]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.7, 22.4, 5.3, 23.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.5, 23.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.6, 11.0],
            half: [0.5, 0.4],
            top: 10.9,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.0, 10.6],
            half: [0.5, 0.4],
            top: 10.7,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.8, 6.0],
            half: [0.5, 0.4],
            top: 10.4,
            ink: C(0x8a4a38),
        },
    ],
    lumps: &[([9.18, 7.69, 9.42, 7.93], 6.6, 9.75, C(0x646769))],
    yard: Yard {
        paved: &[(
            Mat::Concrete,
            &[[13.7, -12.0], [16.0, -12.0], [16.0, 22.0], [13.7, 22.0]],
        )],
        paths: &[(Mat::Concrete, &[[6.7, -1.3], [6.7, -11.45]], 1.5)],
        shrubs: &[
            ([2.2, -0.7], 1.1, 1.8, Mat::DarkLeaf),
            ([3.8, -0.7], 1.1, 1.9, Mat::DarkLeaf),
            ([9.2, -0.7], 1.1, 1.8, Mat::DarkLeaf),
            ([10.8, -0.7], 1.2, 2.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-670.0, 337.0, 4.9, 20.3],
            [-684.5, 305.5, 3.0, 19.0],
            [-654.5, 344.0, 3.0, 15.8],
            [-653.0, 334.5, 7.0, 14.4],
            [-664.0, 343.0, 2.0, 3.2],
        ],
        lot: &[[-661.9, 351.2], [-646.2, 344.0], [-674.7, 298.7], [-688.2, 307.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
