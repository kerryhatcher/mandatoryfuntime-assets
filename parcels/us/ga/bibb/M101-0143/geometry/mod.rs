//! Fire Station No. 12, 5565 Bloomfield Road: brown brick with cream bands, as Station 1, with a bay of two doors that goes right through to the street behind.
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
    numbers: &["M101-0143"],
    address: "Fire Station No. 12, 5565 Bloomfield Road",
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
            what: "Brown brick with cream bands, two bays open right through, blue door, white bollards, flagpole, mast, shed",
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
            what: "What stands in the bays, and the rooms of the crew: closed doors are drawn where some way in must be",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-2867.3, 8872.5)],
    ..Parcel::EMPTY
};

static HOUSE: Home = Home {
    at: [-2854.0, 8858.0, -124.0],
    floor: 10.8,
    coat: Coat {
        wall: C(0x5e4337),
        base: C(0x5e4337),
        trim: C(0xe2dac3),
        shutter: C(0x2a2d30),
        roof: C(0x8b8a88),
        door: C(0x3f5f86),
        boards: None,
    },
    parts: &[
        Part::new([-2.0, -10.9, 8.4, 9.2], 4.7, 0.15, Crown::Flat(0.1)),
        Part::new([-15.3, -8.7, -2.0, 2.2], 3.13, 0.3, Crown::Flat(0.08)),
        Part::new([-11.6, 2.2, -2.0, 3.7], 3.1, 0.2, Crown::Flat(0.06)),
        Part::new([-5.6, 3.7, -2.0, 6.9], 3.1, 0.2, Crown::Flat(0.06)),
        Part::new([8.4, -8.7, 17.8, 7.0], 3.13, 0.3, Crown::Flat(0.08)),
    ],
    walls: &[
        (On::Front(-10.9), &[hole(Kind::Open, &[0.65, 5.75], 2.0, [0.0, 3.7])]),
        (On::Back(9.2), &[hole(Kind::Open, &[0.65, 5.75], 2.0, [0.0, 3.7])]),
        (
            On::Front(-8.7),
            &[
                hole(Kind::Fixed([1, 2]), &[-13.9, -11.6, -4.6], 0.36, [0.3, 2.45]),
                hole(Kind::Door, &[-8.4], 0.5, [0.0, 2.15]),
                hole(Kind::Fixed([1, 2]), &[10.2, 12.4, 14.6, 16.7], 0.36, [0.3, 2.45]),
            ],
        ),
        (
            On::Left(-15.3),
            &[
                hole(Kind::Glazed, &[-3.4], 0.5, [0.0, 2.15]),
                hole(Kind::Fixed([1, 2]), &[-6.8, -0.4], 0.36, [0.3, 2.45]),
            ],
        ),
        (
            On::Right(17.8),
            &[hole(Kind::Fixed([1, 2]), &[-6.0, -2.4, 1.2, 4.8], 0.36, [0.3, 2.45])],
        ),
        (On::Back(3.7), &[hole(Kind::Door, &[-8.6], 0.5, [0.0, 2.15])]),
        (
            On::Back(7.0),
            &[hole(Kind::Fixed([1, 2]), &[12.4, 15.6], 0.36, [0.3, 2.45])],
        ),
    ],
    skins: &[
        Skin(On::Front(-8.7), [-15.28, -2.02], [2.65, 3.03], 0.03, C(0xe2dac3)),
        Skin(On::Front(-8.7), [8.42, 17.78], [2.65, 3.03], 0.03, C(0xe2dac3)),
        Skin(On::Left(-15.3), [-8.68, 2.18], [2.65, 3.03], 0.03, C(0xe2dac3)),
        Skin(On::Right(17.8), [-8.68, 6.98], [2.65, 3.03], 0.03, C(0xe2dac3)),
        Skin(On::Front(-10.9), [-1.98, 8.38], [3.92, 4.62], 0.04, C(0xe2dac3)),
        Skin(On::Back(9.2), [-1.98, 8.38], [3.92, 4.62], 0.04, C(0xe2dac3)),
    ],
    signs: &[Plate {
        on: On::Front(-10.9),
        at: [3.2, 4.27],
        text: "FIRE STATION 12",
        dot: 0.04,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    envelope: Some(&Envelope {
        name: "fire_station_12_bay",
        storeys: &[[0.0, 4.4]],
        trim: C(0xe2dac3),
        rooms: &[Section {
            level: 0,
            plan: [-2.0, -10.9, 8.4, 9.2],
        }],
    }),
    yard: Yard {
        shrubs: &[
            ([-14.6, -9.7], 0.9, 1.2, Mat::RedLeaf),
            ([-5.6, -9.6], 0.75, 1.1, Mat::RedLeaf),
            ([-3.9, -9.6], 0.75, 1.1, Mat::RedLeaf),
            ([10.6, -9.7], 0.9, 1.2, Mat::RedLeaf),
            ([14.8, -9.7], 0.9, 1.2, Mat::RedLeaf),
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static SHED: Home = Home {
    at: [-2854.0, 8858.0, -124.0],
    floor: 10.55,
    coat: Coat {
        wall: C(0xe4e2da),
        boards: None,
        base: C(0x8d8a82),
        trim: C(0xdeddd6),
        shutter: C(0x2a2d30),
        roof: C(0x8a8e90),
        door: C(0xd9d8d2),
    },
    parts: &[Part::new([-7.9, 16.6, -2.0, 21.7], 3.1, 0.25, Crown::Wide(3.75))],
    walls: &[(On::Right(-2.0), &[hole(Kind::Garage, &[19.15], 1.4, [0.0, 2.3])])],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 12",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [-2817.35, 8865.84],
                    [-2847.54, 8821.08],
                    [-2892.81, 8851.61],
                    [-2862.84, 8896.05],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-2844.04, 8853.09],
                    [-2849.52, 8844.97],
                    [-2839.24, 8838.03],
                    [-2838.26, 8834.12],
                    [-2829.65, 8846.89],
                    [-2833.76, 8846.16],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-2860.73, 8864.47],
                    [-2866.1, 8856.51],
                    [-2880.03, 8865.91],
                    [-2883.13, 8866.31],
                    [-2875.98, 8876.92],
                    [-2874.49, 8874.11],
                    [-2867.75, 8869.45],
                    [-2862.42, 8866.09],
                    [-2857.05, 8874.05],
                    [-2853.48, 8871.64],
                    [-2851.22, 8869.27],
                    [-2854.13, 8864.96],
                    [-2856.62, 8866.64],
                    [-2858.91, 8863.24],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-2866.3, 8890.91],
                    [-2863.54, 8888.56],
                    [-2869.81, 8879.28],
                    [-2858.61, 8871.73],
                    [-2857.83, 8872.89],
                    [-2854.81, 8877.36],
                    [-2843.39, 8870.15],
                    [-2840.6, 8874.29],
                    [-2828.99, 8866.46],
                    [-2823.14, 8860.83],
                    [-2822.67, 8856.17],
                    [-2817.08, 8864.46],
                    [-2822.88, 8868.37],
                    [-2835.29, 8871.43],
                    [-2858.5, 8887.09],
                    [-2865.18, 8892.56],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-2865.28, 8853.79],
                    [-2870.09, 8846.66],
                    [-2850.75, 8832.41],
                    [-2844.89, 8829.66],
                    [-2841.17, 8830.53],
                    [-2846.76, 8822.24],
                    [-2847.91, 8825.9],
                    [-2874.43, 8843.8],
                    [-2883.03, 8855.38],
                    [-2878.22, 8862.51],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2856.7, 8879.12],
                    [-2859.94, 8874.31],
                    [-2859.86, 8874.26],
                    [-2856.62, 8879.07],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2859.02, 8880.69],
                    [-2862.27, 8875.88],
                    [-2862.18, 8875.82],
                    [-2858.94, 8880.63],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2861.34, 8882.25],
                    [-2864.59, 8877.44],
                    [-2864.5, 8877.39],
                    [-2861.26, 8882.2],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2863.66, 8883.82],
                    [-2866.91, 8879.01],
                    [-2866.83, 8878.95],
                    [-2863.58, 8883.76],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2869.78, 8855.62],
                    [-2873.02, 8850.81],
                    [-2872.94, 8850.75],
                    [-2869.7, 8855.56],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2872.1, 8857.18],
                    [-2875.35, 8852.37],
                    [-2875.26, 8852.32],
                    [-2872.02, 8857.13],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2874.42, 8858.75],
                    [-2877.67, 8853.94],
                    [-2877.58, 8853.88],
                    [-2874.34, 8858.69],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-2876.74, 8860.31],
                    [-2879.99, 8855.51],
                    [-2879.9, 8855.45],
                    [-2876.66, 8860.26],
                ],
            ),
        ],
        walks: &[
            Walk(Mat::Concrete, 1.0, &[[-2834.19, 8863.94], [-2842.24, 8852.0]]),
            Walk(Mat::Concrete, 1.0, &[[-2841.84, 8859.93], [-2838.53, 8857.69]]),
            Walk(Mat::Concrete, 1.6, &[[-2839.44, 8873.51], [-2842.57, 8868.87]]),
            Walk(Mat::Concrete, 1.5, &[[-2823.73, 8855.67], [-2830.54, 8847.0]]),
            Walk(Mat::Concrete, 1.5, &[[-2838.54, 8834.79], [-2841.56, 8830.31]]),
        ],
        set: &[
            Fix(Set::Flag(8.3), [-2833.17, 8863.13, 76.0]),
            Fix(Set::Mast(11.0), [-2851.43, 8871.47, 236.0]),
            Fix(Set::Table, [-2856.26, 8871.46, 236.0]),
            Fix(Set::Case(0.9, 0.9, 0.9, C(0x9aa09c)), [-2858.17, 8866.12, 236.0]),
            Fix(Set::Case(0.8, 2.0, 1.4, C(0xa0603c)), [-2855.01, 8866.52, 236.0]),
            Fix(Set::Case(0.9, 0.9, 0.9, C(0x9aa09c)), [-2866.56, 8853.69, 236.0]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [-2843.07, 8852.92, 236.0]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [-2845.84, 8848.64, 236.0]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [-2848.94, 8844.22, 236.0]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [-2861.48, 8865.33, 236.0]),
            Fix(Set::Post(0.09, 1.1, C(0xe6e4dc)), [-2867.35, 8856.63, 236.0]),
        ],
        homes: &[&HOUSE, &SHED],
        walk: ([-2841.7, 8845.84], [-2855.66, 8859.12], 32.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-10.9),
            at: 0.65,
            half: 2.0,
            high: 3.7,
            door: Roll::Up,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-10.9),
            at: 5.75,
            half: 2.0,
            high: 3.7,
            door: Roll::Up,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(9.2),
            at: 0.65,
            half: 2.0,
            high: 3.7,
            door: Roll::Up,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
        Bay {
            on: On::Back(9.2),
            at: 5.75,
            half: 2.0,
            high: 3.7,
            door: Roll::Up,
            ink: C(0xe9e8e2),
            rows: 5,
            glass: &[3],
            fan: 0.0,
        },
    ],
    inner: &[(On::Right(-1.838), -4.0), (On::Left(8.238), -4.0)],
    drains: &[[0.5, -9.0, 0.8, 7.4], [5.6, -9.0, 5.9, 7.4]],
    bands: &[],
};

station_detail!(Vec2::new(-2854.0, 8858.0));
