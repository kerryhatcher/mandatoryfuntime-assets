//! 735 Cherry St: a camera shop with a white boarded upper storey, a steep brown roof with three dormers, brick piers, and green awnings over its windows.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0194"],
    address: "735 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White boards, dormers, brown roof, brick below, green awnings, name of the shop",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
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

crate::home_detail!(Vec2::new(-221.0, 128.0));

pub static HOME: Home = Home {
    at: [-227.20, 133.60, 0.0],
    floor: 2.85,
    coat: Coat {
        wall: C(0xe9e7e0),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf0eee8),
        shutter: C(0x2a302e),
        roof: C(0x5b4a3c),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 12.0, 8.0], 7.0, 0.0, Crown::Wide(9.3)),
        Part::new([0.0, 8.0, 12.0, 56.6], 4.15, 0.0, Crown::Flat(0.0)),
        Part::new([1.55, -0.05, 3.05, 3.2], 8.1, 0.0, Crown::Deep(8.8)).on(6.6),
        Part::new([5.25, -0.05, 6.75, 3.2], 8.1, 0.0, Crown::Deep(8.8)).on(6.6),
        Part::new([8.95, -0.05, 10.45, 3.2], 8.1, 0.0, Crown::Deep(8.8)).on(6.6),
    ],
    skins: &[Skin(On::Front(0.0), [0.0, 12.0], [-0.3, 3.2], 0.05, C(0x8a4535))],
    lumps: &[
        ([-0.35, -0.12, 0.1, 8.0], -0.3, 7.0, C(0x8a4535)),
        ([11.9, -0.12, 12.35, 8.0], -0.3, 7.0, C(0x8a4535)),
        ([0.2, -0.02, 0.23, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([0.6, -0.02, 0.63, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([1.0, -0.02, 1.03, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([1.4, -0.02, 1.43, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([1.8, -0.02, 1.83, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([2.2, -0.02, 2.23, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([2.6, -0.02, 2.63, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([3.0, -0.02, 3.03, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([3.4, -0.02, 3.43, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([3.8, -0.02, 3.83, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([4.2, -0.02, 4.23, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([4.6, -0.02, 4.63, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([5.0, -0.02, 5.03, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([5.4, -0.02, 5.43, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([5.8, -0.02, 5.83, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([6.2, -0.02, 6.23, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([6.6, -0.02, 6.63, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([7.0, -0.02, 7.03, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([7.4, -0.02, 7.43, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([7.8, -0.02, 7.83, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([8.2, -0.02, 8.23, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([8.6, -0.02, 8.63, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([9.0, -0.02, 9.03, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([9.4, -0.02, 9.43, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([9.8, -0.02, 9.83, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([10.2, -0.02, 10.23, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([10.6, -0.02, 10.63, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([11.0, -0.02, 11.03, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([11.4, -0.02, 11.43, 0.0], 3.2, 6.9, C(0xc9c7c0)),
        ([11.8, -0.02, 11.83, 0.0], 3.2, 6.9, C(0xc9c7c0)),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [0.7, 4.4],
            top: 3.3,
            down: 0.7,
            out: 0.9,
            edge: 0.22,
            ink: C(0x1f5a40),
        },
        Awning {
            on: On::Front(0.0),
            span: [4.8, 7.2],
            top: 3.5,
            down: 0.9,
            out: 1.0,
            edge: 0.22,
            ink: C(0x1f5a40),
        },
        Awning {
            on: On::Front(0.0),
            span: [7.6, 11.3],
            top: 3.3,
            down: 0.7,
            out: 0.9,
            edge: 0.22,
            ink: C(0x1f5a40),
        },
    ],

    signs: &[Plate {
        on: On::Front(0.0),
        at: [6.0, 3.95],
        text: "SNAPDRAGON SHUTTER SHOP",
        dot: 0.022,
        mat: Mat::Trim,
        board: Plank::Flat(1.15, 0.24, C(0x1f5a40)),
    }],
    units: &[([3.0, 30.0], 4.25), ([3.0, 36.0], 4.25)],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([4, 2]), &[2.5], 1.6, [0.6, 2.4]),
                hole(Kind::Glazed, &[6.0], 0.5, [0.0, 2.15]),
                hole(Kind::Fixed([4, 2]), &[9.5], 1.6, [0.6, 2.4]),
            ],
        ),
        (
            On::Front(-0.05),
            &[sash(&[2.3, 6.0, 9.7], 0.45, [6.85, 7.95]).panes([2, 2])],
        ),
    ],
    stacks: &[Stack {
        at: [0.5, 4.0],
        half: [0.4, 0.35],
        top: 10.2,
        ink: C(0x8a4535),
    }],
    yard: Yard {
        lot: &[[-227.6, 67.2], [-214.6, 67.2], [-214.6, 134.0], [-227.6, 134.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
