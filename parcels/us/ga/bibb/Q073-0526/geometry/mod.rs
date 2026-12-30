//! 796 College Street: a gray-blue wooden house of 1890 at the corner of Appleton Avenue: a gable at its right over a bay of three windows, one window at its left, and a porch with a sunburst gable over its brick steps.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0526"],
    address: "796 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray-blue boards, white trim, gable with two louvres, bay, porch with its gable, door with small panes, brick steps with rails",
            known: Known::Seen,
            from: "Photo of the county assessor without a date",
        },
        Evidence {
            what: "Steps from the sidewalk, bank, low wall, palm, hydrant, lamp post",
            known: Known::Seen,
            from: "Street View of 2019, looked at only",
        },
        Evidence {
            what: "Brown roof, gray low part behind, small shed",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 26 feet, porch of 24 by 7 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-873.5, 1002.7));

pub static HOME: Home = Home {
    at: [-881.62, 991.11, 117.3],
    floor: 37.63,
    coat: Coat {
        wall: C(0x71849a),
        boards: Some(0.14),
        base: C(0x8a4a3c),
        trim: C(0xf3f3ef),
        shutter: C(0x2a302e),
        roof: C(0x4d3d36),
        door: C(0xe9e8e2),
    },
    parts: &[
        Part::new([2.1, 1.0, 9.9, 13.7], 8.0, 0.35, Crown::Hip(11.6)).brackets(),
        Part::new([3.1, 13.7, 10.0, 24.4], 3.1, 0.35, Crown::Deep(4.8)),
        Part::new([6.0, 0.4, 9.9, 7.6], 8.0, 0.45, Crown::Deep(10.0))
            .on(4.3)
            .brackets(),
        Part::new([2.2, -1.35, 4.7, 0.4], 3.5, 0.2, Crown::Deep(4.6)).on(3.4),
    ],
    walls: &[
        (On::Front(1.0), &[hole(Kind::Glazed, &[3.4], 0.48, [0.0, 2.15])]),
        (
            On::Back(13.7),
            &[sash(&[3.4, 6.0, 8.6], 0.46, [4.5, 6.45]).panes([1, 1])],
        ),
        (
            On::Left(2.1),
            &[
                sash(&[2.59, 5.76, 8.94, 12.11], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.59, 5.76, 8.94, 12.11], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(9.9),
            &[
                sash(&[2.59, 5.76, 8.94, 12.11], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[2.59, 5.76, 8.94, 12.11], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(24.4),
            &[
                hole(Kind::Glazed, &[8.28], 0.45, [0.0, 2.1]),
                sash(&[4.83], 0.46, [0.65, 2.55]).panes([1, 1]),
            ],
        ),
        (
            On::Left(3.1),
            &[sash(&[15.48, 19.05, 22.62], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Right(10.0),
            &[sash(&[15.48, 19.05, 22.62], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (
            On::Front(1.0),
            &[
                sash(&[6.6, 7.5, 8.4], 0.42, [0.5, 2.6]).panes([1, 1]),
                sash(&[3.8], 0.48, [4.8, 7.0]).panes([1, 1]),
            ],
        ),
        (
            On::Front(0.4),
            &[
                sash(&[7.1, 7.95, 8.8], 0.38, [4.8, 7.0]).panes([1, 1]),
                hole(Kind::Louvre, &[7.6, 8.3], 0.2, [8.5, 9.0]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [2.1, -1.3, 9.8, 1.0],
            y: [-0.06, 2.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Square(0.1),
            posts: &[
                [2.4, -1.0],
                [4.77, -1.0],
                [7.13, -1.0],
                [9.5, -1.0],
                [2.4, 0.9],
                [9.5, 0.9],
            ],
            rails: &[
                &[[4.97, -1.0], [6.93, -1.0]],
                &[[7.33, -1.0], [9.3, -1.0]],
                &[[2.4, -0.8], [2.4, 0.7]],
                &[[9.5, -0.8], [9.5, 0.7]],
            ],
            steps: &[([3.4, -1.3], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.48, 24.4, 9.08, 25.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.28, 25.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.0, 14.6],
        half: [0.5, 0.4],
        top: 7.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[3.4, -2.8], [3.4, -7.45]], 1.4)],
        shrubs: &[
            ([5.8, -2.0], 0.9, 1.2, Mat::DarkLeaf),
            ([7.2, -2.0], 0.9, 1.2, Mat::DarkLeaf),
            ([8.6, -2.0], 0.9, 1.2, Mat::DarkLeaf),
        ],
        trees: &[[-861.5, 1013.0, 2.0, 5.4], [-885.0, 990.5, 2.0, 3.4]],
        lot: &[[-855.7, 1004.2], [-884.5, 989.2], [-889.8, 999.9], [-861.0, 1014.7]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
