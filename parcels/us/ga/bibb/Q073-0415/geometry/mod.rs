//! 781 College Street: a tall blue wooden house of about 1887 with white trim: a gable with toothed boards over a bay at its right, a porch over a porch at its left, and a low porch that wraps round its left side. A covered swimming pool lies behind.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0415"],
    address: "781 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue boards, white trim, gable, bay with tall windows, two porches one over the other, brackets, walk and steps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "Pool under a blue cover with an edge of brick, board fence",
            known: Known::Seen,
            from: "Photo of the county assessor of 2021",
        },
        Evidence {
            what: "Gray then; drive at the right, clipped hedge at the left, pole at the street",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Flat white top of the roof, pool: the county map has it as a building",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Wrapped porch, bay, parts behind, pool of 16 by 32 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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

crate::home_detail!(Vec2::new(-917.8, 959.6));

pub static HOME: Home = Home {
    at: [-909.66, 972.63, -62.1],
    floor: 37.22,
    coat: Coat {
        wall: C(0x8796bf),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xf4f3ee),
        shutter: C(0x2a302e),
        roof: C(0x55585d),
        door: C(0x4a3326),
    },
    parts: &[
        Part::new(
            [2.5, 3.9, 16.0, 13.3],
            8.2,
            0.35,
            Crown::Deck([6.0, 7.0, 14.0, 11.4], 11.0),
        ),
        Part::new([2.5, 13.3, 6.4, 18.8], 5.4, 0.12, Crown::Flat(0.0)),
        Part::new([6.4, 13.3, 16.4, 18.8], 6.9, 0.35, Crown::Shed(On::Front(0.0), 8.0)).brackets(),
        Part::new([2.8, 18.8, 6.4, 26.6], 4.6, 0.12, Crown::Flat(0.0)),
        Part::new([6.4, 18.8, 11.2, 21.9], 7.0, 0.12, Crown::Flat(0.0)),
        Part::new([6.4, 21.9, 10.2, 27.2], 2.7, 0.12, Crown::Flat(0.0)),
        Part::new([10.6, 2.2, 15.9, 3.9], 8.2, 0.12, Crown::Bare),
        Part::new([10.6, 2.2, 15.9, 8.6], 8.2, 0.45, Crown::Deep(10.6))
            .on(7.8)
            .brackets(),
    ],
    walls: &[
        (On::Front(3.9), &[hole(Kind::Glazed, &[8.7], 0.48, [0.0, 2.15])]),
        (
            On::Left(2.5),
            &[sash(&[5.47, 8.6, 11.73], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(16.0),
            &[
                sash(&[5.47, 8.6, 11.73], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.47, 8.6, 11.73], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Left(2.5), &[sash(&[14.68, 17.43], 0.46, [0.65, 2.3]).panes([1, 1])]),
        (
            On::Back(18.8),
            &[
                sash(&[12.5, 15.1], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.5, 15.1], 0.46, [4.2, 6.15]).panes([1, 1]),
            ],
        ),
        (
            On::Right(16.4),
            &[
                sash(&[14.68, 17.43], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[14.68, 17.43], 0.46, [4.2, 6.15]).panes([1, 1]),
            ],
        ),
        (On::Back(26.6), &[sash(&[4.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(2.8),
            &[sash(&[20.1, 22.7, 25.3], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(21.9), &[sash(&[7.6, 10.0], 0.46, [4.25, 6.2]).panes([1, 1])]),
        (
            On::Right(11.2),
            &[
                sash(&[20.35], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[20.35], 0.46, [4.25, 6.2]).panes([1, 1]),
            ],
        ),
        (On::Back(27.2), &[hole(Kind::Glazed, &[8.3], 0.45, [0.0, 2.1])]),
        (
            On::Right(10.2),
            &[sash(&[23.22, 25.88], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Front(3.9),
            &[
                sash(&[4.0, 6.4], 0.48, [0.2, 2.9]).panes([1, 1]),
                hole(Kind::Glazed, &[8.6], 0.45, [4.35, 6.6]),
                sash(&[6.4, 4.0], 0.45, [4.8, 7.0]).panes([1, 1]),
            ],
        ),
        (
            On::Front(2.2),
            &[
                sash(&[12.1, 13.25, 14.4], 0.45, [0.4, 3.0]).panes([1, 1]),
                sash(&[12.35, 13.25, 14.15], 0.4, [4.9, 7.1]).panes([2, 2]),
                hole(Kind::Louvre, &[13.25], 0.35, [8.9, 9.6]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.5, 1.4, 10.6, 3.9],
            y: [-0.06, 3.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[2.8, 1.7], [5.3, 1.7], [7.65, 1.7], [9.75, 1.7], [10.3, 3.8]],
            rails: &[
                &[[3.0, 1.7], [5.1, 1.7]],
                &[[5.5, 1.7], [7.45, 1.7]],
                &[[10.3, 1.9], [10.3, 3.6]],
            ],
            steps: &[([8.7, 1.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 1.4, 2.5, 18.0],
            y: [-0.06, 3.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[
                [0.3, 1.7],
                [2.2, 1.7],
                [0.3, 4.4],
                [0.3, 7.1],
                [0.3, 9.8],
                [0.3, 12.5],
                [0.3, 15.2],
                [0.3, 17.9],
                [2.2, 17.7],
            ],
            rails: &[
                &[[0.5, 1.7], [2.0, 1.7]],
                &[[0.3, 1.9], [0.3, 4.2]],
                &[[0.3, 4.6], [0.3, 6.9]],
                &[[0.3, 7.3], [0.3, 9.6]],
                &[[0.3, 10.0], [0.3, 12.3]],
                &[[0.3, 12.7], [0.3, 15.0]],
                &[[0.3, 15.4], [0.3, 17.7]],
                &[[0.5, 17.7], [2.0, 17.7]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.5, 27.2, 9.1, 28.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.3, 28.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.4, 1.6, 10.6, 3.9],
            y: [4.35, 7.2],
            beam: 0.35,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[5.6, 1.8], [8.0, 1.8], [10.4, 1.8]],
            rails: &[&[[5.6, 3.8], [5.6, 1.8], [10.4, 1.8]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.6, 0.2, 16.0, 2.2],
            y: [-0.06, 3.7],
            beam: 0.35,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[10.8, 0.4], [13.3, 0.4], [15.8, 0.4]],
            rails: &[&[[10.9, 0.4], [15.8, 0.4], [15.8, 2.1]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.0, 7.2],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.9, 10.4],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[
            (Mat::RedPaver, &[[-0.6, 34.7], [12.3, 34.7], [12.3, 41.4], [-0.6, 41.4]]),
            (Mat::Navy, &[[-0.0, 35.4], [11.6, 35.4], [11.6, 40.8], [-0.0, 40.8]]),
            (Mat::Concrete, &[[17.0, -6.5], [19.6, -6.5], [19.6, 20.0], [17.0, 20.0]]),
        ],
        paths: &[(Mat::RedPaver, &[[8.7, -0.1], [8.7, -11.5]], 1.3)],
        shrubs: &[
            ([11.4, -0.6], 0.8, 0.9, Mat::DarkLeaf),
            ([12.8, -0.6], 0.8, 0.9, Mat::DarkLeaf),
            ([14.4, -0.6], 0.8, 0.9, Mat::DarkLeaf),
            ([3.6, 0.7], 0.8, 1.0, Mat::DarkLeaf),
            ([5.2, 0.7], 0.8, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-937.5, 956.5, 4.5, 18.5],
            [-919.5, 945.5, 4.0, 12.3],
            [-932.5, 938.5, 5.0, 11.8],
        ],
        lot: &[[-898.5, 955.8], [-938.5, 935.1], [-948.3, 955.2], [-908.0, 976.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
