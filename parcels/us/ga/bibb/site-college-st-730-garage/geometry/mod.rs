//! 730 College Street: The garage of 2023 behind the Joseph Neel House, of brick painted white, with three brown doors, a big dormer of boards and an office under its roof.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "730 College St",
    evidence: &[
        Evidence {
            what: "Plan",
            known: Known::Measured,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "White brick, three wide doors with arched lights, dormer with a pair of windows, side door, lamps, concrete court",
            known: Known::Seen,
            from: "Photo of the county assessor of 2024",
        },
        Evidence {
            what: "Place and roof, still without its walls painted",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "28 by 44 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Its heights: it is newer than the lidar",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

// This garage appears in the 2025 county aerial but has no footprint in data/map.
crate::home_detail!(Vec2::new(-776.3, 894.5), true);

pub static HOME: Home = Home {
    at: [-769.00, 891.30, -171.4],
    floor: 41.18,
    coat: Coat {
        wall: C(0xe9e6dc),
        boards: None,
        base: C(0xe0dccf),
        trim: C(0xf2f0e8),
        shutter: C(0x2a302e),
        roof: C(0x5a5854),
        door: C(0x75695a),
    },
    parts: &[
        Part::new([0.0, 0.0, 13.45, 8.6], 3.0, 0.35, Crown::Wide(6.6)),
        Part::new([6.5, 1.0, 9.5, 5.0], 5.0, 0.3, Crown::Deep(6.3)).on(3.3),
    ],
    walls: &[
        (
            On::Back(8.6),
            &[
                hole(Kind::Glazed, &[8.41], 0.45, [0.0, 2.1]),
                sash(&[1.68, 5.04, 11.77], 0.46, [0.65, 2.55]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[1.43, 4.3, 7.17], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.3], 0.36, [3.35, 4.45]).panes([3, 2]),
            ],
        ),
        (
            On::Right(13.45),
            &[
                sash(&[1.43, 4.3, 7.17], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[4.3], 0.36, [3.35, 4.45]).panes([3, 2]),
            ],
        ),
        (
            On::Front(0.0),
            &[hole(Kind::Garage, &[2.2, 6.2, 10.6], 1.35, [0.0, 2.35])],
        ),
        (On::Front(1.0), &[sash(&[8.0], 0.6, [4.0, 5.2]).panes([4, 3])]),
    ],
    yard: Yard::EMPTY,
    ..Home::EMPTY
};
