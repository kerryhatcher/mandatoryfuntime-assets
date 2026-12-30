//! 964 Georgia Avenue: a tall house of 1890 under an orange tiled roof with gables, with a round corner bay and a curved porch, now offices.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0226"],
    address: "964 Georgia Ave",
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
            what: "Orange roof with several gables, round bay at the left corner, the curved porch roof, white flat part behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The rooms: a listing tells of office suites, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-624.6, 65.7));

pub static HOME: Home = Home {
    at: [-623.69, 47.90, 155.5],
    floor: 26.03,
    coat: Coat {
        wall: C(0xb89f7c),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0xb5683f),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.27, 5.0, 16.9, 27.0], 8.7, 0.35, Crown::Hip(14.0)),
        Part::new([5.52, 27.0, 15.93, 35.34], 5.2, 0.12, Crown::Flat(0.0)),
        Part::new([9.8, 4.6, 15.6, 13.0], 8.72, 0.4, Crown::Deep(13.2)),
        Part::new([13.0, 12.0, 17.1, 20.0], 8.72, 0.35, Crown::Wide(12.6)),
    ],
    turrets: &[Turret {
        middle: [3.4, 6.6],
        r: 2.3,
        sides: 12,
        from: None,
        eaves: 8.9,
        peak: 13.4,
        windows: &[],
    }],
    walls: &[
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[9.17], 0.48, [0.0, 2.15]),
                sash(&[3.73, 6.66], 0.46, [0.65, 2.52]),
                sash(&[3.73, 6.66, 9.58], 0.46, [6.53, 8.25]),
            ],
        ),
        (
            On::Front(4.6),
            &[
                sash(&[12.51, 14.99], 0.46, [0.65, 2.52]),
                sash(&[12.51, 14.99], 0.46, [6.53, 8.25]),
            ],
        ),
        (
            On::Back(27.0),
            &[
                sash(&[3.77], 0.46, [0.65, 2.52]),
                sash(&[3.77], 0.46, [3.67, 5.38]),
                sash(&[3.73, 6.66, 9.58, 12.51, 15.44], 0.46, [6.53, 8.25]),
            ],
        ),
        (
            On::Left(2.27),
            &[
                sash(&[6.57, 9.71, 12.86, 16.0, 19.14, 22.29, 25.43], 0.46, [0.65, 2.52]),
                sash(&[6.57, 9.71, 12.86, 16.0, 19.14, 22.29, 25.43], 0.46, [3.67, 5.38]),
                sash(&[6.57, 9.71, 12.86, 16.0, 19.14, 22.29, 25.43], 0.46, [6.53, 8.25]),
            ],
        ),
        (
            On::Right(16.9),
            &[
                sash(&[6.57, 9.71, 22.29, 25.43], 0.46, [0.65, 2.52]),
                sash(&[6.57, 9.71, 22.29, 25.43], 0.46, [3.67, 5.38]),
                sash(&[6.57, 9.71, 22.29, 25.43], 0.46, [6.53, 8.25]),
            ],
        ),
        (
            On::Right(17.1),
            &[
                sash(&[12.86, 16.0, 19.14], 0.46, [0.65, 2.52]),
                sash(&[12.86, 16.0, 19.14], 0.46, [3.67, 5.38]),
                sash(&[12.86, 16.0, 19.14], 0.46, [6.53, 8.25]),
            ],
        ),
        (
            On::Back(35.34),
            &[
                hole(Kind::Glazed, &[10.72], 0.45, [0.0, 2.1]),
                sash(&[7.25, 14.19], 0.42, [0.65, 2.2]),
                sash(&[7.25, 10.72, 14.19], 0.42, [3.35, 4.75]),
            ],
        ),
        (
            On::Left(5.52),
            &[
                sash(&[28.39, 31.17, 33.95], 0.42, [0.65, 2.2]),
                sash(&[28.39, 31.17, 33.95], 0.42, [3.35, 4.75]),
            ],
        ),
        (
            On::Right(15.93),
            &[
                sash(&[28.39, 31.17, 33.95], 0.42, [0.65, 2.2]),
                sash(&[28.39, 31.17, 33.95], 0.42, [3.35, 4.75]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.27, 0.6, 15.9, 5.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.2),
            posts: &[
                [2.57, 0.9],
                [5.18, 0.9],
                [7.78, 0.9],
                [8.35, 0.9],
                [10.45, 0.9],
                [12.99, 0.9],
                [15.6, 0.9],
                [2.57, 4.9],
                [15.6, 4.9],
            ],
            rails: &[
                &[[2.77, 0.9], [4.98, 0.9]],
                &[[5.38, 0.9], [7.58, 0.9]],
                &[[10.65, 0.9], [12.79, 0.9]],
                &[[13.19, 0.9], [15.4, 0.9]],
                &[[2.57, 1.1], [2.57, 4.7]],
                &[[15.6, 1.1], [15.6, 4.7]],
            ],
            steps: &[([9.4, 0.6], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.92, 35.34, 11.53, 36.44],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[9.98, 35.39], [9.98, 36.38], [11.47, 36.38], [11.47, 35.39]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [12.4, 17.0],
            half: [0.5, 0.4],
            top: 15.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.0, 20.0],
            half: [0.5, 0.4],
            top: 15.2,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Stone, &[[9.4, -0.9], [9.4, -15.05]], 1.4)],
        lot: &[
            [-636.1, 46.7],
            [-639.4, 48.2],
            [-620.5, 104.4],
            [-609.5, 101.2],
            [-610.7, 90.2],
            [-614.3, 67.7],
            [-619.0, 40.4],
            [-622.2, 41.3],
            [-625.7, 42.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "georgia_ave_964",
    storeys: &[[0.0, 2.87], [3.22, 8.4]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [8.2, 5.0, 10.6, 27.0],
        }, // hall
        Section {
            level: 0,
            plan: [2.27, 5.0, 8.2, 11.49],
        }, // waiting
        Section {
            level: 0,
            plan: [2.27, 11.49, 8.2, 16.65],
        }, // office
        Section {
            level: 0,
            plan: [2.27, 16.65, 8.2, 20.51],
        }, // office
        Section {
            level: 0,
            plan: [2.27, 20.51, 8.2, 27.0],
        }, // meeting
        Section {
            level: 0,
            plan: [10.6, 5.0, 16.9, 10.37],
        }, // office
        Section {
            level: 0,
            plan: [10.6, 10.37, 16.9, 17.36],
        }, // meeting
        Section {
            level: 0,
            plan: [10.6, 17.36, 16.9, 24.34],
        }, // kitchen
        Section {
            level: 0,
            plan: [10.6, 24.34, 16.9, 27.0],
        }, // half
        Section {
            level: 0,
            plan: [5.52, 27.0, 15.93, 35.34],
        }, // laundry
        Section {
            level: 1,
            plan: [8.2, 5.0, 10.6, 24.8],
        }, // landing
        Section {
            level: 1,
            plan: [2.27, 5.0, 8.2, 10.42],
        }, // office
        Section {
            level: 1,
            plan: [2.27, 10.42, 8.2, 15.33],
        }, // office
        Section {
            level: 1,
            plan: [2.27, 15.33, 8.2, 23.62],
        }, // meeting
        Section {
            level: 1,
            plan: [2.27, 23.62, 8.2, 27.0],
        }, // store
        Section {
            level: 1,
            plan: [10.6, 5.0, 16.9, 11.98],
        }, // office
        Section {
            level: 1,
            plan: [10.6, 11.98, 16.9, 15.65],
        }, // half
        Section {
            level: 1,
            plan: [10.6, 15.65, 16.9, 22.98],
        }, // office
        Section {
            level: 1,
            plan: [10.6, 22.98, 16.9, 27.0],
        }, // store
        Section {
            level: 1,
            plan: [8.2, 24.8, 10.6, 27.0],
        }, // bath
        Section {
            level: 0,
            plan: [9.8, 4.6, 15.6, 5.0],
        }, // nook
        Section {
            level: 1,
            plan: [9.8, 4.6, 15.6, 5.0],
        }, // nook
    ],
};
