//! 605 Arlington Place: a restored house of the late 1800s with a bowed porch on Ionic columns, a balcony over it and a tall dormer with a fan of glass.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0357"],
    address: "605 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, porch, columns, balustrades, steps, door, windows, dormer, back wall with a cellar door, walk, shrubs and fences",
            known: Known::Seen,
            from: "Photos of 2023 and 2024 in packets of the planning commission, and photos of a sales listing, looked at only",
        },
        Evidence {
            what: "Which rooms there are, how they join, their floors, walls, mantels, lamps and furniture: hall, living and dining room, main bedroom with its bathroom, kitchen, breakfast corner and family room; upstairs a hall with doors to the terrace and four bedrooms",
            known: Known::Seen,
            from: "The 74 photos of a sale listing, read 26 December 2026 and looked at only: docs/research/arlington-pl-605.md",
        },
        Evidence {
            what: "The sizes of the rooms, where the back bedrooms and the bathrooms upstairs are, and the stair, which really turns on a landing: no plan was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1058.0, 667.2));

pub static HOME: Home = Home {
    at: [-1044.60, 669.94, -104.6],
    floor: 33.15,
    coat: Coat {
        wall: C(0x626d70),
        boards: Some(0.14),
        base: C(0x5f6a6c),
        trim: C(0xf1eddc),
        shutter: C(0x2a302e),
        roof: C(0x4c5056),
        door: C(0xf1eddc),
    },
    parts: &[
        Part::new([0.8, 3.6, 12.4, 15.0], 7.6, 0.35, Crown::Hip(11.4)).brackets(),
        Part::new([0.8, 15.0, 12.4, 23.3], 3.9, 0.35, Crown::Hip(5.2)),
        Part::new([2.4, 23.3, 10.4, 28.3], 2.9, 0.35, Crown::Hip(3.9)),
        Part::new([4.92, 35.31, 11.78, 38.61], 3.0, 0.12, Crown::Flat(0.0)),
        // The dormer.
        Part::new([5.2, 3.9, 8.1, 9.0], 10.4, 0.4, Crown::Deep(12.0)).on(7.6),
    ],
    // The bow of the porch and of its balcony.
    turrets: &[Turret {
        middle: [6.65, 4.3],
        r: 3.9,
        sides: 24,
        from: Some(3.02),
        eaves: 3.75,
        peak: 3.75,
        windows: &[],
    }],
    lumps: &[
        ([5.0, -0.9, 5.5, 1.0], -1.3, 0.05, C(0x5f6a6c)),
        ([7.8, -0.9, 8.3, 1.0], -1.3, 0.05, C(0x5f6a6c)),
    ],
    walls: &[
        (
            On::Front(3.6),
            &[
                hole(Kind::Glazed, &[6.65], 0.48, [0.0, 2.15]),
                sash(&[1.9, 2.9, 3.9, 10.4], 0.44, [0.65, 2.75]),
                hole(Kind::Glazed, &[5.75, 6.65, 7.55], 0.4, [3.95, 6.2]),
                sash(&[2.9, 10.4], 0.46, [4.5, 6.45]),
            ],
        ),
        (On::Back(15.0), &[sash(&[2.9, 6.3, 10.0], 0.46, [4.5, 6.45])]),
        (
            On::Left(0.8),
            &[
                sash(&[4.9, 7.7], 0.46, [0.65, 2.75]),
                hole(Kind::Fixed([3, 1]), &[12.0], 0.85, [1.5, 2.75]),
                sash(&[5.9, 10.2, 13.2], 0.46, [4.5, 6.45]),
            ],
        ),
        (
            On::Right(12.4),
            &[
                sash(&[5.4], 0.46, [0.65, 2.75]),
                hole(Kind::Fixed([1, 1]), &[8.0], 0.3, [2.0, 2.8]),
                sash(&[9.8, 10.9, 12.0], 0.42, [0.65, 2.75]),
                sash(&[14.1], 0.4, [1.6, 2.6]),
                sash(&[5.2, 10.4, 13.6], 0.46, [4.5, 6.45]),
            ],
        ),
        (On::Back(23.3), &[sash(&[1.5, 11.4], 0.46, [0.65, 2.75])]),
        (On::Left(0.8), &[sash(&[16.38, 19.15, 21.92], 0.46, [0.65, 2.75])]),
        (On::Right(12.4), &[sash(&[16.38, 19.15, 21.92], 0.46, [0.65, 2.75])]),
        (
            On::Back(28.3),
            &[
                sash(&[3.73, 9.07], 0.46, [0.65, 2.55]),
                hole(Kind::Door, &[6.4], 0.45, [-2.7, -0.7]),
            ],
        ),
        (
            On::Left(2.4),
            &[
                sash(&[24.55], 0.46, [0.65, 2.55]),
                hole(Kind::Glazed, &[27.0], 0.45, [0.0, 2.1]),
            ],
        ),
        (On::Right(10.4), &[sash(&[24.55, 27.05], 0.46, [0.65, 2.55])]),
        (
            On::Front(35.31),
            &[
                hole(Kind::Garage, &[6.63], 1.25, [-1.16, 0.99]),
                hole(Kind::Garage, &[10.06], 1.25, [-1.16, 0.99]),
            ],
        ),
        (
            On::Front(3.9),
            &[hole(Kind::Fixed([1, 1]), &[5.95, 6.65, 7.35], 0.3, [8.7, 10.2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.6, 1.0, 12.7, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [0.9, 1.3],
                [3.77, 1.3],
                [5.6, 1.3],
                [7.7, 1.3],
                [9.52, 1.3],
                [12.4, 1.3],
                [0.9, 3.5],
                [12.4, 3.5],
            ],
            rails: &[
                &[[1.1, 1.3], [3.57, 1.3]],
                &[[3.97, 1.3], [5.4, 1.3]],
                &[[7.9, 1.3], [9.32, 1.3]],
                &[[9.72, 1.3], [12.2, 1.3]],
                &[[0.9, 1.5], [0.9, 3.3]],
                &[[12.4, 1.5], [12.4, 3.3]],
            ],
            crest: &[&[[0.75, 3.5], [0.75, 1.15], [12.55, 1.15], [12.55, 3.5]]],
            steps: &[([6.65, 1.0], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        // The wooden stair from the family room down to the yard.
        Porch {
            deck: [1.2, 26.3, 2.4, 27.7],
            y: [-0.06, 2.4],
            roof: Crown::Bare,
            posts: &[],
            rails: &[&[[1.3, 27.6], [1.3, 26.4], [2.3, 26.4]]],
            steps: &[([1.85, 27.7], On::Back(0.0), 1.0, Mat::Pine)],
            floor: Mat::Pine,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.8, 11.6],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x7c4436),
        },
        Stack {
            at: [5.8, 14.8],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x7c4436),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.65, -0.5], [6.65, -8.9]], 2.2)],
        trees: &[
            [-1038.5, 669.5, 3.5, 9.2],
            [-1067.0, 676.0, 1.5, 3.6],
            [-1081.0, 680.5, 3.5, 2.9],
        ],
        lot: &[[-1041.6, 655.0], [-1084.2, 668.0], [-1081.1, 680.7], [-1037.8, 669.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "arlington_pl_605",
    storeys: &[[0.0, 3.6], [3.95, 6.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.0, 3.6, 12.4, 8.8],
        }, // entrance hall
        Section {
            level: 0,
            plan: [0.8, 3.6, 5.0, 9.2],
        }, // living room
        Section {
            level: 0,
            plan: [0.8, 9.2, 5.0, 15.0],
        }, // dining room
        Section {
            level: 0,
            plan: [5.0, 8.8, 6.5, 15.0],
        }, // long hall
        Section {
            level: 0,
            plan: [6.5, 8.8, 12.4, 13.0],
        }, // main bedroom
        Section {
            level: 0,
            plan: [6.5, 13.0, 8.9, 15.0],
        }, // toilet and laundry
        Section {
            level: 0,
            plan: [8.9, 13.0, 12.4, 15.0],
        }, // its bathroom
        Section {
            level: 0,
            plan: [8.0, 15.0, 10.1, 17.4],
        }, // toilet closet
        Section {
            level: 0,
            plan: [10.1, 15.0, 12.4, 17.4],
        }, // dressing room
        Section {
            level: 0,
            plan: [0.8, 15.0, 8.0, 23.3],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.0, 17.4, 12.4, 23.3],
        }, // breakfast corner
        Section {
            level: 0,
            plan: [2.4, 23.3, 10.4, 28.3],
        }, // family room
        Section {
            level: 1,
            plan: [5.0, 3.6, 8.2, 6.9],
        }, // front hall
        Section {
            level: 1,
            plan: [5.0, 6.9, 12.4, 8.8],
        }, // stair hall
        Section {
            level: 1,
            plan: [5.0, 8.8, 6.5, 12.2],
        }, // back hall
        Section {
            level: 1,
            plan: [5.0, 12.2, 7.6, 15.0],
        }, // bathroom
        Section {
            level: 1,
            plan: [0.8, 3.6, 5.0, 8.2],
        }, // bedroom
        Section {
            level: 1,
            plan: [8.2, 3.6, 12.4, 6.9],
        }, // bedroom
        Section {
            level: 1,
            plan: [0.8, 8.2, 5.0, 15.0],
        }, // bedroom
        Section {
            level: 1,
            plan: [6.5, 8.8, 12.4, 12.2],
        }, // bedroom
        Section {
            level: 1,
            plan: [7.6, 12.2, 12.4, 15.0],
        }, // its bathroom
    ],
};
