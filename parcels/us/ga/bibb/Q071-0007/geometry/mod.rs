//! 245 College Street: a stuccoed villa of 1906 with a tile roof, a terrace with balusters along its front, and a carriage house behind.
//!
//! Sources are in `notes/college-street-155-328.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q071-0007"],
    address: "245 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco over brick, clay tiles, deep eaves with brackets, arched windows and doors, central oval window in a carved frame, marble steps to a porch with square columns, drive-through porch at the side, terraces with stone balusters",
            known: Known::Seen,
            from: "Description in Macon Magazine of 12 October 2020",
        },
        Evidence {
            what: "Colour of the walls",
            known: Known::Seen,
            from: "The street front that the game had before, whose source was not noted",
        },
        Evidence {
            what: "The number, places and sizes of windows and doors: no photo was found. Shields and torches on the walls are left out",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The plan: an article tells of panelling in oak and walnut and of six rooms on each floor, but no plan was found, so their walls, doors and stair are our own. The ballroom in the roof and the basement stay shut",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The plan: an article tells of panelling in oak and walnut and of six rooms on each floor, but no plan was found, so their walls, doors and stair are our own. The ballroom in the roof and the basement stay shut",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(-1123.2, -48.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1095.0, -66.0));

pub static HOME: Home = Home {
    at: [-1081.31, -61.49, -104.5],
    floor: 37.35,
    coat: Coat {
        wall: C(0xe9dca8),
        boards: None,
        base: C(0xd9d2c0),
        trim: C(0xf0ece0),
        shutter: C(0x2a302e),
        roof: C(0xb5674a),
        door: C(0x5a3a26),
    },
    parts: &[
        Part::new([0.0, 3.5, 17.0, 21.4], 8.4, 1.0, Crown::Hip(12.8)).brackets(),
        Part::new([2.3, 21.4, 13.4, 32.7], 7.2, 0.7, Crown::Hip(9.5)),
        Part::new([-6.5, 41.4, 2.3, 49.9], 2.6, 0.5, Crown::Hip(4.4)),
        Part::new([-2.9, 32.8, 4.1, 41.4], 2.6, 0.45, Crown::Hip(4.0)),
    ],
    // Urns at the head of the walk, and the frame of the steps.
    urns: &[([5.4, -3.2], -1.3, 1.1), ([13.0, -3.2], -1.3, 1.1)],
    lumps: &[
        ([7.0, -1.6, 7.6, 0.1], -1.4, 0.1, C(0xf0ece0)),
        ([10.8, -1.6, 11.4, 0.1], -1.4, 0.1, C(0xf0ece0)),
    ],
    walls: &[
        (
            On::Front(3.5),
            &[
                hole(Kind::Arched(3), &[9.2], 0.75, [0.0, 2.3]).head(Head::Keyed),
                hole(Kind::Arched(2), &[2.2, 4.6, 13.0, 15.2], 0.6, [0.5, 2.5]),
                sash(&[2.2, 4.6, 7.2, 11.2, 13.0, 15.2], 0.5, [4.7, 6.8]).head(Head::Cornice),
                hole(Kind::Fixed([1, 1]), &[9.2], 0.55, [5.0, 6.6]).head(Head::Hood),
            ],
        ),
        (
            On::Right(17.0),
            &[
                sash(&[5.65, 7.75], 0.5, [4.7, 6.8]),
                hole(Kind::Arched(2), &[5.6, 7.8], 0.6, [0.5, 2.5]),
                hole(Kind::Glazed, &[13.8], 0.55, [0.0, 2.3]),
                sash(&[11.4, 16.2, 19.6], 0.5, [0.6, 2.8]),
                sash(&[11.6, 14.0, 16.4, 19.6], 0.5, [4.7, 6.8]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[6.22, 9.46, 12.7, 15.94, 19.18], 0.5, [4.7, 6.8]),
                hole(Kind::Arched(2), &[6.2, 9.4, 12.6], 0.6, [0.5, 2.5]),
                sash(&[16.0, 19.2], 0.5, [0.6, 2.8]),
            ],
        ),
        (
            On::Right(13.4),
            &[
                sash(&[23.6, 26.0, 28.4, 30.8], 0.48, [0.7, 2.7]),
                sash(&[23.6, 26.0, 28.4, 30.8], 0.48, [4.4, 6.2]),
            ],
        ),
        (
            On::Left(2.3),
            &[
                sash(&[23.6, 26.0, 28.4, 30.8], 0.48, [0.7, 2.7]),
                sash(&[23.6, 26.0, 28.4, 30.8], 0.48, [4.4, 6.2]),
            ],
        ),
        (
            On::Back(32.7),
            &[
                hole(Kind::Glazed, &[7.8], 0.48, [0.0, 2.1]),
                sash(&[5.2, 11.0], 0.48, [0.7, 2.7]),
                sash(&[4.6, 7.8, 11.0], 0.48, [4.4, 6.2]),
            ],
        ),
        (
            On::Back(21.4),
            &[sash(&[15.2], 0.5, [0.6, 2.8]), sash(&[1.1, 15.2], 0.48, [4.7, 6.8])],
        ),
        (
            On::Right(2.3),
            &[
                hole(Kind::Garage, &[43.8], 1.25, [-1.7, 0.6]),
                hole(Kind::Garage, &[47.4], 1.25, [-1.7, 0.6]),
            ],
        ),
        (On::Right(4.1), &[sash(&[35.65, 38.95], 0.48, [-0.2, 1.4])]),
        (On::Front(32.8), &[sash(&[-1.2], 0.45, [-0.2, 1.4])]),
    ],
    porches: &[
        Porch {
            deck: [6.1, 0.1, 12.4, 3.5],
            y: [-0.06, 2.95],
            beam: 0.45,
            over: 0.5,
            roof: Crown::Hip(4.6),
            post: Post::Square(0.24),
            posts: &[[6.5, 0.5], [12.0, 0.5]],
            steps: &[([9.2, 0.1], On::Front(0.0), 3.0, Mat::Trim)],
            floor: Mat::Paver,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.8, 2.1, 6.1, 3.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[-0.7, 3.4], [-0.7, 2.2], [6.0, 2.2]]],
            floor: Mat::Paver,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.4, 2.1, 19.2, 3.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[12.5, 2.2], [19.1, 2.2]]],
            floor: Mat::Paver,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.0, 3.5, 19.2, 9.4],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[19.1, 2.4], [19.1, 9.3], [17.2, 9.3]]],
            floor: Mat::Paver,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.0, 9.7, 23.8, 17.8],
            y: [-1.36, 2.7],
            beam: 0.4,
            over: 0.5,
            roof: Crown::Hip(4.2),
            post: Post::Square(0.3),
            posts: &[[23.3, 10.2], [23.3, 17.3], [23.3, 13.7]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.8, 32.7, 9.8, 34.4],
            y: [-0.06, 2.5],
            beam: 0.3,
            over: 0.2,
            roof: Crown::Bare,
            steps: &[([7.8, 34.4], On::Back(0.0), 1.6, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [0.7, 8.8],
            half: [0.4, 0.6],
            top: 13.4,
            ink: C(0xd8cb9c),
        },
        Stack {
            at: [14.4, 7.4],
            half: [0.5, 0.4],
            top: 13.6,
            ink: C(0xd8cb9c),
        },
        Stack {
            at: [14.4, 16.4],
            half: [0.5, 0.4],
            top: 13.6,
            ink: C(0xd8cb9c),
        },
        Stack {
            at: [0.8, 15.2],
            half: [0.4, 0.6],
            top: 13.0,
            ink: C(0xd8cb9c),
        },
        Stack {
            at: [7.3, 28.4],
            half: [0.5, 0.4],
            top: 10.9,
            ink: C(0xd8cb9c),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        beds: &[
            &[[-0.8, 0.8], [6.0, 0.8], [6.0, 2.0], [-0.8, 2.0]],
            &[[12.5, 0.8], [19.2, 0.8], [19.2, 2.0], [12.5, 2.0]],
        ],
        paved: &[
            (Mat::RedPaver, &[[5.8, -3.6], [12.6, -3.6], [12.6, -1.6], [5.8, -1.6]]),
            (
                Mat::Asphalt,
                &[
                    [20.0, -10.0],
                    [24.4, -10.0],
                    [24.6, 9.7],
                    [24.6, 36.0],
                    [18.0, 36.0],
                    [18.0, 17.9],
                    [20.0, 9.6],
                ],
            ),
            (
                Mat::Concrete,
                &[[2.8, 41.6], [18.0, 36.0], [24.6, 36.0], [24.4, 50.4], [2.8, 50.4]],
            ),
        ],
        paths: &[(Mat::RedPaver, &[[9.2, -3.4], [9.2, -10.0]], 3.0)],
        shrubs: &[
            ([0.2, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([1.8, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([3.4, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([5.0, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([13.4, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([15.0, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([16.6, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([18.2, 1.4], 0.5, 0.8, Mat::DarkLeaf),
            ([1.0, -2.0], 0.5, 0.7, Mat::DarkLeaf),
            ([3.0, -2.0], 0.5, 0.7, Mat::DarkLeaf),
            ([1.0, -5.0], 0.5, 0.7, Mat::DarkLeaf),
            ([3.0, -5.0], 0.5, 0.7, Mat::DarkLeaf),
            ([5.0, -5.0], 0.5, 0.7, Mat::DarkLeaf),
            ([14.0, -2.0], 0.5, 0.7, Mat::DarkLeaf),
            ([16.0, -2.0], 0.5, 0.7, Mat::DarkLeaf),
            ([13.6, -5.0], 0.5, 0.7, Mat::DarkLeaf),
            ([15.6, -5.0], 0.5, 0.7, Mat::DarkLeaf),
            ([17.6, -5.0], 0.5, 0.7, Mat::DarkLeaf),
        ],
        fences: &[(
            &[[25.2, 48.9], [25.1, 37.6], [25.2, 28.3], [25.1, 21.4], [25.0, 14.7]],
            1.8,
            Fence::Boards,
        )],
        trees: &[
            [-1072.5, -59.6, 6.0, 21.3],
            [-1107.0, -48.2, 4.0, 16.2],
            [-1075.0, -83.0, 2.6, 6.0],
            [-1116.9, -70.8, 2.5, 5.1],
        ],
        lot: &[[-1129.6, -43.1], [-1070.2, -58.0], [-1077.9, -88.0], [-1136.7, -73.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "college_st_245",
    storeys: &[[0.0, 3.6], [3.95, 7.1]],
    trim: C(0x7a5232),
    rooms: &[
        Section {
            level: 0,
            plan: [7.9, 3.5, 11.9, 21.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.0, 3.5, 7.9, 10.22],
        }, // parlor
        Section {
            level: 0,
            plan: [0.0, 10.22, 7.9, 15.28],
        }, // study
        Section {
            level: 0,
            plan: [0.0, 15.28, 7.9, 21.4],
        }, // dining
        Section {
            level: 0,
            plan: [11.9, 3.5, 17.0, 12.45],
        }, // living
        Section {
            level: 0,
            plan: [11.9, 12.45, 17.0, 21.4],
        }, // den
        Section {
            level: 0,
            plan: [2.3, 21.4, 13.4, 27.2],
        }, // kitchen
        Section {
            level: 0,
            plan: [2.3, 27.2, 13.4, 32.7],
        }, // store
        Section {
            level: 1,
            plan: [7.9, 3.5, 11.9, 21.4],
        }, // landing
        Section {
            level: 1,
            plan: [0.0, 3.5, 7.9, 10.17],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 10.17, 7.9, 15.23],
        }, // bed
        Section {
            level: 1,
            plan: [0.0, 15.23, 7.9, 21.4],
        }, // bed
        Section {
            level: 1,
            plan: [11.9, 3.5, 17.0, 10.38],
        }, // bed
        Section {
            level: 1,
            plan: [11.9, 10.38, 17.0, 14.72],
        }, // bath
        Section {
            level: 1,
            plan: [11.9, 14.72, 17.0, 21.4],
        }, // bed
        Section {
            level: 1,
            plan: [2.3, 21.4, 13.4, 27.2],
        }, // bed
        Section {
            level: 1,
            plan: [2.3, 27.2, 13.4, 32.7],
        }, // bath
    ],
};
