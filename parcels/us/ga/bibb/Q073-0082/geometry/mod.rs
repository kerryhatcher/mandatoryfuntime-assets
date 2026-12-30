//! 353 Madison Street: the house and pharmacy of 1890 of the Black physician E. E. Green, long empty: white boards, two storeys, a tall gable at the right and a heavy flat porch of masonry with its openings shut with boards.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0082"],
    address: "353 Madison St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with shingles and a pointed vent, upper windows, porch with square piers, plywood in the openings, steps with a pipe rail, low brick foot, number",
            known: Known::Seen,
            from: "Photo of a prize of the Historic Macon Foundation of 2022, looked at only",
        },
        Evidence {
            what: "Grey-brown roof with cross gables, porch, white roof behind, walk",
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

crate::home_detail!(Vec2::new(-1178.0, 194.1));

pub static HOME: Home = Home {
    at: [-1169.84, 197.98, -105.3],
    floor: 33.53,
    coat: Coat {
        wall: C(0xf0efe9),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf7f6f2),
        shutter: C(0x2a302e),
        roof: C(0x57534f),
        door: C(0xb98f5a),
    },
    parts: &[
        Part::new([0.0, 4.4, 7.4, 10.4], 5.6, 0.35, Crown::Wide(8.6)),
        Part::new([7.4, 0.4, 12.4, 13.2], 5.6, 0.35, Crown::Deep(9.1)),
        Part::new([0.0, 10.4, 7.4, 13.0], 3.0, 0.35, Crown::Shed(On::Front(0.0), 4.4)),
    ],
    skins: &[
        Skin(On::Front(4.4), [0.75, 2.05], [0.25, 2.45], 0.05, C(0xb98f5a)),
        Skin(On::Front(4.4), [3.15, 4.45], [0.25, 2.45], 0.05, C(0xb98f5a)),
        Skin(On::Front(0.4), [10.1, 11.1], [4.45, 5.25], 0.05, C(0xb98f5a)),
    ],
    walls: &[
        (On::Front(4.4), &[hole(Kind::Glazed, &[6.2], 0.48, [0.0, 2.15])]),
        (
            On::Left(0.0),
            &[
                sash(&[5.9, 8.9], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[5.9, 8.9], 0.46, [3.55, 5.15]).panes([2, 1]),
                sash(&[7.4], 0.36, [5.95, 7.05]).panes([2, 1]),
            ],
        ),
        (On::Right(7.4), &[sash(&[7.4], 0.36, [5.95, 7.05]).panes([2, 1])]),
        (
            On::Back(13.2),
            &[
                hole(Kind::Glazed, &[11.15], 0.45, [0.0, 2.1]),
                sash(&[8.65], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[8.65, 11.15], 0.46, [3.55, 5.15]).panes([2, 1]),
                sash(&[9.9], 0.36, [5.95, 7.05]).panes([2, 1]),
            ],
        ),
        (On::Left(7.4), &[sash(&[2.3], 0.46, [0.65, 2.4]).panes([2, 1])]),
        (
            On::Right(12.4),
            &[
                sash(&[2.0, 5.2, 8.4, 11.6], 0.46, [0.65, 2.4]).panes([2, 1]),
                sash(&[2.0, 5.2, 8.4, 11.6], 0.46, [3.55, 5.15]).panes([2, 1]),
            ],
        ),
        (On::Back(13.0), &[sash(&[1.85, 5.55], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Left(0.0), &[sash(&[11.7], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Front(4.4),
            &[
                sash(&[1.6, 3.8, 6.2], 0.42, [3.7, 5.2]).panes([2, 1]),
                sash(&[1.4, 3.8], 0.6, [0.3, 2.4]),
            ],
        ),
        (
            On::Front(0.4),
            &[
                sash(&[9.4, 10.6], 0.46, [0.8, 2.7]).panes([2, 1]),
                sash(&[9.4, 10.6], 0.46, [3.7, 5.2]).panes([2, 1]),
                hole(Kind::Louvre, &[9.9], 0.26, [6.9, 7.7]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [-0.6, -0.2, 7.4, 4.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.32),
            posts: &[
                [-0.3, 0.1],
                [2.17, 0.1],
                [4.63, 0.1],
                [7.1, 0.1],
                [-0.3, 2.2],
                [-0.3, 4.3],
            ],
            steps: &[([6.2, -0.2], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.35, 13.2, 11.95, 14.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.15, 14.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [3.8, 7.4],
            half: [0.5, 0.4],
            top: 9.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [9.4, 9.8],
            half: [0.5, 0.4],
            top: 10.0,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[6.2, -1.7], [6.2, -6.6]], 1.2)],
        trees: &[
            [-1196.5, 203.5, 6.5, 16.1],
            [-1199.5, 196.5, 5.5, 15.8],
            [-1190.5, 200.0, 3.5, 14.1],
            [-1177.0, 186.2, 2.0, 7.7],
            [-1188.5, 190.0, 2.0, 5.8],
        ],
        lot: &[[-1176.0, 181.8], [-1204.2, 189.3], [-1198.7, 208.5], [-1170.4, 200.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
