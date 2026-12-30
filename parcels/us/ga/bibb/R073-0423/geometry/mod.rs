//! 524 Mulberry St: a narrow building of red-brown brick of about 1900 with three tall windows, a restaurant behind a black front of wood below and a restored home above.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::world::{home::*, parcel::*};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0423"],
    address: "524 Mulberry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, stone lintels, cornice on brackets, black front with its door and three windows, name board, tables on the pavement",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation, looked at only of 2019; Planning and zoning packet of Macon-Bibb County of July 2023",
        },
        Evidence {
            what: "The home: white walls, three tall windows, dark beams on a white ceiling, white shelves built in, pale planks, black lamp with many arms",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation, looked at only of 2019",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The home's front room: white walls, three tall windows, white shelves, floor of pale planks, black lamp, sofas",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation of 2019, looked at only",
        },
        Evidence {
            what: "Where the walls, the bar, the kitchen and the stair are, and everything in the restaurant, as only the front room of the home was seen in a photo; the dark beams under the ceiling are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(131.5, 19.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(131.0, 8.0));

pub static HOME: Home = Home {
    at: [136.45, -2.90, 180.0],
    floor: -1.1,
    coat: Coat {
        wall: C(0x74392d),
        boards: None,
        base: C(0x1e1f21),
        trim: C(0x1e1f21),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x1e1f21),
    },
    parts: &[
        Part::new([0.0, 0.0, 9.95, 9.5], 11.4, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 9.5, 9.95, 21.0], 9.7, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 21.0, 9.95, 37.5], 8.5, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 9.95], [-0.2, 4.5], 0.05, C(0x1b1c1f)),
        Skin(On::Front(0.0), [0.3, 9.65], [3.5, 4.3], 0.09, C(0xc4682c)),
    ],
    lumps: &[
        ([-0.02, -0.3, 9.97, 0.0], 4.5, 4.72, C(0x1b1c1f)),
        ([-0.03, -0.5, 9.98, 0.0], 10.2, 10.6, C(0x5e2f26)),
        ([0.0, -0.25, 9.95, 0.0], 9.7, 10.2, C(0x5e2f26)),
        ([0.2, -0.42, 0.42, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([1.25, -0.42, 1.47, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([2.3, -0.42, 2.52, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([3.35, -0.42, 3.57, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([4.4, -0.42, 4.62, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([5.45, -0.42, 5.67, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([6.5, -0.42, 6.72, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([7.55, -0.42, 7.77, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([8.6, -0.42, 8.82, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([9.65, -0.42, 9.87, -0.02], 9.73, 10.2, C(0x4a251f)),
        ([1.15, -0.12, 2.85, 0.0], 8.04, 8.35, C(0xcfc7b6)),
        ([4.15, -0.12, 5.85, 0.0], 8.04, 8.35, C(0xcfc7b6)),
        ([7.15, -0.12, 8.85, 0.0], 8.04, 8.35, C(0xcfc7b6)),
        ([1.2, -0.14, 2.8, 0.0], 5.0, 5.18, C(0xcfc7b6)),
        ([4.2, -0.14, 5.8, 0.0], 5.0, 5.18, C(0xcfc7b6)),
        ([7.2, -0.14, 8.8, 0.0], 5.0, 5.18, C(0xcfc7b6)),
        ([3.25, -2.5, 3.95, -1.8], 0.45, 0.52, C(0x2a2a2c)),
        ([5.85, -2.5, 6.55, -1.8], 0.45, 0.52, C(0x2a2a2c)),
        ([8.45, -2.5, 9.15, -1.8], 0.45, 0.52, C(0x2a2a2c)),
        ([3.56, -2.19, 3.64, -2.11], -0.2, 0.45, C(0x2a2a2c)),
        ([6.16, -2.19, 6.24, -2.11], -0.2, 0.45, C(0x2a2a2c)),
        ([8.76, -2.19, 8.84, -2.11], -0.2, 0.45, C(0x2a2a2c)),
        ([2.65, -2.35, 3.05, -1.95], -0.2, 0.25, C(0x35312c)),
        ([4.15, -2.35, 4.55, -1.95], -0.2, 0.25, C(0x35312c)),
        ([5.25, -2.35, 5.65, -1.95], -0.2, 0.25, C(0x35312c)),
        ([6.75, -2.35, 7.15, -1.95], -0.2, 0.25, C(0x35312c)),
        ([7.85, -2.35, 8.25, -1.95], -0.2, 0.25, C(0x35312c)),
        ([9.35, -2.35, 9.75, -1.95], -0.2, 0.25, C(0x35312c)),
    ],
    units: &[([7.85, 12.3], 9.8), ([7.55, 18.3], 9.8)],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[2.0, 5.0, 8.0], 0.62, [5.2, 8.0]).panes([1, 2]),
                hole(Kind::Glazed, &[1.5], 0.5, [0.0, 2.3]),
                hole(Kind::Fixed([1, 1]), &[1.5], 0.5, [2.45, 3.3]),
                hole(Kind::Fixed([2, 1]), &[3.9, 6.3, 8.6], 0.95, [0.7, 3.3]),
            ],
        ),
        (
            On::Back(37.5),
            &[
                hole(Kind::Door, &[8.6], 0.5, [0.0, 2.1]),
                sash(&[1.5, 3.8], 0.5, [5.4, 7.4]).panes([2, 2]),
                hole(Kind::Fixed([2, 2]), &[1.5, 3.8], 0.5, [1.2, 2.4]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[126.5, -2.9], [136.5, -2.9], [136.5, 35.0], [126.5, 35.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "mulberry_st_524",
    storeys: &[[0.0, 4.0], [4.6, 8.2]],
    trim: C(0x1e1f21),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 9.95, 17.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 17.0, 6.0, 27.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.0, 17.0, 7.4, 27.0],
        }, // hall
        Section {
            level: 0,
            plan: [7.4, 17.0, 9.95, 19.0],
        }, // half
        Section {
            level: 0,
            plan: [7.4, 19.0, 9.95, 21.0],
        }, // half
        Section {
            level: 0,
            plan: [7.4, 21.0, 9.95, 27.0],
        }, // store
        Section {
            level: 0,
            plan: [0.0, 27.0, 6.0, 37.5],
        }, // store
        Section {
            level: 0,
            plan: [6.0, 27.0, 9.95, 37.5],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 0.0, 9.95, 9.0],
        }, // living
        Section {
            level: 1,
            plan: [0.0, 9.0, 5.8, 15.0],
        }, // kitchen
        Section {
            level: 1,
            plan: [5.8, 9.0, 9.95, 15.0],
        }, // hall
        Section {
            level: 1,
            plan: [0.0, 15.0, 5.2, 21.0],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 21.0, 5.2, 24.6],
        }, // bath
        Section {
            level: 1,
            plan: [5.2, 15.0, 6.8, 37.5],
        }, // hall
        Section {
            level: 1,
            plan: [6.8, 15.0, 9.95, 18.6],
        }, // bath
        Section {
            level: 1,
            plan: [6.8, 18.6, 9.95, 22.0],
        }, // store
        Section {
            level: 1,
            plan: [0.0, 24.6, 5.2, 30.6],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 30.6, 5.2, 37.5],
        }, // bed
        Section {
            level: 1,
            plan: [6.8, 22.0, 9.95, 26.4],
        }, // office
        Section {
            level: 1,
            plan: [6.8, 26.4, 9.95, 37.5],
        }, // hall
    ],
};
