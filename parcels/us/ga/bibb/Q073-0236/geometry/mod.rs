//! 547 College Street: a white house of 1875 with a tall middle under a low metal roof, dark shutters, a long porch on slim columns in pairs up a flight of brick steps, and a flat-topped wing at its left.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0236"],
    address: "547 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, shutters, porch with columns in pairs, door between lights, brick steps with rails, urns, chimneys, shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor of 2015",
        },
        Evidence {
            what: "Wing with three windows side by side, walk, drive, clipped hedge",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Metal roof, low parts behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 28 feet with a wing of 14 feet, porch 10 feet deep",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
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

crate::home_detail!(Vec2::new(-920.8, 539.5));

pub static HOME: Home = Home {
    at: [-909.60, 541.34, -107.3],
    floor: 35.83,
    coat: Coat {
        wall: C(0xf1f0ec),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf7f6f2),
        shutter: C(0x353c3a),
        roof: C(0xa3a9ad),
        door: C(0xf2f1ec),
    },
    parts: &[
        Part::new([3.4, 0.7, 11.9, 14.5], 8.1, 0.35, Crown::Hip(9.8)),
        Part::new([-0.9, 0.7, 3.4, 14.5], 5.2, 0.12, Crown::Flat(0.0)),
        Part::new([-0.9, 14.5, 8.3, 19.6], 4.9, 0.12, Crown::Flat(0.0)),
        Part::new([3.4, 19.6, 8.8, 28.0], 4.1, 0.35, Crown::Hip(5.0)),
    ],
    walls: &[
        (On::Front(0.7), &[hole(Kind::Glazed, &[5.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.5),
            &[
                sash(&[10.05], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[10.05], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(11.9),
            &[
                sash(&[2.42, 5.88, 9.32, 12.78], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[2.42, 5.88, 9.32, 12.78], 0.46, [4.5, 6.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.9),
            &[
                sash(&[2.42, 5.88, 9.32, 12.78], 0.42, [0.65, 2.2]).panes([3, 2]),
                sash(&[2.42, 5.88, 9.32, 12.78], 0.42, [3.35, 4.75]).panes([3, 2]),
            ],
        ),
        (
            On::Back(19.6),
            &[
                sash(&[1.2], 0.42, [0.65, 2.05]).panes([3, 2]),
                sash(&[1.2], 0.42, [3.2, 4.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.9),
            &[
                sash(&[15.78, 18.33], 0.42, [0.65, 2.05]).panes([3, 2]),
                sash(&[15.78, 18.33], 0.42, [3.2, 4.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(8.3),
            &[
                sash(&[15.78, 18.33], 0.42, [0.65, 2.05]).panes([3, 2]),
                sash(&[15.78, 18.33], 0.42, [3.2, 4.45]).panes([3, 2]),
            ],
        ),
        (
            On::Back(28.0),
            &[
                hole(Kind::Glazed, &[7.45], 0.45, [0.0, 2.1]),
                sash(&[4.75], 0.46, [0.65, 2.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(3.4),
            &[sash(&[21.0, 23.8, 26.6], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Right(8.8),
            &[sash(&[21.0, 23.8, 26.6], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Front(0.7),
            &[
                sash(&[7.9, 10.5], 0.52, [0.15, 2.7]).panes([3, 3]).shutters(),
                sash(&[4.9, 7.6, 10.4], 0.5, [5.1, 7.2]).panes([3, 2]).shutters(),
                sash(&[0.2, 1.25, 2.3], 0.44, [0.7, 2.6]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.4, -2.3, 11.9, 0.7],
            y: [-0.06, 4.15],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.11),
            posts: &[
                [3.7, -2.0],
                [6.33, -2.0],
                [8.97, -2.0],
                [11.6, -2.0],
                [3.7, 0.6],
                [11.6, 0.6],
            ],
            rails: &[
                &[[6.53, -2.0], [8.77, -2.0]],
                &[[9.17, -2.0], [11.4, -2.0]],
                &[[3.7, -1.8], [3.7, 0.4]],
                &[[11.6, -1.8], [11.6, 0.4]],
            ],
            steps: &[([5.0, -2.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.65, 28.0, 8.25, 29.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.45, 29.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [8.0, 7.6],
            half: [0.5, 0.4],
            top: 11.3,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.4, 8.0],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.0, -3.8], [5.0, -12.34]], 1.5)],
        shrubs: &[
            ([7.0, -3.1], 0.7, 1.2, Mat::DarkLeaf),
            ([8.3, -3.1], 0.7, 1.2, Mat::DarkLeaf),
            ([9.6, -3.1], 0.7, 1.2, Mat::DarkLeaf),
            ([10.9, -3.1], 0.7, 1.2, Mat::DarkLeaf),
            ([2.6, -1.0], 0.8, 1.8, Mat::DarkLeaf),
            ([0.6, -0.3], 0.7, 1.1, Mat::DarkLeaf),
        ],
        hedges: &[(&[[12.9, -3.0], [12.6, -9.5]], 1.3, 2.2)],
        trees: &[
            [-938.0, 552.0, 6.5, 19.0],
            [-961.5, 544.5, 7.0, 18.1],
            [-955.0, 553.5, 1.5, 18.4],
            [-969.0, 551.5, 7.0, 13.3],
            [-903.5, 542.5, 3.0, 7.0],
            [-935.0, 536.5, 4.0, 7.4],
            [-909.5, 529.5, 2.5, 5.9],
            [-909.0, 533.0, 1.5, 5.1],
        ],
        lot: &[[-901.3, 526.2], [-971.0, 545.1], [-966.7, 560.9], [-897.0, 542.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
