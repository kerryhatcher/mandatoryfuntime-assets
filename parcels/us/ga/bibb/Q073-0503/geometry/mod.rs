//! 1174 Appleton Avenue: a sage-green house, said to be of 1858, with a gabled wing at its left that ends in a many-sided bay, toothed cornices, two corbelled chimneys and a porch of thin posts with pierced brackets.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0503"],
    address: "1174 Appleton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, cream trim, wing, bay, diamond vent, cornice, chimneys, porch, brackets, green double door, lantern, tall windows, steps, clipped shrubs, lamp with three lanterns, low wall, steps from the pavement",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Flat pale deck in the middle of the roof",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 2 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-864.6, 1053.7));

pub static HOME: Home = Home {
    at: [-852.21, 1045.75, -152.5],
    floor: 37.18,
    coat: Coat {
        wall: C(0xb5bf9d),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf0ead4),
        shutter: C(0x2a302e),
        roof: C(0x74787b),
        door: C(0x24382e),
    },
    parts: &[
        Part::new(
            [2.1, 3.4, 14.3, 20.7],
            4.8,
            0.35,
            Crown::Deck([4.0, 6.6, 11.0, 15.0], 8.6),
        ),
        Part::new([1.0, 1.0, 6.2, 3.4], 4.8, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 6.1, 2.1, 14.9], 4.8, 0.35, Crown::Hip(7.0)),
        Part::new([2.1, 20.7, 14.5, 23.6], 2.9, 0.35, Crown::Shed(On::Front(0.0), 4.0)),
        Part::new([0.9, 0.9, 6.3, 9.0], 4.8, 0.5, Crown::Deep(7.8)).on(4.5),
    ],
    turrets: &[Turret {
        middle: [3.6, 1.0],
        r: 1.9,
        sides: 8,
        from: None,
        eaves: 3.8,
        peak: 4.1,
        windows: &[(0, [0.6, 3.1]), (1, [0.6, 3.1]), (7, [0.6, 3.1])],
    }],
    walls: &[
        (On::Front(3.4), &[hole(Kind::Glazed, &[8.0], 0.48, [0.0, 2.15])]),
        (
            On::Left(2.1),
            &[sash(&[4.7, 16.27, 19.22], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(14.3),
            &[sash(&[4.84, 7.72, 10.61, 13.49, 16.38, 19.26], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Left(1.0), &[sash(&[2.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(6.2), &[sash(&[2.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(6.1), &[sash(&[1.05], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(14.9), &[sash(&[1.05], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.0),
            &[sash(&[7.57, 10.5, 13.43], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Back(23.6),
            &[
                hole(Kind::Glazed, &[9.85], 0.45, [0.0, 2.1]),
                sash(&[3.65, 6.75, 12.95], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (On::Left(2.1), &[sash(&[22.15], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(14.5), &[sash(&[22.15], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Front(3.4), &[sash(&[10.4, 12.6], 0.5, [0.2, 3.0])]),
        (On::Front(0.9), &[hole(Kind::Louvre, &[3.6], 0.32, [5.7, 6.4])]),
    ],
    porches: &[
        Porch {
            deck: [6.2, 1.0, 14.3, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Square(0.07),
            posts: &[[6.5, 1.3], [9.0, 1.3], [11.5, 1.3], [14.0, 1.3], [14.0, 3.3]],
            steps: &[([8.0, 1.0], On::Front(0.0), 1.8, Mat::Green)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.05, 23.6, 10.65, 24.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.85, 24.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.6, 9.6],
            half: [0.5, 0.4],
            top: 10.2,
            ink: C(0xa4543c),
        },
        Stack {
            at: [12.2, 8.8],
            half: [0.5, 0.4],
            top: 10.2,
            ink: C(0xa4543c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.0, -0.5], [8.0, -3.4]], 1.4)],
        shrubs: &[
            ([1.0, -2.4], 0.9, 1.3, Mat::DarkLeaf),
            ([2.8, -2.6], 1.0, 1.4, Mat::DarkLeaf),
            ([4.8, -2.4], 0.9, 1.3, Mat::DarkLeaf),
            ([10.0, -1.2], 0.8, 1.1, Mat::DarkLeaf),
            ([11.8, -1.2], 0.8, 1.1, Mat::DarkLeaf),
            ([13.6, -1.2], 0.8, 1.1, Mat::DarkLeaf),
        ],
        trees: &[
            [-858.5, 1099.0, 6.5, 16.4],
            [-854.0, 1076.5, 7.0, 16.7],
            [-862.5, 1086.0, 3.0, 15.2],
            [-867.0, 1038.0, 4.0, 14.3],
            [-879.0, 1067.0, 5.5, 13.8],
            [-885.0, 1079.5, 7.0, 13.6],
            [-876.0, 1093.0, 5.0, 14.0],
            [-858.5, 1088.5, 3.5, 14.5],
            [-877.0, 1076.0, 2.5, 12.0],
            [-866.0, 1089.0, 3.0, 12.2],
            [-857.5, 1108.5, 7.0, 10.1],
            [-870.5, 1097.0, 7.0, 9.3],
            [-855.0, 1042.5, 2.0, 4.8],
        ],
        lot: &[
            [-852.4, 1041.9],
            [-865.4, 1034.8],
            [-890.3, 1082.4],
            [-875.8, 1093.8],
            [-854.3, 1111.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "appleton_ave_1174",
    storeys: &[[0.0, 3.2]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [7.05, 3.4, 8.95, 20.7],
        }, // hall
        Section {
            level: 0,
            plan: [2.1, 3.4, 7.05, 8.31],
        }, // dining
        Section {
            level: 0,
            plan: [2.1, 8.31, 7.05, 13.45],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.1, 13.45, 7.05, 15.57],
        }, // bath
        Section {
            level: 0,
            plan: [2.1, 15.57, 7.05, 20.7],
        }, // bed
        Section {
            level: 0,
            plan: [8.95, 3.4, 14.3, 9.09],
        }, // living
        Section {
            level: 0,
            plan: [8.95, 9.09, 14.3, 14.14],
        }, // bed
        Section {
            level: 0,
            plan: [8.95, 14.14, 14.3, 15.7],
        }, // bath
        Section {
            level: 0,
            plan: [8.95, 15.7, 14.3, 20.7],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 6.1, 2.1, 14.9],
        }, // laundry
        Section {
            level: 0,
            plan: [1.0, 1.0, 6.2, 3.4],
        }, // store
    ],
};
