//! 676 College Street: the Tennille-Carnes-Morgan House, about 1883: sage green with maroon windows and gold lines, with a bracketed gable, a small diamond window and a porch that swells out in a round corner. It stands over a brick wall.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0299"],
    address: "676 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, gable with a diamond window, brackets, porch with its round part, turned rail, double door, steps, chimneys with caps; small green house and shed in the yard",
            known: Known::Seen,
            from: "Photo of the county assessor of 2019",
        },
        Evidence {
            what: "Colors, palm, brick walk with a low curb, wall and stairs at the sidewalk",
            known: Known::Seen,
            from: "Photos of a listing of 2026, looked at only",
        },
        Evidence {
            what: "Roofs, gravel court",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Shed of 11 by 11 feet",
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
    also: &[Vec2::new(-788.2, 720.8)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-803.4, 722.3));

pub static HOME: Home = Home {
    at: [-815.45, 716.60, 75.0],
    floor: 37.37,
    coat: Coat {
        wall: C(0x93a580),
        boards: Some(0.14),
        base: C(0x64805a),
        trim: C(0xe5d9ac),
        shutter: C(0x2a302e),
        roof: C(0x5b5d60),
        door: C(0x6a2f34),
    },
    parts: &[
        Part::new([1.3, 5.0, 10.4, 16.0], 8.0, 0.35, Crown::Deep(11.0)).brackets(),
        Part::new([10.4, 7.8, 14.7, 14.8], 8.0, 0.35, Crown::Wide(10.6)).brackets(),
        Part::new([2.4, 16.0, 6.0, 17.4], 8.0, 0.12, Crown::Flat(0.0)),
        Part::new([10.4, 14.8, 14.2, 17.0], 4.9, 0.35, Crown::Shed(On::Front(0.0), 6.2)),
        Part::new([8.85, 20.7, 13.5, 29.9], 0.0, 0.3, Crown::Deep(1.5)).ink(C(0xb5cf95)),
        Part::new([-5.2, 27.7, -0.7, 31.6], -0.1, 0.04, Crown::Shed(On::Back(0.0), 0.4)).ink(C(0xb5cf95)),
    ],
    turrets: &[
        Turret {
            middle: [4.6, 4.9],
            r: 3.9,
            sides: 28,
            from: Some(3.75),
            eaves: 4.22,
            peak: 4.2,
            windows: &[],
        },
        Turret {
            middle: [4.6, 4.9],
            r: 3.7,
            sides: 28,
            from: None,
            eaves: -0.08,
            peak: -0.08,
            windows: &[],
        },
    ],
    walls: &[
        (
            On::Front(5.0),
            &[
                hole(Kind::Glazed, &[8.4], 0.48, [0.0, 2.15]),
                sash(&[5.85], 0.36, [8.35, 9.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(16.0),
            &[
                sash(&[8.15], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[8.15], 0.46, [4.5, 6.45]).panes([1, 1]),
                sash(&[5.85], 0.36, [8.35, 9.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.3),
            &[
                sash(&[6.38, 9.12, 11.88, 14.62], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.38, 9.12, 11.88, 14.62], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Right(10.4), &[sash(&[6.3], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(7.8), &[sash(&[12.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(10.4), &[sash(&[11.3], 0.36, [8.35, 9.43]).panes([1, 1])]),
        (
            On::Right(14.7),
            &[
                sash(&[9.55, 13.05], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[9.55, 13.05], 0.46, [4.5, 6.45]).panes([1, 1]),
                sash(&[11.3], 0.36, [8.35, 9.43]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.4),
            &[
                hole(Kind::Glazed, &[4.2], 0.45, [0.0, 2.1]),
                sash(&[4.2], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.4),
            &[
                sash(&[16.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[16.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(6.0),
            &[
                sash(&[16.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[16.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(17.0),
            &[
                sash(&[12.3], 0.42, [0.65, 2.05]).panes([1, 1]),
                sash(&[12.3], 0.42, [3.2, 4.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(14.2),
            &[
                sash(&[15.9], 0.42, [0.65, 2.05]).panes([1, 1]),
                sash(&[15.9], 0.42, [3.2, 4.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(5.0),
            &[
                sash(&[2.8, 5.6], 0.46, [0.3, 2.8]).panes([1, 1]),
                sash(&[2.9, 5.2, 8.6], 0.46, [4.9, 7.0]).panes([1, 1]),
            ],
        ),
        (
            On::Front(7.8),
            &[
                sash(&[11.6, 13.6], 0.44, [0.3, 2.8]).panes([1, 1]),
                sash(&[11.6, 13.6], 0.42, [4.9, 7.0]).panes([1, 1]),
            ],
        ),
        (
            On::Left(8.85),
            &[
                hole(Kind::Door, &[22.2], 0.45, [-2.9, -0.8]),
                sash(&[24.2, 28.4], 0.42, [-2.2, -0.5]).panes([3, 4]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [6.2, 1.9, 14.9, 5.0],
            y: [-0.06, 3.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.16),
            posts: &[
                [6.5, 2.2],
                [7.35, 2.2],
                [9.45, 2.2],
                [11.9, 2.2],
                [14.6, 2.2],
                [6.5, 4.9],
                [14.6, 4.9],
            ],
            rails: &[
                &[[6.7, 2.2], [7.15, 2.2]],
                &[[9.65, 2.2], [11.7, 2.2]],
                &[[12.1, 2.2], [14.4, 2.2]],
                &[[6.5, 2.4], [6.5, 4.7]],
                &[[14.6, 2.4], [14.6, 4.7]],
            ],
            steps: &[([8.4, 1.9], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.4, 5.0, 14.9, 7.8],
            y: [-0.06, 3.85],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.16),
            posts: &[[14.6, 5.3], [14.6, 7.7]],
            rails: &[&[[14.6, 5.5], [14.6, 7.5]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [3.4, 17.4, 5.0, 18.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.2, 18.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.5, 2.9, 6.2, 5.0],
            y: [-0.06, 3.85],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Corinthian(0.16),
            posts: &[[1.0, 4.6], [1.7, 2.7], [3.4, 1.45], [5.6, 1.45]],
            rails: &[
                &[[1.05, 4.4], [1.65, 2.9]],
                &[[1.85, 2.55], [3.25, 1.55]],
                &[[3.6, 1.4], [5.4, 1.4]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.6, 1.5, 6.2, 2.9],
            y: [-0.06, 3.85],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.6, 9.4],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.6, 11.4],
            half: [0.5, 0.4],
            top: 12.9,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[
            (Mat::Concrete, &[[8.4, 0.4], [8.4, -3.14]], 2.2),
            (Mat::RedPaver, &[[8.4, -0.6], [8.4, -5.0]], 1.8),
        ],
        shrubs: &[
            ([10.2, 0.6], 0.8, 1.6, Mat::DarkLeaf),
            ([11.8, 0.8], 0.9, 1.3, Mat::DarkLeaf),
            ([13.4, 0.8], 0.9, 1.3, Mat::DarkLeaf),
            ([15.6, 2.0], 0.8, 1.2, Mat::DarkLeaf),
        ],
        trees: &[[-792.0, 705.5, 2.5, 7.0]],
        lot: &[[-784.8, 703.6], [-820.1, 711.8], [-814.2, 733.4], [-779.6, 724.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
