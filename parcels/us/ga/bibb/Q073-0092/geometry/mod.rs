//! 309 College Street: a wide lawn, with a cottage at its far end. The house that stood at the front is gone.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0092"],
    address: "309 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The doors and windows of the cottage",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The large house at the front that maps of 1908 show is gone, so it is not here",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-1102.0, 45.0));

pub static HOME: Home = Home {
    at: [-1096.76, 47.75, -104.4],
    floor: 40.55,
    coat: Coat {
        wall: C(0xcfc4aa),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xe9e3d2),
        shutter: C(0x2a302e),
        roof: C(0x5e4a3e),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.2, 0.2, 7.5, 8.0], 2.8, 0.35, Crown::Deep(4.4))],
    walls: &[
        (
            On::Front(0.2),
            &[
                hole(Kind::Glazed, &[3.8], 0.48, [0.0, 2.1]),
                sash(&[1.7, 5.9], 0.48, [0.8, 2.1]),
                hole(Kind::Louvre, &[3.85], 0.3, [3.1, 3.7]),
            ],
        ),
        (On::Right(7.5), &[sash(&[2.45, 5.75], 0.48, [0.8, 2.1])]),
        (On::Left(0.2), &[sash(&[2.45, 5.75], 0.48, [0.8, 2.1])]),
        (On::Back(8.0), &[sash(&[2.45, 5.35], 0.48, [0.8, 2.1])]),
    ],
    porches: &[Porch {
        deck: [2.4, -1.4, 5.2, 0.2],
        y: [-0.06, 2.35],
        beam: 0.25,
        over: 0.2,
        roof: Crown::Shed(On::Back(0.0), 3.0),
        post: Post::Square(0.07),
        posts: &[[2.6, -1.2], [5.0, -1.2]],
        steps: &[([3.8, -1.4], On::Front(0.0), 1.4, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    yard: Yard {
        paved: &[(
            Mat::RedPaver,
            &[
                [-3.4, 1.6],
                [-1.6, 0.9],
                [0.0, 2.0],
                [0.0, 5.0],
                [-1.6, 6.2],
                [-3.4, 5.4],
                [-4.0, 3.5],
            ],
        )],
        paths: &[(Mat::Concrete, &[[3.8, -2.4], [3.6, -10.0]], 1.2)],
        beds: &[&[[7.2, -8.8], [9.2, -8.8], [9.2, -21.0], [7.8, -21.0]]],
        fences: &[
            (&[[7.7, -4.1], [7.3, -10.6], [7.7, -21.3]], 1.6, Fence::Boards),
            (&[[-0.5, -1.0], [-5.8, -1.7]], 1.6, Fence::Boards),
        ],
        trees: &[[-1069.0, 33.0, 2.0, 5.6], [-1052.0, 23.6, 3.5, 9.0]],
        lot: &[[-1043.2, 24.2], [-1106.9, 40.7], [-1103.3, 55.8], [-1039.2, 38.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
