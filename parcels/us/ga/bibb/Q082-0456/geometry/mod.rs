//! 1080 Third St: SoPop Studios, a long brick store house of about 1940 made into offices and rooms to share for work, with a loading dock under a roof along its car park and brick bays without a roof on the other side.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q082-0456"],
    address: "1080 Third St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark red brick, ribbed grey sheets in the gable, metal roof with a brown edge, dock with its roof on steel, short stairs with black rails, white roll-up doors, glazed doors and windows of many panes, red roof on the tower",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Offices and shared rooms for work inside",
            known: Known::Seen,
            from: "List of the preservation awards of 2026 of the Historic Macon Foundation",
        },
        Evidence {
            what: "Which opening is where along the dock; the layout of the rooms",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "How the rooms are laid out and what stands in them: only that there are private offices and shared rooms for work is known; the tower and the open bays are shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(245.0, 1175.0));

pub static HOME: Home = Home {
    at: [215.40, 1174.90, 69.8],
    floor: 3.15,
    coat: Coat {
        wall: C(0x6d3630),
        boards: None,
        base: C(0x5f2f2a),
        trim: C(0xe9e8e3),
        shutter: C(0x2a302e),
        roof: C(0xb9bfc4),
        door: C(0xe9e8e3),
    },
    parts: &[
        Part::new([0.0, 2.88, 20.5, 58.5], 4.2, 0.0, Crown::Deep(7.2)),
        Part::new([27.45, 2.74, 32.76, 17.43], 6.2, 0.0, Crown::Hip(8.6)),
        Part::new([20.5, 2.74, 27.45, 17.43], 3.4, 0.0, Crown::Flat(0.0)),
        Part::new([20.5, 30.3, 28.3, 40.2], 3.2, 0.0, Crown::Flat(0.0)),
    ],
    skins: &[Skin(On::Front(2.88), [0.0, 20.5], [4.0, 4.2], 0.05, C(0x5a4634))],
    lumps: &[],
    walls: &[
        (
            On::Left(0.0),
            &[
                hole(Kind::Garage, &[12.0, 24.0, 38.0], 1.5, [0.0, 3.0]),
                hole(Kind::Glazed, &[7.2], 0.9, [0.0, 2.3]),
                hole(Kind::Glazed, &[18.4], 0.9, [0.0, 2.3]),
                hole(Kind::Glazed, &[31.0], 0.9, [0.0, 2.3]),
                hole(Kind::Glazed, &[46.0], 0.9, [0.0, 2.3]),
                hole(
                    Kind::Fixed([4, 4]),
                    &[15.4, 21.2, 29.0, 33.0, 42.3, 49.6, 54.4],
                    1.0,
                    [0.9, 2.9],
                ),
            ],
        ),
        (
            On::Right(20.5),
            &[hole(
                Kind::Fixed([4, 4]),
                &[19.2, 25.2, 45.7, 51.0, 56.0],
                1.0,
                [1.0, 2.8],
            )],
        ),
        (
            On::Front(2.74),
            &[
                hole(Kind::Fixed([3, 3]), &[30.1], 0.9, [1.0, 2.8]),
                hole(Kind::Fixed([3, 2]), &[30.1], 0.7, [4.2, 5.6]),
            ],
        ),
        (
            On::Back(58.5),
            &[
                hole(Kind::Door, &[10.2], 0.5, [0.0, 2.1]),
                hole(Kind::Fixed([4, 4]), &[5.0, 15.4], 1.0, [1.0, 2.8]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [-3.6, 3.4, -0.02, 57.5],
        y: [-0.05, 3.55],
        beam: 0.25,
        over: 0.35,
        roof: Crown::Shed(On::Right(0.0), 4.1),
        post: Post::Square(0.09),
        posts: &[
            [-3.4, 4.0],
            [-3.4, 8.4],
            [-3.4, 12.8],
            [-3.4, 17.2],
            [-3.4, 21.6],
            [-3.4, 26.0],
            [-3.4, 30.4],
            [-3.4, 34.8],
            [-3.4, 39.2],
            [-3.4, 43.6],
            [-3.4, 48.0],
            [-3.4, 52.4],
        ],
        steps: &[
            ([-3.6, 9.4], On::Left(0.0), 1.4, Mat::Concrete),
            ([-3.6, 34.4], On::Left(0.0), 1.4, Mat::Concrete),
        ],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    envelope: Some(&INSIDE),
    yard: Yard { ..Yard::EMPTY },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "3rd_st_1080",
    storeys: &[[0.0, 3.9]],
    trim: C(0x2d2f32),
    rooms: &[
        Section {
            level: 0,
            plan: [0.0, 2.88, 7.0, 10.2],
        }, // hall
        Section {
            level: 0,
            plan: [7.0, 2.88, 13.0, 10.2],
        }, // waiting
        Section {
            level: 0,
            plan: [13.0, 2.88, 20.5, 10.2],
        }, // office
        Section {
            level: 0,
            plan: [9.4, 10.2, 11.4, 58.5],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 10.2, 9.4, 27.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 41.0, 9.4, 58.5],
        }, // hall
        Section {
            level: 0,
            plan: [11.4, 10.2, 20.5, 16.2],
        }, // office
        Section {
            level: 0,
            plan: [11.4, 16.2, 20.5, 22.2],
        }, // office
        Section {
            level: 0,
            plan: [11.4, 22.2, 20.5, 28.2],
        }, // office
        Section {
            level: 0,
            plan: [11.4, 28.2, 20.5, 34.2],
        }, // office
        Section {
            level: 0,
            plan: [11.4, 34.2, 20.5, 38.6],
        }, // half
        Section {
            level: 0,
            plan: [11.4, 38.6, 20.5, 43.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [11.4, 43.0, 20.5, 48.4],
        }, // office
        Section {
            level: 0,
            plan: [11.4, 48.4, 20.5, 53.6],
        }, // office
        Section {
            level: 0,
            plan: [11.4, 53.6, 20.5, 58.5],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 27.6, 9.4, 34.4],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 34.4, 9.4, 41.0],
        }, // office
    ],
};
