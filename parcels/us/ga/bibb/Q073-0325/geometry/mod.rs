//! 675 College Street: a pale gray stucco house of 1890 that was given an English face: a steep little gable over the arch before its door, a wide low arch to the porch at its left, and a bay with small panes over it.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0325"],
    address: "675 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, gable and arch of the entry, wide arch at the left, bay with a pair of windows, white cornice, brick steps, clipped shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor of 2018",
        },
        Evidence {
            what: "Bank with a long flight of steps and a rail, great tree at its head, brick wall at the left",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Roofs, chimney at the south",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 29 feet, porch with the entry that stands out",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The arches between the piers are drawn as a deep beam",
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

crate::home_detail!(Vec2::new(-876.8, 725.8));

pub static HOME: Home = Home {
    at: [-866.38, 726.96, -105.1],
    floor: 40.35,
    coat: Coat {
        wall: C(0xcdc6b5),
        boards: None,
        base: C(0x9a7a62),
        trim: C(0xf4f2ec),
        shutter: C(0x2a302e),
        roof: C(0x7a7a74),
        door: C(0x23262a),
    },
    parts: &[
        Part::new([-0.7, 3.2, 8.6, 11.4], 6.2, 0.35, Crown::Wide(9.0)),
        Part::new([-0.7, 11.4, 8.6, 20.9], 6.2, 0.35, Crown::Hip(8.9)),
        Part::new([0.7, 2.5, 3.3, 3.2], 6.1, 0.12, Crown::Flat(0.0)).on(3.6),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(-0.7),
            &[
                sash(&[4.57, 7.3, 10.03], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.57, 7.3, 10.03], 0.46, [3.85, 5.6]).panes([3, 2]),
                sash(&[7.3], 0.36, [6.55, 7.65]).panes([3, 2]),
            ],
        ),
        (
            On::Right(8.6),
            &[
                sash(&[4.57, 7.3, 10.03], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.57, 7.3, 10.03], 0.46, [3.85, 5.6]).panes([3, 2]),
                sash(&[7.3], 0.36, [6.55, 7.65]).panes([3, 2]),
            ],
        ),
        (
            On::Back(20.9),
            &[
                hole(Kind::Glazed, &[3.95], 0.45, [0.0, 2.1]),
                sash(&[0.85, 7.05], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[0.85, 3.95, 7.05], 0.46, [3.85, 5.6]).panes([3, 2]),
            ],
        ),
        (
            On::Left(-0.7),
            &[
                sash(&[12.98, 16.15, 19.32], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[12.98, 16.15, 19.32], 0.46, [3.85, 5.6]).panes([3, 2]),
            ],
        ),
        (
            On::Right(8.6),
            &[
                sash(&[12.98, 16.15, 19.32], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[12.98, 16.15, 19.32], 0.46, [3.85, 5.6]).panes([3, 2]),
            ],
        ),
        (
            On::Front(3.2),
            &[
                sash(&[1.4], 0.55, [0.5, 2.5]).panes([3, 3]),
                sash(&[7.2], 0.4, [4.5, 5.8]).panes([3, 2]),
            ],
        ),
        (On::Front(2.5), &[sash(&[1.5, 2.5], 0.44, [4.4, 5.8]).panes([3, 4])]),
    ],
    porches: &[
        Porch {
            deck: [3.7, -0.5, 7.4, 3.2],
            y: [-0.06, 2.9],
            beam: 0.8,
            over: 0.35,
            roof: Crown::Deep(5.4),
            post: Post::Brick(0.42),
            posts: &[[4.0, -0.2], [7.1, -0.2]],
            steps: &[([5.6, -0.5], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.7, 0.2, 3.7, 3.2],
            y: [-0.06, 2.8],
            beam: 0.8,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.42),
            posts: &[[-0.4, 0.5], [3.4, 0.5], [-0.4, 3.1]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.4, 0.2, 8.6, 3.2],
            y: [-0.06, 2.8],
            beam: 0.8,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.42),
            posts: &[[8.3, 0.5], [8.3, 3.1]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.15, 20.9, 4.75, 22.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.95, 22.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [-0.4, 8.4],
        half: [0.5, 0.4],
        top: 10.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.6, -2.0], [5.6, -16.62]], 2.0)],
        shrubs: &[
            ([-0.3, -0.7], 0.9, 1.1, Mat::DarkLeaf),
            ([1.2, -0.7], 0.9, 1.1, Mat::DarkLeaf),
            ([2.7, -0.7], 0.9, 1.1, Mat::DarkLeaf),
            ([8.8, -0.6], 1.0, 1.5, Mat::DarkLeaf),
        ],
        trees: &[[-905.0, 733.0, 7.0, 19.3], [-888.0, 733.5, 2.0, 5.5]],
        lot: &[[-852.5, 714.2], [-906.9, 728.5], [-904.2, 739.8], [-849.5, 725.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
