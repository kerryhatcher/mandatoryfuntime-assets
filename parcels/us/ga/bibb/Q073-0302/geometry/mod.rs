//! 695 Orange Street: a row of four brick houses of 1910 that is one office building now: dark red walls, pale hoods over the windows, a bay and a small wooden porch at each of the four doors, gray steps, and one more porch toward Forsyth Street.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0302"],
    address: "695 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "East front: red brick, pale band under the edge of the roof, four bays, windows in pairs under pale hoods, porches with turned posts and a low rail on top, gray steps, lawn, palm, small trees",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Side to Forsyth Street: higher front part, bays, porch with lattice, arched windows, low brick wall at the sidewalk, palms, hedges",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "White flat roofs with machines, porches, parking places with their lines, walks and walls of brick",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Plan, roofs and heights, 1.2 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The back, the side to the parking places and what lies inside",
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

crate::home_detail!(Vec2::new(-729.4, 732.5));

pub static HOME: Home = Home {
    at: [-710.46, 748.31, -104.9],
    floor: 31.90,
    coat: Coat {
        wall: C(0x8a3b30),
        boards: None,
        base: C(0x7c352b),
        trim: C(0xd8cfb8),
        shutter: C(0x2a302e),
        roof: C(0xe4e3de),
        door: C(0x35302c),
    },
    parts: &[
        Part::new([2.4, 3.4, 36.6, 17.2], 8.6, 0.12, Crown::Flat(0.0)),
        Part::new([2.4, 17.2, 36.6, 25.4], 8.1, 0.12, Crown::Flat(0.0)),
        Part::new([0.4, 14.8, 2.4, 17.2], 8.6, 0.12, Crown::Flat(0.0)),
        Part::new([1.0, 4.9, 2.4, 8.4], 8.6, 0.12, Crown::Flat(0.0)),
        Part::new([36.6, 11.6, 37.9, 17.2], 8.6, 0.12, Crown::Flat(0.0)),
        Part::new([10.4, 1.8, 14.0, 3.4], 8.5, 0.2, Crown::Flat(0.0)),
        Part::new([17.8, 1.8, 22.0, 3.4], 8.5, 0.2, Crown::Flat(0.0)),
        Part::new([25.0, 1.8, 29.2, 3.4], 8.5, 0.2, Crown::Flat(0.0)),
        Part::new([32.2, 1.8, 36.6, 3.4], 8.5, 0.2, Crown::Flat(0.0)),
    ],
    units: &[
        ([7.0, 10.4], 8.65),
        ([10.4, 9.0], 8.65),
        ([12.0, 12.2], 8.65),
        ([20.4, 11.4], 8.65),
        ([24.2, 9.2], 8.65),
        ([25.6, 16.8], 8.65),
    ],
    walls: &[
        (
            On::Left(2.4),
            &[
                sash(&[4.1, 9.95, 13.05], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.1, 9.95, 13.05], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(36.6),
            &[
                sash(&[4.73, 7.4, 10.07], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.73, 7.4, 10.07], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(25.4),
            &[
                hole(Kind::Glazed, &[19.5], 0.45, [0.0, 2.1]),
                sash(
                    &[3.95, 7.06, 10.17, 13.28, 16.39, 22.61, 25.72, 28.83, 31.94, 35.05],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([1, 1]),
                sash(
                    &[3.95, 7.06, 10.17, 13.28, 16.39, 19.5, 22.61, 25.72, 28.83, 31.94, 35.05],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([1, 1]),
            ],
        ),
        (
            On::Left(2.4),
            &[
                sash(&[18.57, 21.3, 24.03], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[18.57, 21.3, 24.03], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(36.6),
            &[
                sash(&[18.57, 21.3, 24.03], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[18.57, 21.3, 24.03], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(14.8),
            &[
                sash(&[1.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.2),
            &[
                sash(&[1.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[16.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[16.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(4.9),
            &[
                sash(&[1.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(8.4),
            &[
                sash(&[1.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                sash(&[6.65], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.65], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(11.6),
            &[
                sash(&[37.25], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[37.25], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.2),
            &[
                sash(&[37.25], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[37.25], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(37.9),
            &[
                sash(&[13.0, 15.8], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[13.0, 15.8], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[8.4, 16.2, 23.8, 31.0], 0.5, [0.0, 2.2]),
                sash(&[4.6, 8.4, 16.2, 23.8, 31.0], 0.45, [4.9, 7.1]).panes([1, 1]),
                sash(&[4.6], 0.45, [0.5, 2.7]).panes([1, 1]),
            ],
        ),
        (
            On::Front(1.8),
            &[
                sash(&[11.45, 12.95], 0.45, [0.4, 2.7]).panes([1, 1]),
                sash(&[11.45, 12.95], 0.45, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (
            On::Front(1.8),
            &[
                sash(&[19.15, 20.65], 0.45, [0.4, 2.7]).panes([1, 1]),
                sash(&[19.15, 20.65], 0.45, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (
            On::Front(1.8),
            &[
                sash(&[26.35, 27.85], 0.45, [0.4, 2.7]).panes([1, 1]),
                sash(&[26.35, 27.85], 0.45, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (
            On::Front(1.8),
            &[
                sash(&[33.65, 35.15], 0.45, [0.4, 2.7]).panes([1, 1]),
                sash(&[33.65, 35.15], 0.45, [4.9, 7.1]).panes([1, 1]),
            ],
        ),
        (On::Left(2.4), &[hole(Kind::Glazed, &[11.6], 0.5, [0.0, 2.2])]),
    ],
    porches: &[
        Porch {
            deck: [18.7, 25.4, 20.3, 26.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([19.5, 26.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.2, 0.2, 10.4, 3.4],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[7.4, 0.4], [10.25, 0.4]],
            crest: &[&[[7.3, 0.3], [10.4, 0.3]]],
            steps: &[([8.4, 0.2], On::Front(0.0), 1.6, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.4, 0.2, 14.2, 1.8],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[12.2, 0.4], [14.0, 0.4]],
            rails: &[&[[10.5, 0.4], [14.0, 0.4], [14.0, 1.7]]],
            crest: &[&[[10.4, 0.3], [14.1, 0.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [15.0, 0.2, 17.8, 3.4],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[15.2, 0.4], [17.65, 0.4]],
            crest: &[&[[15.1, 0.3], [17.8, 0.3]]],
            steps: &[([16.2, 0.2], On::Front(0.0), 1.6, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.8, 0.2, 22.2, 1.8],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[19.9, 0.4], [22.0, 0.4]],
            rails: &[&[[17.9, 0.4], [22.0, 0.4], [22.0, 1.7]]],
            crest: &[&[[17.8, 0.3], [22.1, 0.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [22.6, 0.2, 25.0, 3.4],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[22.8, 0.4], [24.85, 0.4]],
            crest: &[&[[22.7, 0.3], [25.0, 0.3]]],
            steps: &[([23.8, 0.2], On::Front(0.0), 1.6, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [25.0, 0.2, 29.4, 1.8],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[27.1, 0.4], [29.2, 0.4]],
            rails: &[&[[25.1, 0.4], [29.2, 0.4], [29.2, 1.7]]],
            crest: &[&[[25.0, 0.3], [29.3, 0.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [29.8, 0.2, 32.2, 3.4],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[30.0, 0.4], [32.05, 0.4]],
            crest: &[&[[29.9, 0.3], [32.2, 0.3]]],
            steps: &[([31.0, 0.2], On::Front(0.0), 1.6, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [32.2, 0.2, 36.8, 1.8],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[34.4, 0.4], [36.6, 0.4]],
            rails: &[&[[32.3, 0.4], [36.6, 0.4], [36.6, 1.7]]],
            crest: &[&[[32.2, 0.3], [36.7, 0.3]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.45, 8.6, 2.4, 14.6],
            y: [-0.06, 3.15],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[-0.25, 8.8], [-0.25, 11.6], [-0.25, 14.4]],
            rails: &[&[[-0.25, 9.0], [-0.25, 11.4]], &[[-0.25, 8.8], [2.3, 8.8]]],
            crest: &[&[[-0.35, 8.7], [-0.35, 14.5]]],
            steps: &[([-0.45, 13.0], On::Left(0.0), 1.6, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[-1.0, 27.6], [59.0, 27.6], [59.0, 45.8], [-1.0, 45.8]]),
            (
                Mat::Asphalt,
                &[[43.0, -10.0], [59.0, -10.0], [59.0, 27.6], [43.0, 27.6]],
            ),
            (Mat::RedPaver, &[[38.4, 2.0], [40.6, 2.0], [40.6, 25.4], [38.4, 25.4]]),
        ],
        paths: &[
            (Mat::WhitePaint, &[[3.0, 41.2], [3.0, 45.6]], 0.1),
            (Mat::WhitePaint, &[[5.68, 41.2], [5.68, 45.6]], 0.1),
            (Mat::WhitePaint, &[[8.36, 41.2], [8.36, 45.6]], 0.1),
            (Mat::WhitePaint, &[[11.04, 41.2], [11.04, 45.6]], 0.1),
            (Mat::WhitePaint, &[[13.72, 41.2], [13.72, 45.6]], 0.1),
            (Mat::WhitePaint, &[[16.4, 41.2], [16.4, 45.6]], 0.1),
            (Mat::WhitePaint, &[[19.08, 41.2], [19.08, 45.6]], 0.1),
            (Mat::WhitePaint, &[[21.76, 41.2], [21.76, 45.6]], 0.1),
            (Mat::WhitePaint, &[[24.44, 41.2], [24.44, 45.6]], 0.1),
            (Mat::WhitePaint, &[[27.12, 41.2], [27.12, 45.6]], 0.1),
            (Mat::WhitePaint, &[[29.8, 41.2], [29.8, 45.6]], 0.1),
            (Mat::WhitePaint, &[[32.48, 41.2], [32.48, 45.6]], 0.1),
            (Mat::WhitePaint, &[[1.0, 28.4], [1.0, 32.8]], 0.1),
            (Mat::WhitePaint, &[[3.68, 28.4], [3.68, 32.8]], 0.1),
            (Mat::WhitePaint, &[[6.36, 28.4], [6.36, 32.8]], 0.1),
            (Mat::WhitePaint, &[[9.04, 28.4], [9.04, 32.8]], 0.1),
            (Mat::WhitePaint, &[[11.72, 28.4], [11.72, 32.8]], 0.1),
            (Mat::WhitePaint, &[[14.4, 28.4], [14.4, 32.8]], 0.1),
            (Mat::WhitePaint, &[[17.08, 28.4], [17.08, 32.8]], 0.1),
            (Mat::WhitePaint, &[[19.76, 28.4], [19.76, 32.8]], 0.1),
            (Mat::WhitePaint, &[[22.44, 28.4], [22.44, 32.8]], 0.1),
            (Mat::WhitePaint, &[[25.12, 28.4], [25.12, 32.8]], 0.1),
            (Mat::WhitePaint, &[[27.8, 28.4], [27.8, 32.8]], 0.1),
            (Mat::WhitePaint, &[[30.48, 28.4], [30.48, 32.8]], 0.1),
            (Mat::WhitePaint, &[[43.4, 3.0], [47.8, 3.0]], 0.1),
            (Mat::WhitePaint, &[[43.4, 5.65], [47.8, 5.65]], 0.1),
            (Mat::WhitePaint, &[[43.4, 8.3], [47.8, 8.3]], 0.1),
            (Mat::WhitePaint, &[[43.4, 10.95], [47.8, 10.95]], 0.1),
            (Mat::WhitePaint, &[[43.4, 13.6], [47.8, 13.6]], 0.1),
            (Mat::WhitePaint, &[[43.4, 16.25], [47.8, 16.25]], 0.1),
            (Mat::WhitePaint, &[[43.4, 18.9], [47.8, 18.9]], 0.1),
            (Mat::WhitePaint, &[[43.4, 21.55], [47.8, 21.55]], 0.1),
            (Mat::WhitePaint, &[[43.4, 24.2], [47.8, 24.2]], 0.1),
            (Mat::WhitePaint, &[[54.0, 3.0], [58.4, 3.0]], 0.1),
            (Mat::WhitePaint, &[[54.0, 5.65], [58.4, 5.65]], 0.1),
            (Mat::WhitePaint, &[[54.0, 8.3], [58.4, 8.3]], 0.1),
            (Mat::WhitePaint, &[[54.0, 10.95], [58.4, 10.95]], 0.1),
            (Mat::WhitePaint, &[[54.0, 13.6], [58.4, 13.6]], 0.1),
            (Mat::WhitePaint, &[[54.0, 16.25], [58.4, 16.25]], 0.1),
            (Mat::WhitePaint, &[[54.0, 18.9], [58.4, 18.9]], 0.1),
            (Mat::WhitePaint, &[[54.0, 21.55], [58.4, 21.55]], 0.1),
            (Mat::WhitePaint, &[[54.0, 24.2], [58.4, 24.2]], 0.1),
            (Mat::WhitePaint, &[[54.0, 26.85], [58.4, 26.85]], 0.1),
            (Mat::WhitePaint, &[[54.0, 29.5], [58.4, 29.5]], 0.1),
            (Mat::WhitePaint, &[[54.0, 32.15], [58.4, 32.15]], 0.1),
            (Mat::WhitePaint, &[[54.0, 34.8], [58.4, 34.8]], 0.1),
            (Mat::WhitePaint, &[[54.0, 37.45], [58.4, 37.45]], 0.1),
            (
                Mat::Concrete,
                &[
                    [7.0, -4.6],
                    [9.4, -4.6],
                    [11.3, -5.5],
                    [12.9, -5.5],
                    [15.2, -4.6],
                    [42.0, -4.6],
                ],
                1.4,
            ),
            (Mat::Concrete, &[[8.4, -2.4], [8.4, -4.6]], 1.4),
            (Mat::Concrete, &[[16.2, -2.4], [16.2, -4.6]], 1.4),
            (Mat::Concrete, &[[23.8, -2.4], [23.8, -4.6]], 1.4),
            (Mat::Concrete, &[[31.0, -2.4], [31.0, -4.6]], 1.4),
        ],
        shrubs: &[
            ([18.8, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([20.2, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([26.0, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([27.4, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([33.2, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([34.6, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([36.0, -1.0], 0.8, 0.9, Mat::DarkLeaf),
            ([21.0, -3.4], 1.5, 2.2, Mat::DarkLeaf),
            ([33.4, -3.4], 1.4, 2.3, Mat::DarkLeaf),
        ],
        trees: &[
            [-774.0, 704.0, 4.0, 15.5],
            [-777.5, 710.5, 3.0, 13.4],
            [-768.9, 707.1, 4.5, 13.0],
            [-771.0, 709.0, 2.5, 12.2],
            [-773.5, 719.0, 3.5, 10.8],
            [-710.0, 743.0, 2.5, 13.7],
            [-714.0, 742.0, 2.5, 11.8],
            [-733.0, 757.5, 1.5, 11.0],
            [-713.5, 746.5, 2.0, 12.3],
            [-733.5, 752.9, 1.5, 10.1],
            [-711.5, 749.5, 2.0, 7.5],
            [-730.0, 751.9, 1.5, 10.3],
            [-724.8, 752.5, 1.5, 11.7],
            [-709.5, 735.5, 2.5, 6.6],
            [-739.0, 759.0, 2.5, 4.6],
            [-719.0, 751.5, 1.5, 6.1],
        ],
        lot: &[
            [-743.2, 695.4],
            [-784.0, 706.3],
            [-779.6, 724.1],
            [-766.3, 720.6],
            [-754.4, 765.7],
            [-710.9, 750.8],
            [-699.8, 746.5],
            [-710.9, 705.1],
            [-717.3, 706.9],
            [-722.6, 689.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
