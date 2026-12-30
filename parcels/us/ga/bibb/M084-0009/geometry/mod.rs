//! Fire Station No. 8, 3611 Mercer University Drive: a low wing of brown brick by the road, a bay with two doors behind a dark metal brow, and two halls of metal beside it.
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
    numbers: &["M084-0009"],
    address: "Fire Station No. 8, 3611 Mercer University Drive",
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
            what: "Brown brick, dark metal brow over two open bays, sign wall, siren on a pole, flagpole",
            known: Known::Seen,
            from: "Google's Street View, looked at on 28 December 2026",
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
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [-4103.0, 5130.0, -99.7],
    floor: 10.27,
    coat: Coat {
        wall: C(0x5b4436),
        base: C(0x5b4436),
        trim: C(0x4a4541),
        shutter: C(0x2a2d30),
        roof: C(0xa8a7a2),
        door: C(0x5a3a30),
        boards: None,
    },
    parts: &[
        Part::new([-20.6, -8.5, -9.3, 10.4], 2.85, 0.15, Crown::Flat(0.1)),
        Part::new([-9.3, -9.0, 0.6, 8.2], 4.0, 0.05, Crown::Flat(0.08)),
        Part::new([-9.3, -10.9, 0.6, -9.0], 4.2, 0.0, Crown::Shed(On::Back(0.0), 5.3))
            .on(3.35)
            .ink(C(0x34302e)),
        Part::new([-9.3, 8.2, 0.6, 10.4], 2.85, 0.1, Crown::Flat(0.08)),
        Part::new([0.9, -7.0, 8.2, 10.4], 3.75, 0.05, Crown::Flat(0.02)).ink(C(0xb9b6ac)),
        Part::new([8.2, -6.3, 13.5, 10.4], 3.0, 0.05, Crown::Shed(On::Left(0.0), 3.35)).ink(C(0xc3c5c2)),
    ],
    walls: &[
        (On::Front(-9.0), &[hole(Kind::Open, &[-6.85, -1.85], 2.05, [0.0, 3.3])]),
        (
            On::Front(-8.5),
            &[
                hole(Kind::Fixed([2, 1]), &[-18.4, -15.4], 0.8, [1.0, 2.3]),
                hole(Kind::Glazed, &[-10.5], 0.5, [0.0, 2.15]),
            ],
        ),
        (
            On::Left(-20.6),
            &[hole(Kind::Fixed([2, 1]), &[-6.0, -2.0, 2.0, 6.0], 0.8, [1.0, 2.3])],
        ),
        (
            On::Back(10.4),
            &[
                hole(Kind::Fixed([2, 1]), &[-17.0, -13.0], 0.8, [1.0, 2.3]),
                hole(Kind::Door, &[-4.0], 0.5, [0.0, 2.15]),
            ],
        ),
        (On::Front(-7.0), &[hole(Kind::Garage, &[4.55], 1.9, [0.0, 3.2])]),
        (On::Front(-6.3), &[hole(Kind::Garage, &[10.85], 1.7, [0.0, 2.7])]),
    ],
    units: &[([-14.4, 2.2], 2.95), ([-17.6, 1.7], 2.95), ([-12.8, -1.6], 2.95)],
    envelope: Some(&Envelope {
        name: "fire_station_8_bay",
        storeys: &[[0.0, 3.85]],
        trim: C(0x4a4541),
        rooms: &[Section {
            level: 0,
            plan: [-9.3, -9.0, 0.6, 8.2],
        }],
    }),
    yard: Yard {
        hedges: &[
            (&[[-21.3, 0.6], [-21.3, 8.8]], 0.9, 1.0),
            (&[[-19.8, -9.1], [-13.8, -9.1]], 0.7, 0.7),
            (&[[-24.0, -7.6], [-24.0, -2.0]], 0.9, 0.9),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 8",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [-4075.11, 5162.57],
                    [-4079.41, 5149.3],
                    [-4099.12, 5152.67],
                    [-4110.08, 5151.5],
                    [-4115.81, 5117.99],
                    [-4117.3, 5108.1],
                    [-4098.76, 5101.38],
                    [-4131.41, 5106.25],
                    [-4107.64, 5168.13],
                ],
            ),
            Area(
                Mat::Asphalt,
                3,
                &[
                    [-4089.18, 5149.14],
                    [-4092.85, 5127.66],
                    [-4090.92, 5125.91],
                    [-4088.83, 5121.49],
                    [-4087.87, 5115.24],
                    [-4084.33, 5128.84],
                    [-4078.17, 5148.28],
                    [-4081.26, 5147.99],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-4094.03, 5127.86],
                    [-4096.27, 5127.83],
                    [-4098.59, 5114.23],
                    [-4115.74, 5117.16],
                    [-4117.26, 5108.29],
                    [-4094.41, 5099.52],
                    [-4088.4, 5113.3],
                    [-4087.96, 5118.3],
                    [-4089.35, 5123.2],
                    [-4091.84, 5126.47],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4088.65, 5146.27],
                    [-4083.33, 5145.36],
                    [-4083.31, 5145.45],
                    [-4088.64, 5146.36],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4089.13, 5143.51],
                    [-4083.8, 5142.6],
                    [-4083.79, 5142.69],
                    [-4089.11, 5143.6],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4089.6, 5140.75],
                    [-4084.28, 5139.84],
                    [-4084.26, 5139.93],
                    [-4089.58, 5140.84],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4089.82, 5139.46],
                    [-4084.49, 5138.55],
                    [-4084.48, 5138.65],
                    [-4089.8, 5139.56],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4089.06, 5140.62],
                    [-4089.64, 5139.6],
                    [-4089.55, 5139.55],
                    [-4088.97, 5140.57],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4088.27, 5140.49],
                    [-4088.85, 5139.47],
                    [-4088.76, 5139.42],
                    [-4088.18, 5140.44],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4087.48, 5140.35],
                    [-4088.06, 5139.33],
                    [-4087.97, 5139.28],
                    [-4087.39, 5140.3],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4086.69, 5140.22],
                    [-4087.27, 5139.2],
                    [-4087.19, 5139.15],
                    [-4086.61, 5140.17],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4085.9, 5140.08],
                    [-4086.48, 5139.06],
                    [-4086.4, 5139.01],
                    [-4085.82, 5140.03],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-4085.12, 5139.95],
                    [-4085.7, 5138.93],
                    [-4085.61, 5138.88],
                    [-4085.03, 5139.9],
                ],
            ),
            Area(
                Mat::RedPaver,
                4,
                &[
                    [-4093.03, 5139.66],
                    [-4093.33, 5137.88],
                    [-4091.95, 5137.65],
                    [-4091.65, 5139.42],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-4111.83, 5140.64],
                    [-4114.29, 5126.25],
                    [-4117.05, 5126.72],
                    [-4114.59, 5141.11],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.5, &[[-4078.95, 5148.41], [-4099.26, 5151.88]]),
            Walk(Mat::Concrete, 1.2, &[[-4089.83, 5149.46], [-4091.85, 5137.63]]),
        ],
        lows: &[
            Low(
                0.25,
                0.9,
                Mat::BrownShingle,
                &[[-4112.13, 5140.69], [-4114.59, 5141.11], [-4117.05, 5126.72]],
            ),
            Low(0.3, 0.8, Mat::BrownShingle, &[[-4092.21, 5151.59], [-4096.94, 5152.4]]),
            Low(
                0.35,
                1.0,
                Mat::BrownShingle,
                &[[-4081.93, 5151.15], [-4082.17, 5149.77]],
            ),
        ],
        set: &[
            Fix(Set::Flag(8.8), [-4081.51, 5151.28, 100.3]),
            Fix(Set::Post(0.16, 15.6, C(0x6b5a48)), [-4101.83, 5101.8, 260.3]),
            Fix(Set::Case(1.2, 1.2, 0.9, C(0xe0dfd8)), [-4102.16, 5102.87, 260.3]),
            Fix(Set::Case(2.6, 3.8, 2.4, C(0x9aa8b0)), [-4120.35, 5116.33, 260.3]),
        ],
        homes: &[&HOUSE],
        walk: ([-4087.87, 5131.88], [-4102.66, 5131.97], 30.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-9.0),
            at: -6.85,
            half: 2.05,
            high: 3.3,
            door: Roll::Up,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-9.0),
            at: -1.85,
            half: 2.05,
            high: 3.3,
            door: Roll::Up,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
    ],
    inner: &[(On::Right(-9.138), 3.6), (On::Front(8.038), -2.4)],
    drains: &[[-7.0, -7.5, -6.7, 6.5], [-2.0, -7.5, -1.7, 6.5]],
    bands: &[],
};

station_detail!(Vec2::new(-4103.0, 5130.0));
