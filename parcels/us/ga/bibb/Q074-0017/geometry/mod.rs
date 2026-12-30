//! 316 College Street: a long narrow house of 1880 with a gallery on both floors across its front and an angled bay at its side.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0017"],
    address: "316 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White walls, and a front gallery on two floors",
            known: Known::Seen,
            from: "The street front that the game had before, whose source was not noted; the height of the front roof in the lidar survey agrees",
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

crate::home_detail!(Vec2::new(-985.0, 52.0));

pub static HOME: Home = Home {
    at: [-998.73, 48.93, 73.6],
    floor: 41.6,
    coat: Coat {
        wall: C(0xe9e6dd),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55565a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.5, 4.3, 9.6, 16.2], 7.1, 0.35, Crown::Deep(10.6)),
        Part::new([0.2, 16.2, 9.1, 25.8], 7.0, 0.35, Crown::Deep(10.1)),
    ],
    turrets: &[Turret {
        middle: [9.2, 10.4],
        r: 1.8,
        sides: 8,
        from: None,
        eaves: 6.9,
        peak: 8.3,
        windows: &[
            (1, [0.6, 2.6]),
            (2, [0.6, 2.6]),
            (3, [0.6, 2.6]),
            (1, [4.2, 6.2]),
            (2, [4.2, 6.2]),
            (3, [4.2, 6.2]),
        ],
    }],
    walls: &[
        (
            On::Front(4.3),
            &[
                hole(Kind::Glazed, &[5.0], 0.5, [0.0, 2.3]).head(Head::Cornice),
                sash(&[2.2, 7.8], 0.5, [0.4, 2.6]).shutters(),
                sash(&[2.2, 7.8], 0.5, [4.2, 6.2]).shutters(),
                hole(Kind::Glazed, &[5.0], 0.5, [3.66, 5.9]),
                hole(Kind::Louvre, &[5.05], 0.4, [7.8, 8.8]),
            ],
        ),
        (
            On::Right(9.6),
            &[
                sash(&[5.6, 14.4], 0.48, [0.6, 2.6]),
                sash(&[5.6, 14.4], 0.48, [4.2, 6.2]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[18.4, 21.2, 24.0], 0.48, [0.6, 2.6]),
                sash(&[18.4, 21.2, 24.0], 0.48, [4.2, 6.1]),
            ],
        ),
        (
            On::Left(0.5),
            &[
                sash(&[6.38, 9.12, 11.88, 14.62], 0.48, [0.6, 2.6]),
                sash(&[6.38, 9.12, 11.88, 14.62], 0.48, [4.2, 6.2]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[18.4, 21.2, 24.0], 0.48, [0.6, 2.6]),
                sash(&[18.4, 21.2, 24.0], 0.48, [4.2, 6.1]),
            ],
        ),
        (
            On::Back(25.8),
            &[
                hole(Kind::Glazed, &[4.6], 0.48, [0.0, 2.1]),
                sash(&[2.0, 7.2], 0.48, [0.7, 2.6]),
                sash(&[2.0, 4.6, 7.2], 0.48, [4.2, 6.1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.5, 0.2, 11.6, 4.3],
            y: [-0.06, 2.95],
            beam: 0.4,
            over: 0.15,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[0.9, 0.5], [3.4, 0.5], [6.6, 0.5], [9.0, 0.5], [11.2, 0.5]],
            rails: &[
                &[[1.1, 0.5], [3.2, 0.5]],
                &[[6.8, 0.5], [8.8, 0.5]],
                &[[9.2, 0.5], [11.0, 0.5]],
                &[[0.9, 4.2], [0.9, 0.7]],
                &[[11.2, 0.7], [11.2, 4.2]],
            ],
            steps: &[([5.0, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.5, 0.2, 11.6, 4.3],
            y: [3.6, 6.1],
            beam: 0.4,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 7.0),
            post: Post::Square(0.12),
            posts: &[[0.9, 0.5], [3.4, 0.5], [6.6, 0.5], [9.0, 0.5], [11.2, 0.5]],
            rails: &[&[[0.9, 4.2], [0.9, 0.5], [11.2, 0.5], [11.2, 4.2]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.6, 4.3, 11.6, 6.8],
            y: [-0.06, 2.95],
            beam: 0.4,
            over: 0.15,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.14),
            posts: &[[11.2, 6.5]],
            rails: &[&[[11.2, 0.7], [11.2, 6.3]], &[[11.0, 6.5], [9.7, 6.5]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.6, 4.3, 11.6, 6.8],
            y: [3.6, 6.1],
            beam: 0.4,
            over: 0.3,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[11.2, 6.5]],
            rails: &[&[[11.2, 4.4], [11.2, 6.5], [9.7, 6.5]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.4, 25.8, 5.8, 27.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.6, 27.4], On::Back(0.0), 1.3, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.2, 9.4],
            half: [0.4, 0.6],
            top: 11.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [5.0, 16.2],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        beds: &[
            &[[0.6, -1.0], [4.0, -1.0], [4.0, 0.1], [0.6, 0.1]],
            &[[6.0, -1.0], [11.6, -1.0], [11.6, 0.1], [6.0, 0.1]],
        ],
        paths: &[(Mat::Concrete, &[[5.0, -1.4], [5.0, -4.0]], 1.5)],
        hedges: &[
            (&[[1.0, -0.5], [3.6, -0.5]], 0.7, 0.7),
            (&[[6.4, -0.5], [11.2, -0.5]], 0.7, 0.7),
        ],
        coolers: &[[10.4, 18.6]],
        trees: &[
            [-959.5, 41.0, 8.0, 27.3],
            [-970.6, 56.0, 4.5, 21.4],
            [-966.0, 50.4, 6.0, 20.4],
            [-1001.6, 52.6, 5.0, 12.0],
            [-998.0, 65.4, 2.0, 7.0],
        ],
        lot: &[[-952.7, 36.0], [-1002.2, 51.1], [-998.6, 63.2], [-948.9, 48.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
