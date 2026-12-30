//! 1065 College Street: a wide house of 1900 under dark hip roofs with wings behind, now four flats.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0480"],
    address: "1065 College St",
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
            what: "Dark roofs, a white one behind, the walk and round red shrubs",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of four flats on one floor, one with six bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1032.6, 1203.2));

pub static HOME: Home = Home {
    at: [-1021.98, 1211.54, -92.6],
    floor: 35.12,
    coat: Coat {
        wall: C(0xd9d3c0),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x5a5d60),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.88, 2.9, 16.93, 17.98], 4.5, 0.35, Crown::Hip(8.6)),
        Part::new([0.1, 17.98, 9.2, 22.54], 4.4, 0.35, Crown::Wide(7.6)),
        Part::new([9.2, 17.98, 12.89, 22.54], 3.4, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[9.9], 0.48, [0.0, 2.15]),
                sash(&[4.29, 7.1, 12.71, 15.52], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(17.98), &[sash(&[14.9], 0.46, [0.65, 2.75])]),
        (
            On::Left(2.88),
            &[sash(&[4.41, 7.42, 10.44, 13.46, 16.47], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(16.93),
            &[sash(&[4.41, 7.42, 10.44, 13.46, 16.47], 0.46, [0.65, 2.75])],
        ),
        (On::Front(17.98), &[sash(&[1.4], 0.46, [0.65, 2.75])]),
        (
            On::Back(22.54),
            &[
                hole(Kind::Glazed, &[4.65], 0.45, [0.0, 2.1]),
                sash(&[1.62, 7.68], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(0.1),
            &[sash(&[20.26], 0.46, [0.65, 2.75]), sash(&[20.26], 0.36, [4.75, 5.85])],
        ),
        (On::Right(9.2), &[sash(&[20.26], 0.36, [4.75, 5.85])]),
        (On::Back(22.54), &[sash(&[11.04], 0.46, [0.65, 2.75])]),
        (On::Right(12.89), &[sash(&[20.26], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [4.4, 0.2, 15.4, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.16),
            posts: &[
                [4.7, 0.5],
                [7.3, 0.5],
                [8.85, 0.5],
                [10.95, 0.5],
                [12.5, 0.5],
                [15.1, 0.5],
                [4.7, 2.8],
                [15.1, 2.8],
            ],
            rails: &[
                &[[4.9, 0.5], [7.1, 0.5]],
                &[[7.5, 0.5], [8.65, 0.5]],
                &[[11.15, 0.5], [12.3, 0.5]],
                &[[12.7, 0.5], [14.9, 0.5]],
                &[[4.7, 0.7], [4.7, 2.6]],
                &[[15.1, 0.7], [15.1, 2.6]],
            ],
            steps: &[([9.9, 0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.85, 22.54, 5.45, 23.64],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.65, 23.64], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.0, 9.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.8, 9.0],
            half: [0.5, 0.4],
            top: 9.4,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[9.9, -1.3], [9.9, -13.95]], 1.4)],
        shrubs: &[
            ([5.6, -1.2], 0.7, 1.2, Mat::DarkLeaf),
            ([7.4, -1.2], 0.7, 1.2, Mat::DarkLeaf),
            ([12.4, -1.2], 0.7, 1.2, Mat::DarkLeaf),
            ([14.2, -1.2], 0.7, 1.2, Mat::DarkLeaf),
        ],
        trees: &[[-1019.5, 1213.5, 6.5, 19.3]],
        lot: &[
            [-1015.9, 1194.6],
            [-1048.1, 1194.8],
            [-1047.8, 1213.6],
            [-1015.7, 1213.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_1065",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.95, 2.9, 10.85, 17.98],
        }, // hall
        Section {
            level: 0,
            plan: [2.88, 2.9, 8.95, 8.08],
        }, // living
        Section {
            level: 0,
            plan: [2.88, 8.08, 8.95, 11.99],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.88, 11.99, 8.95, 14.11],
        }, // bath
        Section {
            level: 0,
            plan: [2.88, 14.11, 8.95, 17.98],
        }, // bed
        Section {
            level: 0,
            plan: [10.85, 2.9, 16.93, 8.08],
        }, // living
        Section {
            level: 0,
            plan: [10.85, 8.08, 16.93, 11.99],
        }, // kitchen
        Section {
            level: 0,
            plan: [10.85, 11.99, 16.93, 14.11],
        }, // bath
        Section {
            level: 0,
            plan: [10.85, 14.11, 16.93, 17.98],
        }, // bed
        Section {
            level: 0,
            plan: [0.1, 17.98, 9.2, 22.54],
        }, // bed
        Section {
            level: 0,
            plan: [9.2, 17.98, 12.89, 22.54],
        }, // bed
    ],
};
