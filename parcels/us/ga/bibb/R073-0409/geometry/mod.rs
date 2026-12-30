//! 522 Cherry St: the western half of a tall front of the 19th century in cream and brick, three storeys high, with a room of Wesleyan College at the street and a long lower part behind.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0409"],
    address: "522 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream piers, brick, windows with grey-green frames, cornice, purple sign, purple posts at the door",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only; Planning and zoning packet of Macon-Bibb County of June and July 2023",
        },
        Evidence {
            what: "The college's rooms: a hall with round tables at the front, class room, offices, kitchen and toilets behind",
            known: Known::Seen,
            from: "Plan in a county packet of June 2023",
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
            what: "A flat on the second floor without outer windows: one large room with old timber posts and beams, kitchen with an island, bedroom, bathroom, red-brown boards, and the lift lobby with its wide cased opening",
            known: Known::Seen,
            from: "Photos of a sale listing of 2026, looked at only; its 732 square feet are stated there",
        },
        Evidence {
            what: "Where that flat lies on its floor, the stair up to it and the stores behind the rooms on the plan. The other flats and the third floor are left out. The wing of the plan that reaches to the side is drawn in the main part",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(133.0, 210.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(134.0, 180.0));

pub static HOME: Home = Home {
    at: [139.10, 165.40, 180.0],
    floor: -1.5,
    coat: Coat {
        wall: C(0x9c4a3a),
        boards: None,
        base: C(0x8d8880),
        trim: C(0xe9e4d8),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x24272b),
    },
    parts: &[
        Part::new([0.0, 0.0, 9.9, 14.0], 16.9, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 14.0, 9.9, 28.7], 15.7, 0.0, Crown::Flat(0.0)),
        Part::new([2.8, 28.7, 9.9, 57.6], 10.4, 0.0, Crown::Flat(0.0)),
        Part::new([2.8, 57.6, 9.9, 64.5], 5.5, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.02, 9.88], [-0.3, 4.9], 0.05, C(0xe8dfc9)),
        Skin(On::Front(0.0), [0.75, 9.15], [4.0, 4.95], 0.09, C(0x5d7389)),
        Skin(On::Front(0.0), [0.02, 9.88], [5.1, 10.9], 0.04, C(0xe9e4d8)),
        Skin(On::Front(0.0), [0.02, 9.88], [14.4, 16.1], 0.05, C(0xe9e4d8)),
        Skin(On::Front(0.0), [0.6, 9.3], [14.75, 15.75], 0.08, C(0x6f8076)),
    ],
    lumps: &[
        ([5.0, 18.5, 5.24, 18.74], 5.6, 9.7, C(0x9a7a45)),
        ([7.4, 18.5, 7.64, 18.74], 5.6, 9.7, C(0x9a7a45)),
        ([4.4, 18.47, 8.3, 18.77], 9.7, 9.98, C(0x8c6d3e)),
        ([-0.02, -0.45, 9.92, 0.0], 16.4, 16.9, C(0x6f8076)),
        ([-0.02, -0.3, 9.92, 0.0], 16.1, 16.4, C(0xe9e4d8)),
        ([0.6, -0.3, 9.3, 0.0], 4.95, 5.25, C(0x8a937f)),
        ([0.4, -0.25, 9.5, 0.0], 10.7, 10.95, C(0xe9e4d8)),
        ([0.0, -0.24, 0.75, 0.0], -0.3, 16.4, C(0xe9e4d8)),
        ([9.15, -0.24, 9.9, 0.0], -0.3, 16.4, C(0xe9e4d8)),
        ([0.1, -0.5, 0.65, 0.1], 16.9, 17.9, C(0xd9d4c6)),
        ([9.25, -0.5, 9.8, 0.1], 16.9, 17.9, C(0xd9d4c6)),
        ([0.8, -0.4, 1.0, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([1.42, -0.4, 1.62, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([2.04, -0.4, 2.24, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([2.66, -0.4, 2.86, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([3.28, -0.4, 3.48, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([3.9, -0.4, 4.1, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([4.52, -0.4, 4.72, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([5.14, -0.4, 5.34, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([5.76, -0.4, 5.96, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([6.38, -0.4, 6.58, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([7.0, -0.4, 7.2, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([7.62, -0.4, 7.82, -0.05], 4.6, 4.95, C(0xd9d4c6)),
        ([8.24, -0.4, 8.44, -0.05], 4.6, 4.95, C(0xd9d4c6)),
    ],
    signs: &[
        Plate {
            on: On::Front(0.0),
            at: [4.95, 4.6],
            text: "WESLEYAN COLLEGE",
            dot: 0.022,
            mat: Mat::Trim,
            board: Plank::Flat(2.6, 0.42, C(0x4b2a78)),
        },
        Plate {
            on: On::Front(0.0),
            at: [4.95, 4.28],
            text: "LEADERSHIP LAB",
            dot: 0.018,
            mat: Mat::Trim,
            board: Plank::None,
        },
    ],
    units: &[([5.0, 18.0], 15.8), ([7.0, 18.0], 15.8), ([6.0, 40.0], 10.5)],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[2.4, 4.95, 7.5], 0.62, [11.6, 13.9]).panes([2, 2]),
            hole(Kind::Fixed([3, 2]), &[2.9, 7.0], 1.75, [6.6, 9.6]),
            hole(Kind::Fixed([1, 1]), &[1.9, 3.4], 0.7, [0.4, 3.4]),
            hole(Kind::Shop, &[4.95], 0.75, [0.0, 2.35]),
            hole(Kind::Fixed([1, 1]), &[6.5, 8.0], 0.7, [0.4, 3.4]),
        ],
    )],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[
            [139.6, 166.0],
            [129.8, 166.0],
            [130.0, 230.0],
            [136.6, 230.0],
            [136.8, 195.0],
            [140.0, 195.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_522",
    storeys: &[[0.0, 4.4], [5.6, 10.2]],
    trim: C(0xf2f0ea),
    rooms: &[
        Section {
            level: 0,
            plan: [2.65, 0.0, 9.9, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 0.0, 2.65, 11.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 11.4, 2.65, 15.6],
        }, // nook
        Section {
            level: 0,
            plan: [5.8, 15.6, 9.9, 21.8],
        }, // meeting
        Section {
            level: 0,
            plan: [2.9, 15.6, 5.8, 21.8],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 15.6, 2.9, 18.8],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 18.8, 2.9, 22.0],
        }, // office
        Section {
            level: 0,
            plan: [5.8, 21.8, 9.9, 25.0],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 22.0, 2.9, 28.7],
        }, // store
        Section {
            level: 0,
            plan: [2.9, 21.8, 5.8, 28.7],
        }, // hall
        Section {
            level: 0,
            plan: [5.8, 25.0, 9.9, 28.7],
        }, // store
        Section {
            level: 1,
            plan: [2.9, 21.8, 9.9, 28.7],
        }, // lift lobby
        Section {
            level: 1,
            plan: [2.9, 15.8, 9.9, 21.8],
        }, // the flat's large room
        Section {
            level: 1,
            plan: [2.9, 12.0, 7.1, 15.8],
        }, // its bedroom
        Section {
            level: 1,
            plan: [7.1, 12.0, 9.9, 15.8],
        }, // its bathroom
    ],
};
