//! 252 College Street: a large house of two storeys at the corner of Bond Street, by the county from 1840 and now flats, under steep dark roofs.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0178"],
    address: "252 College St",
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
            what: "The rooms: listings tell of flats, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1023.0, -69.0));

pub static HOME: Home = Home {
    at: [-1035.37, -75.57, 74.7],
    floor: 35.5,
    coat: Coat {
        wall: C(0xe3dfd2),
        boards: Some(0.15),
        base: C(0x7a4335),
        trim: C(0xf0ede4),
        shutter: C(0x2a302e),
        roof: C(0x505256),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([3.4, 2.9, 18.8, 13.7], 8.0, 0.4, Crown::Hip(12.2)),
        Part::new([3.2, 13.7, 10.6, 18.4], 7.8, 0.3, Crown::Hip(10.2)),
        Part::new([10.6, 13.7, 16.0, 22.1], 7.8, 0.35, Crown::Deep(11.0)),
        Part::new([13.0, 2.0, 18.4, 5.0], 8.0, 0.35, Crown::Deep(10.6)),
        Part::new([3.6, 18.4, 10.6, 20.4], 3.6, 0.2, Crown::Shed(On::Front(0.0), 4.6)),
    ],
    walls: &[
        (
            On::Front(2.9),
            &[
                hole(Kind::Entrance, &[8.6], 0.5, [0.0, 2.4]),
                sash(&[5.2, 11.4], 0.5, [0.5, 2.8]),
                sash(&[5.2, 8.4, 11.4], 0.48, [4.6, 6.7]),
            ],
        ),
        (
            On::Front(2.0),
            &[
                sash(&[14.6, 16.8], 0.5, [0.5, 2.8]),
                sash(&[14.6, 16.8], 0.5, [4.6, 6.7]),
                hole(Kind::Louvre, &[15.7], 0.4, [8.4, 9.3]),
            ],
        ),
        (
            On::Right(18.8),
            &[
                sash(&[6.7, 9.3, 11.9], 0.48, [0.6, 2.8]),
                sash(&[6.7, 9.3, 11.9], 0.48, [4.6, 6.7]),
            ],
        ),
        (
            On::Right(16.0),
            &[
                sash(&[15.6, 18.0, 20.4], 0.48, [0.6, 2.7]),
                sash(&[15.6, 18.0, 20.4], 0.48, [4.6, 6.6]),
            ],
        ),
        (
            On::Left(3.4),
            &[
                sash(&[5.53, 8.6, 11.67], 0.48, [0.6, 2.8]),
                sash(&[5.53, 8.6, 11.67], 0.48, [4.6, 6.7]),
            ],
        ),
        (
            On::Left(3.2),
            &[
                sash(&[15.15, 17.05], 0.45, [0.6, 2.7]),
                sash(&[15.15, 17.05], 0.45, [4.6, 6.6]),
            ],
        ),
        (
            On::Back(22.1),
            &[
                sash(&[12.3, 14.5], 0.48, [0.6, 2.6]),
                sash(&[12.3, 14.5], 0.48, [4.6, 6.6]),
            ],
        ),
        (
            On::Back(20.4),
            &[
                hole(Kind::Glazed, &[5.4], 0.48, [0.0, 2.1]),
                sash(&[7.6, 9.4], 0.45, [0.8, 2.4]),
            ],
        ),
        (On::Back(18.4), &[sash(&[5.4, 8.6], 0.48, [5.0, 6.8])]),
    ],
    porches: &[
        Porch {
            deck: [0.2, 0.3, 12.9, 2.9],
            y: [-0.06, 3.1],
            beam: 0.4,
            over: 0.3,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Doric(0.17),
            posts: &[[0.6, 0.6], [3.4, 0.6], [7.0, 0.6], [10.2, 0.6], [12.5, 0.6]],
            rails: &[
                &[[0.8, 0.6], [3.2, 0.6]],
                &[[3.6, 0.6], [6.8, 0.6]],
                &[[10.4, 0.6], [12.3, 0.6]],
                &[[0.6, 2.8], [0.6, 0.8]],
                &[[12.5, 0.8], [12.5, 2.8]],
            ],
            steps: &[([8.6, 0.3], On::Front(0.0), 2.0, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.2, 2.9, 3.4, 10.2],
            y: [-0.06, 3.1],
            beam: 0.4,
            over: 0.3,
            roof: Crown::Shed(On::Right(0.0), 4.4),
            post: Post::Doric(0.17),
            posts: &[[0.6, 5.4], [0.6, 7.8], [0.6, 9.8]],
            rails: &[
                &[[0.6, 3.2], [0.6, 5.2]],
                &[[0.6, 5.6], [0.6, 7.6]],
                &[[0.6, 8.0], [0.6, 9.6]],
                &[[0.8, 9.9], [3.3, 9.9]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.6, 20.4, 6.2, 21.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([5.4, 21.8], On::Back(0.0), 1.3, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.0, 8.8],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.2, 10.4],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[0.4, -0.9], [7.0, -0.9], [7.0, 0.2], [0.4, 0.2]],
            &[[10.2, -0.9], [12.8, -0.9], [12.8, 0.2], [10.2, 0.2]],
        ],
        paved: &[(Mat::Concrete, &[[1.0, 22.6], [15.0, 22.6], [15.0, 27.8], [-1.2, 27.8]])],
        paths: &[(Mat::Concrete, &[[8.6, -1.2], [8.6, -4.6]], 1.7)],
        hedges: &[
            (&[[0.8, -0.4], [6.6, -0.4]], 0.7, 0.7),
            (&[[10.6, -0.4], [12.6, -0.4]], 0.7, 0.7),
        ],
        coolers: &[[17.4, 15.4], [17.4, 17.0]],
        trees: &[[-1012.4, -77.0, 5.0, 17.7], [-1038.4, -61.4, 5.0, 14.8]],
        lot: &[[-1008.5, -84.4], [-1039.8, -75.1], [-1035.8, -58.5], [-1004.3, -68.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_252",
    storeys: &[[0.0, 3.65], [4.0, 6.95]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.4, 2.9, 9.8, 13.7],
        }, // hall
        Section {
            level: 0,
            plan: [3.4, 2.9, 7.4, 7.38],
        }, // living
        Section {
            level: 0,
            plan: [3.4, 7.38, 7.4, 10.48],
        }, // kitchen
        Section {
            level: 0,
            plan: [3.4, 10.48, 7.4, 13.7],
        }, // bed
        Section {
            level: 0,
            plan: [9.8, 2.9, 18.8, 7.38],
        }, // living
        Section {
            level: 0,
            plan: [9.8, 7.38, 18.8, 10.48],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.8, 10.48, 18.8, 13.7],
        }, // bed
        Section {
            level: 0,
            plan: [10.6, 13.7, 16.0, 22.1],
        }, // bed
        Section {
            level: 0,
            plan: [3.2, 13.7, 10.6, 18.4],
        }, // bed
        Section {
            level: 1,
            plan: [7.4, 2.9, 9.8, 11.5],
        }, // landing
        Section {
            level: 1,
            plan: [3.4, 2.9, 7.4, 7.38],
        }, // living
        Section {
            level: 1,
            plan: [3.4, 7.38, 7.4, 10.48],
        }, // kitchen
        Section {
            level: 1,
            plan: [3.4, 10.48, 7.4, 13.7],
        }, // bed
        Section {
            level: 1,
            plan: [9.8, 2.9, 18.8, 7.38],
        }, // living
        Section {
            level: 1,
            plan: [9.8, 7.38, 18.8, 10.48],
        }, // kitchen
        Section {
            level: 1,
            plan: [9.8, 10.48, 18.8, 13.7],
        }, // bed
        Section {
            level: 1,
            plan: [10.6, 13.7, 16.0, 22.1],
        }, // bed
        Section {
            level: 1,
            plan: [3.2, 13.7, 10.6, 18.4],
        }, // bed
        Section {
            level: 1,
            plan: [7.4, 11.5, 9.8, 13.7],
        }, // store
        Section {
            level: 0,
            plan: [13.0, 2.0, 18.4, 2.9],
        }, // nook
        Section {
            level: 1,
            plan: [13.0, 2.0, 18.4, 2.9],
        }, // nook
    ],
};
