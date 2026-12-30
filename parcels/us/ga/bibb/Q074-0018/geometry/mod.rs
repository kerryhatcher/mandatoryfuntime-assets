//! 328 College Street: a house of 1885 with an angled bay of two storeys in its front under a steep roof.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0018"],
    address: "328 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White walls with red trim, and a porch of one storey",
            known: Known::Seen,
            from: "The street front that the game had before, whose source was not noted",
        },
        Evidence {
            what: "Doors, windows and posts: no photo was found",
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

crate::home_detail!(Vec2::new(-981.0, 65.0));

pub static HOME: Home = Home {
    at: [-992.48, 61.78, 74.9],
    floor: 41.8,
    coat: Coat {
        wall: C(0xe9e6dd),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xe9e6dd),
        shutter: C(0x7e2f2a),
        roof: C(0x505256),
        door: C(0x7e2f2a),
    },
    parts: &[
        Part::new([0.2, 1.7, 9.6, 12.0], 7.4, 0.35, Crown::Hip(10.8)),
        Part::new([3.2, 1.4, 9.0, 5.0], 7.4, 0.3, Crown::Deep(9.8)),
        Part::new([1.9, 12.0, 7.6, 22.8], 7.0, 0.35, Crown::Deep(9.8)),
        Part::new([7.6, 16.3, 10.6, 22.6], 6.9, 0.1, Crown::Flat(0.0)),
        Part::new([0.5, 12.0, 1.9, 15.5], 3.1, 0.12, Crown::Shed(On::Right(0.0), 3.8)),
    ],
    // The bay in the front.
    turrets: &[Turret {
        middle: [6.1, 2.4],
        r: 2.6,
        sides: 8,
        from: None,
        eaves: 7.4,
        peak: 7.6,
        windows: &[
            (0, [0.5, 2.6]),
            (1, [0.5, 2.6]),
            (7, [0.5, 2.6]),
            (0, [4.3, 6.3]),
            (1, [4.3, 6.3]),
            (7, [4.3, 6.3]),
        ],
    }],
    walls: &[
        (
            On::Front(1.7),
            &[
                sash(&[1.6], 0.48, [0.5, 2.6]).shutters(),
                sash(&[1.6], 0.48, [4.3, 6.3]).shutters(),
            ],
        ),
        (
            On::Right(9.6),
            &[
                hole(Kind::Glazed, &[4.2], 0.5, [0.0, 2.3]),
                sash(&[7.6, 10.2], 0.48, [0.6, 2.6]),
                sash(&[4.2, 7.6, 10.2], 0.48, [4.3, 6.3]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[3.93, 7.0, 10.07], 0.48, [0.6, 2.6]).shutters(),
                sash(&[3.93, 7.0, 10.07], 0.48, [4.3, 6.3]).shutters(),
            ],
        ),
        (
            On::Left(1.9),
            &[
                sash(&[17.75, 20.85], 0.48, [0.6, 2.6]),
                sash(&[13.4, 16.8, 20.4], 0.48, [4.3, 6.2]),
            ],
        ),
        (
            On::Right(10.6),
            &[
                sash(&[18.3, 20.9], 0.48, [0.6, 2.6]),
                sash(&[18.3, 20.9], 0.48, [4.3, 6.2]),
            ],
        ),
        (
            On::Back(22.8),
            &[
                hole(Kind::Glazed, &[3.6], 0.48, [0.0, 2.1]),
                sash(&[6.0], 0.48, [0.7, 2.6]),
                sash(&[3.6, 6.0], 0.48, [4.3, 6.2]),
            ],
        ),
        (On::Back(22.6), &[sash(&[9.1], 0.48, [0.7, 2.6])]),
    ],
    porches: &[
        Porch {
            deck: [9.6, 1.8, 12.4, 8.0],
            y: [-0.06, 2.9],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[12.1, 2.1], [12.1, 5.0], [12.1, 7.7], [10.0, 2.1]],
            rails: &[
                &[[12.1, 2.3], [12.1, 4.8]],
                &[[12.1, 5.2], [12.1, 7.5]],
                &[[11.9, 7.7], [9.7, 7.7]],
            ],
            steps: &[([11.05, 1.8], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.4, 22.8, 4.8, 24.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.6, 24.2], On::Back(0.0), 1.3, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [8.6, 9.6],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [4.6, 14.4],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.6, 4.6],
            half: [0.35, 0.35],
            top: 10.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[&[[0.2, 0.2], [3.0, 0.2], [3.0, 1.6], [0.2, 1.6]]],
        paths: &[(Mat::Concrete, &[[11.05, 0.6], [11.0, -6.0]], 1.4)],
        shrubs: &[
            ([1.0, 0.9], 0.5, 0.9, Mat::DarkLeaf),
            ([2.3, 0.7], 0.45, 0.8, Mat::DarkLeaf),
        ],
        coolers: &[[11.6, 17.0]],
        trees: &[
            [-952.5, 58.0, 7.0, 26.9],
            [-956.0, 67.0, 6.0, 25.6],
            [-976.0, 73.4, 1.8, 3.5],
            [-993.2, 76.0, 5.0, 14.0],
        ],
        lot: &[[-948.9, 48.6], [-998.6, 63.2], [-994.4, 77.3], [-944.2, 63.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
