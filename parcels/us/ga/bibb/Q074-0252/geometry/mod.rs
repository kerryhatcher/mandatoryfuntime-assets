//! 423 Orange St: a grey-green house of 1903 with a tall gabled dormer that has a half-round slatted window, navy shutters, and a porch on pairs of square columns with a shingled gable at its left. It stands above a brick wall.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0252"],
    address: "423 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, shutters, dormer with its two windows and half-round slats, cornice, porch, paired columns on panelled pedestals, turned rail, gable over the porch, door with panes above, steps with iron rails, brick wall, bed, drive of cobbles",
            known: Known::Seen,
            from: "Photos of about 1980 and of 2023 in papers of the county's design review, looked at only",
        },
        Evidence {
            what: "The great oak in front was felled after 2023: the aerial photo of 2025 shows none",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 and a half baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-852.8, 255.8));

pub static HOME: Home = Home {
    at: [-842.85, 258.90, -106.0],
    floor: 29.59,
    coat: Coat {
        wall: C(0x8c9f8f),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf4f3ee),
        shutter: C(0x27304a),
        roof: C(0x85888a),
        door: C(0x5a3d28),
    },
    parts: &[
        Part::new([1.2, 2.1, 9.6, 16.3], 7.2, 0.35, Crown::Hip(11.0)).brackets(),
        Part::new([6.4, 16.3, 9.7, 21.5], 2.2, 0.35, Crown::Shed(On::Front(0.0), 3.0)),
        Part::new([3.2, 2.6, 6.4, 8.4], 9.2, 0.35, Crown::Deep(11.2)).on(7.0),
        Part::new([0.7, -0.6, 4.4, 2.0], 3.3, 0.25, Crown::Deep(4.7)).on(3.0),
    ],
    walls: &[
        (On::Front(2.1), &[hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(16.3),
            &[
                sash(&[2.45, 4.95], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.6, 5.4, 8.2], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.2),
            &[
                sash(&[3.52, 6.36, 9.2, 12.04, 14.88], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.52, 6.36, 9.2, 12.04, 14.88], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.6),
            &[
                sash(&[3.52, 6.36, 9.2, 12.04, 14.88], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.52, 6.36, 9.2, 12.04, 14.88], 0.46, [4.35, 6.3]).panes([1, 1]),
            ],
        ),
        (On::Back(21.5), &[hole(Kind::Glazed, &[8.05], 0.45, [0.0, 2.1])]),
        (On::Left(6.4), &[sash(&[17.6, 20.2], 0.42, [0.65, 1.85]).panes([1, 1])]),
        (On::Right(9.7), &[sash(&[17.6, 20.2], 0.42, [0.65, 1.85]).panes([1, 1])]),
        (
            On::Front(2.1),
            &[
                sash(&[2.8], 0.5, [0.4, 2.6]),
                sash(&[5.4], 0.6, [0.1, 2.6]),
                sash(&[2.6, 5.4, 8.2], 0.46, [4.2, 6.2]).shutters(),
            ],
        ),
        (
            On::Front(2.6),
            &[
                sash(&[4.1, 5.5], 0.42, [7.8, 8.8]).panes([4, 3]),
                hole(Kind::Arched(2), &[4.8], 0.55, [9.4, 9.45]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, -0.5, 9.9, 2.1],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Raised(0.14, 0.9),
            posts: &[
                [1.1, -0.2],
                [3.93, -0.2],
                [6.55, -0.2],
                [8.65, -0.2],
                [9.6, -0.2],
                [1.1, 2.0],
                [9.6, 2.0],
            ],
            rails: &[
                &[[1.3, -0.2], [3.73, -0.2]],
                &[[4.13, -0.2], [6.35, -0.2]],
                &[[8.85, -0.2], [9.4, -0.2]],
                &[[1.1, 0.0], [1.1, 1.8]],
                &[[9.6, 0.0], [9.6, 1.8]],
            ],
            steps: &[([7.6, -0.5], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.25, 21.5, 8.85, 22.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.05, 22.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.9, 6.2],
            half: [0.5, 0.4],
            top: 12.0,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.9, 12.4],
            half: [0.5, 0.4],
            top: 11.8,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[[1.0, -6.4], [6.2, -6.4], [6.2, -5.4], [1.0, -5.4]]],
        paved: &[(Mat::Cobble, &[[-2.4, -6.6], [0.2, -6.6], [0.2, 7.0], [-2.4, 7.0]])],
        paths: &[(Mat::Concrete, &[[7.6, -2.0], [7.6, -4.4]], 1.4)],
        trees: &[[-838.9, 253.8, 5.5, 14.1]],
        lot: &[[-838.9, 246.3], [-864.1, 253.3], [-862.5, 259.5], [-837.1, 253.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_423",
    storeys: &[[0.0, 3.4], [3.75, 6.45]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.0, 2.1, 9.6, 16.3],
        }, // hall
        Section {
            level: 0,
            plan: [1.2, 2.1, 7.0, 5.68],
        }, // living
        Section {
            level: 0,
            plan: [1.2, 5.68, 7.0, 9.85],
        }, // dining
        Section {
            level: 0,
            plan: [1.2, 9.85, 7.0, 13.33],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.2, 13.33, 7.0, 16.3],
        }, // study
        Section {
            level: 1,
            plan: [7.0, 2.1, 9.6, 14.1],
        }, // landing
        Section {
            level: 1,
            plan: [1.2, 2.1, 7.0, 5.7],
        }, // bed
        Section {
            level: 1,
            plan: [1.2, 5.7, 7.0, 10.1],
        }, // bed
        Section {
            level: 1,
            plan: [1.2, 10.1, 7.0, 12.7],
        }, // bath
        Section {
            level: 1,
            plan: [1.2, 12.7, 7.0, 16.3],
        }, // bed
        Section {
            level: 1,
            plan: [7.0, 14.1, 9.6, 16.3],
        }, // bath
    ],
};
