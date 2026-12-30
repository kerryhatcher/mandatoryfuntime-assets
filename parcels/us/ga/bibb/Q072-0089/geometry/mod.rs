//! 1093 Walnut Street: a house of 1870 under a dark brown hip roof with gables, with a brick walk and a clipped hedge.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0089"],
    address: "1093 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch posts are drawn like those of other houses of that time in the area",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The brown roof, the brick walk and the hedge",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-947.7, -233.9));

pub static HOME: Home = Home {
    at: [-956.53, -224.40, 0.1],
    floor: 26.57,
    coat: Coat {
        wall: C(0xe3ddca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x5a4a41),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.55, 2.9, 14.9, 14.99], 3.4, 0.35, Crown::Hip(7.6)),
        Part::new([7.62, 14.99, 14.9, 19.02], 3.0, 0.35, Crown::Shed(On::Front(0.0), 5.0)),
        Part::new([9.9, 0.55, 14.9, 8.0], 3.42, 0.3, Crown::Deep(6.2)).on(2.82),
    ],
    walls: &[
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[7.9], 0.48, [0.0, 2.15]),
                sash(&[3.22, 6.27, 9.89, 13.23], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(14.99), &[sash(&[3.05, 6.05], 0.46, [0.65, 2.75])]),
        (On::Left(1.55), &[sash(&[4.41, 7.43, 10.46, 13.48], 0.46, [0.65, 2.75])]),
        (
            On::Right(14.9),
            &[sash(&[4.41, 7.43, 10.46, 13.48], 0.46, [0.65, 2.75])],
        ),
        (
            On::Back(19.02),
            &[
                hole(Kind::Glazed, &[13.08], 0.45, [0.0, 2.1]),
                sash(&[9.44], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(7.62), &[sash(&[17.0], 0.46, [0.65, 2.55])]),
        (On::Right(14.9), &[sash(&[17.0], 0.46, [0.65, 2.55])]),
    ],
    porches: &[
        Porch {
            deck: [1.55, 0.61, 14.9, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [1.85, 0.91],
                [4.4, 0.91],
                [6.85, 0.91],
                [8.95, 0.91],
                [9.5, 0.91],
                [12.05, 0.91],
                [14.6, 0.91],
                [1.85, 2.8],
                [14.6, 2.8],
            ],
            rails: &[
                &[[2.05, 0.91], [4.2, 0.91]],
                &[[4.6, 0.91], [6.65, 0.91]],
                &[[9.7, 0.91], [11.85, 0.91]],
                &[[12.25, 0.91], [14.4, 0.91]],
                &[[1.85, 1.11], [1.85, 2.6]],
                &[[14.6, 1.11], [14.6, 2.6]],
            ],
            steps: &[([7.9, 0.61], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.28, 19.02, 13.88, 20.12],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.08, 20.12], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.8, 6.8],
            half: [0.5, 0.4],
            top: 8.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.9, 6.6],
            half: [0.5, 0.4],
            top: 8.2,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.9, -0.89], [7.9, -5.29]], 1.4)],
        shrubs: &[
            ([1.6, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([2.55, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([3.5, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([4.45, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([5.4, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([6.35, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([9.8, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([10.75, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([11.7, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([12.65, -2.6], 0.55, 0.9, Mat::DarkLeaf),
            ([13.6, -2.6], 0.55, 0.9, Mat::DarkLeaf),
        ],
        trees: &[[-961.5, -236.0, 6.5, 19.1]],
        lot: &[[-943.0, -245.2], [-963.9, -244.0], [-958.9, -226.1], [-942.0, -227.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1093",
    storeys: &[[0.0, 2.79]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.95, 2.9, 8.85, 14.99],
        }, // hall
        Section {
            level: 0,
            plan: [1.55, 2.9, 6.95, 8.08],
        }, // dining
        Section {
            level: 0,
            plan: [1.55, 8.08, 6.95, 9.79],
        }, // bath
        Section {
            level: 0,
            plan: [1.55, 9.79, 6.95, 14.99],
        }, // bed
        Section {
            level: 0,
            plan: [8.85, 2.9, 14.9, 8.3],
        }, // living
        Section {
            level: 0,
            plan: [8.85, 8.3, 14.9, 11.12],
        }, // bath
        Section {
            level: 0,
            plan: [8.85, 11.12, 14.9, 14.99],
        }, // bed
        Section {
            level: 0,
            plan: [7.62, 14.99, 11.41, 19.02],
        }, // kitchen
        Section {
            level: 0,
            plan: [11.41, 14.99, 14.9, 19.02],
        }, // bed
    ],
};
