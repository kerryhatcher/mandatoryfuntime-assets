//! Fire Station No. 7, 1109 Rocky Creek Road: dark brown brick under a low white gable, two bays that go right through, an office with a glass front, and a brick tower for training behind.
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
    numbers: &["P101-0204"],
    address: "Fire Station No. 7, 1109 Rocky Creek Road",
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
            what: "Brown brick, bays open right through, office with a glass front under a wide roof, tower of red brick, flagpole",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
        },
        Evidence {
            what: "Height of the tower, from its lean and its shadow",
            known: Known::Seen,
            from: "The county's aerial photo of early 2025",
        },
        Evidence {
            what: "Sizes of doors and windows, and the sides that no photo shows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What stands in the bays, and the rooms of the crew: closed doors are drawn where some way in must be",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(730.3, 5690.6), Vec2::new(739.8, 5691.0)],
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [746.0, 5730.0, -35.0],
    floor: 10.72,
    coat: Coat {
        wall: C(0x4a332b),
        base: C(0x4a332b),
        trim: C(0x4b3a33),
        shutter: C(0x2a2d30),
        roof: C(0xdedbd2),
        door: C(0x5a3a30),
        boards: None,
    },
    parts: &[
        Part::new([-13.2, -4.8, -9.3, 12.7], 3.95, 0.0, Crown::Shed(On::Right(0.0), 4.4)),
        Part::new([-9.3, -4.8, -4.1, 12.7], 4.4, 0.0, Crown::Shed(On::Right(0.0), 4.9)),
        Part::new([-4.1, -4.8, 0.9, 12.7], 4.4, 0.0, Crown::Shed(On::Left(0.0), 4.9)),
        Part::new([0.9, -4.8, 12.2, 12.7], 3.1, 0.0, Crown::Shed(On::Left(0.0), 4.4)),
        Part::new([-9.3, 12.7, 0.9, 16.6], 4.1, 0.1, Crown::Flat(0.05)),
        Part::new([1.4, -8.4, 10.6, -4.8], 3.4, 0.85, Crown::Flat(0.1)),
    ],
    walls: &[
        (On::Front(-4.8), &[hole(Kind::Open, &[-6.6, -1.75], 2.0, [0.0, 3.3])]),
        (On::Back(16.6), &[hole(Kind::Open, &[-6.6, -1.75], 2.0, [0.0, 3.3])]),
        (
            On::Front(-8.4),
            &[
                hole(Kind::Fixed([1, 1]), &[2.7, 4.7, 8.7], 0.85, [0.3, 2.8]),
                hole(Kind::Shop, &[6.7], 0.85, [0.0, 2.8]),
            ],
        ),
        (On::Right(10.6), &[hole(Kind::Fixed([1, 1]), &[-6.6], 1.2, [0.3, 2.8])]),
        (
            On::Right(12.2),
            &[
                hole(Kind::Fixed([2, 1]), &[-2.2, 2.4, 7.0], 0.8, [1.1, 2.3]),
                hole(Kind::Door, &[10.4], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Back(12.7),
            &[hole(Kind::Fixed([2, 1]), &[4.0, 8.6], 0.8, [1.1, 2.3])],
        ),
        (
            On::Left(-13.2),
            &[hole(Kind::Fixed([2, 1]), &[-1.0, 4.0, 9.0], 0.8, [1.4, 2.4])],
        ),
    ],
    porches: &[Porch {
        deck: [-8.8, 16.4, 0.45, 16.9],
        ramps: &[([-6.6, 19.6], [-6.6, 16.85], 4.2), ([-1.75, 19.6], [-1.75, 16.85], 4.2)],
        y: [0.0, 2.8],
        roof: Crown::Bare,
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    stacks: &[Stack {
        at: [5.0, -6.0],
        half: [1.7, 0.2],
        top: 5.0,
        ink: C(0x4a332b),
    }],
    units: &[([3.4, 3.2], 4.1)],
    envelope: Some(&Envelope {
        name: "fire_station_7_bay",
        storeys: &[[0.0, 3.9]],
        trim: C(0x4b3a33),
        rooms: &[Section {
            level: 0,
            plan: [-9.3, -4.8, 0.9, 16.6],
        }],
    }),
    yard: Yard {
        hedges: &[(&[[3.9, -12.2], [12.2, -12.2]], 1.1, 0.8)],
        shrubs: &[
            ([14.6, -2.6], 1.4, 1.6, Mat::DarkLeaf),
            ([16.8, -3.4], 1.4, 1.6, Mat::DarkLeaf),
            ([14.4, -5.0], 1.2, 1.4, Mat::DarkLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static TOWER: Home = Home {
    at: [746.0, 5730.0, -35.0],
    floor: 10.2,
    coat: Coat {
        wall: C(0x7d4436),
        boards: None,
        base: C(0x7d4436),
        trim: C(0x9a9890),
        shutter: C(0x2a2d30),
        roof: C(0x8d8c86),
        door: C(0x5a5f62),
    },
    parts: &[Part::new([-3.5, 35.3, 1.9, 39.6], 16.4, 0.0, Crown::Flat(0.9))],
    walls: &[(
        On::Front(35.3),
        &[
            hole(Kind::Door, &[-2.2], 0.47, [0.0, 2.15]),
            hole(Kind::Louvre, &[-1.4], 0.45, [3.6, 5.0]),
            hole(Kind::Louvre, &[-1.4], 0.45, [6.7, 8.1]),
            hole(Kind::Louvre, &[-1.4], 0.45, [9.8, 11.2]),
            hole(Kind::Louvre, &[-1.4], 0.45, [12.9, 14.3]),
        ],
    )],
    ..Home::EMPTY
};

static SHED: Home = Home {
    at: [746.0, 5730.0, -35.0],
    floor: 9.55,
    coat: Coat {
        wall: C(0xdcd8cc),
        boards: Some(0.3),
        base: C(0x8d8a82),
        trim: C(0xe6e3da),
        shutter: C(0x2a2d30),
        roof: C(0x5f4f48),
        door: C(0xd0cdc2),
    },
    parts: &[
        Part::new([5.3, 31.7, 14.4, 50.8], 4.4, 0.3, Crown::Deep(6.2)),
        Part::new([14.4, 31.7, 19.8, 39.3], 3.7, 0.25, Crown::Shed(On::Left(0.0), 4.4)),
    ],
    walls: &[(
        On::Front(31.7),
        &[hole(Kind::Garage, &[7.6, 11.9, 17.0], 1.6, [0.0, 3.0])],
    )],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 7",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [744.92, 5760.54],
                    [792.4, 5728.27],
                    [775.49, 5684.94],
                    [755.98, 5657.09],
                    [700.53, 5694.7],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [741.11, 5739.41],
                    [748.97, 5733.9],
                    [756.9, 5745.56],
                    [761.19, 5748.91],
                    [763.39, 5750.3],
                    [751.75, 5758.44],
                    [751.59, 5756.12],
                    [749.54, 5751.45],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [763.99, 5720.82],
                    [767.43, 5718.41],
                    [778.52, 5735.3],
                    [782.77, 5736.48],
                    [775.07, 5741.87],
                    [773.45, 5736.42],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [748.13, 5711.42],
                    [757.08, 5724.2],
                    [763.99, 5720.82],
                    [773.33, 5714.28],
                    [759.35, 5695.02],
                    [750.11, 5701.0],
                    [744.03, 5692.32],
                    [732.07, 5700.69],
                    [728.05, 5699.84],
                    [714.78, 5709.13],
                    [721.42, 5725.24],
                    [722.57, 5726.87],
                    [728.73, 5722.07],
                    [728.61, 5721.91],
                    [737.63, 5715.6],
                    [739.12, 5717.73],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [749.36, 5733.75],
                    [752.29, 5737.07],
                    [761.96, 5730.3],
                    [763.34, 5732.27],
                    [753.1, 5739.44],
                    [749.03, 5733.98],
                ],
            ),
            Area(
                Mat::Cobble,
                3,
                &[
                    [740.41, 5686.79],
                    [742.7, 5685.19],
                    [748.78, 5691.43],
                    [755.66, 5693.94],
                    [757.48, 5695.84],
                    [750.27, 5700.88],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.4, &[[745.65, 5760.89], [751.44, 5756.95]]),
            Walk(Mat::Concrete, 1.4, &[[762.53, 5749.43], [774.94, 5740.99]]),
            Walk(Mat::Concrete, 1.4, &[[781.98, 5736.06], [792.75, 5728.76]]),
        ],
        lows: &[
            Low(
                0.22,
                0.9,
                Mat::BrownShingle,
                &[[753.67, 5735.37], [755.16, 5737.5], [763.11, 5731.94], [759.43, 5726.7]],
            ),
            Low(0.35, 0.9, Mat::RedBrick, &[[771.16, 5723.74], [772.8, 5722.59]]),
        ],
        set: &[
            Fix(Set::Flag(8.8), [773.45, 5722.13, 345.0]),
            Fix(Set::Case(1.8, 3.0, 2.3, C(0x9aa8b0)), [725.57, 5729.41, 325.0]),
            Fix(Set::Lamp(9.4, 1), [717.83, 5713.83, 55.0]),
            Fix(Set::Post(0.1, 1.1, C(0xd9b53a)), [742.55, 5739.98, 325.0]),
            Fix(Set::Post(0.1, 1.1, C(0xd9b53a)), [746.24, 5737.4, 325.0]),
            Fix(Set::Post(0.1, 1.1, C(0xd9b53a)), [749.68, 5734.99, 325.0]),
        ],
        homes: &[&HOUSE, &TOWER, &SHED],
        walk: ([750.43, 5743.99], [741.9, 5720.66], 40.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-4.8),
            at: -6.6,
            half: 2.0,
            high: 3.3,
            door: Roll::Up,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-4.8),
            at: -1.75,
            half: 2.0,
            high: 3.3,
            door: Roll::Up,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(16.6),
            at: -6.6,
            half: 2.0,
            high: 3.3,
            door: Roll::Up,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(16.6),
            at: -1.75,
            half: 2.0,
            high: 3.3,
            door: Roll::Up,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
    ],
    inner: &[(On::Left(0.738), 3.2)],
    drains: &[[-6.75, -3.0, -6.45, 15.0], [-1.9, -3.0, -1.6, 15.0]],
    bands: &[],
};

station_detail!(Vec2::new(746.0, 5730.0));
