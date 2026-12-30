//! 1625 Hardeman Ave: a clinic of 2016 with one storey under a flat white roof and a drive-through canopy of grey metal before its door.
//!
//! Sources are in `notes/hardeman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0163"],
    address: "1625 Hardeman Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White roof with two wells for machines, canopy, car park, clipped red-leaved shrubs, bin yard",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "No photo of the walls was found: colours, windows, doors and porch are drawn like those of the houses beside it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of a medical office, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1463.9, 594.8));

pub static HOME: Home = Home {
    at: [-1472.29, 616.96, -20.6],
    floor: 19.20,
    coat: Coat {
        wall: C(0xa98a70),
        boards: None,
        base: C(0x7a4335),
        trim: C(0xefece4),
        shutter: C(0x2a302e),
        roof: C(0xe8e8e5),
        door: C(0x3a2a22),
    },
    parts: &[Part::new([0.0, 8.4, 30.7, 26.3], 5.0, 0.12, Crown::Flat(0.0))],
    walls: &[
        (
            On::Front(8.4),
            &[
                hole(Kind::Glazed, &[15.6], 0.48, [0.0, 2.15]),
                sash(
                    &[1.53, 4.6, 7.67, 10.75, 13.82, 16.88, 19.95, 23.02, 26.09, 29.16],
                    0.46,
                    [0.65, 2.75],
                ),
            ],
        ),
        (
            On::Back(26.3),
            &[
                hole(Kind::Glazed, &[16.88], 0.45, [0.0, 2.1]),
                sash(
                    &[1.53, 4.6, 7.67, 10.75, 13.82, 19.95, 23.02, 26.09, 29.16],
                    0.46,
                    [0.65, 2.75],
                ),
            ],
        ),
        (
            On::Left(0.0),
            &[sash(&[9.89, 12.88, 15.86, 18.84, 21.82, 24.81], 0.46, [0.65, 2.75])],
        ),
        (
            On::Right(30.7),
            &[sash(&[9.89, 12.88, 15.86, 18.84, 21.82, 24.81], 0.46, [0.65, 2.75])],
        ),
    ],
    porches: &[
        Porch {
            deck: [16.08, 26.3, 17.68, 27.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([16.88, 27.4], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.8, 7.3, 16.4, 8.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([15.6, 7.3], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.2, -1.6, 19.0, 8.4],
            y: [-0.68, 3.4],
            beam: 0.4,
            over: 0.4,
            roof: Crown::Deep(4.8),
            post: Post::Pier(0.2, 1.2),
            posts: &[[12.7, -1.0], [18.5, -1.0], [12.7, 6.0], [18.5, 6.0]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paved: &[
            (
                Mat::Asphalt,
                &[[-6.0, -10.0], [36.0, -10.0], [36.0, -1.8], [-6.0, -1.8]],
            ),
            (Mat::Asphalt, &[[-6.0, -1.8], [12.0, -1.8], [12.0, 6.0], [-6.0, 6.0]]),
            (Mat::Asphalt, &[[19.2, -1.8], [36.0, -1.8], [36.0, 6.0], [19.2, 6.0]]),
        ],
        trees: &[
            [-1474.0, 579.0, 2.5, 18.9],
            [-1473.0, 586.5, 3.0, 16.2],
            [-1478.0, 586.0, 3.0, 16.1],
            [-1478.0, 629.0, 3.0, 10.7],
            [-1487.5, 586.5, 3.0, 8.2],
            [-1491.0, 605.0, 3.0, 4.3],
            [-1492.5, 592.0, 3.0, 4.1],
            [-1446.0, 590.0, 2.0, 3.8],
            [-1430.0, 616.0, 2.5, 3.3],
            [-1450.0, 584.5, 1.5, 3.9],
            [-1494.0, 587.0, 3.0, 3.0],
        ],
        lot: &[
            [-1495.1, 585.1],
            [-1491.5, 605.0],
            [-1479.9, 633.8],
            [-1472.9, 634.6],
            [-1444.0, 623.3],
            [-1443.2, 626.3],
            [-1423.6, 618.9],
            [-1446.0, 569.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "hardeman_ave_1625",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [14.65, 8.4, 17.55, 26.3],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 8.4, 14.65, 13.59],
        }, // waiting
        Section {
            level: 0,
            plan: [0.0, 13.59, 14.65, 17.19],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 17.19, 14.65, 20.8],
        }, // office
        Section {
            level: 0,
            plan: [0.0, 20.8, 14.65, 22.69],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 22.69, 14.65, 26.3],
        }, // office
        Section {
            level: 0,
            plan: [17.55, 8.4, 30.7, 12.23],
        }, // meeting
        Section {
            level: 0,
            plan: [17.55, 12.23, 30.7, 16.51],
        }, // office
        Section {
            level: 0,
            plan: [17.55, 16.51, 30.7, 19.49],
        }, // office
        Section {
            level: 0,
            plan: [17.55, 19.49, 30.7, 23.22],
        }, // kitchen
        Section {
            level: 0,
            plan: [17.55, 23.22, 30.7, 26.3],
        }, // office
    ],
};
