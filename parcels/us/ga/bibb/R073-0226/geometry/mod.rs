//! 627 Cherry St: a narrow brick shop of three storeys with white windows and a dark green awning over its shop front.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0226"],
    address: "627 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark green awning, shop front with a grid of dark frames, red brick and white windows, partly behind a tree",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The rows of windows behind the tree, and the cornice",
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

crate::home_detail!(Vec2::new(-34.0, 120.0));

pub static HOME: Home = Home {
    at: [-37.10, 130.00, 0.0],
    floor: 1.35,
    coat: Coat {
        wall: C(0x8e4a3c),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf0ece0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 6.1, 20.0], 13.7, 0.0, Crown::Flat(0.0))],
    skins: &[Skin(On::Front(0.0), [0.0, 6.1], [-0.3, 3.0], 0.04, C(0xcfcabd))],
    lumps: &[
        ([-0.03, -0.3, 6.13, 0.0], 13.45, 13.8, C(0xcfcabd)),
        ([-0.02, -0.15, 6.12, 0.0], 13.2, 13.45, C(0xcfcabd)),
        ([0.45, -0.09, 1.75, 0.0], 7.6, 7.8, C(0xcfcabd)),
        ([0.45, -0.09, 1.75, 0.0], 11.2, 11.4, C(0xcfcabd)),
        ([2.4, -0.09, 3.7, 0.0], 7.6, 7.8, C(0xcfcabd)),
        ([2.4, -0.09, 3.7, 0.0], 11.2, 11.4, C(0xcfcabd)),
        ([4.35, -0.09, 5.65, 0.0], 7.6, 7.8, C(0xcfcabd)),
        ([4.35, -0.09, 5.65, 0.0], 11.2, 11.4, C(0xcfcabd)),
    ],
    awnings: &[Awning {
        on: On::Front(0.0),
        span: [0.1, 6.0],
        top: 3.9,
        down: 1.2,
        out: 1.2,
        edge: 0.22,
        ink: C(0x1f4a45),
    }],
    units: &[([3.0, 8.0], 13.75)],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[1.1, 3.05, 5.0], 0.52, [5.2, 7.6]).panes([1, 2]),
            sash(&[1.1, 3.05, 5.0], 0.52, [9.0, 11.2]).panes([1, 2]),
            hole(Kind::Fixed([2, 1]), &[1.3, 4.6], 1.0, [0.6, 2.5]),
            hole(Kind::Glazed, &[3.0], 0.5, [0.0, 2.2]),
        ],
    )],
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};
