//! 955 Park Place: a sage-green house in the Italian style, said to be of 1840, with a low roof on deep brackets, three windows upstairs and a wide porch on slim square posts.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0038"],
    address: "955 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, cream trim, brackets, chimney, windows, porch, posts, door with lights at its sides and above, flagstone walk, lawn, shrubs, pine, red maple",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Roof with its flat part, low wing behind",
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

crate::home_detail!(Vec2::new(-627.0, 1054.0));

pub static HOME: Home = Home {
    at: [-614.54, 1058.87, -100.6],
    floor: 39.17,
    coat: Coat {
        wall: C(0xb7c1ab),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ead8),
        shutter: C(0x2a302e),
        roof: C(0x5b5d5e),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.9, 2.6, 13.2, 15.2], 6.7, 0.7, Crown::Hip(8.8)).brackets(),
        Part::new([1.0, 15.2, 14.6, 22.2], 2.8, 0.7, Crown::Shed(On::Front(0.0), 4.4)),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15])]),
        (
            On::Left(1.9),
            &[
                sash(&[4.17, 7.32, 10.47, 13.62], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.17, 7.32, 10.47, 13.62], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Right(13.2),
            &[
                sash(&[4.17, 7.32, 10.47, 13.62], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.17, 7.32, 10.47, 13.62], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (On::Front(15.2), &[sash(&[13.9], 0.46, [0.65, 2.45]).panes([3, 2])]),
        (
            On::Back(22.2),
            &[
                hole(Kind::Glazed, &[9.5], 0.45, [0.0, 2.1]),
                sash(&[2.7, 6.1, 12.9], 0.46, [0.65, 2.45]).panes([3, 2]),
            ],
        ),
        (
            On::Left(1.0),
            &[sash(&[16.95, 20.45], 0.46, [0.65, 2.45]).panes([3, 2])],
        ),
        (
            On::Right(14.6),
            &[sash(&[16.95, 20.45], 0.46, [0.65, 2.45]).panes([3, 2])],
        ),
        (
            On::Front(2.6),
            &[
                sash(&[3.8, 6.0, 11.2], 0.5, [0.3, 2.6]).panes([3, 2]),
                sash(&[3.8, 7.6, 11.4], 0.5, [4.1, 5.9]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.0, 0.0, 14.4, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.7,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.09),
            posts: &[
                [1.3, 0.3],
                [3.86, 0.3],
                [6.42, 0.3],
                [7.35, 0.3],
                [9.45, 0.3],
                [11.54, 0.3],
                [14.1, 0.3],
                [1.3, 2.5],
                [14.1, 2.5],
            ],
            steps: &[([8.4, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.7, 22.2, 10.3, 23.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.5, 23.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.8, 10.2],
        half: [0.5, 0.4],
        top: 10.4,
        ink: C(0xa4543c),
    }],
    yard: Yard {
        paths: &[(Mat::Stone, &[[8.4, -1.5], [8.4, -6.65]], 1.5)],
        shrubs: &[
            ([2.4, -1.0], 0.8, 1.0, Mat::DarkLeaf),
            ([4.4, -1.0], 0.8, 1.0, Mat::DarkLeaf),
            ([6.2, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([11.4, -1.0], 0.8, 1.0, Mat::DarkLeaf),
            ([13.2, -1.0], 0.8, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-656.0, 1058.0, 7.0, 24.5],
            [-650.5, 1062.0, 6.5, 25.5],
            [-665.0, 1064.5, 7.0, 23.0],
            [-639.0, 1069.5, 2.5, 23.1],
            [-637.0, 1066.0, 2.0, 21.7],
            [-616.0, 1044.5, 2.0, 20.5],
            [-627.5, 1045.5, 3.5, 20.5],
            [-665.5, 1076.5, 2.5, 19.7],
            [-620.0, 1041.0, 2.5, 19.7],
            [-627.0, 1063.5, 2.5, 15.4],
        ],
        lot: &[[-614.3, 1036.5], [-671.7, 1065.1], [-669.1, 1080.5], [-608.6, 1061.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
