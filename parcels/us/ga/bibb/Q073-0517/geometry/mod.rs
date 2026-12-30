//! 1146 Appleton Avenue: a pale yellow cottage, of 1871 by one account, with dark shutters, a red door between lights and a porch with scrolled brackets at the end of a brick walk between box hedges.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0517"],
    address: "1146 Appleton Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, chimney, porch, posts, brackets, rail, red door, tall windows, shutters, steps, brick walk, box hedges, trees",
            known: Known::Seen,
            from: "Street picture of November 2018, looked at only",
        },
        Evidence {
            what: "Steep dark roof with a front gable, two chimneys, deck behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The rooms: a listing tells of 2 bedrooms, but no plan was found, so walls, doors, stair and furniture are our own",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-823.6, 1074.0));

pub static HOME: Home = Home {
    at: [-813.18, 1069.80, -152.8],
    floor: 35.32,
    coat: Coat {
        wall: C(0xeee3b4),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf6f4ec),
        shutter: C(0x27312e),
        roof: C(0x4d5156),
        door: C(0xa3282a),
    },
    parts: &[
        Part::new([0.8, 2.6, 14.0, 14.4], 4.0, 0.35, Crown::Wide(8.8)),
        Part::new([10.4, 14.4, 14.3, 16.5], 2.9, 0.35, Crown::Shed(On::Front(0.0), 3.6)),
        Part::new([5.6, 3.4, 9.2, 8.6], 5.6, 0.3, Crown::Deep(7.9)).on(4.2),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[7.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.4),
            &[sash(&[2.37, 5.5, 8.63], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[4.08, 7.03, 9.97, 12.93], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[8.5], 0.36, [4.35, 5.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(14.0),
            &[
                sash(&[4.08, 7.03, 9.97, 12.93], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[8.5], 0.36, [4.35, 5.45]).panes([2, 2]),
            ],
        ),
        (On::Back(16.5), &[hole(Kind::Glazed, &[12.35], 0.45, [0.0, 2.1])]),
        (On::Left(10.4), &[sash(&[15.45], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Right(14.3), &[sash(&[15.45], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Front(2.6),
            &[sash(&[2.6, 4.8, 10.0, 12.2], 0.48, [0.1, 2.7]).panes([2, 2]).shutters()],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.2, 14.0, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.8),
            post: Post::Square(0.09),
            posts: &[
                [1.1, 0.5],
                [3.62, 0.5],
                [6.14, 0.5],
                [8.66, 0.5],
                [11.18, 0.5],
                [13.7, 0.5],
                [1.1, 2.5],
                [13.7, 2.5],
            ],
            rails: &[
                &[[1.3, 0.5], [3.42, 0.5]],
                &[[3.82, 0.5], [5.94, 0.5]],
                &[[8.86, 0.5], [10.98, 0.5]],
                &[[11.38, 0.5], [13.5, 0.5]],
                &[[1.1, 0.7], [1.1, 2.3]],
                &[[13.7, 0.7], [13.7, 2.3]],
            ],
            steps: &[([7.4, 0.2], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.55, 16.5, 13.15, 17.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.35, 17.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.4, 8.8],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [10.6, 8.8],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.4, -1.3], [7.4, -6.45]], 1.6)],
        shrubs: &[
            ([6.2, -1.2], 0.45, 0.8, Mat::DarkLeaf),
            ([8.6, -1.2], 0.45, 0.8, Mat::DarkLeaf),
            ([6.2, -2.3], 0.45, 0.8, Mat::DarkLeaf),
            ([8.6, -2.3], 0.45, 0.8, Mat::DarkLeaf),
            ([6.2, -3.4], 0.45, 0.8, Mat::DarkLeaf),
            ([8.6, -3.4], 0.45, 0.8, Mat::DarkLeaf),
            ([6.2, -4.5], 0.45, 0.8, Mat::DarkLeaf),
            ([8.6, -4.5], 0.45, 0.8, Mat::DarkLeaf),
            ([6.2, -5.6], 0.45, 0.8, Mat::DarkLeaf),
            ([8.6, -5.6], 0.45, 0.8, Mat::DarkLeaf),
            ([1.6, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([2.8, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([4.0, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([5.2, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([9.8, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([11.0, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([12.2, -0.7], 0.5, 0.8, Mat::DarkLeaf),
            ([13.4, -0.7], 0.5, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-811.0, 1079.0, 6.0, 20.2],
            [-827.0, 1091.0, 6.0, 20.2],
            [-816.5, 1079.5, 3.5, 17.9],
            [-833.0, 1094.0, 7.0, 17.8],
            [-834.0, 1086.5, 7.0, 17.5],
            [-849.0, 1087.0, 7.0, 15.8],
            [-826.5, 1058.0, 5.0, 13.3],
            [-847.0, 1093.5, 5.0, 10.6],
            [-818.5, 1061.0, 4.5, 9.8],
            [-802.0, 1070.0, 3.5, 9.5],
        ],
        lot: &[
            [-850.1, 1107.8],
            [-815.3, 1086.8],
            [-799.1, 1071.3],
            [-827.4, 1055.5],
            [-839.0, 1083.5],
            [-849.6, 1078.8],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "appleton_ave_1146",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.45, 2.6, 9.3, 14.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.8, 2.6, 6.45, 7.87],
        }, // living
        Section {
            level: 0,
            plan: [0.8, 7.87, 6.45, 10.65],
        }, // bath
        Section {
            level: 0,
            plan: [0.8, 10.65, 6.45, 14.4],
        }, // bed
        Section {
            level: 0,
            plan: [9.3, 2.6, 14.0, 6.33],
        }, // dining
        Section {
            level: 0,
            plan: [9.3, 6.33, 14.0, 10.65],
        }, // kitchen
        Section {
            level: 0,
            plan: [9.3, 10.65, 14.0, 14.4],
        }, // bed
    ],
};
