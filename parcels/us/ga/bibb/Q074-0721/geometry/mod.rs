//! 312 College Street: a large white house of 1880 with a gallery on both floors, on round columns in pairs, and a gable over it.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0721"],
    address: "312 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges of all parts, the garages behind, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: boards, galleries, columns in pairs, balustrade, gable, windows with black shutters, door, brick steps and shrubs",
            known: Known::Seen,
            from: "Photo of 2019, University of North Florida, George Lansing Taylor Jr.",
        },
        Evidence {
            what: "French doors to the galleries, the back with its red deck, iron winding stair and two doors, the four garage doors, the drive, the paved yard and the white fence",
            known: Known::Seen,
            from: "Photos of a sale listing of 2026, looked at only",
        },
        Evidence {
            what: "The upper flat on the left: front room with two French doors, small room over the hall, dining room with a mantel behind, white boarded kitchen, green bath, two bedrooms with mantels",
            known: Known::Seen,
            from: "Photos of a sale listing of 2026, looked at only",
        },
        Evidence {
            what: "The windows of the sides, the sizes of the rooms of that flat, how its back rooms join, and all rooms of the other flats: no plan was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-961.0, 25.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-990.0, 35.0));

pub static HOME: Home = Home {
    at: [-1004.32, 30.06, 73.1],
    floor: 41.2,
    coat: Coat {
        wall: C(0xeceae4),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf2f0ea),
        shutter: C(0x22252a),
        roof: C(0x6d6e70),
        door: C(0x2b2422),
    },
    parts: &[
        Part::new([2.6, 3.9, 10.8, 15.6], 7.7, 0.35, Crown::Deep(10.6)),
        Part::new([2.2, 4.4, 16.6, 15.6], 7.7, 0.35, Crown::Hip(10.7)),
        Part::new([0.9, 15.6, 7.1, 26.6], 7.5, 0.35, Crown::Deep(9.2)),
        Part::new([11.5, 15.6, 18.0, 26.5], 7.5, 0.35, Crown::Deep(9.4)),
        Part::new([7.1, 15.6, 11.5, 23.6], 7.8, 0.05, Crown::Flat(0.0)),
        Part::new([0.1, 8.5, 2.2, 14.0], 4.3, 0.15, Crown::Flat(0.0)),
        // The garages behind.
        Part::new([0.2, 38.4, 15.4, 45.8], 2.5, 0.3, Crown::Hip(3.7)),
    ],
    walls: &[
        (
            On::Front(3.9),
            &[
                hole(Kind::Glazed, &[9.1], 0.55, [0.0, 2.3]).head(Head::Cornice),
                hole(Kind::Glazed, &[3.6, 6.0], 0.5, [0.0, 2.6]).shutters(),
                hole(Kind::Glazed, &[3.8, 6.4], 0.5, [3.6, 6.2]).shutters(),
                sash(&[9.1], 0.45, [4.2, 6.1]).shutters(),
                hole(Kind::Louvre, &[6.7], 0.35, [8.5, 9.3]),
            ],
        ),
        (
            On::Front(4.4),
            &[
                hole(Kind::Glazed, &[12.3, 14.9], 0.5, [0.0, 2.6]).shutters(),
                sash(&[12.0, 14.6], 0.48, [4.2, 6.1]).shutters(),
            ],
        ),
        (
            On::Right(16.6),
            &[
                sash(&[6.4, 9.4, 12.6], 0.48, [0.5, 2.5]).shutters(),
                sash(&[6.4, 9.4, 12.6], 0.48, [4.3, 6.2]).shutters(),
            ],
        ),
        (
            On::Right(18.0),
            &[
                sash(&[17.6, 20.6, 23.8], 0.48, [0.5, 2.5]),
                sash(&[17.6, 20.6, 23.8], 0.48, [4.3, 6.2]),
            ],
        ),
        (
            On::Left(2.2),
            &[
                sash(&[6.4], 0.48, [0.5, 2.5]).shutters(),
                sash(&[6.4, 9.4, 12.6], 0.48, [4.7, 6.4]),
            ],
        ),
        (On::Left(0.1), &[sash(&[9.8, 11.2, 12.6], 0.45, [0.6, 2.5])]),
        (
            On::Left(0.9),
            &[
                sash(&[17.6, 20.6, 23.8], 0.48, [0.5, 2.5]),
                sash(&[17.5, 18.6, 22.2, 24.8], 0.48, [4.3, 6.2]),
            ],
        ),
        (
            On::Back(26.6),
            &[sash(&[2.8, 5.2], 0.48, [0.5, 2.5]), sash(&[2.8, 5.2], 0.48, [4.3, 6.2])],
        ),
        (
            On::Back(26.5),
            &[
                sash(&[13.4, 16.0], 0.48, [0.5, 2.5]),
                sash(&[13.4, 16.0], 0.48, [4.3, 6.2]),
            ],
        ),
        (
            On::Back(23.6),
            &[
                hole(Kind::Glazed, &[7.9, 10.7], 0.45, [0.0, 2.1]),
                hole(Kind::Glazed, &[9.3], 0.42, [3.6, 5.7]),
                sash(&[7.9, 10.7], 0.35, [5.0, 6.1]),
            ],
        ),
        (
            On::Front(38.4),
            &[hole(Kind::Garage, &[2.2, 5.9, 9.6, 13.3], 1.35, [-0.8, 1.5])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.9, 0.2, 16.7, 3.9],
            y: [-0.06, 2.95],
            beam: 0.45,
            over: 0.25,
            post: Post::Doric(0.15),
            posts: &[
                [2.2, 0.5],
                [2.65, 0.5],
                [6.95, 0.5],
                [7.4, 0.5],
                [10.6, 0.5],
                [11.05, 0.5],
                [15.95, 0.5],
                [16.4, 0.5],
                [2.2, 3.5],
                [16.4, 3.5],
            ],
            rails: &[
                &[[2.8, 0.5], [6.8, 0.5]],
                &[[11.2, 0.5], [15.8, 0.5]],
                &[[2.2, 3.4], [2.2, 0.7]],
                &[[16.4, 0.7], [16.4, 4.3]],
            ],
            steps: &[([9.0, 0.2], On::Front(0.0), 2.2, Mat::RedBrick)],
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.9, 0.2, 16.7, 3.9],
            y: [3.58, 6.55],
            beam: 0.55,
            over: 0.4,
            roof: Crown::Shed(On::Back(0.0), 7.7),
            post: Post::Doric(0.13),
            posts: &[
                [2.2, 0.5],
                [2.65, 0.5],
                [6.95, 0.5],
                [7.4, 0.5],
                [10.6, 0.5],
                [11.05, 0.5],
                [15.95, 0.5],
                [16.4, 0.5],
            ],
            rails: &[&[[2.2, 3.8], [2.2, 0.5], [16.4, 0.5], [16.4, 4.3]]],
            ..Porch::EMPTY
        },
        // The red deck at the back.
        // The right half of the front stands back a little.
        Porch {
            deck: [10.8, 3.9, 16.6, 4.4],
            y: [-0.06, 2.95],
            roof: Crown::Bare,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.8, 3.9, 16.6, 4.4],
            y: [3.58, 6.55],
            roof: Crown::Bare,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.2, 23.6, 11.4, 26.7],
            y: [-0.06, 3.0],
            roof: Crown::Bare,
            rails: &[
                &[[7.3, 23.7], [7.3, 26.6], [8.4, 26.6]],
                &[[10.2, 26.6], [11.3, 26.6], [11.3, 23.7]],
            ],
            steps: &[([9.3, 26.7], On::Back(0.0), 1.5, Mat::Maroon)],
            floor: Mat::Maroon,
            ..Porch::EMPTY
        },
    ],
    // The iron winding stair to the upper door: its post, its landing and its treads.
    lumps: &[
        ([9.24, 24.69, 9.36, 24.81], -0.06, 4.5, C(0x1d1f22)),
        ([8.85, 23.62, 9.75, 24.3], 3.5, 3.56, C(0x1d1f22)),
        ([9.18, 24.86, 9.57, 25.46], 0.12, 0.16, C(0x1d1f22)),
        ([9.28, 24.83, 9.76, 25.39], 0.33, 0.37, C(0x1d1f22)),
        ([9.36, 24.75, 9.91, 25.25], 0.53, 0.57, C(0x1d1f22)),
        ([9.41, 24.66, 10.00, 25.06], 0.74, 0.78, C(0x1d1f22)),
        ([9.42, 24.52, 10.02, 24.89], 0.95, 0.99, C(0x1d1f22)),
        ([9.39, 24.33, 9.96, 24.79], 1.15, 1.19, C(0x1d1f22)),
        ([9.32, 24.17, 9.83, 24.70], 1.36, 1.40, C(0x1d1f22)),
        ([9.23, 24.06, 9.66, 24.65], 1.57, 1.61, C(0x1d1f22)),
        ([9.11, 24.03, 9.46, 24.63], 1.78, 1.82, C(0x1d1f22)),
        ([8.91, 24.07, 9.36, 24.65], 1.98, 2.02, C(0x1d1f22)),
        ([8.74, 24.19, 9.27, 24.71], 2.19, 2.23, C(0x1d1f22)),
        ([8.63, 24.35, 9.21, 24.80], 2.40, 2.44, C(0x1d1f22)),
        ([8.58, 24.55, 9.18, 24.91], 2.60, 2.64, C(0x1d1f22)),
        ([8.61, 24.67, 9.20, 25.10], 2.81, 2.85, C(0x1d1f22)),
        ([8.71, 24.77, 9.25, 25.27], 3.02, 3.06, C(0x1d1f22)),
        ([8.87, 24.83, 9.33, 25.40], 3.23, 3.27, C(0x1d1f22)),
    ],
    awnings: &[
        Awning {
            on: On::Back(23.6),
            span: [7.3, 8.5],
            top: 2.6,
            down: 0.25,
            out: 0.7,
            edge: 0.12,
            ink: C(0x26282b),
        },
        Awning {
            on: On::Back(23.6),
            span: [10.1, 11.3],
            top: 2.6,
            down: 0.25,
            out: 0.7,
            edge: 0.12,
            ink: C(0x26282b),
        },
        Awning {
            on: On::Back(23.6),
            span: [8.7, 9.9],
            top: 6.2,
            down: 0.25,
            out: 0.7,
            edge: 0.12,
            ink: C(0x26282b),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[1.6, -3.0], [7.6, -3.0], [7.6, 0.1], [1.6, 0.1]],
            &[[10.4, -3.0], [17.0, -3.0], [17.0, 0.1], [10.4, 0.1]],
        ],
        paved: &[
            (Mat::Asphalt, &[[-2.0, 28.6], [18.8, 28.6], [18.8, 38.2], [-2.0, 38.2]]),
            (Mat::Asphalt, &[[-2.0, -4.0], [-0.2, -4.0], [-0.2, 28.6], [-2.0, 28.6]]),
        ],
        paths: &[(Mat::Concrete, &[[9.0, -1.4], [9.0, -10.4]], 1.8)],
        shrubs: &[
            ([3.4, -1.5], 1.35, 1.7, Mat::DarkLeaf),
            ([6.3, -1.5], 1.0, 1.4, Mat::FreshLeaf),
            ([11.7, -1.5], 1.05, 1.5, Mat::DarkLeaf),
            ([14.7, -1.5], 1.4, 1.8, Mat::DarkLeaf),
        ],
        fences: &[
            (&[[20.6, 3.3], [20.0, 24.5]], 1.8, Fence::Boards),
            (&[[-2.6, 14.5], [-2.6, 38.0]], 1.6, Fence::Picket),
        ],
        // The brick lattice wall along the drive.
        walls: &[(&[[-2.4, -3.8], [-2.5, 14.2]], 0.22, 1.0, Mat::RedBrick)],
        coolers: &[[-0.4, 40.6]],
        trees: &[[-962.5, 35.6, 6.0, 27.6], [-955.0, 34.5, 5.0, 25.8]],
        lot: &[[-952.7, 36.0], [-959.4, 14.2], [-1008.9, 29.2], [-1002.2, 51.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_312",
    storeys: &[[0.0, 3.2], [3.58, 6.9]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.9, 4.4, 10.3, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [2.2, 4.4, 7.9, 8.58],
        }, // living
        Section {
            level: 0,
            plan: [2.2, 8.58, 7.9, 11.91],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.2, 11.91, 7.9, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [10.3, 4.4, 16.6, 8.58],
        }, // living
        Section {
            level: 0,
            plan: [10.3, 8.58, 16.6, 11.91],
        }, // kitchen
        Section {
            level: 0,
            plan: [10.3, 11.91, 16.6, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [11.5, 15.6, 18.0, 26.5],
        }, // bed
        Section {
            level: 0,
            plan: [0.9, 15.6, 7.1, 26.6],
        }, // bed
        Section {
            level: 0,
            plan: [7.1, 15.6, 11.5, 23.6],
        }, // store
        Section {
            level: 0,
            plan: [0.1, 8.5, 2.2, 14.0],
        }, // store
        Section {
            level: 1,
            plan: [7.9, 6.9, 10.3, 13.4],
        }, // landing
        Section {
            level: 1,
            plan: [7.9, 4.4, 10.3, 6.9],
        }, // small room over the hall
        Section {
            level: 1,
            plan: [2.2, 4.4, 7.9, 8.58],
        }, // front room
        Section {
            level: 1,
            plan: [2.2, 8.58, 7.9, 12.0],
        }, // dining room
        Section {
            level: 1,
            plan: [2.2, 12.0, 5.2, 15.6],
        }, // kitchen
        Section {
            level: 1,
            plan: [5.2, 12.0, 7.9, 13.8],
        }, // bath
        Section {
            level: 1,
            plan: [5.2, 13.8, 7.9, 15.6],
        }, // laundry
        Section {
            level: 1,
            plan: [10.3, 4.4, 16.6, 8.58],
        }, // living
        Section {
            level: 1,
            plan: [10.3, 8.58, 16.6, 11.91],
        }, // kitchen
        Section {
            level: 1,
            plan: [10.3, 11.91, 16.6, 15.6],
        }, // bed
        Section {
            level: 1,
            plan: [11.5, 15.6, 18.0, 26.5],
        }, // bed
        Section {
            level: 1,
            plan: [0.9, 15.6, 7.1, 20.5],
        }, // bedroom
        Section {
            level: 1,
            plan: [0.9, 20.5, 7.1, 26.6],
        }, // bedroom
        Section {
            level: 1,
            plan: [7.1, 15.6, 11.5, 23.6],
        }, // bed
        Section {
            level: 1,
            plan: [7.9, 13.4, 10.3, 15.6],
        }, // store
        Section {
            level: 0,
            plan: [2.6, 3.9, 10.8, 4.4],
        }, // nook
        Section {
            level: 1,
            plan: [2.6, 3.9, 10.8, 4.4],
        }, // nook
    ],
};
