//! 446 Cotton Ave: a small wedge between the avenue and the lane: sage green brick with white lintels, a toothed cornice, small vents and a striped awning over a black shop front.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0388"],
    address: "446 Cotton Ave",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Its share of the old row",
            known: Known::Measured,
            from: "Site plan of the arts center next door in a county packet of July 2024",
        },
        Evidence {
            what: "Sage green front, lintels, cornice, vents, black shop front, striped awning; plain red brick to the lane",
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

crate::home_detail!(Vec2::new(-113.0, 226.0));

pub static HOME: Home = Home {
    at: [-117.60, 222.50, 123.0],
    floor: 5.15,
    coat: Coat {
        wall: C(0x9fb09a),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf0ece0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 1.3, 13.0], 8.6, 0.0, Crown::Flat(0.0))],
    skins: &[
        Skin(On::Front(0.0), [0.0, 10.7], [-0.3, 3.7], 0.04, C(0x24262a)),
        Skin(On::Front(0.0), [1.3, 10.68], [3.7, 8.6], 0.03, C(0x9fb09a)),
    ],
    lumps: &[
        ([-0.02, -0.25, 10.5, 0.0], 8.35, 8.6, C(0x9fb09a)),
        ([0.05, -0.22, 0.26, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([0.52, -0.22, 0.74, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([1.0, -0.22, 1.21, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([1.47, -0.22, 1.68, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([1.94, -0.22, 2.15, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([2.41, -0.22, 2.63, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([2.89, -0.22, 3.1, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([3.36, -0.22, 3.57, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([3.83, -0.22, 4.04, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([4.3, -0.22, 4.52, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([4.78, -0.22, 4.99, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([5.25, -0.22, 5.46, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([5.72, -0.22, 5.94, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([6.2, -0.22, 6.41, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([6.67, -0.22, 6.88, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([7.14, -0.22, 7.35, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([7.61, -0.22, 7.83, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([8.09, -0.22, 8.3, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([8.56, -0.22, 8.77, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([9.03, -0.22, 9.24, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([9.5, -0.22, 9.72, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([9.98, -0.22, 10.19, 0.0], 8.12, 8.28, C(0x9fb09a)),
        ([0.88, -0.09, 2.12, 0.0], 6.65, 6.9, C(0xf0ece0)),
        ([3.38, -0.09, 4.62, 0.0], 6.65, 6.9, C(0xf0ece0)),
        ([5.98, -0.09, 7.22, 0.0], 6.65, 6.9, C(0xf0ece0)),
        ([8.58, -0.09, 9.82, 0.0], 6.65, 6.9, C(0xf0ece0)),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [0.2, 1.23],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x4a5148),
        },
        Awning {
            on: On::Front(0.0),
            span: [1.23, 2.26],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0xe9e2cf),
        },
        Awning {
            on: On::Front(0.0),
            span: [2.26, 3.29],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x4a5148),
        },
        Awning {
            on: On::Front(0.0),
            span: [3.29, 4.32],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0xe9e2cf),
        },
        Awning {
            on: On::Front(0.0),
            span: [4.32, 5.35],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x4a5148),
        },
        Awning {
            on: On::Front(0.0),
            span: [5.35, 6.38],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0xe9e2cf),
        },
        Awning {
            on: On::Front(0.0),
            span: [6.38, 7.41],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x4a5148),
        },
        Awning {
            on: On::Front(0.0),
            span: [7.41, 8.44],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0xe9e2cf),
        },
        Awning {
            on: On::Front(0.0),
            span: [8.44, 9.47],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x4a5148),
        },
        Awning {
            on: On::Front(0.0),
            span: [9.47, 10.5],
            top: 3.6,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0xe9e2cf),
        },
    ],
    units: &[([0.7, 5.0], 8.65), ([0.7, 9.0], 8.65)],
    wedges: &[(&[[1.3, 0.0], [10.7, 0.0], [1.3, 13.05]], 8.6, C(0x9a5a48))],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[1.5, 4.0, 6.6, 9.2], 0.52, [4.5, 6.6]).panes([1, 2]),
            hole(Kind::Fixed([2, 1]), &[1.7], 1.3, [0.5, 2.9]),
            hole(Kind::Glazed, &[3.75], 0.48, [0.0, 2.3]),
            hole(Kind::Fixed([2, 1]), &[6.0], 1.5, [0.5, 2.9]),
            hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.3]),
            hole(Kind::Fixed([1, 1]), &[9.6], 0.7, [0.5, 2.9]),
            hole(Kind::Fixed([1, 1]), &[1.5, 4.0, 6.6, 9.2], 0.32, [7.25, 7.5]),
        ],
    )],
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};
