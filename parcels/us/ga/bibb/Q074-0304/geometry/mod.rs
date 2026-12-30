//! 1042 Magnolia Street: a low pale green wooden cottage of 1880 with white trim: at its right a gable over a white bay window, at its left a porch on white posts with dark shutters, and brick steps and a brick walk between.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0304"],
    address: "1042 Magnolia St",
    evidence: &[
        Evidence {
            what: "Roof vent positions within a metre",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Vent sizes and finish",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pale green boards, gable with a carved diamond, white bay window, porch on square posts with a rail, dark door and shutters, brick base, steps and walk, white chimneys",
            known: Known::Seen,
            from: "Photo of the county assessor of 2015",
        },
        Evidence {
            what: "Clipped plants along the front, picket fence at the right",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Dark roof, white flat roof behind, chimneys, drive at the left",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Bay, porch, added room and garage behind",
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

crate::home_detail!(Vec2::new(-702.7, 336.6));

pub static HOME: Home = Home {
    at: [-703.51, 323.42, 147.3],
    floor: 19.45,
    coat: Coat {
        wall: C(0xa5b2ac),
        boards: Some(0.14),
        base: C(0x7d4138),
        trim: C(0xf5f5f1),
        shutter: C(0x27302f),
        roof: C(0x5c5f62),
        door: C(0x20282a),
    },
    parts: &[
        Part::new([0.5, 4.2, 7.3, 9.8], 2.95, 0.35, Crown::Wide(4.2)),
        Part::new([7.3, 1.0, 12.3, 13.8], 3.05, 0.35, Crown::Deep(4.25)),
        Part::new([0.5, 9.8, 7.3, 17.2], 2.75, 0.12, Crown::Flat(0.0)),
        Part::new([7.3, 13.8, 11.0, 17.2], 2.75, 0.12, Crown::Flat(0.0)),
        Part::new(
            [5.6, 17.2, 12.0, 22.9],
            2.4,
            0.35,
            Crown::Deck([8.75, 17.2, 8.85, 22.9], 2.9),
        ),
        Part::new([8.6, 0.25, 11.0, 1.0], 2.55, 0.25, Crown::Shed(On::Back(0.0), 2.95)).ink(C(0xf5f5f1)),
    ],
    walls: &[
        (On::Front(4.2), &[hole(Kind::Glazed, &[5.85], 0.48, [0.0, 2.15])]),
        (On::Left(0.5), &[sash(&[5.6, 8.4], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Back(13.8), &[sash(&[11.6], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (On::Left(7.3), &[sash(&[2.5], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Right(12.3),
            &[sash(&[2.6, 5.8, 9.0, 12.2], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (On::Back(17.2), &[sash(&[1.75, 4.25], 0.46, [0.65, 2.4]).panes([1, 1])]),
        (On::Left(0.5), &[sash(&[11.65, 15.35], 0.46, [0.65, 2.4]).panes([1, 1])]),
        (On::Right(11.0), &[sash(&[15.5], 0.46, [0.65, 2.4]).panes([1, 1])]),
        (
            On::Back(22.9),
            &[
                hole(Kind::Glazed, &[10.4], 0.45, [0.0, 2.1]),
                sash(&[7.2], 0.42, [0.65, 2.05]).panes([1, 1]),
            ],
        ),
        (
            On::Right(12.0),
            &[sash(&[18.62, 21.47], 0.42, [0.65, 2.05]).panes([1, 1])],
        ),
        (
            On::Front(4.2),
            &[sash(&[2.1, 4.2], 0.48, [0.1, 2.5]).panes([1, 1]).shutters()],
        ),
        (
            On::Front(0.25),
            &[sash(&[9.35, 10.25], 0.38, [0.75, 2.2]).panes([1, 1])],
        ),
        (On::Front(1.0), &[hole(Kind::Louvre, &[9.8], 0.22, [3.35, 3.6])]),
        (On::Left(5.6), &[hole(Kind::Garage, &[20.2], 1.3, [-0.35, 1.9])]),
    ],
    porches: &[
        Porch {
            deck: [0.5, 1.6, 7.3, 4.2],
            y: [-0.06, 2.55],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Shed(On::Back(0.0), 3.15),
            post: Post::Square(0.12),
            posts: &[[0.8, 1.9], [2.87, 1.9], [4.8, 1.9], [6.9, 1.9], [0.8, 4.1]],
            rails: &[
                &[[1.0, 1.9], [2.67, 1.9]],
                &[[3.07, 1.9], [4.6, 1.9]],
                &[[0.8, 2.1], [0.8, 3.9]],
            ],
            steps: &[([5.85, 1.6], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.6, 22.9, 11.2, 24.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.4, 24.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.3, 7.6],
            half: [0.5, 0.4],
            top: 5.7,
            ink: C(0xe4e2dc),
        },
        Stack {
            at: [9.5, 8.4],
            half: [0.5, 0.4],
            top: 5.5,
            ink: C(0xe4e2dc),
        },
    ],
    lumps: &[
        ([9.48, 4.86, 9.72, 5.10], 3.0, 4.6, C(0x646769)),
        ([4.01, 5.40, 4.25, 5.64], 2.9, 3.9, C(0x646769)),
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Concrete,
                &[[-3.4, -12.0], [-0.9, -12.0], [-0.9, 16.0], [-3.4, 16.0]],
            ),
            (Mat::Concrete, &[[-3.4, 17.6], [5.2, 17.6], [5.2, 25.0], [-3.4, 25.0]]),
        ],
        paths: &[(Mat::RedPaver, &[[5.85, 0.1], [5.85, -12.3]], 1.8)],
        shrubs: &[
            ([1.2, 1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([2.6, 1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([4.0, 1.0], 0.7, 0.9, Mat::DarkLeaf),
            ([8.0, -0.3], 0.6, 0.8, Mat::DarkLeaf),
            ([9.2, -0.6], 0.6, 0.7, Mat::DarkLeaf),
            ([10.5, -0.6], 0.6, 0.7, Mat::DarkLeaf),
            ([11.8, -0.2], 0.7, 0.9, Mat::DarkLeaf),
        ],
        trees: &[
            [-689.5, 354.0, 7.0, 19.9],
            [-683.5, 350.5, 7.0, 19.7],
            [-699.5, 350.0, 3.0, 11.6],
        ],
        lot: &[[-693.0, 365.6], [-676.8, 358.1], [-701.6, 315.6], [-717.6, 325.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
