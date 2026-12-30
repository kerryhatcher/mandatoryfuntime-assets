//! 1080 Magnolia Street: a blue-gray house on a brick base with a wide three-window dormer and a brick walk.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0307"],
    address: "1080 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Side gables, dormer, porch on square posts, glass door, brick walk, drive and retaining walls",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Front and back",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Roof vent and solar array",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Unseen openings, exact spacing of posts, sizes of planting and roof fittings",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-751.2, 356.4));

pub static HOME: Home = Home {
    at: [-751.56, 343.37, 148.3],
    floor: 20.13,
    coat: Coat {
        wall: C(0x82909d),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x55575a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.7, 4.0, 12.3, 16.5], 3.15, 0.35, Crown::Wide(6.2)),
        Part::new([3.9, 4.3, 8.8, 9.4], 5.1, 0.27, Crown::Deep(5.95)).on(3.4),
    ],
    lumps: &[([4.78, 14.18, 5.02, 14.42], 3.0, 4.65, C(0x666965))],
    walls: &[
        (
            On::Front(4.0),
            &[
                hole(Kind::Glazed, &[7.3], 0.48, [0.0, 2.15]),
                sash(&[2.15, 5.05, 10.85], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Back(16.5),
            &[
                hole(Kind::Glazed, &[7.95], 0.45, [0.0, 2.1]),
                sash(&[2.15, 5.05, 10.85], 0.46, [0.65, 2.55]),
            ],
        ),
        (
            On::Left(0.7),
            &[
                sash(&[5.56, 8.69, 11.81, 14.94], 0.46, [0.65, 2.55]),
                sash(&[10.25], 0.36, [3.5, 4.6]),
            ],
        ),
        (
            On::Right(12.3),
            &[
                sash(&[5.56, 8.69, 11.81, 14.94], 0.46, [0.65, 2.55]),
                sash(&[10.25], 0.36, [3.5, 4.6]),
            ],
        ),
        (
            On::Front(4.3),
            &[sash(&[5.1, 6.35, 7.6], 0.49, [3.85, 4.95]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.7, 1.6, 12.3, 4.0],
            y: [-0.06, 2.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.18, 0.86),
            posts: &[
                [1.0, 1.9],
                [3.75, 1.9],
                [6.25, 1.9],
                [8.35, 1.9],
                [9.25, 1.9],
                [12.0, 1.9],
                [1.0, 3.9],
                [12.0, 3.9],
            ],
            rails: &[
                &[[1.2, 1.9], [3.55, 1.9]],
                &[[3.95, 1.9], [6.05, 1.9]],
                &[[8.55, 1.9], [9.05, 1.9]],
                &[[9.45, 1.9], [11.8, 1.9]],
                &[[1.0, 2.1], [1.0, 3.7]],
                &[[12.0, 2.1], [12.0, 3.7]],
            ],
            steps: &[([7.3, 1.6], On::Front(0.0), 1.8, Mat::RedPaver)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.15, 16.5, 8.75, 17.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.95, 17.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        walls: &[(&[[1.3, 1.2], [0.5, -6.1], [6.35, -5.8]], 0.22, 0.45, Mat::RedBrick)],
        paved: &[(Mat::RedPaver, &[[-2.6, -8.0], [0.2, -8.0], [0.2, 15.0], [-2.6, 15.0]])],
        paths: &[(Mat::RedPaver, &[[7.3, 0.1], [7.3, -7.6]], 1.4)],
        shrubs: &[([10.0, 0.4], 1.35, 2.5, Mat::DarkLeaf)],
        trees: &[
            [-739.0, 389.0, 7.0, 10.7],
            [-736.0, 381.0, 3.0, 9.6],
            [-741.0, 369.5, 2.5, 9.5],
            [-726.5, 388.5, 7.0, 7.0],
            [-744.0, 382.0, 2.5, 7.9],
        ],
        lot: &[[-749.1, 345.0], [-762.6, 353.2], [-737.8, 393.9], [-721.4, 390.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
