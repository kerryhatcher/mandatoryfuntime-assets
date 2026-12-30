//! 1063 Magnolia Street: a white two-story house with a green roof, a bracketed gable and a green door at the left of the porch.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0261"],
    address: "1063 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tan porch wall, white square posts and rails, brick stair, green door, three upper windows, two chimneys and right gable",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Front elevation",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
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

crate::home_detail!(Vec2::new(-753.3, 305.7));

pub static HOME: Home = Home {
    at: [-752.35, 317.56, -32.1],
    floor: 19.36,
    coat: Coat {
        wall: C(0xf6f2e9),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x485948),
        door: C(0x274634),
    },
    parts: &[
        Part::new([0.3, 3.2, 9.1, 15.9], 6.8, 0.35, Crown::Hip(8.5)).brackets(),
        Part::new([0.3, 15.9, 6.4, 17.7], 3.2, 0.12, Crown::Flat(0.0)),
        Part::new([4.3, 3.2, 9.1, 8.5], 6.8, 0.4, Crown::Deep(8.6))
            .on(6.6)
            .brackets(),
    ],
    skins: &[Skin(On::Front(3.2), [0.31, 9.09], [0.01, 2.8], 0.01, C(0xc1aa87))],
    walls: &[
        (
            On::Front(3.2),
            &[
                sash(&[1.77, 4.7, 7.63], 0.46, [4.05, 5.4]).panes([3, 1]),
                hole(Kind::Glazed, &[2.1], 0.48, [0.0, 2.15]),
                sash(&[4.7, 7.63], 0.46, [0.65, 2.55]).panes([3, 1]),
            ],
        ),
        (
            On::Back(15.9),
            &[
                sash(&[7.7], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[1.77, 4.7, 7.63], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Left(0.3),
            &[
                sash(&[4.79, 7.96, 11.14, 14.31], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[4.79, 7.96, 11.14, 14.31], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[4.79, 7.96, 11.14, 14.31], 0.46, [0.65, 2.55]).panes([3, 1]),
                sash(&[4.79, 7.96, 11.14, 14.31], 0.46, [4.15, 5.9]).panes([3, 1]),
            ],
        ),
        (
            On::Back(17.7),
            &[
                hole(Kind::Glazed, &[4.88], 0.45, [0.0, 2.1]),
                sash(&[1.83], 0.46, [0.65, 2.55]).panes([3, 1]),
            ],
        ),
        (On::Left(0.3), &[sash(&[16.8], 0.46, [0.65, 2.55]).panes([3, 1])]),
        (On::Right(6.4), &[sash(&[16.8], 0.46, [0.65, 2.55]).panes([3, 1])]),
        (On::Front(3.2), &[sash(&[6.7], 0.4, [7.1, 7.95]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.0, 9.1, 3.2],
            y: [-0.06, 2.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.21),
            posts: &[[0.6, 0.3], [3.33, 0.3], [6.07, 0.3], [8.8, 0.3], [0.6, 3.1], [8.8, 3.1]],
            rails: &[
                &[[3.53, 0.3], [5.87, 0.3]],
                &[[6.27, 0.3], [8.6, 0.3]],
                &[[0.6, 0.5], [0.6, 2.9]],
                &[[8.8, 0.5], [8.8, 2.9]],
            ],
            steps: &[([2.1, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.08, 17.7, 5.67, 18.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.88, 18.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [0.7, 8.4],
            half: [0.5, 0.4],
            top: 9.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.6, 12.0],
            half: [0.5, 0.4],
            top: 9.1,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[2.1, -1.5], [2.1, -3.4]], 1.4)],
        trees: &[[-768.5, 288.5, 7.0, 17.3], [-762.0, 294.0, 7.0, 16.7]],
        lot: &[[-760.5, 283.4], [-769.9, 289.1], [-753.2, 315.7], [-744.1, 310.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
