//! 938 Park Place: the Washington house, a wooden house of two storeys with a low hipped roof and a porch, that was moved here in the 1970s to save it when the library grew.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0042"],
    address: "938 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Two storeys, low hipped roof, porch with columns across the front",
            known: Known::Seen,
            from: "Stereo view of the 1870s at its first place, in the Digital Library of Georgia",
        },
        Evidence {
            what: "Wood siding, porch round the front, fenced yard, brick wall",
            known: Known::Seen,
            from: "Text of a sales listing of 2025",
        },
        Evidence {
            what: "Grey roof, white flat part, brick walk through a curved hedge, deck",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Its colours today",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of a foyer with a stair, a bedroom suite, dining room, family room with a fire, large kitchen with its own fire and a laundry below, and three bedrooms upstairs, one with a fire; floors of hardwood, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-578.5, 1014.6));

pub static HOME: Home = Home {
    at: [-586.95, 1002.79, 115.9],
    floor: 39.19,
    coat: Coat {
        wall: C(0xf0eee6),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x24302a),
        roof: C(0x7b7f83),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.3, 1.9, 11.0, 16.1], 7.0, 0.35, Crown::Hip(9.9)),
        Part::new([0.3, 16.1, 11.0, 23.5], 3.8, 0.35, Crown::Shed(On::Front(0.0), 5.2)),
        Part::new([11.0, 6.9, 15.3, 23.8], 4.0, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(1.9),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[2.08, 9.22], 0.46, [0.65, 2.75]).panes([3, 2]).shutters(),
            ],
        ),
        (
            On::Left(0.3),
            &[
                sash(&[3.32, 6.16, 9.0, 11.84, 14.68], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[3.32, 6.16, 9.0, 11.84, 14.68], 0.46, [4.25, 6.2]).panes([3, 2]),
            ],
        ),
        (
            On::Right(11.0),
            &[
                sash(&[3.1, 5.5], 0.46, [0.65, 2.75]).panes([3, 2]),
                sash(&[8.43, 11.5, 14.57], 0.46, [4.25, 6.2]).panes([3, 2]),
            ],
        ),
        (
            On::Back(23.5),
            &[sash(&[2.08, 5.65, 9.22], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Left(0.3),
            &[sash(&[17.95, 21.65], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
        (
            On::Front(6.9),
            &[sash(&[13.15], 0.46, [0.65, 2.75]).panes([3, 2]).shutters()],
        ),
        (On::Back(23.8), &[hole(Kind::Glazed, &[13.15], 0.45, [0.0, 2.1])]),
        (
            On::Right(15.3),
            &[sash(&[8.59, 11.97, 15.35, 18.73, 22.11], 0.46, [0.65, 2.75]).panes([3, 2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.3, -0.6, 11.0, 1.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Square(0.14),
            posts: &[
                [0.6, -0.3],
                [3.12, -0.3],
                [4.55, -0.3],
                [6.65, -0.3],
                [8.17, -0.3],
                [10.7, -0.3],
                [0.6, 1.8],
            ],
            rails: &[
                &[[0.8, -0.3], [2.92, -0.3]],
                &[[3.32, -0.3], [4.35, -0.3]],
                &[[6.85, -0.3], [7.97, -0.3]],
                &[[8.37, -0.3], [10.5, -0.3]],
                &[[0.6, -0.1], [0.6, 1.6]],
            ],
            steps: &[([5.6, -0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.0, -0.6, 13.4, 6.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Square(0.14),
            posts: &[[11.3, -0.3], [13.1, -0.3], [13.1, 2.07], [13.1, 4.43], [13.1, 6.8]],
            rails: &[
                &[[11.5, -0.3], [12.9, -0.3]],
                &[[13.1, -0.1], [13.1, 1.87]],
                &[[13.1, 2.27], [13.1, 4.23]],
                &[[13.1, 4.63], [13.1, 6.6]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.35, 23.8, 13.95, 24.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.15, 24.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [9.4, 6.0],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [2.0, 10.0],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[5.6, -2.1], [5.6, -9.25]], 1.6)],
        trees: &[[-562.0, 1012.0, 3.5, 18.4], [-564.5, 1031.0, 5.0, 12.1]],
        lot: &[[-553.0, 1015.1], [-586.6, 999.6], [-595.0, 1018.6], [-561.8, 1033.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "park_pl_938",
    storeys: &[[0.0, 3.45], [3.8, 6.5]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.4, 1.9, 6.8, 16.1],
        }, // hall
        Section {
            level: 0,
            plan: [0.3, 1.9, 4.4, 8.28],
        }, // parlor
        Section {
            level: 0,
            plan: [0.3, 8.28, 4.4, 13.87],
        }, // dining
        Section {
            level: 0,
            plan: [0.3, 13.87, 4.4, 16.1],
        }, // half
        Section {
            level: 0,
            plan: [6.8, 1.9, 11.0, 7.7],
        }, // bed
        Section {
            level: 0,
            plan: [6.8, 7.7, 11.0, 10.88],
        }, // bath
        Section {
            level: 0,
            plan: [6.8, 10.88, 11.0, 16.1],
        }, // study
        Section {
            level: 0,
            plan: [0.3, 16.1, 11.0, 23.5],
        }, // kitchen
        Section {
            level: 0,
            plan: [11.0, 6.9, 15.3, 23.8],
        }, // family
        Section {
            level: 1,
            plan: [4.4, 1.9, 6.8, 13.9],
        }, // landing
        Section {
            level: 1,
            plan: [0.3, 1.9, 4.4, 7.47],
        }, // bed
        Section {
            level: 1,
            plan: [0.3, 7.47, 4.4, 10.53],
        }, // bath
        Section {
            level: 1,
            plan: [0.3, 10.53, 4.4, 16.1],
        }, // bed
        Section {
            level: 1,
            plan: [6.8, 1.9, 11.0, 5.09],
        }, // bath
        Section {
            level: 1,
            plan: [6.8, 5.09, 11.0, 10.83],
        }, // bed
        Section {
            level: 1,
            plan: [6.8, 10.83, 11.0, 16.1],
        }, // study
        Section {
            level: 1,
            plan: [4.4, 13.9, 6.8, 16.1],
        }, // bath
    ],
};
