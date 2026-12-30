//! 833 Cherry St: a red brick house of flats of about 1925 round a small court, with a porch of two storeys at each side under half-timbered gables and an open stair with red steps between them.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0219"],
    address: "833 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, porches on brick piers with pale rails, half-timbered gables with slats, stair hood, doors, windows of many panes",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Roof round a court, chimneys, wide walk, lawns",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides and the back",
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

crate::home_detail!(Vec2::new(-373.3, 123.2));

pub static HOME: Home = Home {
    at: [-385.10, 134.60, 0.3],
    floor: 8.03,
    coat: Coat {
        wall: C(0x8a493a),
        boards: None,
        base: C(0x773e31),
        trim: C(0xe9e2d0),
        shutter: C(0x2a302e),
        roof: C(0xb1b3b2),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.4, 17.5, 8.4], 6.5, 0.35, Crown::Hip(8.8)),
        Part::new([0.0, 8.4, 6.4, 21.7], 6.5, 0.35, Crown::Hip(8.4)),
        Part::new([11.4, 8.4, 17.5, 21.7], 6.5, 0.35, Crown::Hip(8.4)),
        Part::new([6.4, 17.0, 11.4, 21.7], 6.4, 0.12, Crown::Flat(0.0)),
        Part::new([1.0, 0.0, 6.2, 4.0], 6.3, 0.35, Crown::Deep(8.2))
            .on(6.0)
            .ink(C(0xe6dcc4)),
        Part::new([11.4, 0.0, 16.6, 4.0], 6.3, 0.35, Crown::Deep(8.2))
            .on(6.0)
            .ink(C(0xe6dcc4)),
        Part::new([7.3, 1.0, 10.3, 4.0], 4.0, 0.25, Crown::Deep(5.2))
            .on(3.7)
            .ink(C(0xe6dcc4)),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(8.4),
            &[
                sash(&[7.6, 10.0], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[7.6, 10.0], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.9, 6.9], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[3.9, 6.9], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Right(17.5),
            &[
                sash(&[3.9, 6.9], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[3.9, 6.9], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Back(21.7),
            &[
                hole(Kind::Glazed, &[4.8], 0.45, [0.0, 2.1]),
                sash(&[1.6], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.6, 4.8], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[10.06, 13.39, 16.71, 20.04], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[10.06, 13.39, 16.71, 20.04], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Right(6.4),
            &[
                sash(&[9.8, 12.6, 15.4], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[9.8, 12.6, 15.4], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Back(21.7),
            &[
                sash(&[12.93, 15.97], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[12.93, 15.97], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Left(11.4),
            &[
                sash(&[9.8, 12.6, 15.4], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[9.8, 12.6, 15.4], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Right(17.5),
            &[
                sash(&[10.06, 13.39, 16.71, 20.04], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[10.06, 13.39, 16.71, 20.04], 0.46, [4.0, 5.75]).panes([3, 2]),
            ],
        ),
        (
            On::Front(17.0),
            &[
                sash(&[7.65, 10.15], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[7.65, 10.15], 0.46, [3.95, 5.7]).panes([3, 2]),
            ],
        ),
        (
            On::Back(21.7),
            &[
                sash(&[7.65, 10.15], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[7.65, 10.15], 0.46, [3.95, 5.7]).panes([3, 2]),
            ],
        ),
        (
            On::Front(2.4),
            &[
                hole(Kind::Glazed, &[10.0], 0.45, [0.0, 2.1]),
                hole(Kind::Fixed([4, 3]), &[2.6, 4.7, 12.9, 15.0], 0.7, [0.3, 2.4]),
                hole(Kind::Fixed([4, 3]), &[2.6, 4.7, 12.9, 15.0], 0.7, [3.7, 5.7]),
                sash(&[7.7, 9.9], 0.35, [4.4, 5.8]).panes([3, 2]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Louvre, &[3.6, 14.0], 0.4, [6.8, 7.5])]),
    ],
    porches: &[
        Porch {
            deck: [4.0, 21.7, 5.6, 22.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.8, 22.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.0, 0.0, 6.2, 2.4],
            y: [-0.06, 2.9],
            beam: 0.35,
            over: 0.1,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.28),
            posts: &[[1.35, 0.35], [5.85, 0.35]],
            rails: &[&[[1.7, 0.35], [5.5, 0.35]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.0, 0.0, 6.2, 2.4],
            y: [3.25, 5.75],
            beam: 0.35,
            over: 0.05,
            roof: Crown::Bare,
            post: Post::Brick(0.28),
            posts: &[[1.35, 0.35], [5.85, 0.35]],
            rails: &[&[[1.7, 0.35], [5.5, 0.35]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.4, 0.0, 16.6, 2.4],
            y: [-0.06, 2.9],
            beam: 0.35,
            over: 0.1,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.28),
            posts: &[[11.75, 0.35], [16.25, 0.35]],
            rails: &[&[[12.1, 0.35], [15.9, 0.35]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.4, 0.0, 16.6, 2.4],
            y: [3.25, 5.75],
            beam: 0.35,
            over: 0.05,
            roof: Crown::Bare,
            post: Post::Brick(0.28),
            posts: &[[11.75, 0.35], [16.25, 0.35]],
            rails: &[&[[12.1, 0.35], [15.9, 0.35]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.4, 1.2, 10.2, 2.4],
            y: [-0.06, 3.4],
            beam: 0.3,
            over: 0.05,
            roof: Crown::Bare,
            post: Post::Square(0.1),
            posts: &[[7.6, 1.4], [10.0, 1.4]],
            steps: &[([8.8, 1.2], On::Front(0.0), 2.0, Mat::RedBrick)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.0, 12.0],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [16.4, 12.0],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(Mat::RedPaver, &[[6.8, -6.6], [10.8, -6.6], [10.8, -0.6], [6.8, -0.6]])],
        shrubs: &[
            ([2.0, -1.1], 0.5, 0.7, Mat::DarkLeaf),
            ([5.0, -1.1], 0.5, 0.7, Mat::DarkLeaf),
            ([14.1, -0.7], 0.5, 0.7, Mat::DarkLeaf),
            ([15.6, -1.1], 0.5, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [-380.5, 104.5, 3.5, 14.5],
            [-383.5, 110.0, 2.5, 14.1],
            [-371.5, 104.5, 5.0, 13.9],
            [-366.5, 131.0, 1.5, 7.5],
        ],
        lot: &[
            [-364.1, 100.4],
            [-385.0, 100.1],
            [-384.5, 132.3],
            [-364.6, 132.7],
            [-364.6, 114.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
