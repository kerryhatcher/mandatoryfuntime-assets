//! 655 College Street: a stucco house of 1927 that looks to Spain: its porch has a curved parapet over a tall arch with half-round brick steps before it. A pool lies behind.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0326"],
    address: "655 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Rough gray stucco, porch with its curved parapet and arch, half-round steps, white brackets, chimney; pool, glass doors at the back",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "White roof of the porch, pool",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Pool of 16 by 32 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The arches between the piers are drawn as a deep beam. The metal carport and the wooden shed are left out: no source shows where they stand",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-879.9, 715.0));

pub static HOME: Home = Home {
    at: [-870.12, 715.31, -105.0],
    floor: 40.28,
    coat: Coat {
        wall: C(0x9b9383),
        boards: None,
        base: C(0x8c8475),
        trim: C(0xf2f0e9),
        shutter: C(0x2a302e),
        roof: C(0x67696d),
        door: C(0x2c2a28),
    },
    parts: &[
        Part::new([-0.9, 2.8, 8.0, 20.5], 6.2, 0.35, Crown::Hip(8.7)).brackets(),
        Part::new([-0.8, -0.6, 7.9, -0.3], 4.15, 0.03, Crown::Flat(0.0)).on(3.55),
        Part::new([3.4, -0.6, 7.4, -0.3], 4.6, 0.03, Crown::Flat(0.0)).on(4.1),
        Part::new([4.2, -0.6, 6.6, -0.3], 4.95, 0.03, Crown::Flat(0.0)).on(4.55),
    ],
    walls: &[
        (On::Front(2.8), &[hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.5),
            &[
                hole(Kind::Glazed, &[3.55], 0.45, [0.0, 2.1]),
                sash(&[0.58, 6.52], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[0.58, 3.55, 6.52], 0.46, [3.85, 5.6]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.9),
            &[
                sash(&[4.27, 7.22, 10.18, 13.12, 16.07, 19.02], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.27, 7.22, 10.18, 13.12, 16.07, 19.02], 0.46, [3.85, 5.6]).panes([3, 2]),
            ],
        ),
        (
            On::Right(8.0),
            &[
                sash(&[4.27, 7.22, 10.18, 13.12, 16.07, 19.02], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.27, 7.22, 10.18, 13.12, 16.07, 19.02], 0.46, [3.85, 5.6]).panes([3, 2]),
            ],
        ),
        (
            On::Front(2.8),
            &[
                sash(&[1.4], 0.8, [0.5, 2.5]).panes([4, 3]),
                sash(&[1.0, 3.6, 6.2], 0.45, [4.6, 5.9]).panes([3, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [-0.8, -0.6, 7.9, 2.8],
            y: [-0.06, 2.7],
            beam: 0.9,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.5),
            posts: &[[-0.5, -0.3], [3.55, -0.3], [7.6, -0.3], [-0.5, 2.7], [7.6, 2.7]],
            steps: &[([5.4, -0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.75, 20.5, 4.35, 21.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.55, 21.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [-0.4, 7.4],
        half: [0.5, 0.4],
        top: 10.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[
            (Mat::Concrete, &[[0.3, 22.4], [8.2, 22.4], [8.2, 36.0], [0.3, 36.0]]),
            (Mat::Water, &[[1.9, 24.3], [6.8, 24.3], [6.8, 34.0], [1.9, 34.0]]),
        ],
        paths: &[(Mat::RedPaver, &[[5.4, -2.1], [5.4, -17.29]], 2.4)],
        shrubs: &[
            ([-0.4, -1.4], 0.9, 1.1, Mat::DarkLeaf),
            ([1.2, -1.4], 0.9, 1.1, Mat::DarkLeaf),
            ([2.8, -1.4], 0.9, 1.1, Mat::DarkLeaf),
            ([8.6, -1.0], 1.0, 2.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-860.0, 709.0, 7.0, 14.5],
            [-917.5, 718.0, 2.0, 13.5],
            [-917.5, 727.0, 5.0, 9.7],
            [-917.0, 722.5, 1.5, 12.5],
        ],
        lot: &[[-855.5, 702.7], [-920.9, 718.3], [-917.6, 731.2], [-852.5, 714.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
