//! 1623 Lawton Avenue: a wide low house under a grey hip roof, with a flat white porch that bows out in the middle.
//!
//! Sources are in `notes/lawton-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0435"],
    address: "1623 Lawton Ave",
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
            what: "The white porch roof and its bow",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1398.7, 1377.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1394.3, 1402.1));

pub static HOME: Home = Home {
    at: [-1401.44, 1411.38, -0.6],
    floor: 32.35,
    coat: Coat {
        wall: C(0xe8e3d2),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x5e6266),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.61, 3.3, 12.7, 14.4], 3.6, 0.35, Crown::Hip(7.4)),
        Part::new([0.61, 14.4, 4.9, 18.6], 3.5, 0.35, Crown::Deep(5.0)),
        Part::new([8.6, 14.4, 12.7, 18.6], 3.6, 0.35, Crown::Deep(5.6)),
        Part::new([0.04, 31.54, 5.02, 36.55], 3.0, 0.12, Crown::Flat(0.0)),
    ],
    turrets: &[Turret {
        middle: [6.7, 3.6],
        r: 3.4,
        sides: 24,
        from: Some(3.0),
        eaves: 3.4,
        peak: 3.4,
        windows: &[],
    }],
    walls: &[
        (
            On::Front(3.3),
            &[
                hole(Kind::Glazed, &[6.7], 0.48, [0.0, 2.15]),
                sash(&[2.12, 5.14, 8.17, 11.19], 0.46, [0.65, 2.75]),
            ],
        ),
        (On::Back(14.4), &[sash(&[6.61], 0.46, [0.65, 2.75])]),
        (On::Left(0.61), &[sash(&[4.69, 7.46, 10.24, 13.01], 0.46, [0.65, 2.75])]),
        (
            On::Right(12.7),
            &[sash(&[4.69, 7.46, 10.24, 13.01], 0.46, [0.65, 2.75])],
        ),
        (On::Back(18.6), &[hole(Kind::Glazed, &[2.75], 0.45, [0.0, 2.1])]),
        (On::Left(0.61), &[sash(&[16.5], 0.46, [0.65, 2.75])]),
        (On::Right(4.9), &[sash(&[16.5], 0.46, [0.65, 2.75])]),
        (On::Front(14.4), &[sash(&[10.65], 0.36, [3.95, 4.7])]),
        (
            On::Back(18.6),
            &[sash(&[10.65], 0.46, [0.65, 2.75]), sash(&[10.65], 0.36, [3.95, 4.7])],
        ),
        (On::Left(8.6), &[sash(&[16.5], 0.46, [0.65, 2.75])]),
        (On::Right(12.7), &[sash(&[16.5], 0.46, [0.65, 2.75])]),
        (On::Front(31.54), &[hole(Kind::Garage, &[2.53], 1.25, [-0.65, 1.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.61, 1.1, 13.0, 3.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.15),
            posts: &[
                [0.91, 1.4],
                [3.86, 1.4],
                [5.65, 1.4],
                [7.75, 1.4],
                [9.75, 1.4],
                [12.7, 1.4],
                [0.91, 3.2],
                [12.7, 3.2],
            ],
            rails: &[
                &[[1.11, 1.4], [3.66, 1.4]],
                &[[4.06, 1.4], [5.45, 1.4]],
                &[[7.95, 1.4], [9.55, 1.4]],
                &[[9.95, 1.4], [12.5, 1.4]],
                &[[0.91, 1.6], [0.91, 3.0]],
                &[[12.7, 1.6], [12.7, 3.0]],
            ],
            steps: &[([6.7, 1.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.95, 18.6, 3.55, 19.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([2.75, 19.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.7, -0.4], [6.7, -3.8]], 1.4)],
        trees: &[[-1390.5, 1377.5, 2.5, 4.8]],
        lot: &[
            [-1388.8, 1375.0],
            [-1402.6, 1375.1],
            [-1402.9, 1411.8],
            [-1388.3, 1411.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "lawton_ave_1623",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.8, 3.3, 7.5, 14.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.61, 3.3, 5.8, 8.26],
        }, // living
        Section {
            level: 0,
            plan: [0.61, 8.26, 5.8, 10.89],
        }, // bath
        Section {
            level: 0,
            plan: [0.61, 10.89, 5.8, 14.4],
        }, // bed
        Section {
            level: 0,
            plan: [7.5, 3.3, 12.7, 8.13],
        }, // dining
        Section {
            level: 0,
            plan: [7.5, 8.13, 12.7, 9.58],
        }, // bath
        Section {
            level: 0,
            plan: [7.5, 9.58, 12.7, 14.4],
        }, // bed
        Section {
            level: 0,
            plan: [0.61, 14.4, 4.9, 18.6],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.6, 14.4, 12.7, 18.6],
        }, // bed
    ],
};
