//! 715 Oglethorpe Street: the Robert Train building of 1920, first the hall of the mill village: peach stucco, a grey roof with low curved dormers, a gable at each side and a wide porch on pairs of white columns between them.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q082-0221"],
    address: "715 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, gables with brackets, dormer, white cornice, pairs of columns, turned rail, brick steps with rails between low walls with urns, windows in threes with small panes under arched panels with iron balconies, clipped shrubs, walk",
            known: Known::Seen,
            from: "County photo of March 2022 and photos of 2017 and 2020, looked at only",
        },
        Evidence {
            what: "Grey roof, white flat roofs at both ends, car park with its lines, paved yard and steps at the west",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The building behind with its hipped roof, four air conditioners and a small grey shed",
            known: Known::Measured,
            from: "County footprints of 2022, lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The walls of the building behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "That there are a hall of two storeys with a stage, a wide stair in the foyer and offices upstairs",
            known: Known::Seen,
            from: "Pages of the county of March 2022 and of the Macon Newsroom of 2020",
        },
        Evidence {
            what: "The plan of all rooms, as none was found; the upper part of the hall with its high windows is shut off by its ceiling",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-196.0, 1114.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-198.5, 1144.9));

pub static HOME: Home = Home {
    at: [-211.58, 1168.63, -0.2],
    floor: 15.03,
    coat: Coat {
        wall: C(0xf0cfae),
        boards: None,
        base: C(0xe3c0a0),
        trim: C(0xf8f6f0),
        shutter: C(0x2a302e),
        roof: C(0x767b80),
        door: C(0xf0eee8),
    },
    parts: &[
        Part::new([6.5, 1.84, 21.0, 13.6], 7.0, 0.7, Crown::Wide(10.6)).brackets(),
        Part::new([0.0, 1.6, 6.5, 13.9], 7.0, 0.7, Crown::Deep(9.8)).brackets(),
        Part::new([21.0, 1.6, 27.3, 13.3], 7.0, 0.7, Crown::Deep(9.8)).brackets(),
        Part::new([5.9, 13.6, 21.0, 42.3], 7.0, 0.7, Crown::Deep(10.6)).brackets(),
        Part::new([2.7, 42.3, 23.6, 49.1], 3.7, 0.12, Crown::Flat(0.0)),
        Part::new([11.7, 1.6, 15.8, 6.0], 7.0, 0.3, Crown::Bow(8.1)).on(6.73),
        Part::new([9.2, 50.4, 21.9, 58.3], 3.0, 0.4, Crown::Hip(7.1)),
    ],
    lumps: &[([3.95, 52.8, 5.6, 55.0], -0.4, 2.0, C(0x8e9690))],
    walls: &[
        (
            On::Right(21.9),
            &[
                hole(Kind::Glazed, &[54.4], 0.45, [0.0, 2.1]),
                sash(&[52.2, 56.5], 0.46, [0.75, 2.2]).panes([3, 4]),
            ],
        ),
        (
            On::Back(58.3),
            &[sash(&[11.8, 15.5, 19.3], 0.46, [0.75, 2.2]).panes([3, 4])],
        ),
        (On::Left(9.2), &[sash(&[52.8, 55.9], 0.46, [0.75, 2.2]).panes([3, 4])]),
        (On::Front(1.84), &[hole(Kind::Glazed, &[13.7], 0.48, [0.0, 2.15])]),
        (On::Left(6.5), &[sash(&[7.72], 0.36, [7.35, 8.45]).panes([3, 4])]),
        (On::Right(21.0), &[sash(&[7.72], 0.36, [7.35, 8.45]).panes([3, 4])]),
        (On::Front(1.6), &[sash(&[3.25], 0.36, [7.35, 8.45]).panes([3, 4])]),
        (
            On::Back(13.9),
            &[
                sash(&[1.45, 4.35], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[1.45, 4.35], 0.46, [4.25, 6.2]).panes([3, 4]),
                sash(&[3.25], 0.36, [7.35, 8.45]).panes([3, 4]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.14, 6.21, 9.29, 12.36], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[3.14, 6.21, 9.29, 12.36], 0.46, [4.25, 6.2]).panes([3, 4]),
            ],
        ),
        (On::Front(1.6), &[sash(&[24.15], 0.36, [7.35, 8.45]).panes([3, 4])]),
        (
            On::Back(13.3),
            &[
                sash(&[22.57, 25.73], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[22.57, 25.73], 0.46, [4.25, 6.2]).panes([3, 4]),
                sash(&[24.15], 0.36, [7.35, 8.45]).panes([3, 4]),
            ],
        ),
        (
            On::Right(27.3),
            &[
                sash(&[3.06, 5.99, 8.91, 11.84], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[3.06, 5.99, 8.91, 11.84], 0.46, [4.25, 6.2]).panes([3, 4]),
            ],
        ),
        (On::Front(13.6), &[sash(&[13.45], 0.36, [7.35, 8.45]).panes([3, 4])]),
        (
            On::Back(42.3),
            &[
                sash(&[7.41, 10.43, 13.45, 16.47, 19.49], 0.46, [4.25, 6.2]).panes([3, 4]),
                sash(&[13.45], 0.36, [7.35, 8.45]).panes([3, 4]),
            ],
        ),
        (
            On::Front(42.3),
            &[sash(&[4.2, 22.25], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Back(49.1),
            &[
                hole(Kind::Glazed, &[13.15], 0.45, [0.0, 2.1]),
                sash(&[4.19, 7.18, 10.16, 16.14, 19.12, 22.11], 0.46, [0.65, 2.75]).panes([3, 4]),
            ],
        ),
        (On::Left(2.7), &[sash(&[44.0, 47.4], 0.46, [0.65, 2.75]).panes([3, 4])]),
        (
            On::Right(23.6),
            &[sash(&[44.0, 47.4], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Front(1.6),
            &[
                sash(&[2.1, 3.25, 4.4, 23.0, 24.15, 25.3], 0.5, [0.7, 2.7]).panes([3, 4]),
                sash(&[2.1, 3.25, 4.4, 23.0, 24.15, 25.3], 0.5, [4.4, 6.0]).panes([3, 3]),
            ],
        ),
        (
            On::Front(1.84),
            &[
                sash(&[8.2, 10.2, 17.2, 19.2], 0.5, [0.5, 2.6]).panes([3, 4]),
                sash(&[9.0, 10.2, 12.6, 13.75, 14.9, 17.2, 18.4], 0.45, [4.6, 5.9]).panes([3, 3]),
            ],
        ),
        (
            On::Left(5.9),
            &[
                sash(&[17.0, 21.6, 26.2, 30.8], 0.55, [0.9, 3.2]).panes([3, 4]),
                hole(Kind::Arched(2), &[17.0, 21.6, 26.2, 30.8], 0.6, [3.9, 5.6]),
                sash(&[36.0, 39.0], 0.5, [0.9, 2.7]).panes([3, 4]),
                sash(&[36.0, 39.0], 0.5, [4.5, 6.0]).panes([3, 3]),
            ],
        ),
        (
            On::Right(21.0),
            &[
                sash(&[17.0, 21.6, 26.2, 30.8], 0.55, [0.9, 3.2]).panes([3, 4]),
                hole(Kind::Arched(2), &[17.0, 21.6, 26.2, 30.8], 0.6, [3.9, 5.6]),
                sash(&[36.0, 39.0], 0.5, [0.9, 2.7]).panes([3, 4]),
                sash(&[36.0, 39.0], 0.5, [4.5, 6.0]).panes([3, 3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.35, 49.1, 13.95, 50.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.15, 50.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.7, -0.9, 20.8, 1.84],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.7,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[
                [7.0, -0.6],
                [9.7, -0.6],
                [12.4, -0.6],
                [15.1, -0.6],
                [17.8, -0.6],
                [20.5, -0.6],
                [7.0, 1.74],
                [20.5, 1.74],
            ],
            rails: &[
                &[[7.2, -0.6], [9.5, -0.6]],
                &[[9.9, -0.6], [12.2, -0.6]],
                &[[15.3, -0.6], [17.6, -0.6]],
                &[[18.0, -0.6], [20.3, -0.6]],
                &[[7.0, -0.4], [7.0, 1.54]],
                &[[20.5, -0.4], [20.5, 1.54]],
            ],
            steps: &[([13.7, -0.9], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[
            (Mat::RedPaver, &[[13.7, -2.4], [13.7, -20.05]], 2.4),
            (Mat::Concrete, &[[13.7, -2.4], [24.6, -2.4], [30.0, 6.0]], 1.7),
        ],
        shrubs: &[
            ([1.4, 0.4], 0.9, 1.2, Mat::DarkLeaf),
            ([3.0, 0.4], 0.9, 1.2, Mat::DarkLeaf),
            ([4.8, 0.4], 0.9, 1.2, Mat::DarkLeaf),
            ([22.4, 0.4], 0.9, 1.2, Mat::DarkLeaf),
            ([24.2, 0.4], 0.9, 1.2, Mat::DarkLeaf),
            ([26.0, 0.4], 0.9, 1.2, Mat::DarkLeaf),
            ([8.4, -1.9], 0.7, 0.9, Mat::DarkLeaf),
            ([10.2, -1.9], 0.7, 0.9, Mat::DarkLeaf),
            ([17.2, -1.9], 0.7, 0.9, Mat::DarkLeaf),
            ([19.0, -1.9], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-234.5, 1199.0, 7.0, 17.7],
            [-216.0, 1162.5, 5.0, 16.4],
            [-249.5, 1180.0, 7.0, 15.3],
            [-243.5, 1168.5, 6.0, 15.0],
            [-214.5, 1179.5, 4.5, 14.6],
            [-250.0, 1187.5, 6.0, 14.3],
            [-211.5, 1171.0, 6.0, 14.0],
            [-219.0, 1187.0, 3.0, 13.5],
            [-206.0, 1182.0, 6.0, 13.0],
            [-215.5, 1198.5, 5.0, 11.3],
            [-183.5, 1154.5, 2.0, 12.5],
            [-182.0, 1159.5, 2.5, 12.9],
            [-222.0, 1121.0, 7.0, 10.0],
            [-229.0, 1139.0, 7.0, 9.9],
            [-215.5, 1120.5, 6.5, 9.1],
            [-222.0, 1191.0, 2.0, 10.8],
        ],
        coolers: &[[2.1, 50.0], [4.4, 50.0], [6.1, 50.0], [11.4, 49.85]],
        lot: &[
            [-176.2, 1125.4],
            [-218.9, 1106.0],
            [-232.6, 1139.7],
            [-266.3, 1219.9],
            [-199.2, 1195.0],
            [-188.0, 1173.5],
            [-180.9, 1157.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "oglethorpe_st_715",
    storeys: &[[0.0, 3.3], [4.0, 6.66]],
    trim: C(0xf4f2ec),
    rooms: &[
        Section {
            level: 0,
            plan: [6.5, 1.84, 21.0, 13.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 1.6, 6.5, 7.7],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 7.7, 6.5, 13.9],
        }, // office
        Section {
            level: 0,
            plan: [21.0, 1.6, 27.3, 7.6],
        }, // meeting
        Section {
            level: 0,
            plan: [21.0, 7.6, 27.3, 13.3],
        }, // office
        Section {
            level: 0,
            plan: [5.9, 13.6, 21.0, 33.0],
        }, // hall
        Section {
            level: 0,
            plan: [5.9, 33.0, 21.0, 38.0],
        }, // hall
        Section {
            level: 0,
            plan: [5.9, 38.0, 13.4, 42.3],
        }, // store
        Section {
            level: 0,
            plan: [13.4, 38.0, 21.0, 42.3],
        }, // store
        Section {
            level: 0,
            plan: [2.7, 42.3, 9.0, 49.1],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.0, 42.3, 18.0, 49.1],
        }, // class
        Section {
            level: 0,
            plan: [18.0, 42.3, 23.6, 45.6],
        }, // half
        Section {
            level: 0,
            plan: [18.0, 45.6, 23.6, 49.1],
        }, // half
        Section {
            level: 1,
            plan: [6.5, 5.6, 21.0, 13.6],
        }, // hall
        Section {
            level: 1,
            plan: [6.5, 1.84, 11.4, 5.6],
        }, // office
        Section {
            level: 1,
            plan: [11.4, 1.84, 21.0, 5.6],
        }, // office
        Section {
            level: 1,
            plan: [0.0, 1.6, 6.5, 7.7],
        }, // office
        Section {
            level: 1,
            plan: [0.0, 7.7, 6.5, 13.9],
        }, // office
        Section {
            level: 1,
            plan: [21.0, 1.6, 27.3, 7.6],
        }, // office
        Section {
            level: 1,
            plan: [21.0, 7.6, 27.3, 13.3],
        }, // office
    ],
};
