//! 928 Magnolia St: a narrow deep house of about 1900 in four flats, with a ridged roof, two brick chimneys and a pale flat roof over its porch.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0294"],
    address: "928 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of four flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-555.8, 238.4));

pub static HOME: Home = Home {
    at: [-554.12, 226.04, 171.6],
    floor: 15.42,
    coat: Coat {
        wall: C(0xe3dfd3),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x54575b),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.4, 3.3, 9.1, 21.3], 6.6, 0.35, Crown::Deep(10.4))],
    walls: &[
        (
            On::Front(3.3),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[1.85, 7.65], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[8.35], 0.46, [4.05, 5.8]).panes([2, 1]),
                sash(&[4.75], 0.36, [6.95, 8.05]).panes([2, 1]),
            ],
        ),
        (
            On::Back(21.3),
            &[
                hole(Kind::Glazed, &[4.75], 0.45, [0.0, 2.1]),
                sash(&[1.85, 7.65], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[1.85, 4.75, 7.65], 0.46, [4.05, 5.8]).panes([2, 1]),
                sash(&[4.75], 0.36, [6.95, 8.05]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[4.8, 7.8, 10.8, 13.8, 16.8, 19.8], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.8, 7.8, 10.8, 13.8, 16.8, 19.8], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.1),
            &[
                sash(&[4.8, 7.8, 10.8, 13.8, 16.8, 19.8], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[4.8, 7.8, 10.8, 13.8, 16.8, 19.8], 0.46, [4.05, 5.8]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, 0.2, 7.6, 3.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[
                [0.4, 0.5],
                [2.7, 0.5],
                [4.55, 0.5],
                [6.65, 0.5],
                [7.3, 0.5],
                [0.4, 3.2],
                [7.3, 3.2],
            ],
            rails: &[
                &[[0.6, 0.5], [2.5, 0.5]],
                &[[2.9, 0.5], [4.35, 0.5]],
                &[[0.4, 0.7], [0.4, 3.0]],
                &[[7.3, 0.7], [7.3, 3.0]],
            ],
            steps: &[([5.6, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.95, 21.3, 5.55, 22.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.75, 22.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.4, 8.0],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.8, 18.6],
            half: [0.5, 0.4],
            top: 11.0,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.6, -1.3], [5.6, -5.7]], 1.4)],
        lot: &[
            [-547.8, 257.5],
            [-548.0, 255.9],
            [-552.0, 224.8],
            [-560.8, 230.3],
            [-556.2, 258.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_928",
    storeys: &[[0.0, 3.25], [3.6, 6.3]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.1, 3.3, 9.1, 21.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.4, 3.3, 4.1, 9.07],
        }, // living
        Section {
            level: 0,
            plan: [0.4, 9.07, 4.1, 14.45],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.4, 14.45, 4.1, 16.13],
        }, // bath
        Section {
            level: 0,
            plan: [0.4, 16.13, 4.1, 21.3],
        }, // bed
        Section {
            level: 1,
            plan: [4.05, 3.3, 9.1, 19.1],
        }, // landing
        Section {
            level: 1,
            plan: [0.4, 3.3, 4.05, 9.07],
        }, // living
        Section {
            level: 1,
            plan: [0.4, 9.07, 4.05, 14.45],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.4, 14.45, 4.05, 16.13],
        }, // bath
        Section {
            level: 1,
            plan: [0.4, 16.13, 4.05, 21.3],
        }, // bed
        Section {
            level: 1,
            plan: [4.05, 19.1, 9.1, 21.3],
        }, // store
    ],
};
