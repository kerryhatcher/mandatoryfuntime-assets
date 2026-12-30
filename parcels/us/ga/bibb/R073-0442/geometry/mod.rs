//! 530 Cherry St: a narrow shop of two storeys in red brick, with one great round-headed window over a black sign band, and a long low part behind.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0442"],
    address: "530 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, great arched window, black band, cream piers, shop windows",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Cornice with its brackets",
            known: Known::Seen,
            from: "Drawing of the street in a county packet of May 2024",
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

crate::home_detail!(Vec2::new(125.0, 190.0));

pub static HOME: Home = Home {
    at: [129.10, 165.40, 180.0],
    floor: -1.35,
    coat: Coat {
        wall: C(0x9a4636),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe9e2cf),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 7.8, 20.0], 11.4, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 20.0, 7.8, 37.5], 10.4, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 37.5, 7.8, 45.5], 8.9, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 45.5, 7.8, 64.5], 5.0, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[Skin(On::Front(0.0), [0.45, 7.35], [3.1, 3.95], 0.08, C(0x1b1c1f))],
    lumps: &[
        ([-0.03, -0.4, 7.83, 0.0], 11.5, 11.9, C(0xc9bfa6)),
        ([-0.02, -0.2, 7.82, 0.0], 11.25, 11.5, C(0xc9bfa6)),
        ([0.0, -0.16, 0.45, 0.0], -0.3, 4.0, C(0xe8dfc9)),
        ([7.35, -0.16, 7.8, 0.0], -0.3, 4.0, C(0xe8dfc9)),
        ([-0.02, -0.2, 7.82, 0.0], 4.0, 4.25, C(0xe8dfc9)),
        ([0.3, -0.3, 0.52, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([1.02, -0.3, 1.24, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([1.74, -0.3, 1.96, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([2.46, -0.3, 2.68, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([3.18, -0.3, 3.4, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([3.9, -0.3, 4.12, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([4.62, -0.3, 4.84, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([5.34, -0.3, 5.56, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([6.06, -0.3, 6.28, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([6.78, -0.3, 7.0, 0.0], 11.0, 11.4, C(0xc9bfa6)),
        ([7.5, -0.3, 7.72, 0.0], 11.0, 11.4, C(0xc9bfa6)),
    ],
    units: &[([3.0, 28.0], 10.5), ([5.0, 28.0], 10.5)],
    walls: &[(
        On::Front(0.0),
        &[
            hole(Kind::Arched(6), &[3.9], 2.45, [5.0, 6.4]),
            hole(Kind::Fixed([1, 1]), &[1.55, 2.75], 0.55, [0.35, 2.9]),
            hole(Kind::Shop, &[3.95], 0.6, [0.0, 2.3]),
            hole(Kind::Fixed([1, 1]), &[5.15, 6.35], 0.55, [0.35, 2.9]),
        ],
    )],
    yard: Yard {
        lot: &[[121.6, 166.0], [129.8, 166.0], [129.8, 229.8], [121.6, 229.8]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
