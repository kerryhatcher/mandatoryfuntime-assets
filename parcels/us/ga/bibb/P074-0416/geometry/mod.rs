//! 1660 Rembert Avenue: a white cottage of about 1890 with a red roof of metal shingles, dark red shutters, a gable with a diamond of slats and a porch with a frieze of spindles.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P074-0416"],
    address: "1660 Rembert Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, red accents, red roof, gable, diamond, chimney, porch, turned posts, frieze, rail, red door, brick steps, clipped shrubs, walk",
            known: Known::Seen,
            from: "Street picture of June 2023, looked at only",
        },
        Evidence {
            what: "Red roof, grey porch roof, walk, small building behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights: the lidar shows only the trees over it",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides, the back and how the rooms join",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: no plan or photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1440.0, 1347.4));

pub static HOME: Home = Home {
    at: [-1434.58, 1339.62, 178.8],
    floor: 28.74,
    coat: Coat {
        wall: C(0xf2f1ec),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf7f6f2),
        shutter: C(0x7a2a2a),
        roof: C(0xa24f45),
        door: C(0x9a2828),
    },
    parts: &[
        Part::new([0.4, 3.2, 12.5, 13.0], 3.9, 0.35, Crown::Hip(7.2)),
        Part::new([0.0, 13.0, 6.0, 14.9], 3.0, 0.35, Crown::Shed(On::Front(0.0), 3.9)),
        Part::new([1.65, 26.85, 6.0, 30.09], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([6.8, 3.1, 12.6, 9.0], 3.9, 0.4, Crown::Deep(6.8)).on(3.6),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[6.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.0),
            &[sash(&[7.63, 10.88], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Left(0.4),
            &[sash(&[4.83, 8.1, 11.37], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Right(12.5),
            &[sash(&[4.83, 8.1, 11.37], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Back(14.9),
            &[
                hole(Kind::Glazed, &[4.5], 0.45, [0.0, 2.1]),
                sash(&[1.5], 0.46, [0.65, 2.55]).panes([2, 2]),
            ],
        ),
        (On::Left(0.0), &[sash(&[13.95], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Right(6.0), &[sash(&[13.95], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Front(26.85), &[hole(Kind::Garage, &[3.82], 1.25, [-0.73, 1.42])]),
        (
            On::Front(3.2),
            &[sash(&[2.0, 4.2, 8.4, 10.8], 0.46, [0.3, 2.6]).panes([2, 2]).shutters()],
        ),
        (On::Front(3.1), &[hole(Kind::Louvre, &[9.6], 0.3, [4.9, 5.5])]),
    ],
    porches: &[
        Porch {
            deck: [0.4, 0.0, 12.5, 3.2],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.8),
            post: Post::Turned(0.1),
            posts: &[
                [0.7, 0.3],
                [3.58, 0.3],
                [4.95, 0.3],
                [7.05, 0.3],
                [9.32, 0.3],
                [12.2, 0.3],
                [0.7, 3.1],
                [12.2, 3.1],
            ],
            rails: &[
                &[[0.9, 0.3], [3.38, 0.3]],
                &[[3.78, 0.3], [4.75, 0.3]],
                &[[7.25, 0.3], [9.12, 0.3]],
                &[[9.52, 0.3], [12.0, 0.3]],
                &[[0.7, 0.5], [0.7, 2.9]],
                &[[12.2, 0.5], [12.2, 2.9]],
            ],
            steps: &[([6.0, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.7, 14.9, 5.3, 16.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.5, 16.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [4.4, 7.8],
        half: [0.5, 0.4],
        top: 8.6,
        ink: C(0xa4543c),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.0, -1.5], [6.0, -6.15]], 1.5)],
        shrubs: &[
            ([1.2, -1.4], 0.6, 0.9, Mat::DarkLeaf),
            ([2.6, -1.4], 0.6, 0.9, Mat::DarkLeaf),
            ([4.0, -1.4], 0.6, 0.9, Mat::DarkLeaf),
            ([8.4, -1.4], 0.6, 0.9, Mat::DarkLeaf),
            ([9.8, -1.4], 0.6, 0.9, Mat::DarkLeaf),
            ([11.2, -1.4], 0.6, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-1444.5, 1366.0, 7.0, 27.1],
            [-1431.5, 1368.0, 6.7, 23.2],
            [-1429.0, 1357.5, 7.0, 19.5],
            [-1450.0, 1343.0, 4.0, 14.4],
            [-1450.5, 1347.0, 3.0, 14.1],
        ],
        lot: &[
            [-1428.5, 1332.8],
            [-1450.7, 1333.0],
            [-1450.3, 1371.8],
            [-1428.0, 1371.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
