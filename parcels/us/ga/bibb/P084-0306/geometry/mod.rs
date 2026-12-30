//! Fire Station No. 5, 2265 Second Street: low, of buff brick, with a flat roof that stands far out, and a bay that goes through from Second Street to the alley.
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
    numbers: &["P084-0306"],
    address: "Fire Station No. 5, 2265 Second Street",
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
            what: "Buff brick, white panels between the windows, doors of glass at both ends of the bay, low screen wall, steps at the back",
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
    at: [-113.0, 2705.0, -92.4],
    floor: 33.2,
    coat: Coat {
        wall: C(0xb79b78),
        base: C(0xb79b78),
        trim: C(0xd9d5c8),
        shutter: C(0x2a2d30),
        roof: C(0xa9a59b),
        door: C(0x7a4a38),
        boards: None,
    },
    parts: &[
        Part::new([4.4, -9.0, 16.2, 8.2], 4.45, 0.6, Crown::Flat(0.05)),
        Part::new([-8.2, -5.0, 4.4, 4.0], 4.4, 0.7, Crown::Flat(0.05)),
        Part::new([-1.4, 4.0, 4.4, 5.6], 4.4, 0.6, Crown::Flat(0.05)),
    ],
    walls: &[
        (
            On::Front(-5.0),
            &[hole(
                Kind::Fixed([1, 2]),
                &[-6.6, -4.4, -2.2, 0.0, 2.2],
                0.75,
                [0.5, 3.0],
            )],
        ),
        (
            On::Left(-8.2),
            &[
                hole(Kind::Glazed, &[1.6], 0.5, [0.0, 2.15]),
                hole(Kind::Fixed([1, 2]), &[-2.2], 0.75, [0.5, 3.0]),
            ],
        ),
        (
            On::Back(4.0),
            &[hole(Kind::Fixed([1, 1]), &[-6.0, -3.4], 0.6, [1.6, 2.8])],
        ),
        (On::Back(5.6), &[hole(Kind::Door, &[1.4], 0.5, [0.0, 2.15])]),
        (
            On::Right(16.2),
            &[
                hole(Kind::Fixed([1, 1]), &[-4.0, 0.0, 4.0], 0.7, [2.4, 3.4]),
                hole(Kind::Door, &[-6.8], 0.5, [0.0, 2.15]),
            ],
        ),
    ],
    skins: &[
        Skin(On::Front(-5.0), [-5.81, -5.19], [0.5, 3.0], 0.03, C(0xe7e4da)),
        Skin(On::Front(-5.0), [-3.61, -2.99], [0.5, 3.0], 0.03, C(0xe7e4da)),
        Skin(On::Front(-5.0), [-1.41, -0.79], [0.5, 3.0], 0.03, C(0xe7e4da)),
        Skin(On::Front(-5.0), [0.79, 1.41], [0.5, 3.0], 0.03, C(0xe7e4da)),
    ],
    signs: &[Plate {
        on: On::Front(-9.0),
        at: [10.0, 3.95],
        text: "FIRE STATION No 5",
        dot: 0.035,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    ..Home::EMPTY
};

static STATION: Station = Station {
    park: Park {
        name: "Fire Station No. 5",
        areas: &[
            Area(
                Mat::Lawn,
                1,
                &[
                    [-105.46, 2717.7],
                    [-97.95, 2705.87],
                    [-99.66, 2700.84],
                    [-107.76, 2701.18],
                    [-107.06, 2717.76],
                ],
            ),
            Area(
                Mat::Lawn,
                1,
                &[
                    [-105.66, 2689.08],
                    [-106.41, 2671.19],
                    [-89.82, 2670.5],
                    [-93.68, 2688.38],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-103.65, 2701.11],
                    [-104.16, 2689.12],
                    [-93.87, 2688.58],
                    [-98.48, 2702.79],
                    [-99.75, 2701.14],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-121.77, 2705.97],
                    [-122.54, 2687.58],
                    [-134.24, 2687.87],
                    [-138.25, 2690.04],
                    [-127.1, 2707.59],
                    [-126.16, 2706.15],
                ],
            ),
            Area(
                Mat::Concrete,
                3,
                &[
                    [-106.13, 2687.5],
                    [-106.81, 2671.11],
                    [-143.02, 2671.83],
                    [-135.16, 2687.31],
                    [-122.19, 2686.37],
                    [-122.11, 2688.17],
                ],
            ),
            Area(
                Mat::Dirt,
                3,
                &[
                    [-114.84, 2718.49],
                    [-115.04, 2713.69],
                    [-107.44, 2713.37],
                    [-107.24, 2718.17],
                ],
            ),
            Area(
                Mat::YellowPaint,
                6,
                &[
                    [-103.24, 2694.33],
                    [-96.04, 2694.03],
                    [-96.04, 2694.13],
                    [-103.23, 2694.43],
                ],
            ),
        ],
        walks: &[Walk(
            Mat::Concrete,
            1.3,
            &[[-115.58, 2715.12], [-120.3, 2712.31], [-122.75, 2706.41]],
        )],
        nets: &[
            Net(1.7, Mat::Metal, &[[-135.36, 2687.32], [-143.61, 2672.05]]),
            Net(1.2, Mat::Metal, &[[-105.71, 2687.78], [-106.45, 2672.7]]),
        ],
        lows: &[Low(
            0.25,
            1.2,
            Mat::Buff,
            &[[-114.93, 2718.69], [-107.04, 2718.36], [-107.32, 2711.57]],
        )],
        set: &[
            Fix(Set::Flag(8.8), [-105.21, 2685.46, 267.6]),
            Fix(Set::Case(4.0, 2.8, 2.3, C(0x9aa8b0)), [-120.14, 2673.07, 267.6]),
        ],
        homes: &[&HOUSE],
        walk: ([-98.39, 2695.38], [-113.25, 2699.01], 30.0),
        ..Park::EMPTY
    },
    home: &HOUSE,
    bays: &[
        Bay {
            on: On::Front(-9.0),
            at: 7.0,
            half: 1.85,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[1, 2, 3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Front(-9.0),
            at: 13.0,
            half: 1.85,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[1, 2, 3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(8.2),
            at: 7.0,
            half: 1.85,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[1, 2, 3, 4],
            fan: 0.0,
        },
        Bay {
            on: On::Back(8.2),
            at: 13.0,
            half: 1.85,
            high: 3.5,
            door: Roll::Shut,
            ink: C(0xd9d7ce),
            rows: 5,
            glass: &[1, 2, 3, 4],
            fan: 0.0,
        },
    ],
    inner: &[],
    drains: &[],
    bands: &[],
};

station_detail!(Vec2::new(-113.0, 2705.0));
