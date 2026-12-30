//! 556 College Street: a pool house in pale stucco under a red metal roof, on a wooded lot behind a long swimming pool. Its porch has a row of tall glass doors under an arched window.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0250"],
    address: "556 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, gable, porch posts, arched window over glass doors, windows of small panes, steps, brick walls, tiled edge of the pool",
            known: Known::Seen,
            from: "Photo in the county assessor's record of 562 College Street",
        },
        Evidence {
            what: "Red roof, pool and its deck, trees",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "That the photo shows this building: its roof, its pool and its size agree",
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

crate::home_detail!(Vec2::new(-821.9, 535.4));

pub static HOME: Home = Home {
    at: [-814.86, 524.81, 164.4],
    floor: 37.60,
    coat: Coat {
        wall: C(0xe2dccb),
        boards: None,
        base: C(0xcfc8b6),
        trim: C(0xf4f2ea),
        shutter: C(0x2a302e),
        roof: C(0xa8383a),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([4.4, 1.0, 14.4, 12.6], 2.3, 0.35, Crown::Deep(4.0)),
        Part::new([14.4, 1.0, 16.8, 12.6], 2.1, 0.1, Crown::Shed(On::Left(0.0), 2.7)),
        Part::new([0.0, 12.6, 5.3, 18.6], 2.1, 0.12, Crown::Flat(0.0)),
        Part::new([6.6, -0.7, 12.2, 4.0], 3.0, 0.35, Crown::Deep(4.3)).on(2.7),
    ],
    walls: &[
        (
            On::Back(12.6),
            &[sash(&[6.73, 9.8, 12.87], 0.42, [0.65, 1.95]).panes([3, 4])],
        ),
        (
            On::Left(4.4),
            &[sash(&[2.45, 5.35, 8.25, 11.15], 0.42, [0.65, 1.95]).panes([3, 4])],
        ),
        (On::Back(12.6), &[sash(&[15.6], 0.42, [0.65, 1.75]).panes([3, 4])]),
        (
            On::Right(16.8),
            &[sash(&[2.45, 5.35, 8.25, 11.15], 0.42, [0.65, 1.75]).panes([3, 4])],
        ),
        (On::Front(12.6), &[sash(&[2.1], 0.42, [0.65, 1.75]).panes([3, 4])]),
        (
            On::Back(18.6),
            &[
                hole(Kind::Glazed, &[3.97], 0.45, [0.0, 2.1]),
                sash(&[1.32], 0.42, [0.65, 1.75]).panes([3, 4]),
            ],
        ),
        (On::Left(0.0), &[sash(&[14.1, 17.1], 0.42, [0.65, 1.75]).panes([3, 4])]),
        (On::Right(5.3), &[sash(&[14.1, 17.1], 0.42, [0.65, 1.75]).panes([3, 4])]),
        (
            On::Front(1.0),
            &[
                hole(Kind::Fixed([3, 5]), &[8.0], 0.5, [0.05, 2.05]),
                hole(Kind::Fixed([3, 5]), &[9.1], 0.5, [0.05, 2.05]),
                hole(Kind::Glazed, &[10.2], 0.5, [0.05, 2.05]),
                sash(&[13.4], 0.5, [0.4, 2.0]).panes([3, 4]),
                sash(&[5.4], 0.5, [1.2, 1.9]).panes([4, 1]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [6.8, -0.6, 12.0, 1.0],
            y: [-0.06, 2.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Square(0.12),
            posts: &[[7.1, -0.3], [11.7, -0.3], [7.1, 0.9], [11.7, 0.9]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.17, 18.6, 4.77, 19.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([3.97, 19.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Concrete,
                &[[12.83, -20.01], [1.27, -16.77], [6.28, 1.14], [17.84, -2.09]],
            ),
            (
                Mat::Water,
                &[[9.51, -17.0], [5.08, -15.76], [9.23, -0.93], [13.66, -2.17]],
            ),
        ],
        shrubs: &[
            ([17.6, 0.0], 0.5, 1.6, Mat::DarkLeaf),
            ([17.6, -1.1], 0.5, 1.44, Mat::DarkLeaf),
        ],
        trees: &[
            [-833.0, 514.4, 3.0, 15.8],
            [-867.5, 529.0, 6.0, 13.1],
            [-861.5, 518.5, 2.0, 17.0],
            [-848.5, 531.5, 6.0, 12.6],
            [-842.5, 530.0, 7.0, 12.6],
            [-864.0, 524.5, 2.5, 16.6],
            [-842.5, 540.0, 6.5, 10.7],
            [-864.5, 521.0, 2.0, 16.9],
            [-838.5, 519.5, 3.0, 10.0],
            [-824.5, 507.5, 2.5, 10.1],
            [-844.5, 544.0, 3.5, 10.4],
            [-858.5, 522.5, 2.5, 9.3],
            [-858.5, 528.0, 2.5, 7.5],
            [-820.5, 522.0, 2.0, 3.8],
        ],
        lot: &[[-824.0, 506.2], [-870.3, 519.9], [-861.5, 551.7], [-815.3, 538.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
