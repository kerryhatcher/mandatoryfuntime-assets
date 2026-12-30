//! 368 First St: a car park of 1960 with four open decks over First Street, a former shop under its north end, and a booth between the two drives.
//!
//! Sources are in `notes/first-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0173"],
    address: "368 First St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Concrete decks with rails of wire mesh, shop front with curtains, booth, arm, signs over the drives, doors in the south wall",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Red brick at the back",
            known: Known::Seen,
            from: "County aerial photo of 2025, from its slanted edge",
        },
        Evidence {
            what: "The heights of the decks between the street and the roof, the columns, and the ramps, which were not seen and are left out",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-128.0, 95.0), true);

pub static HOME: Home = Home {
    at: [-145.90, 81.10, 90.0],
    floor: 0.95,
    coat: Coat {
        wall: C(0xcac7bd),
        boards: None,
        base: C(0x8d8880),
        trim: C(0x8f918f),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x9a9c99),
    },
    parts: &[Part::new([0.3, 1.0, 9.5, 13.0], 3.4, 0.0, Crown::Flat(0.0))],
    skins: &[Skin(On::Front(1.0), [9.0, 9.35], [0.1, 3.2], 0.05, C(0x2f7d8c))],
    lumps: &[
        ([0.0, 0.3, 27.3, 38.4], 4.0, 4.3, C(0xa9a69c)),
        ([-0.05, -0.12, 27.35, 0.3], 3.45, 4.42, C(0xcac7bd)),
        ([0.0, 0.3, 27.3, 38.4], 7.1, 7.4, C(0xa9a69c)),
        ([-0.05, -0.12, 27.35, 0.3], 6.55, 7.52, C(0xcac7bd)),
        ([0.0, 38.1, 27.3, 38.4], 6.55, 8.3, C(0xcac7bd)),
        ([0.0, 0.3, 27.3, 38.4], 10.2, 10.5, C(0xa9a69c)),
        ([-0.05, -0.12, 27.35, 0.3], 9.65, 10.62, C(0xcac7bd)),
        ([0.0, 38.1, 27.3, 38.4], 9.65, 11.4, C(0xcac7bd)),
        ([0.0, 0.3, 27.3, 38.4], 13.3, 13.6, C(0xa9a69c)),
        ([-0.05, -0.12, 27.35, 0.3], 12.75, 13.72, C(0xcac7bd)),
        ([0.0, 38.1, 27.3, 38.4], 12.75, 14.5, C(0xcac7bd)),
        ([0.0, 0.3, 0.3, 38.4], -1.4, 14.4, C(0xcac7bd)),
        ([27.0, 0.3, 27.3, 38.4], -1.4, 14.4, C(0xcac7bd)),
        ([27.0, -0.1, 28.2, 0.8], -0.6, 15.2, C(0xcac7bd)),
        ([-0.05, -0.1, 0.6, 0.5], -0.6, 14.4, C(0xcac7bd)),
        ([9.35, 15.75, 9.85, 16.25], -1.4, 13.4, C(0xa9a69c)),
        ([9.35, 22.75, 9.85, 23.25], -1.4, 13.4, C(0xa9a69c)),
        ([9.35, 29.75, 9.85, 30.25], -1.4, 13.4, C(0xa9a69c)),
        ([9.35, 36.75, 9.85, 37.25], -1.4, 13.4, C(0xa9a69c)),
        ([17.75, 15.75, 18.25, 16.25], -1.4, 13.4, C(0xa9a69c)),
        ([17.75, 22.75, 18.25, 23.25], -1.4, 13.4, C(0xa9a69c)),
        ([17.75, 29.75, 18.25, 30.25], -1.4, 13.4, C(0xa9a69c)),
        ([17.75, 36.75, 18.25, 37.25], -1.4, 13.4, C(0xa9a69c)),
        ([0.0, 11.5, 27.3, 12.3], 13.6, 15.0, C(0xcac7bd)),
        ([0.0, 29.8, 27.3, 30.4], 13.6, 14.6, C(0xcac7bd)),
        ([10.8, 16.4, 13.6, 18.8], 13.6, 16.0, C(0xcac7bd)),
        ([13.4, -0.6, 19.0, 3.6], -0.4, 0.02, C(0xd9a53a)),
        ([13.55, -0.45, 18.85, 3.45], -0.4, 0.05, C(0xb9b6ad)),
        ([13.75, -0.35, 14.1, 0.0], 0.05, 1.15, C(0xe9e8e4)),
        ([11.0, -0.22, 13.9, -0.12], 1.75, 1.87, C(0xe9e8e4)),
        ([11.2, -0.23, 11.5, -0.11], 1.76, 1.86, C(0xb5342c)),
        ([11.9, -0.23, 12.2, -0.11], 1.76, 1.86, C(0xb5342c)),
        ([12.6, -0.23, 12.9, -0.11], 1.76, 1.86, C(0xb5342c)),
        ([13.3, -0.23, 13.6, -0.11], 1.76, 1.86, C(0xb5342c)),
        ([9.8, 0.4, 10.05, 12.0], -0.4, 0.12, C(0xd9a53a)),
        ([26.6, 0.4, 26.9, 20.0], -0.4, 0.12, C(0xd9a53a)),
    ],
    signs: &[
        Plate {
            on: On::Front(0.3),
            at: [11.9, 3.0],
            text: "EXIT",
            dot: 0.05,
            mat: Mat::Trim,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.3),
            at: [22.2, 3.0],
            text: "ENTRANCE",
            dot: 0.05,
            mat: Mat::Trim,
            board: Plank::None,
        },
        Plate {
            on: On::Front(-0.72),
            at: [16.2, 3.05],
            text: "368",
            dot: 0.05,
            mat: Mat::BlueCloth,
            board: Plank::None,
        },
    ],
    turrets: &[Turret {
        middle: [16.2, 1.2],
        r: 1.95,
        sides: 8,
        from: None,
        eaves: 3.3,
        peak: 3.3,
        windows: &[
            (0, [1.2, 2.7]),
            (1, [1.2, 2.7]),
            (2, [1.2, 2.7]),
            (6, [1.2, 2.7]),
            (7, [1.2, 2.7]),
        ],
    }],
    wedges: &[(
        &[[0.0, 38.4], [17.4, 38.4], [17.4, 45.6], [7.5, 59.4], [0.0, 59.4]],
        13.9,
        C(0x8e4a3c),
    )],
    walls: &[(
        On::Front(1.0),
        &[
            hole(Kind::Fixed([2, 1]), &[1.7, 3.6], 0.85, [0.15, 2.9]),
            hole(Kind::Glazed, &[5.1], 0.5, [0.0, 2.2]),
            hole(Kind::Fixed([4, 1]), &[7.4], 1.6, [0.15, 2.9]),
        ],
    )],
    porches: &[
        Porch {
            deck: [0.0, 0.31, 27.3, 0.6],
            y: [4.3, 6.3],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            rails: &[
                &[[0.4, 0.4], [3.25, 0.4]],
                &[[3.35, 0.4], [6.2, 0.4]],
                &[[6.3, 0.4], [9.15, 0.4]],
                &[[9.25, 0.4], [12.1, 0.4]],
                &[[12.2, 0.4], [15.05, 0.4]],
                &[[15.15, 0.4], [18.0, 0.4]],
                &[[18.1, 0.4], [20.95, 0.4]],
                &[[21.05, 0.4], [23.9, 0.4]],
                &[[24.0, 0.4], [26.85, 0.4]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 0.31, 27.3, 0.6],
            y: [7.4, 9.4],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            rails: &[
                &[[0.4, 0.4], [3.25, 0.4]],
                &[[3.35, 0.4], [6.2, 0.4]],
                &[[6.3, 0.4], [9.15, 0.4]],
                &[[9.25, 0.4], [12.1, 0.4]],
                &[[12.2, 0.4], [15.05, 0.4]],
                &[[15.15, 0.4], [18.0, 0.4]],
                &[[18.1, 0.4], [20.95, 0.4]],
                &[[21.05, 0.4], [23.9, 0.4]],
                &[[24.0, 0.4], [26.85, 0.4]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 0.31, 27.3, 0.6],
            y: [10.5, 12.5],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            rails: &[
                &[[0.4, 0.4], [3.25, 0.4]],
                &[[3.35, 0.4], [6.2, 0.4]],
                &[[6.3, 0.4], [9.15, 0.4]],
                &[[9.25, 0.4], [12.1, 0.4]],
                &[[12.2, 0.4], [15.05, 0.4]],
                &[[15.15, 0.4], [18.0, 0.4]],
                &[[18.1, 0.4], [20.95, 0.4]],
                &[[21.05, 0.4], [23.9, 0.4]],
                &[[24.0, 0.4], [26.85, 0.4]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 0.31, 27.3, 0.6],
            y: [13.6, 15.6],
            beam: 0.0,
            over: 0.0,
            roof: Crown::Bare,
            rails: &[
                &[[0.4, 0.4], [3.25, 0.4]],
                &[[3.35, 0.4], [6.2, 0.4]],
                &[[6.3, 0.4], [9.15, 0.4]],
                &[[9.25, 0.4], [12.1, 0.4]],
                &[[12.2, 0.4], [15.05, 0.4]],
                &[[15.15, 0.4], [18.0, 0.4]],
                &[[18.1, 0.4], [20.95, 0.4]],
                &[[21.05, 0.4], [23.9, 0.4]],
                &[[24.0, 0.4], [26.85, 0.4]],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[9.6, -1.0], [27.0, -1.0], [27.0, 38.3], [9.6, 38.3]])],
        lot: &[
            [-146.5, 81.0],
            [-86.2, 81.0],
            [-86.2, 90.0],
            [-100.0, 99.4],
            [-106.5, 99.4],
            [-106.5, 108.4],
            [-146.5, 108.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
