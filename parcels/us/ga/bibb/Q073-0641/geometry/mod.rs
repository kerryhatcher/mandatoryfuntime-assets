//! 520 Professional Dr: offices of 1993 in red-brown brick under a low roof of pale ribbed metal, with a car park behind and one beside it.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0641"],
    address: "520 Professional Dr",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, metal roof, stepped end, small wing, shrubs, marked bays",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Doors and the number of windows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing names a waiting room, private offices, meeting rooms, break room, toilets and stores, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1405.9, 651.7));

pub static HOME: Home = Home {
    at: [-1391.76, 663.71, -90.4],
    floor: 17.52,
    coat: Coat {
        wall: C(0x8c4f3e),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xece7dd),
        shutter: C(0x2a302e),
        roof: C(0xc9cbcb),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([1.3, 5.4, 21.1, 25.2], 4.0, 0.2, Crown::Shed(On::Back(0.0), 4.8)),
        Part::new([21.1, 5.4, 28.0, 14.0], 4.1, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 0.0, 6.8, 5.4], 2.9, 0.2, Crown::Shed(On::Back(0.0), 3.3)),
        Part::new([21.1, 14.0, 25.6, 17.8], 3.5, 0.12, Crown::Flat(0.0)),
    ],
    walls: &[
        (
            On::Front(5.4),
            &[
                hole(Kind::Glazed, &[14.0], 0.48, [0.0, 2.15]),
                sash(&[8.14, 11.02, 16.78, 19.66], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Back(25.2),
            &[
                hole(Kind::Glazed, &[12.85], 0.45, [0.0, 2.1]),
                sash(&[2.95, 6.25, 9.55, 16.15, 19.45], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Left(1.3),
            &[sash(&[7.05, 10.35, 13.65, 16.95, 20.25, 23.55], 0.46, [0.65, 2.75])],
        ),
        (On::Right(21.1), &[sash(&[19.65, 23.35], 0.46, [0.65, 2.75])]),
        (On::Front(5.4), &[sash(&[22.83, 26.27], 0.46, [0.65, 2.75])]),
        (On::Back(14.0), &[sash(&[26.75], 0.46, [0.65, 2.75])]),
        (On::Right(28.0), &[sash(&[6.83, 9.7, 12.57], 0.46, [0.65, 2.75])]),
        (On::Front(0.0), &[sash(&[1.7, 5.1], 0.46, [0.65, 2.55])]),
        (On::Left(0.0), &[sash(&[1.35, 4.05], 0.46, [0.65, 2.55])]),
        (On::Right(6.8), &[sash(&[1.35, 4.05], 0.46, [0.65, 2.55])]),
        (On::Back(17.8), &[sash(&[23.35], 0.46, [0.65, 2.75])]),
        (On::Right(25.6), &[sash(&[15.9], 0.46, [0.65, 2.75])]),
    ],
    porches: &[
        Porch {
            deck: [13.2, 4.3, 14.8, 5.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.0, 4.3], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.05, 25.2, 13.65, 26.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.85, 26.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[(Mat::Asphalt, &[[2.0, 26.4], [21.0, 26.4], [21.0, 38.0], [2.0, 38.0]])],
        paths: &[
            (Mat::Concrete, &[[14.0, 3.9], [14.0, -5.25]], 1.4),
            (Mat::WhitePaint, &[[2.4, 27.0], [2.4, 31.8]], 0.1),
            (Mat::WhitePaint, &[[5.0, 27.0], [5.0, 31.8]], 0.1),
            (Mat::WhitePaint, &[[7.6, 27.0], [7.6, 31.8]], 0.1),
            (Mat::WhitePaint, &[[10.2, 27.0], [10.2, 31.8]], 0.1),
            (Mat::WhitePaint, &[[12.8, 27.0], [12.8, 31.8]], 0.1),
            (Mat::WhitePaint, &[[15.4, 27.0], [15.4, 31.8]], 0.1),
            (Mat::WhitePaint, &[[18.0, 27.0], [18.0, 31.8]], 0.1),
            (Mat::WhitePaint, &[[20.6, 27.0], [20.6, 31.8]], 0.1),
        ],
        trees: &[[-1406.5, 631.0, 3.5, 6.3]],
        lot: &[
            [-1395.7, 619.2],
            [-1431.2, 640.0],
            [-1430.5, 669.3],
            [-1369.7, 670.2],
            [-1369.9, 658.2],
            [-1394.0, 658.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "professional_dr_520",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [12.2, 5.4, 14.95, 25.2],
        }, // hall
        Section {
            level: 0,
            plan: [1.3, 5.4, 12.2, 11.14],
        }, // waiting
        Section {
            level: 0,
            plan: [1.3, 11.14, 12.2, 15.13],
        }, // office
        Section {
            level: 0,
            plan: [1.3, 15.13, 12.2, 19.12],
        }, // office
        Section {
            level: 0,
            plan: [1.3, 19.12, 12.2, 22.86],
        }, // office
        Section {
            level: 0,
            plan: [1.3, 22.86, 12.2, 25.2],
        }, // half
        Section {
            level: 0,
            plan: [14.95, 5.4, 21.1, 10.63],
        }, // meeting
        Section {
            level: 0,
            plan: [14.95, 10.63, 21.1, 14.28],
        }, // office
        Section {
            level: 0,
            plan: [14.95, 14.28, 21.1, 17.92],
        }, // office
        Section {
            level: 0,
            plan: [14.95, 17.92, 21.1, 22.67],
        }, // kitchen
        Section {
            level: 0,
            plan: [14.95, 22.67, 21.1, 25.2],
        }, // store
        Section {
            level: 0,
            plan: [21.1, 5.4, 28.0, 14.0],
        }, // laundry
        Section {
            level: 0,
            plan: [21.1, 14.0, 25.6, 17.8],
        }, // store
    ],
};
