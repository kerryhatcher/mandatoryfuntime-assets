//! 163 College Street: a pale yellow mansion of about 1900 behind a great porch of Corinthian columns, at the corner of Walnut Street.
//!
//! The columns stand in pairs on tall pedestals, and the two pairs in the middle carry a bowed gable. Sources are in
//! `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0151"],
    address: "163 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridge and chimneys, the terraces at both sides, the steps, the walks and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "The front: colours, columns in pairs on pedestals, bowed gable, door and windows, steps and urns",
            known: Known::Seen,
            from: "Photo of 2019, University of North Florida, George Lansing Taylor Jr.",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and the look of the low part behind",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 3 baths and a half, but no plan or photo was found, so walls, doors and stair are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1127.0, -214.0));

const YELLOW: u32 = 0xe9dcae;

pub static HOME: Home = Home {
    at: [-1116.85, -209.87, -103.8],
    floor: 30.5,
    coat: Coat {
        wall: C(YELLOW),
        boards: Some(0.16),
        base: C(0xe6e3da),
        trim: C(0xeeece4),
        shutter: C(0x2a302e),
        roof: C(0x5c534c),
        door: C(0x26211e),
    },
    parts: &[
        Part::new([2.0, 4.4, 14.4, 18.8], 7.0, 0.0, Crown::Bare),
        Part::new([0.1, 10.8, 2.0, 16.6], 7.0, 0.0, Crown::Bare),
        Part::new([14.4, 10.8, 15.4, 17.0], 7.0, 0.0, Crown::Bare),
        // What the columns carry, with the roof over it.
        Part::new([1.6, 1.4, 14.2, 18.8], 7.75, 0.45, Crown::Hip(10.7))
            .on(6.75)
            .ink(C(0xeeece4))
            .brackets(),
        Part::new([0.1, 10.8, 15.4, 17.0], 7.75, 0.45, Crown::Hip(9.9))
            .on(7.0)
            .ink(C(0xeeece4))
            .brackets(),
        Part::new([9.4, 16.4, 14.3, 19.2], 7.6, 0.05, Crown::Flat(0.0)).on(7.0),
        Part::new([2.6, 18.8, 10.8, 23.4], 3.0, 0.2, Crown::Shed(On::Front(0.0), 3.6)),
    ],
    walls: &[
        (
            On::Front(4.4),
            &[
                hole(Kind::Entrance, &[8.2], 0.62, [0.0, 2.7]).head(Head::Hood),
                sash(&[4.4, 12.0], 0.6, [0.5, 2.9]).head(Head::Hood),
                sash(&[4.4, 8.2, 12.0], 0.55, [4.2, 6.1]),
            ],
        ),
        (
            On::Right(14.4),
            &[sash(&[6.0, 8.6], 0.5, [0.6, 2.9]), sash(&[6.0, 8.6], 0.5, [4.2, 6.1])],
        ),
        (
            On::Right(15.4),
            &[
                sash(&[12.4, 15.2], 0.5, [0.6, 2.9]),
                sash(&[12.4, 15.2], 0.5, [4.2, 6.1]),
            ],
        ),
        (
            On::Left(2.0),
            &[
                hole(Kind::Glazed, &[7.8], 0.5, [0.0, 2.4]),
                sash(&[5.8, 9.6], 0.45, [0.6, 2.9]),
                sash(&[6.0, 8.8], 0.5, [4.2, 6.1]),
            ],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[12.4, 15.0], 0.5, [0.6, 2.9]),
                sash(&[12.4, 15.0], 0.5, [4.2, 6.1]),
            ],
        ),
        (
            On::Back(18.8),
            &[sash(&[4.4, 7.4, 12.6], 0.5, [4.2, 6.1]), sash(&[12.6], 0.5, [0.8, 2.6])],
        ),
        (
            On::Back(23.4),
            &[
                hole(Kind::Glazed, &[7.8], 0.45, [0.0, 2.1]),
                sash(&[4.2, 5.8, 9.6], 0.45, [0.9, 2.2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.3, 0.4, 14.6, 4.4],
            y: [-0.02, 6.75],
            roof: Crown::Bare,
            post: Post::Raised(0.27, 1.45),
            posts: &[
                [2.0, 1.75],
                [2.0, 3.0],
                [5.2, 1.1],
                [6.1, 1.1],
                [10.2, 1.1],
                [11.1, 1.1],
                [13.8, 1.75],
                [13.8, 3.0],
            ],
            steps: &[([8.0, 0.4], On::Front(0.0), 8.2, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        // The bowed gable over the two pairs in the middle.
        Porch {
            deck: [4.7, 0.6, 11.6, 1.6],
            y: [6.75, 6.75],
            beam: 1.0,
            over: 0.3,
            roof: Crown::Bow(8.95),
            floor: Mat::Trim,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.6, 0.6, 1.3, 9.4],
            y: [-0.02, 3.0],
            roof: Crown::Bare,
            steps: &[([-0.6, 7.8], On::Left(0.0), 1.3, Mat::Concrete)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.6, 0.8, 16.5, 10.8],
            y: [-0.02, 3.0],
            roof: Crown::Bare,
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.6, 23.4, 9.0, 24.6],
            y: [-0.06, 2.4],
            roof: Crown::Bare,
            steps: &[([7.8, 24.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.9, 10.6],
            half: [0.6, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.6, 7.4],
            half: [0.4, 0.55],
            top: 10.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.9, 13.8],
            half: [0.4, 0.5],
            top: 10.0,
            ink: C(0x8a4a38),
        },
    ],
    lumps: &[
        ([3.3, -2.4, 3.85, 0.4], -2.4, 0.25, C(0xe6e3da)),
        ([12.15, -2.4, 12.7, 0.4], -2.4, 0.25, C(0xe6e3da)),
        ([-0.63, 0.47, 0.0, 1.1], -0.3, 0.75, C(0xe6e3da)),
        ([15.9, 0.67, 16.53, 1.3], -0.3, 0.75, C(0xe6e3da)),
    ],
    urns: &[([-0.3, 0.8], 0.75, 0.6), ([16.2, 1.0], 0.75, 0.6)],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Dirt, &[[14.6, 39.4], [14.3, 31.0], [3.2, 31.1], [3.1, 39.6]])],
        paths: &[
            (Mat::Concrete, &[[8.1, -3.5], [8.2, -10.5]], 2.3),
            (Mat::Concrete, &[[7.8, 24.4], [7.7, 31.8]], 1.7),
        ],
        trees: &[
            [-1149.0, -201.5, 7.0, 19.1],
            [-1120.5, -204.5, 2.5, 15.3],
            [-1146.0, -189.5, 4.5, 11.0],
        ],
        lot: &[
            [-1115.4, -229.6],
            [-1160.1, -218.7],
            [-1154.5, -196.4],
            [-1152.5, -185.4],
            [-1107.1, -194.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_163",
    storeys: &[[0.0, 3.3], [3.65, 6.6]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.7, 4.4, 9.6, 18.8],
        }, // hall
        Section {
            level: 0,
            plan: [2.0, 4.4, 6.7, 10.95],
        }, // parlor
        Section {
            level: 0,
            plan: [2.0, 10.95, 6.7, 18.8],
        }, // living
        Section {
            level: 0,
            plan: [9.6, 4.4, 14.4, 11.6],
        }, // dining
        Section {
            level: 0,
            plan: [9.6, 11.6, 14.4, 18.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [6.7, 4.4, 9.6, 16.4],
        }, // landing
        Section {
            level: 1,
            plan: [6.7, 16.4, 9.6, 18.8],
        }, // bath
        Section {
            level: 1,
            plan: [2.0, 4.4, 6.7, 11.6],
        }, // bed
        Section {
            level: 1,
            plan: [2.0, 11.6, 6.7, 18.8],
        }, // bed
        Section {
            level: 1,
            plan: [9.6, 4.4, 14.4, 9.3],
        }, // bed
        Section {
            level: 1,
            plan: [9.6, 9.3, 14.4, 14.0],
        }, // bath
        Section {
            level: 1,
            plan: [9.6, 14.0, 14.4, 18.8],
        }, // bed
        Section {
            level: 0,
            plan: [0.1, 10.8, 2.0, 16.6],
        }, // empty
        Section {
            level: 0,
            plan: [14.4, 10.8, 15.4, 17.0],
        }, // empty
        Section {
            level: 1,
            plan: [0.1, 10.8, 2.0, 16.6],
        }, // study
        Section {
            level: 1,
            plan: [14.4, 10.8, 15.4, 17.0],
        }, // empty
    ],
};
