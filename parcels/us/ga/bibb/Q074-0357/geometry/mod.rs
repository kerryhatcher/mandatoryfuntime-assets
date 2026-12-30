//! 768 Cherry St: a black house of 1900 with carved white trim, used as a florist's shop: a bay of two storeys with a flat top and a pediment before it, two display windows and a pink double door.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0357"],
    address: "768 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Black boards, white trim, bay with its pediment, blank panels, display windows, pink door with its hood, lanterns, steps with black rails, planters, drive at the east",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Low flat wings behind, car park",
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

crate::home_detail!(Vec2::new(-274.8, 178.6));

pub static HOME: Home = Home {
    at: [-266.83, 161.35, -179.9],
    floor: 5.25,
    coat: Coat {
        wall: C(0x1f2123),
        boards: Some(0.14),
        base: C(0x2a2c2e),
        trim: C(0xf3f1ea),
        shutter: C(0x2a302e),
        roof: C(0x54585c),
        door: C(0xe7a3b4),
    },
    parts: &[
        Part::new([2.75, 5.75, 13.5, 20.0], 5.8, 0.35, Crown::Hip(8.4)),
        Part::new([6.2, 0.0, 14.0, 5.75], 5.7, 0.12, Crown::Flat(0.0)),
        Part::new([3.0, 20.0, 13.5, 27.0], 4.6, 0.12, Crown::Flat(0.0)),
        Part::new([3.0, 27.0, 8.0, 38.7], 4.4, 0.12, Crown::Flat(0.0)),
        Part::new([8.0, -0.05, 12.2, 3.0], 5.7, 0.3, Crown::Deep(7.4)).on(5.5),
    ],
    lumps: &[
        ([6.15, -0.1, 14.05, 0.0], 5.35, 5.72, C(0xf3f1ea)),
        ([7.0, -0.06, 8.8, 0.0], 3.9, 5.1, C(0x141618)),
        ([11.4, -0.06, 13.2, 0.0], 3.9, 5.1, C(0x141618)),
        ([8.7, -0.5, 11.5, 0.0], 2.62, 2.8, C(0xf3f1ea)),
    ],
    walls: &[
        (
            On::Front(5.75),
            &[sash(&[4.35], 0.46, [0.65, 2.5]), sash(&[4.35], 0.46, [3.65, 5.35])],
        ),
        (
            On::Left(2.75),
            &[
                sash(&[7.17, 10.03, 12.88, 15.72, 18.57], 0.46, [0.65, 2.5]),
                sash(&[7.17, 10.03, 12.88, 15.72, 18.57], 0.46, [3.65, 5.35]),
            ],
        ),
        (
            On::Right(13.5),
            &[
                sash(&[7.17, 10.03, 12.88, 15.72, 18.57], 0.46, [0.65, 2.5]),
                sash(&[7.17, 10.03, 12.88, 15.72, 18.57], 0.46, [3.65, 5.35]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Glazed, &[10.1], 0.48, [0.0, 2.15])]),
        (
            On::Left(6.2),
            &[
                sash(&[1.44, 4.31], 0.46, [0.65, 2.45]),
                sash(&[1.44, 4.31], 0.46, [3.6, 5.25]),
            ],
        ),
        (
            On::Right(14.0),
            &[
                sash(&[1.44, 4.31], 0.46, [0.65, 2.45]),
                sash(&[1.44, 4.31], 0.46, [3.6, 5.25]),
            ],
        ),
        (On::Back(27.0), &[sash(&[9.38, 12.12], 0.46, [0.65, 2.75])]),
        (On::Left(3.0), &[sash(&[21.75, 25.25], 0.46, [0.65, 2.75])]),
        (On::Right(13.5), &[sash(&[21.75, 25.25], 0.46, [0.65, 2.75])]),
        (
            On::Back(38.7),
            &[
                hole(Kind::Glazed, &[6.75], 0.45, [0.0, 2.1]),
                sash(&[4.25], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(3.0),
            &[sash(&[28.46, 31.39, 34.31, 37.24], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(8.0),
            &[sash(&[28.46, 31.39, 34.31, 37.24], 0.46, [0.65, 2.75])],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([1, 1]), &[7.9, 12.3], 0.85, [0.5, 2.6]),
                sash(&[10.1], 0.5, [3.9, 5.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [9.3, -1.1, 10.9, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.1, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.95, 38.7, 7.55, 39.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.75, 39.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[-2.4, -2.0], [2.0, -2.0], [2.0, 40.0], [-2.4, 40.0]])],
        paths: &[(Mat::Concrete, &[[10.1, -1.5], [10.1, -4.9]], 1.8)],
        shrubs: &[
            ([12.4, -1.2], 0.5, 0.7, Mat::DarkLeaf),
            ([13.6, -1.2], 0.5, 0.7, Mat::DarkLeaf),
            ([15.2, -0.8], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[[-281.5, 199.5, 2.0, 8.1]],
        lot: &[
            [-264.9, 161.8],
            [-280.6, 161.6],
            [-281.5, 182.3],
            [-281.6, 227.0],
            [-265.4, 227.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
