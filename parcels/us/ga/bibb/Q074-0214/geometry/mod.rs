//! 873 Cherry St: a cream house with a pale metal roof in hips, a small dormer with slats and a porch on slender white columns.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0214"],
    address: "873 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, metal roof, dormer, three windows, porch with paired columns at the door, iron rail, black base, wooden door between lattice lights, two tall windows",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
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

crate::home_detail!(Vec2::new(-454.4, 118.0));

pub static HOME: Home = Home {
    at: [-461.01, 130.89, 1.4],
    floor: 10.00,
    coat: Coat {
        wall: C(0xeee5cd),
        boards: Some(0.14),
        base: C(0x1f2123),
        trim: C(0xf6f4ec),
        shutter: C(0x2a302e),
        roof: C(0xc4c8c8),
        door: C(0x6e4527),
    },
    parts: &[
        Part::new([1.04, 3.6, 10.0, 20.95], 6.3, 0.35, Crown::Hip(8.8)),
        Part::new([2.06, 20.95, 10.0, 28.3], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([4.6, 5.2, 6.4, 7.6], 8.2, 0.25, Crown::Hip(9.0)).on(6.8),
    ],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15])]),
        (On::Back(20.95), &[sash(&[2.53, 5.52, 8.51], 0.46, [3.9, 5.65])]),
        (
            On::Left(1.04),
            &[
                sash(&[5.05, 7.94, 10.83, 13.72, 16.61, 19.5], 0.46, [0.65, 2.55]),
                sash(&[5.05, 7.94, 10.83, 13.72, 16.61, 19.5], 0.46, [3.9, 5.65]),
            ],
        ),
        (
            On::Right(10.0),
            &[
                sash(&[5.05, 7.94, 10.83, 13.72, 16.61, 19.5], 0.46, [0.65, 2.55]),
                sash(&[5.05, 7.94, 10.83, 13.72, 16.61, 19.5], 0.46, [3.9, 5.65]),
            ],
        ),
        (
            On::Back(28.3),
            &[
                hole(Kind::Glazed, &[6.03], 0.45, [0.0, 2.1]),
                sash(&[3.38, 8.68], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(2.06), &[sash(&[22.79, 26.46], 0.46, [0.65, 2.55])]),
        (On::Right(10.0), &[sash(&[22.79, 26.46], 0.46, [0.65, 2.55])]),
        (
            On::Front(3.6),
            &[
                sash(&[6.4, 8.6], 0.5, [0.2, 2.6]),
                sash(&[2.8, 5.5, 8.2], 0.48, [4.0, 5.7]),
            ],
        ),
        (On::Front(5.2), &[hole(Kind::Louvre, &[5.5], 0.55, [7.35, 8.05])]),
    ],
    porches: &[
        Porch {
            deck: [1.0, 0.2, 10.1, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.7),
            post: Post::Doric(0.1),
            posts: &[
                [1.3, 0.5],
                [2.35, 0.5],
                [4.45, 0.5],
                [6.97, 0.5],
                [9.8, 0.5],
                [1.3, 3.5],
                [9.8, 3.5],
            ],
            rails: &[
                &[[1.5, 0.5], [2.15, 0.5]],
                &[[4.65, 0.5], [6.77, 0.5]],
                &[[7.17, 0.5], [9.6, 0.5]],
                &[[1.3, 0.7], [1.3, 3.3]],
                &[[9.8, 0.7], [9.8, 3.3]],
            ],
            steps: &[([3.4, 0.2], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.23, 28.3, 6.83, 29.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.03, 29.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[3.4, -1.3], [3.4, -4.7]], 1.4)],
        shrubs: &[([10.4, -1.4], 1.0, 1.8, Mat::DarkLeaf)],
        trees: &[[-460.0, 103.0, 4.2, 18.3], [-462.0, 120.0, 1.5, 12.7]],
        lot: &[[-449.8, 99.1], [-463.2, 99.0], [-462.4, 130.9], [-449.1, 131.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
