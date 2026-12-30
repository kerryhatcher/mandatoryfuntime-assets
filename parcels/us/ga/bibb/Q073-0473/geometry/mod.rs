//! 1012 Tatnall St: a blue-grey cottage of 1900 with a white fan in its front gable, a porch with scrolled brackets and a patterned rail, and two chimneys, now two flats.
//!
//! Sources are in `notes/tatnall-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0473"],
    address: "1012 Tatnall St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, gable with its fan, windows, porch, brackets, rail, steps, chimneys, back doors and decks",
            known: Known::Seen,
            from: "Photos of a sales listing of 2025 and 2026, looked at only",
        },
        Evidence {
            what: "Wood floors, grey walls, a white mantel, small kitchens and baths with beadboard",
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

crate::home_detail!(Vec2::new(-1075.4, 1171.5));

pub static HOME: Home = Home {
    at: [-1083.61, 1164.89, 89.7],
    floor: 34.32,
    coat: Coat {
        wall: C(0x66748c),
        boards: Some(0.14),
        base: C(0x3a4a63),
        trim: C(0xf1f0ec),
        shutter: C(0x2a302e),
        roof: C(0x3d4046),
        door: C(0x2a2c33),
    },
    parts: &[
        Part::new([0.1, 0.4, 4.9, 9.0], 3.5, 0.35, Crown::Deep(6.6)),
        Part::new([4.9, 3.0, 12.3, 12.6], 3.5, 0.35, Crown::Hip(7.7)),
        Part::new([0.1, 9.0, 4.9, 14.5], 3.4, 0.35, Crown::Deep(6.2)),
        Part::new([4.9, 12.6, 12.3, 14.5], 2.8, 0.35, Crown::Shed(On::Back(0.0), 3.4)),
    ],
    walls: &[
        (On::Back(9.0), &[sash(&[2.5], 0.36, [3.85, 4.95]).panes([3, 3])]),
        (
            On::Left(0.1),
            &[sash(&[1.83, 4.7, 7.57], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (On::Right(4.9), &[sash(&[1.6], 0.46, [0.65, 2.75]).panes([3, 3])]),
        (On::Front(3.0), &[hole(Kind::Glazed, &[6.1], 0.48, [0.0, 2.15])]),
        (
            On::Right(12.3),
            &[sash(&[4.6, 7.8, 11.0], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (On::Front(9.0), &[sash(&[2.5], 0.36, [3.75, 4.85]).panes([3, 3])]),
        (
            On::Back(14.5),
            &[
                sash(&[1.3, 3.7], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[2.5], 0.36, [3.75, 4.85]).panes([3, 3]),
            ],
        ),
        (
            On::Left(0.1),
            &[sash(&[10.38, 13.12], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (
            On::Back(14.5),
            &[
                hole(Kind::Glazed, &[10.45], 0.45, [0.0, 2.1]),
                sash(&[6.75], 0.46, [0.65, 2.45]).panes([3, 3]),
            ],
        ),
        (On::Right(12.3), &[sash(&[13.55], 0.46, [0.65, 2.45]).panes([3, 3])]),
        (
            On::Front(0.4),
            &[
                sash(&[2.0, 3.0], 0.44, [0.5, 2.6]).panes([3, 3]),
                hole(Kind::Arched(5), &[2.5], 0.55, [4.4, 5.0]),
            ],
        ),
        (On::Front(3.0), &[sash(&[8.6, 11.0], 0.44, [0.5, 2.6]).panes([3, 3])]),
    ],
    porches: &[
        Porch {
            deck: [4.9, 0.6, 12.3, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.1),
            posts: &[[5.2, 0.9], [7.47, 0.9], [9.73, 0.9], [12.0, 0.9], [12.0, 2.9]],
            rails: &[
                &[[7.67, 0.9], [9.53, 0.9]],
                &[[9.93, 0.9], [11.8, 0.9]],
                &[[12.0, 1.1], [12.0, 2.7]],
            ],
            steps: &[([6.1, 0.6], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.6, 14.5, 4.6, 18.2],
            y: [-0.12, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.6, 18.2], On::Back(0.0), 1.2, Mat::Concrete)],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.4, 14.5, 9.6, 18.2],
            y: [-0.12, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.5, 18.2], On::Back(0.0), 1.2, Mat::Concrete)],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.9, 7.6],
            half: [0.5, 0.4],
            top: 8.2,
            ink: C(0x8a4a3c),
        },
        Stack {
            at: [12.0, 7.7],
            half: [0.5, 0.4],
            top: 7.6,
            ink: C(0x8a4a3c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.1, -0.9], [6.1, -5.3]], 1.4)],
        trees: &[[-1050.0, 1175.5, 7.0, 18.9], [-1067.0, 1169.5, 1.5, 17.0]],
        lot: &[
            [-1048.7, 1164.7],
            [-1086.4, 1165.7],
            [-1086.1, 1180.8],
            [-1048.4, 1180.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "tatnall_st_1012",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.9, 3.0, 6.85, 12.6],
        }, // hall
        Section {
            level: 0,
            plan: [6.85, 3.0, 12.3, 6.08],
        }, // living
        Section {
            level: 0,
            plan: [6.85, 6.08, 12.3, 8.78],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.85, 8.78, 12.3, 10.14],
        }, // bath
        Section {
            level: 0,
            plan: [6.85, 10.14, 12.3, 12.6],
        }, // bed
        Section {
            level: 0,
            plan: [0.1, 0.4, 4.9, 9.0],
        }, // bed
        Section {
            level: 0,
            plan: [0.1, 9.0, 4.9, 14.5],
        }, // bed
    ],
};
