//! 1136 Linden Avenue: a tall tan house of 1900, now flats, with two gabled wings of screened porches in front, one on the other.
//!
//! Sources are in `notes/linden-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0379"],
    address: "1136 Linden Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tan boards, cream trim, gables with a small vent, three round arches over a wide arch in each wing, green panels under the screens, green door under a pediment between eight-sided windows, brick steps, flagstone walk, clipped shrubs",
            known: Known::Seen,
            from: "Photo in a packet of the planning commission of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of a flat on the ground floor, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1341.8, 1335.2));

pub static HOME: Home = Home {
    at: [-1351.90, 1327.27, 89.5],
    floor: 32.49,
    coat: Coat {
        wall: C(0xbfb197),
        boards: Some(0.14),
        base: C(0x8a4a38),
        trim: C(0xefe8d4),
        shutter: C(0x2a302e),
        roof: C(0xc9cac6),
        door: C(0x25463c),
    },
    parts: &[
        Part::new([0.0, 2.76, 14.92, 16.2], 6.7, 0.35, Crown::Hip(11.4)),
        Part::new([3.9, 16.2, 14.92, 18.3], 6.7, 0.12, Crown::Flat(0.0)),
        Part::new([0.47, 0.0, 5.16, 2.76], 6.5, 0.35, Crown::Deep(9.2)),
        Part::new([10.0, 0.0, 14.92, 2.76], 6.7, 0.35, Crown::Deep(9.6)),
    ],
    walls: &[
        (
            On::Front(2.76),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[7.5], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Back(16.2),
            &[sash(&[1.9], 0.46, [0.65, 2.55]), sash(&[1.9], 0.46, [4.1, 5.85])],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.44, 7.8, 11.16, 14.52], 0.46, [0.65, 2.55]),
                sash(&[4.44, 7.8, 11.16, 14.52], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Right(14.92),
            &[
                sash(&[4.44, 7.8, 11.16, 14.52], 0.46, [0.65, 2.55]),
                sash(&[4.44, 7.8, 11.16, 14.52], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Back(18.3),
            &[
                hole(Kind::Glazed, &[10.79], 0.45, [0.0, 2.1]),
                sash(&[5.28, 8.03, 13.54], 0.46, [0.65, 2.55]),
                sash(&[5.28, 8.03, 10.79, 13.54], 0.46, [4.1, 5.85]),
            ],
        ),
        (
            On::Left(3.9),
            &[sash(&[17.25], 0.46, [0.65, 2.55]), sash(&[17.25], 0.46, [4.1, 5.85])],
        ),
        (
            On::Right(14.92),
            &[sash(&[17.25], 0.46, [0.65, 2.55]), sash(&[17.25], 0.46, [4.1, 5.85])],
        ),
        (On::Front(0.0), &[sash(&[2.81], 0.36, [6.85, 7.95])]),
        (On::Back(2.76), &[sash(&[2.81], 0.36, [6.85, 7.95])]),
        (
            On::Left(0.47),
            &[sash(&[1.38], 0.46, [0.65, 2.55]), sash(&[1.38], 0.46, [4.0, 5.75])],
        ),
        (
            On::Right(5.16),
            &[sash(&[1.38], 0.46, [0.65, 2.55]), sash(&[1.38], 0.46, [4.0, 5.75])],
        ),
        (On::Front(0.0), &[sash(&[12.46], 0.36, [7.05, 8.15])]),
        (On::Back(2.76), &[sash(&[12.46], 0.36, [7.05, 8.15])]),
        (
            On::Left(10.0),
            &[sash(&[1.38], 0.46, [0.65, 2.55]), sash(&[1.38], 0.46, [4.1, 5.85])],
        ),
        (
            On::Right(14.92),
            &[sash(&[1.38], 0.46, [0.65, 2.55]), sash(&[1.38], 0.46, [4.1, 5.85])],
        ),
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([1, 1]), &[2.8, 12.46], 1.6, [0.35, 2.75]).head(Head::Hood),
                hole(Kind::Arched(1), &[1.6, 2.8, 4.0, 11.2, 12.46, 13.7], 0.45, [4.0, 5.3]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [6.8, 1.66, 8.4, 2.76],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.6, 1.66], On::Front(0.0), 1.4, Mat::RedBrick)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.99, 18.3, 11.59, 19.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.79, 19.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, 1.26], [7.6, -3.39]], 1.4)],
        shrubs: &[
            ([5.9, 1.9], 0.5, 0.9, Mat::DarkLeaf),
            ([9.3, 1.9], 0.5, 0.9, Mat::DarkLeaf),
            ([1.2, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([2.8, -0.8], 0.6, 0.9, Mat::DarkLeaf),
            ([11.2, -0.8], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[[-1350.5, 1336.4, 2.0, 17.2], [-1355.5, 1331.0, 3.5, 6.1]],
        lot: &[
            [-1330.7, 1325.0],
            [-1356.3, 1324.7],
            [-1356.1, 1342.8],
            [-1330.1, 1343.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "linden_ave_1136",
    storeys: &[[0.0, 3.2], [3.55, 6.25]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.4, 2.76, 8.8, 16.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 2.76, 6.4, 7.07],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 7.07, 6.4, 10.51],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.0, 10.51, 6.4, 12.75],
        }, // bath
        Section {
            level: 0,
            plan: [0.0, 12.75, 6.4, 16.2],
        }, // bed
        Section {
            level: 0,
            plan: [8.8, 2.76, 14.92, 7.07],
        }, // living
        Section {
            level: 0,
            plan: [8.8, 7.07, 14.92, 10.51],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.8, 10.51, 14.92, 12.75],
        }, // bath
        Section {
            level: 0,
            plan: [8.8, 12.75, 14.92, 16.2],
        }, // bed
        Section {
            level: 0,
            plan: [3.9, 16.2, 14.92, 18.3],
        }, // bed
        Section {
            level: 0,
            plan: [10.0, 0.0, 14.92, 2.76],
        }, // bed
        Section {
            level: 0,
            plan: [0.47, 0.0, 5.16, 2.76],
        }, // store
        Section {
            level: 1,
            plan: [6.4, 2.76, 8.8, 14.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 2.76, 6.4, 7.07],
        }, // living
        Section {
            level: 1,
            plan: [0.0, 7.07, 6.4, 10.51],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.0, 10.51, 6.4, 12.75],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 12.75, 6.4, 16.2],
        }, // bed
        Section {
            level: 1,
            plan: [8.8, 2.76, 14.92, 7.07],
        }, // living
        Section {
            level: 1,
            plan: [8.8, 7.07, 14.92, 10.51],
        }, // kitchen
        Section {
            level: 1,
            plan: [8.8, 10.51, 14.92, 12.75],
        }, // bath
        Section {
            level: 1,
            plan: [8.8, 12.75, 14.92, 16.2],
        }, // bed
        Section {
            level: 1,
            plan: [10.0, 0.0, 14.92, 2.76],
        }, // bed
        Section {
            level: 1,
            plan: [0.47, 0.0, 5.16, 2.76],
        }, // bed
        Section {
            level: 1,
            plan: [6.4, 14.0, 8.8, 16.2],
        }, // store
    ],
};
