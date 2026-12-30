//! 206 College Street: a tall house of about 1890, now flats, under grey hip roofs with four chimneys and a deep front porch.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0162"],
    address: "206 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, windows, doors and porch posts of all sides: no photo was found, so they follow the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of flats of one bedroom and one bath, but no plan or photo was found, so all walls, doors and the stair are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1044.0, -140.0));

pub static HOME: Home = Home {
    at: [-1057.39, -143.45, 73.9],
    floor: 33.2,
    coat: Coat {
        wall: C(0xe6e2d6),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x8a8b88),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.4, 4.3, 15.4, 15.6], 8.6, 0.4, Crown::Hip(12.0)),
        Part::new([5.4, 3.6, 11.4, 8.0], 8.6, 0.4, Crown::Deep(11.6)),
        Part::new([2.2, 15.6, 11.9, 22.1], 8.0, 0.3, Crown::Hip(9.8)),
        Part::new([11.9, 15.6, 14.8, 18.0], 8.4, 0.1, Crown::Flat(0.0)),
        Part::new([2.1, 22.1, 8.9, 25.0], 3.5, 0.2, Crown::Shed(On::Front(0.0), 4.4)),
    ],
    walls: &[
        (
            On::Front(4.3),
            &[
                sash(&[2.4, 3.9, 13.0], 0.48, [0.5, 2.8]),
                sash(&[2.9, 13.2], 0.5, [4.9, 7.0]),
            ],
        ),
        (
            On::Front(3.6),
            &[
                hole(Kind::Entrance, &[8.4], 0.5, [0.0, 2.4]),
                sash(&[7.2, 9.6], 0.5, [4.9, 7.0]),
                hole(Kind::Fixed([3, 2]), &[8.4], 0.5, [9.2, 10.3]),
            ],
        ),
        (
            On::Right(15.4),
            &[
                sash(&[6.53, 10.0, 13.47], 0.5, [0.6, 2.8]),
                sash(&[6.53, 10.0, 13.47], 0.5, [4.9, 7.0]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[6.53, 10.0, 13.47], 0.5, [0.6, 2.8]),
                sash(&[6.53, 10.0, 13.47], 0.5, [4.9, 7.0]),
            ],
        ),
        (
            On::Left(2.2),
            &[
                sash(&[17.45, 20.35], 0.48, [0.6, 2.6]),
                sash(&[17.45, 20.35], 0.48, [4.9, 6.8]),
            ],
        ),
        (
            On::Right(11.9),
            &[sash(&[20.1], 0.48, [0.6, 2.6]), sash(&[20.1], 0.48, [4.9, 6.8])],
        ),
        (On::Back(22.1), &[sash(&[4.1, 7.1, 10.1], 0.48, [5.0, 6.8])]),
        (On::Back(25.0), &[sash(&[3.95, 7.05], 0.48, [0.8, 2.4])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.3, 14.5, 3.6],
            y: [-0.06, 3.5],
            beam: 0.6,
            over: 0.3,
            roof: Crown::Shed(On::Back(0.0), 4.75),
            post: Post::Doric(0.2),
            posts: &[
                [0.6, 0.6],
                [3.6, 0.6],
                [6.6, 0.6],
                [10.2, 0.6],
                [12.4, 0.6],
                [14.1, 0.6],
            ],
            rails: &[
                &[[0.8, 0.6], [3.4, 0.6]],
                &[[3.8, 0.6], [6.4, 0.6]],
                &[[10.4, 0.6], [12.2, 0.6]],
                &[[12.6, 0.6], [13.9, 0.6]],
                &[[0.6, 3.5], [0.6, 0.8]],
                &[[14.1, 0.8], [14.1, 3.5]],
            ],
            steps: &[([8.4, 0.3], On::Front(0.0), 2.4, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.4, 3.6, 5.4, 4.3],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.4, 3.6, 14.5, 4.3],
            y: [-0.06, 3.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.0, 22.1, 11.8, 24.4],
            y: [-0.06, 2.5],
            beam: 0.3,
            over: 0.25,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.09),
            posts: &[[9.2, 24.2], [11.6, 24.2]],
            steps: &[([10.4, 24.4], On::Back(0.0), 1.3, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.4, 6.2],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [1.2, 11.6],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.6, 9.8],
            half: [0.8, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [6.0, 15.2],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[0.4, -0.9], [6.8, -0.9], [6.8, 0.2], [0.4, 0.2]],
            &[[10.0, -0.9], [14.3, -0.9], [14.3, 0.2], [10.0, 0.2]],
        ],
        paved: &[(Mat::Concrete, &[[15.9, -6.2], [18.6, -6.2], [18.6, 4.0], [15.9, 4.0]])],
        paths: &[(Mat::Concrete, &[[8.4, -1.2], [8.4, -6.0]], 1.8)],
        hedges: &[
            (&[[0.8, -0.4], [6.4, -0.4]], 0.7, 0.7),
            (&[[10.4, -0.4], [13.9, -0.4]], 0.7, 0.7),
        ],
        trees: &[
            [-1016.5, -141.0, 6.0, 32.8],
            [-1015.5, -147.5, 6.0, 32.8],
            [-1023.5, -135.0, 3.5, 11.5],
            [-1033.0, -133.0, 2.5, 8.0],
        ],
        lot: &[
            [-1013.5, -156.3],
            [-1058.9, -142.3],
            [-1053.6, -124.5],
            [-1008.2, -138.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_206",
    storeys: &[[0.0, 3.95], [4.3, 7.65]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [5.4, 3.6, 11.4, 11.0],
        }, // hall
        Section {
            level: 0,
            plan: [0.4, 4.3, 5.4, 8.3],
        }, // living
        Section {
            level: 0,
            plan: [0.4, 8.3, 5.4, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [5.4, 11.0, 7.6, 15.6],
        }, // kitchen
        Section {
            level: 0,
            plan: [7.6, 11.0, 9.4, 15.6],
        }, // hall
        Section {
            level: 0,
            plan: [9.4, 11.0, 11.4, 15.6],
        }, // bath
        Section {
            level: 0,
            plan: [11.4, 4.3, 15.4, 8.2],
        }, // living
        Section {
            level: 0,
            plan: [11.4, 8.2, 15.4, 15.6],
        }, // bed
        Section {
            level: 0,
            plan: [2.2, 15.6, 5.6, 22.1],
        }, // living
        Section {
            level: 0,
            plan: [5.6, 15.6, 11.9, 22.1],
        }, // kitchen
        Section {
            level: 0,
            plan: [11.9, 15.6, 14.8, 18.0],
        }, // bath
        Section {
            level: 1,
            plan: [5.4, 3.6, 11.4, 11.0],
        }, // landing
        Section {
            level: 1,
            plan: [0.4, 4.3, 5.4, 8.3],
        }, // living
        Section {
            level: 1,
            plan: [0.4, 8.3, 5.4, 15.6],
        }, // bed
        Section {
            level: 1,
            plan: [5.4, 11.0, 7.6, 15.6],
        }, // kitchen
        Section {
            level: 1,
            plan: [7.6, 11.0, 9.4, 15.6],
        }, // hall
        Section {
            level: 1,
            plan: [9.4, 11.0, 11.4, 15.6],
        }, // bath
        Section {
            level: 1,
            plan: [11.4, 4.3, 15.4, 8.2],
        }, // living
        Section {
            level: 1,
            plan: [11.4, 8.2, 15.4, 15.6],
        }, // bed
        Section {
            level: 1,
            plan: [2.2, 15.6, 5.6, 22.1],
        }, // living
        Section {
            level: 1,
            plan: [5.6, 15.6, 11.9, 22.1],
        }, // kitchen
        Section {
            level: 1,
            plan: [11.9, 15.6, 14.8, 18.0],
        }, // bath
    ],
};
