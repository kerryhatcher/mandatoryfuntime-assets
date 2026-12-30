//! 940 Orange Terrace: a dark slate-blue house of 1880 near the corner of College Street, with a wide gable on brackets, three tall windows upstairs and a porch of lacy arches across its front.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0050"],
    address: "940 Orange Terrace",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable, cornice with brackets, diamond vent, windows, porch, slim posts, arched brackets, pair of dark doors with arched panes, brick steps, brick walk, purple and green clipped shrubs, lamp post",
            known: Known::Seen,
            from: "Street picture of April 2022, looked at only",
        },
        Evidence {
            what: "Brown-grey roofs, wing behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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

crate::home_detail!(Vec2::new(-560.6, 970.5));

pub static HOME: Home = Home {
    at: [-551.53, 964.66, -156.4],
    floor: 37.27,
    coat: Coat {
        wall: C(0x3a424e),
        boards: Some(0.14),
        base: C(0x7a4335),
        trim: C(0x59616d),
        shutter: C(0x2a302e),
        roof: C(0x6b625a),
        door: C(0x201c1c),
    },
    parts: &[
        Part::new([1.5, 1.7, 12.0, 14.7], 6.9, 0.35, Crown::Hip(10.6)).brackets(),
        Part::new([1.0, 14.7, 5.6, 21.1], 4.6, 0.35, Crown::Shed(On::Left(0.0), 6.4)),
        Part::new([12.0, 7.7, 14.6, 14.7], 6.6, 0.35, Crown::Wide(8.8)).brackets(),
        Part::new([0.0, 7.9, 1.5, 14.7], 6.6, 0.35, Crown::Hip(8.4)).brackets(),
        Part::new([1.4, 1.6, 12.1, 9.0], 6.9, 0.55, Crown::Deep(10.4)).on(6.6),
    ],
    walls: &[
        (On::Front(1.7), &[hole(Kind::Glazed, &[8.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.7),
            &[
                sash(&[7.13, 10.38], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[7.13, 10.38], 0.46, [4.2, 6.15]).panes([2, 2]),
            ],
        ),
        (
            On::Left(1.5),
            &[
                sash(&[3.2, 6.2], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.2, 6.2], 0.46, [4.2, 6.15]).panes([2, 2]),
            ],
        ),
        (
            On::Right(12.0),
            &[
                sash(&[3.15, 6.05], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.5], 0.46, [4.2, 6.15]).panes([2, 2]),
            ],
        ),
        (On::Left(1.0), &[sash(&[16.3, 19.5], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Right(5.6), &[sash(&[16.3, 19.5], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Front(7.7), &[sash(&[13.3], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Back(14.7),
            &[
                sash(&[13.3], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[13.3], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (On::Left(12.0), &[sash(&[11.2], 0.36, [6.95, 7.81]).panes([2, 2])]),
        (
            On::Right(14.6),
            &[
                sash(&[9.45, 12.95], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[9.45, 12.95], 0.46, [4.05, 5.8]).panes([2, 2]),
                sash(&[11.2], 0.36, [6.95, 7.81]).panes([2, 2]),
            ],
        ),
        (
            On::Front(7.9),
            &[
                sash(&[0.75], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[0.75], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[9.6, 13.0], 0.46, [0.65, 2.55]).panes([2, 2]),
                sash(&[9.6, 13.0], 0.46, [4.05, 5.8]).panes([2, 2]),
            ],
        ),
        (
            On::Front(1.7),
            &[
                sash(&[3.2, 5.6, 10.6], 0.46, [0.2, 2.7]).panes([2, 2]),
                sash(&[3.6, 6.7, 9.8], 0.46, [4.3, 6.3]).panes([2, 2]),
            ],
        ),
        (On::Front(1.6), &[hole(Kind::Louvre, &[6.7], 0.3, [8.6, 9.2])]),
    ],
    porches: &[
        Porch {
            deck: [1.5, -0.6, 12.0, 1.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.08),
            posts: &[
                [1.8, -0.3],
                [4.27, -0.3],
                [6.75, -0.3],
                [9.22, -0.3],
                [11.7, -0.3],
                [1.8, 1.6],
                [11.7, 1.6],
            ],
            steps: &[([8.2, -0.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [12.0, 5.4, 14.6, 7.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.9),
            post: Post::Square(0.08),
            posts: &[[12.3, 5.7], [14.3, 5.7], [14.3, 7.6]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.9, 7.7],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [11.6, 12.9],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[8.2, -2.1], [8.2, -11.25]], 1.5)],
        shrubs: &[
            ([4.6, -6.0], 1.0, 1.7, Mat::DarkLeaf),
            ([11.0, -4.4], 0.8, 1.1, Mat::DarkLeaf),
            ([12.6, -3.6], 0.8, 1.1, Mat::DarkLeaf),
            ([2.6, -1.6], 0.7, 0.8, Mat::DarkLeaf),
        ],
        trees: &[
            [-545.5, 964.5, 7.0, 20.3],
            [-554.0, 979.5, 2.5, 14.9],
            [-552.0, 976.0, 2.5, 12.8],
            [-557.0, 980.0, 2.0, 12.4],
            [-565.0, 959.5, 4.0, 9.7],
            [-566.5, 954.0, 6.5, 8.3],
        ],
        lot: &[[-544.4, 962.7], [-566.1, 952.8], [-576.8, 977.3], [-555.6, 987.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
