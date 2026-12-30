//! 335 Balkcom Avenue: a white house of one storey with a dark hipped roof, a full porch with a lattice rail and a navy blue door in a tall white surround.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["S071-0523"],
    address: "335 Balkcom Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, porch, square posts, lattice rail, navy door with its hood, plate, letter box, grey foot with vents, dark steps, stepped walk, palms, lawn",
            known: Known::Seen,
            from: "Photo of a prize of the Historic Macon Foundation of 2025, looked at only",
        },
        Evidence {
            what: "Grey hipped roof, wing behind, gravel drive",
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

crate::home_detail!(Vec2::new(850.7, -1475.4));

pub static HOME: Home = Home {
    at: [839.83, -1468.31, 28.5],
    floor: 9.37,
    coat: Coat {
        wall: C(0xf3f2ee),
        boards: Some(0.14),
        base: C(0xb7bcbf),
        trim: C(0xf9f8f5),
        shutter: C(0x2a302e),
        roof: C(0x4b4f54),
        door: C(0x1f2c55),
    },
    parts: &[
        Part::new([0.3, 2.7, 12.1, 13.2], 3.4, 0.35, Crown::Hip(7.6)),
        Part::new([7.5, 13.2, 11.5, 20.0], 3.2, 0.35, Crown::Deep(4.8)),
        Part::new([0.3, 13.2, 7.5, 19.8], 2.5, 0.35, Crown::Shed(On::Front(0.0), 3.4)),
    ],
    walls: &[
        (On::Front(2.7), &[hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.3),
            &[sash(&[4.45, 7.95, 11.45], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.1),
            &[sash(&[4.45, 7.95, 11.45], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(20.0), &[hole(Kind::Glazed, &[9.5], 0.45, [0.0, 2.1])]),
        (
            On::Right(11.5),
            &[sash(&[14.9, 18.3], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (On::Back(19.8), &[sash(&[2.1, 5.7], 0.42, [0.65, 2.15]).panes([1, 1])]),
        (
            On::Left(0.3),
            &[sash(&[14.85, 18.15], 0.42, [0.65, 2.15]).panes([1, 1])],
        ),
        (On::Front(2.7), &[sash(&[2.2, 4.0, 8.4, 10.2], 0.42, [0.4, 2.3])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.2, 12.1, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.4),
            post: Post::Square(0.1),
            posts: &[
                [0.6, 0.5],
                [3.4, 0.5],
                [5.15, 0.5],
                [7.25, 0.5],
                [9.0, 0.5],
                [11.8, 0.5],
                [0.6, 2.6],
                [11.8, 2.6],
            ],
            rails: &[
                &[[0.8, 0.5], [3.2, 0.5]],
                &[[3.6, 0.5], [4.95, 0.5]],
                &[[7.45, 0.5], [8.8, 0.5]],
                &[[9.2, 0.5], [11.6, 0.5]],
                &[[0.6, 0.7], [0.6, 2.4]],
                &[[11.8, 0.7], [11.8, 2.4]],
            ],
            steps: &[([6.2, 0.2], On::Front(0.0), 1.8, Mat::Charcoal)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.7, 20.0, 10.3, 21.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.5, 21.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -1.3], [6.2, -4.2]], 1.3)],
        shrubs: &[
            ([5.0, 2.2], 0.35, 1.0, Mat::DarkLeaf),
            ([7.4, 2.2], 0.35, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [856.5, -1507.5, 7.0, 19.7],
            [878.0, -1512.5, 7.0, 20.2],
            [861.5, -1492.0, 7.0, 19.3],
            [858.5, -1497.5, 7.0, 19.2],
            [870.5, -1509.0, 7.0, 18.7],
            [854.0, -1493.5, 6.0, 18.2],
            [839.0, -1471.5, 5.1, 18.4],
            [839.0, -1475.5, 5.0, 18.2],
            [841.5, -1466.0, 2.5, 14.8],
            [845.5, -1482.5, 4.0, 11.1],
            [861.0, -1483.5, 2.5, 11.0],
        ],
        lot: &[
            [882.1, -1513.2],
            [865.6, -1523.5],
            [841.9, -1483.2],
            [832.9, -1466.5],
            [849.5, -1457.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
