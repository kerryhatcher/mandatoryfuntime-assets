//! 631 Arlington Place: a low house of 1890 with a hipped front and a long gabled wing behind.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0354"],
    address: "631 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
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

crate::home_detail!(Vec2::new(-1051.1, 711.9));

pub static HOME: Home = Home {
    at: [-1036.61, 714.44, -102.7],
    floor: 33.24,
    coat: Coat {
        wall: C(0xe6e1d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x73767a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.3, 2.4, 11.4, 12.6], 3.83, 0.02, Crown::Bare),
        Part::new([7.0, 0.0, 11.4, 2.4], 3.83, 0.02, Crown::Bare),
        Part::new([2.3, 0.0, 11.4, 12.6], 3.85, 0.35, Crown::Wide(6.31)).on(3.45),
        Part::new([7.0, 12.6, 12.2, 25.2], 3.03, 0.35, Crown::Shed(On::Left(0.0), 4.54)),
        Part::new([1.2, 12.6, 7.0, 25.2], 3.11, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[3.9], 0.48, [0.0, 2.15])]),
        (On::Left(2.3), &[sash(&[4.1, 7.5, 10.9], 0.46, [0.65, 2.75])]),
        (On::Right(11.4), &[sash(&[4.1, 7.5, 10.9], 0.46, [0.65, 2.75])]),
        (On::Front(0.0), &[sash(&[9.2], 0.46, [0.65, 2.75])]),
        (On::Left(7.0), &[sash(&[1.2], 0.46, [0.65, 2.75])]),
        (On::Right(11.4), &[sash(&[1.2], 0.46, [0.65, 2.75])]),
        (On::Back(25.2), &[sash(&[8.3, 10.9], 0.46, [0.65, 2.55])]),
        (
            On::Right(12.2),
            &[sash(&[14.17, 17.32, 20.48, 23.62], 0.46, [0.65, 2.55])],
        ),
        (
            On::Back(25.2),
            &[
                hole(Kind::Glazed, &[5.55], 0.45, [0.0, 2.1]),
                sash(&[2.65], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(1.2),
            &[sash(&[14.17, 17.32, 20.48, 23.62], 0.46, [0.65, 2.55])],
        ),
        (On::Left(2.3), &[sash(&[6.3], 0.36, [4.2, 5.21])]),
        (On::Right(11.4), &[sash(&[6.3], 0.36, [4.2, 5.21])]),
    ],
    porches: &[
        Porch {
            deck: [2.4, 0.0, 7.0, 2.4],
            y: [-0.06, 3.45],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[2.7, 0.3], [6.7, 0.3], [2.7, 2.3]],
            rails: &[&[[2.7, 0.5], [2.7, 2.1]]],
            steps: &[([3.9, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.75, 25.2, 6.35, 26.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.55, 26.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.9, 11.0],
        half: [0.5, 0.4],
        top: 8.6,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [12.4, -9.4],
                [14.0, -9.4],
                [13.0, 26.4],
                [11.6, 38.0],
                [-3.6, 38.0],
                [-3.6, 28.0],
                [12.4, 26.6],
            ],
        )],
        paths: &[(Mat::Concrete, &[[3.9, -1.5], [3.9, -12.15]], 1.4)],
        shrubs: &[([1.1, -2.2], 0.5, 1.6, Mat::DarkLeaf)],
        lot: &[[-1030.4, 698.4], [-1078.6, 711.9], [-1074.5, 729.2], [-1025.9, 715.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
