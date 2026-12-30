//! 561 College Street: a large gray-violet house of 1875 made into flats, with a tall gable of shingles that hangs over its door, a porch at each side of it, molded hoods over the windows and three high brick chimneys.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0235"],
    address: "561 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with shingles and a pierced edge, window hoods, porches, dark door between lights, brick steps, chimneys with clay pots, red-leaved tree",
            known: Known::Seen,
            from: "Photo of the county assessor of 2021",
        },
        Evidence {
            what: "Color, drive with a hedge along it, magnolia",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Roofs, low back part with a flat roof, gravel court",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porches of 15 feet at both sides of a middle of 17 feet",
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

crate::home_detail!(Vec2::new(-920.7, 557.9));

pub static HOME: Home = Home {
    at: [-903.68, 560.10, -104.4],
    floor: 36.20,
    coat: Coat {
        wall: C(0x9d9db4),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf1efec),
        shutter: C(0x2a302e),
        roof: C(0x5b5e63),
        door: C(0x20282a),
    },
    parts: &[
        Part::new([-0.2, 3.0, 15.4, 16.2], 8.2, 0.35, Crown::Hip(11.7)),
        Part::new([4.6, 0.1, 9.8, 3.0], 8.4, 0.02, Crown::Bare),
        Part::new([1.4, 16.2, 12.8, 25.6], 8.0, 0.35, Crown::Deep(11.1)),
        Part::new([2.0, 25.6, 11.3, 34.0], 6.4, 0.35, Crown::Shed(On::Front(0.0), 7.7)),
        Part::new([-0.2, 25.6, 2.0, 33.2], 4.0, 0.12, Crown::Flat(0.0)),
        Part::new([4.4, 0.0, 10.0, 9.0], 8.4, 0.6, Crown::Deep(11.3))
            .on(8.0)
            .ink(C(0xb9bac6)),
    ],
    walls: &[
        (
            On::Back(16.2),
            &[
                sash(&[0.5, 14.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[0.5, 14.1], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(-0.2),
            &[
                sash(&[4.65, 7.95, 11.25, 14.55], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.65, 7.95, 11.25, 14.55], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(15.4),
            &[
                sash(&[4.65, 7.95, 11.25, 14.55], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.65, 7.95, 11.25, 14.55], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Left(4.6), &[sash(&[1.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(9.8), &[sash(&[1.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(16.2), &[sash(&[7.1], 0.36, [8.35, 9.45]).panes([1, 1])]),
        (
            On::Back(25.6),
            &[
                sash(&[12.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.0], 0.46, [4.5, 6.45]).panes([1, 1]),
                sash(&[7.1], 0.36, [8.35, 9.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.4),
            &[
                sash(&[17.77, 20.9, 24.03], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[17.77, 20.9, 24.03], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.8),
            &[
                sash(&[17.77, 20.9, 24.03], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[17.77, 20.9, 24.03], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(34.0),
            &[
                hole(Kind::Glazed, &[6.65], 0.45, [0.0, 2.1]),
                sash(&[3.55, 9.75], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[3.55, 6.65, 9.75], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (
            On::Right(11.3),
            &[
                sash(&[27.0, 29.8, 32.6], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[27.0, 29.8, 32.6], 0.46, [3.95, 5.7]).panes([1, 1]),
            ],
        ),
        (On::Front(25.6), &[sash(&[0.5], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(33.2), &[sash(&[0.9], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(-0.2), &[sash(&[27.5, 31.3], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Front(0.1),
            &[
                hole(Kind::Entrance, &[7.2], 0.95, [0.0, 2.6]),
                sash(&[6.0, 8.4], 0.46, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (
            On::Front(3.0),
            &[
                sash(&[1.3, 3.3, 11.4, 13.6], 0.46, [0.3, 2.7]).panes([1, 1]),
                sash(&[1.2, 3.4, 11.4, 13.7], 0.46, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Louvre, &[7.2], 0.3, [9.0, 9.7])]),
    ],
    porches: &[
        Porch {
            deck: [-0.2, 0.1, 4.6, 3.0],
            y: [-0.06, 3.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.9),
            post: Post::Square(0.12),
            posts: &[[0.1, 0.4], [2.2, 0.4], [4.3, 0.4], [0.1, 2.9]],
            rails: &[
                &[[0.3, 0.4], [2.0, 0.4]],
                &[[2.4, 0.4], [4.1, 0.4]],
                &[[0.1, 0.6], [0.1, 2.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.8, 0.1, 15.0, 3.0],
            y: [-0.06, 3.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.9),
            post: Post::Square(0.12),
            posts: &[[10.1, 0.4], [12.4, 0.4], [14.7, 0.4], [14.7, 2.9]],
            rails: &[
                &[[10.3, 0.4], [12.2, 0.4]],
                &[[12.6, 0.4], [14.5, 0.4]],
                &[[14.7, 0.6], [14.7, 2.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.85, 34.0, 7.45, 35.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.65, 35.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.1, -1.2, 8.3, 0.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.2, -1.2], On::Front(0.0), 2.0, Mat::RedBrick)],
            floor: Mat::RedBrick,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 11.0],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.8, 17.6],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.2, 9.4],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.0, 18.0],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.2, -3.2], [7.2, -11.2]], 1.3)],
        shrubs: &[
            ([0.4, -0.7], 0.8, 1.4, Mat::DarkLeaf),
            ([1.9, -0.7], 0.8, 1.4, Mat::DarkLeaf),
            ([3.4, -0.7], 0.8, 1.4, Mat::DarkLeaf),
            ([10.4, -0.7], 0.7, 1.1, Mat::DarkLeaf),
            ([12.0, -0.7], 0.7, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-940.5, 554.5, 5.0, 18.3],
            [-955.0, 576.5, 3.0, 7.9],
            [-897.0, 553.5, 2.0, 7.7],
            [-954.5, 559.5, 4.5, 5.0],
        ],
        lot: &[[-897.0, 542.0], [-970.2, 561.9], [-965.3, 579.6], [-892.2, 560.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
