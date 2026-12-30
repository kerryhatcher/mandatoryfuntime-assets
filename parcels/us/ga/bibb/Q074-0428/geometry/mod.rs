//! 567 Plum St: the Fall Line Brewing Company, in brick buildings of 1918 and 1959 that were a stable and shop for horses and mules and then sold and mended cars: a narrow front on Plum Street, a wide hall with a gable roof behind it and a beer garden beside.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0428"],
    address: "567 Plum St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White painted brick with black boards on the side of the beer garden, turf, sails, fire pit, tables, chairs and strings of lights, iron fence",
            known: Known::Seen,
            from: "Photos of Visit Macon, looked at only",
        },
        Evidence {
            what: "Bare brick, roof trusses, beams of wood and ironwork inside, with a taproom",
            known: Known::Seen,
            from: "The page of Visit Macon and the brewery's own words",
        },
        Evidence {
            what: "The openings of every wall; the layout inside; the neighbour to the west, which stands in the same row",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Bare brick, roof trusses, beams of wood and ironwork in the taproom",
            known: Known::Seen,
            from: "The page of Visit Macon and the brewery's own words",
        },
        Evidence {
            what: "Where the bar, the tanks, the toilets and the walls between them are; the trusses under the roofs are left out, and the store at the back and the western neighbour are shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    // The map has its back twice.
    also: &[Vec2::new(82.2, 485.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(94.0, 440.0));

pub static HOME: Home = Home {
    at: [29.80, 492.30, 0.0],
    floor: -1.6,
    coat: Coat {
        wall: C(0xe4e1d8),
        boards: None,
        base: C(0xcfcbc1),
        trim: C(0x2a2b2d),
        shutter: C(0x2a302e),
        roof: C(0xc9c8c2),
        door: C(0x2a2b2d),
    },
    parts: &[
        Part::new([41.4, 0.0, 56.8, 20.0], 5.0, 0.0, Crown::Flat(0.0)),
        Part::new([41.4, 20.0, 56.8, 37.0], 5.2, 0.0, Crown::Flat(0.0)),
        Part::new([41.7, 37.0, 73.8, 56.4], 4.3, 0.0, Crown::Deep(7.4)),
        Part::new([41.6, 56.4, 73.2, 70.6], 8.1, 0.0, Crown::Flat(0.3)),
        Part::new([17.3, 0.0, 41.4, 9.9], 5.4, 0.0, Crown::Flat(0.0)).ink(C(0x8a5140)),
        Part::new([22.7, 9.9, 41.4, 20.2], 5.6, 0.0, Crown::Flat(0.0)).ink(C(0x8a5140)),
        Part::new([1.0, 20.2, 41.4, 36.9], 6.4, 0.0, Crown::Flat(0.0)).ink(C(0x8a5140)),
        Part::new([1.0, 36.9, 29.3, 42.6], 6.0, 0.0, Crown::Flat(0.0)).ink(C(0x8a5140)),
    ],
    skins: &[
        Skin(On::Right(56.8), [5.7, 6.7], [3.2, 4.4], 0.06, C(0x24262a)),
        Skin(On::Right(56.8), [10.1, 11.1], [3.2, 4.4], 0.06, C(0x24262a)),
        Skin(On::Right(56.8), [14.5, 15.5], [3.2, 4.4], 0.06, C(0x24262a)),
        Skin(On::Right(56.8), [21.1, 22.1], [3.2, 4.4], 0.06, C(0x24262a)),
        Skin(On::Right(56.8), [26.1, 27.1], [3.2, 4.4], 0.06, C(0x24262a)),
    ],
    lumps: &[
        ([41.4, -0.1, 56.8, 0.0], 4.7, 4.95, C(0xb9b4a9)),
        ([61.45, 19.55, 62.95, 21.05], -0.45, -0.02, C(0x6f6a63)),
        ([61.7, 19.8, 62.7, 20.8], -0.02, 0.02, C(0x2a2320)),
        ([63.7, 4.62, 65.5, 5.38], 0.22, 0.28, C(0x8a5f3c)),
        ([67.7, 4.62, 69.5, 5.38], 0.22, 0.28, C(0x8a5f3c)),
        ([63.7, 9.62, 65.5, 10.38], 0.22, 0.28, C(0x8a5f3c)),
        ([67.7, 9.62, 69.5, 10.38], 0.22, 0.28, C(0x8a5f3c)),
        ([63.7, 28.22, 65.5, 28.98], 0.22, 0.28, C(0x8a5f3c)),
        ([67.7, 28.22, 69.5, 28.98], 0.22, 0.28, C(0x8a5f3c)),
        ([63.7, 4.19, 65.5, 4.45], -0.08, -0.03, C(0x8a5f3c)),
        ([63.7, 5.55, 65.5, 5.81], -0.08, -0.03, C(0x8a5f3c)),
        ([67.7, 4.19, 69.5, 4.45], -0.08, -0.03, C(0x8a5f3c)),
        ([67.7, 5.55, 69.5, 5.81], -0.08, -0.03, C(0x8a5f3c)),
        ([63.7, 9.19, 65.5, 9.45], -0.08, -0.03, C(0x8a5f3c)),
        ([63.7, 10.55, 65.5, 10.81], -0.08, -0.03, C(0x8a5f3c)),
        ([67.7, 9.19, 69.5, 9.45], -0.08, -0.03, C(0x8a5f3c)),
        ([67.7, 10.55, 69.5, 10.81], -0.08, -0.03, C(0x8a5f3c)),
        ([63.7, 27.79, 65.5, 28.05], -0.08, -0.03, C(0x8a5f3c)),
        ([63.7, 29.15, 65.5, 29.41], -0.08, -0.03, C(0x8a5f3c)),
        ([67.7, 27.79, 69.5, 28.05], -0.08, -0.03, C(0x8a5f3c)),
        ([67.7, 29.15, 69.5, 29.41], -0.08, -0.03, C(0x8a5f3c)),
        ([63.94, 4.7, 64.06, 5.3], -0.5, 0.22, C(0x6d4a2e)),
        ([65.14, 4.7, 65.26, 5.3], -0.5, 0.22, C(0x6d4a2e)),
        ([67.94, 4.7, 68.06, 5.3], -0.5, 0.22, C(0x6d4a2e)),
        ([69.14, 4.7, 69.26, 5.3], -0.5, 0.22, C(0x6d4a2e)),
        ([63.94, 9.7, 64.06, 10.3], -0.5, 0.22, C(0x6d4a2e)),
        ([65.14, 9.7, 65.26, 10.3], -0.5, 0.22, C(0x6d4a2e)),
        ([67.94, 9.7, 68.06, 10.3], -0.5, 0.22, C(0x6d4a2e)),
        ([69.14, 9.7, 69.26, 10.3], -0.5, 0.22, C(0x6d4a2e)),
        ([63.94, 28.3, 64.06, 28.9], -0.5, 0.22, C(0x6d4a2e)),
        ([65.14, 28.3, 65.26, 28.9], -0.5, 0.22, C(0x6d4a2e)),
        ([67.94, 28.3, 68.06, 28.9], -0.5, 0.22, C(0x6d4a2e)),
        ([69.14, 28.3, 69.26, 28.9], -0.5, 0.22, C(0x6d4a2e)),
        ([59.87, 18.65, 60.53, 19.35], -0.5, -0.12, C(0x3f5a4a)),
        ([59.87, 21.25, 60.53, 21.95], -0.5, -0.12, C(0x3f5a4a)),
        ([63.97, 18.65, 64.63, 19.35], -0.5, -0.12, C(0x3f5a4a)),
        ([63.97, 21.25, 64.63, 21.95], -0.5, -0.12, C(0x3f5a4a)),
        ([61.87, 17.55, 62.53, 18.25], -0.5, -0.12, C(0x3f5a4a)),
        ([61.87, 22.35, 62.53, 23.05], -0.5, -0.12, C(0x3f5a4a)),
        ([60.35, 1.95, 60.45, 2.05], -0.6, 3.6, C(0x3a3b3d)),
        ([71.95, 1.95, 72.05, 2.05], -0.6, 3.6, C(0x3a3b3d)),
        ([60.35, 13.95, 60.45, 14.05], -0.6, 3.6, C(0x3a3b3d)),
        ([71.95, 13.95, 72.05, 14.05], -0.6, 3.6, C(0x3a3b3d)),
        ([60.35, 25.95, 60.45, 26.05], -0.6, 3.6, C(0x3a3b3d)),
        ([71.95, 25.95, 72.05, 26.05], -0.6, 3.6, C(0x3a3b3d)),
        ([60.35, 34.55, 60.45, 34.65], -0.6, 3.6, C(0x3a3b3d)),
        ([71.95, 34.55, 72.05, 34.65], -0.6, 3.6, C(0x3a3b3d)),
        ([60.6, 2.4, 71.8, 8.6], 3.3, 3.34, C(0x2b2c30)),
        ([60.6, 8.9, 71.8, 13.8], 3.05, 3.09, C(0x2b2c30)),
    ],
    signs: &[Plate {
        on: On::Front(0.0),
        at: [49.2, 4.05],
        text: "FALL LINE BREWING CO.",
        dot: 0.034,
        mat: Mat::Charcoal,
        board: Plank::None,
    }],
    units: &[
        ([46.0, 8.0], 5.1),
        ([46.0, 12.0], 5.1),
        ([52.0, 60.0], 8.4),
        ([60.0, 60.0], 8.4),
        ([66.0, 60.0], 8.4),
        ([52.0, 66.0], 8.4),
        ([60.0, 66.0], 8.4),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([3, 3]), &[43.6, 46.4], 1.1, [0.8, 3.2]),
                hole(Kind::Entrance, &[49.2], 0.55, [0.0, 2.3]),
                hole(Kind::Fixed([3, 3]), &[52.0, 54.8], 1.1, [0.8, 3.2]),
                hole(Kind::Fixed([4, 3]), &[20.0, 24.6, 34.0, 38.4], 1.4, [1.0, 3.2]),
                hole(Kind::Garage, &[29.3], 1.7, [0.0, 3.2]),
            ],
        ),
        (
            On::Right(56.8),
            &[
                hole(Kind::Fixed([3, 3]), &[4.0, 8.4, 12.8, 26.0, 29.6], 1.0, [0.9, 3.0]),
                hole(Kind::Garage, &[33.2], 1.5, [0.0, 3.0]),
                hole(Kind::Glazed, &[18.4], 0.8, [0.0, 2.3]),
            ],
        ),
        (
            On::Right(73.8),
            &[hole(Kind::Fixed([4, 3]), &[41.0, 46.6, 52.2], 1.2, [1.2, 3.2])],
        ),
        (
            On::Front(37.0),
            &[
                hole(Kind::Fixed([4, 3]), &[61.0, 69.0], 1.2, [1.2, 3.2]),
                hole(Kind::Glazed, &[65.0], 0.8, [0.0, 2.3]),
            ],
        ),
        (
            On::Back(70.6),
            &[
                hole(Kind::Garage, &[50.0, 64.0], 1.8, [0.0, 3.6]),
                hole(Kind::Fixed([4, 3]), &[44.4, 57.0, 70.0], 1.2, [3.9, 5.9]),
                hole(Kind::Door, &[57.0], 0.5, [0.0, 2.1]),
            ],
        ),
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (Mat::Green, &[[60.0, 0.6], [72.4, 0.6], [72.4, 36.4], [60.0, 36.4]]),
            (Mat::Concrete, &[[57.0, 0.2], [59.8, 0.2], [59.8, 36.6], [57.0, 36.6]]),
        ],
        fences: &[
            (&[[57.0, 0.3], [58.2, 0.3]], 1.5, Fence::Iron),
            (&[[59.8, 0.3], [72.6, 0.3], [72.6, 36.6]], 1.5, Fence::Iron),
        ],
        lot: &[
            [47.0, 421.0],
            [103.9, 421.0],
            [103.9, 492.4],
            [31.0, 492.4],
            [31.0, 449.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "plum_st_567",
    storeys: &[[0.0, 4.1]],
    trim: C(0x2a2b2d),
    rooms: &[
        Section {
            level: 0,
            plan: [41.4, 0.0, 56.8, 24.0],
        }, // hall
        Section {
            level: 0,
            plan: [41.4, 24.0, 45.0, 28.0],
        }, // half
        Section {
            level: 0,
            plan: [41.4, 28.0, 45.0, 32.0],
        }, // half
        Section {
            level: 0,
            plan: [45.0, 24.0, 47.0, 37.0],
        }, // hall
        Section {
            level: 0,
            plan: [47.0, 24.0, 56.8, 37.0],
        }, // hall
        Section {
            level: 0,
            plan: [41.4, 32.0, 45.0, 37.0],
        }, // store
        Section {
            level: 0,
            plan: [41.7, 37.0, 73.8, 56.4],
        }, // hall
    ],
};
