//! 393 Cotton Ave: the front of an old building of about 1890 with three great arched windows; below it stands on white piers over the drive to a yard with parked cars, for the building behind is gone.
//!
//! Sources are in `notes/cotton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0176"],
    address: "393 Cotton Ave",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White piers, open drive, three arches, side windows with iron balconies, tablets, small attic windows, eaves on brackets",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The back of the front, and the walls of the yard",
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

crate::home_detail!(Vec2::new(-73.6, 116.0), true);

pub static HOME: Home = Home {
    at: [-75.60, 123.80, -56.1],
    floor: 2.05,
    coat: Coat {
        wall: C(0xb39f84),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf0ece0),
        shutter: C(0x2a302e),
        roof: C(0x6d7f63),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 14.7, 6.2], 12.7, 0.0, Crown::Flat(0.0)).on(4.1)],
    lumps: &[
        ([-0.02, -1.0, 14.72, 0.2], 12.75, 12.95, C(0x5a4a3c)),
        ([0.4, -0.85, 0.55, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([1.55, -0.85, 1.7, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([2.7, -0.85, 2.85, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([3.85, -0.85, 4.0, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([5.0, -0.85, 5.15, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([6.15, -0.85, 6.3, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([7.3, -0.85, 7.45, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([8.45, -0.85, 8.6, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([9.6, -0.85, 9.75, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([10.75, -0.85, 10.9, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([11.9, -0.85, 12.05, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([13.05, -0.85, 13.2, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([14.2, -0.85, 14.35, 0.0], 12.45, 12.75, C(0x4a3c30)),
        ([0.0, -0.2, 0.7, 6.2], -0.4, 4.1, C(0xe9e4d8)),
        ([3.4, -0.2, 4.3, 6.2], -0.4, 4.1, C(0xe9e4d8)),
        ([10.4, -0.2, 11.3, 6.2], -0.4, 4.1, C(0xe9e4d8)),
        ([14.0, -0.2, 14.7, 6.2], -0.4, 4.1, C(0xe9e4d8)),
        ([-0.02, -0.25, 14.72, 0.0], 4.1, 4.9, C(0xe9e4d8)),
        ([-0.02, -0.18, 14.72, 0.0], 10.55, 10.85, C(0xe9e4d8)),
        ([3.6, -0.1, 11.1, 0.0], 9.6, 10.3, C(0xe9e4d8)),
        ([0.05, -0.15, 0.8, 0.0], 4.9, 10.55, C(0xa38f74)),
        ([2.85, -0.15, 3.6, 0.0], 4.9, 10.55, C(0xa38f74)),
        ([11.1, -0.15, 11.85, 0.0], 4.9, 10.55, C(0xa38f74)),
        ([13.9, -0.15, 14.65, 0.0], 4.9, 10.55, C(0xa38f74)),
        ([0.0, -0.2, 0.85, 0.0], 10.1, 10.55, C(0xe9e4d8)),
        ([2.8, -0.2, 3.65, 0.0], 10.1, 10.55, C(0xe9e4d8)),
        ([11.05, -0.2, 11.9, 0.0], 10.1, 10.55, C(0xe9e4d8)),
        ([13.85, -0.2, 14.7, 0.0], 10.1, 10.55, C(0xe9e4d8)),
        ([1.1, -0.45, 2.6, 0.0], 4.95, 5.05, C(0x2b2b2d)),
        ([12.1, -0.45, 13.6, 0.0], 4.95, 5.05, C(0x2b2b2d)),
        ([1.1, -0.45, 2.6, -0.41], 5.05, 5.75, C(0x2b2b2d)),
        ([12.1, -0.45, 13.6, -0.41], 5.05, 5.75, C(0x2b2b2d)),
        ([6.9, -0.25, 7.8, 0.0], 8.6, 9.5, C(0xe9e4d8)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Arched(4), &[4.95, 7.35, 9.75], 0.85, [5.3, 8.5]),
                sash(&[1.85, 12.85], 0.5, [5.3, 7.4]).panes([2, 2]),
                hole(Kind::Fixed([2, 1]), &[1.9, 4.9, 7.35, 9.8, 12.8], 0.45, [11.2, 11.75]),
            ],
        ),
        (
            On::Back(6.2),
            &[sash(&[2.0, 5.5, 9.0, 12.5], 0.5, [5.3, 7.4]).panes([2, 2])],
        ),
    ],
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[3.6, -0.5], [11.0, -0.5], [11.0, 11.5], [3.6, 11.5]])],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
