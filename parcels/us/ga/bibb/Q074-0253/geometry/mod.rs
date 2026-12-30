//! 1120 Georgia Avenue: a restored house of 1890 in cream, mint green and teal, with a deep porch round its left side, bracketed eaves and an arched triple window, behind an iron fence.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0253"],
    address: "1120 Georgia Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream boards, mint and teal trim, bracketed eaves with small attic boxes, arched triple window in the right bay, hooded window over it, porch with grouped columns, balusters and pale blue ceiling, double door, iron fence and gate, brick walk, red-leaved tree, lamp",
            known: Known::Seen,
            from: "Photos of a listing of 2026 and of a county planning packet of 2024, looked at",
        },
        Evidence {
            what: "Envelope: photos show a hall, two parlours, dining room, kitchen, stair and bedrooms, but no plan, so it is left out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Grey roofs, the white flat part and the chimney",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "A hall with a black and white floor and a straight stair with a turned rail, a double parlor, a dining room, a large kitchen with an island, wood floors, and upstairs bedrooms with fireplaces",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show many of the rooms, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-864.9, 221.9));

pub static HOME: Home = Home {
    at: [-858.73, 210.13, 162.0],
    floor: 35.92,
    coat: Coat {
        wall: C(0xf2ead2),
        boards: Some(0.14),
        base: C(0x9a4a37),
        trim: C(0x8fbfa6),
        shutter: C(0x2a302e),
        roof: C(0x72767a),
        door: C(0x1f4a42),
    },
    parts: &[
        Part::new([2.2, 4.8, 11.1, 18.5], 7.9, 0.35, Crown::Hip(10.2)).brackets(),
        Part::new([11.1, 2.6, 17.5, 18.5], 7.9, 0.35, Crown::Hip(10.4)).brackets(),
    ],
    walls: &[
        (
            On::Front(4.8),
            &[
                hole(Kind::Glazed, &[9.4], 0.48, [0.0, 2.15]),
                sash(&[3.68, 6.65], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(18.5),
            &[
                hole(Kind::Glazed, &[6.65], 0.45, [0.0, 2.1]),
                sash(&[3.68, 9.62], 0.46, [0.65, 2.75]),
                sash(&[3.68, 6.65, 9.62], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Left(2.2),
            &[
                sash(&[6.51, 9.94, 13.36, 16.79], 0.46, [0.65, 2.75]),
                sash(&[14.07, 17.02], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Back(18.5),
            &[
                sash(&[12.7, 15.9], 0.46, [0.65, 2.75]),
                sash(&[12.7, 15.9], 0.46, [4.5, 6.45]),
            ],
        ),
        (On::Left(11.1), &[sash(&[3.6], 0.46, [0.65, 2.75])]),
        (
            On::Right(17.5),
            &[
                sash(&[4.19, 7.37, 10.55, 13.73, 16.91], 0.46, [0.65, 2.75]),
                sash(&[4.19, 7.37, 10.55, 13.73, 16.91], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Front(2.6),
            &[
                hole(Kind::Arched(1), &[14.3], 0.55, [0.95, 2.45]),
                sash(&[13.0, 15.6], 0.3, [0.95, 2.3]),
                sash(&[13.85, 14.75], 0.36, [4.9, 6.7]).head(Head::Hood),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, 1.2, 11.1, 4.8],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[
                [0.5, 1.5],
                [3.08, 1.5],
                [5.65, 1.5],
                [8.22, 1.5],
                [10.8, 1.5],
                [0.5, 4.7],
            ],
            rails: &[
                &[[0.7, 1.5], [2.87, 1.5]],
                &[[3.28, 1.5], [5.45, 1.5]],
                &[[5.85, 1.5], [8.02, 1.5]],
                &[[0.5, 1.7], [0.5, 4.5]],
            ],
            steps: &[([9.4, 1.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 4.8, 2.2, 12.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.15),
            posts: &[[0.5, 5.1], [0.5, 7.57], [0.5, 10.03], [0.5, 12.5], [1.9, 12.3]],
            rails: &[
                &[[0.5, 5.3], [0.5, 7.37]],
                &[[0.5, 7.77], [0.5, 9.83]],
                &[[0.5, 10.23], [0.5, 12.3]],
                &[[0.7, 12.3], [1.7, 12.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.85, 18.5, 7.45, 19.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.65, 19.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [14.9, 9.0],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [5.4, 17.6],
            half: [0.5, 0.4],
            top: 11.8,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[9.4, -0.3], [9.4, -8.7]], 1.4)],
        trees: &[
            [-849.5, 218.0, 6.5, 17.2],
            [-856.5, 206.5, 7.0, 14.6],
            [-854.0, 228.5, 2.5, 17.0],
            [-846.6, 226.4, 5.0, 14.7],
            [-854.5, 234.0, 3.0, 14.9],
        ],
        lot: &[[-841.9, 235.2], [-852.0, 196.9], [-875.1, 213.3], [-867.1, 242.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_1120",
    storeys: &[[0.0, 3.6], [3.95, 6.85]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.2, 4.8, 11.1, 18.5],
        }, // hall
        Section {
            level: 0,
            plan: [2.2, 4.8, 8.2, 11.79],
        }, // living
        Section {
            level: 0,
            plan: [2.2, 11.79, 8.2, 18.5],
        }, // parlor
        Section {
            level: 0,
            plan: [11.1, 2.6, 17.5, 18.5],
        }, // laundry
        Section {
            level: 1,
            plan: [8.2, 4.8, 11.1, 16.3],
        }, // landing
        Section {
            level: 1,
            plan: [2.2, 4.8, 8.2, 7.81],
        }, // bed
        Section {
            level: 1,
            plan: [2.2, 7.81, 8.2, 10.82],
        }, // bed
        Section {
            level: 1,
            plan: [2.2, 10.82, 8.2, 13.38],
        }, // bed
        Section {
            level: 1,
            plan: [2.2, 13.38, 8.2, 16.34],
        }, // bed
        Section {
            level: 1,
            plan: [2.2, 16.34, 8.2, 18.5],
        }, // bath
        Section {
            level: 1,
            plan: [11.1, 2.6, 17.5, 18.5],
        }, // bed
        Section {
            level: 1,
            plan: [8.2, 16.3, 11.1, 18.5],
        }, // bath
    ],
};
