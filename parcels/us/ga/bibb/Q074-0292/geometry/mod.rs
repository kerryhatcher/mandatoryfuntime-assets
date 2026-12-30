//! 912 Magnolia St: a house of 1880 with two like blocks side by side in front, each under a roof of its own with a chimney, and a large porch. It is parted into four flats.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0292"],
    address: "912 Magnolia St",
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
            what: "The rooms: a listing tells of four flats with wood floors, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-543.6, 227.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-535.2, 230.8));

pub static HOME: Home = Home {
    at: [-528.69, 220.69, 178.8],
    floor: 15.85,
    coat: Coat {
        wall: C(0xe6e2d4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x85878a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.8, 2.5, 7.6, 9.7], 7.6, 0.35, Crown::Hip(10.2)).brackets(),
        Part::new([8.4, 2.7, 15.2, 9.7], 7.6, 0.35, Crown::Hip(10.2)).brackets(),
        Part::new([0.8, 9.7, 13.1, 15.0], 6.4, 0.35, Crown::Shed(On::Front(0.0), 7.6)).brackets(),
        Part::new([4.2, 15.0, 13.1, 20.9], 3.0, 0.35, Crown::Shed(On::Front(0.0), 5.6)),
    ],
    walls: &[
        (On::Front(2.5), &[sash(&[2.5, 5.9], 0.46, [0.65, 2.75]).panes([2, 1])]),
        (
            On::Left(0.8),
            &[
                sash(&[4.3, 7.9], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.3, 7.9], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Right(7.6),
            &[
                sash(&[4.3, 7.9], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.3, 7.9], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[9.6], 0.48, [0.0, 2.15]),
                sash(&[13.5], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(9.7),
            &[
                sash(&[14.1], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[14.1], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Left(8.4),
            &[
                sash(&[4.45, 7.95], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.45, 7.95], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Right(15.2),
            &[
                sash(&[4.45, 7.95], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[4.45, 7.95], 0.46, [4.5, 6.45]).panes([2, 1]),
            ],
        ),
        (
            On::Back(15.0),
            &[
                sash(&[2.4], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[2.4], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[11.02, 13.68], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[11.02, 13.68], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Right(13.1),
            &[
                sash(&[11.02, 13.68], 0.46, [0.65, 2.55]).panes([2, 1]),
                sash(&[11.02, 13.68], 0.46, [3.95, 5.7]).panes([2, 1]),
            ],
        ),
        (
            On::Back(20.9),
            &[
                hole(Kind::Glazed, &[8.65], 0.45, [0.0, 2.1]),
                sash(&[5.68, 11.62], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (
            On::Left(4.2),
            &[sash(&[16.48, 19.42], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (
            On::Right(13.1),
            &[sash(&[16.48, 19.42], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.0, 15.2, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Square(0.12),
            posts: &[
                [1.1, 0.3],
                [3.86, 0.3],
                [6.62, 0.3],
                [9.38, 0.3],
                [12.14, 0.3],
                [14.9, 0.3],
                [14.9, 2.5],
            ],
            rails: &[
                &[[1.3, 0.3], [3.66, 0.3]],
                &[[4.06, 0.3], [6.42, 0.3]],
                &[[9.58, 0.3], [11.94, 0.3]],
                &[[12.34, 0.3], [14.7, 0.3]],
                &[[1.1, 0.5], [1.1, 2.3]],
                &[[14.9, 0.5], [14.9, 2.3]],
            ],
            steps: &[([8.0, 0.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.4, 2.6, 15.2, 2.7],
            y: [-0.06, 2.65],
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.85, 20.9, 9.45, 22.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.65, 22.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.2, 6.2],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.6, 6.2],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.0, -1.5], [8.0, -14.4]], 1.4)],
        trees: &[
            [-530.0, 212.0, 3.5, 8.4],
            [-531.0, 215.5, 3.0, 9.0],
            [-532.5, 242.5, 2.5, 4.9],
            [-530.5, 237.5, 2.0, 3.2],
        ],
        lot: &[
            [-527.2, 243.7],
            [-529.4, 211.2],
            [-529.4, 210.9],
            [-542.0, 218.7],
            [-539.5, 244.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_912",
    storeys: &[[0.0, 3.15], [3.5, 6.6]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.4, 2.7, 10.8, 9.7],
        }, // hall
        Section {
            level: 0,
            plan: [10.8, 2.7, 15.2, 6.59],
        }, // living
        Section {
            level: 0,
            plan: [10.8, 6.59, 15.2, 9.7],
        }, // bed
        Section {
            level: 0,
            plan: [0.8, 9.7, 13.1, 15.0],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.8, 2.5, 7.6, 9.7],
        }, // family
        Section {
            level: 1,
            plan: [8.4, 2.7, 10.8, 9.7],
        }, // landing
        Section {
            level: 1,
            plan: [10.8, 2.7, 15.2, 6.59],
        }, // living
        Section {
            level: 1,
            plan: [10.8, 6.59, 15.2, 9.7],
        }, // bed
    ],
};
