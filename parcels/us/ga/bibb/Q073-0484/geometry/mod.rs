//! 1005 College Street: a sage green house of 1900 with two storeys, a gable to the street, a wide porch on white columns, and a low wing and car shed behind.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0484"],
    address: "1005 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Sage boards, white trim, gable with a small vent, porch with columns, rail and brick base, dark door, brick steps and walk, brick wall at the pavement, shrubs",
            known: Known::Seen,
            from: "Photos of 2023 in a county planning packet",
        },
        Evidence {
            what: "Sizes of the porch, the main part, the back wing and the car shed",
            known: Known::Measured,
            from: "County floor sketch in the same packet",
        },
        Evidence {
            what: "The rooms: a sketch in a packet names a living room, study, dining room, kitchen, bedroom and bath on the ground floor, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1022.2, 1137.5));

pub static HOME: Home = Home {
    at: [-1014.69, 1147.09, -89.2],
    floor: 34.30,
    coat: Coat {
        wall: C(0xb3bd95),
        boards: Some(0.14),
        base: C(0x8e4a3b),
        trim: C(0xf5f5f0),
        shutter: C(0x2a302e),
        roof: C(0x75787b),
        door: C(0x2c2a28),
    },
    parts: &[
        Part::new([2.9, 2.4, 15.6, 13.7], 7.0, 0.35, Crown::Hip(10.6)),
        Part::new([3.75, 13.7, 15.6, 18.6], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.2)),
        Part::new([0.2, 20.6, 7.2, 26.6], 2.7, 0.35, Crown::Deep(3.9)),
        Part::new([8.7, 2.0, 14.8, 9.0], 7.05, 0.4, Crown::Deep(10.8)),
    ],
    walls: &[
        (On::Front(2.4), &[sash(&[4.49, 7.66], 0.46, [0.65, 2.75])]),
        (
            On::Front(2.0),
            &[
                hole(Kind::Glazed, &[9.4], 0.48, [0.0, 2.15]),
                sash(&[10.84, 14.01], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(13.7), &[sash(&[4.49, 7.66, 10.84, 14.01], 0.46, [4.25, 6.2])]),
        (
            On::Left(2.9),
            &[
                sash(&[3.81, 6.64, 9.46, 12.29], 0.46, [0.65, 2.75]),
                sash(&[3.81, 6.64, 9.46, 12.29], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Right(15.6),
            &[
                sash(&[3.81, 6.64, 9.46, 12.29], 0.46, [0.65, 2.75]),
                sash(&[3.81, 6.64, 9.46, 12.29], 0.46, [4.25, 6.2]),
            ],
        ),
        (On::Back(18.6), &[sash(&[5.23, 8.19, 11.16, 14.12], 0.46, [0.65, 2.55])]),
        (On::Left(3.75), &[sash(&[14.93, 17.38], 0.46, [0.65, 2.55])]),
        (On::Right(15.6), &[sash(&[14.93, 17.38], 0.46, [0.65, 2.55])]),
        (On::Front(20.6), &[sash(&[1.95, 5.45], 0.46, [0.65, 2.35])]),
        (
            On::Back(26.6),
            &[
                hole(Kind::Glazed, &[5.45], 0.45, [0.0, 2.1]),
                sash(&[1.95], 0.46, [0.65, 2.35]),
            ],
        ),
        (On::Left(0.2), &[sash(&[22.1, 25.1], 0.46, [0.65, 2.35])]),
        (On::Right(7.2), &[sash(&[22.1, 25.1], 0.46, [0.65, 2.35])]),
        (On::Front(2.0), &[hole(Kind::Louvre, &[11.75], 0.3, [8.5, 9.3])]),
    ],
    porches: &[
        Porch {
            deck: [3.4, -0.4, 15.4, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Hip(4.3),
            post: Post::Doric(0.17),
            posts: &[
                [3.7, -0.1],
                [6.55, -0.1],
                [8.35, -0.1],
                [10.45, -0.1],
                [12.25, -0.1],
                [15.1, -0.1],
                [3.7, 2.3],
                [15.1, 2.3],
            ],
            rails: &[
                &[[3.9, -0.1], [6.35, -0.1]],
                &[[6.75, -0.1], [8.15, -0.1]],
                &[[10.65, -0.1], [12.05, -0.1]],
                &[[12.45, -0.1], [14.9, -0.1]],
                &[[3.7, 0.1], [3.7, 2.1]],
                &[[15.1, 0.1], [15.1, 2.1]],
            ],
            steps: &[([9.4, -0.4], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.65, 26.6, 6.25, 27.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.45, 27.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [5.7, 14.0],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.5, 8.1],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-0.2, -6.0], [2.4, -6.0], [2.4, 19.0], [-0.2, 19.0]])],
        paths: &[(Mat::RedPaver, &[[9.4, -1.9], [9.4, -10.3]], 1.4)],
        shrubs: &[
            ([4.4, -1.2], 0.6, 1.0, Mat::DarkLeaf),
            ([5.8, -1.2], 0.6, 1.0, Mat::DarkLeaf),
            ([7.2, -1.2], 0.5, 1.0, Mat::DarkLeaf),
            ([12.0, -1.2], 0.6, 1.0, Mat::DarkLeaf),
            ([13.4, -1.2], 0.6, 1.0, Mat::DarkLeaf),
            ([14.8, -1.2], 0.5, 1.0, Mat::DarkLeaf),
        ],
        trees: &[[-1043.0, 1133.5, 7.0, 19.9]],
        lot: &[
            [-1016.2, 1130.0],
            [-1048.6, 1130.8],
            [-1048.8, 1146.6],
            [-1015.9, 1145.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_1005",
    storeys: &[[0.0, 3.45], [3.8, 6.5]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.0, 2.4, 10.6, 13.7],
        }, // hall
        Section {
            level: 0,
            plan: [2.9, 2.4, 7.0, 7.63],
        }, // living
        Section {
            level: 0,
            plan: [2.9, 7.63, 7.0, 11.4],
        }, // study
        Section {
            level: 0,
            plan: [2.9, 11.4, 7.0, 13.7],
        }, // bath
        Section {
            level: 0,
            plan: [10.6, 2.4, 15.6, 5.97],
        }, // dining
        Section {
            level: 0,
            plan: [10.6, 5.97, 15.6, 10.11],
        }, // kitchen
        Section {
            level: 0,
            plan: [10.6, 10.11, 15.6, 13.7],
        }, // bed
        Section {
            level: 1,
            plan: [7.0, 2.4, 10.15, 11.5],
        }, // landing
        Section {
            level: 1,
            plan: [2.9, 2.4, 7.0, 8.05],
        }, // bed
        Section {
            level: 1,
            plan: [2.9, 8.05, 7.0, 13.7],
        }, // bed
        Section {
            level: 1,
            plan: [10.15, 2.4, 15.6, 4.94],
        }, // bath
        Section {
            level: 1,
            plan: [10.15, 4.94, 15.6, 10.15],
        }, // bed
        Section {
            level: 1,
            plan: [10.15, 10.15, 15.6, 13.7],
        }, // study
        Section {
            level: 1,
            plan: [7.0, 11.5, 10.15, 13.7],
        }, // bath
        Section {
            level: 0,
            plan: [8.7, 2.0, 14.8, 2.4],
        }, // nook
        Section {
            level: 1,
            plan: [8.7, 2.0, 14.8, 2.4],
        }, // nook
    ],
};
