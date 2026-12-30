//! 563 Cherry St: Fresh Produce Records: a narrow shop of 1900 with red painted piers and a black front, and three tall round-headed windows in white surrounds above.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0258"],
    address: "563 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Black band and frames, red piers, orange and yellow lettering, brick, windows with white surrounds, lights on a string",
            known: Known::Seen,
            from: "A photo of 2026 in a county packet; Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Record bins, shelves, cooler for drinks, counter, tables, work room and toilet",
            known: Known::Seen,
            from: "Shop plan and photos in a county packet of October 2026",
        },
        Evidence {
            what: "The door stands back between slanted windows; here it is flush",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How far apart the things in the shop stand, as the plan is not to scale. The flats above are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(84.0, 115.0));

pub static HOME: Home = Home {
    at: [79.20, 130.40, 0.0],
    floor: -0.75,
    coat: Coat {
        wall: C(0x96493a),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xeeeae0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 8.9, 30.4], 11.0, 0.0, Crown::Flat(0.0))],
    skins: &[
        Skin(On::Front(0.0), [0.7, 8.2], [3.0, 4.3], 0.07, C(0x1b1c1f)),
        Skin(On::Front(0.0), [0.7, 8.2], [-0.3, 0.45], 0.05, C(0x1b1c1f)),
    ],

    lumps: &[
        ([-0.03, -0.35, 8.93, 0.0], 11.15, 11.5, C(0xc9bfa6)),
        ([-0.02, -0.17, 8.92, 0.0], 10.9, 11.15, C(0xc9bfa6)),
        ([0.0, -0.14, 0.7, 0.0], -0.3, 4.4, C(0xf6e6c8)),
        ([8.2, -0.14, 8.9, 0.0], -0.3, 4.4, C(0xf6e6c8)),
        ([-0.02, -0.22, 8.92, 0.0], 4.4, 4.65, C(0xf6e6c8)),
    ],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [1.55, 2.2],
            text: "NEEDLE & NECTAR",
            dot: 0.011,
            mat: Mat::Cream,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [1.55, 1.98],
            text: "RECORDS",
            dot: 0.016,
            mat: Mat::Cream,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [7.35, 2.2],
            text: "NEEDLE & NECTAR",
            dot: 0.011,
            mat: Mat::Cream,
            board: Plank::None,
        },
        Plate {
            on: On::Front(0.0),
            at: [7.35, 1.98],
            text: "RECORDS",
            dot: 0.016,
            mat: Mat::Cream,
            board: Plank::None,
        },
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Arched(2), &[1.9, 4.45, 7.0], 0.62, [5.6, 8.2]),
                hole(Kind::Fixed([1, 1]), &[1.55, 2.95], 0.62, [0.5, 2.9]),
                hole(Kind::Shop, &[4.45], 0.7, [0.0, 2.3]),
                hole(Kind::Fixed([1, 1]), &[5.95, 7.35], 0.62, [0.5, 2.9]),
            ],
        ),
        (
            On::Back(30.4),
            &[
                hole(Kind::Door, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[2.2, 4.8, 7.4], 0.5, [5.6, 7.6]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[79.2, 91.4], [88.2, 91.4], [88.2, 130.4], [79.2, 130.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_563",
    storeys: &[[0.0, 4.2]],

    trim: C(0x32325e),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 8.9, 22.4],
        }, // hall
        Section {
            level: 0,
            plan: [5.0, 22.4, 8.9, 26.6],
        }, // workshop
        Section {
            level: 0,
            plan: [5.0, 26.6, 8.9, 28.4],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 22.4, 5.0, 30.4],
        }, // hall
        Section {
            level: 0,
            plan: [5.0, 28.4, 8.9, 30.4],
        }, // hall
    ],
};
