//! 660 College Street: a blue clapboard house of 1883 with five flats: a gable at the left, a cross gable at the right, and a white porch on slim columns that turns the corner, with long windows down to its floor.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0298"],
    address: "660 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Blue boards, porch with turned rail and small gable over the steps, door between lamps; brick garage with an open front and a round vent",
            known: Known::Seen,
            from: "Photo of the county assessor of 2019",
        },
        Evidence {
            what: "Porch that widens at the right, long windows, brick steps up the bank with rail, base of rough stucco",
            known: Known::Seen,
            from: "Photos of a listing, looked at only",
        },
        Evidence {
            what: "Roofs, chimneys, concrete yard",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Garage of 21 by 21 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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
    also: &[Vec2::new(-793.6, 687.7)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-807.1, 696.2));

pub static HOME: Home = Home {
    at: [-820.83, 689.86, 73.4],
    floor: 38.50,
    coat: Coat {
        wall: C(0x4b7da3),
        boards: Some(0.14),
        base: C(0xa39d92),
        trim: C(0xf5f5f2),
        shutter: C(0x2a302e),
        roof: C(0x6b6e73),
        door: C(0xf0efe9),
    },
    parts: &[
        Part::new([3.4, 3.3, 11.2, 14.8], 8.1, 0.35, Crown::Deep(10.9)),
        Part::new([11.2, 6.0, 16.7, 11.4], 8.0, 0.35, Crown::Wide(10.9)),
        Part::new([11.2, 11.4, 16.4, 16.4], 7.9, 0.35, Crown::Deep(9.7)),
        Part::new([4.2, 14.8, 11.6, 21.4], 7.9, 0.35, Crown::Deep(9.7)),
        Part::new([2.2, 14.8, 4.2, 21.4], 4.2, 0.12, Crown::Flat(0.0)),
        Part::new([7.7, 0.25, 10.1, 3.3], 4.1, 0.25, Crown::Deep(5.0)).on(4.0),
        Part::new([2.6, 22.9, 8.9, 31.0], 0.3, 0.1, Crown::Wide(2.0)).ink(C(0x9a5442)),
    ],
    walls: &[
        (
            On::Front(3.3),
            &[
                hole(Kind::Glazed, &[8.9], 0.48, [0.0, 2.15]),
                sash(&[7.3], 0.36, [8.45, 9.55]).panes([2, 2]),
            ],
        ),
        (On::Back(14.8), &[sash(&[7.3], 0.36, [8.45, 9.55]).panes([2, 2])]),
        (
            On::Left(3.4),
            &[
                sash(&[4.74, 7.61, 10.49, 13.36], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[4.74, 7.61, 10.49, 13.36], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (On::Right(11.2), &[sash(&[4.6], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (On::Left(11.2), &[sash(&[8.7], 0.36, [8.35, 9.45]).panes([2, 2])]),
        (
            On::Right(16.7),
            &[
                sash(&[7.35, 10.05], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[7.35, 10.05], 0.46, [4.5, 6.45]).panes([2, 2]),
                sash(&[8.7], 0.36, [8.35, 9.45]).panes([2, 2]),
            ],
        ),
        (
            On::Back(16.4),
            &[
                sash(&[12.8, 15.2], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[12.8, 15.2], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Right(16.4),
            &[
                sash(&[12.65, 15.15], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[12.65, 15.15], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (
            On::Back(21.4),
            &[
                hole(Kind::Glazed, &[9.75], 0.45, [0.0, 2.1]),
                sash(&[6.05], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[6.05, 9.75], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (On::Left(4.2), &[sash(&[16.45, 19.75], 0.46, [4.5, 6.45]).panes([2, 2])]),
        (
            On::Right(11.6),
            &[
                sash(&[17.65, 20.15], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[17.65, 20.15], 0.46, [4.5, 6.45]).panes([2, 2]),
            ],
        ),
        (On::Back(21.4), &[sash(&[3.2], 0.46, [0.65, 2.75]).panes([2, 2])]),
        (
            On::Left(2.2),
            &[sash(&[16.45, 19.75], 0.46, [0.65, 2.75]).panes([2, 2])],
        ),
        (
            On::Front(3.3),
            &[
                sash(&[4.7, 6.6], 0.48, [0.05, 2.8]).panes([2, 3]),
                sash(&[4.9, 7.2, 9.6], 0.46, [4.7, 6.7]).panes([2, 2]),
            ],
        ),
        (
            On::Front(6.0),
            &[
                sash(&[12.6, 15.1], 0.48, [0.05, 2.8]).panes([2, 3]),
                sash(&[12.8, 15.0], 0.46, [4.7, 6.7]).panes([2, 2]),
            ],
        ),
        (On::Right(8.9), &[hole(Kind::Open, &[27.0], 2.9, [-2.8, 0.0])]),
    ],
    porches: &[
        Porch {
            deck: [3.4, 0.3, 16.7, 3.3],
            y: [-0.06, 3.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[
                [3.7, 0.6],
                [6.24, 0.6],
                [7.85, 0.6],
                [9.95, 0.6],
                [11.32, 0.6],
                [13.86, 0.6],
                [16.4, 0.6],
                [3.7, 3.2],
                [16.4, 3.2],
            ],
            rails: &[
                &[[3.9, 0.6], [6.04, 0.6]],
                &[[6.44, 0.6], [7.65, 0.6]],
                &[[10.15, 0.6], [11.12, 0.6]],
                &[[11.52, 0.6], [13.66, 0.6]],
                &[[14.06, 0.6], [16.2, 0.6]],
                &[[3.7, 0.8], [3.7, 3.0]],
                &[[16.4, 0.8], [16.4, 3.0]],
            ],
            steps: &[([8.9, 0.3], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.2, 3.3, 16.7, 6.0],
            y: [-0.06, 3.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.14),
            posts: &[[16.4, 3.6], [16.4, 5.9]],
            rails: &[&[[16.4, 3.8], [16.4, 5.7]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.95, 21.4, 10.55, 22.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.75, 22.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.6, 12.0],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [15.4, 15.4],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[8.9, -1.2], [8.9, -5.46]], 1.7)],
        shrubs: &[
            ([4.0, -0.5], 0.65, 1.0, Mat::DarkLeaf),
            ([5.3, -0.5], 0.65, 1.0, Mat::DarkLeaf),
            ([6.6, -0.5], 0.65, 1.0, Mat::DarkLeaf),
            ([11.4, -0.5], 0.65, 1.0, Mat::DarkLeaf),
            ([12.7, -0.5], 0.65, 1.0, Mat::DarkLeaf),
            ([14.0, -0.5], 0.65, 1.0, Mat::DarkLeaf),
            ([15.3, -0.5], 0.65, 1.0, Mat::DarkLeaf),
        ],
        trees: &[
            [-823.0, 693.0, 5.5, 12.5],
            [-813.0, 709.5, 3.0, 7.9],
            [-796.5, 692.5, 1.5, 6.0],
        ],
        lot: &[[-790.9, 681.4], [-825.8, 690.8], [-820.1, 711.8], [-784.8, 703.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
