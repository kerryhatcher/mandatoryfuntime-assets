//! 1019 Bond Street: a white cottage of 1881 with a red metal roof, a gable over a slanted bay at its left that has a round-headed vent, and a porch on posts with brackets beside it.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0048"],
    address: "1019 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, gable, arched vent, bay, porch, rail, dark double door, tall windows, red roof, low brick walls, brick walk, crape myrtle, shrubs",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Flat white part on top of the roof, low roofs behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The lower flat that a listing tells of",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 5 bedrooms, some of them in a flat below that is left out, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-766.5, -125.0));

pub static HOME: Home = Home {
    at: [-773.15, -117.09, 1.3],
    floor: 37.75,
    coat: Coat {
        wall: C(0xf0efe9),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf8f7f3),
        shutter: C(0x2a302e),
        roof: C(0xb4685c),
        door: C(0x231f1e),
    },
    parts: &[
        Part::new(
            [0.6, 3.6, 13.7, 16.8],
            4.1,
            0.35,
            Crown::Deck([4.6, 6.0, 12.0, 11.4], 7.6),
        ),
        Part::new([0.6, 1.2, 6.0, 3.6], 4.1, 0.12, Crown::Flat(0.0)),
        Part::new([4.3, 16.8, 14.0, 19.9], 2.4, 0.35, Crown::Shed(On::Front(0.0), 3.4)),
        Part::new([0.5, 1.1, 6.1, 8.0], 4.1, 0.45, Crown::Deep(7.4)).on(3.8),
    ],
    turrets: &[Turret {
        middle: [3.3, 1.0],
        r: 1.7,
        sides: 8,
        from: None,
        eaves: 3.3,
        peak: 3.7,
        windows: &[(0, [0.7, 2.7]), (1, [0.7, 2.7]), (7, [0.7, 2.7])],
    }],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15])]),
        (On::Back(16.8), &[sash(&[2.4], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Left(0.6),
            &[sash(&[5.25, 8.55, 11.85, 15.15], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(13.7),
            &[sash(&[5.25, 8.55, 11.85, 15.73], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Left(0.6), &[sash(&[2.4], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(6.0), &[sash(&[2.4], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(19.9),
            &[
                hole(Kind::Glazed, &[9.15], 0.45, [0.0, 2.1]),
                sash(&[5.92, 12.38], 0.42, [0.65, 2.05]).panes([2, 2]),
            ],
        ),
        (On::Left(4.3), &[sash(&[18.35], 0.42, [0.65, 2.05]).panes([2, 2])]),
        (On::Right(14.0), &[sash(&[18.35], 0.42, [0.65, 2.05]).panes([2, 2])]),
        (On::Front(3.6), &[sash(&[9.8, 12.2], 0.46, [0.2, 2.6]).panes([2, 2])]),
        (On::Front(1.1), &[hole(Kind::Arched(2), &[3.3], 0.36, [5.3, 5.9])]),
    ],
    porches: &[
        Porch {
            deck: [6.0, 0.5, 14.0, 3.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Turned(0.09),
            posts: &[[6.3, 0.8], [8.77, 0.8], [11.23, 0.8], [13.7, 0.8], [13.7, 3.5]],
            rails: &[
                &[[8.97, 0.8], [11.03, 0.8]],
                &[[11.43, 0.8], [13.5, 0.8]],
                &[[13.7, 1.0], [13.7, 3.3]],
            ],
            steps: &[([7.6, 0.5], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.35, 19.9, 9.95, 21.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[8.41, 19.95], [8.41, 20.94], [9.89, 20.94], [9.89, 19.95]]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.2, 8.0],
        half: [0.5, 0.4],
        top: 9.0,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[7.6, -1.0], [7.6, -3.65]], 2.4)],
        shrubs: &[
            ([1.0, -1.2], 0.6, 0.9, Mat::DarkLeaf),
            ([5.4, -1.2], 0.6, 0.9, Mat::DarkLeaf),
        ],
        coolers: &[[-3.4, 1.6], [-0.2, 1.1]],
        trees: &[
            [-771.0, -146.0, 3.0, 8.6],
            [-774.5, -138.0, 3.0, 8.5],
            [-774.5, -146.0, 4.5, 8.0],
            [-776.5, -123.5, 2.5, 3.7],
        ],
        lot: &[[-760.6, -156.7], [-777.5, -157.3], [-777.4, -113.0], [-759.7, -110.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "bond_st_1019",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.65, 3.6, 8.55, 16.8],
        }, // hall
        Section {
            level: 0,
            plan: [0.6, 3.6, 6.65, 7.39],
        }, // living
        Section {
            level: 0,
            plan: [0.6, 7.39, 6.65, 10.73],
        }, // kitchen
        Section {
            level: 0,
            plan: [0.6, 10.73, 6.65, 13.77],
        }, // bed
        Section {
            level: 0,
            plan: [0.6, 13.77, 6.65, 16.8],
        }, // bed
        Section {
            level: 0,
            plan: [8.55, 3.6, 13.7, 6.94],
        }, // dining
        Section {
            level: 0,
            plan: [8.55, 6.94, 13.7, 10.12],
        }, // bed
        Section {
            level: 0,
            plan: [8.55, 10.12, 13.7, 13.3],
        }, // bed
        Section {
            level: 0,
            plan: [8.55, 13.3, 13.7, 15.05],
        }, // bath
        Section {
            level: 0,
            plan: [8.55, 15.05, 13.7, 16.8],
        }, // bath
        Section {
            level: 0,
            plan: [0.6, 1.2, 6.0, 3.6],
        }, // bed
    ],
};
