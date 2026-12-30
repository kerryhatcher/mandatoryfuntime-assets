//! 609 Cherry St: a corner building of 1900 in orange-red brick, three storeys high, with round-headed windows at the top, a cream shop front with columns, and a wooden door in its middle.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0229"],
    address: "609 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, windows, cornice, cream front with its columns, door, brown striped awnings, potted trees",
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

crate::home_detail!(Vec2::new(-7.0, 125.0));

pub static HOME: Home = Home {
    at: [-17.80, 130.30, 0.0],
    floor: 0.95,
    coat: Coat {
        wall: C(0xb0583e),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe9dfc6),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x5b3524),
    },
    parts: &[Part::new([0.0, 0.0, 21.4, 9.9], 13.0, 0.0, Crown::Flat(0.0))],
    skins: &[
        Skin(On::Front(0.0), [0.0, 21.4], [-0.3, 0.55], 0.05, C(0x4a4a48)),
        Skin(On::Front(0.0), [0.0, 21.4], [3.7, 4.5], 0.12, C(0xe6dcc0)),
        Skin(On::Right(21.4), [0.0, 9.9], [3.7, 4.5], 0.12, C(0xe6dcc0)),
    ],
    lumps: &[
        ([-0.03, -0.45, 21.43, 0.0], 13.2, 13.7, C(0xc78f6c)),
        ([-0.02, -0.23, 21.42, 0.0], 12.95, 13.2, C(0xc78f6c)),
        ([21.4, 0.0, 21.85, 9.9], 13.2, 13.7, C(0xc78f6c)),
        ([0.23, -0.24, 0.57, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([3.13, -0.24, 3.47, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([5.33, -0.24, 5.67, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([7.63, -0.24, 7.97, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([9.43, -0.24, 9.77, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([11.63, -0.24, 11.97, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([12.43, -0.24, 12.77, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([15.03, -0.24, 15.37, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([17.63, -0.24, 17.97, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([20.83, -0.24, 21.17, 0.0], -0.1, 3.7, C(0xe6dcc0)),
        ([-0.02, -0.12, 21.42, 0.0], 8.3, 8.5, C(0xc78f6c)),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [0.7, 7.6],
            top: 3.65,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x5e4a35),
        },
        Awning {
            on: On::Front(0.0),
            span: [12.8, 20.8],
            top: 3.65,
            down: 0.9,
            out: 1.1,
            edge: 0.22,
            ink: C(0x5e4a35),
        },
    ],
    units: &[([4.0, 6.0], 13.1), ([9.0, 6.0], 13.1), ([14.0, 6.0], 13.1)],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Arched(2), &[3.0, 7.2, 10.7, 14.2, 18.4], 0.55, [9.3, 11.0]),
                sash(&[3.0, 7.2, 14.2, 18.4], 0.6, [5.2, 7.4]).panes([1, 1]),
                sash(&[10.7], 0.8, [5.2, 7.4]).panes([2, 1]),
                hole(Kind::Fixed([1, 1]), &[2.2, 4.4, 6.6], 0.85, [0.6, 3.0]),
                hole(Kind::Entrance, &[10.7], 0.5, [0.0, 2.4]),
                hole(Kind::Fixed([1, 1]), &[13.6, 19.2], 0.85, [0.6, 3.0]),
                hole(Kind::Shop, &[16.4], 0.8, [0.0, 2.35]),
            ],
        ),
        (
            On::Right(21.4),
            &[
                hole(Kind::Arched(2), &[2.4, 5.4, 8.0], 0.5, [9.3, 11.0]),
                sash(&[2.4, 5.4, 8.0], 0.55, [5.2, 7.4]).panes([1, 1]),
                hole(Kind::Fixed([2, 1]), &[2.6, 6.6], 1.3, [0.6, 3.0]),
            ],
        ),
    ],
    yard: Yard {
        lot: &[[-17.0, 120.4], [4.9, 120.4], [4.9, 130.3], [-17.0, 130.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
