//! 1052 Magnolia Street: a dark green wooden house of 1891 with a temple gable that holds a carved diamond, three windows with shutters, and a porch on thin posts with sawn brackets above steps with rails.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0305"],
    address: "1052 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Dark green boards, pale trim, gable with a diamond, shutters, porch with sawn brackets and rail, steps with rails at the left, brick walk, picket gate, drive",
            known: Known::Seen,
            from: "Photo of the county assessor of 2014",
        },
        Evidence {
            what: "The same front, clipped shrubs",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Dark roof with vents, low parts behind and at the left, round bed in the back garden",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch across the front, narrow wing behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Openings on sides hidden from view",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "No room layout established from the available records",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-716.7, 343.4));

pub static HOME: Home = Home {
    at: [-718.06, 330.44, 146.5],
    floor: 19.80,
    coat: Coat {
        wall: C(0x31604a),
        boards: Some(0.14),
        base: C(0x4c5b50),
        trim: C(0xc6cfc0),
        shutter: C(0x1f3a34),
        roof: C(0x5a5d60),
        door: C(0x26302c),
    },
    parts: &[
        Part::new([1.5, 3.6, 10.7, 15.1], 6.95, 0.35, Crown::Deep(8.8)).brackets(),
        Part::new([5.5, 15.1, 10.8, 22.4], 3.2, 0.35, Crown::Shed(On::Right(0.0), 4.6)),
        Part::new([8.4, 22.4, 10.8, 24.7], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([0.1, 8.6, 1.5, 15.1], 2.9, 0.35, Crown::Shed(On::Right(0.0), 3.5)),
    ],
    walls: &[
        (On::Front(3.6), &[hole(Kind::Glazed, &[2.9], 0.48, [0.0, 2.15])]),
        (
            On::Back(15.1),
            &[
                sash(&[3.4], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[3.4], 0.46, [4.23, 6.18]).panes([2, 2]),
            ],
        ),
        (
            On::Left(1.5),
            &[
                sash(&[4.8, 7.2], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[5.04, 7.91, 10.79, 13.66], 0.46, [4.23, 6.18]).panes([2, 2]),
            ],
        ),
        (
            On::Right(10.7),
            &[
                sash(&[5.04, 7.91, 10.79, 13.66], 0.46, [0.65, 2.75]).panes([2, 2]),
                sash(&[5.04, 7.91, 10.79, 13.66], 0.46, [4.23, 6.18]).panes([2, 2]),
            ],
        ),
        (On::Back(22.4), &[sash(&[6.9], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Left(5.5),
            &[sash(&[16.93, 20.57], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (
            On::Right(10.8),
            &[sash(&[16.93, 20.57], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (On::Back(24.7), &[hole(Kind::Glazed, &[9.6], 0.45, [0.0, 2.1])]),
        (On::Left(8.4), &[sash(&[23.55], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (On::Right(10.8), &[sash(&[23.55], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Front(8.6),
            &[sash(&[0.8], 0.37, [0.65, 2.55]).panes([2, 2]).shutters()],
        ),
        (On::Back(15.1), &[sash(&[0.8], 0.46, [0.65, 2.55]).panes([2, 2])]),
        (
            On::Left(0.1),
            &[sash(&[10.22, 13.47], 0.46, [0.65, 2.55]).panes([2, 2])],
        ),
        (
            On::Front(3.6),
            &[
                sash(&[5.7, 8.6], 0.5, [0.05, 2.7]).panes([2, 3]),
                sash(&[3.3, 6.1, 8.9], 0.48, [4.4, 6.3]).panes([3, 2]).shutters(),
                hole(Kind::Louvre, &[6.1], 0.24, [7.6, 8.05]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [1.5, 0.8, 10.7, 3.6],
            y: [-0.06, 3.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.1),
            posts: &[
                [1.8, 1.1],
                [4.67, 1.1],
                [7.53, 1.1],
                [10.4, 1.1],
                [1.8, 3.5],
                [10.4, 3.5],
            ],
            rails: &[
                &[[4.87, 1.1], [7.33, 1.1]],
                &[[7.73, 1.1], [10.2, 1.1]],
                &[[1.8, 1.3], [1.8, 3.3]],
                &[[10.4, 1.3], [10.4, 3.3]],
            ],
            steps: &[([3.0, 0.8], On::Front(0.0), 1.8, Mat::PaintGrey)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.8, 24.7, 10.4, 25.8],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.6, 25.8], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [6.9, 9.4],
        half: [0.5, 0.4],
        top: 9.9,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[(Mat::Concrete, &[[-2.4, -10.0], [-0.1, -10.0], [-0.1, 3.0], [-2.4, 3.0]])],
        paths: &[(Mat::RedPaver, &[[3.0, -1.0], [3.0, -9.0]], 1.4)],
        shrubs: &[
            ([5.4, 0.1], 0.6, 0.8, Mat::DarkLeaf),
            ([6.8, 0.1], 0.6, 0.8, Mat::DarkLeaf),
            ([8.2, 0.1], 0.6, 0.8, Mat::DarkLeaf),
            ([9.6, 0.1], 0.6, 0.8, Mat::DarkLeaf),
            ([0.6, 1.9], 1.0, 1.4, Mat::DarkLeaf),
        ],
        coolers: &[[3.8, 19.1]],
        trees: &[[-699.0, 365.5, 7.0, 19.6]],
        lot: &[[-705.7, 371.4], [-693.0, 365.6], [-717.6, 325.6], [-729.2, 332.9]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
