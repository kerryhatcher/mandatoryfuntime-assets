//! 306 Orange St: a house of about 1880 in grey-green boards with a broad front gable whose top is cut flat, dark green shutters, and a porch with a pierced frieze that runs round its left side.
//!
//! Sources are in `notes/orange-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0031"],
    address: "306 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, shingles in the gable, trim, shutters, windows, porch with its frieze of round holes, rail, steep gable over the steps, dark door with panes above, lanterns, brick steps with pedestals and an iron rail, plaque, shrubs, hedge, walk",
            known: Known::Seen,
            from: "Photo of the National Register plaque and the house on hmdb.org, looked at only",
        },
        Evidence {
            what: "Shed and small building behind, drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 3 bedrooms and 3 baths, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-870.5, -12.5)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-885.1, -14.6));

pub static HOME: Home = Home {
    at: [-896.81, -18.69, 75.2],
    floor: 42.30,
    coat: Coat {
        wall: C(0xa9ac97),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf0ebdc),
        shutter: C(0x2c4437),
        roof: C(0x8b8d8f),
        door: C(0x3a2620),
    },
    parts: &[
        Part::new([4.6, 3.7, 15.3, 15.4], 6.7, 0.35, Crown::Deep(10.5)),
        Part::new([0.0, 8.0, 4.6, 15.4], 6.7, 0.35, Crown::Hip(9.6)),
        Part::new([2.7, 15.4, 14.0, 17.0], 3.6, 0.35, Crown::Shed(On::Front(0.0), 5.4)),
        Part::new([0.0, 15.4, 2.7, 19.8], 3.4, 0.35, Crown::Shed(On::Right(0.0), 4.4)),
        Part::new([2.7, 17.0, 9.0, 19.8], 3.2, 0.35, Crown::Shed(On::Front(0.0), 4.2)),
        Part::new([10.3, 20.07, 16.21, 26.07], 2.52, 0.35, Crown::Wide(3.33)),
        Part::new([1.77, 44.4, 6.89, 48.01], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([4.6, -0.1, 7.8, 3.6], 3.3, 0.3, Crown::Deep(5.2)).on(3.0),
    ],
    walls: &[
        (On::Front(3.7), &[hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(15.4),
            &[
                sash(&[14.65], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[14.65], 0.46, [4.1, 5.85]).panes([2, 2]),
                sash(&[9.95], 0.36, [7.05, 8.15]).panes([2, 2]),
            ],
        ),
        (On::Left(4.6), &[sash(&[5.8], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Right(15.3),
            &[
                sash(&[5.16, 8.09, 11.01, 13.94], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[5.16, 8.09, 11.01, 13.94], 0.46, [4.1, 5.85]).panes([2, 2]),
            ],
        ),
        (
            On::Front(8.0),
            &[
                sash(&[2.3], 0.46, [0.65, 2.55]).panes([2, 2]).shutters(),
                sash(&[1.2], 0.46, [4.1, 5.85]).panes([2, 2]).shutters(),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[9.85, 13.55], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[9.85, 13.55], 0.46, [4.1, 5.85]).panes([2, 2]),
            ],
        ),
        (
            On::Back(17.0),
            &[sash(&[10.18, 12.73], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Right(14.0), &[sash(&[16.2], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Back(19.8), &[sash(&[1.35], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Left(0.0), &[sash(&[17.6], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(19.8),
            &[
                hole(Kind::Glazed, &[7.42], 0.45, [0.0, 2.1]),
                sash(&[4.28], 0.46, [0.65, 2.55]).panes([2, 2]),
            ],
        ),
        (On::Right(9.0), &[sash(&[18.4], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Front(20.07), &[hole(Kind::Garage, &[13.26], 1.25, [-0.65, 1.5])]),
        (On::Front(44.4), &[hole(Kind::Garage, &[4.33], 1.25, [-0.65, 1.5])]),
        (
            On::Front(3.7),
            &[
                sash(&[9.6, 12.2], 0.5, [0.2, 2.6]).panes([2, 2]),
                sash(&[7.2], 0.48, [4.2, 6.0]).panes([2, 2]).shutters(),
                sash(&[11.6, 12.8], 0.48, [4.2, 6.0]).panes([2, 2]).shutters(),
                sash(&[9.5, 10.5], 0.4, [7.3, 8.6]).panes([2, 2]).shutters(),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.6, 0.0, 14.8, 3.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Turned(0.1),
            posts: &[
                [2.9, 0.3],
                [5.15, 0.3],
                [7.25, 0.3],
                [8.7, 0.3],
                [11.6, 0.3],
                [14.5, 0.3],
                [2.9, 3.6],
                [14.5, 3.6],
            ],
            rails: &[
                &[[3.1, 0.3], [4.95, 0.3]],
                &[[7.45, 0.3], [8.5, 0.3]],
                &[[8.9, 0.3], [11.4, 0.3]],
                &[[11.8, 0.3], [14.3, 0.3]],
                &[[2.9, 0.5], [2.9, 3.4]],
                &[[14.5, 0.5], [14.5, 3.4]],
            ],
            steps: &[([6.2, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.6, 3.7, 4.6, 8.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.4),
            post: Post::Turned(0.1),
            posts: &[[2.9, 4.0], [2.9, 7.9]],
            rails: &[&[[2.9, 4.2], [2.9, 7.7]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.62, 19.8, 8.22, 20.9],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.42, 20.9], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [1.7, 11.6],
        half: [0.5, 0.4],
        top: 11.7,
        ink: C(0x8a4a38),
    }],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[&[[8.0, -1.6], [14.6, -1.6], [14.6, -0.2], [8.0, -0.2]]],
        paths: &[(Mat::RedPaver, &[[6.2, -1.5], [6.2, -6.4]], 1.5)],
        shrubs: &[
            ([9.0, -0.9], 0.7, 1.8, Mat::DarkLeaf),
            ([10.4, -0.8], 0.7, 1.0, Mat::DarkLeaf),
            ([11.8, -0.8], 0.7, 1.0, Mat::DarkLeaf),
            ([13.2, -0.8], 0.7, 1.0, Mat::DarkLeaf),
            ([3.4, -0.9], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-890.5, -23.0, 2.5, 9.4],
            [-900.0, -16.0, 4.0, 8.4],
            [-882.0, -28.0, 2.0, 7.4],
            [-874.5, -22.0, 2.0, 7.5],
            [-848.5, -17.5, 2.0, 3.4],
            [-865.5, -17.0, 2.5, 2.8],
            [-847.0, -21.0, 4.5, 3.1],
        ],
        lot: &[[-847.8, -36.6], [-906.9, -22.4], [-900.5, -0.2], [-842.3, -13.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "orange_st_306",
    storeys: &[[0.0, 3.3], [3.65, 6.35]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [4.6, 3.7, 7.0, 15.4],
        }, // hall
        Section {
            level: 0,
            plan: [7.0, 3.7, 15.3, 9.08],
        }, // living
        Section {
            level: 0,
            plan: [7.0, 9.08, 15.3, 13.24],
        }, // dining
        Section {
            level: 0,
            plan: [7.0, 13.24, 15.3, 15.4],
        }, // half
        Section {
            level: 0,
            plan: [0.0, 8.0, 4.6, 15.4],
        }, // study
        Section {
            level: 0,
            plan: [2.7, 15.4, 14.0, 17.0],
        }, // laundry
        Section {
            level: 0,
            plan: [0.0, 15.4, 2.7, 19.8],
        }, // kitchen
        Section {
            level: 1,
            plan: [4.6, 3.7, 7.9, 13.2],
        }, // landing
        Section {
            level: 1,
            plan: [7.9, 3.7, 15.3, 7.42],
        }, // bed
        Section {
            level: 1,
            plan: [7.9, 7.42, 15.3, 11.7],
        }, // bed
        Section {
            level: 1,
            plan: [7.9, 11.7, 15.3, 13.27],
        }, // bath
        Section {
            level: 1,
            plan: [7.9, 13.27, 15.3, 15.4],
        }, // bath
        Section {
            level: 1,
            plan: [0.0, 8.0, 4.6, 15.4],
        }, // bed
        Section {
            level: 1,
            plan: [4.6, 13.2, 7.9, 15.4],
        }, // bath
    ],
};
