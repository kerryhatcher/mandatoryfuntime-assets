//! 878 Tatnall St: a new house in an old style: deep blue boards, ochre posts and rails, a small dormer, and a long ramp at its side.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0430"],
    address: "878 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, base, porch, posts, rails, steps, windows, door and dormer",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025 and 2026, looked at only",
        },
        Evidence {
            what: "Its height: it is newer than the lidar",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Plank floors, grey walls, ceiling fans, brown kitchen cupboards, a laundry, a walk-in shower and a bath with a tub",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show most of the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1093.3, 1030.7));

pub static HOME: Home = Home {
    at: [-1101.61, 1026.03, 77.0],
    floor: 26.75,
    coat: Coat {
        wall: C(0x2c4a86),
        boards: Some(0.14),
        base: C(0xcabfae),
        trim: C(0xb98a3a),
        shutter: C(0x2a302e),
        roof: C(0x3f4247),
        door: C(0x5a2f22),
    },
    parts: &[
        Part::new([1.2, 1.9, 11.0, 12.4], 2.98, 0.02, Crown::Bare),
        Part::new([1.2, -0.4, 11.0, 12.4], 3.0, 0.35, Crown::Hip(5.8)).on(2.6),
        Part::new([0.0, 7.0, 1.2, 12.4], 2.8, 0.12, Crown::Flat(0.0)),
        Part::new([5.3, 1.2, 6.9, 4.4], 4.7, 0.2, Crown::Deep(5.6)).on(3.6),
    ],
    walls: &[
        (On::Front(1.9), &[hole(Kind::Glazed, &[6.7], 0.48, [0.0, 2.15])]),
        (
            On::Back(12.4),
            &[
                hole(Kind::Glazed, &[6.1], 0.45, [0.0, 2.1]),
                sash(&[2.83, 9.37], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(1.2), &[sash(&[3.15, 5.65], 0.46, [0.65, 2.55])]),
        (On::Right(11.0), &[sash(&[3.65, 7.15, 10.65], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[8.35, 11.05], 0.46, [0.65, 2.45])]),
        (On::Front(1.9), &[sash(&[4.4, 9.0], 0.42, [0.5, 2.3])]),
    ],
    porches: &[
        Porch {
            deck: [1.2, -0.4, 11.0, 1.9],
            y: [-0.06, 2.6],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.14),
            posts: &[
                [1.5, -0.1],
                [4.57, -0.1],
                [5.65, -0.1],
                [7.75, -0.1],
                [10.7, -0.1],
                [1.5, 1.8],
                [10.7, 1.8],
            ],
            rails: &[
                &[[1.7, -0.1], [4.37, -0.1]],
                &[[4.77, -0.1], [5.45, -0.1]],
                &[[7.95, -0.1], [10.5, -0.1]],
                &[[1.5, 0.1], [1.5, 1.6]],
                &[[10.7, 0.1], [10.7, 1.6]],
            ],
            steps: &[([6.7, -0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.3, 12.4, 6.9, 13.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.1, 13.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-1.4, -3.2], [-0.2, -3.2], [-0.2, 6.6], [-1.4, 6.6]])],
        trees: &[[-1085.5, 1034.0, 4.4, 13.8]],
        lot: &[
            [-1084.2, 1022.2],
            [-1100.8, 1025.0],
            [-1098.7, 1036.6],
            [-1081.9, 1034.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "tatnall_st_878",
    storeys: &[[0.0, 2.57]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.45, 1.9, 7.65, 12.4],
        }, // hall
        Section {
            level: 0,
            plan: [1.2, 1.9, 5.45, 6.32],
        }, // living
        Section {
            level: 0,
            plan: [1.2, 6.32, 5.45, 9.27],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.2, 9.27, 5.45, 12.4],
        }, // bed
        Section {
            level: 0,
            plan: [7.65, 1.9, 11.0, 6.14],
        }, // dining
        Section {
            level: 0,
            plan: [7.65, 6.14, 11.0, 8.36],
        }, // bath
        Section {
            level: 0,
            plan: [7.65, 8.36, 11.0, 12.4],
        }, // bed
    ],
};
