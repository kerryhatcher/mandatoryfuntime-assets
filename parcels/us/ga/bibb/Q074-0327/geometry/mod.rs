//! 479 Spring St: a large house of about 1900 with a dark roof in hips and gables, a porch with white trim, azaleas and a broad walk between clipped hedges.
//!
//! Sources are in `notes/spring-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0327"],
    address: "479 Spring St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Porch with white edge, walk between hedges, azaleas, roofs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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
    also: &[Vec2::new(-542.6, 285.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-530.1, 283.2));

pub static HOME: Home = Home {
    at: [-521.30, 289.70, -97.9],
    floor: 22.08,
    coat: Coat {
        wall: C(0xe9e5da),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf6f4ee),
        shutter: C(0x2a302e),
        roof: C(0x565a5f),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.0, 2.6, 15.2, 12.7], 7.0, 0.35, Crown::Hip(10.9)),
        Part::new([4.0, 12.7, 10.4, 18.1], 6.8, 0.35, Crown::Deep(9.4)),
        Part::new([10.4, 12.7, 15.2, 18.1], 3.8, 0.35, Crown::Shed(On::Left(0.0), 5.0)),
        Part::new([1.0, 12.7, 4.0, 18.1], 4.4, 0.12, Crown::Flat(0.0)),
        Part::new([3.3, 18.1, 12.0, 23.9], 3.4, 0.35, Crown::Wide(4.9)),
        Part::new([1.6, 2.54, 6.2, 9.0], 7.0, 0.4, Crown::Deep(9.8)).on(6.6),
        Part::new([10.0, 2.54, 14.6, 9.0], 7.0, 0.4, Crown::Deep(9.8)).on(6.6),
    ],
    walls: &[
        (
            On::Front(2.6),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[2.42, 5.26, 10.94, 13.78], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                sash(&[4.28, 7.65, 11.02], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.28, 7.65, 11.02], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (
            On::Right(15.2),
            &[
                sash(&[4.28, 7.65, 11.02], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.28, 7.65, 11.02], 0.46, [4.25, 6.2]).panes([2, 1]),
            ],
        ),
        (On::Front(12.7), &[sash(&[7.2], 0.36, [7.15, 8.23]).panes([2, 1])]),
        (
            On::Back(18.1),
            &[
                sash(&[5.6, 8.8], 0.46, [4.15, 5.9]).panes([2, 1]),
                sash(&[7.2], 0.36, [7.15, 8.23]).panes([2, 1]),
            ],
        ),
        (On::Back(18.1), &[sash(&[13.6], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Right(15.2),
            &[sash(&[14.05, 16.75], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (On::Back(18.1), &[sash(&[2.1], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Left(1.0),
            &[sash(&[14.05, 16.75], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Back(23.9),
            &[
                hole(Kind::Glazed, &[7.65], 0.45, [0.0, 2.1]),
                sash(&[4.75, 10.55], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Left(3.3),
            &[sash(&[19.55, 22.45], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
        (
            On::Right(12.0),
            &[sash(&[19.55, 22.45], 0.46, [0.65, 2.75]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.0, -0.2, 15.2, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Doric(0.17),
            posts: &[
                [1.3, 0.1],
                [4.02, 0.1],
                [6.55, 0.1],
                [8.65, 0.1],
                [9.46, 0.1],
                [12.18, 0.1],
                [14.9, 0.1],
                [1.3, 2.5],
                [14.9, 2.5],
            ],
            rails: &[
                &[[1.5, 0.1], [3.82, 0.1]],
                &[[4.22, 0.1], [6.35, 0.1]],
                &[[8.85, 0.1], [9.26, 0.1]],
                &[[9.66, 0.1], [11.98, 0.1]],
                &[[12.38, 0.1], [14.7, 0.1]],
                &[[1.3, 0.3], [1.3, 2.3]],
                &[[14.9, 0.3], [14.9, 2.3]],
            ],
            steps: &[([7.6, -0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.85, 23.9, 8.45, 25.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.65, 25.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.7], [7.6, -8.49]], 2.0)],
        shrubs: &[
            ([2.4, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([4.2, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([11.0, -1.0], 0.7, 1.1, Mat::DarkLeaf),
            ([12.8, -1.0], 0.7, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-531.5, 293.5, 4.0, 15.6],
            [-547.5, 295.0, 7.0, 14.9],
            [-541.0, 296.0, 7.0, 15.4],
            [-550.0, 276.5, 7.0, 14.0],
            [-543.5, 292.0, 4.0, 14.0],
            [-518.0, 290.5, 6.0, 5.9],
        ],
        lot: &[[-550.0, 297.9], [-515.0, 292.3], [-515.1, 271.7], [-553.3, 276.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
