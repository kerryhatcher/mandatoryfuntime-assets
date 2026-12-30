//! 972 Magnolia St: a raised cottage of about 1850 in cream boards, low and broad, with a porch on paired posts with brackets across its whole front, shuttered windows, pale chimneys and a long straight walk between hedges.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0298"],
    address: "972 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, porch, posts, brackets, small pediment, door between lights, shutters, steps, rail, chimneys, hedges, walk",
            known: Known::Seen,
            from: "Photo of the tour Lights on Macon, looked at only",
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

crate::home_detail!(Vec2::new(-616.6, 283.5));

pub static HOME: Home = Home {
    at: [-616.77, 269.23, 148.7],
    floor: 17.34,
    coat: Coat {
        wall: C(0xeee0cc),
        boards: Some(0.14),
        base: C(0xe2ddd0),
        trim: C(0xf7f5ee),
        shutter: C(0xefece2),
        roof: C(0xb9bbb8),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.7, 2.9, 13.3, 17.1], 3.0, 0.35, Crown::Wide(6.5)),
        Part::new([7.4, 17.1, 13.0, 24.0], 2.9, 0.35, Crown::Deep(4.9)),
        Part::new([4.26, 28.23, 7.61, 35.06], 3.0, 0.0, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.9), &[hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15])]),
        (On::Back(17.1), &[sash(&[2.35, 5.65], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.7),
            &[
                sash(&[4.32, 7.16, 10.0, 12.84, 15.68], 0.46, [0.65, 2.55]),
                sash(&[10.0], 0.36, [3.35, 4.45]),
            ],
        ),
        (
            On::Right(13.3),
            &[
                sash(&[4.32, 7.16, 10.0, 12.84, 15.68], 0.46, [0.65, 2.55]),
                sash(&[10.0], 0.36, [3.35, 4.45]),
            ],
        ),
        (On::Front(17.1), &[sash(&[10.2], 0.36, [3.25, 4.0])]),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[11.6], 0.45, [0.0, 2.1]),
                sash(&[8.8], 0.46, [0.65, 2.55]),
                sash(&[10.2], 0.36, [3.25, 4.0]),
            ],
        ),
        (On::Left(7.4), &[sash(&[18.83, 22.27], 0.46, [0.65, 2.55])]),
        (On::Right(13.0), &[sash(&[18.83, 22.27], 0.46, [0.65, 2.55])]),
        (On::Front(28.23), &[hole(Kind::Garage, &[5.94], 1.25, [-0.3, 1.85])]),
        (
            On::Front(2.9),
            &[sash(&[2.3, 4.5, 9.5, 11.7], 0.45, [0.4, 2.3]).panes([3, 2]).shutters()],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.7, 0.0, 13.3, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Turned(0.1),
            posts: &[
                [1.0, 0.3],
                [4.0, 0.3],
                [5.95, 0.3],
                [8.05, 0.3],
                [10.0, 0.3],
                [13.0, 0.3],
                [1.0, 2.8],
                [13.0, 2.8],
            ],
            rails: &[
                &[[1.2, 0.3], [3.8, 0.3]],
                &[[4.2, 0.3], [5.75, 0.3]],
                &[[8.25, 0.3], [9.8, 0.3]],
                &[[10.2, 0.3], [12.8, 0.3]],
                &[[1.0, 0.5], [1.0, 2.6]],
                &[[13.0, 0.5], [13.0, 2.6]],
            ],
            steps: &[([7.0, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.8, 24.0, 12.4, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.6, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.0, 6.8],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0xe9e6dd),
        },
        Stack {
            at: [10.0, 6.8],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0xe9e6dd),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[7.0, -1.5], [7.0, -11.15]], 2.2)],
        shrubs: &[
            ([1.2, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([2.5, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([3.8, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([5.0, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([9.0, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([10.2, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([11.5, -1.0], 0.7, 1.2, Mat::DarkLeaf),
            ([12.8, -1.0], 0.7, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-610.0, 304.0, 7.0, 21.0],
            [-601.0, 306.5, 5.0, 18.5],
            [-602.5, 314.0, 7.0, 18.4],
            [-588.0, 314.0, 7.0, 15.2],
            [-590.0, 307.5, 3.0, 15.5],
            [-609.5, 292.0, 2.0, 14.9],
            [-603.5, 296.0, 2.0, 15.7],
            [-601.5, 299.5, 2.0, 18.5],
            [-594.5, 307.5, 2.5, 15.3],
            [-619.5, 268.0, 1.5, 3.8],
        ],
        lot: &[[-617.5, 262.9], [-634.9, 273.8], [-603.0, 322.1], [-585.2, 313.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
