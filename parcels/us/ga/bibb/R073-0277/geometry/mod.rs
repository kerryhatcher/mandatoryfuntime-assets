//! 433 Cherry St: the Thomas Jefferson Building: five storeys of buff brick with wide windows of many panes and pale blue panels between them, a black awning, and a low white building to its west.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0277"],
    address: "433 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Buff brick, wide and narrow windows, blue panels, name over the awning, awning, white building with its red panels",
            known: Known::Seen,
            from: "Street View of November 2021, looked at only; a photo of 2016 when the awning was green",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(277.0, 124.0), Vec2::new(280.0, 90.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(300.0, 105.0));

pub static HOME: Home = Home {
    at: [290.20, 132.20, 0.0],
    floor: -2.5,
    coat: Coat {
        wall: C(0xcdbf98),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe6e0d0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 21.1, 56.7], 22.2, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 24.5, 4.4, 35.5], 26.3, 0.0, Crown::Flat(0.0)).on(22.2),
        Part::new([12.5, 51.0, 21.1, 56.6], 25.0, 0.0, Crown::Flat(0.0)).on(22.2),
        Part::new([6.8, 56.7, 21.1, 66.4], 14.9, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 56.7, 6.8, 66.4], 10.2, 0.0, Crown::Flat(0.0)),
        Part::new([-24.7, 2.2, -2.3, 14.9], 9.6, 0.0, Crown::Flat(0.0)).ink(C(0xe9e6de)),
        Part::new([-24.7, 14.9, -18.2, 26.7], 9.6, 0.0, Crown::Flat(0.0)).ink(C(0xe9e6de)),
        Part::new([-20.9, 26.7, -2.3, 66.4], 5.4, 0.0, Crown::Flat(0.0)).ink(C(0xe9e6de)),
        Part::new([-18.2, 14.9, -2.3, 26.7], 5.4, 0.0, Crown::Flat(0.0)).ink(C(0xe9e6de)),
    ],
    skins: &[
        Skin(On::Front(0.0), [3.05, 18.1], [8.65, 9.55], 0.05, C(0x9db3c4)),
        Skin(On::Front(0.0), [3.05, 18.1], [12.8, 13.7], 0.05, C(0x9db3c4)),
        Skin(On::Front(0.0), [3.05, 18.1], [16.95, 17.85], 0.05, C(0x9db3c4)),
        Skin(On::Front(0.0), [0.0, 21.1], [3.9, 5.2], 0.06, C(0xe8e3d6)),
        Skin(On::Front(2.2), [-22.95, -21.05], [5.35, 7.85], 0.03, C(0x9c3b34)),
        Skin(On::Front(2.2), [-14.55, -12.65], [5.35, 7.85], 0.03, C(0x9c3b34)),
        Skin(On::Front(2.2), [-6.55, -4.65], [5.35, 7.85], 0.03, C(0x9c3b34)),
    ],
    lumps: &[
        ([-0.03, -0.3, 21.13, 0.0], 22.35, 22.7, C(0xd8cca8)),
        ([-0.02, -0.15, 21.12, 0.0], 22.1, 22.35, C(0xd8cca8)),
        ([2.4, -0.12, 2.75, 0.0], 5.2, 21.9, C(0xcdbf98)),
        ([6.4, -0.12, 6.75, 0.0], 5.2, 21.9, C(0xcdbf98)),
        ([14.3, -0.12, 14.65, 0.0], 5.2, 21.9, C(0xcdbf98)),
        ([18.3, -0.12, 18.65, 0.0], 5.2, 21.9, C(0xcdbf98)),
    ],
    awnings: &[Awning {
        on: On::Front(0.0),
        span: [0.3, 20.8],
        top: 3.85,
        down: 1.4,
        out: 1.5,
        edge: 0.22,
        ink: C(0x1b1c1f),
    }],

    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [10.55, 4.45],
            text: "THOMAS JEFFERSON BUILDING",
            dot: 0.034,
            mat: Mat::Charcoal,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-1.42),
            at: [10.55, 2.75],
            text: "MACON UNIVERSITY",
            dot: 0.03,
            mat: Mat::Trim,
            board: Plank::None,
        },
    ],
    units: &[
        ([8.0, 20.0], 22.3),
        ([10.0, 20.0], 22.3),
        ([14.0, 30.0], 22.3),
        ([16.0, 30.0], 22.3),
        ([-10.0, 8.0], 9.7),
        ([-14.0, 8.0], 9.7),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([4, 3]), &[4.6, 16.5], 1.55, [5.6, 8.2]),
                hole(Kind::Fixed([8, 3]), &[10.55], 3.3, [5.6, 8.2]),
                sash(&[1.4, 19.7], 0.42, [5.6, 8.2]),
                hole(Kind::Fixed([4, 3]), &[4.6, 16.5], 1.55, [9.75, 12.35]),
                hole(Kind::Fixed([8, 3]), &[10.55], 3.3, [9.75, 12.35]),
                sash(&[1.4, 19.7], 0.42, [9.75, 12.35]),
                hole(Kind::Fixed([4, 3]), &[4.6, 16.5], 1.55, [13.9, 16.5]),
                hole(Kind::Fixed([8, 3]), &[10.55], 3.3, [13.9, 16.5]),
                sash(&[1.4, 19.7], 0.42, [13.9, 16.5]),
                hole(Kind::Fixed([4, 3]), &[4.6, 16.5], 1.55, [18.05, 20.65]),
                hole(Kind::Fixed([8, 3]), &[10.55], 3.3, [18.05, 20.65]),
                sash(&[1.4, 19.7], 0.42, [18.05, 20.65]),
                hole(Kind::Fixed([1, 1]), &[2.6, 5.0], 1.0, [0.4, 3.0]),
                hole(Kind::Shop, &[7.5], 0.8, [0.0, 2.4]),
                hole(Kind::Fixed([1, 1]), &[10.4, 13.0], 1.1, [0.4, 3.0]),
                hole(Kind::Shop, &[15.6], 0.8, [0.0, 2.4]),
                hole(Kind::Fixed([1, 1]), &[18.2], 1.0, [0.4, 3.0]),
            ],
        ),
        (
            On::Front(2.2),
            &[
                hole(
                    Kind::Fixed([2, 2]),
                    &[-23.0, -19.4, -15.8, -12.2, -8.6, -5.0],
                    0.85,
                    [0.7, 2.9],
                ),
                hole(Kind::Fixed([1, 1]), &[-22.0, -13.6, -5.6], 0.9, [5.4, 7.8]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                hole(Kind::Fixed([4, 3]), &[18.0, 40.0, 46.0], 1.4, [5.6, 8.2]),
                hole(Kind::Fixed([4, 3]), &[18.0, 40.0, 46.0], 1.4, [9.75, 12.35]),
                hole(Kind::Fixed([4, 3]), &[18.0, 40.0, 46.0], 1.4, [13.9, 16.5]),
                hole(Kind::Fixed([4, 3]), &[18.0, 40.0, 46.0], 1.4, [18.05, 20.65]),
            ],
        ),
        (
            On::Right(21.1),
            &[
                hole(Kind::Fixed([4, 3]), &[8.0, 16.0, 24.0, 32.0, 40.0], 1.4, [9.75, 12.35]),
                hole(Kind::Fixed([4, 3]), &[8.0, 16.0, 24.0, 32.0, 40.0], 1.4, [13.9, 16.5]),
                hole(Kind::Fixed([4, 3]), &[8.0, 16.0, 24.0, 32.0, 40.0], 1.4, [18.05, 20.65]),
            ],
        ),
    ],
    yard: Yard {
        lot: &[
            [289.0, 65.2],
            [268.0, 65.0],
            [268.0, 86.5],
            [265.0, 86.6],
            [265.0, 130.5],
            [311.8, 132.5],
            [312.0, 65.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
