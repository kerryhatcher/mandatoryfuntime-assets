//! 938 High Street: a great house in tan brick, said to be of about 1845 and much altered, with two tall storeys under a brown mansard with dormers, and a deep porch with round corners on brick piers that carries a railed terrace.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0520"],
    address: "938 High St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, cream trim, brackets, mansard with three slatted dormers, five tall windows with stone heads, porch with square piers, iron rail, bent red-brown eave, terrace with pipe rail between short piers, doors of small panes, stone steps, walk, lawn, azaleas",
            known: Known::Seen,
            from: "Photo of 2023 on the site Vanishing Georgia, looked at only",
        },
        Evidence {
            what: "Flat roofs with machines, pool with its deck, patterned paving, gravel court, two buildings on the alley",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The parts of the back",
            known: Known::Measured,
            from: "Lidar of 2019-20",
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
    also: &[Vec2::new(-595.1, 584.4), Vec2::new(-577.8, 582.7)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-584.1, 537.3));

pub static HOME: Home = Home {
    at: [-573.82, 525.07, 177.6],
    floor: 32.17,
    coat: Coat {
        wall: C(0xb29a78),
        boards: None,
        base: C(0xa58c6b),
        trim: C(0xe9dfc0),
        shutter: C(0x2a302e),
        roof: C(0x6e5048),
        door: C(0x4a3a2c),
    },
    parts: &[
        Part::new(
            [3.5, 5.9, 19.3, 19.3],
            7.6,
            0.35,
            Crown::Deck([4.4, 6.9, 18.4, 18.4], 10.6),
        ),
        Part::new(
            [19.3, 9.7, 23.0, 16.0],
            7.2,
            0.35,
            Crown::Deck([19.3, 10.6, 22.2, 15.2], 9.6),
        ),
        Part::new([0.0, 9.6, 3.5, 12.4], 7.0, 0.12, Crown::Flat(0.0)),
        Part::new([2.3, 19.3, 8.4, 24.0], 3.6, 0.35, Crown::Shed(On::Back(0.0), 5.4)),
        Part::new([-0.16, 52.18, 7.68, 63.89], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([9.28, 57.22, 17.78, 61.88], 1.0, 0.35, Crown::Hip(2.25)),
        Part::new([2.45, 49.48, 7.45, 52.18], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([7.68, 58.1, 9.28, 63.89], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([9.28, 61.88, 10.42, 63.89], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([19.3, 53.92, 29.13, 62.16], 1.37, 0.35, Crown::Hip(2.62)),
        Part::new([6.45, 6.3, 7.55, 8.6], 9.5, 0.1, Crown::Hip(9.8)).on(7.9),
        Part::new([10.85, 6.3, 11.95, 8.6], 9.5, 0.1, Crown::Hip(9.8)).on(7.9),
        Part::new([15.25, 6.3, 16.35, 8.6], 9.5, 0.1, Crown::Hip(9.8)).on(7.9),
    ],
    walls: &[
        (On::Front(5.9), &[hole(Kind::Glazed, &[9.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(19.3),
            &[
                sash(&[9.68, 12.43, 15.18, 17.93], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[9.68, 12.43, 15.18, 17.93], 0.46, [4.5, 6.45]).panes([3, 5]),
            ],
        ),
        (
            On::Left(3.5),
            &[
                sash(&[7.7, 14.05, 17.55], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[14.05, 17.55], 0.46, [4.5, 6.45]).panes([3, 5]),
            ],
        ),
        (
            On::Right(19.3),
            &[
                sash(&[7.7, 17.6], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[17.6], 0.46, [4.5, 6.45]).panes([3, 5]),
            ],
        ),
        (On::Front(9.7), &[sash(&[21.15], 0.46, [0.65, 2.75]).panes([3, 5])]),
        (
            On::Back(16.0),
            &[
                sash(&[21.15], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[21.15], 0.46, [4.35, 6.3]).panes([3, 5]),
            ],
        ),
        (
            On::Right(23.0),
            &[
                sash(&[11.27, 14.43], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[11.27, 14.43], 0.46, [4.35, 6.3]).panes([3, 5]),
            ],
        ),
        (On::Front(9.6), &[sash(&[1.75], 0.46, [0.65, 2.75]).panes([3, 5])]),
        (
            On::Back(12.4),
            &[
                sash(&[1.75], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[1.75], 0.46, [4.25, 6.2]).panes([3, 5]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[11.0], 0.46, [0.65, 2.75]).panes([3, 5]),
                sash(&[11.0], 0.46, [4.25, 6.2]).panes([3, 5]),
            ],
        ),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[6.88], 0.45, [0.0, 2.1]),
                sash(&[3.83], 0.46, [0.65, 2.75]).panes([3, 5]),
            ],
        ),
        (
            On::Left(2.3),
            &[sash(&[20.48, 22.82], 0.46, [0.65, 2.75]).panes([3, 5])],
        ),
        (
            On::Right(8.4),
            &[sash(&[20.48, 22.82], 0.46, [0.65, 2.75]).panes([3, 5])],
        ),
        (
            On::Front(52.18),
            &[
                hole(Kind::Garage, &[1.8], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[5.72], 1.25, [-0.65, 1.5]),
            ],
        ),
        (On::Front(49.48), &[hole(Kind::Garage, &[4.95], 1.25, [-0.65, 1.5])]),
        (On::Front(58.1), &[hole(Kind::Door, &[8.48], 0.42, [-0.65, 1.3])]),
        (
            On::Front(5.9),
            &[
                hole(Kind::Glazed, &[5.4, 7.2, 11.4, 13.8, 16.2], 0.55, [0.0, 2.7]).panes([3, 5]),
                sash(&[5.6, 8.5, 11.4, 14.3, 17.2], 0.52, [4.4, 6.9]).panes([1, 1]),
            ],
        ),
        (
            On::Front(6.3),
            &[hole(Kind::Louvre, &[7.0, 11.4, 15.8], 0.34, [8.4, 9.3])],
        ),
        (On::Front(9.7), &[sash(&[21.2], 0.5, [4.4, 6.5]).panes([1, 1])]),
    ],
    porches: &[
        Porch {
            deck: [3.5, 0.7, 19.3, 5.9],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.24),
            posts: &[
                [3.8, 1.0],
                [6.33, 1.0],
                [7.95, 1.0],
                [10.05, 1.0],
                [11.4, 1.0],
                [13.93, 1.0],
                [16.47, 1.0],
                [19.0, 1.0],
            ],
            rails: &[
                &[[4.0, 1.0], [6.13, 1.0]],
                &[[6.53, 1.0], [7.75, 1.0]],
                &[[10.25, 1.0], [11.2, 1.0]],
                &[[11.6, 1.0], [13.73, 1.0]],
                &[[14.13, 1.0], [16.27, 1.0]],
                &[[16.67, 1.0], [18.8, 1.0]],
            ],
            steps: &[([9.0, 0.7], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [19.3, 1.6, 23.0, 9.7],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.24),
            posts: &[[19.6, 1.9], [22.7, 1.9], [22.7, 4.47], [22.7, 7.03], [22.7, 9.6]],
            rails: &[
                &[[19.8, 1.9], [22.5, 1.9]],
                &[[22.7, 2.1], [22.7, 4.27]],
                &[[22.7, 4.67], [22.7, 6.83]],
                &[[22.7, 7.23], [22.7, 9.4]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.0, 2.0, 3.5, 9.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.24),
            posts: &[[0.3, 2.3], [3.2, 2.3], [0.3, 4.7], [0.3, 7.1], [0.3, 9.5]],
            rails: &[
                &[[0.5, 2.3], [3.0, 2.3]],
                &[[0.3, 2.5], [0.3, 4.5]],
                &[[0.3, 4.9], [0.3, 6.9]],
                &[[0.3, 7.3], [0.3, 9.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.08, 24.0, 7.67, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.88, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [6.7, 16.5],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [16.9, 17.4],
            half: [0.5, 0.4],
            top: 12.8,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[9.0, -0.8], [9.0, -14.2]], 2.0)],
        shrubs: &[
            ([4.4, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([5.6, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([6.8, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([11.4, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([12.6, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([13.8, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([15.0, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([16.2, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([17.4, -0.6], 0.5, 0.6, Mat::DarkLeaf),
            ([18.6, -0.6], 0.5, 0.6, Mat::DarkLeaf),
        ],
        coolers: &[[1.2, 17.4]],
        trees: &[
            [-582.0, 576.5, 4.0, 21.1],
            [-582.5, 558.5, 7.0, 20.1],
            [-587.0, 554.5, 7.0, 19.0],
            [-595.0, 546.0, 6.0, 17.4],
            [-575.5, 566.5, 7.0, 18.4],
            [-583.0, 570.5, 7.0, 15.3],
            [-589.5, 576.5, 1.5, 3.8],
            [-573.0, 541.0, 2.0, 3.5],
        ],
        lot: &[[-572.0, 525.3], [-600.2, 525.3], [-599.2, 589.5], [-571.0, 589.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
