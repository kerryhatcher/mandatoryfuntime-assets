//! 910 Tatnall St: a tall corner house of 1900 in white boards with dark green sashes, a white porch with a pale blue ceiling, a picket fence and a pergola for a gate.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0468"],
    address: "910 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, brick base, porch, door, windows, back wing, deck, shed, fences, pergola and beds",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025 and 2026, looked at only",
        },
        Evidence {
            what: "Pine floors, high ceilings, sliding doors with glass, an open stair with a turned rail, several mantels, a kitchen with an island and a pink bath with a claw-foot tub",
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

crate::home_detail!(Vec2::new(-1074.2, 1085.7));

pub static HOME: Home = Home {
    at: [-1085.10, 1080.80, 90.5],
    floor: 29.98,
    coat: Coat {
        wall: C(0xf3f2ee),
        boards: Some(0.14),
        base: C(0x9a4f3c),
        trim: C(0x1f5a44),
        shutter: C(0x2a302e),
        roof: C(0x5c5d5e),
        door: C(0x1f5a44),
    },
    parts: &[
        Part::new([0.3, 2.9, 8.1, 13.6], 6.9, 0.35, Crown::Hip(10.0)),
        Part::new([0.3, 13.6, 8.1, 17.3], 3.6, 0.35, Crown::Hip(5.6)),
    ],
    walls: &[
        (On::Front(2.9), &[hole(Kind::Glazed, &[6.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.6),
            &[sash(&[1.6, 4.2, 6.8], 0.46, [4.2, 6.15]).panes([2, 1])],
        ),
        (
            On::Left(0.3),
            &[
                sash(&[4.68, 8.25, 11.82], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.68, 8.25, 11.82], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Right(8.1),
            &[
                sash(&[4.68, 8.25, 11.82], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.68, 8.25, 11.82], 0.46, [4.2, 6.15]).panes([2, 1]),
            ],
        ),
        (
            On::Back(17.3),
            &[
                hole(Kind::Glazed, &[4.2], 0.45, [0.0, 2.1]),
                sash(&[1.6, 6.8], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (On::Left(0.3), &[sash(&[15.45], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (On::Right(8.1), &[sash(&[15.45], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Front(2.9),
            &[
                sash(&[1.9, 3.9], 0.5, [0.4, 2.6]).panes([2, 1]),
                sash(&[1.9, 3.9, 6.4], 0.5, [4.1, 6.1]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.4, 8.1, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[0.6, 0.7], [3.0, 0.7], [5.4, 0.7], [7.8, 0.7], [0.6, 2.8], [7.8, 2.8]],
            rails: &[
                &[[0.8, 0.7], [2.8, 0.7]],
                &[[3.2, 0.7], [5.2, 0.7]],
                &[[0.6, 0.9], [0.6, 2.6]],
                &[[7.8, 0.9], [7.8, 2.6]],
            ],
            steps: &[([6.4, 0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.4, 17.3, 5.0, 18.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.2, 18.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.4, 17.3, 8.1, 20.4],
            y: [-0.12, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.2, 20.4], On::Back(0.0), 1.2, Mat::Concrete)],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[[0.4, -1.5], [5.2, -1.5], [5.2, 0.2], [0.4, 0.2]]],
        paths: &[(Mat::RedPaver, &[[6.4, -1.1], [6.4, -5.5]], 1.4)],
        shrubs: &[
            ([4.8, -0.6], 0.55, 1.3, Mat::DarkLeaf),
            ([1.0, -0.7], 0.4, 0.5, Mat::DarkLeaf),
            ([2.0, -0.8], 0.4, 0.5, Mat::DarkLeaf),
            ([3.0, -0.7], 0.4, 0.5, Mat::DarkLeaf),
        ],
        coolers: &[[9.0, 10.1], [9.0, 11.3]],
        trees: &[[-1088.5, 1085.5, 2.0, 14.7], [-1062.0, 1085.0, 3.5, 6.1]],
        lot: &[
            [-1051.7, 1075.5],
            [-1090.1, 1082.6],
            [-1090.0, 1090.8],
            [-1051.8, 1089.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "tatnall_st_910",
    storeys: &[[0.0, 3.3], [3.65, 6.35]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.2, 2.9, 8.1, 13.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.3, 2.9, 5.2, 7.08],
        }, // living
        Section {
            level: 0,
            plan: [0.3, 7.08, 5.2, 10.59],
        }, // dining
        Section {
            level: 0,
            plan: [0.3, 10.59, 5.2, 13.6],
        }, // study
        Section {
            level: 0,
            plan: [2.6, 13.6, 8.1, 17.3],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.3, 13.6, 2.6, 17.3],
        }, // laundry
        Section {
            level: 1,
            plan: [5.2, 2.9, 8.1, 11.15],
        }, // landing
        Section {
            level: 1,
            plan: [0.3, 2.9, 5.2, 5.57],
        }, // bed
        Section {
            level: 1,
            plan: [0.3, 5.57, 5.2, 8.9],
        }, // bed
        Section {
            level: 1,
            plan: [0.3, 8.9, 5.2, 10.93],
        }, // bed
        Section {
            level: 1,
            plan: [0.3, 10.93, 5.2, 13.6],
        }, // bed
        Section {
            level: 1,
            plan: [5.2, 11.15, 8.1, 13.6],
        }, // bath
    ],
};
