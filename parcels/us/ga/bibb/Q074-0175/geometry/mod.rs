//! 667 Cherry St: a long low building of yellow stucco: a jeweller in the part at Cotton Avenue with a white front like a temple, and a plain older part beside it with a round window.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0175"],
    address: "667 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Yellow stucco, white door frames, row of small windows, round window, white front with its arch and gable, name along the top, slanted end",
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

crate::home_detail!(Vec2::new(-105.0, 126.0));

pub static HOME: Home = Home {
    at: [-130.40, 131.20, 0.0],
    floor: 2.1,
    coat: Coat {
        wall: C(0xd9a94a),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xf3efe3),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0xd8d5cc),
    },
    parts: &[
        Part::new([0.0, 0.0, 19.3, 11.6], 9.0, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 11.6, 19.3, 22.2], 8.7, 0.0, Crown::Flat(0.0)),
        Part::new([19.3, 0.0, 50.0, 11.6], 10.4, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [5.2, 16.0], [4.45, 6.05], 0.04, C(0xf1ede0)),
        Skin(On::Front(0.0), [39.1, 47.0], [3.7, 4.5], 0.1, C(0xf1ede0)),
        Skin(On::Front(0.0), [34.6, 50.0], [8.9, 9.9], 0.08, C(0xefe7d2)),
    ],
    lumps: &[
        ([-0.02, -0.12, 19.3, 0.2], 9.0, 9.25, C(0xc08f38)),
        ([19.3, -0.14, 50.1, 0.2], 10.4, 10.7, C(0xe9dfc4)),
        ([9.9, -0.14, 10.6, 0.0], -0.2, 3.0, C(0xf1ede0)),
        ([12.2, -0.14, 12.9, 0.0], -0.2, 3.0, C(0xf1ede0)),
        ([9.9, -0.14, 12.9, 0.0], 2.4, 3.1, C(0xf1ede0)),
        ([21.6, -0.14, 22.0, 0.0], -0.2, 2.9, C(0xf1ede0)),
        ([23.2, -0.14, 23.6, 0.0], -0.2, 2.9, C(0xf1ede0)),
        ([21.6, -0.14, 23.6, 0.0], 2.3, 2.9, C(0xf1ede0)),
        ([22.0, -0.1, 23.2, 0.0], 5.6, 6.8, C(0xf1ede0)),
        ([22.2, -0.13, 23.0, -0.1], 5.8, 6.6, C(0x3a4038)),
        ([39.2, -0.3, 39.6, 0.0], -0.2, 3.7, C(0xf1ede0)),
        ([41.3, -0.3, 41.7, 0.0], -0.2, 3.7, C(0xf1ede0)),
        ([44.3, -0.3, 44.7, 0.0], -0.2, 3.7, C(0xf1ede0)),
        ([46.4, -0.3, 46.8, 0.0], -0.2, 3.7, C(0xf1ede0)),
        ([39.0, -0.4, 47.0, 0.0], 4.5, 4.75, C(0xf1ede0)),
        ([40.6, -0.3, 45.4, 0.0], 4.75, 5.2, C(0xf1ede0)),
        ([41.8, -0.25, 44.2, 0.0], 5.2, 5.6, C(0xf1ede0)),
    ],
    signs: &[Plate {
        on: On::Front(0.0),
        at: [42.6, 9.4],
        text: "JEWELERS",
        dot: 0.05,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    units: &[([19.0, 13.0], 8.8), ([8.0, 16.0], 8.8)],
    wedges: &[(
        &[[50.0, 0.0], [50.15, 0.0], [56.3, 11.6], [50.0, 11.6]],
        10.4,
        C(0xd9a94a),
    )],
    walls: &[(
        On::Front(0.0),
        &[
            hole(Kind::Fixed([1, 1]), &[6.0, 8.3, 10.6, 12.9, 15.2], 0.62, [4.7, 5.8]),
            hole(Kind::Door, &[11.4], 0.55, [0.0, 2.15]),
            hole(Kind::Glazed, &[22.6], 0.55, [0.0, 2.2]),
            hole(Kind::Fixed([1, 1]), &[27.5, 29.0, 30.5, 32.0, 33.5], 0.68, [2.6, 3.4]),
            hole(Kind::Fixed([1, 2]), &[37.4, 48.6], 0.7, [0.9, 2.6]),
            hole(Kind::Arched(2), &[40.4, 45.6], 0.5, [0.6, 2.6]),
            hole(Kind::Arched(2), &[43.0], 0.8, [0.0, 2.4]),
        ],
    )],
    yard: Yard {
        lot: &[
            [-130.2, 108.6],
            [-111.4, 108.5],
            [-111.2, 119.6],
            [-74.0, 119.3],
            [-80.2, 131.0],
            [-130.2, 131.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
