//! 951 Glenridge Drive: an old cottage with a patched metal roof in deep woods, made into a home anew.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q064-0123"],
    address: "951 Glenridge Dr",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Patched and new metal roofs, gable, lean-tos, deck, dirt drive, lawn",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Drive of two tracks, old timbers, mailbox, meter box, hydrant and woods at the road; the cottage cannot be seen",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "All heights, walls, windows and the door",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-1472.5, -1362.3));

pub static HOME: Home = Home {
    at: [-1482.84, -1360.55, 33.1],
    floor: -3.09,
    coat: Coat {
        wall: C(0x8a7a66),
        boards: Some(0.14),
        base: C(0x7d766c),
        trim: C(0xd9d2c2),
        shutter: C(0x2a302e),
        roof: C(0xb7bab8),
        door: C(0x5a3a26),
    },
    parts: &[
        Part::new([4.6, 3.3, 11.3, 14.9], 3.0, 0.35, Crown::Deep(5.4)),
        Part::new([0.0, 3.3, 4.6, 14.9], 2.4, 0.35, Crown::Shed(On::Right(0.0), 3.2)),
        Part::new([11.3, 3.3, 14.3, 6.7], 2.4, 0.35, Crown::Shed(On::Left(0.0), 3.0)),
    ],
    walls: &[
        (
            On::Front(3.3),
            &[
                hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15]),
                sash(&[6.28, 9.62], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[7.95], 0.36, [3.35, 4.32]).panes([3, 2]),
            ],
        ),
        (
            On::Back(14.9),
            &[
                hole(Kind::Glazed, &[9.62], 0.45, [0.0, 2.1]),
                sash(&[6.28], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[7.95], 0.36, [3.35, 4.32]).panes([3, 2]),
            ],
        ),
        (
            On::Right(11.3),
            &[sash(&[8.07, 10.8, 13.53], 0.46, [0.65, 2.55]).panes([3, 2])],
        ),
        (On::Front(3.3), &[sash(&[2.3], 0.42, [0.65, 2.05]).panes([3, 2])]),
        (On::Back(14.9), &[sash(&[2.3], 0.42, [0.65, 2.05]).panes([3, 2])]),
        (
            On::Left(0.0),
            &[sash(&[4.75, 7.65, 10.55, 13.45], 0.42, [0.65, 2.05]).panes([3, 2])],
        ),
        (On::Front(3.3), &[sash(&[12.8], 0.42, [0.65, 2.05]).panes([3, 2])]),
        (On::Back(6.7), &[sash(&[12.8], 0.42, [0.65, 2.05]).panes([3, 2])]),
        (On::Right(14.3), &[sash(&[5.0], 0.42, [0.65, 2.05]).panes([3, 2])]),
    ],
    porches: &[
        Porch {
            deck: [4.1, 0.0, 14.3, 3.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.1),
            post: Post::Square(0.08),
            posts: &[
                [4.4, 0.3],
                [6.8, 0.3],
                [9.2, 0.3],
                [11.6, 0.3],
                [14.0, 0.3],
                [4.4, 3.2],
                [14.0, 3.2],
            ],
            rails: &[
                &[[4.6, 0.3], [6.6, 0.3]],
                &[[9.4, 0.3], [11.4, 0.3]],
                &[[11.8, 0.3], [13.8, 0.3]],
                &[[4.4, 0.5], [4.4, 3.0]],
                &[[14.0, 0.5], [14.0, 3.0]],
            ],
            steps: &[([8.0, 0.0], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.82, 14.9, 10.43, 16.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.62, 16.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        trees: &[
            [-1452.0, -1360.5, 7.0, 34.4],
            [-1481.0, -1369.5, 5.8, 33.2],
            [-1455.0, -1369.0, 4.5, 32.6],
            [-1483.0, -1343.0, 7.0, 32.0],
            [-1493.5, -1351.0, 7.0, 31.6],
            [-1472.5, -1351.5, 4.4, 31.2],
            [-1477.5, -1340.5, 7.0, 30.4],
            [-1462.5, -1360.5, 7.0, 29.8],
            [-1484.5, -1354.0, 7.0, 28.0],
            [-1455.0, -1333.0, 7.0, 24.8],
            [-1459.0, -1344.5, 7.0, 25.0],
            [-1457.0, -1356.0, 7.0, 25.4],
            [-1492.0, -1334.5, 1.5, 20.1],
            [-1473.0, -1318.0, 1.5, 8.8],
            [-1458.0, -1310.0, 4.0, 3.5],
            [-1461.5, -1312.0, 6.0, 3.6],
        ],
        lot: &[
            [-1449.6, -1373.4],
            [-1489.0, -1381.5],
            [-1500.8, -1330.1],
            [-1449.2, -1304.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
