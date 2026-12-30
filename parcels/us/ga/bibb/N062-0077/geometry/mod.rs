//! 3769 Ridge Avenue: Alexander IV, a school of 1932 that became homes for older people in 2022: a long low building of red-brown brick with cream stucco and dark timber in its gables, and new wings behind it round two gardens.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["N062-0077"],
    address: "3769 Ridge Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, stucco with half timber in the gables and bays, brown roofs, groups of tall windows with small panes in dark frames, lawn, trees with pine straw, brick piers with the name, benches, yellow kerb",
            known: Known::Seen,
            from: "Street picture of October 2026, looked at only",
        },
        Evidence {
            what: "Brown roofs, wings, covered drive, two gardens with winding walks and green grass, clipped shrubs, machines, car park",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights of the new wings, which are newer than the lidar",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The plan: that there are 60 to 63 homes with small kitchens is known, but no plan was found. Only the old school has rooms here; the new wings behind it are shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-5994.0, 827.6),
        Vec2::new(-5978.0, 826.2),
        Vec2::new(-5980.8, 808.5),
        Vec2::new(-5995.6, 792.6),
        Vec2::new(-5967.2, 817.5),
        Vec2::new(-5967.8, 831.5),
    ],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-6020.5, 837.2));

pub static HOME: Home = Home {
    at: [-6053.73, 864.71, 2.4],
    floor: 70.15,
    coat: Coat {
        wall: C(0x93503c),
        boards: None,
        base: C(0x7e4433),
        trim: C(0x3a2f28),
        shutter: C(0x2a302e),
        roof: C(0x7a665c),
        door: C(0x3a2418),
    },
    parts: &[
        Part::new([8.7, 4.6, 68.1, 23.0], 5.4, 0.5, Crown::Wide(9.2)),
        Part::new([0.0, 0.0, 8.7, 27.3], 5.4, 0.5, Crown::Deep(8.6)),
        Part::new([68.1, 0.2, 76.6, 27.7], 5.4, 0.5, Crown::Deep(8.6)),
        Part::new([31.0, 23.0, 45.9, 44.6], 5.4, 0.5, Crown::Deep(9.2)),
        Part::new([1.0, 32.4, 19.2, 74.0], 3.6, 0.5, Crown::Deep(6.4)),
        Part::new([8.0, 27.3, 13.6, 32.4], 3.4, 0.5, Crown::Deep(4.6)),
        Part::new([19.2, 61.2, 31.6, 74.0], 3.6, 0.5, Crown::Wide(6.4)),
        Part::new([31.6, 60.2, 66.0, 78.3], 3.6, 0.5, Crown::Wide(7.0)),
        Part::new([66.0, 33.0, 85.6, 78.3], 3.6, 0.5, Crown::Deep(7.4)),
        Part::new([45.9, 33.0, 66.0, 46.8], 3.6, 0.5, Crown::Wide(6.4)),
        Part::new([30.8, 3.2, 34.8, 10.0], 5.4, 0.4, Crown::Deep(8.4)),
        Part::new([41.3, 3.2, 49.4, 10.0], 5.4, 0.4, Crown::Deep(9.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.05, 8.65], [3.3, 5.35], 0.03, C(0xe9dfc4)),
        Skin(On::Front(0.2), [68.15, 76.55], [3.3, 5.35], 0.03, C(0xe9dfc4)),
        Skin(On::Front(3.2), [30.85, 34.75], [3.3, 5.35], 0.03, C(0xe9dfc4)),
        Skin(On::Front(3.2), [41.35, 49.35], [3.3, 5.35], 0.03, C(0xe9dfc4)),
        Skin(On::Front(0.0), [0.07, 0.23], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [1.47, 1.63], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [2.87, 3.03], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [4.27, 4.43], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [5.67, 5.83], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [7.07, 7.23], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [8.47, 8.63], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [68.17, 68.33], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [69.54, 69.70], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [70.90, 71.06], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [72.27, 72.43], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [73.64, 73.80], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [75.00, 75.16], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.2), [76.37, 76.53], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [30.87, 31.03], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [32.10, 32.26], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [33.34, 33.50], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [34.57, 34.73], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [41.37, 41.53], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [42.67, 42.83], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [43.97, 44.13], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [45.27, 45.43], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [46.57, 46.73], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [47.87, 48.03], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(3.2), [49.17, 49.33], [3.3, 5.35], 0.06, C(0x3a2a22)),
        Skin(On::Front(0.0), [0.05, 8.65], [3.2, 3.38], 0.07, C(0x3a2a22)),
        Skin(On::Front(0.2), [68.15, 76.55], [3.2, 3.38], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.2), [30.85, 34.75], [3.2, 3.38], 0.07, C(0x3a2a22)),
        Skin(On::Front(3.2), [41.35, 49.35], [3.2, 3.38], 0.07, C(0x3a2a22)),
    ],
    walls: &[
        (On::Front(4.6), &[hole(Kind::Glazed, &[38.0], 0.48, [0.0, 2.15])]),
        (On::Left(8.7), &[sash(&[13.8], 0.36, [5.75, 6.85]).panes([3, 4])]),
        (On::Right(68.1), &[sash(&[13.8], 0.36, [5.75, 6.85]).panes([3, 4])]),
        (On::Front(0.0), &[sash(&[4.35], 0.36, [5.75, 6.85]).panes([3, 4])]),
        (
            On::Back(27.3),
            &[
                sash(&[1.3, 3.9, 6.5], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[4.35], 0.36, [5.75, 6.85]).panes([3, 4]),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(
                &[1.52, 4.55, 7.58, 10.62, 13.65, 16.68, 19.72, 22.75, 25.78],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 4])],
        ),
        (On::Right(8.7), &[sash(&[2.2, 25.15], 0.46, [0.65, 2.75]).panes([3, 4])]),
        (On::Front(0.2), &[sash(&[72.35], 0.36, [5.75, 6.85]).panes([3, 4])]),
        (
            On::Back(27.7),
            &[
                sash(&[69.52, 72.35, 75.18], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[72.35], 0.36, [5.75, 6.85]).panes([3, 4]),
            ],
        ),
        (
            On::Left(68.1),
            &[sash(&[2.3, 24.17, 26.52], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Right(76.6),
            &[sash(
                &[1.73, 4.78, 7.84, 10.89, 13.95, 17.01, 20.06, 23.12, 26.17],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 4])],
        ),
        (On::Front(23.0), &[sash(&[38.45], 0.36, [5.75, 6.85]).panes([3, 4])]),
        (
            On::Back(44.6),
            &[
                sash(&[32.49, 35.47, 38.45, 41.43, 44.41], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[38.45], 0.36, [5.75, 6.85]).panes([3, 4]),
            ],
        ),
        (
            On::Left(31.0),
            &[sash(&[24.54, 27.63, 30.71, 33.8, 36.89, 39.97, 43.06], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Right(45.9),
            &[sash(&[24.63, 27.9, 31.17], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Front(32.4),
            &[
                sash(&[2.7, 6.1, 15.0, 17.8], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[10.1], 0.36, [3.95, 5.05]).panes([3, 4]),
            ],
        ),
        (
            On::Back(74.0),
            &[
                sash(&[2.52, 5.55, 8.58, 11.62, 14.65, 17.68], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[10.1], 0.36, [3.95, 5.05]).panes([3, 4]),
            ],
        ),
        (
            On::Left(1.0),
            &[sash(
                &[
                    34.0, 37.2, 40.4, 43.6, 46.8, 50.0, 53.2, 56.4, 59.6, 62.8, 66.0, 69.2, 72.4,
                ],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 4])],
        ),
        (
            On::Right(19.2),
            &[sash(
                &[33.99, 37.17, 40.34, 43.52, 46.7, 49.88, 53.06, 56.23, 59.41],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 4])],
        ),
        (
            On::Front(27.3),
            &[sash(&[9.85, 12.35], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Left(8.0),
            &[sash(&[28.57, 31.12], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Right(13.6),
            &[sash(&[28.57, 31.12], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Front(61.2),
            &[sash(&[20.75, 23.85, 26.95, 30.05], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Back(74.0),
            &[sash(&[20.75, 23.85, 26.95, 30.05], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (On::Left(19.2), &[sash(&[67.6], 0.36, [3.95, 5.05]).panes([3, 4])]),
        (On::Right(31.6), &[sash(&[67.6], 0.36, [3.95, 5.05]).panes([3, 4])]),
        (
            On::Front(60.2),
            &[sash(
                &[
                    33.16, 36.29, 39.42, 42.55, 45.67, 48.8, 51.93, 55.05, 58.18, 61.31, 64.44,
                ],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 4])],
        ),
        (
            On::Back(78.3),
            &[
                hole(Kind::Glazed, &[48.8], 0.45, [0.0, 2.1]),
                sash(
                    &[33.16, 36.29, 39.42, 42.55, 45.67, 51.93, 55.05, 58.18, 61.31, 64.44],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([3, 4]),
            ],
        ),
        (
            On::Left(31.6),
            &[
                sash(&[76.15], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[69.25], 0.36, [3.95, 5.05]).panes([3, 4]),
            ],
        ),
        (On::Right(66.0), &[sash(&[69.25], 0.36, [3.95, 5.05]).panes([3, 4])]),
        (
            On::Front(33.0),
            &[
                sash(&[67.63, 70.9, 74.17, 77.43, 80.7, 83.97], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[75.8], 0.36, [3.95, 5.05]).panes([3, 4]),
            ],
        ),
        (
            On::Back(78.3),
            &[
                sash(&[67.63, 70.9, 74.17, 77.43, 80.7, 83.97], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[75.8], 0.36, [3.95, 5.05]).panes([3, 4]),
            ],
        ),
        (
            On::Left(66.0),
            &[sash(&[48.45, 51.75, 55.05, 58.35], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Right(85.6),
            &[sash(
                &[
                    34.51, 37.53, 40.55, 43.57, 46.59, 49.61, 52.63, 55.65, 58.67, 61.69, 64.71, 67.73, 70.75, 73.77,
                    76.79,
                ],
                0.46,
                [0.65, 2.75],
            )
            .panes([3, 4])],
        ),
        (
            On::Front(33.0),
            &[sash(&[47.57, 50.92, 54.27, 57.62, 60.98, 64.33], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Back(46.8),
            &[sash(&[47.57, 50.92, 54.27, 57.62, 60.98, 64.33], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Left(45.9),
            &[
                sash(&[45.7], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[39.9], 0.36, [3.95, 5.05]).panes([3, 4]),
            ],
        ),
        (On::Right(66.0), &[sash(&[39.9], 0.36, [3.95, 5.05]).panes([3, 4])]),
        (
            On::Front(4.6),
            &[sash(&[11.49, 17.06, 22.64, 28.21, 54.29, 59.81, 65.34], 1.1, [0.8, 3.0]).panes([4, 4])],
        ),
        (On::Front(0.0), &[sash(&[4.35], 1.5, [0.8, 3.0]).panes([6, 4])]),
        (On::Front(0.2), &[sash(&[72.35], 1.5, [0.8, 3.0]).panes([6, 4])]),
        (
            On::Back(23.0),
            &[sash(&[16.5, 22.3, 28.1, 48.76, 54.29, 59.81, 65.34], 1.0, [0.8, 3.0]).panes([4, 4])],
        ),
    ],
    porches: &[
        Porch {
            deck: [37.2, 3.5, 38.8, 4.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([38.0, 3.5], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [48.0, 78.3, 49.6, 79.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([48.8, 79.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [85.6, 33.1, 99.8, 38.4],
            y: [-0.3, 3.6],
            beam: 0.4,
            over: 0.5,
            roof: Crown::Wide(5.4),
            post: Post::Brick(0.35),
            posts: &[[91.0, 33.6], [91.0, 37.9], [99.2, 33.6], [99.2, 37.9]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [30.4, 19.6],
            half: [0.5, 0.4],
            top: 10.4,
            ink: C(0x93503c),
        },
        Stack {
            at: [6.8, 64.6],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x93503c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[
            (Mat::Concrete, &[[38.0, 3.1], [38.0, -42.0]], 2.4),
            (
                Mat::Concrete,
                &[
                    [14.6, 30.0],
                    [23.6, 28.6],
                    [23.0, 38.0],
                    [28.0, 46.0],
                    [25.6, 54.0],
                    [27.6, 59.6],
                ],
                2.0,
            ),
            (
                Mat::Concrete,
                &[[38.6, 58.6], [44.6, 57.4], [47.0, 53.4], [52.0, 56.0], [58.0, 53.6]],
                1.5,
            ),
        ],
        shrubs: &[
            ([2.0, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([3.8, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([5.6, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([70.0, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([71.8, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([73.6, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([75.4, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([11.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([14.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([17.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([20.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([23.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([26.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([52.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([55.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([58.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([61.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([64.0, 3.4], 0.7, 0.9, Mat::DarkLeaf),
            ([78.4, 3.0], 0.7, 1.0, Mat::DarkLeaf),
            ([78.4, 6.0], 0.7, 1.0, Mat::DarkLeaf),
            ([78.4, 9.0], 0.7, 1.0, Mat::DarkLeaf),
            ([78.4, 18.0], 0.7, 1.0, Mat::DarkLeaf),
            ([78.4, 21.0], 0.7, 1.0, Mat::DarkLeaf),
            ([78.4, 24.0], 0.7, 1.0, Mat::DarkLeaf),
            ([87.0, 42.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 45.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 48.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 51.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 54.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 57.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 60.0], 0.6, 0.8, Mat::DarkLeaf),
            ([87.0, 63.0], 0.6, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-6054.0, 874.0, 7.0, 20.1],
            [-6056.5, 884.5, 7.0, 19.8],
            [-6060.5, 892.0, 7.0, 19.2],
            [-6059.5, 871.0, 7.0, 18.9],
            [-6028.0, 881.5, 7.0, 17.8],
            [-6030.5, 864.0, 5.4, 16.9],
            [-6041.0, 783.0, 4.5, 16.3],
            [-6024.0, 871.5, 7.0, 16.1],
            [-6030.0, 872.5, 7.0, 16.1],
            [-6054.5, 828.5, 5.5, 15.7],
            [-6024.5, 866.0, 5.0, 15.9],
            [-5937.5, 776.5, 7.0, 14.7],
            [-5931.5, 778.5, 7.0, 14.0],
            [-5944.5, 777.5, 7.0, 13.4],
            [-5943.5, 772.5, 4.5, 13.9],
            [-5945.5, 769.5, 3.0, 13.2],
        ],
        lot: &[
            [-6063.4, 906.4],
            [-5900.2, 821.5],
            [-5899.7, 809.6],
            [-5902.2, 797.9],
            [-5907.6, 787.2],
            [-5915.6, 778.2],
            [-5925.5, 771.5],
            [-5936.8, 767.5],
            [-5948.7, 766.5],
            [-5990.4, 768.5],
            [-6012.1, 771.9],
            [-6059.0, 784.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "ridge_ave_3769",
    storeys: &[[0.0, 3.3]],
    trim: C(0xf0ede4),
    rooms: &[
        Section {
            level: 0,
            plan: [31.0, 4.6, 46.0, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [8.7, 12.6, 68.1, 14.6],
        }, // hall
        Section {
            level: 0,
            plan: [31.0, 14.6, 45.9, 32.0],
        }, // dining
        Section {
            level: 0,
            plan: [31.0, 32.0, 45.9, 44.6],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.7, 10.15, 10.4, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [10.4, 10.15, 14.27, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [8.7, 4.6, 14.27, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [14.27, 10.15, 15.97, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [15.97, 10.15, 19.85, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [14.27, 4.6, 19.85, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [19.85, 10.15, 21.55, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [21.55, 10.15, 25.43, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [19.85, 4.6, 25.43, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [25.43, 10.15, 27.13, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [27.13, 10.15, 31.0, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [25.43, 4.6, 31.0, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [46.0, 10.15, 47.7, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [47.7, 10.15, 51.52, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [46.0, 4.6, 51.52, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [51.52, 10.15, 53.22, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [53.22, 10.15, 57.05, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [51.52, 4.6, 57.05, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [57.05, 10.15, 58.75, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [58.75, 10.15, 62.57, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [57.05, 4.6, 62.57, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [62.57, 10.15, 64.27, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [64.27, 10.15, 68.1, 12.6],
        }, // bath
        Section {
            level: 0,
            plan: [62.57, 4.6, 68.1, 10.15],
        }, // studio
        Section {
            level: 0,
            plan: [13.6, 14.6, 15.3, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [15.3, 14.6, 19.4, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [13.6, 17.05, 19.4, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [19.4, 14.6, 21.1, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [21.1, 14.6, 25.2, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [19.4, 17.05, 25.2, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [25.2, 14.6, 26.9, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [26.9, 14.6, 31.0, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [25.2, 17.05, 31.0, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [45.9, 14.6, 47.6, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [47.6, 14.6, 51.45, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [45.9, 17.05, 51.45, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [51.45, 14.6, 53.15, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [53.15, 14.6, 57.0, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [51.45, 17.05, 57.0, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [57.0, 14.6, 58.7, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [58.7, 14.6, 62.55, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [57.0, 17.05, 62.55, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [62.55, 14.6, 64.25, 17.05],
        }, // hall
        Section {
            level: 0,
            plan: [64.25, 14.6, 68.1, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [62.55, 17.05, 68.1, 23.0],
        }, // studio
        Section {
            level: 0,
            plan: [0.0, 0.0, 8.7, 12.0],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 16.0, 8.7, 27.3],
        }, // meeting
        Section {
            level: 0,
            plan: [0.0, 12.0, 8.7, 16.0],
        }, // hall
        Section {
            level: 0,
            plan: [68.1, 0.2, 76.6, 12.0],
        }, // family
        Section {
            level: 0,
            plan: [68.1, 16.0, 76.6, 27.7],
        }, // meeting
        Section {
            level: 0,
            plan: [68.1, 12.0, 76.6, 16.0],
        }, // hall
        Section {
            level: 0,
            plan: [8.7, 14.6, 13.6, 23.0],
        }, // hall
    ],
};
