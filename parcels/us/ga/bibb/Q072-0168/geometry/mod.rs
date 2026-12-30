//! 1105 Bond Street: a white house of 1865 with a steep dark mansard full of small dormers, a tower with a pointed roof at its left, and a porch that runs round the right with a rail on its roof.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0168"],
    address: "1105 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, tower, mansard, dormers, chimney, porch, square columns, rail, balustrade above, dark door, walk, hedge, lawn",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "White flat roofs, steps in them, drive and yard behind",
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

crate::home_detail!(Vec2::new(-962.5, -126.7));

pub static HOME: Home = Home {
    at: [-968.18, -115.77, -16.8],
    floor: 34.40,
    coat: Coat {
        wall: C(0xeceae3),
        boards: Some(0.14),
        base: C(0xb8b4aa),
        trim: C(0xc9ccca),
        shutter: C(0x2a302e),
        roof: C(0x3c4147),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [2.0, 2.2, 14.0, 18.8],
            6.6,
            0.35,
            Crown::Deck([3.6, 3.4, 13.2, 17.8], 8.8),
        ),
        Part::new([0.0, 6.4, 2.0, 18.8], 5.6, 0.35, Crown::Shed(On::Right(0.0), 6.6)),
        Part::new([6.5, 2.5, 7.5, 4.6], 8.05, 0.12, Crown::Wide(8.5)).on(6.7),
        Part::new([8.9, 2.5, 9.9, 4.6], 8.05, 0.12, Crown::Wide(8.5)).on(6.7),
        Part::new([11.3, 2.5, 12.3, 4.6], 8.05, 0.12, Crown::Wide(8.5)).on(6.7),
    ],
    turrets: &[Turret {
        middle: [3.3, 2.1],
        r: 2.3,
        sides: 6,
        from: None,
        eaves: 5.0,
        peak: 8.9,
        windows: &[(0, [0.6, 2.7]), (1, [0.6, 2.7]), (5, [0.6, 2.7])],
    }],
    walls: &[
        (On::Front(2.2), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.8),
            &[
                hole(Kind::Glazed, &[9.5], 0.45, [0.0, 2.1]),
                sash(&[3.5, 6.5, 12.5], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[3.5, 6.5, 9.5, 12.5], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Left(2.0),
            &[
                sash(&[4.2], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[4.2], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Right(14.0),
            &[
                sash(&[3.86, 7.18, 10.5, 13.82, 17.14], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[10.97, 14.1, 17.23], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Front(6.4),
            &[
                sash(&[1.0], 0.46, [0.65, 2.4]).panes([2, 2]),
                sash(&[1.0], 0.46, [3.55, 5.15]).panes([2, 2]),
            ],
        ),
        (
            On::Back(18.8),
            &[
                sash(&[1.0], 0.46, [0.65, 2.4]).panes([2, 2]),
                sash(&[1.0], 0.46, [3.55, 5.15]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[7.95, 11.05, 14.15, 17.25], 0.46, [0.65, 2.4]).panes([2, 2]),
                sash(&[7.95, 11.05, 14.15, 17.25], 0.46, [3.55, 5.15]).panes([2, 2]),
            ],
        ),
        (
            On::Front(2.2),
            &[
                sash(&[8.8, 11.0, 13.0], 0.44, [0.2, 2.5]).panes([2, 2]),
                sash(&[7.0, 9.4, 11.8], 0.44, [4.3, 6.0]).panes([2, 2]),
            ],
        ),
        (On::Front(2.5), &[sash(&[7.0, 9.4, 11.8], 0.26, [7.1, 7.9])]),
    ],
    porches: &[
        Porch {
            deck: [5.4, -0.4, 17.0, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[
                [5.7, -0.1],
                [8.45, -0.1],
                [11.2, -0.1],
                [13.95, -0.1],
                [16.7, -0.1],
                [5.7, 2.1],
                [16.7, 2.1],
            ],
            rails: &[
                &[[8.65, -0.1], [11.0, -0.1]],
                &[[11.4, -0.1], [13.75, -0.1]],
                &[[14.15, -0.1], [16.5, -0.1]],
                &[[5.7, 0.1], [5.7, 1.9]],
                &[[16.7, 0.1], [16.7, 1.9]],
            ],
            steps: &[([6.6, -0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.0, 2.2, 17.0, 9.5],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[[16.7, 2.5], [16.7, 4.8], [16.7, 7.1], [16.7, 9.4], [14.3, 9.2]],
            rails: &[
                &[[16.7, 2.7], [16.7, 4.6]],
                &[[16.7, 5.0], [16.7, 6.9]],
                &[[16.7, 7.3], [16.7, 9.2]],
                &[[14.5, 9.2], [16.5, 9.2]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.7, 18.8, 10.3, 19.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.5, 19.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.8, 9.4],
        half: [0.5, 0.4],
        top: 10.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.9], [6.6, -3.3]], 1.6)],
        shrubs: &[
            ([0.6, -1.6], 0.6, 1.0, Mat::DarkLeaf),
            ([1.7, -1.6], 0.6, 1.0, Mat::DarkLeaf),
            ([2.8, -1.6], 0.6, 1.0, Mat::DarkLeaf),
            ([3.9, -1.6], 0.6, 1.0, Mat::DarkLeaf),
            ([8.4, -1.1], 0.4, 0.6, Mat::DarkLeaf),
            ([9.8, -1.1], 0.4, 0.6, Mat::DarkLeaf),
            ([11.2, -1.1], 0.4, 0.6, Mat::DarkLeaf),
            ([12.6, -1.1], 0.4, 0.6, Mat::DarkLeaf),
            ([14.0, -1.1], 0.4, 0.6, Mat::DarkLeaf),
            ([15.4, -1.1], 0.4, 0.6, Mat::DarkLeaf),
        ],
        trees: &[[-969.0, -139.5, 2.0, 3.7]],
        lot: &[[-957.8, -143.2], [-975.3, -137.8], [-967.6, -114.5], [-950.2, -120.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
