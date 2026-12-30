//! 1013 Bond Street: a tall narrow Queen Anne house of about 1884 on the brow of Coleman Hill, in pale rose boards, with a slanted bay of three storeys whose steep gable hangs over it on brackets.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0049"],
    address: "1013 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, bay with its tall windows and panels, gable with brackets and a pair of small windows, side porches, the right one glazed in green, high brick base, iron fence, brick pavement",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Large deck behind, roofs, chimney",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 4 bedrooms and 3 and a half baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-748.4, -121.5));

pub static HOME: Home = Home {
    at: [-755.12, -111.77, 1.6],
    floor: 37.50,
    coat: Coat {
        wall: C(0xe0d2c9),
        boards: Some(0.14),
        base: C(0x86493a),
        trim: C(0xf4f1ea),
        shutter: C(0x2a302e),
        roof: C(0x6f747a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([2.6, 3.3, 11.8, 16.5], 8.2, 0.35, Crown::Hip(12.4)),
        Part::new([3.4, 0.6, 10.2, 3.3], 8.6, 0.12, Crown::Flat(0.0)),
        Part::new([11.8, 6.0, 16.0, 15.4], 6.6, 0.35, Crown::Shed(On::Left(0.0), 8.8)),
        Part::new([0.8, 8.6, 2.6, 16.5], 7.0, 0.35, Crown::Shed(On::Right(0.0), 8.0)),
        Part::new([3.0, 0.2, 10.6, 9.0], 8.6, 0.6, Crown::Deep(12.9)).on(8.2),
    ],
    walls: &[
        (On::Front(3.3), &[sash(&[11.0], 0.46, [4.5, 6.45]).panes([2, 2])]),
        (
            On::Back(16.5),
            &[
                hole(Kind::Glazed, &[7.2], 0.45, [0.0, 2.1]),
                sash(&[4.13, 10.27], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.13, 7.2, 10.27], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (On::Left(2.6), &[sash(&[4.6, 7.2], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Right(11.8),
            &[
                sash(&[4.6], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.6], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Left(3.4),
            &[
                sash(&[1.95], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[1.95], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(10.2),
            &[
                sash(&[1.95], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[1.95], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Front(6.0),
            &[
                sash(&[13.9], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[13.9], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Back(15.4),
            &[
                sash(&[13.9], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[13.9], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Right(16.0),
            &[
                sash(&[7.57, 10.7, 13.83], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[7.57, 10.7, 13.83], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (On::Front(8.6), &[sash(&[1.7], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(16.5),
            &[
                sash(&[1.7], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[1.7], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[9.92, 12.55, 15.18], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[9.92, 12.55, 15.18], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (
            On::Front(0.6),
            &[
                sash(&[4.7, 5.9, 7.7, 8.9], 0.42, [0.8, 3.2]).panes([2, 2]),
                sash(&[4.7, 5.9, 7.7, 8.9], 0.42, [4.6, 7.0]).panes([2, 2]),
            ],
        ),
        (On::Front(0.2), &[sash(&[6.35, 7.25], 0.32, [9.3, 10.5]).panes([2, 2])]),
        (On::Front(3.3), &[hole(Kind::Door, &[10.95], 0.5, [0.0, 2.3])]),
    ],
    porches: &[
        Porch {
            deck: [0.6, 3.2, 2.6, 8.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Turned(0.09),
            posts: &[[0.9, 3.5], [2.3, 3.5], [0.9, 6.0], [0.9, 8.5]],
            rails: &[
                &[[1.1, 3.5], [2.1, 3.5]],
                &[[0.9, 3.7], [0.9, 5.8]],
                &[[0.9, 6.2], [0.9, 8.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.4, 16.5, 8.0, 17.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.2, 17.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.4, 3.9],
        half: [0.5, 0.4],
        top: 13.2,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        shrubs: &[([12.1, 0.0], 0.5, 0.67, Mat::DarkLeaf)],
        trees: &[
            [-754.0, -142.5, 6.5, 21.5],
            [-749.5, -155.5, 7.0, 19.2],
            [-746.5, -136.0, 4.0, 9.2],
            [-756.5, -127.0, 2.0, 7.0],
            [-756.0, -130.5, 2.5, 6.2],
            [-757.0, -120.5, 1.5, 6.1],
            [-742.0, -116.0, 1.5, 4.6],
        ],
        lot: &[[-740.7, -156.1], [-760.6, -156.7], [-759.7, -110.3], [-741.0, -107.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "bond_st_1013",
    storeys: &[[0.0, 3.35], [3.7, 7.15]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [9.4, 3.3, 11.8, 16.5],
        }, // hall
        Section {
            level: 0,
            plan: [2.6, 3.3, 9.4, 10.47],
        }, // living
        Section {
            level: 0,
            plan: [2.6, 10.47, 9.4, 16.5],
        }, // dining
        Section {
            level: 0,
            plan: [11.8, 6.0, 16.0, 13.15],
        }, // kitchen
        Section {
            level: 0,
            plan: [11.8, 13.15, 16.0, 15.4],
        }, // half
        Section {
            level: 0,
            plan: [3.4, 0.6, 10.2, 3.3],
        }, // study
        Section {
            level: 0,
            plan: [0.8, 8.6, 2.6, 16.5],
        }, // laundry
        Section {
            level: 1,
            plan: [9.4, 3.3, 11.8, 14.3],
        }, // landing
        Section {
            level: 1,
            plan: [2.6, 3.3, 9.4, 8.48],
        }, // bed
        Section {
            level: 1,
            plan: [2.6, 8.48, 9.4, 11.32],
        }, // bath
        Section {
            level: 1,
            plan: [2.6, 11.32, 9.4, 16.5],
        }, // bed
        Section {
            level: 1,
            plan: [3.4, 0.6, 10.2, 3.3],
        }, // bed
        Section {
            level: 1,
            plan: [9.4, 14.3, 11.8, 16.5],
        }, // bath
    ],
};
