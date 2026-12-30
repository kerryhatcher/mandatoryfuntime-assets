//! 811 College Street: a white wooden house of 1909 with pale green window frames under a light metal roof, behind trees: a porch on white columns with its door at the left, brick steps, and a low wing at the right.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0421"],
    address: "811 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, green frames, porch with columns and turned rail, door between lights, brick steps with one rail, low wing",
            known: Known::Seen,
            from: "Photo of the county assessor of 2015",
        },
        Evidence {
            what: "Trees, hedge, tall brick chimney at the left, walk",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Metal roof, flat roofs of the porch and the wing, chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 36 feet, porch, wing, parts behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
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

crate::home_detail!(Vec2::new(-937.7, 1008.1));

pub static HOME: Home = Home {
    at: [-932.10, 1017.62, -61.5],
    floor: 35.54,
    coat: Coat {
        wall: C(0xf2f2ef),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xd5e6d3),
        shutter: C(0x2a302e),
        roof: C(0xaeb5ba),
        door: C(0x2f3a36),
    },
    parts: &[
        Part::new([0.5, 2.9, 11.3, 14.8], 7.6, 0.35, Crown::Hip(10.5)),
        Part::new([0.5, 14.8, 5.7, 20.2], 6.7, 0.35, Crown::Shed(On::Front(0.0), 7.9)),
        Part::new([5.7, 14.8, 11.3, 20.2], 3.8, 0.35, Crown::Deep(4.8)),
        Part::new([11.3, 0.2, 14.0, 8.2], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([11.3, 9.3, 12.7, 15.6], 7.7, 0.35, Crown::Shed(On::Left(0.0), 8.8)),
        Part::new([11.3, 17.4, 13.6, 21.7], 2.1, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.9), &[hole(Kind::Glazed, &[3.6], 0.48, [0.0, 2.15])]),
        (On::Back(14.8), &[sash(&[7.1, 9.9], 0.46, [4.5, 6.45]).panes([1, 1])]),
        (
            On::Left(0.5),
            &[
                sash(&[4.39, 7.36, 10.34, 13.31], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.39, 7.36, 10.34, 13.31], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Right(11.3), &[sash(&[4.45, 7.55], 0.46, [4.5, 6.45]).panes([1, 1])]),
        (
            On::Back(20.2),
            &[
                sash(&[1.8, 4.4], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[1.8, 4.4], 0.46, [4.1, 5.85]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[16.15, 18.85], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[16.15, 18.85], 0.46, [4.1, 5.85]).panes([1, 1]),
            ],
        ),
        (
            On::Right(5.7),
            &[sash(&[16.15, 18.85], 0.46, [4.1, 5.85]).panes([1, 1])],
        ),
        (On::Back(20.2), &[sash(&[7.1, 9.9], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(11.3), &[sash(&[16.4], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(8.2), &[sash(&[12.65], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(11.3), &[sash(&[1.5], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Right(14.0),
            &[sash(&[1.53, 4.2, 6.87], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Front(9.3),
            &[
                sash(&[12.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(15.6),
            &[
                sash(&[12.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.7),
            &[
                sash(&[10.88, 14.03], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[10.88, 14.03], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Front(17.4), &[sash(&[12.45], 0.42, [0.65, 1.75]).panes([1, 1])]),
        (On::Back(21.7), &[hole(Kind::Glazed, &[12.45], 0.45, [0.0, 2.1])]),
        (On::Left(11.3), &[sash(&[20.95], 0.42, [0.65, 1.75]).panes([1, 1])]),
        (On::Right(13.6), &[sash(&[19.55], 0.42, [0.65, 1.75]).panes([1, 1])]),
        (
            On::Front(2.9),
            &[
                sash(&[2.55, 4.65], 0.3, [0.3, 2.3]).panes([1, 1]),
                sash(&[7.6, 9.4], 0.5, [0.5, 2.5]).panes([1, 1]),
                sash(&[2.2, 5.2], 0.42, [4.9, 6.9]).panes([1, 1]),
                sash(&[8.8], 0.75, [4.9, 6.7]).panes([3, 1]),
            ],
        ),
        (On::Front(0.2), &[sash(&[12.65], 0.65, [0.8, 2.3]).panes([4, 3])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.4, 11.3, 2.9],
            y: [-0.06, 3.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [0.7, 0.7],
                [2.55, 0.7],
                [4.65, 0.7],
                [7.57, 0.7],
                [11.0, 0.7],
                [0.7, 2.8],
            ],
            rails: &[
                &[[0.9, 0.7], [2.35, 0.7]],
                &[[4.85, 0.7], [7.37, 0.7]],
                &[[7.77, 0.7], [10.8, 0.7]],
                &[[0.7, 0.9], [0.7, 2.6]],
            ],
            steps: &[([3.6, 0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.65, 21.7, 13.25, 22.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.45, 22.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [0.9, 6.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.1, 8.0],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[3.6, -1.1], [3.6, -9.25]], 1.6)],
        shrubs: &[
            ([6.4, -0.5], 1.0, 1.3, Mat::DarkLeaf),
            ([8.0, -0.5], 1.0, 1.3, Mat::DarkLeaf),
            ([9.6, -0.5], 1.0, 1.3, Mat::DarkLeaf),
            ([11.2, -0.5], 1.0, 1.3, Mat::DarkLeaf),
            ([12.8, -0.5], 1.0, 1.3, Mat::DarkLeaf),
        ],
        trees: &[[-951.0, 1001.5, 2.5, 10.7], [-952.0, 1005.5, 3.0, 8.6]],
        lot: &[[-922.6, 1006.1], [-947.4, 992.7], [-954.6, 1007.2], [-929.4, 1020.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
