//! 1126 Bond Street: a pale yellow cottage of 1880 high on a planted bank, with a long porch on square columns, a dormer of three windows and a brick stair up to it. A drive runs in beside a red brick wall.
//!
//! Sources are in `notes/bond-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q072-0182"],
    address: "1126 Bond St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, trim, porch, square columns, rail, dark door, wide windows, dormer, brick stair with a handrail, ivy bank, red wall of the drive, crape myrtle, flag",
            known: Known::Seen,
            from: "Photo of the front in the walking tour Lights on Macon, looked at only",
        },
        Evidence {
            what: "Flat white strips in the grey roof, two machines",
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

crate::home_detail!(Vec2::new(-971.1, -86.2));

pub static HOME: Home = Home {
    at: [-966.92, -95.62, 163.4],
    floor: 36.26,
    coat: Coat {
        wall: C(0xefe6bd),
        boards: Some(0.14),
        base: C(0x8a4a3a),
        trim: C(0xf6f4ec),
        shutter: C(0x2a302e),
        roof: C(0x85888a),
        door: C(0x2a2624),
    },
    parts: &[
        Part::new([0.8, 2.6, 13.4, 15.6], 3.7, 0.35, Crown::Wide(6.6)),
        Part::new([5.3, 4.0, 8.9, 8.0], 6.0, 0.25, Crown::Deep(7.4)).on(4.2),
    ],
    walls: &[
        (On::Front(2.6), &[hole(Kind::Glazed, &[7.0], 0.48, [0.0, 2.15])]),
        (
            On::Back(15.6),
            &[
                hole(Kind::Glazed, &[8.68], 0.45, [0.0, 2.1]),
                sash(&[2.38, 5.52, 11.83], 0.46, [0.65, 2.75]).panes([4, 2]),
            ],
        ),
        (
            On::Left(0.8),
            &[
                sash(&[4.22, 7.47, 10.72, 13.97], 0.46, [0.65, 2.75]).panes([4, 2]),
                sash(&[9.1], 0.36, [4.05, 5.15]).panes([4, 2]),
            ],
        ),
        (
            On::Right(13.4),
            &[
                sash(&[4.22, 7.47, 10.72, 13.97], 0.46, [0.65, 2.75]).panes([4, 2]),
                sash(&[9.1], 0.36, [4.05, 5.15]).panes([4, 2]),
            ],
        ),
        (On::Front(2.6), &[sash(&[3.6, 10.4], 0.8, [0.6, 2.3]).panes([4, 2])]),
        (
            On::Front(4.0),
            &[sash(&[6.2, 7.1, 8.0], 0.36, [4.9, 5.8]).panes([2, 2])],
        ),
    ],
    porches: &[
        Porch {
            deck: [0.8, 0.1, 13.4, 2.6],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.6),
            post: Post::Square(0.14),
            posts: &[
                [1.1, 0.4],
                [4.1, 0.4],
                [5.95, 0.4],
                [8.05, 0.4],
                [10.1, 0.4],
                [13.1, 0.4],
                [1.1, 2.5],
                [13.1, 2.5],
            ],
            rails: &[
                &[[1.3, 0.4], [3.9, 0.4]],
                &[[4.3, 0.4], [5.75, 0.4]],
                &[[8.25, 0.4], [9.9, 0.4]],
                &[[10.3, 0.4], [12.9, 0.4]],
                &[[1.1, 0.6], [1.1, 2.3]],
                &[[13.1, 0.6], [13.1, 2.3]],
            ],
            steps: &[([7.0, 0.1], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.88, 15.6, 9.48, 16.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.68, 16.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [2.8, 8.3],
        half: [0.5, 0.4],
        top: 8.0,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        shrubs: &[
            ([1.6, -1.0], 0.6, 0.7, Mat::DarkLeaf),
            ([2.8, -1.0], 0.6, 0.7, Mat::DarkLeaf),
            ([4.0, -1.0], 0.6, 0.7, Mat::DarkLeaf),
            ([5.2, -1.0], 0.6, 0.7, Mat::DarkLeaf),
            ([9.0, -1.0], 0.6, 0.7, Mat::DarkLeaf),
            ([10.2, -1.0], 0.6, 0.7, Mat::DarkLeaf),
        ],
        lot: &[[-966.9, -96.7], [-981.6, -92.4], [-977.8, -79.2], [-963.3, -84.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
