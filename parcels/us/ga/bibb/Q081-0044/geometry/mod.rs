//! 964 Park Place: a pale blue-grey house of 1850 on a bank, with a carved trefoil in its broad front gable, an arcaded porch on slim posts and a red roof of pressed tin.
//!
//! Sources are in `notes/park-place.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q081-0044"],
    address: "964 Park Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, white trim, gable with its trefoil and brackets, windows, porch with arches and panelled frieze, brown double door, steps with two iron rails, clipped bank, shrubs, mailbox, brick chimneys, red roof",
            known: Known::Seen,
            from: "Photo of 2025 in a paper of the county design review, looked at only",
        },
        Evidence {
            what: "Small side porch with the same arches, low wing with a rail",
            known: Known::Seen,
            from: "Photo of 1987 in the same paper",
        },
        Evidence {
            what: "Roof parts, pool with its pale deck",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The red tin may have been taken off since: that was asked for in 2025",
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

crate::home_detail!(Vec2::new(-563.3, 1073.8));

pub static HOME: Home = Home {
    at: [-578.30, 1066.56, 78.2],
    floor: 39.35,
    coat: Coat {
        wall: C(0xb9c3cc),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf5f4ef),
        shutter: C(0x2a302e),
        roof: C(0xb0574b),
        door: C(0x6b3a26),
    },
    parts: &[
        Part::new([3.5, 2.4, 15.0, 17.1], 7.0, 0.35, Crown::Hip(10.4)).brackets(),
        Part::new([15.0, 8.1, 19.2, 15.6], 7.0, 0.35, Crown::Wide(9.4)).brackets(),
        Part::new([0.6, 17.1, 15.0, 22.6], 3.8, 0.35, Crown::Wide(5.3)),
        Part::new([15.0, 16.2, 18.1, 22.6], 3.8, 0.35, Crown::Wide(5.0)),
        Part::new([3.4, 2.3, 10.6, 9.0], 7.0, 0.55, Crown::Deep(10.0)).on(6.7),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[9.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(17.1),
            &[sash(&[4.94, 7.81, 10.69, 13.56], 0.46, [4.25, 6.2]).panes([2, 2])],
        ),
        (
            On::Left(3.5),
            &[
                sash(&[3.87, 6.81, 9.75, 12.69, 15.63], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.87, 6.81, 9.75, 12.69, 15.63], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (
            On::Right(15.0),
            &[
                sash(&[3.8, 6.6], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.7, 16.35], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (On::Front(8.1), &[sash(&[17.1], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(15.6),
            &[
                sash(&[17.1], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[17.1], 0.46, [4.25, 6.2]).panes([2, 2]),
            ],
        ),
        (On::Left(15.0), &[sash(&[11.85], 0.36, [7.35, 8.32]).panes([2, 2])]),
        (
            On::Right(19.2),
            &[
                sash(&[9.97, 13.72], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[9.97, 13.72], 0.46, [4.25, 6.2]).panes([2, 2]),
                sash(&[11.85], 0.36, [7.35, 8.32]).panes([2, 2]),
            ],
        ),
        (On::Front(17.1), &[sash(&[2.0], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Back(22.6),
            &[
                hole(Kind::Glazed, &[7.8], 0.45, [0.0, 2.1]),
                sash(&[2.04, 4.92, 10.68, 13.56], 0.46, [0.65, 2.75]).panes([2, 2]),
            ],
        ),
        (
            On::Left(0.6),
            &[sash(&[18.48, 21.23], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (On::Front(16.2), &[sash(&[16.55], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Back(22.6), &[sash(&[16.55], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Right(18.1),
            &[sash(&[17.8, 21.0], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Front(2.4),
            &[
                sash(&[5.2, 7.0, 13.4], 0.5, [0.1, 2.9]).panes([2, 2]),
                sash(&[5.6, 6.6, 9.4, 13.0], 0.42, [4.4, 6.3]).panes([2, 2]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [3.5, -0.2, 15.6, 2.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.08),
            posts: &[
                [3.8, 0.1],
                [6.68, 0.1],
                [9.55, 0.1],
                [12.42, 0.1],
                [15.3, 0.1],
                [3.8, 2.3],
                [15.3, 2.3],
            ],
            steps: &[([10.8, -0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [15.0, 5.1, 19.2, 8.1],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.08),
            posts: &[[15.3, 5.4], [18.9, 5.4], [18.9, 8.0]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.0, 22.6, 8.6, 23.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([7.8, 23.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.9, 13.2],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0xa4543c),
        },
        Stack {
            at: [13.6, 9.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0xa4543c),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[10.8, -1.7], [10.8, -11.1]], 1.4)],
        shrubs: &[
            ([4.4, -1.4], 0.8, 1.1, Mat::DarkLeaf),
            ([6.0, -1.4], 0.8, 1.1, Mat::DarkLeaf),
            ([7.6, -1.4], 0.8, 1.1, Mat::DarkLeaf),
            ([13.0, -1.4], 0.9, 1.3, Mat::DarkLeaf),
            ([14.8, -1.4], 0.9, 1.2, Mat::DarkLeaf),
        ],
        trees: &[
            [-573.0, 1057.0, 2.5, 20.6],
            [-579.5, 1055.5, 5.0, 19.2],
            [-559.0, 1095.0, 6.0, 15.0],
            [-544.0, 1063.0, 2.0, 8.2],
            [-554.0, 1058.0, 2.0, 2.9],
        ],
        lot: &[[-559.8, 1051.1], [-583.9, 1056.4], [-568.5, 1120.9], [-541.7, 1060.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
