//! Fire Station No. 1, 195 Coliseum Drive: a low house of brown brick with cream bands, and the tall middle where the engines stand.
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
    numbers: &["R072-0882"],
    address: "Fire Station No. 1, 195 Coliseum Drive",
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
            what: "Brown brick with cream bands and panels, narrow windows, two doors in sections, clipped shrubs, brick wall with a hedge, mast, flagpole, white shed",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "The height of the mast",
            known: Known::Seen,
            from: "The county's aerial photo of early 2025",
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
    also: &[Vec2::new(391.5, -1380.5)],
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [373.0, -1382.0, 61.0],
    floor: 6.64,
    coat: Coat {
        wall: C(0x5e4337),
        base: C(0x5e4337),
        trim: C(0xe2dac3),
        shutter: C(0x2a2d30),
        roof: C(0x77787a),
        door: C(0xd6d3c8),
        boards: None,
    },
    parts: &[
        Part::new([-3.1, -10.4, 6.3, 6.9], 4.45, 0.15, Crown::Flat(0.1)),
        Part::new([-16.4, -9.6, -3.1, 1.5], 3.08, 0.35, Crown::Flat(0.08)),
        Part::new([-7.2, 1.5, -3.1, 5.7], 3.05, 0.3, Crown::Flat(0.08)),
        Part::new([6.3, -9.6, 16.2, 1.5], 3.08, 0.35, Crown::Flat(0.08)),
        Part::new([6.3, 1.5, 10.7, 5.6], 3.05, 0.3, Crown::Flat(0.08)),
    ],
    walls: &[
        (
            On::Front(-9.6),
            &[
                hole(
                    Kind::Fixed([1, 2]),
                    &[-14.9, -12.6, -10.3, -8.0, -5.6],
                    0.36,
                    [0.3, 2.45],
                ),
                hole(Kind::Fixed([1, 2]), &[8.3, 10.5, 12.7, 14.9], 0.36, [0.3, 2.45]),
            ],
        ),
        (
            On::Left(-16.4),
            &[
                hole(Kind::Fixed([1, 2]), &[-7.4, -4.8], 0.36, [0.3, 2.45]),
                hole(Kind::Glazed, &[-1.4], 0.47, [0.0, 2.15]),
            ],
        ),
        (
            On::Right(16.2),
            &[hole(Kind::Fixed([1, 2]), &[-7.2, -4.2, -1.2], 0.36, [0.3, 2.45])],
        ),
        (
            On::Back(1.5),
            &[
                hole(Kind::Door, &[-10.0], 0.47, [0.0, 2.15]),
                hole(Kind::Fixed([1, 2]), &[-13.4, 13.6], 0.36, [0.3, 2.45]),
            ],
        ),
    ],
    skins: &[
        Skin(On::Front(-9.6), [-16.38, -3.12], [2.6, 2.98], 0.03, C(0xe2dac3)),
        Skin(On::Front(-9.6), [6.32, 16.18], [2.6, 2.98], 0.03, C(0xe2dac3)),
        Skin(On::Left(-16.4), [-9.58, 1.48], [2.6, 2.98], 0.03, C(0xe2dac3)),
        Skin(On::Right(16.2), [-9.58, 1.48], [2.6, 2.98], 0.03, C(0xe2dac3)),
        Skin(On::Front(-10.4), [-3.08, 6.28], [3.72, 4.4], 0.04, C(0xe2dac3)),
    ],
    signs: &[Plate {
        on: On::Front(-10.4),
        at: [1.6, 4.06],
        text: "STATION 1",
        dot: 0.045,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    yard: Yard {
        hedges: &[
            (&[[-30.0, -16.5], [-20.9, -16.5]], 1.7, 1.15),
            (&[[8.0, -10.7], [15.6, -10.7]], 0.9, 0.8),
            (&[[-17.6, -8.8], [-17.6, 0.6]], 1.0, 1.0),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static SHED: Home = Home {
    at: [373.0, -1382.0, 61.0],
    floor: 6.64,
    coat: Coat {
        wall: C(0xe4e2da),
        boards: None,
        base: C(0x8d8a82),
        trim: C(0xdeddd6),
        shutter: C(0x2a2d30),
        roof: C(0x4d4c4a),
        door: C(0xd9d8d2),
    },
    parts: &[Part::new([7.2, 13.4, 15.0, 19.9], 3.3, 0.25, Crown::Wide(4.15))],
    walls: &[(On::Left(7.2), &[hole(Kind::Garage, &[15.2, 18.2], 1.25, [0.0, 2.3])])],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 1",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [333.26, -1402.96],
                    [365.88, -1421.04],
                    [378.87, -1427.1],
                    [395.97, -1431.32],
                    [411.37, -1432.42],
                    [412.61, -1366.23],
                    [365.97, -1342.09],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [362.26, -1379.93],
                    [367.06, -1371.27],
                    [353.31, -1363.88],
                    [350.97, -1361.1],
                    [350.37, -1358.48],
                    [342.71, -1372.3],
                    [345.42, -1371.52],
                    [348.61, -1372.37],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [377.58, -1387.97],
                    [384.27, -1375.9],
                    [387.51, -1377.69],
                    [386.35, -1381.85],
                    [394.96, -1386.74],
                    [397.92, -1387.58],
                    [399.76, -1390.66],
                    [399.34, -1396.37],
                    [401.01, -1418.11],
                    [394.56, -1427.68],
                    [386.54, -1425.64],
                    [384.26, -1400.25],
                    [385.01, -1392.09],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [361.56, -1418.31],
                    [370.82, -1401.6],
                    [351.41, -1390.84],
                    [342.1, -1407.63],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [374.51, -1397.01],
                    [379.07, -1388.79],
                    [376.53, -1387.39],
                    [374.49, -1391.06],
                    [370.82, -1389.02],
                    [368.3, -1393.57],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [350.24, -1392.94],
                    [351.7, -1390.32],
                    [349.42, -1389.05],
                    [347.97, -1391.68],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [334.3, -1399.42],
                    [336.53, -1395.4],
                    [334.61, -1394.33],
                    [332.38, -1398.36],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.5, &[[353.77, -1392.15], [360.94, -1379.2]]),
            Walk(Mat::Concrete, 1.5, &[[330.71, -1399.72], [345.86, -1371.76]]),
            Walk(Mat::Concrete, 1.5, &[[351.22, -1361.47], [362.4, -1340.68]]),
        ],
        nets: &[Net(
            1.8,
            Mat::Bark,
            &[[381.83, -1368.14], [387.93, -1357.12], [402.66, -1364.6]],
        )],
        lows: &[Low(0.25, 0.75, Mat::RedBrick, &[[345.14, -1401.32], [349.8, -1392.92]])],
        set: &[
            Fix(Set::Flag(8.7), [349.43, -1391.11, 261.0]),
            Fix(Set::Mast(11.0), [373.74, -1397.16, 61.0]),
            Fix(Set::Table, [371.71, -1393.4, 61.0]),
            Fix(Set::Case(0.9, 0.9, 0.9, C(0x9aa09c)), [375.82, -1390.31, 61.0]),
            Fix(Set::Case(0.9, 0.9, 0.9, C(0x9aa09c)), [381.51, -1373.45, 61.0]),
            Fix(Set::Case(1.2, 2.4, 1.5, C(0xb9a98a)), [371.66, -1390.4, 61.0]),
            Fix(Set::Case(0.8, 0.8, 1.1, C(0xb9bdb6)), [358.11, -1351.11, 61.0]),
        ],
        homes: &[&HOUSE, &SHED],
        walk: ([356.28, -1370.9], [372.03, -1383.75], 34.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-10.4),
            at: -0.75,
            half: 1.75,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-10.4),
            at: 3.95,
            half: 1.75,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(6.9),
            at: -0.75,
            half: 1.75,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(6.9),
            at: 3.95,
            half: 1.75,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
    ],
    inner: &[],
    drains: &[],
    bands: &[],
};

station_detail!(Vec2::new(373.0, -1382.0));
