//! 1390 Forsyth St: a two-story white corner house with a wraparound porch and brick base.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0389"],
    address: "1390 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tall chimney, side gable, paired windows, raised base and returning porch",
            known: Known::Seen,
            from: "November 2025 county packet for 1408",
        },
        Evidence {
            what: "Dormer, front steps, porch gable and hedge",
            known: Known::Seen,
            from: "Photo of the county assessor of 2023",
        },
        Evidence {
            what: "Roof height from unclassified returns",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Unseen openings, exact post spacing, planting sizes and hidden roof junctions",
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

crate::home_detail!(Vec2::new(-1132.4, 867.5));

pub static HOME: Home = Home {
    at: [-1131.69, 853.81, 166.8],
    floor: 24.30,
    coat: Coat {
        wall: C(0xf3f2ec),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 3.8, 8.44, 19.6], 7.55, 0.35, Crown::Hip(10.3)).brackets(),
        Part::new([0.0, 19.6, 8.44, 23.79], 3.3, 0.35, Crown::Hip(4.65)),
    ],
    walls: &[
        (
            On::Front(3.8),
            &[
                hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15]),
                sash(&[1.41, 7.03], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Back(19.6),
            &[sash(&[1.41, 4.22, 7.03], 0.46, [4.5, 6.45]).panes([2, 2])],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[5.38, 8.54, 11.7, 14.86, 18.02], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[5.38, 8.54, 11.7, 14.86, 18.02], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(8.44),
            &[
                sash(&[5.38, 8.54, 11.7, 14.86, 18.02], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[11.43, 14.7, 17.97], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Back(23.79),
            &[
                hole(Kind::Glazed, &[4.22], 0.45, [0.0, 2.1]),
                sash(&[1.41, 7.03], 0.46, [0.65, 2.55]).panes([2, 2]),
            ],
        ),
        (On::Left(0.0), &[sash(&[21.7], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Right(8.44), &[sash(&[21.7], 0.46, [0.65, 2.55]).panes([2, 2])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.77, 10.3, 3.8],
            y: [-0.06, 3.2],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.13, 0.75),
            posts: &[
                [0.3, 1.07],
                [2.35, 1.07],
                [4.45, 1.07],
                [5.15, 1.07],
                [7.57, 1.07],
                [10.0, 1.07],
                [0.3, 3.7],
                [10.0, 3.7],
            ],
            rails: &[
                &[[0.5, 1.07], [2.15, 1.07]],
                &[[5.35, 1.07], [7.37, 1.07]],
                &[[7.78, 1.07], [9.8, 1.07]],
                &[[0.3, 1.27], [0.3, 3.5]],
                &[[10.0, 1.27], [10.0, 3.5]],
            ],
            steps: &[([3.4, 0.77], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.44, 3.8, 10.3, 9.8],
            y: [-0.06, 3.2],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.13, 0.75),
            posts: &[[10.0, 4.1], [10.0, 6.9], [10.0, 9.7], [8.74, 9.5]],
            rails: &[
                &[[10.0, 4.3], [10.0, 6.7]],
                &[[10.0, 7.1], [10.0, 9.5]],
                &[[8.94, 9.5], [9.8, 9.5]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.42, 23.79, 5.02, 24.89],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.22, 24.89], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [7.25, 12.0],
        half: [0.5, 0.4],
        top: 11.1,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.4, -0.73], [3.4, -10.88]], 1.4)],
        coolers: &[[-1.1, 11.6], [-1.2, 12.9], [-2.0, 14.4]],
        trees: &[
            [-1121.5, 885.0, 7.0, 14.4],
            [-1130.0, 853.5, 3.0, 6.8],
            [-1128.5, 863.5, 2.0, 8.0],
            [-1129.5, 858.0, 2.0, 8.2],
        ],
        lot: &[[-1129.0, 851.3], [-1140.4, 851.8], [-1127.7, 891.7], [-1118.5, 889.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
