//! 885 College Street: a large Queen Anne house with porches on two floors, two gables and a light metal roof.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0418"],
    address: "885 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Tan boards, white trim, porch on two floors with turned posts and balusters, gable with three small windows and shingles, second gable, dark green doors, steps in the middle, clipped hedges, crape myrtle, walk",
            known: Known::Seen,
            from: "Photos of 1987 and 2026 in a county planning packet",
        },
        Evidence {
            what: "The light roof, which was to be made black after 2026",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: an application tells of two dwellings since 2016, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-959.8, 1049.8));

pub static HOME: Home = Home {
    at: [-953.16, 1060.52, -62.2],
    floor: 35.37,
    coat: Coat {
        wall: C(0xd9b98f),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf5f3ea),
        shutter: C(0x2a302e),
        roof: C(0xd0d3d2),
        door: C(0x24402f),
    },
    parts: &[
        Part::new([1.2, 2.9, 12.46, 17.45], 7.0, 0.35, Crown::Hip(11.6)),
        Part::new([0.0, 6.71, 1.2, 17.0], 7.0, 0.12, Crown::Flat(0.0)),
        Part::new([0.14, 17.45, 6.87, 23.0], 4.2, 0.12, Crown::Flat(0.0)),
        Part::new([6.87, 17.45, 12.7, 19.53], 3.9, 0.12, Crown::Flat(0.0)),
        Part::new([1.8, 2.4, 6.4, 9.0], 7.05, 0.4, Crown::Deep(11.0)),
        Part::new([8.6, 2.6, 11.8, 8.0], 7.05, 0.3, Crown::Deep(9.4)),
    ],
    walls: &[
        (
            On::Front(2.9),
            &[
                hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15]),
                sash(&[8.24], 0.46, [0.65, 2.75]),
                sash(&[8.24], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Front(2.4),
            &[
                sash(&[2.61, 5.42], 0.46, [0.65, 2.75]),
                sash(&[2.61, 5.42], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Front(2.6),
            &[sash(&[11.05], 0.46, [0.65, 2.75]), sash(&[11.05], 0.46, [4.25, 6.2])],
        ),
        (On::Back(17.45), &[sash(&[2.61, 5.42, 8.24, 11.05], 0.46, [4.25, 6.2])]),
        (
            On::Left(1.2),
            &[sash(&[4.7], 0.46, [0.65, 2.75]), sash(&[4.7], 0.46, [4.25, 6.2])],
        ),
        (
            On::Right(12.46),
            &[
                sash(&[4.35, 7.27, 10.18, 13.08, 15.99], 0.46, [0.65, 2.75]),
                sash(&[4.35, 7.27, 10.18, 13.08, 15.99], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[8.43, 11.86, 15.29], 0.46, [0.65, 2.75]),
                sash(&[8.43, 11.86, 15.29], 0.46, [4.25, 6.2]),
            ],
        ),
        (
            On::Back(23.0),
            &[
                hole(Kind::Glazed, &[5.19], 0.45, [0.0, 2.1]),
                sash(&[1.82], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.14), &[sash(&[18.84, 21.61], 0.46, [0.65, 2.75])]),
        (On::Right(6.87), &[sash(&[21.22], 0.46, [0.65, 2.75])]),
        (On::Back(19.53), &[sash(&[8.33, 11.24], 0.46, [0.65, 2.75])]),
        (On::Right(12.7), &[sash(&[18.49], 0.46, [0.65, 2.75])]),
        (
            On::Front(2.4),
            &[hole(Kind::Fixed([1, 1]), &[3.3, 4.1, 4.9], 0.26, [8.2, 9.2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.2, 0.1, 12.46, 2.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 7.6),
            post: Post::Turned(0.09),
            posts: &[
                [1.5, 0.4],
                [4.16, 0.4],
                [5.95, 0.4],
                [8.05, 0.4],
                [9.5, 0.4],
                [12.16, 0.4],
                [1.5, 2.8],
                [12.16, 2.8],
            ],
            rails: &[
                &[[1.7, 0.4], [3.96, 0.4]],
                &[[4.36, 0.4], [5.75, 0.4]],
                &[[8.25, 0.4], [9.3, 0.4]],
                &[[9.7, 0.4], [11.96, 0.4]],
                &[[1.5, 0.6], [1.5, 2.6]],
                &[[12.16, 0.6], [12.16, 2.6]],
            ],
            steps: &[([7.0, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.39, 23.0, 5.99, 24.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.19, 24.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.4], [7.0, -7.8]], 1.4)],
        shrubs: &[
            ([1.6, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([2.5, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([3.4, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([4.3, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([9.0, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([9.9, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([10.8, -1.0], 0.5, 1.0, Mat::DarkLeaf),
            ([11.7, -1.0], 0.5, 1.0, Mat::DarkLeaf),
        ],
        walls: &[(&[[-1.9, 9.0], [-9.2, -2.8]], 0.3, 0.6, Mat::Concrete)],
        trees: &[[-952.5, 1068.5, 5.5, 13.1], [-981.5, 1032.0, 7.0, 11.8]],
        lot: &[[-943.7, 1050.2], [-983.4, 1029.4], [-985.4, 1033.7], [-953.9, 1071.5]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_885",
    storeys: &[[0.0, 3.45], [3.8, 6.5]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.8, 2.9, 8.9, 17.45],
        }, // hall
        Section {
            level: 0,
            plan: [1.2, 2.9, 5.8, 7.96],
        }, // living
        Section {
            level: 0,
            plan: [1.2, 7.96, 5.8, 11.67],
        }, // kitchen
        Section {
            level: 0,
            plan: [1.2, 11.67, 5.8, 13.77],
        }, // bath
        Section {
            level: 0,
            plan: [1.2, 13.77, 5.8, 17.45],
        }, // bed
        Section {
            level: 0,
            plan: [8.9, 2.9, 12.46, 7.96],
        }, // living
        Section {
            level: 0,
            plan: [8.9, 7.96, 12.46, 11.67],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.9, 11.67, 12.46, 13.77],
        }, // bath
        Section {
            level: 0,
            plan: [8.9, 13.77, 12.46, 17.45],
        }, // bed
        Section {
            level: 0,
            plan: [0.14, 17.45, 6.87, 23.0],
        }, // bed
        Section {
            level: 0,
            plan: [6.87, 17.45, 12.7, 19.53],
        }, // bed
        Section {
            level: 1,
            plan: [4.75, 2.9, 7.55, 15.25],
        }, // landing
        Section {
            level: 1,
            plan: [1.2, 2.9, 4.75, 7.96],
        }, // living
        Section {
            level: 1,
            plan: [1.2, 7.96, 4.75, 11.67],
        }, // kitchen
        Section {
            level: 1,
            plan: [1.2, 11.67, 4.75, 13.77],
        }, // bath
        Section {
            level: 1,
            plan: [1.2, 13.77, 4.75, 17.45],
        }, // bed
        Section {
            level: 1,
            plan: [7.55, 2.9, 12.46, 7.96],
        }, // living
        Section {
            level: 1,
            plan: [7.55, 7.96, 12.46, 11.67],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.55, 11.67, 12.46, 13.77],
        }, // bath
        Section {
            level: 1,
            plan: [7.55, 13.77, 12.46, 17.45],
        }, // bed
        Section {
            level: 1,
            plan: [4.75, 15.25, 7.55, 17.45],
        }, // store
        Section {
            level: 0,
            plan: [1.8, 2.4, 6.4, 2.9],
        }, // nook
        Section {
            level: 1,
            plan: [1.8, 2.4, 6.4, 2.9],
        }, // nook
        Section {
            level: 0,
            plan: [8.6, 2.6, 11.8, 2.9],
        }, // nook
        Section {
            level: 1,
            plan: [8.6, 2.6, 11.8, 2.9],
        }, // nook
    ],
};
