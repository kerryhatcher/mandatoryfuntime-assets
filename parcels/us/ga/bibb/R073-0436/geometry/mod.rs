//! 518 Cherry St: the eastern half of a tall front of the 19th century in cream and brick, three storeys high: a bar with a blue-grey sign band, and two storeys of large windows over it.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0436"],
    address: "518 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream piers, brick, windows with grey-green frames, cornice, sign band, shop windows",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only; Planning and zoning packet of Macon-Bibb County of August 2026",
        },
        Evidence {
            what: "The bar: red walls, long bar of dark wood with grey boards, booths with buttoned leather, tables, counters with stools round posts, kitchen with steel tables and hood, toilets at the back",
            known: Known::Seen,
            from: "Sketch and photos in a county packet of August 2026",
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
            what: "The sizes of its rooms, as the sketch is not to scale. The floors above are left out",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(144.0, 180.0));

pub static HOME: Home = Home {
    at: [148.40, 165.40, 180.0],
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
        Part::new([0.0, 0.0, 9.3, 14.0], 16.9, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 14.0, 9.3, 28.7], 15.7, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [0.0, 9.3], [-0.3, 4.9], 0.05, C(0xe8dfc9)),
        Skin(On::Front(0.0), [0.75, 8.55], [4.0, 4.95], 0.09, C(0x5d7389)),
        Skin(On::Front(0.0), [0.0, 9.3], [5.1, 10.9], 0.04, C(0xe9e4d8)),
        Skin(On::Front(0.0), [0.0, 9.3], [14.4, 16.1], 0.05, C(0xe9e4d8)),
        Skin(On::Front(0.0), [0.6, 8.7], [14.75, 15.75], 0.08, C(0x6f8076)),
    ],
    lumps: &[
        ([-0.02, -0.45, 9.32, 0.0], 16.4, 16.9, C(0x6f8076)),
        ([-0.02, -0.3, 9.32, 0.0], 16.1, 16.4, C(0xe9e4d8)),
        ([0.6, -0.3, 8.7, 0.0], 4.95, 5.25, C(0x8a937f)),
        ([0.4, -0.25, 8.9, 0.0], 10.7, 10.95, C(0xe9e4d8)),
        ([0.0, -0.24, 0.75, 0.0], -0.3, 16.4, C(0xe9e4d8)),
        ([8.55, -0.24, 9.3, 0.0], -0.3, 16.4, C(0xe9e4d8)),
        ([0.1, -0.5, 0.65, 0.1], 16.9, 17.9, C(0xd9d4c6)),
        ([8.65, -0.5, 9.2, 0.1], 16.9, 17.9, C(0xd9d4c6)),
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
    ],

    signs: &[Plate {
        on: On::Front(0.0),
        at: [4.65, 4.42],
        text: "GOLDEN MARBLE CAFE",
        dot: 0.034,
        mat: Mat::Yellow,
        board: Plank::None,
    }],
    units: &[([3.0, 20.0], 15.8), ([5.0, 20.0], 15.8)],
    walls: &[(
        On::Front(0.0),
        &[
            sash(&[2.1, 4.65, 7.2], 0.62, [11.6, 13.9]).panes([2, 2]),
            hole(Kind::Fixed([3, 2]), &[2.6, 6.7], 1.75, [6.6, 9.6]),
            hole(Kind::Fixed([1, 1]), &[1.8, 3.2], 0.66, [0.6, 3.6]),
            hole(Kind::Shop, &[4.65], 0.7, [0.0, 2.35]),
            hole(Kind::Fixed([1, 1]), &[6.1, 7.5], 0.66, [0.6, 3.6]),
        ],
    )],
    envelope: Some(&INSIDE),
    yard: Yard {
        lot: &[[139.6, 166.0], [149.0, 166.0], [149.0, 194.6], [139.6, 194.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "cherry_st_518",
    storeys: &[[0.0, 4.4]],
    trim: C(0x4a2f22),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 0.0, 9.3, 14.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 14.0, 3.6, 28.7],
        }, // hall
        Section {
            level: 0,
            plan: [3.6, 14.0, 9.3, 22.4],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.6, 22.4, 9.3, 25.0],
        }, // half
        Section {
            level: 0,
            plan: [3.6, 25.0, 9.3, 28.7],
        }, // half
    ],
};
