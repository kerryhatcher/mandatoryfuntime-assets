//! 315 Orange St: a pale house of two full storeys with a hipped roof with a flat top and panels for the sun, a brick chimney and a porch on white columns. A great conifer hides most of it from the street.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0013"],
    address: "315 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale walls, brick chimney, shuttered windows upstairs, white columns and rail, low brick wall, steps, hedge",
            known: Known::Seen,
            from: "Street pictures of June 2023, looked at only",
        },
        Evidence {
            what: "White edge of the porch, flat top of the roof, solar panels",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Where the door is",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 5 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-930.4, 7.2));

pub static HOME: Home = Home {
    at: [-917.98, 9.68, -106.4],
    floor: 42.26,
    coat: Coat {
        wall: C(0xe4e1d6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f4ee),
        shutter: C(0x2e3433),
        roof: C(0x8e9091),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new(
            [0.0, 3.2, 8.9, 21.3],
            7.2,
            0.35,
            Crown::Deck([2.2, 4.8, 5.4, 9.0], 10.2),
        ),
        Part::new([8.9, 3.0, 11.2, 14.5], 6.8, 0.35, Crown::Shed(On::Left(0.0), 7.4)),
    ],
    walls: &[
        (
            On::Front(3.2),
            &[
                hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15]),
                sash(&[1.48, 4.45], 0.46, [0.65, 2.75]).panes([1, 1]).shutters(),
            ],
        ),
        (
            On::Back(21.3),
            &[
                hole(Kind::Glazed, &[4.45], 0.45, [0.0, 2.1]),
                sash(&[1.48, 7.42], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.48, 4.45, 7.42], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[4.71, 7.73, 10.74, 13.76, 16.78, 19.79], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.71, 7.73, 10.74, 13.76, 16.78, 19.79], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Right(8.9),
            &[
                sash(&[16.12, 19.57], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[16.12, 19.57], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Front(3.0),
            &[sash(&[10.05], 0.46, [0.65, 2.55]).panes([1, 1]).shutters()],
        ),
        (
            On::Back(14.5),
            &[
                sash(&[10.05], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[10.05], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Right(11.2),
            &[
                sash(&[4.44, 7.31, 10.19, 13.06], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[4.44, 7.31, 10.19, 13.06], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.1, -1.0, 10.4, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Doric(0.14),
            posts: &[
                [0.4, -0.7],
                [2.82, -0.7],
                [5.25, -0.7],
                [6.35, -0.7],
                [8.45, -0.7],
                [10.1, -0.7],
                [0.4, 2.9],
                [10.1, 2.9],
            ],
            rails: &[
                &[[0.6, -0.7], [2.62, -0.7]],
                &[[3.02, -0.7], [5.05, -0.7]],
                &[[5.45, -0.7], [6.15, -0.7]],
                &[[8.65, -0.7], [9.9, -0.7]],
                &[[0.4, -0.5], [0.4, 2.7]],
                &[[10.1, -0.5], [10.1, 2.7]],
            ],
            steps: &[([7.4, -1.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.65, 21.3, 5.25, 22.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.45, 22.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [0.9, 8.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.0, 17.4],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Stone, &[[7.4, -2.5], [7.4, -6.4]], 1.4)],
        trees: &[
            [-943.0, 18.0, 4.0, 17.9],
            [-946.5, 14.0, 5.0, 17.6],
            [-958.0, 15.0, 6.0, 14.4],
            [-934.0, 17.5, 2.0, 12.8],
            [-929.5, 14.5, 1.5, 11.3],
        ],
        lot: &[
            [-917.3, -4.1],
            [-961.0, 7.8],
            [-959.4, 14.2],
            [-956.3, 24.2],
            [-912.8, 11.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_315",
    storeys: &[[0.0, 3.35], [3.7, 6.45]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.2, 3.2, 8.9, 21.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 3.2, 6.2, 8.39],
        }, // living
        Section {
            level: 0,
            plan: [0.0, 8.39, 6.2, 11.84],
        }, // dining
        Section {
            level: 0,
            plan: [0.0, 11.84, 6.2, 15.97],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.0, 15.97, 6.2, 17.54],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 17.54, 6.2, 21.3],
        }, // bed
        Section {
            level: 0,
            plan: [8.9, 3.0, 11.2, 14.5],
        }, // laundry
        Section {
            level: 1,
            plan: [6.2, 3.2, 8.9, 18.9],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 3.2, 6.2, 6.75],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 6.75, 6.2, 10.05],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 10.05, 6.2, 14.45],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 14.45, 6.2, 17.45],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 17.45, 6.2, 19.1],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 19.1, 6.2, 21.3],
        }, // bath
        Section {
            level: 1,
            plan: [6.2, 18.9, 8.9, 21.3],
        }, // bath
    ],
};
