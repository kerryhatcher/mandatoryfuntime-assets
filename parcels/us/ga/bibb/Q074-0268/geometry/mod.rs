//! 1007 Magnolia St: a raised yellow cottage of about 1911 on a basement of brick, with a red door, a porch on white columns that stand on brick piers and a dormer with slats.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0268"],
    address: "1007 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, porch, piers, columns, turned rail, red door with panes above, dormer, chimney, brick basement, hedge",
            known: Known::Seen,
            from: "Photos in papers of the county's design review, looked at only",
        },
        Evidence {
            what: "Repairs were agreed to in 2025, so details may have changed",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-688.3, 256.0));

pub static HOME: Home = Home {
    at: [-686.41, 268.68, -33.4],
    floor: 20.70,
    coat: Coat {
        wall: C(0xe6c763),
        boards: Some(0.14),
        base: C(0x8a4f3e),
        trim: C(0xf5f3ea),
        shutter: C(0x2a302e),
        roof: C(0x55585c),
        door: C(0x8e1f2c),
    },
    parts: &[
        Part::new([0.2, 2.2, 9.6, 22.4], 2.9, 0.35, Crown::Hip(4.6)),
        Part::new([2.6, 3.4, 4.6, 6.0], 4.6, 0.25, Crown::Hip(5.4)).on(3.2),
    ],
    walls: &[
        (On::Front(2.2), &[hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(22.4),
            &[
                hole(Kind::Glazed, &[4.9], 0.45, [0.0, 2.1]),
                sash(&[1.77, 8.03], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.2),
            &[sash(&[3.64, 6.53, 9.41, 12.3, 15.19, 18.07, 20.96], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (
            On::Right(9.6),
            &[sash(&[3.64, 6.53, 9.41, 12.3, 15.19, 18.07, 20.96], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (On::Front(2.2), &[sash(&[2.0, 4.0], 0.46, [0.4, 2.3]).panes([3, 1])]),
        (On::Front(3.4), &[hole(Kind::Louvre, &[3.6], 0.6, [3.75, 4.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, -0.2, 9.6, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.4),
            post: Post::Pier(0.12, 0.8),
            posts: &[[0.5, 0.1], [3.43, 0.1], [6.37, 0.1], [9.3, 0.1], [0.5, 2.1], [9.3, 2.1]],
            rails: &[
                &[[0.7, 0.1], [3.23, 0.1]],
                &[[3.63, 0.1], [6.17, 0.1]],
                &[[0.5, 0.3], [0.5, 1.9]],
                &[[9.3, 0.3], [9.3, 1.9]],
            ],
            steps: &[([8.2, -0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.1, 22.4, 5.7, 23.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.9, 23.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.6, 8.6],
        half: [0.5, 0.4],
        top: 6.2,
        ink: C(0x8f4f3c),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.2, -1.7], [8.2, -11.1]], 1.4)],
        shrubs: &[
            ([0.8, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([2.0, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([3.2, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([4.4, -0.9], 0.6, 1.0, Mat::DarkLeaf),
            ([5.6, -0.9], 0.6, 1.0, Mat::DarkLeaf),
        ],
        trees: &[[-700.5, 239.5, 7.0, 19.0]],
        lot: &[[-695.6, 236.1], [-704.3, 241.5], [-685.5, 272.3], [-676.3, 266.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
