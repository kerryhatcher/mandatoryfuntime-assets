//! 805 Martin Luther King Jr. Boulevard: Hemlock Lofts, once a bottling plant: a long building of red brick with two storeys, a row of wide glass doors in black frames under flat black hoods, black windows of many panes above and a row of skylights in the roof.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q082-0178"],
    address: "805 Martin Luther King Jr. Boulevard",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, glass doors, hoods, wall lamps, black windows, black down pipes",
            known: Known::Seen,
            from: "Photo of a prize of the Historic Macon Foundation of 2024, looked at only",
        },
        Evidence {
            what: "White roof with eight skylights in a row and a line of machines, wall between the two halves, car park, paving",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "How many doors and windows there are: one of each for every home",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "White walls, pale wood floor, green kitchen island with a black top, white cupboards, black rail of the stair",
            known: Known::Seen,
            from: "Photo of a prize of the Historic Macon Foundation of 2024, looked at only",
        },
        Evidence {
            what: "The plan of every home, as only one room was seen and that there are 17 homes is known; the ceilings are flat here, though the real ones upstairs show the steel under the roof and a long skylight",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(324.9, 933.9));

pub static HOME: Home = Home {
    at: [359.50, 925.95, -180.0],
    floor: 1.42,
    coat: Coat {
        wall: C(0x9c4733),
        boards: None,
        base: C(0x7e3a2b),
        trim: C(0x1f2123),
        shutter: C(0x2a302e),
        roof: C(0xe4e6e6),
        door: C(0x3a2a22),
    },
    parts: &[Part::new(
        [0.0, 0.0, 69.11, 16.41],
        8.39,
        0.1,
        Crown::Deck([2.0, 7.4, 67.0, 9.0], 9.49),
    )],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [0.20, 3.95],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [4.27, 8.02],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [8.33, 12.08],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [12.40, 16.15],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [16.46, 20.21],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [20.53, 24.28],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [24.59, 28.34],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [28.66, 32.41],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [32.72, 36.47],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [36.79, 40.54],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [40.85, 44.60],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [44.92, 48.67],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [48.98, 52.73],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [53.05, 56.80],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [57.11, 60.86],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [61.18, 64.93],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
        Awning {
            on: On::Front(0.0),
            span: [65.24, 68.99],
            top: 3.25,
            down: 0.05,
            out: 1.2,
            edge: 0.14,
            ink: C(0x1f2123),
        },
    ],
    lumps: &[
        ([1.40, 9.2, 4.60, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([8.80, 9.2, 12.00, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([16.20, 9.2, 19.40, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([23.60, 9.2, 26.80, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([34.80, 9.2, 38.00, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([42.00, 9.2, 45.20, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([49.40, 9.2, 52.60, 11.4], 9.19, 10.29, C(0x5d666b)),
        ([57.00, 9.2, 60.20, 11.4], 9.19, 10.29, C(0x5d666b)),
    ],
    walls: &[
        (
            On::Left(0.0),
            &[
                sash(&[2.73, 8.21, 13.67], 0.46, [0.65, 2.75]).panes([4, 3]),
                sash(&[2.73, 8.21, 13.67], 0.46, [4.5, 6.45]).panes([4, 3]),
            ],
        ),
        (
            On::Right(69.11),
            &[
                sash(&[2.73, 8.21, 13.67], 0.46, [0.65, 2.75]).panes([4, 3]),
                sash(&[2.73, 8.21, 13.67], 0.46, [4.5, 6.45]).panes([4, 3]),
            ],
        ),
        (
            On::Front(0.0),
            &[
                hole(
                    Kind::Glazed,
                    &[
                        1.55, 5.62, 9.68, 13.75, 17.81, 21.88, 25.94, 30.01, 34.07, 38.14, 42.2, 46.27, 50.33, 54.4,
                        58.46, 62.53, 66.59,
                    ],
                    1.2,
                    [-0.003, 2.9],
                )
                .panes([4, 4]),
                hole(
                    Kind::Glazed,
                    &[
                        3.4, 7.47, 11.53, 15.6, 19.66, 23.73, 27.79, 31.86, 35.92, 39.99, 44.05, 48.12, 52.18, 56.25,
                        60.31, 64.38, 68.44,
                    ],
                    0.45,
                    [0.0, 2.15],
                ),
                sash(
                    &[
                        1.05, 3.0, 5.12, 7.07, 9.18, 11.13, 13.25, 15.2, 17.31, 19.26, 21.38, 23.33, 25.44, 27.39,
                        29.51, 31.46, 33.57, 35.52, 37.64, 39.59, 41.7, 43.65, 45.77, 47.72, 49.83, 51.78, 53.9, 55.85,
                        57.96, 59.91, 62.03, 63.98, 66.09, 68.04,
                    ],
                    0.75,
                    [5.0, 6.9],
                )
                .panes([4, 3]),
            ],
        ),
        (
            On::Back(16.41),
            &[
                sash(
                    &[
                        1.05, 3.0, 5.12, 7.07, 9.18, 11.13, 13.25, 15.2, 17.31, 19.26, 21.38, 23.33, 25.44, 27.39,
                        29.51, 31.46, 33.57, 35.52, 37.64, 39.59, 41.7, 43.65, 45.77, 47.72, 49.83, 51.78, 53.9, 55.85,
                        57.96, 59.91, 62.03, 63.98, 66.09, 68.04,
                    ],
                    0.7,
                    [0.9, 2.8],
                )
                .panes([4, 3]),
                sash(
                    &[
                        1.05, 3.0, 5.12, 7.07, 9.18, 11.13, 13.25, 15.2, 17.31, 19.26, 21.38, 23.33, 25.44, 27.39,
                        29.51, 31.46, 33.57, 35.52, 37.64, 39.59, 41.7, 43.65, 45.77, 47.72, 49.83, 51.78, 53.9, 55.85,
                        57.96, 59.91, 62.03, 63.98, 66.09, 68.04,
                    ],
                    0.7,
                    [5.0, 6.9],
                )
                .panes([4, 3]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[
            (Mat::Concrete, &[[1.0, -2.2], [66.0, -2.2]], 2.4),
            (Mat::Asphalt, &[[1.0, -9.6], [63.0, -9.6]], 11.0),
        ],
        shrubs: &[
            ([66.6, -2.0], 0.6, 0.8, Mat::DarkLeaf),
            ([67.8, -2.0], 0.6, 0.8, Mat::DarkLeaf),
            ([66.6, -3.4], 0.6, 0.8, Mat::DarkLeaf),
            ([67.8, -3.4], 0.6, 0.8, Mat::DarkLeaf),
        ],
        trees: &[[287.0, 925.0, 2.5, 3.2]],
        lot: &[
            [295.6, 871.4],
            [286.5, 871.4],
            [286.5, 942.4],
            [359.0, 942.1],
            [359.0, 907.0],
            [295.6, 907.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "martin_luther_king_jr_blvd_805",
    storeys: &[[0.0, 3.5], [4.1, 7.45]],
    trim: C(0x2a2b2d),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 4.07, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 6.2, 2.05, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [2.05, 6.2, 4.07, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [2.05, 8.8, 4.07, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [0.0, 12.0, 4.07, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 0.0, 4.07, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [0.0, 6.2, 2.05, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [2.05, 5.4, 4.07, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [2.05, 8.8, 4.07, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 12.0, 4.07, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 5.4, 2.05, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [4.07, 0.0, 8.13, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [4.07, 6.2, 6.12, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [6.12, 6.2, 8.13, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [6.12, 8.8, 8.13, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [4.07, 12.0, 8.13, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [4.07, 0.0, 8.13, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [4.07, 6.2, 6.12, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [6.12, 5.4, 8.13, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [6.12, 8.8, 8.13, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [4.07, 12.0, 8.13, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [4.07, 5.4, 6.12, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [8.13, 0.0, 12.2, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [8.13, 6.2, 10.18, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [10.18, 6.2, 12.2, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [10.18, 8.8, 12.2, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [8.13, 12.0, 12.2, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [8.13, 0.0, 12.2, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [8.13, 6.2, 10.18, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [10.18, 5.4, 12.2, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [10.18, 8.8, 12.2, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [8.13, 12.0, 12.2, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [8.13, 5.4, 10.18, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [12.2, 0.0, 16.26, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [12.2, 6.2, 14.25, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [14.25, 6.2, 16.26, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [14.25, 8.8, 16.26, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [12.2, 12.0, 16.26, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [12.2, 0.0, 16.26, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [12.2, 6.2, 14.25, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [14.25, 5.4, 16.26, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [14.25, 8.8, 16.26, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [12.2, 12.0, 16.26, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [12.2, 5.4, 14.25, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [16.26, 0.0, 20.33, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [16.26, 6.2, 18.31, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [18.31, 6.2, 20.33, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [18.31, 8.8, 20.33, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [16.26, 12.0, 20.33, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [16.26, 0.0, 20.33, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [16.26, 6.2, 18.31, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [18.31, 5.4, 20.33, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [18.31, 8.8, 20.33, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [16.26, 12.0, 20.33, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [16.26, 5.4, 18.31, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [20.33, 0.0, 24.39, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [20.33, 6.2, 22.38, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [22.38, 6.2, 24.39, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [22.38, 8.8, 24.39, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [20.33, 12.0, 24.39, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [20.33, 0.0, 24.39, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [20.33, 6.2, 22.38, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [22.38, 5.4, 24.39, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [22.38, 8.8, 24.39, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [20.33, 12.0, 24.39, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [20.33, 5.4, 22.38, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [24.39, 0.0, 28.46, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [24.39, 6.2, 26.44, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [26.44, 6.2, 28.46, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [26.44, 8.8, 28.46, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [24.39, 12.0, 28.46, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [24.39, 0.0, 28.46, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [24.39, 6.2, 26.44, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [26.44, 5.4, 28.46, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [26.44, 8.8, 28.46, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [24.39, 12.0, 28.46, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [24.39, 5.4, 26.44, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [28.46, 0.0, 32.52, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [28.46, 6.2, 30.51, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [30.51, 6.2, 32.52, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [30.51, 8.8, 32.52, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [28.46, 12.0, 32.52, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [28.46, 0.0, 32.52, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [28.46, 6.2, 30.51, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [30.51, 5.4, 32.52, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [30.51, 8.8, 32.52, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [28.46, 12.0, 32.52, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [28.46, 5.4, 30.51, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [32.52, 0.0, 36.59, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [32.52, 6.2, 34.57, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [34.57, 6.2, 36.59, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [34.57, 8.8, 36.59, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [32.52, 12.0, 36.59, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [32.52, 0.0, 36.59, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [32.52, 6.2, 34.57, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [34.57, 5.4, 36.59, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [34.57, 8.8, 36.59, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [32.52, 12.0, 36.59, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [32.52, 5.4, 34.57, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [36.59, 0.0, 40.65, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [36.59, 6.2, 38.64, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [38.64, 6.2, 40.65, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [38.64, 8.8, 40.65, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [36.59, 12.0, 40.65, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [36.59, 0.0, 40.65, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [36.59, 6.2, 38.64, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [38.64, 5.4, 40.65, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [38.64, 8.8, 40.65, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [36.59, 12.0, 40.65, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [36.59, 5.4, 38.64, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [40.65, 0.0, 44.72, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [40.65, 6.2, 42.7, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [42.7, 6.2, 44.72, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [42.7, 8.8, 44.72, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [40.65, 12.0, 44.72, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [40.65, 0.0, 44.72, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [40.65, 6.2, 42.7, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [42.7, 5.4, 44.72, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [42.7, 8.8, 44.72, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [40.65, 12.0, 44.72, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [40.65, 5.4, 42.7, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [44.72, 0.0, 48.78, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [44.72, 6.2, 46.77, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [46.77, 6.2, 48.78, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [46.77, 8.8, 48.78, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [44.72, 12.0, 48.78, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [44.72, 0.0, 48.78, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [44.72, 6.2, 46.77, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [46.77, 5.4, 48.78, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [46.77, 8.8, 48.78, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [44.72, 12.0, 48.78, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [44.72, 5.4, 46.77, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [48.78, 0.0, 52.85, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [48.78, 6.2, 50.83, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [50.83, 6.2, 52.85, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [50.83, 8.8, 52.85, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [48.78, 12.0, 52.85, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [48.78, 0.0, 52.85, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [48.78, 6.2, 50.83, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [50.83, 5.4, 52.85, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [50.83, 8.8, 52.85, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [48.78, 12.0, 52.85, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [48.78, 5.4, 50.83, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [52.85, 0.0, 56.91, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [52.85, 6.2, 54.9, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [54.9, 6.2, 56.91, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [54.9, 8.8, 56.91, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [52.85, 12.0, 56.91, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [52.85, 0.0, 56.91, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [52.85, 6.2, 54.9, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [54.9, 5.4, 56.91, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [54.9, 8.8, 56.91, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [52.85, 12.0, 56.91, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [52.85, 5.4, 54.9, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [56.91, 0.0, 60.98, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [56.91, 6.2, 58.96, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [58.96, 6.2, 60.98, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [58.96, 8.8, 60.98, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [56.91, 12.0, 60.98, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [56.91, 0.0, 60.98, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [56.91, 6.2, 58.96, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [58.96, 5.4, 60.98, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [58.96, 8.8, 60.98, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [56.91, 12.0, 60.98, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [56.91, 5.4, 58.96, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [60.98, 0.0, 65.04, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [60.98, 6.2, 63.03, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [63.03, 6.2, 65.04, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [63.03, 8.8, 65.04, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [60.98, 12.0, 65.04, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [60.98, 0.0, 65.04, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [60.98, 6.2, 63.03, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [63.03, 5.4, 65.04, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [63.03, 8.8, 65.04, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [60.98, 12.0, 65.04, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [60.98, 5.4, 63.03, 6.2],
        }, // hall
        Section {
            level: 0,
            plan: [65.04, 0.0, 69.11, 6.2],
        }, // living
        Section {
            level: 0,
            plan: [65.04, 6.2, 67.09, 12.0],
        }, // hall
        Section {
            level: 0,
            plan: [67.09, 6.2, 69.11, 8.8],
        }, // bath
        Section {
            level: 0,
            plan: [67.09, 8.8, 69.11, 12.0],
        }, // store
        Section {
            level: 0,
            plan: [65.04, 12.0, 69.11, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [65.04, 0.0, 69.11, 5.4],
        }, // living
        Section {
            level: 1,
            plan: [65.04, 6.2, 67.09, 12.0],
        }, // hall
        Section {
            level: 1,
            plan: [67.09, 5.4, 69.11, 8.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [67.09, 8.8, 69.11, 12.0],
        }, // bath
        Section {
            level: 1,
            plan: [65.04, 12.0, 69.11, 16.41],
        }, // bed
        Section {
            level: 1,
            plan: [65.04, 5.4, 67.09, 6.2],
        }, // hall
    ],
};
