//! 580 Cherry St: a front of buff brick with two storeys, brown heads over its windows, round openings under a brick cornice, and teal shop fronts: part of the Lamar Lofts.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0446"],
    address: "580 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Buff brick, brown window heads, round openings, cornice, teal shop fronts, picnic tables on the pavement",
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

crate::home_detail!(Vec2::new(64.0, 176.0));

pub static HOME: Home = Home {
    at: [71.60, 165.90, 180.0],
    floor: -0.35,
    coat: Coat {
        wall: C(0xd0a765),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe6dcc3),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x1c4f52),
    },
    parts: &[
        Part::new([0.0, 0.0, 14.9, 21.7], 9.9, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 21.7, 14.9, 31.0], 4.8, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.3, 14.6], [-0.3, 3.0], 0.05, C(0x1f6f73)),
        Skin(On::Front(0.0), [0.3, 14.6], [3.0, 3.75], 0.09, C(0x1f6f73)),
    ],
    lumps: &[
        ([-0.03, -0.35, 14.93, 0.0], 10.1, 10.45, C(0x7a5a3c)),
        ([-0.02, -0.17, 14.92, 0.0], 9.85, 10.1, C(0x7a5a3c)),
        ([0.95, -0.1, 2.45, 0.0], 7.15, 7.45, C(0x7a4a34)),
        ([3.25, -0.1, 4.75, 0.0], 7.15, 7.45, C(0x7a4a34)),
        ([5.55, -0.1, 7.05, 0.0], 7.15, 7.45, C(0x7a4a34)),
        ([7.85, -0.1, 9.35, 0.0], 7.15, 7.45, C(0x7a4a34)),
        ([10.15, -0.1, 11.65, 0.0], 7.15, 7.45, C(0x7a4a34)),
        ([12.45, -0.1, 13.95, 0.0], 7.15, 7.45, C(0x7a4a34)),
        ([1.4, -0.03, 2.0, 0.0], 8.2, 8.8, C(0x5b4632)),
        ([3.7, -0.03, 4.3, 0.0], 8.2, 8.8, C(0x5b4632)),
        ([6.0, -0.03, 6.6, 0.0], 8.2, 8.8, C(0x5b4632)),
        ([8.3, -0.03, 8.9, 0.0], 8.2, 8.8, C(0x5b4632)),
        ([10.6, -0.03, 11.2, 0.0], 8.2, 8.8, C(0x5b4632)),
        ([12.9, -0.03, 13.5, 0.0], 8.2, 8.8, C(0x5b4632)),
        ([0.2, -0.28, 0.45, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([0.93, -0.28, 1.18, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([1.66, -0.28, 1.91, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([2.39, -0.28, 2.64, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([3.12, -0.28, 3.37, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([3.85, -0.28, 4.1, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([4.58, -0.28, 4.83, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([5.31, -0.28, 5.56, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([6.04, -0.28, 6.29, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([6.77, -0.28, 7.02, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([7.5, -0.28, 7.75, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([8.23, -0.28, 8.48, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([8.96, -0.28, 9.21, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([9.69, -0.28, 9.94, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([10.42, -0.28, 10.67, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([11.15, -0.28, 11.4, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([11.88, -0.28, 12.13, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([12.61, -0.28, 12.86, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([13.34, -0.28, 13.59, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([14.07, -0.28, 14.32, 0.0], 9.4, 9.75, C(0xd0a765)),
        ([2.0, -1.9, 3.8, -1.2], 0.68, 0.74, C(0x2f2f30)),
        ([7.4, -1.9, 9.2, -1.2], 0.68, 0.74, C(0x2f2f30)),
        ([10.4, -1.9, 12.2, -1.2], 0.68, 0.74, C(0x2f2f30)),
        ([2.2, -1.6, 3.6, -1.5], -0.3, 0.68, C(0x2f2f30)),
        ([7.6, -1.6, 9.0, -1.5], -0.3, 0.68, C(0x2f2f30)),
        ([10.6, -1.6, 12.0, -1.5], -0.3, 0.68, C(0x2f2f30)),
    ],
    units: &[([7.0, 8.0], 10.0), ([4.5, 22.5], 4.9), ([9.0, 24.0], 4.9)],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[1.7, 4.0, 6.3, 8.6, 10.9, 13.2], 0.55, [4.9, 7.1]).panes([1, 1]),
            hole(Kind::Fixed([1, 1]), &[1.9, 4.0], 0.9, [0.6, 2.6]),
            hole(Kind::Shop, &[6.1], 0.75, [0.0, 2.3]),
            hole(Kind::Fixed([1, 1]), &[8.9, 11.0], 0.9, [0.6, 2.6]),
            hole(Kind::Shop, &[13.0], 0.75, [0.0, 2.3]),
        ],
    )],
    yard: Yard {
        lot: &[[57.2, 165.9], [71.8, 165.9], [71.8, 197.4], [57.2, 197.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
