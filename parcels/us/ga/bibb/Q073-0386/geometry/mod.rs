//! 1352 Forsyth St: a pink Queen Anne house with twin gables and a full porch above brick walks.
//!
//! Sources are in `notes/forsyth-houses.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0386"],
    address: "1352 Forsyth St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Twin gables, peach lower story, square posts, dark frames, maroon base and brick walks",
            known: Known::Seen,
            from: "County planning photographs, 2023",
        },
        Evidence {
            what: "Lamp, pickets, front lawn and walks",
            known: Known::Seen,
            from: "Photo of the county assessor of 2019",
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

crate::home_detail!(Vec2::new(-1077.1, 863.6));

pub static HOME: Home = Home {
    at: [-1073.86, 850.02, 167.1],
    floor: 26.89,
    coat: Coat {
        wall: C(0xde9e99),
        boards: Some(0.14),
        base: C(0x7e393d),
        trim: C(0xf7e8c0),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.0, 4.47, 7.0, 22.32], 7.7, 0.35, Crown::Deep(10.9)).brackets(),
        Part::new([7.0, 4.47, 13.1, 22.32], 7.7, 0.35, Crown::Deep(10.7)).brackets(),
    ],
    skins: &[Skin(On::Front(4.47), [1.03, 13.05], [0.02, 3.25], 0.01, C(0xe8b88f))],
    walls: &[
        (
            On::Front(4.47),
            &[
                sash(&[2.5, 5.5], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.0], 0.36, [8.05, 9.15]).panes([2, 1]),
            ],
        ),
        (
            On::Back(22.32),
            &[
                sash(&[2.5, 5.5], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[2.5, 5.5], 0.46, [4.5, 6.45]).panes([2, 1]),
                sash(&[4.0], 0.36, [8.05, 9.15]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                sash(&[5.96, 8.93, 11.91, 14.88, 17.86, 20.83], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.96, 8.93, 11.91, 14.88, 17.86, 20.83], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Front(4.47),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[11.57], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[10.05], 0.36, [8.05, 9.15]).panes([2, 1]),
            ],
        ),
        (
            On::Back(22.32),
            &[
                hole(Kind::Glazed, &[11.57], 0.45, [0.0, 2.1]),
                sash(&[8.53], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[8.53, 11.57], 0.46, [4.5, 6.45]).panes([2, 1]),
                sash(&[10.05], 0.36, [8.05, 9.15]).panes([2, 1]),
            ],
        ),
        (
            On::Right(13.1),
            &[
                sash(&[5.96, 8.93, 11.91, 14.88, 17.86, 20.83], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[5.96, 8.93, 11.91, 14.88, 17.86, 20.83], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.0, 0.0, 13.1, 4.47],
            y: [-0.06, 3.3],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.13),
            posts: &[
                [1.3, 0.3],
                [4.18, 0.3],
                [7.05, 0.3],
                [9.92, 0.3],
                [12.8, 0.3],
                [1.3, 2.34],
                [1.3, 4.37],
                [12.8, 2.34],
                [12.8, 4.37],
            ],
            rails: &[
                &[[1.5, 0.3], [3.97, 0.3]],
                &[[4.38, 0.3], [6.85, 0.3]],
                &[[10.12, 0.3], [12.6, 0.3]],
                &[[1.3, 0.5], [1.3, 2.13]],
                &[[1.3, 2.54], [1.3, 4.17]],
                &[[12.8, 0.5], [12.8, 2.13]],
                &[[12.8, 2.54], [12.8, 4.17]],
            ],
            steps: &[([8.4, 0.0], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.77, 22.32, 12.38, 23.42],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.57, 23.42], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.4, -1.5], [8.4, -8.4]], 1.4)],
        shrubs: &[
            ([2.0, -0.9], 0.7, 1.1, Mat::DarkLeaf),
            ([3.6, -0.9], 0.7, 1.1, Mat::DarkLeaf),
            ([5.2, -0.9], 0.7, 1.1, Mat::DarkLeaf),
            ([6.8, -0.9], 0.7, 1.1, Mat::DarkLeaf),
            ([10.4, -0.9], 0.7, 1.1, Mat::DarkLeaf),
            ([12.0, -0.9], 0.7, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-1075.0, 879.5, 5.5, 22.4],
            [-1071.0, 876.0, 2.5, 16.0],
            [-1086.0, 852.0, 2.0, 12.5],
        ],
        lot: &[[-1076.6, 849.0], [-1087.0, 849.5], [-1078.7, 881.0], [-1068.0, 878.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
