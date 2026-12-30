//! 350 Cherry St: a low shop building of 1950 with one storey and three shops under one long blue awning; the lounge at 360 is the shop at the west end.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0315"],
    address: "350 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White concrete front with its three pale name panels, blue awning, shop windows and doors",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The lounge at 360: a long dark room with booths of blue and yellow along both walls, a bar at the side, black ceiling with ducts and fans, purple lights",
            known: Known::Seen,
            from: "Planning and zoning packet of Macon-Bibb County of January 2026",
        },
        Evidence {
            what: "Its plan with sofas, tables, bar and toilets",
            known: Known::Seen,
            from: "Planning and zoning packet of Macon-Bibb County of February 2026",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Sizes of the lounge's rooms, scaled from the sketch; the two empty shops are only walls and floor",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(434.4, 165.6)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(443.0, 178.0));

pub static HOME: Home = Home {
    at: [453.30, 164.60, 180.0],
    floor: -3.55,
    coat: Coat {
        wall: C(0xd9d7d0),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xeeeae0),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[Part::new([0.0, 0.0, 19.9, 27.1], 5.0, 0.0, Crown::Flat(0.0))],
    skins: &[Skin(On::Front(0.0), [0.6, 19.3], [3.75, 4.6], 0.05, C(0xc4c2ba))],
    lumps: &[
        ([-0.02, -0.9, 0.55, 0.0], -0.3, 5.05, C(0xdad8d1)),
        ([19.35, -0.9, 19.92, 0.0], -0.3, 5.05, C(0xdad8d1)),
        ([-0.02, -1.0, 19.92, 0.0], 4.6, 5.15, C(0xe4e2db)),
        ([2.4, -1.03, 5.0, -1.0], 4.72, 5.05, C(0xf4f3ee)),
        ([8.6, -1.03, 11.2, -1.0], 4.72, 5.05, C(0xf4f3ee)),
        ([14.8, -1.03, 17.4, -1.0], 4.72, 5.05, C(0xf4f3ee)),
    ],
    awnings: &[Awning {
        on: On::Front(0.0),
        span: [0.7, 19.2],
        top: 3.7,
        down: 1.15,
        out: 1.0,
        edge: 0.22,
        ink: C(0x1f49c0),
    }],
    units: &[([5.0, 12.0], 5.05), ([12.0, 12.0], 5.05), ([16.5, 14.0], 5.05)],
    walls: &[(
        On::Front(0.0),
        &[
            hole(Kind::Fixed([1, 1]), &[2.3, 4.0], 0.8, [0.45, 2.55]),
            hole(Kind::Shop, &[5.7], 0.55, [0.0, 2.2]),
            hole(Kind::Fixed([1, 1]), &[7.5, 9.1, 10.7], 0.72, [0.45, 2.55]),
            hole(Kind::Shop, &[12.4], 0.55, [0.0, 2.2]),
            hole(Kind::Fixed([1, 1]), &[14.5, 16.0], 0.7, [0.45, 2.55]),
            hole(Kind::Shop, &[17.9], 0.6, [0.0, 2.2]),
        ],
    )],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[436.5, 165.2], [455.2, 165.2], [455.2, 200.5], [436.5, 200.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_350",
    storeys: &[[0.0, 3.9]],
    trim: C(0x2a2a2c),
    rooms: &[
        Section {
            level: 0,
            plan: [13.2, 0.0, 19.9, 19.6],
        }, // hall
        Section {
            level: 0,
            plan: [13.2, 19.6, 16.4, 22.4],
        }, // half
        Section {
            level: 0,
            plan: [13.2, 22.4, 16.4, 27.1],
        }, // half
        Section {
            level: 0,
            plan: [16.4, 19.6, 17.8, 27.1],
        }, // hall
        Section {
            level: 0,
            plan: [17.8, 19.6, 19.9, 27.1],
        }, // store
        Section {
            level: 0,
            plan: [0.0, 0.0, 6.6, 27.1],
        }, // empty
        Section {
            level: 0,
            plan: [6.6, 0.0, 13.2, 27.1],
        }, // empty
    ],
};
