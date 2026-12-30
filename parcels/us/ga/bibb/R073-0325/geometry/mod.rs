//! 442 Cherry St: a sage green front of the 19th century with panels of maroon, three pairs of round-headed windows and round ornaments under its top, with three small shops.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0325"],
    address: "442 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, panels, windows, ornaments, sign boards, maroon dome awning, white shop front with its red awning",
            known: Known::Seen,
            from: "Street View of November 2021, looked at only; Planning and zoning packet of Macon-Bibb County of April and May 2024",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(303.5, 197.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(298.0, 196.0));

pub static HOME: Home = Home {
    at: [305.30, 166.00, 180.0],
    floor: -2.3,
    coat: Coat {
        wall: C(0x5f8578),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe9e3d2),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 14.8, 12.0], 11.2, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 12.0, 14.8, 24.0], 9.6, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 24.0, 14.8, 64.0], 8.45, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.25, 14.55], [3.0, 3.2], 0.1, C(0xe8dfc9)),
        Skin(On::Front(0.0), [0.7, 4.5], [3.55, 4.95], 0.05, C(0x6e2f38)),
        Skin(On::Front(0.0), [5.5, 9.3], [3.55, 4.95], 0.05, C(0x6e2f38)),
        Skin(On::Front(0.0), [10.3, 14.1], [3.55, 4.95], 0.05, C(0x6e2f38)),
        Skin(On::Front(0.0), [0.95, 4.25], [3.8, 4.7], 0.07, C(0x5f8578)),
        Skin(On::Front(0.0), [5.75, 9.05], [3.8, 4.7], 0.07, C(0x5f8578)),
        Skin(On::Front(0.0), [10.55, 13.85], [3.8, 4.7], 0.07, C(0x5f8578)),
        Skin(On::Front(0.0), [0.25, 4.9], [2.55, 3.0], 0.06, C(0xe3d9bd)),
        Skin(On::Front(0.0), [10.1, 14.55], [-0.3, 3.0], 0.04, C(0xecebe6)),
    ],
    lumps: &[
        ([-0.03, -0.22, 14.83, 0.0], 11.95, 12.3, C(0xe8dfc9)),
        ([-0.02, -0.11, 14.82, 0.25], 11.2, 11.95, C(0x5f8578)),
        ([-0.02, -0.12, 14.82, 0.0], 5.2, 5.4, C(0xe8dfc9)),
        ([-0.02, -0.12, 14.82, 0.0], 10.2, 10.35, C(0xe8dfc9)),
        ([0.1, -0.13, 0.3, 0.0], 3.2, 11.95, C(0x6e2f38)),
        ([4.9, -0.13, 5.1, 0.0], 3.2, 11.95, C(0x6e2f38)),
        ([9.7, -0.13, 9.9, 0.0], 3.2, 11.95, C(0x6e2f38)),
        ([14.5, -0.13, 14.7, 0.0], 3.2, 11.95, C(0x6e2f38)),
        ([2.1, -0.1, 3.1, 0.0], 10.55, 11.55, C(0xe8dfc9)),
        ([6.9, -0.1, 7.9, 0.0], 10.55, 11.55, C(0xe8dfc9)),
        ([11.7, -0.1, 12.7, 0.0], 10.55, 11.55, C(0xe8dfc9)),
        ([2.3, -0.13, 2.9, -0.1], 10.75, 11.35, C(0x6e2f38)),
        ([7.1, -0.13, 7.7, -0.1], 10.75, 11.35, C(0x6e2f38)),
        ([11.9, -0.13, 12.5, -0.1], 10.75, 11.35, C(0x6e2f38)),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [5.2, 9.7],
            top: 3.1,
            down: 1.0,
            out: 1.3,
            edge: 0.22,
            ink: C(0x7a1f35),
        },
        Awning {
            on: On::Front(0.0),
            span: [10.2, 14.6],
            top: 3.15,
            down: 1.0,
            out: 1.1,
            edge: 0.22,
            ink: C(0xb4262b),
        },
    ],
    units: &[([4.0, 30.0], 8.5), ([6.0, 30.0], 8.5), ([8.0, 42.0], 8.5)],
    walls: &[(
        On::Front(0.0),
        &[
            hole(Kind::Arched(2), &[1.98, 3.22], 0.52, [6.1, 8.3]),
            hole(Kind::Arched(2), &[6.78, 8.02], 0.52, [6.1, 8.3]),
            hole(Kind::Arched(2), &[11.58, 12.82], 0.52, [6.1, 8.3]),
            hole(Kind::Fixed([1, 1]), &[1.2, 3.62], 0.8, [0.5, 2.5]),
            hole(Kind::Door, &[2.42], 0.32, [0.0, 2.15]),
            hole(Kind::Fixed([1, 1]), &[5.6, 9.2], 0.55, [0.7, 2.3]),
            hole(Kind::Shop, &[7.4], 0.75, [0.0, 2.25]),
            hole(Kind::Fixed([1, 2]), &[10.9, 12.2], 0.58, [0.35, 2.6]),
            hole(Kind::Shop, &[13.6], 0.55, [0.0, 2.2]),
        ],
    )],
    yard: Yard {
        lot: &[[290.6, 166.4], [306.1, 166.4], [306.1, 229.9], [290.6, 229.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
