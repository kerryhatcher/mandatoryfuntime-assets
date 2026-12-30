//! 1025 Bond Street: a yellow cottage of 1897 with a white slanted bay under a high gable that has a triangle of slats, a porch with a pierced frieze and turned rail, brick steps, and a wrought iron fence.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0047"],
    address: "1025 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, bay, gable with its triangle, porch, frieze, brackets, balusters, dark door, brick base and steps, walk, shrubs",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Fence: panels of 42 inches on a low kerb of brick, gate higher by about 4 inches",
            known: Known::Measured,
            from: "Drawing for the county design review, March 2026",
        },
        Evidence {
            what: "White porch roof, grey roofs, vents",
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

crate::home_detail!(Vec2::new(-783.9, -133.6));

pub static HOME: Home = Home {
    at: [-792.50, -120.22, 1.3],
    floor: 38.06,
    coat: Coat {
        wall: C(0xe0bb67),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0x868783),
        door: C(0x2a2523),
    },
    parts: &[
        Part::new([0.3, 4.2, 13.5, 15.0], 4.0, 0.35, Crown::Hip(7.2)),
        Part::new([1.2, 1.0, 6.6, 4.2], 4.0, 0.12, Crown::Flat(0.0)),
        Part::new([2.6, 15.0, 13.5, 27.5], 3.8, 0.35, Crown::Deep(6.0)),
        Part::new([1.0, 0.9, 6.8, 9.0], 4.0, 0.45, Crown::Deep(7.2)).on(3.7),
    ],
    turrets: &[Turret {
        middle: [3.9, 0.9],
        r: 1.75,
        sides: 8,
        from: None,
        eaves: 3.3,
        peak: 3.6,
        windows: &[(0, [0.7, 2.7]), (1, [0.7, 2.7]), (7, [0.7, 2.7])],
    }],
    walls: &[
        (On::Front(4.2), &[hole(Kind::Glazed, &[7.8], 0.48, [0.0, 2.15])]),
        (On::Back(15.0), &[sash(&[1.4], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.3),
            &[sash(&[6.0, 9.6, 13.2], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(13.5),
            &[sash(&[6.0, 9.6, 13.2], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Left(1.2), &[sash(&[2.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(6.6), &[sash(&[2.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(15.0), &[sash(&[8.05], 0.36, [4.15, 5.01]).panes([1, 1])]),
        (
            On::Back(27.5),
            &[
                hole(Kind::Glazed, &[9.41], 0.45, [0.0, 2.1]),
                sash(&[3.96, 6.69, 12.14], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[8.05], 0.36, [4.15, 5.01]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.6),
            &[sash(&[16.56, 19.69, 22.81, 25.94], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(13.5),
            &[sash(&[16.56, 19.69, 22.81, 25.94], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(4.2), &[sash(&[10.0, 12.3], 0.46, [0.3, 2.6])]),
        (On::Front(0.9), &[hole(Kind::Louvre, &[3.9], 0.5, [5.0, 5.5])]),
    ],
    porches: &[
        Porch {
            deck: [6.6, -0.6, 14.2, 4.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Turned(0.09),
            posts: &[
                [6.9, -0.3],
                [9.23, -0.3],
                [11.57, -0.3],
                [13.9, -0.3],
                [13.9, 1.9],
                [13.9, 4.1],
            ],
            rails: &[
                &[[9.43, -0.3], [11.37, -0.3]],
                &[[11.77, -0.3], [13.7, -0.3]],
                &[[13.9, -0.1], [13.9, 1.7]],
                &[[13.9, 2.1], [13.9, 3.9]],
            ],
            steps: &[([7.8, -0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.61, 27.5, 10.21, 28.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[8.67, 27.55], [8.67, 28.54], [10.15, 28.54], [10.15, 27.55]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.3, 8.4],
        half: [0.5, 0.4],
        top: 8.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.8, -2.1], [7.8, -4.75]], 1.7)],
        shrubs: &[
            ([1.0, -1.4], 0.7, 1.0, Mat::DarkLeaf),
            ([2.4, -1.5], 0.5, 0.6, Mat::DarkLeaf),
            ([12.8, -1.6], 0.9, 1.1, Mat::DarkLeaf),
            ([11.4, -1.6], 0.7, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-793.5, -157.0, 6.0, 18.1],
            [-779.5, -153.0, 2.5, 18.8],
            [-788.5, -153.0, 3.5, 15.1],
            [-796.0, -128.5, 1.5, 7.4],
            [-795.0, -122.0, 2.5, 6.5],
            [-797.0, -146.0, 4.0, 5.3],
        ],
        lot: &[[-777.5, -157.3], [-798.0, -157.9], [-798.3, -116.0], [-777.4, -113.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
