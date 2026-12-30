//! 808 College Street: a low tan stucco house of 1900 at the corner of Appleton Avenue: two gables one before the other with white boards and brackets, and a porch under the smaller one on short white posts over a stucco wall.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0505"],
    address: "808 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, white trim, two gables with small windows, brackets, porch with its low wall, windows in pairs, chimney with two pots, shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor of 2012",
        },
        Evidence {
            what: "Side to Appleton Avenue, corner, crape myrtle",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Roof with its cross gable, wooden deck behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 37 feet, porch of 27 by 11 feet, shed at the back",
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

crate::home_detail!(Vec2::new(-891.9, 1030.2));

pub static HOME: Home = Home {
    at: [-899.38, 1019.65, 117.2],
    floor: 36.29,
    coat: Coat {
        wall: C(0xd2b67c),
        boards: None,
        base: C(0xc3a870),
        trim: C(0xf4f3ee),
        shutter: C(0x2a302e),
        roof: C(0x6d665f),
        door: C(0x3b3f42),
    },
    parts: &[
        Part::new([0.1, 3.5, 11.3, 20.2], 2.8, 0.35, Crown::Deep(5.8)),
        Part::new([0.1, 6.2, 5.6, 13.2], 2.8, 0.5, Crown::Wide(5.7)).on(2.7),
    ],
    walls: &[
        (
            On::Front(3.5),
            &[
                hole(Kind::Glazed, &[5.1], 0.48, [0.0, 2.15]),
                sash(&[5.7], 0.36, [3.15, 4.25]).panes([3, 2]),
            ],
        ),
        (
            On::Back(20.2),
            &[
                hole(Kind::Glazed, &[7.1], 0.45, [0.0, 2.1]),
                sash(&[1.5, 4.3, 9.9], 0.46, [0.65, 2.45]).panes([3, 2]),
                sash(&[5.7], 0.36, [3.15, 4.25]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.1),
            &[sash(&[5.17, 8.51, 11.85, 15.19, 18.53], 0.46, [0.65, 2.45]).panes([3, 2])],
        ),
        (
            On::Right(11.3),
            &[sash(&[5.17, 8.51, 11.85, 15.19, 18.53], 0.46, [0.65, 2.45]).panes([3, 2])],
        ),
        (
            On::Front(3.5),
            &[
                sash(&[1.6, 2.6], 0.42, [0.7, 2.3]).panes([3, 2]),
                sash(&[7.7, 8.7], 0.45, [0.6, 2.3]).panes([3, 2]),
                hole(Kind::Fixed([1, 1]), &[4.4], 0.4, [3.9, 4.4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.3, 0.4, 11.2, 3.5],
            y: [-0.06, 2.6],
            beam: 0.3,
            over: 0.35,
            roof: Crown::Deep(4.8),
            post: Post::Pier(0.3, 0.9),
            posts: &[[3.6, 0.7], [7.25, 0.7], [10.9, 0.7], [3.6, 3.4], [10.88, 3.4]],
            rails: &[
                &[[7.45, 0.7], [10.7, 0.7]],
                &[[3.6, 0.9], [3.6, 3.2]],
                &[[10.9, 0.9], [10.9, 3.2]],
            ],
            steps: &[([5.1, 0.4], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.3, 20.2, 7.9, 21.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.1, 21.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [3.1, 9.3],
        half: [0.5, 0.4],
        top: 7.5,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.1, -1.1], [5.1, -5.75]], 1.2)],
        shrubs: &[
            ([-0.8, 2.2], 1.2, 1.3, Mat::DarkLeaf),
            ([1.4, 2.0], 0.8, 0.9, Mat::DarkLeaf),
            ([2.6, 0.0], 1.1, 1.3, Mat::DarkLeaf),
            ([7.0, -0.7], 1.0, 1.1, Mat::DarkLeaf),
            ([8.6, -0.7], 1.2, 1.4, Mat::DarkLeaf),
            ([10.6, -0.7], 1.0, 1.1, Mat::DarkLeaf),
        ],
        trees: &[[-882.0, 1036.5, 4.0, 13.1]],
        lot: &[[-884.3, 1043.0], [-877.2, 1028.8], [-896.9, 1018.7], [-904.5, 1033.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
