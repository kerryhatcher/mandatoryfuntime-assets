//! 546 Arlington Place: a grey house of 1890 with steep roofs in many gables, two red chimneys, a red door between lanterns and a porch on fluted white columns over brick steps.
//!
//! Sources are in `notes/appleton-johnson-rembert.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0227"],
    address: "546 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, fluted column, red door with its pane, two lanterns, dark porch floor, brick steps with side walls",
            known: Known::Seen,
            from: "Photo of a prize given in 2017, looked at only; taken to be this porch",
        },
        Evidence {
            what: "Dark grey roof, chimneys, dormers, flat middle, brick walk with steps, brick wall, clipped shrubs, metal-roofed building behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The windows of the front",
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
    also: &[Vec2::new(-1003.6, 560.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1024.8, 568.4));

pub static HOME: Home = Home {
    at: [-1037.31, 564.25, 75.0],
    floor: 33.92,
    coat: Coat {
        wall: C(0x9ba2a6),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf6f5f1),
        shutter: C(0x2a302e),
        roof: C(0x55595e),
        door: C(0x9c2626),
    },
    parts: &[
        Part::new([2.0, 3.0, 11.5, 16.6], 7.4, 0.35, Crown::Hip(12.0)),
        Part::new([8.6, 16.6, 12.4, 20.6], 6.8, 0.12, Crown::Flat(0.0)),
        Part::new([8.6, 20.6, 12.4, 25.6], 2.8, 0.35, Crown::Shed(On::Left(0.0), 4.4)),
        Part::new([11.5, 8.2, 12.4, 16.6], 7.0, 0.12, Crown::Flat(0.0)),
        Part::new([1.6, 30.54, 6.86, 35.12], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([2.0, 2.9, 6.4, 9.0], 7.4, 0.4, Crown::Deep(10.8)).on(7.0),
        Part::new([8.0, 8.4, 12.4, 12.6], 7.4, 0.35, Crown::Wide(10.6)).on(7.0),
    ],
    walls: &[
        (
            On::Front(3.0),
            &[
                hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15]),
                sash(&[3.58, 9.92], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Back(16.6),
            &[
                sash(&[3.6, 6.8], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.6, 6.8], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.0),
            &[
                sash(&[4.7, 8.1, 11.5, 14.9], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[15.4], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Right(11.5),
            &[
                sash(&[4.25, 6.75], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.25, 6.75], 0.46, [4.45, 6.4]).panes([1, 1]),
            ],
        ),
        (
            On::Left(8.6),
            &[
                sash(&[18.6], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[18.6], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.4),
            &[
                sash(&[18.6], 0.46, [0.65, 2.55]).panes([1, 1]),
                sash(&[18.6], 0.46, [4.15, 5.9]).panes([1, 1]),
            ],
        ),
        (On::Back(25.6), &[hole(Kind::Glazed, &[10.5], 0.45, [0.0, 2.1])]),
        (
            On::Left(8.6),
            &[sash(&[21.85, 24.35], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Right(12.4),
            &[sash(&[21.85, 24.35], 0.46, [0.65, 2.45]).panes([1, 1])],
        ),
        (
            On::Right(12.4),
            &[
                sash(&[9.6, 12.4, 15.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[9.6, 12.4, 15.2], 0.46, [4.25, 6.2]).panes([1, 1]),
            ],
        ),
        (On::Front(30.54), &[hole(Kind::Garage, &[4.23], 1.25, [-1.89, 0.26])]),
    ],
    porches: &[
        Porch {
            deck: [1.0, 0.0, 11.5, 3.0],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[
                [1.3, 0.3],
                [3.77, 0.3],
                [5.75, 0.3],
                [7.85, 0.3],
                [8.72, 0.3],
                [11.2, 0.3],
                [1.3, 2.9],
                [11.2, 2.9],
            ],
            rails: &[
                &[[1.5, 0.3], [3.57, 0.3]],
                &[[3.97, 0.3], [5.55, 0.3]],
                &[[8.05, 0.3], [8.52, 0.3]],
                &[[8.92, 0.3], [11.0, 0.3]],
                &[[1.3, 0.5], [1.3, 2.7]],
                &[[11.2, 0.5], [11.2, 2.7]],
            ],
            steps: &[([6.8, 0.0], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.0, 3.0, 2.0, 14.3],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.17),
            posts: &[[1.3, 3.3], [1.3, 6.02], [1.3, 8.75], [1.3, 11.48], [1.3, 14.2]],
            rails: &[
                &[[1.3, 3.5], [1.3, 5.82]],
                &[[1.3, 6.22], [1.3, 8.55]],
                &[[1.3, 8.95], [1.3, 11.28]],
                &[[1.3, 11.68], [1.3, 14.0]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.7, 25.6, 11.3, 26.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.5, 26.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.6, 9.4],
            half: [0.5, 0.4],
            top: 13.4,
            ink: C(0xa4543c),
        },
        Stack {
            at: [9.4, 14.0],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0xa4543c),
        },
    ],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.8, -1.5], [6.8, -9.65]], 1.8)],
        shrubs: &[
            ([5.4, -1.8], 0.6, 1.5, Mat::DarkLeaf),
            ([8.2, -1.8], 0.6, 1.5, Mat::DarkLeaf),
        ],
        walls: &[
            // Stepped red-brick retaining walls along the Arlington Pl terrace and driveway edge (IMG_6769, IMG_6776).
            (&[[-0.2, -9.6], [5.8, -9.6], [5.8, -7.8]], 0.34, 0.72, Mat::RedBrick),
            (&[[7.8, -7.8], [7.8, -9.6], [13.2, -9.6]], 0.34, 0.72, Mat::RedBrick),
            (&[[-0.2, -4.8], [5.8, -4.8]], 0.30, 0.55, Mat::RedBrick),
            (&[[7.8, -4.8], [13.2, -4.8]], 0.30, 0.55, Mat::RedBrick),
        ],
        fences: &[(&[[13.1, 24.8], [13.2, 43.4], [13.2, 56.8]], 1.6, Fence::Boards)],
        trees: &[
            [-974.5, 554.5, 7.0, 18.5],
            [-1013.5, 559.5, 3.5, 15.8],
            [-968.0, 558.0, 6.0, 15.5],
            [-988.5, 551.0, 3.0, 13.4],
            [-1002.0, 554.5, 5.9, 13.4],
            [-990.0, 556.0, 1.5, 8.0],
            [-986.0, 555.5, 1.5, 9.6],
        ],
        lot: &[[-971.0, 545.1], [-1032.3, 561.8], [-1028.5, 577.7], [-966.7, 560.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
