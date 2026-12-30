//! 111 Buford Place: a house of 1926 of yellow-buff brick with two storeys, tall round-headed windows, a round porch of two tiers on slim white columns and a chimney near each end.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P071-0295"],
    address: "111 Buford Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, white cornice with brackets, round porch with its rail, arched door, round-headed windows, chimneys, terrace of red tiles, walk, stone benches, brick walls with stone caps, iron fence",
            known: Known::Seen,
            from: "Photos in county packets of 2023 and 2026, looked at only",
        },
        Evidence {
            what: "Hipped roof, terrace and its urns, deck behind, garage",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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
    also: &[Vec2::new(-2900.9, 875.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-2913.0, 890.0));

pub static HOME: Home = Home {
    at: [-2923.40, 889.86, 51.1],
    floor: 47.21,
    coat: Coat {
        wall: C(0xc9a261),
        boards: None,
        base: C(0xb89052),
        trim: C(0xf4f1e8),
        shutter: C(0x2a302e),
        roof: C(0x7d8387),
        door: C(0x2a2622),
    },
    parts: &[
        Part::new([0.0, 1.4, 12.7, 13.2], 6.7, 0.35, Crown::Hip(10.4)).brackets(),
        Part::new([0.0, 13.2, 5.5, 14.9], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.0)),
        Part::new([-0.11, 23.37, 6.48, 29.74], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(1.4), &[hole(Kind::Glazed, &[9.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.2),
            &[
                sash(&[7.23, 10.88], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.59, 4.76, 7.94, 11.11], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[2.88, 5.82, 8.77, 11.72], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[2.88, 5.82, 8.77, 11.72], 0.46, [4.1, 5.85]).panes([3, 2]),
            ],
        ),
        (
            On::Back(14.9),
            &[
                hole(Kind::Glazed, &[4.12], 0.45, [0.0, 2.1]),
                sash(&[1.38], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (On::Left(0.0), &[sash(&[14.05], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Right(5.5), &[sash(&[14.05], 0.46, [0.65, 2.55]).panes([3, 2])]),
        (On::Front(23.37), &[hole(Kind::Garage, &[3.19], 1.25, [-0.65, 1.5])]),
        (
            On::Front(1.4),
            &[
                sash(&[1.8, 4.2, 6.6], 0.5, [4.3, 6.0]).panes([3, 3]),
                sash(&[11.7], 0.45, [4.3, 6.0]).panes([3, 3]),
                hole(Kind::Glazed, &[9.6], 0.5, [3.75, 5.9]),
                hole(Kind::Arched(3), &[1.8, 4.2, 6.6], 0.6, [0.35, 2.9]),
            ],
        ),
        (
            On::Right(12.7),
            &[
                sash(&[3.0, 6.4, 10.0], 0.5, [4.3, 6.0]).panes([3, 3]),
                hole(Kind::Arched(3), &[3.0, 6.4, 10.0], 0.6, [0.35, 2.9]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.33, 14.9, 4.92, 16.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.12, 16.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.0, -0.9, 11.2, 1.4],
            y: [-0.06, 3.1],
            beam: 0.35,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.11),
            posts: &[[8.2, -0.1], [8.7, -0.7], [10.5, -0.7], [11.0, -0.1]],
            steps: &[([9.6, -0.9], On::Front(0.0), 2.0, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.2, -0.7, 11.0, 1.4],
            y: [3.6, 6.2],
            beam: 0.35,
            over: 0.2,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.1),
            posts: &[[8.4, 0.0], [8.8, -0.5], [10.4, -0.5], [10.8, 0.0]],
            rails: &[&[[8.4, 0.0], [8.8, -0.5], [10.4, -0.5], [10.8, 0.0]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.8, 8.0],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0xb89052),
        },
        Stack {
            at: [11.0, 8.0],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0xb89052),
        },
    ],
    yard: Yard {
        paths: &[
            (Mat::Concrete, &[[9.6, -0.1], [9.6, -8.0]], 1.6),
            (Mat::Concrete, &[[9.6, -2.0], [9.6, -8.8]], 1.6),
        ],
        shrubs: &[
            ([1.0, 0.4], 0.8, 1.1, Mat::DarkLeaf),
            ([2.8, 0.4], 0.8, 1.1, Mat::DarkLeaf),
            ([4.6, 0.4], 0.8, 1.1, Mat::DarkLeaf),
            ([6.6, 0.4], 0.8, 1.1, Mat::DarkLeaf),
            ([17.0, -6.0], 1.1, 2.6, Mat::DarkLeaf),
            ([17.2, -3.4], 1.1, 2.6, Mat::DarkLeaf),
            ([17.4, -0.8], 1.1, 2.6, Mat::DarkLeaf),
            ([17.6, 1.8], 1.1, 2.6, Mat::DarkLeaf),
            ([17.8, 4.4], 1.1, 2.6, Mat::DarkLeaf),
            ([18.0, 7.0], 1.1, 2.6, Mat::DarkLeaf),
        ],
        fences: &[(&[[21.6, -2.1], [21.7, 16.4]], 1.3, Fence::Iron)],
        walls: &[(&[[23.4, 17.6], [23.2, 22.9]], 0.3, 0.6, Mat::RedBrick)],
        trees: &[
            [-2907.0, 876.0, 4.8, 29.2],
            [-2901.5, 862.5, 6.5, 27.5],
            [-2890.0, 880.0, 7.0, 24.1],
            [-2885.0, 883.0, 7.0, 23.3],
            [-2903.5, 903.5, 5.5, 19.8],
            [-2935.5, 879.5, 7.0, 19.4],
            [-2913.0, 863.0, 7.0, 16.0],
            [-2920.0, 859.5, 7.0, 15.5],
            [-2928.5, 889.0, 7.0, 14.2],
            [-2897.0, 898.0, 4.5, 9.6],
        ],
        lot: &[[-2879.6, 884.4], [-2909.8, 844.4], [-2947.0, 875.3], [-2915.0, 913.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
