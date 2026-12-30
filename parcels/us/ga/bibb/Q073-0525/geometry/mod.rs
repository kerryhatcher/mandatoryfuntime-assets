//! 784 College Street: a narrow wooden house of 1890 on a brick base, deep red with cream trim: a gable at its left over a bay with many windows, a tall window at its right, and a porch with a little gable over the steps.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0525"],
    address: "784 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Red boards, cream trim, bay, louvred gable, porch with its gable and sunburst, brick steps, dark door, window pair",
            known: Known::Seen,
            from: "Photo of the county assessor of 2020",
        },
        Evidence {
            what: "Brick piers of the drive at the left, steps from the sidewalk, bank",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Hipped roof, long low part behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 23 feet, porch of 7 feet, part of 10 by 14 feet at the right behind",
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

crate::home_detail!(Vec2::new(-872.7, 987.6));

pub static HOME: Home = Home {
    at: [-877.33, 980.05, 117.3],
    floor: 38.29,
    coat: Coat {
        wall: C(0xa04f55),
        boards: Some(0.14),
        base: C(0x8e4a3c),
        trim: C(0xe3cf95),
        shutter: C(0x2a302e),
        roof: C(0x6f7278),
        door: C(0x24282b),
    },
    parts: &[
        Part::new([0.1, 2.4, 8.6, 15.0], 7.5, 0.35, Crown::Hip(11.1)).brackets(),
        Part::new([1.1, 15.0, 8.0, 25.6], 2.6, 0.35, Crown::Deep(4.1)),
        Part::new([1.0, 1.9, 5.0, 8.4], 7.5, 0.4, Crown::Deep(9.7))
            .on(4.3)
            .brackets(),
        Part::new([5.7, -0.15, 8.2, 1.6], 3.5, 0.2, Crown::Deep(4.6)).on(3.4),
        Part::new([5.7, 8.0, 8.5, 9.6], 8.4, 0.15, Crown::Deep(9.2)).on(7.4),
    ],
    walls: &[
        (On::Front(2.4), &[hole(Kind::Glazed, &[7.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(15.0),
            &[sash(&[1.52, 4.35, 7.18], 0.46, [4.5, 6.45]).panes([1, 1])],
        ),
        (
            On::Left(0.1),
            &[
                sash(&[3.97, 7.12, 10.28, 13.43], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.97, 7.12, 10.28, 13.43], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(8.6),
            &[
                sash(&[3.97, 7.12, 10.28, 13.43], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.97, 7.12, 10.28, 13.43], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(25.6),
            &[
                hole(Kind::Glazed, &[6.28], 0.45, [0.0, 2.1]),
                sash(&[2.83], 0.42, [0.65, 2.25]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.1),
            &[sash(&[16.77, 20.3, 23.83], 0.42, [0.65, 2.25]).panes([1, 1])],
        ),
        (
            On::Right(8.0),
            &[sash(&[16.77, 20.3, 23.83], 0.42, [0.65, 2.25]).panes([1, 1])],
        ),
        (
            On::Front(2.4),
            &[
                sash(&[2.2, 3.3], 0.5, [0.4, 2.7]).panes([1, 2]),
                sash(&[7.0], 0.5, [4.7, 7.0]).panes([1, 2]),
            ],
        ),
        (
            On::Front(1.9),
            &[
                sash(&[2.4, 3.6], 0.42, [4.8, 7.0]).panes([1, 1]),
                hole(Kind::Louvre, &[3.0], 0.55, [8.2, 8.6]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.0, -0.1, 8.7, 2.4],
            y: [-0.06, 2.75],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 4.0),
            post: Post::Square(0.09),
            posts: &[[0.3, 0.2], [3.0, 0.2], [5.7, 0.2], [8.4, 0.2], [0.3, 2.3], [8.4, 2.3]],
            steps: &[([6.9, -0.1], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [5.48, 25.6, 7.08, 26.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.28, 26.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.8, 8.6],
        half: [0.5, 0.4],
        top: 12.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::RedPaver, &[[6.9, -1.6], [6.9, -5.5]], 1.4)],
        shrubs: &[
            ([1.0, -0.9], 0.9, 1.0, Mat::DarkLeaf),
            ([2.6, -0.9], 0.9, 1.0, Mat::DarkLeaf),
            ([4.2, -0.9], 0.9, 1.0, Mat::DarkLeaf),
        ],
        lot: &[[-850.1, 993.0], [-879.1, 978.3], [-884.5, 989.2], [-855.7, 1004.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
