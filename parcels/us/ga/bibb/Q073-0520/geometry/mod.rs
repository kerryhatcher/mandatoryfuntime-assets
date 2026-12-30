//! 718 College Street: a low green cottage of 1900 with half-timbered gables: a deep porch at the left under a clipped gable on bundles of posts, a door under a red awning, a long row of windows, and a small dormer in the big roof.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0520"],
    address: "718 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, timbered gable, posts in bundles, awning, row of five windows, dormer, brick steps; heat pumps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Colors, walk with steps and brick piers, side chimney, ramp and deck behind",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "Roofs, solar panels on the north slope",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The ends of the gables are clipped, which the model leaves out. The carport is left out: no source shows where it stands",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-805.2, 850.3));

pub static HOME: Home = Home {
    at: [-819.52, 843.99, 81.7],
    floor: 36.65,
    coat: Coat {
        wall: C(0xbccaae),
        boards: Some(0.14),
        base: C(0x9a4a38),
        trim: C(0x739a80),
        shutter: C(0x2a302e),
        roof: C(0x66605e),
        door: C(0x5a5a50),
    },
    parts: &[
        Part::new([1.5, 4.5, 15.6, 11.6], 3.1, 0.35, Crown::Wide(6.9)),
        Part::new([1.7, 11.6, 15.4, 22.4], 3.1, 0.35, Crown::Hip(6.2)),
        Part::new([4.6, 22.4, 9.2, 24.4], 2.7, 0.35, Crown::Hip(3.8)),
        Part::new([1.4, -0.1, 7.8, 8.0], 3.0, 0.5, Crown::Deep(5.4))
            .on(2.9)
            .ink(C(0xece6d2)),
        Part::new([10.1, 4.0, 14.5, 4.5], 2.6, 0.3, Crown::Shed(On::Back(0.0), 3.0)),
        Part::new([10.9, 5.3, 12.7, 7.8], 5.4, 0.3, Crown::Deep(6.3)).on(3.4),
    ],
    skins: &[
        Skin(On::Front(-0.1), [1.5, 7.7], [2.88, 3.06], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [2.61, 2.75], [3.0, 3.66], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [3.25, 3.39], [3.0, 4.14], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [3.89, 4.03], [3.0, 4.62], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [4.53, 4.67], [3.0, 5.1], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [5.17, 5.31], [3.0, 4.62], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [5.81, 5.95], [3.0, 4.14], 0.04, C(0x55765f)),
        Skin(On::Front(-0.1), [6.45, 6.59], [3.0, 3.66], 0.04, C(0x55765f)),
    ],
    awnings: &[Awning {
        on: On::Front(4.5),
        span: [7.9, 9.4],
        top: 2.75,
        down: 0.45,
        out: 0.8,
        edge: 0.12,
        ink: C(0x9c2f38),
    }],
    walls: &[
        (On::Front(4.5), &[hole(Kind::Glazed, &[8.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(1.5),
            &[
                sash(&[6.28, 9.82], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[8.05], 0.36, [3.45, 4.55]).panes([3, 2]),
            ],
        ),
        (
            On::Right(15.6),
            &[
                sash(&[6.28, 9.82], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[8.05], 0.36, [3.45, 4.55]).panes([3, 2]),
            ],
        ),
        (
            On::Back(22.4),
            &[sash(&[3.1, 10.68, 13.83], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Left(1.7),
            &[sash(&[13.4, 17.0, 20.6], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Right(15.4),
            &[sash(&[13.4, 17.0, 20.6], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (On::Back(24.4), &[hole(Kind::Glazed, &[6.9], 0.45, [0.0, 2.1])]),
        (On::Left(4.6), &[sash(&[23.4], 0.46, [0.65, 2.35]).panes([3, 2])]),
        (On::Right(9.2), &[sash(&[23.4], 0.46, [0.65, 2.35]).panes([3, 2])]),
        (
            On::Front(4.5),
            &[
                hole(Kind::Glazed, &[4.0], 0.5, [0.0, 2.2]),
                hole(Kind::Glazed, &[5.05], 0.5, [0.0, 2.2]),
            ],
        ),
        (
            On::Front(4.0),
            &[sash(&[10.7, 11.5, 12.3, 13.1, 13.9], 0.33, [0.9, 2.2]).panes([3, 2])],
        ),
        (On::Front(5.3), &[sash(&[11.5, 12.1], 0.27, [4.55, 5.35]).panes([2, 2])]),
    ],
    porches: &[
        Porch {
            deck: [1.6, -0.1, 7.6, 4.5],
            y: [-0.06, 2.5],
            beam: 0.5,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.3),
            posts: &[[1.9, 0.2], [7.3, 0.2], [1.9, 4.4], [7.3, 4.4]],
            rails: &[
                &[[2.1, 0.2], [7.1, 0.2]],
                &[[1.9, 0.4], [1.9, 4.2]],
                &[[7.3, 0.4], [7.3, 4.2]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.1, 24.4, 7.7, 25.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.9, 25.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.3, 8.2],
        half: [0.5, 0.4],
        top: 8.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.6, 3.0], [8.6, -14.1]], 1.7)],
        shrubs: &[
            ([1.8, -0.8], 0.6, 0.7, Mat::DarkLeaf),
            ([2.9, -0.8], 0.6, 0.7, Mat::DarkLeaf),
            ([4.0, -0.8], 0.6, 0.7, Mat::DarkLeaf),
            ([5.1, -0.8], 0.6, 0.7, Mat::DarkLeaf),
            ([6.2, -0.8], 0.6, 0.7, Mat::DarkLeaf),
            ([10.4, 3.2], 0.7, 1.0, Mat::DarkLeaf),
        ],
        fences: &[(&[[-8.7, -4.6], [-4.7, 17.7], [-3.7, 36.7]], 1.6, Fence::Boards)],
        trees: &[
            [-829.0, 862.0, 4.5, 14.7],
            [-802.5, 839.5, 3.0, 14.3],
            [-806.5, 859.0, 2.0, 9.1],
            [-817.5, 859.5, 2.0, 8.7],
            [-794.0, 844.5, 1.5, 7.5],
        ],
        lot: &[
            [-825.3, 836.0],
            [-831.4, 861.2],
            [-828.0, 862.5],
            [-807.0, 860.0],
            [-778.6, 851.6],
            [-783.7, 835.0],
            [-802.7, 836.8],
            [-816.5, 837.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
