//! 1621 Rembert Ave: a house of 1890 in dark green boards with cream frames, a wide porch on round white columns under a metal roof, grey steps between white urns, and a low brick wall along the lawn.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0411"],
    address: "1621 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, porch, columns, rail, steps, urns, door with its panes above, windows, gable, chimney, brick wall, picket fence, shrubs and drive",
            known: Known::Seen,
            from: "Photos of a sales listing, looked at only",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing names a family room, den, dining room, kitchen and half bath below, and three bedrooms, two baths and a laundry above, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1400.6, 1303.1));

pub static HOME: Home = Home {
    at: [-1406.50, 1312.60, -1.6],
    floor: 29.81,
    coat: Coat {
        wall: C(0x274a43),
        boards: Some(0.14),
        base: C(0x3c444c),
        trim: C(0xf1ead6),
        shutter: C(0x2a302e),
        roof: C(0x5a5e61),
        door: C(0x3a4046),
    },
    parts: &[
        Part::new([0.95, 2.7, 9.1, 18.2], 6.6, 0.35, Crown::Hip(10.6)),
        Part::new([-2.34, 22.05, 1.54, 27.21], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([4.0, 5.2, 6.4, 9.0], 9.6, 0.25, Crown::Deep(10.8)).on(8.6),
    ],
    walls: &[
        (On::Front(2.7), &[hole(Kind::Glazed, &[2.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(18.2),
            &[
                hole(Kind::Glazed, &[5.03], 0.45, [0.0, 2.1]),
                sash(&[2.31, 7.74], 0.46, [0.65, 2.55]),
                sash(&[2.31, 5.03, 7.74], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Left(0.95),
            &[
                sash(&[4.25, 7.35, 10.45, 13.55, 16.65], 0.46, [0.65, 2.55]),
                sash(&[4.25, 7.35, 10.45, 13.55, 16.65], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[4.25, 7.35, 10.45, 13.55, 16.65], 0.46, [0.65, 2.55]),
                sash(&[4.25, 7.35, 10.45, 13.55, 16.65], 0.46, [4.05, 5.8]),
            ],
        ),
        (On::Front(22.05), &[hole(Kind::Garage, &[-0.4], 1.25, [-0.75, 1.4])]),
        (
            On::Front(2.7),
            &[
                sash(&[5.2, 7.4], 0.48, [0.3, 2.6]),
                sash(&[2.4, 5.6, 7.8], 0.46, [4.6, 6.2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [-0.2, 0.0, 10.2, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.6),
            post: Post::Doric(0.13),
            posts: &[
                [0.1, 0.3],
                [1.65, 0.3],
                [3.75, 0.3],
                [5.0, 0.3],
                [7.45, 0.3],
                [9.9, 0.3],
                [0.1, 2.6],
                [9.9, 2.6],
            ],
            rails: &[
                &[[0.3, 0.3], [1.45, 0.3]],
                &[[3.95, 0.3], [4.8, 0.3]],
                &[[5.2, 0.3], [7.25, 0.3]],
                &[[7.65, 0.3], [9.7, 0.3]],
                &[[0.1, 0.5], [0.1, 2.4]],
                &[[9.9, 0.5], [9.9, 2.4]],
            ],
            steps: &[([2.7, 0.0], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.23, 18.2, 5.83, 19.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.03, 19.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.6, 8.0],
        half: [0.5, 0.4],
        top: 11.8,
        ink: C(0xa8492f),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[[4.2, -1.3], [10.2, -1.3], [10.2, -0.05], [4.2, -0.05]]],
        paths: &[(Mat::Concrete, &[[2.7, -1.5], [2.7, -5.4]], 1.6)],
        shrubs: &[
            ([4.8, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([6.2, -0.7], 0.45, 0.7, Mat::DarkLeaf),
            ([7.6, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([9.0, -0.7], 0.45, 0.7, Mat::DarkLeaf),
        ],
        fences: &[(&[[11.5, 33.3], [11.1, 19.3]], 1.6, Fence::Boards)],
        trees: &[
            [-1398.0, 1287.5, 7.0, 12.1],
            [-1408.0, 1307.0, 2.5, 13.3],
            [-1407.5, 1276.5, 1.5, 14.7],
            [-1408.0, 1283.5, 1.5, 11.8],
            [-1408.0, 1301.0, 1.5, 8.2],
        ],
        lot: &[
            [-1395.8, 1273.0],
            [-1408.9, 1273.0],
            [-1408.6, 1314.4],
            [-1395.4, 1314.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "rembert_ave_1621",
    storeys: &[[0.0, 3.25], [3.6, 6.35]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.95, 2.7, 3.35, 18.2],
        }, // hall
        Section {
            level: 0,
            plan: [3.35, 2.7, 9.1, 11.14],
        }, // living
        Section {
            level: 0,
            plan: [3.35, 11.14, 9.1, 18.2],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.95, 2.7, 3.35, 15.95],
        }, // landing
        Section {
            level: 1,
            plan: [3.35, 2.7, 9.1, 8.78],
        }, // bed
        Section {
            level: 1,
            plan: [3.35, 8.78, 9.1, 12.12],
        }, // bath
        Section {
            level: 1,
            plan: [3.35, 12.12, 9.1, 18.2],
        }, // bed
        Section {
            level: 1,
            plan: [0.95, 15.95, 3.35, 18.2],
        }, // bath
    ],
};
