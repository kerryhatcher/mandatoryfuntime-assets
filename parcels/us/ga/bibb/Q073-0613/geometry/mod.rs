//! Fire Station No. 2, 495 Monroe Street: an old house of two storeys at the point where Monroe Street meets Forsyth Street: red brick with three arched doors, stucco over it, and a wide hipped roof on brackets.
//!
//! Its own frame has `u` to the right along the front as seen from the street, and `v` in from the street. Places of the grounds are on the
//! map. The notes are in `notes/fire-stations.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{firehouse::*, home::*, parcel::*, park::*},
    },
    station_detail,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0613"],
    address: "Fire Station No. 2, 495 Monroe Street",
    evidence: &[
        Evidence {
            what: "Outline, eaves, ridges and roofs; the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Drives, walks, lots, lawns, sheds and fences",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Red brick with pale corners, arched doors with fan windows, grey stucco above, brackets, gable, stub of the tower, annex with red windows",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Sizes of doors and windows, and the sides that no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "All that is inside: nothing is known of it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [-1267.0, 540.5, -105.8],
    floor: 18.55,
    coat: Coat {
        wall: C(0x8a4335),
        base: C(0x8a4335),
        trim: C(0x7c3a30),
        shutter: C(0x2a2d30),
        roof: C(0x7a6558),
        door: C(0x6d2c26),
        boards: None,
    },
    parts: &[
        Part::new([-9.0, -10.9, 7.3, 8.3], 8.35, 0.75, Crown::Hip(11.6)).brackets(),
        Part::new([-7.4, 8.3, 6.2, 14.5], 3.6, 0.25, Crown::Shed(On::Front(0.0), 5.2)).ink(C(0x9a5a45)),
        Part::new([-5.2, -10.9, -0.8, -6.0], 8.35, 0.7, Crown::Deep(10.3)),
        Part::new([-6.2, 3.6, -2.8, 7.0], 9.4, 0.25, Crown::Hip(11.9)).on(8.4),
    ],
    walls: &[
        (
            On::Front(-10.9),
            &[hole(Kind::Fixed([3, 3]), &[-5.6, -0.85, 3.9], 1.0, [5.1, 7.1])],
        ),
        (
            On::Right(7.3),
            &[
                hole(Kind::Sash([1, 1]), &[-8.0, -4.4, -0.8, 2.8, 6.2], 0.5, [5.0, 6.8]),
                hole(Kind::Glazed, &[-6.2], 0.47, [0.0, 2.15]),
                hole(Kind::Sash([1, 1]), &[-2.0, 2.0, 5.6], 0.5, [1.0, 2.9]),
            ],
        ),
        (
            On::Left(-9.0),
            &[
                hole(Kind::Sash([1, 1]), &[-8.0, -4.0, 0.0, 4.0], 0.5, [5.0, 6.8]),
                hole(Kind::Sash([1, 1]), &[-8.0, -4.0, 0.0, 4.0], 0.5, [1.6, 3.2]),
            ],
        ),
        (
            On::Back(14.5),
            &[hole(Kind::Sash([1, 1]), &[-5.0, -1.0, 3.0], 0.5, [1.6, 2.9])],
        ),
        (On::Left(-7.4), &[hole(Kind::Door, &[11.6], 0.47, [0.9, 3.05])]),
    ],
    skins: &[
        Skin(On::Front(-10.9), [-8.97, 7.27], [4.3, 8.2], 0.04, C(0xb9b6ad)),
        Skin(On::Right(7.3), [-10.87, 8.27], [4.3, 8.2], 0.04, C(0xb9b6ad)),
        Skin(On::Left(-9.0), [-10.87, 8.27], [4.3, 8.2], 0.04, C(0xb9b6ad)),
        Skin(On::Back(8.3), [-8.97, 7.27], [5.35, 8.2], 0.04, C(0xb9b6ad)),
        Skin(On::Front(-10.9), [-8.97, -8.52], [0.0, 4.28], 0.05, C(0xdcd3bd)),
        Skin(On::Front(-10.9), [6.82, 7.27], [0.0, 4.28], 0.05, C(0xdcd3bd)),
        Skin(On::Front(-10.9), [-8.97, 7.27], [4.18, 4.4], 0.09, C(0xdcd3bd)),
    ],
    signs: &[Plate {
        on: On::Front(-10.9),
        at: [-0.85, 4.75],
        text: "FIRE STATION No 2",
        dot: 0.035,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 2",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [-1247.0, 546.9],
                    [-1256.09, 516.63],
                    [-1268.89, 526.48],
                    [-1282.35, 539.13],
                    [-1277.89, 555.64],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-1253.69, 546.4],
                    [-1258.37, 529.85],
                    [-1254.33, 528.71],
                    [-1256.62, 519.89],
                    [-1254.5, 519.3],
                    [-1247.34, 544.6],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-1277.79, 555.61],
                    [-1282.99, 537.23],
                    [-1294.46, 548.48],
                    [-1291.36, 559.45],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1279.24, 552.94],
                    [-1281.61, 556.32],
                    [-1281.7, 556.26],
                    [-1279.33, 552.88],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1280.33, 549.09],
                    [-1282.7, 552.47],
                    [-1282.79, 552.41],
                    [-1280.41, 549.04],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1281.42, 545.24],
                    [-1283.79, 548.62],
                    [-1283.87, 548.56],
                    [-1281.5, 545.19],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1282.51, 541.4],
                    [-1284.88, 544.77],
                    [-1284.96, 544.71],
                    [-1282.59, 541.34],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1287.46, 558.19],
                    [-1291.27, 559.06],
                    [-1291.29, 558.96],
                    [-1287.48, 558.09],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1288.3, 555.21],
                    [-1292.11, 556.08],
                    [-1292.13, 555.98],
                    [-1288.33, 555.11],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1289.15, 552.22],
                    [-1292.95, 553.09],
                    [-1292.98, 553.0],
                    [-1289.17, 552.13],
                ],
            ),
            Area(
                Mat::WhitePaint,
                6,
                &[
                    [-1289.99, 549.24],
                    [-1293.8, 550.11],
                    [-1293.82, 550.01],
                    [-1290.01, 549.14],
                ],
            ),
        ],
        walks: &[
            Walk(
                Mat::Concrete,
                1.1,
                &[[-1258.56, 529.18], [-1261.59, 530.24], [-1277.04, 535.13]],
            ),
            Walk(Mat::Concrete, 1.1, &[[-1259.23, 529.78], [-1261.71, 524.66]]),
        ],
        set: &[Fix(Set::Flag(8.6), [-1262.12, 523.95, 274.2])],
        homes: &[&HOUSE],
        walk: ([-1252.78, 537.51], [-1264.8, 540.92], 26.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-10.9),
            at: -5.6,
            half: 1.5,
            high: 3.0,
            door: Roll::Shut,
            ink: C(0xa3372c),
            rows: 5,
            glass: &[3],
            fan: 1.05,
        },
        Bay {
            on: On::Front(-10.9),
            at: -0.85,
            half: 1.5,
            high: 3.0,
            door: Roll::Shut,
            ink: C(0xa3372c),
            rows: 5,
            glass: &[3],
            fan: 1.05,
        },
        Bay {
            on: On::Front(-10.9),
            at: 3.9,
            half: 1.5,
            high: 3.0,
            door: Roll::Shut,
            ink: C(0xa3372c),
            rows: 5,
            glass: &[3],
            fan: 1.05,
        },
    ],
    inner: &[],
    drains: &[],
    bands: &[],
};

station_detail!(Vec2::new(-1267.0, 540.5));
