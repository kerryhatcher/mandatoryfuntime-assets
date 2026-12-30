//! 1274 Hardeman Ave: a tall narrow house of about 1900 with a grey-brown roof and two small gables in front, let as flats, with a low wall round its lawn.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0244"],
    address: "1274 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of flats of 1 to 3 bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1030.4, 522.7));

pub static HOME: Home = Home {
    at: [-1029.30, 510.26, 162.8],
    floor: 31.05,
    coat: Coat {
        wall: C(0xdfd9ca),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x857c70),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.2, 2.2, 9.0, 20.0], 7.2, 0.35, Crown::Hip(10.9)),
        Part::new([1.4, 2.16, 4.2, 7.0], 7.2, 0.3, Crown::Deep(9.2)).on(6.8),
        Part::new([5.0, 2.16, 7.8, 7.0], 7.2, 0.3, Crown::Deep(9.2)).on(6.8),
    ],
    walls: &[
        (
            On::Front(2.2),
            &[
                hole(Kind::Glazed, &[2.6], 0.48, [0.0, 2.15]),
                sash(&[4.6, 7.53], 0.46, [0.65, 2.75]).panes([2, 1]),
            ],
        ),
        (
            On::Back(20.0),
            &[
                hole(Kind::Glazed, &[4.6], 0.45, [0.0, 2.1]),
                sash(&[1.67, 7.53], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[1.67, 4.6, 7.53], 0.46, [4.35, 6.3]).panes([2, 1]),
            ],
        ),
        (
            On::Left(0.2),
            &[
                sash(&[3.68, 6.65, 9.62, 12.58, 15.55, 18.52], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.68, 6.65, 9.62, 12.58, 15.55, 18.52], 0.46, [4.35, 6.3]).panes([2, 1]),
            ],
        ),
        (
            On::Right(9.0),
            &[
                sash(&[3.68, 6.65, 9.62, 12.58, 15.55, 18.52], 0.46, [0.65, 2.75]).panes([2, 1]),
                sash(&[3.68, 6.65, 9.62, 12.58, 15.55, 18.52], 0.46, [4.35, 6.3]).panes([2, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.2, -0.2, 9.0, 2.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Square(0.12),
            posts: &[
                [0.5, 0.1],
                [1.55, 0.1],
                [3.65, 0.1],
                [5.97, 0.1],
                [8.7, 0.1],
                [0.5, 2.1],
                [8.7, 2.1],
            ],
            rails: &[
                &[[0.7, 0.1], [1.35, 0.1]],
                &[[3.85, 0.1], [5.77, 0.1]],
                &[[6.17, 0.1], [8.5, 0.1]],
                &[[0.5, 0.3], [0.5, 1.9]],
                &[[8.7, 0.3], [8.7, 1.9]],
            ],
            steps: &[([2.6, -0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.8, 20.0, 5.4, 21.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.6, 21.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[2.6, -1.7], [2.6, -6.85]], 1.4)],
        trees: &[
            [-1027.7, 535.4, 4.5, 16.8],
            [-1015.5, 536.5, 7.0, 15.8],
            [-1020.5, 537.0, 7.0, 15.0],
            [-1028.0, 505.5, 3.0, 8.1],
        ],
        lot: &[[-1024.9, 501.9], [-1039.5, 506.0], [-1028.8, 543.0], [-1014.6, 539.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "hardeman_ave_1274",
    storeys: &[[0.0, 3.55], [3.9, 6.6]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [0.2, 2.2, 3.35, 20.0],
        }, // hall
        Section {
            level: 0,
            plan: [3.35, 2.2, 9.0, 7.91],
        }, // living
        Section {
            level: 0,
            plan: [3.35, 7.91, 9.0, 13.23],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.35, 13.23, 9.0, 14.89],
        }, // bath
        Section {
            level: 0,
            plan: [3.35, 14.89, 9.0, 20.0],
        }, // bed
        Section {
            level: 1,
            plan: [0.2, 2.2, 3.35, 17.8],
        }, // landing
        Section {
            level: 1,
            plan: [3.35, 2.2, 9.0, 7.91],
        }, // living
        Section {
            level: 1,
            plan: [3.35, 7.91, 9.0, 13.23],
        }, // kitchen
        Section {
            level: 1,
            plan: [3.35, 13.23, 9.0, 14.89],
        }, // bath
        Section {
            level: 1,
            plan: [3.35, 14.89, 9.0, 20.0],
        }, // bed
        Section {
            level: 1,
            plan: [0.2, 17.8, 3.35, 20.0],
        }, // store
    ],
};
