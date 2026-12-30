//! 2607 Vineville Avenue: a tall white house of 1879 on the corner of Pierce Avenue, with two storeys under a steep grey hipped roof with a flat top, a porch of three arches, and a pierced wall of red brick along the pavement.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O072-0133"],
    address: "2607 Vineville Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, brackets of the cornice, porch with its arches and dentils, windows, half round bay at the right, clipped shrubs, drive, sign board, lamp with several lanterns, brick wall with open brick work",
            known: Known::Seen,
            from: "Street picture of October 2026, looked at only",
        },
        Evidence {
            what: "Grey roofs, flat top, white flat roof of the porch, building behind, ground for cars",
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
    also: &[Vec2::new(-3205.3, 1083.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-3188.3, 1096.1));

pub static HOME: Home = Home {
    at: [-3189.00, 1112.55, -38.8],
    floor: 55.22,
    coat: Coat {
        wall: C(0xf4f3ee),
        boards: Some(0.14),
        base: C(0x3a3d40),
        trim: C(0xf8f7f3),
        shutter: C(0x2a302e),
        roof: C(0x84878a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [3.6, 3.0, 17.0, 20.0],
            8.4,
            0.55,
            Crown::Deck([8.4, 8.0, 12.2, 14.6], 13.2),
        ),
        Part::new([11.0, 20.0, 18.1, 25.4], 8.0, 0.55, Crown::Deep(11.5)).brackets(),
        Part::new([0.3, 15.4, 3.6, 21.8], 3.0, 0.55, Crown::Shed(On::Right(0.0), 4.4)),
        Part::new(
            [-0.8, 30.06, 10.94, 37.08],
            3.9,
            0.55,
            Crown::Shed(On::Front(0.0), 5.31),
        ),
    ],
    walls: &[
        (On::Front(3.0), &[hole(Kind::Glazed, &[11.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(20.0),
            &[
                sash(&[5.4, 9.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.4, 9.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(3.6),
            &[
                sash(&[4.52, 7.57, 10.62, 13.67], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.7, 8.1, 11.5, 14.9, 18.3], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(17.0),
            &[
                sash(&[4.7, 8.1, 11.5, 14.9, 18.3], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.7, 8.1, 11.5, 14.9, 18.3], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Front(20.0), &[sash(&[14.55], 0.36, [8.35, 9.45]).panes([1, 1])]),
        (
            On::Back(25.4),
            &[
                hole(Kind::Glazed, &[16.33], 0.45, [0.0, 2.1]),
                sash(&[12.78], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.78, 16.33], 0.46, [4.5, 6.45]).panes([1, 1]),
                sash(&[14.55], 0.36, [8.35, 9.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(11.0),
            &[
                sash(&[21.35, 24.05], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[21.35, 24.05], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(18.1),
            &[
                sash(&[21.35, 24.05], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[21.35, 24.05], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Front(15.4), &[sash(&[1.95], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Back(21.8), &[sash(&[1.95], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Left(0.3), &[sash(&[17.0, 20.2], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(3.6), &[sash(&[20.9], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Front(30.06),
            &[
                hole(Kind::Garage, &[1.16], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[5.07], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[8.98], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Front(3.0),
            &[
                sash(&[9.4, 13.0], 0.45, [0.2, 2.8]),
                sash(&[5.0, 6.2, 15.8], 0.46, [0.3, 2.9]),
                sash(&[4.6, 6.0, 7.4, 13.8, 15.8], 0.46, [4.6, 6.9]),
                sash(&[11.2], 0.6, [5.2, 6.4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [7.8, 0.0, 14.6, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.55,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[
                [8.1, 0.3],
                [10.15, 0.3],
                [12.25, 0.3],
                [14.3, 0.3],
                [8.1, 2.9],
                [14.3, 2.9],
            ],
            steps: &[([11.2, 0.0], On::Front(0.0), 1.8, Mat::Charcoal)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [15.53, 25.4, 17.13, 26.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([16.33, 26.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.0, 13.0],
            half: [0.5, 0.4],
            top: 14.4,
            ink: C(0xf0eee8),
        },
        Stack {
            at: [14.8, 15.2],
            half: [0.5, 0.4],
            top: 14.4,
            ink: C(0xf0eee8),
        },
    ],
    yard: Yard {
        shrubs: &[
            ([4.4, 2.0], 0.7, 1.1, Mat::DarkLeaf),
            ([5.8, 2.0], 0.7, 1.1, Mat::DarkLeaf),
            ([15.6, 2.0], 0.7, 1.1, Mat::DarkLeaf),
            ([17.0, 2.0], 0.7, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-3179.0, 1083.5, 6.5, 20.5],
            [-3183.5, 1081.0, 2.5, 21.0],
            [-3181.5, 1090.5, 3.5, 20.2],
            [-3172.0, 1082.0, 3.0, 19.2],
            [-3175.0, 1076.0, 2.5, 16.6],
            [-3173.0, 1089.0, 2.5, 13.3],
            [-3169.5, 1102.5, 5.0, 11.9],
            [-3173.0, 1102.5, 4.5, 12.0],
            [-3156.0, 1106.5, 5.0, 11.2],
            [-3207.0, 1091.0, 4.5, 11.2],
            [-3199.5, 1071.5, 3.0, 5.8],
            [-3193.0, 1067.0, 3.0, 5.2],
            [-3166.0, 1090.0, 2.0, 4.5],
            [-3163.5, 1095.0, 2.0, 3.0],
        ],
        lot: &[
            [-3149.2, 1109.1],
            [-3185.2, 1059.7],
            [-3214.9, 1081.3],
            [-3179.0, 1130.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
