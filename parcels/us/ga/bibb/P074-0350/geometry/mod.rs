//! 1581 Oglethorpe St: a plain house of 1920 in olive yellow boards with end walls that go up over the roof in steps, one storey to the street and two behind, where it is green. It is let in two parts.
//!
//! Sources are in `notes/oglethorpe-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0350"],
    address: "1581 Oglethorpe St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, stepped end walls, door with an oval glass, small windows, cracked walk, bay to the west, green back with its door and coolers in the windows",
            known: Known::Seen,
            from: "Photos of a sales listing, looked at only",
        },
        Evidence {
            what: "Tiled and plank floors, grey panelled walls and plain kitchens",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show several of the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1349.7, 1235.3));

pub static HOME: Home = Home {
    at: [-1356.19, 1243.32, -0.5],
    floor: 28.22,
    coat: Coat {
        wall: C(0xb3a43a),
        boards: Some(0.14),
        base: C(0xa9a49a),
        trim: C(0xeeebdf),
        shutter: C(0x2a302e),
        roof: C(0x4e4a47),
        door: C(0xe9e8e2),
    },
    parts: &[
        Part::new([2.05, 0.0, 10.7, 17.9], 3.0, 0.2, Crown::Deep(5.4)),
        Part::new([1.0, 3.7, 2.05, 12.7], 2.6, 0.12, Crown::Flat(0.0)),
        Part::new([2.05, -0.02, 10.7, 5.0], 3.0, 0.2, Crown::Wide(4.9)).on(2.8),
    ],
    // The end walls that go up over the roof in steps.
    lumps: &[
        ([1.98, 0.2, 2.18, 4.8], 2.9, 4.0, C(0xb3a43a)),
        ([1.98, 1.5, 2.18, 3.5], 4.0, 5.2, C(0xb3a43a)),
        ([10.57, 0.2, 10.77, 4.8], 2.9, 4.0, C(0xb3a43a)),
        ([10.57, 1.5, 10.77, 3.5], 4.0, 5.2, C(0xb3a43a)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15]),
                sash(&[6.38], 0.36, [3.35, 4.32]),
            ],
        ),
        (
            On::Back(17.9),
            &[
                hole(Kind::Glazed, &[6.37], 0.45, [0.0, 2.1]),
                sash(&[3.49, 9.26], 0.46, [0.65, 2.55]),
                sash(&[6.38], 0.36, [3.35, 4.32]),
            ],
        ),
        (On::Left(2.05), &[sash(&[1.8, 13.92, 16.57], 0.46, [0.65, 2.55])]),
        (
            On::Right(10.7),
            &[sash(&[1.49, 4.47, 7.46, 10.44, 13.42, 16.41], 0.46, [0.65, 2.55])],
        ),
        (On::Left(1.0), &[sash(&[5.2, 8.2, 11.2], 0.42, [0.65, 2.25])]),
        (On::Front(0.0), &[sash(&[3.7, 9.1], 0.42, [1.1, 2.1]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [5.6, -1.1, 7.2, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.4, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.57, 17.9, 7.17, 19.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.37, 19.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.4, -1.5], [6.4, -9.65]], 1.4)],
        coolers: &[[12.2, 7.4]],
        trees: &[[-1343.5, 1214.0, 7.0, 9.7], [-1342.5, 1231.0, 2.0, 4.2]],
        lot: &[
            [-1340.5, 1205.4],
            [-1355.6, 1205.7],
            [-1355.2, 1247.6],
            [-1340.6, 1247.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "oglethorpe_st_1581",
    storeys: &[[0.0, 2.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.45, 0.0, 7.35, 17.9],
        }, // hall
        Section {
            level: 0,
            plan: [2.05, 0.0, 5.45, 6.68],
        }, // living
        Section {
            level: 0,
            plan: [2.05, 6.68, 5.45, 12.02],
        }, // bed
        Section {
            level: 0,
            plan: [2.05, 12.02, 5.45, 14.96],
        }, // bath
        Section {
            level: 0,
            plan: [2.05, 14.96, 5.45, 17.9],
        }, // bath
        Section {
            level: 0,
            plan: [7.35, 0.0, 10.7, 5.97],
        }, // dining
        Section {
            level: 0,
            plan: [7.35, 5.97, 10.7, 12.22],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.35, 12.22, 10.7, 17.9],
        }, // bed
    ],
};
