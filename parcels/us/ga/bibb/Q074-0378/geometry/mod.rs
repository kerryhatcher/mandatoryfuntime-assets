//! 606 Cherry St: a bank at the corner of Second Street, six rows of windows high, in red brick on a limestone base, with a taller office part behind it on Second Street and a large parking deck to the west.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0378"],
    address: "606 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, limestone base and door frame, paired windows, tower at the corner, purple awnings",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Fins along the edge of the deck",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The deck is closed here, with bands for its levels; the windows on Second Street are placed evenly",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(-40.0, 200.0),
        Vec2::new(-10.0, 205.0),
        Vec2::new(0.0, 222.0),
        Vec2::new(-2.0, 245.0),
        Vec2::new(-15.0, 228.0),
    ],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-10.0, 240.0));

pub static HOME: Home = Home {
    at: [3.70, 165.80, 180.0],
    floor: 0.75,
    coat: Coat {
        wall: C(0x9c5646),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe3dac4),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 24.1, 29.8], 19.3, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 29.8, 24.1, 48.6], 24.3, 0.0, Crown::Flat(0.0)),
        Part::new([12.6, 48.6, 22.8, 58.4], 24.3, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 48.6, 12.6, 58.4], 19.3, 0.0, Crown::Flat(0.0)),
        Part::new([22.8, 48.6, 24.1, 58.4], 19.3, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 58.4, 24.1, 69.0], 19.4, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 69.0, 10.7, 85.6], 19.3, 0.0, Crown::Flat(0.0)),
        Part::new([10.7, 69.0, 20.8, 85.6], 24.3, 0.0, Crown::Flat(0.0)),
        Part::new([20.8, 69.0, 24.1, 80.0], 17.0, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 1.0, 3.4, 5.0], 23.2, 0.0, Crown::Flat(0.0)).on(19.3),
        Part::new([24.1, 0.6, 62.3, 85.0], 15.1, 0.0, Crown::Flat(0.0)).ink(C(0x3c3b39)),
        Part::new([51.6, 13.5, 56.0, 19.0], 23.8, 0.0, Crown::Flat(0.0))
            .on(15.1)
            .ink(C(0xb9b3a5)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 24.1], [-0.3, 4.8], 0.07, C(0xd9ceb4)),
        Skin(On::Left(0.0), [0.0, 85.6], [-0.3, 4.8], 0.07, C(0xd9ceb4)),
        Skin(On::Front(0.0), [16.4, 24.1], [4.8, 9.0], 0.07, C(0xd9ceb4)),
        Skin(On::Front(0.0), [0.0, 24.1], [18.7, 19.0], 0.08, C(0xd9ceb4)),
        Skin(On::Left(0.0), [0.0, 85.6], [18.7, 19.0], 0.08, C(0xd9ceb4)),
        Skin(On::Front(0.6), [25.0, 62.0], [2.9, 4.0], 0.14, C(0xcfcabd)),
        Skin(On::Front(0.6), [25.0, 62.0], [6.2, 7.3], 0.14, C(0xcfcabd)),
        Skin(On::Front(0.6), [25.0, 62.0], [9.5, 10.6], 0.14, C(0xcfcabd)),
        Skin(On::Front(0.6), [25.0, 62.0], [12.8, 13.9], 0.14, C(0xcfcabd)),
        Skin(On::Front(0.6), [25.0, 62.0], [15.1, 16.2], 0.14, C(0xcfcabd)),
        Skin(On::Right(62.3), [0.6, 85.0], [2.9, 4.0], 0.14, C(0xcfcabd)),
        Skin(On::Right(62.3), [0.6, 85.0], [6.2, 7.3], 0.14, C(0xcfcabd)),
        Skin(On::Right(62.3), [0.6, 85.0], [9.5, 10.6], 0.14, C(0xcfcabd)),
        Skin(On::Right(62.3), [0.6, 85.0], [12.8, 13.9], 0.14, C(0xcfcabd)),
        Skin(On::Right(62.3), [0.6, 85.0], [15.1, 16.2], 0.14, C(0xcfcabd)),
        Skin(On::Back(85.0), [24.0, 62.0], [2.9, 4.0], 0.14, C(0xcfcabd)),
        Skin(On::Back(85.0), [24.0, 62.0], [6.2, 7.3], 0.14, C(0xcfcabd)),
        Skin(On::Back(85.0), [24.0, 62.0], [9.5, 10.6], 0.14, C(0xcfcabd)),
        Skin(On::Back(85.0), [24.0, 62.0], [12.8, 13.9], 0.14, C(0xcfcabd)),
        Skin(On::Back(85.0), [24.0, 62.0], [15.1, 16.2], 0.14, C(0xcfcabd)),
    ],
    lumps: &[
        ([11.4, -0.4, 12.4, 0.0], -0.4, 7.4, C(0xd9ceb4)),
        ([15.0, -0.4, 16.0, 0.0], -0.4, 7.4, C(0xd9ceb4)),
        ([11.3, -0.5, 16.1, 0.0], 7.4, 8.3, C(0xd9ceb4)),
        ([12.4, -0.12, 15.0, 0.0], 3.3, 4.4, C(0xf3f1ea)),
        ([25.5, 0.38, 25.75, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([27.52, 0.38, 27.77, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([29.54, 0.38, 29.79, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([31.56, 0.38, 31.81, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([33.58, 0.38, 33.83, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([35.6, 0.38, 35.85, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([37.62, 0.38, 37.87, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([39.64, 0.38, 39.89, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([41.66, 0.38, 41.91, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([43.68, 0.38, 43.93, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([45.7, 0.38, 45.95, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([47.72, 0.38, 47.97, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([49.74, 0.38, 49.99, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([51.76, 0.38, 52.01, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([53.78, 0.38, 54.03, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([55.8, 0.38, 56.05, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([57.82, 0.38, 58.07, 0.6], 2.9, 16.4, C(0xcfcabd)),
        ([59.84, 0.38, 60.09, 0.6], 2.9, 16.4, C(0xcfcabd)),
    ],
    awnings: &[
        Awning {
            on: On::Left(0.0),
            span: [3.5, 6.5],
            top: 3.9,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x54307e),
        },
        Awning {
            on: On::Left(0.0),
            span: [10.7, 13.7],
            top: 3.9,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x54307e),
        },
        Awning {
            on: On::Left(0.0),
            span: [17.9, 20.9],
            top: 3.9,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x54307e),
        },
        Awning {
            on: On::Left(0.0),
            span: [25.1, 28.1],
            top: 3.9,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x54307e),
        },
        Awning {
            on: On::Left(0.0),
            span: [32.3, 35.3],
            top: 3.9,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x54307e),
        },
    ],
    units: &[
        ([9.0, 55.0], 24.4),
        ([20.0, 62.0], 19.5),
        ([13.0, 10.0], 19.4),
        ([15.0, 10.0], 19.4),
        ([13.0, 13.0], 19.4),
        ([15.0, 13.0], 19.4),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[1.8, 3.0, 5.0, 6.2, 8.2, 9.4, 18.0, 19.2, 21.2, 22.4], 0.5, [6.3, 8.1]).panes([1, 1]),
                sash(
                    &[1.8, 3.0, 5.0, 6.2, 8.2, 9.4, 18.0, 19.2, 21.2, 22.4],
                    0.5,
                    [9.9, 11.7],
                )
                .panes([1, 1]),
                sash(
                    &[1.8, 3.0, 5.0, 6.2, 8.2, 9.4, 18.0, 19.2, 21.2, 22.4],
                    0.5,
                    [13.4, 15.2],
                )
                .panes([1, 1]),
                sash(
                    &[1.8, 3.0, 5.0, 6.2, 8.2, 9.4, 18.0, 19.2, 21.2, 22.4],
                    0.5,
                    [16.6, 18.2],
                )
                .panes([1, 1]),
                sash(&[11.6, 12.8, 14.6, 15.8], 0.5, [9.9, 11.7]).panes([1, 1]),
                sash(&[11.6, 12.8, 14.6, 15.8], 0.5, [13.4, 15.2]).panes([1, 1]),
                sash(&[11.6, 12.8, 14.6, 15.8], 0.5, [16.6, 18.2]).panes([1, 1]),
                hole(Kind::Entrance, &[13.7], 0.95, [0.0, 2.6]).head(Head::Cornice),
                hole(Kind::Fixed([2, 1]), &[13.7], 1.1, [4.9, 6.7]),
                hole(Kind::Fixed([2, 2]), &[3.0, 7.0], 1.0, [0.9, 3.6]),
                hole(Kind::Fixed([2, 2]), &[17.6, 22.4], 0.9, [0.9, 3.6]),
                hole(Kind::Glazed, &[20.0], 0.6, [0.0, 2.4]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(
                    &[
                        3.4, 4.6, 7.0, 8.2, 10.6, 11.8, 14.2, 15.4, 17.8, 19.0, 21.4, 22.6, 25.0, 26.2, 28.6, 29.8,
                        32.2, 33.4, 35.8, 37.0, 39.4, 40.6, 43.0, 44.2, 46.6, 47.8, 50.2, 51.4, 53.8, 55.0, 57.4, 58.6,
                        61.0, 62.2, 64.6, 65.8, 68.2, 69.4, 71.8, 73.0, 75.4, 76.6, 79.0, 80.2,
                    ],
                    0.5,
                    [6.3, 8.1],
                )
                .panes([1, 1]),
                sash(
                    &[
                        3.4, 4.6, 7.0, 8.2, 10.6, 11.8, 14.2, 15.4, 17.8, 19.0, 21.4, 22.6, 25.0, 26.2, 28.6, 29.8,
                        32.2, 33.4, 35.8, 37.0, 39.4, 40.6, 43.0, 44.2, 46.6, 47.8, 50.2, 51.4, 53.8, 55.0, 57.4, 58.6,
                        61.0, 62.2, 64.6, 65.8, 68.2, 69.4, 71.8, 73.0, 75.4, 76.6, 79.0, 80.2,
                    ],
                    0.5,
                    [9.9, 11.7],
                )
                .panes([1, 1]),
                sash(
                    &[
                        3.4, 4.6, 7.0, 8.2, 10.6, 11.8, 14.2, 15.4, 17.8, 19.0, 21.4, 22.6, 25.0, 26.2, 28.6, 29.8,
                        32.2, 33.4, 35.8, 37.0, 39.4, 40.6, 43.0, 44.2, 46.6, 47.8, 50.2, 51.4, 53.8, 55.0, 57.4, 58.6,
                        61.0, 62.2, 64.6, 65.8, 68.2, 69.4, 71.8, 73.0, 75.4, 76.6, 79.0, 80.2,
                    ],
                    0.5,
                    [13.4, 15.2],
                )
                .panes([1, 1]),
                sash(
                    &[
                        3.4, 4.6, 7.0, 8.2, 10.6, 11.8, 14.2, 15.4, 17.8, 19.0, 21.4, 22.6, 25.0, 26.2, 28.6, 29.8,
                        32.2, 33.4, 35.8, 37.0, 39.4, 40.6, 43.0, 44.2, 46.6, 47.8, 50.2, 51.4, 53.8, 55.0, 57.4, 58.6,
                        61.0, 62.2, 64.6, 65.8, 68.2, 69.4, 71.8, 73.0, 75.4, 76.6, 79.0, 80.2,
                    ],
                    0.5,
                    [16.6, 18.2],
                )
                .panes([1, 1]),
                hole(
                    Kind::Fixed([2, 1]),
                    &[5.0, 12.2, 19.4, 26.6, 33.8, 41.0, 48.2, 55.4, 62.6, 69.8, 77.0],
                    1.2,
                    [0.9, 3.4],
                ),
                sash(
                    &[31.4, 32.6, 35.0, 36.2, 38.6, 39.8, 42.2, 43.4, 45.8, 47.0],
                    0.5,
                    [20.6, 22.4],
                )
                .panes([1, 1]),
            ],
        ),
        (On::Front(0.6), &[hole(Kind::Garage, &[34.0], 2.8, [0.0, 2.7])]),
    ],
    yard: Yard {
        lot: &[
            [4.0, 166.8],
            [-60.2, 166.7],
            [-59.6, 203.5],
            [-58.8, 251.0],
            [4.3, 251.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
