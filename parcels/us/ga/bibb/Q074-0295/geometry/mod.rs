//! 946 Magnolia St: a large house of about 1900 in cream boards on a base of dark green brick, with a deep porch on panelled columns, a broad flight of steps, a dormer with a lattice and a gable with an arched window. Eight flats are in it.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0295"],
    address: "946 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, boards, base, porch with its pediment, columns, cornice, iron rails, steps, brick cheeks, doors, windows, dormer, gable, chimney, brick wall along the walk",
            known: Known::Seen,
            from: "Photo of a letting site, looked at only",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Grey walls, tall white baseboards, a white brick mantel, a ceiling fan and small kitchens with white cupboards",
            known: Known::Seen,
            from: "Photos of a listing",
        },
        Evidence {
            what: "The plan: photos show rooms of the flats, but how the rooms join is not known, so walls, doors, stair and most furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-578.1, 254.0));

pub static HOME: Home = Home {
    at: [-575.93, 240.03, 165.4],
    floor: 15.51,
    coat: Coat {
        wall: C(0xe9e2cd),
        boards: Some(0.14),
        base: C(0x3f4c45),
        trim: C(0xf6f4ec),
        shutter: C(0x2a302e),
        roof: C(0x5a5d61),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 5.0, 13.1, 21.2], 6.6, 0.35, Crown::Hip(10.3)).brackets(),
        Part::new([1.7, 21.2, 11.7, 23.6], 6.4, 0.12, Crown::Flat(0.0)),
        Part::new([7.8, 4.9, 13.0, 11.0], 6.6, 0.4, Crown::Deep(9.6)).on(6.2),
        Part::new([4.7, 6.2, 6.5, 9.4], 8.9, 0.2, Crown::Deep(9.9)).on(7.0),
    ],
    walls: &[
        (On::Front(5.0), &[hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15])]),
        (
            On::Back(21.2),
            &[sash(&[12.35], 0.46, [0.65, 2.55]), sash(&[12.35], 0.46, [4.05, 5.8])],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[6.62, 9.86, 13.1, 16.34, 19.58], 0.46, [0.65, 2.55]),
                sash(&[6.62, 9.86, 13.1, 16.34, 19.58], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(13.1),
            &[
                sash(&[6.62, 9.86, 13.1, 16.34, 19.58], 0.46, [0.65, 2.55]),
                sash(&[6.62, 9.86, 13.1, 16.34, 19.58], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Back(23.6),
            &[
                hole(Kind::Glazed, &[6.7], 0.45, [0.0, 2.1]),
                sash(&[3.37, 10.03], 0.46, [0.65, 2.55]),
                sash(&[3.37, 6.7, 10.03], 0.46, [3.95, 5.7]),
            ],
        ),
        (
            On::Left(1.7),
            &[sash(&[22.4], 0.46, [0.65, 2.55]), sash(&[22.4], 0.46, [3.95, 5.7])],
        ),
        (
            On::Right(11.7),
            &[sash(&[22.4], 0.46, [0.65, 2.55]), sash(&[22.4], 0.46, [3.95, 5.7])],
        ),
        (
            On::Front(5.0),
            &[
                sash(&[3.9, 7.4], 0.3, [0.8, 2.2]),
                sash(&[9.4, 11.4], 0.5, [0.4, 2.7]),
                sash(&[2.6, 5.8, 9.2, 11.4], 0.45, [4.2, 5.9]),
            ],
        ),
        (
            On::Front(4.9),
            &[
                hole(Kind::Arched(2), &[10.4], 0.32, [7.6, 8.2]),
                sash(&[9.6, 11.2], 0.2, [7.6, 8.2]),
            ],
        ),
        (On::Front(6.2), &[hole(Kind::Louvre, &[5.6], 0.4, [7.9, 8.7])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, 1.2, 13.1, 5.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.17, 0.95),
            posts: &[
                [0.5, 1.5],
                [2.96, 1.5],
                [5.42, 1.5],
                [7.88, 1.5],
                [10.34, 1.5],
                [12.8, 1.5],
                [0.5, 4.84],
                [12.8, 4.84],
            ],
            rails: &[
                &[[0.7, 1.5], [2.76, 1.5]],
                &[[5.62, 1.5], [7.68, 1.5]],
                &[[8.08, 1.5], [10.14, 1.5]],
                &[[10.54, 1.5], [12.6, 1.5]],
                &[[0.5, 1.7], [0.5, 4.7]],
                &[[12.8, 1.7], [12.8, 4.7]],
            ],
            steps: &[([4.4, 1.2], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.9, 23.6, 7.5, 24.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.7, 24.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.6, 18.6],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.6, 9.4],
            half: [0.5, 0.4],
            top: 11.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.2, 15.0],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[4.4, -0.3], [4.4, -6.95]], 1.4)],
        shrubs: &[
            ([1.6, -0.4], 0.8, 0.9, Mat::DarkLeaf),
            ([9.4, -0.2], 0.5, 0.6, Mat::DarkLeaf),
        ],
        trees: &[
            [-573.0, 266.0, 4.8, 15.3],
            [-573.0, 283.0, 5.5, 11.0],
            [-572.0, 275.0, 3.0, 11.2],
            [-566.0, 296.0, 7.0, 7.5],
        ],
        lot: &[[-590.2, 241.2], [-568.4, 300.8], [-559.1, 299.4], [-575.9, 232.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_946",
    storeys: &[[0.0, 3.15], [3.5, 6.17]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.4, 5.0, 6.8, 21.2],
        }, // hall
        Section {
            level: 0,
            plan: [0.4, 5.0, 4.4, 10.54],
        }, // living
        Section {
            level: 0,
            plan: [0.4, 10.54, 4.4, 14.76],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.4, 14.76, 4.4, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [0.4, 17.05, 4.4, 21.2],
        }, // bed
        Section {
            level: 0,
            plan: [6.8, 5.0, 13.1, 10.54],
        }, // living
        Section {
            level: 0,
            plan: [6.8, 10.54, 13.1, 14.76],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.8, 14.76, 13.1, 17.05],
        }, // bath
        Section {
            level: 0,
            plan: [6.8, 17.05, 13.1, 21.2],
        }, // bed
        Section {
            level: 0,
            plan: [1.7, 21.2, 11.7, 23.6],
        }, // bed
        Section {
            level: 1,
            plan: [4.4, 5.0, 6.8, 19.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.4, 5.0, 4.4, 10.54],
        }, // living
        Section {
            level: 1,
            plan: [0.4, 10.54, 4.4, 14.76],
        }, // kitchen
        Section {
            level: 1,
            plan: [0.4, 14.76, 4.4, 17.05],
        }, // bath
        Section {
            level: 1,
            plan: [0.4, 17.05, 4.4, 21.2],
        }, // bed
        Section {
            level: 1,
            plan: [6.8, 5.0, 13.1, 10.54],
        }, // living
        Section {
            level: 1,
            plan: [6.8, 10.54, 13.1, 14.76],
        }, // kitchen
        Section {
            level: 1,
            plan: [6.8, 14.76, 13.1, 17.05],
        }, // bath
        Section {
            level: 1,
            plan: [6.8, 17.05, 13.1, 21.2],
        }, // bed
        Section {
            level: 1,
            plan: [1.7, 21.2, 11.7, 23.6],
        }, // bed
        Section {
            level: 1,
            plan: [4.4, 19.0, 6.8, 21.2],
        }, // store
    ],
};
