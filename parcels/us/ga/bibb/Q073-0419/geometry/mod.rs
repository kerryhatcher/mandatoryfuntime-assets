//! 855 College Street: a house of two storeys under steep roofs with gables, high on a bank above the street.
//!
//! Sources are in `notes/college-street-844-1156.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0419"],
    address: "855 College St",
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
            what: "The rooms: a walking tour tells of two flats made during the war, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-951.3, 1037.2));

pub static HOME: Home = Home {
    at: [-945.11, 1045.30, -62.9],
    floor: 35.30,
    coat: Coat {
        wall: C(0xdcd6c4),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8580),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.64, 2.6, 9.72, 11.65], 7.2, 0.35, Crown::Hip(10.4)),
        Part::new([0.64, 11.65, 8.09, 16.62], 4.0, 0.35, Crown::Shed(On::Front(0.0), 6.0)),
        Part::new([0.73, 37.18, 4.46, 42.84], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([4.9, 2.2, 9.3, 8.0], 7.22, 0.3, Crown::Deep(10.0)),
    ],
    walls: &[
        (On::Front(2.6), &[sash(&[2.15], 0.46, [0.65, 2.75])]),
        (
            On::Front(2.2),
            &[
                hole(Kind::Glazed, &[5.6], 0.48, [0.0, 2.15]),
                sash(&[8.21], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(11.65),
            &[sash(&[8.88], 0.46, [0.65, 2.75]), sash(&[8.88], 0.46, [4.35, 6.3])],
        ),
        (
            On::Left(0.64),
            &[
                sash(&[4.11, 7.12, 10.14], 0.46, [0.65, 2.75]),
                sash(&[4.11, 7.12, 10.14], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Right(9.72),
            &[
                sash(&[4.11, 7.12, 10.14], 0.46, [0.65, 2.75]),
                sash(&[4.11, 7.12, 10.14], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Back(16.62),
            &[
                hole(Kind::Glazed, &[6.23], 0.45, [0.0, 2.1]),
                sash(&[2.5], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Left(0.64), &[sash(&[12.89, 15.38], 0.46, [0.65, 2.75])]),
        (On::Right(8.09), &[sash(&[12.89, 15.38], 0.46, [0.65, 2.75])]),
        (On::Front(37.18), &[hole(Kind::Garage, &[2.59], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.64, 0.1, 9.72, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Doric(0.14),
            posts: &[
                [0.94, 0.4],
                [3.77, 0.4],
                [4.55, 0.4],
                [6.65, 0.4],
                [9.42, 0.4],
                [0.94, 2.5],
                [9.42, 2.5],
            ],
            rails: &[
                &[[1.14, 0.4], [3.57, 0.4]],
                &[[6.85, 0.4], [9.22, 0.4]],
                &[[0.94, 0.6], [0.94, 2.3]],
                &[[9.42, 0.6], [9.42, 2.3]],
            ],
            steps: &[([5.6, 0.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.43, 16.62, 7.03, 17.72],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.23, 17.72], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.9, 8.4],
        half: [0.5, 0.4],
        top: 11.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[5.6, -1.4], [5.6, -7.8]], 1.4)],
        trees: &[
            [-957.0, 1042.0, 3.0, 17.3],
            [-968.5, 1036.5, 5.0, 16.1],
            [-961.5, 1033.5, 3.5, 16.1],
            [-968.5, 1031.0, 3.0, 14.1],
            [-961.5, 1027.0, 7.0, 12.2],
            [-955.0, 1028.0, 5.4, 12.2],
            [-976.0, 1031.0, 3.5, 11.6],
        ],
        lot: &[[-936.7, 1035.5], [-976.6, 1015.1], [-983.4, 1029.4], [-943.7, 1050.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_855",
    storeys: &[[0.0, 3.55], [3.9, 6.6]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.4, 2.6, 6.8, 11.65],
        }, // hall
        Section {
            level: 0,
            plan: [0.64, 2.6, 4.4, 7.81],
        }, // living
        Section {
            level: 0,
            plan: [0.64, 7.81, 4.4, 11.65],
        }, // kitchen
        Section {
            level: 0,
            plan: [6.8, 2.6, 9.72, 7.81],
        }, // living
        Section {
            level: 0,
            plan: [6.8, 7.81, 9.72, 11.65],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.64, 11.65, 8.09, 16.62],
        }, // bed
        Section {
            level: 1,
            plan: [4.4, 2.6, 6.8, 9.45],
        }, // landing
        Section {
            level: 1,
            plan: [0.64, 2.6, 4.4, 7.81],
        }, // living
        Section {
            level: 1,
            plan: [0.64, 7.81, 4.4, 11.65],
        }, // kitchen
        Section {
            level: 1,
            plan: [6.8, 2.6, 9.72, 7.81],
        }, // living
        Section {
            level: 1,
            plan: [6.8, 7.81, 9.72, 11.65],
        }, // kitchen
        Section {
            level: 1,
            plan: [4.4, 9.45, 6.8, 11.65],
        }, // store
        Section {
            level: 0,
            plan: [4.9, 2.2, 9.3, 2.6],
        }, // nook
        Section {
            level: 1,
            plan: [4.9, 2.2, 9.3, 2.6],
        }, // nook
    ],
};
