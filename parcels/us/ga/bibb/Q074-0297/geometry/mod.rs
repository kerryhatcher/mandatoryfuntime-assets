//! 964 Magnolia St: a low cream house of about 1875 far back in its lawn, with a porch on slim posts with brackets, a door of brown wood, four pale chimneys, a deck behind and a white-roofed shed.
//!
//! Sources are in `notes/magnolia-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0297"],
    address: "964 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, porch, posts with brackets, rail, pediment, door, windows, steps, walk that parts in two, lawn, great tree",
            known: Known::Seen,
            from: "Photo of the tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Deck, clipped beds, shed, chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 2 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-599.1, 275.1));

pub static HOME: Home = Home {
    at: [-597.45, 262.78, 148.9],
    floor: 16.73,
    coat: Coat {
        wall: C(0xf0e8d0),
        boards: Some(0.14),
        base: C(0x7b8084),
        trim: C(0xf7f5ee),
        shutter: C(0x2a302e),
        roof: C(0x9a9da0),
        door: C(0x8a5a32),
    },
    parts: &[
        Part::new([0.5, 2.4, 14.1, 15.6], 3.0, 0.35, Crown::Wide(4.9)),
        Part::new([4.6, 15.6, 14.1, 18.4], 2.4, 0.35, Crown::Shed(On::Front(0.0), 3.0)),
        Part::new([14.1, 2.4, 16.7, 8.0], 2.6, 0.12, Crown::Flat(0.0)),
        Part::new([12.74, 23.78, 16.13, 29.29], 3.25, 0.0, Crown::Flat(0.0)),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[9.2], 0.48, [0.0, 2.15])]),
        (On::Back(15.6), &[sash(&[2.5], 0.46, [0.65, 2.55])]),
        (
            On::Left(0.5),
            &[
                sash(&[4.05, 7.35, 10.65, 13.29], 0.46, [0.65, 2.55]),
                sash(&[9.0], 0.36, [3.35, 4.04]),
            ],
        ),
        (
            On::Right(14.1),
            &[sash(&[9.9, 13.7], 0.46, [0.65, 2.55]), sash(&[9.0], 0.36, [3.35, 4.04])],
        ),
        (
            On::Back(18.4),
            &[
                hole(Kind::Glazed, &[9.35], 0.45, [0.0, 2.1]),
                sash(&[6.18, 12.52], 0.42, [0.65, 2.05]),
            ],
        ),
        (On::Left(4.6), &[sash(&[17.0], 0.42, [0.65, 2.05])]),
        (On::Right(14.1), &[sash(&[17.0], 0.42, [0.65, 2.05])]),
        (On::Back(8.0), &[sash(&[15.4], 0.42, [0.65, 2.25])]),
        (On::Right(16.7), &[sash(&[3.8, 6.6], 0.42, [0.65, 2.25])]),
        (On::Front(23.78), &[hole(Kind::Garage, &[14.43], 1.25, [0.2, 2.35])]),
        (On::Front(2.4), &[sash(&[2.4, 6.4, 7.6, 11.4], 0.45, [0.4, 2.3])]),
    ],
    porches: &[
        Porch {
            deck: [4.4, -0.2, 14.1, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.3),
            post: Post::Turned(0.09),
            posts: &[
                [4.7, 0.1],
                [7.73, 0.1],
                [10.77, 0.1],
                [13.8, 0.1],
                [4.7, 2.3],
                [13.8, 2.3],
            ],
            rails: &[
                &[[4.9, 0.1], [7.53, 0.1]],
                &[[10.97, 0.1], [13.6, 0.1]],
                &[[4.7, 0.3], [4.7, 2.1]],
                &[[13.8, 0.3], [13.8, 2.1]],
            ],
            steps: &[([9.2, -0.2], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.0, 18.4, 12.4, 23.0],
            y: [-0.1, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[
                &[[5.2, 18.6], [5.2, 22.8]],
                &[[5.2, 22.8], [7.8, 22.8]],
                &[[9.4, 22.8], [12.2, 22.8]],
                &[[12.2, 18.6], [12.2, 22.8]],
            ],
            steps: &[([8.6, 23.0], On::Back(0.0), 1.2, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.6, 3.6],
            half: [0.5, 0.4],
            top: 5.6,
            ink: C(0xe6e2d8),
        },
        Stack {
            at: [12.2, 6.0],
            half: [0.5, 0.4],
            top: 6.2,
            ink: C(0xe6e2d8),
        },
        Stack {
            at: [3.4, 12.4],
            half: [0.5, 0.4],
            top: 5.8,
            ink: C(0xe6e2d8),
        },
        Stack {
            at: [9.0, 14.2],
            half: [0.5, 0.4],
            top: 5.6,
            ink: C(0xe6e2d8),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[9.2, -1.7], [9.2, -15.85]], 1.4)],
        shrubs: &[
            ([5.2, -0.9], 0.5, 0.7, Mat::DarkLeaf),
            ([6.8, -0.9], 0.45, 0.6, Mat::DarkLeaf),
            ([11.6, -0.9], 0.45, 0.6, Mat::DarkLeaf),
            ([13.2, -0.9], 0.5, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [-579.5, 301.0, 4.0, 21.7],
            [-576.5, 312.5, 7.0, 18.2],
            [-604.5, 262.0, 4.0, 17.1],
            [-588.5, 292.5, 2.5, 17.1],
            [-575.0, 303.0, 3.0, 16.8],
            [-586.5, 282.5, 3.0, 17.0],
            [-581.5, 296.5, 5.5, 17.0],
            [-592.0, 292.0, 2.0, 15.8],
            [-585.5, 301.0, 2.5, 13.9],
            [-599.5, 288.0, 2.0, 15.7],
            [-591.5, 279.0, 1.5, 16.3],
            [-591.3, 282.3, 1.5, 13.5],
        ],
        lot: &[[-617.5, 262.9], [-582.3, 318.3], [-567.2, 308.8], [-600.9, 252.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "magnolia_st_964",
    storeys: &[[0.0, 2.75]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.25, 2.4, 10.15, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [0.5, 2.4, 8.25, 6.11],
        }, // living
        Section {
            level: 0,
            plan: [0.5, 6.11, 8.25, 9.37],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.5, 9.37, 8.25, 12.34],
        }, // bed
        Section {
            level: 0,
            plan: [0.5, 12.34, 8.25, 13.97],
        }, // bath
        Section {
            level: 0,
            plan: [0.5, 13.97, 8.25, 15.6],
        }, // bath
        Section {
            level: 0,
            plan: [10.15, 2.4, 14.1, 7.73],
        }, // dining
        Section {
            level: 0,
            plan: [10.15, 7.73, 14.1, 10.57],
        }, // bath
        Section {
            level: 0,
            plan: [10.15, 10.57, 14.1, 15.6],
        }, // bed
    ],
};
