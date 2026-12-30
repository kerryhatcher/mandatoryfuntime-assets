//! 452 First St: the north half of a low white shop building at the corner of First Street and Cherry Street Lane, with a front of grey and white tiles; 456 is the south half.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0401"],
    address: "452 First St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White band, grey tiles, shop windows and doors, white name board",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The two shops are drawn together, as the map has them as one building",
            known: Known::Seen,
            from: "County lots",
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

crate::home_detail!(Vec2::new(-115.0, 243.0));

pub static HOME: Home = Home {
    at: [-127.30, 235.70, 90.0],
    floor: 4.9,
    coat: Coat {
        wall: C(0xd9d8d2),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xeeeae0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 14.8, 23.7], 4.9, 0.0, Crown::Flat(0.0))],
    skins: &[
        Skin(On::Front(0.0), [0.0, 14.8], [-0.3, 2.9], 0.04, C(0x8c9092)),
        Skin(On::Front(0.0), [1.6, 5.0], [3.1, 4.6], 0.08, C(0xf3f2ee)),
    ],
    lumps: &[
        ([-0.02, -0.2, 14.82, 0.0], 4.75, 5.0, C(0xecebe6)),
        ([6.25, -0.08, 6.6, 0.0], -0.3, 4.8, C(0xecebe6)),
        ([-0.02, -0.5, 14.82, 0.0], 2.96, 3.09, C(0xb9bbba)),
    ],
    units: &[([4.0, 8.0], 4.95), ([10.0, 14.0], 4.95)],
    walls: &[(
        On::Front(0.0),
        &[
            hole(Kind::Fixed([1, 1]), &[1.6, 3.7], 0.95, [0.6, 2.6]),
            hole(Kind::Glazed, &[5.35], 0.48, [0.0, 2.2]),
            hole(Kind::Fixed([1, 1]), &[7.8], 0.8, [0.6, 2.6]),
            hole(Kind::Glazed, &[9.3], 0.48, [0.0, 2.2]),
            hole(Kind::Glazed, &[10.5], 0.48, [0.0, 2.2]),
            hole(Kind::Fixed([1, 1]), &[12.4], 1.1, [0.6, 2.6]),
        ],
    )],
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};
