//! 308 Buford Place: a low house of 1920 of orange-tan brick under a grey hipped roof with white rafter ends, with a bay of casements in the middle and a small flat-roofed porch at each end.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0020"],
    address: "308 Buford Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white trim, rafter ends, chimney, bay with three casements, two porches on lattice piers, steps, curved walk, shrubs, two tall evergreens, drive",
            known: Known::Seen,
            from: "Street picture of March 2022, looked at only",
        },
        Evidence {
            what: "Grey roofs, white porch roofs, chimney, patio behind",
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

crate::home_detail!(Vec2::new(-3284.0, 537.5));

pub static HOME: Home = Home {
    at: [-3273.81, 537.56, -133.3],
    floor: 38.59,
    coat: Coat {
        wall: C(0xc07a4e),
        boards: None,
        base: C(0xa9663f),
        trim: C(0xf4f2ea),
        shutter: C(0x2a302e),
        roof: C(0x74797d),
        door: C(0xf0eee6),
    },
    parts: &[
        Part::new([0.4, 2.2, 14.6, 13.4], 3.2, 0.35, Crown::Hip(6.2)),
        Part::new([8.8, 13.4, 14.6, 18.7], 3.2, 0.35, Crown::Hip(4.6)),
        Part::new([4.8, 1.0, 9.8, 6.0], 3.1, 0.45, Crown::Hip(4.8)),
    ],
    walls: &[
        (On::Front(2.2), &[hole(Kind::Glazed, &[2.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.4),
            &[sash(&[1.77, 4.5, 7.23], 0.46, [0.65, 2.55]).panes([3, 4])],
        ),
        (
            On::Left(0.4),
            &[sash(&[3.6, 6.4, 9.2, 12.0], 0.46, [0.65, 2.55]).panes([3, 4])],
        ),
        (
            On::Right(14.6),
            &[sash(&[3.6, 6.4, 9.2, 12.0], 0.46, [0.65, 2.55]).panes([3, 4])],
        ),
        (
            On::Back(18.7),
            &[
                hole(Kind::Glazed, &[13.15], 0.45, [0.0, 2.1]),
                sash(&[10.25], 0.46, [0.65, 2.55]).panes([3, 4]),
            ],
        ),
        (
            On::Left(8.8),
            &[sash(&[14.72, 17.38], 0.46, [0.65, 2.55]).panes([3, 4])],
        ),
        (
            On::Right(14.6),
            &[sash(&[14.72, 17.38], 0.46, [0.65, 2.55]).panes([3, 4])],
        ),
        (On::Front(2.2), &[hole(Kind::Glazed, &[12.4], 0.5, [0.0, 2.15])]),
        (On::Front(1.0), &[sash(&[6.1, 7.3, 8.5], 0.5, [0.7, 2.4]).panes([3, 4])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, -0.1, 4.4, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.22),
            posts: &[[0.5, 0.2], [4.1, 0.2], [0.5, 2.1], [4.1, 2.1]],
            steps: &[([2.6, -0.1], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.2, -0.1, 14.8, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.22),
            posts: &[[10.5, 0.2], [14.5, 0.2], [10.5, 2.1], [14.5, 2.1]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.35, 18.7, 13.95, 19.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.15, 19.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [8.8, 6.4],
        half: [0.5, 0.4],
        top: 7.4,
        ink: C(0x9a4c38),
    }],
    yard: Yard {
        paths: &[
            (Mat::RedPaver, &[[2.6, -1.6], [2.6, -6.0]], 1.4),
            (
                Mat::Concrete,
                &[
                    [2.6, -1.4],
                    [3.4, -3.0],
                    [5.4, -4.2],
                    [7.6, -4.5],
                    [9.8, -4.2],
                    [11.8, -3.0],
                    [12.5, -1.4],
                ],
                1.3,
            ),
            (Mat::Concrete, &[[7.5, -4.5], [7.5, -6.4]], 1.8),
            (Mat::Concrete, &[[17.2, -6.2], [17.2, 20.0]], 2.8),
        ],
        shrubs: &[
            ([5.4, 0.2], 0.6, 0.8, Mat::DarkLeaf),
            ([6.6, 0.2], 0.6, 0.8, Mat::DarkLeaf),
            ([7.8, 0.2], 0.6, 0.8, Mat::DarkLeaf),
            ([9.0, 0.2], 0.6, 0.8, Mat::DarkLeaf),
            ([4.6, -1.0], 0.7, 3.4, Mat::DarkLeaf),
            ([10.0, -1.0], 0.7, 3.4, Mat::DarkLeaf),
            ([6.4, -1.2], 0.6, 0.7, Mat::DarkLeaf),
            ([8.4, -1.2], 0.6, 0.7, Mat::DarkLeaf),
        ],
        trees: &[[-3301.5, 566.5, 4.0, 33.0], [-3285.0, 553.5, 2.0, 3.5]],
        lot: &[[-3265.9, 535.9], [-3279.5, 521.5], [-3314.4, 553.2], [-3300.8, 568.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
