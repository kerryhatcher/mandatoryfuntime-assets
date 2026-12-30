//! 968 Cherry St: a white cottage of one storey that stands at an angle to the street, with a small middle gable, a porch on turned posts across its front, pale blue-green shutters and a picket fence.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0279"],
    address: "968 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, gable with its round window, porch, posts with brackets, rail, shutters, picket fence with its gate, basement wall at the east",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Pale strip along the ridge",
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

crate::home_detail!(Vec2::new(-599.5, 179.6));

pub static HOME: Home = Home {
    at: [-600.30, 168.17, 148.9],
    floor: 17.21,
    coat: Coat {
        wall: C(0xf0f0ea),
        boards: Some(0.14),
        base: C(0x8d5444),
        trim: C(0xf7f7f3),
        shutter: C(0x9cc0b8),
        roof: C(0x5b5f62),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.2, 12.4, 12.0], 3.4, 0.35, Crown::Wide(6.0)),
        Part::new([0.0, 12.0, 12.4, 20.8], 3.2, 0.35, Crown::Hip(5.0)),
        Part::new([4.6, 0.0, 8.6, 5.0], 3.5, 0.3, Crown::Deep(5.4)).on(3.1),
    ],
    walls: &[
        (On::Front(2.2), &[hole(Kind::Glazed, &[6.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.0),
            &[
                sash(&[3.83, 7.1, 10.37], 0.46, [0.65, 2.75]),
                sash(&[7.1], 0.36, [3.75, 4.83]),
            ],
        ),
        (
            On::Right(12.4),
            &[
                sash(&[3.83, 7.1, 10.37], 0.46, [0.65, 2.75]),
                sash(&[7.1], 0.36, [3.75, 4.83]),
            ],
        ),
        (
            On::Back(20.8),
            &[
                hole(Kind::Glazed, &[7.75], 0.45, [0.0, 2.1]),
                sash(&[1.55, 4.65, 10.85], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(0.0), &[sash(&[13.47, 16.4, 19.33], 0.46, [0.65, 2.55])]),
        (On::Right(12.4), &[sash(&[13.47, 16.4, 19.33], 0.46, [0.65, 2.55])]),
        (
            On::Front(2.2),
            &[sash(&[2.0, 4.4, 8.8, 10.8], 0.46, [0.2, 2.4]).shutters()],
        ),
        (On::Front(0.0), &[hole(Kind::Fixed([1, 1]), &[6.6], 0.25, [4.1, 4.6])]),
    ],
    porches: &[
        Porch {
            deck: [0.0, 0.0, 12.4, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.5),
            post: Post::Turned(0.08),
            posts: &[
                [0.3, 0.3],
                [3.25, 0.3],
                [5.55, 0.3],
                [7.65, 0.3],
                [9.15, 0.3],
                [12.1, 0.3],
                [0.3, 2.1],
                [12.1, 2.1],
            ],
            rails: &[
                &[[0.5, 0.3], [3.05, 0.3]],
                &[[3.45, 0.3], [5.35, 0.3]],
                &[[7.85, 0.3], [8.95, 0.3]],
                &[[9.35, 0.3], [11.9, 0.3]],
                &[[0.3, 0.5], [0.3, 1.9]],
                &[[12.1, 0.5], [12.1, 1.9]],
            ],
            steps: &[([6.6, 0.0], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.95, 20.8, 8.55, 21.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[7.05, 20.85], [7.05, 21.8], [8.45, 21.8], [8.45, 20.85]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.6, -1.5], [6.6, -4.15]], 1.4)],
        shrubs: &[
            ([9.9, -1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([2.2, -2.2], 0.5, 1.6, Mat::DarkLeaf),
            ([1.1, -2.2], 0.5, 1.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-598.0, 194.0, 3.0, 12.7],
            [-611.0, 170.5, 2.5, 5.9],
            [-592.0, 189.5, 1.5, 4.8],
            [-603.0, 165.5, 3.0, 2.6],
        ],
        lot: &[[-602.9, 161.4], [-615.5, 169.0], [-599.6, 195.1], [-586.5, 187.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
