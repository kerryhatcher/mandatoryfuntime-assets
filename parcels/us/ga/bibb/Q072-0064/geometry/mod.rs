//! 1027 Walnut Street: the Burke-Henry House, a cottage of 1860 with a long porch and a wing at each end.
//!
//! Sources are in `notes/walnut-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0064"],
    address: "1027 Walnut St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Yellow boards, grey roof, three brick chimneys, red base, long porch with cut posts and rail, door with sidelights, teal shutters, gabled wing with a vent, lower wing with its own porch, lantern",
            known: Known::Seen,
            from: "Coloured drawing in Macon Magazine of 2020, looked at only; the roof agrees with the county aerial photo",
        },
        Evidence {
            what: "The rooms: a magazine tells of a central hall with four rooms on the main floor, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-753.3, -238.5));

pub static HOME: Home = Home {
    at: [-764.09, -230.34, -1.2],
    floor: 17.10,
    coat: Coat {
        wall: C(0xe8cf5a),
        boards: Some(0.14),
        base: C(0xa04436),
        trim: C(0xf5f1e4),
        shutter: C(0x1f7f84),
        roof: C(0x8b8d90),
        door: C(0x8a3a2c),
    },
    parts: &[
        Part::new([0.0, 0.0, 4.4, 15.55], 3.1, 0.35, Crown::Deep(5.9)),
        Part::new([4.4, 2.7, 20.44, 15.55], 3.3, 0.35, Crown::Wide(6.1)),
        Part::new([20.44, 7.2, 24.06, 15.55], 2.9, 0.35, Crown::Wide(5.2)),
    ],
    walls: &[
        (On::Front(0.0), &[sash(&[2.2], 0.46, [0.65, 2.55]).shutters()]),
        (
            On::Back(15.55),
            &[sash(&[2.2], 0.46, [0.65, 2.55]), sash(&[2.2], 0.36, [3.45, 4.55])],
        ),
        (
            On::Left(0.0),
            &[sash(&[1.56, 4.67, 7.78, 10.89, 14.0], 0.46, [0.65, 2.55])],
        ),
        (On::Right(4.4), &[sash(&[1.3], 0.46, [0.65, 2.55])]),
        (
            On::Front(2.7),
            &[
                hole(Kind::Glazed, &[12.4], 0.48, [0.0, 2.15]),
                sash(&[6.0, 9.21, 15.63, 18.84], 0.46, [0.65, 2.55]).shutters(),
            ],
        ),
        (
            On::Back(15.55),
            &[
                hole(Kind::Glazed, &[12.42], 0.45, [0.0, 2.1]),
                sash(&[6.0, 9.21, 15.63, 18.84], 0.46, [0.65, 2.55]),
            ],
        ),
        (On::Left(4.4), &[sash(&[9.12], 0.36, [3.65, 4.75])]),
        (
            On::Right(20.44),
            &[sash(&[4.9], 0.46, [0.65, 2.55]), sash(&[9.12], 0.36, [3.65, 4.75])],
        ),
        (On::Front(7.2), &[sash(&[22.25], 0.46, [0.65, 2.55]).shutters()]),
        (On::Back(15.55), &[sash(&[22.25], 0.46, [0.65, 2.55])]),
        (On::Left(20.44), &[sash(&[11.38], 0.36, [3.25, 4.17])]),
        (
            On::Right(24.06),
            &[
                sash(&[8.59, 11.38, 14.16], 0.46, [0.65, 2.55]),
                sash(&[11.38], 0.36, [3.25, 4.17]),
            ],
        ),
        (On::Front(0.0), &[hole(Kind::Louvre, &[2.2], 0.45, [4.0, 4.7])]),
    ],
    porches: &[
        Porch {
            deck: [4.4, 0.2, 20.44, 2.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.25),
            post: Post::Square(0.13),
            posts: &[
                [4.7, 0.5],
                [7.27, 0.5],
                [9.85, 0.5],
                [11.35, 0.5],
                [13.45, 0.5],
                [14.99, 0.5],
                [17.57, 0.5],
                [20.14, 0.5],
                [20.14, 2.6],
            ],
            rails: &[
                &[[4.9, 0.5], [7.07, 0.5]],
                &[[7.47, 0.5], [9.65, 0.5]],
                &[[10.05, 0.5], [11.15, 0.5]],
                &[[13.65, 0.5], [14.79, 0.5]],
                &[[15.19, 0.5], [17.37, 0.5]],
                &[[17.77, 0.5], [19.94, 0.5]],
                &[[20.14, 0.7], [20.14, 2.4]],
            ],
            steps: &[([12.4, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [20.44, 5.0, 24.06, 7.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.25),
            post: Post::Square(0.13),
            posts: &[[20.74, 5.3], [23.76, 5.3], [23.76, 7.1]],
            rails: &[&[[20.94, 5.3], [23.56, 5.3]], &[[23.76, 5.5], [23.76, 6.9]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.62, 15.55, 13.22, 16.65],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.42, 16.65], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.8, 9.0],
            half: [0.5, 0.4],
            top: 7.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [8.5, 7.8],
            half: [0.5, 0.4],
            top: 7.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [15.8, 7.7],
            half: [0.5, 0.4],
            top: 7.5,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[12.4, -1.3], [12.4, -10.95]], 1.4)],
        shrubs: &[
            ([1.0, -0.8], 0.5, 0.9, Mat::DarkLeaf),
            ([2.2, -0.8], 0.5, 0.9, Mat::DarkLeaf),
            ([3.4, -0.8], 0.5, 0.9, Mat::DarkLeaf),
            ([18.6, -0.8], 0.6, 1.0, Mat::DarkLeaf),
            ([19.8, -0.8], 0.6, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-742.5, -269.0, 7.0, 24.6],
            [-740.5, -256.0, 4.0, 24.0],
            [-769.7, -252.8, 3.5, 15.2],
            [-739.0, -286.5, 7.0, 13.4],
            [-767.2, -274.0, 2.0, 13.0],
            [-756.0, -285.5, 3.0, 11.1],
            [-745.5, -282.0, 7.0, 10.0],
            [-750.0, -289.5, 6.5, 8.1],
            [-766.7, -269.0, 2.5, 9.1],
            [-766.0, -282.5, 4.0, 6.2],
            [-765.0, -290.0, 4.0, 4.5],
            [-764.7, -242.6, 0.7, 3.3],
        ],
        lot: &[
            [-761.5, -292.1],
            [-768.9, -292.1],
            [-769.7, -254.3],
            [-769.9, -224.8],
            [-738.1, -224.1],
            [-737.6, -264.3],
            [-736.8, -291.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "walnut_st_1027",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [11.45, 2.7, 13.35, 15.55],
        }, // hall
        Section {
            level: 0,
            plan: [4.4, 2.7, 11.45, 6.35],
        }, // dining
        Section {
            level: 0,
            plan: [4.4, 6.35, 11.45, 10.17],
        }, // kitchen
        Section {
            level: 0,
            plan: [4.4, 10.17, 11.45, 12.08],
        }, // bath
        Section {
            level: 0,
            plan: [4.4, 12.08, 11.45, 15.55],
        }, // bed
        Section {
            level: 0,
            plan: [13.35, 2.7, 20.44, 7.64],
        }, // living
        Section {
            level: 0,
            plan: [13.35, 7.64, 20.44, 11.6],
        }, // bed
        Section {
            level: 0,
            plan: [13.35, 11.6, 20.44, 15.55],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 0.0, 4.4, 13.25],
        }, // bed
        Section {
            level: 0,
            plan: [0.0, 13.25, 4.4, 15.55],
        }, // bath
    ],
};
