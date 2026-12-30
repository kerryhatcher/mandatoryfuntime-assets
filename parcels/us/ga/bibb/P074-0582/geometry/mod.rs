//! 1248 Johnson Avenue: a dark navy house of 1900 with ochre trim, a steep front gable with a wide window, and a deep porch on round ochre columns over dark red brick.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0582"],
    address: "1248 Johnson Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Shingles and boards, trim, gable, its window and slats, porch, columns, rail, dark steps between red cheek walls, walk, small lanterns, shrubs, crape myrtles",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Grey hipped roof with four gables",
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

crate::home_detail!(Vec2::new(-1461.5, 1494.5));

pub static HOME: Home = Home {
    at: [-1472.73, 1487.05, 89.4],
    floor: 33.59,
    coat: Coat {
        wall: C(0x2b3346),
        boards: Some(0.14),
        base: C(0x7c3330),
        trim: C(0xc79a45),
        shutter: C(0x2a302e),
        roof: C(0x6a6e72),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.3, 3.2, 13.7, 21.4], 4.3, 0.35, Crown::Hip(9.3)),
        Part::new([0.5, 21.4, 6.4, 23.5], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.2)),
        Part::new([4.0, 2.4, 10.0, 9.0], 4.6, 0.45, Crown::Deep(8.8)).on(4.2),
        Part::new([0.2, 8.6, 13.8, 13.6], 4.4, 0.3, Crown::Wide(8.8)).on(4.1),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(21.4),
            &[sash(&[8.15, 11.85], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Left(0.3),
            &[sash(&[4.72, 7.75, 10.78, 13.82, 16.85, 19.88], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(13.7),
            &[sash(&[4.72, 7.75, 10.78, 13.82, 16.85, 19.88], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Back(23.5),
            &[
                hole(Kind::Glazed, &[4.93], 0.45, [0.0, 2.1]),
                sash(&[1.98], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (On::Left(0.5), &[sash(&[22.45], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Right(6.4), &[sash(&[22.45], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Front(3.2), &[sash(&[3.4, 10.6], 0.55, [0.4, 2.6])]),
        (
            On::Front(2.4),
            &[
                sash(&[7.0], 0.8, [5.3, 6.5]).panes([3, 2]),
                hole(Kind::Louvre, &[7.0], 0.28, [7.2, 7.9]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.3, 0.5, 13.7, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.2),
            post: Post::Doric(0.14),
            posts: &[
                [0.6, 0.8],
                [3.16, 0.8],
                [5.72, 0.8],
                [8.28, 0.8],
                [10.84, 0.8],
                [13.4, 0.8],
                [0.6, 3.1],
                [13.4, 3.1],
            ],
            rails: &[
                &[[0.8, 0.8], [2.96, 0.8]],
                &[[3.36, 0.8], [5.52, 0.8]],
                &[[8.48, 0.8], [10.64, 0.8]],
                &[[11.04, 0.8], [13.2, 0.8]],
                &[[0.6, 1.0], [0.6, 2.9]],
                &[[13.4, 1.0], [13.4, 2.9]],
            ],
            steps: &[([7.0, 0.5], On::Front(0.0), 1.8, Mat::Charcoal)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.13, 23.5, 5.73, 24.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.93, 24.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    envelope: Some(&INSIDE),
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.0, -1.0], [7.0, -3.15]], 1.8)],
        shrubs: &[
            ([2.0, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([3.6, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([10.4, -1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([12.0, -1.0], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1435.0, 1500.5, 7.0, 23.2],
            [-1444.5, 1496.0, 7.0, 22.6],
            [-1428.0, 1498.5, 7.0, 20.3],
            [-1474.5, 1489.0, 1.5, 6.6],
        ],
        lot: &[
            [-1425.2, 1487.0],
            [-1475.5, 1486.9],
            [-1475.3, 1502.2],
            [-1425.1, 1502.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};

static INSIDE: Envelope = Envelope {
    name: "johnson_ave_1248",
    storeys: &[[0.0, 3.0]],
    trim: C(0xf0eee6),
    rooms: &[
        Section {
            level: 0,
            plan: [6.05, 3.2, 8.8, 21.4],
        }, // hall
        Section {
            level: 0,
            plan: [0.3, 3.2, 6.05, 9.19],
        }, // living
        Section {
            level: 0,
            plan: [0.3, 9.19, 6.05, 14.48],
        }, // bed
        Section {
            level: 0,
            plan: [0.3, 14.48, 6.05, 16.16],
        }, // bath
        Section {
            level: 0,
            plan: [0.3, 16.16, 6.05, 21.4],
        }, // bed
        Section {
            level: 0,
            plan: [8.8, 3.2, 13.7, 8.41],
        }, // dining
        Section {
            level: 0,
            plan: [8.8, 8.41, 13.7, 13.13],
        }, // kitchen
        Section {
            level: 0,
            plan: [8.8, 13.13, 13.7, 16.18],
        }, // bath
        Section {
            level: 0,
            plan: [8.8, 16.18, 13.7, 21.4],
        }, // bed
    ],
};
