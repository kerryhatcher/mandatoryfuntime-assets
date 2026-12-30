//! 1047 Magnolia Street: a blue-gray wooden house of 1912 with one floor and a low wide gable on struts. Two wide arches open into its porch, and a long flight of concrete steps climbs the planted bank to it.
//!
//! Sources are in `notes/magnolia-street-1015-1134.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0263"],
    address: "1047 Magnolia St",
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
            what: "Blue-gray boards, two arches, gable with struts and two small windows, group of three windows, wide door, concrete steps with iron rails, planting",
            known: Known::Seen,
            from: "Photo of the county assessor of 2022",
        },
        Evidence {
            what: "The same front, walk",
            known: Known::Seen,
            from: "Photo of a walking tour of Historic Macon, looked at only",
        },
        Evidence {
            what: "Pale metal roof, low parts behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front part with a porch, two parts behind it",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Red deck behind the house, whose place is not known: left out",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-738.7, 289.5));

pub static HOME: Home = Home {
    at: [-735.34, 304.07, -31.8],
    floor: 19.80,
    coat: Coat {
        wall: C(0x74838e),
        boards: Some(0.14),
        base: C(0x7f8a92),
        trim: C(0xf2f2ee),
        shutter: C(0x2a302e),
        roof: C(0xb9bcbd),
        door: C(0xe9e8e2),
    },
    parts: &[
        Part::new([0.35, 3.9, 10.4, 8.9], 3.3, 0.35, Crown::Shed(On::Back(0.0), 3.6)),
        Part::new([0.35, 8.9, 10.4, 13.9], 3.7, 0.35, Crown::Wide(5.0)),
        Part::new([0.35, 13.9, 8.4, 26.0], 2.2, 0.35, Crown::Deep(3.6)),
        Part::new([3.9, 1.05, 9.9, 10.0], 3.6, 0.7, Crown::Deep(5.9))
            .on(3.2)
            .brackets(),
    ],
    lumps: &[
        ([0.42, 17.26, 0.66, 17.50], 2.15, 2.65, C(0x646769)),
        ([0.35, 1.05, 0.85, 1.5], -0.05, 3.2, C(0x74838e)),
        ([5.0, 1.05, 5.6, 1.5], -0.05, 3.2, C(0x74838e)),
        ([9.9, 1.05, 10.4, 1.5], -0.05, 3.2, C(0x74838e)),
        ([0.85, 1.15, 5.0, 1.4], -0.05, 0.86, C(0x74838e)),
        ([5.6, 1.15, 6.35, 1.4], -0.05, 0.86, C(0x74838e)),
        ([9.15, 1.15, 9.9, 1.4], -0.05, 0.86, C(0x74838e)),
        ([0.45, 1.5, 0.7, 3.85], -0.05, 0.86, C(0x74838e)),
        ([10.05, 1.5, 10.3, 3.85], -0.05, 0.86, C(0x74838e)),
        ([0.82, 1.12, 5.03, 1.43], 0.86, 0.93, C(0xf1f0ea)),
        ([5.57, 1.12, 6.38, 1.43], 0.86, 0.93, C(0xf1f0ea)),
        ([9.12, 1.12, 9.93, 1.43], 0.86, 0.93, C(0xf1f0ea)),
        ([0.42, 1.47, 0.73, 3.88], 0.86, 0.93, C(0xf1f0ea)),
        ([10.02, 1.47, 10.33, 3.88], 0.86, 0.93, C(0xf1f0ea)),
        ([0.85, 1.1, 1.01, 1.45], 2.12, 3.24, C(0x74838e)),
        ([4.84, 1.1, 5.0, 1.45], 2.12, 3.24, C(0x74838e)),
        ([1.01, 1.1, 1.18, 1.45], 2.37, 3.24, C(0x74838e)),
        ([4.67, 1.1, 4.84, 1.45], 2.37, 3.24, C(0x74838e)),
        ([1.18, 1.1, 1.34, 1.45], 2.52, 3.24, C(0x74838e)),
        ([4.51, 1.1, 4.67, 1.45], 2.52, 3.24, C(0x74838e)),
        ([1.34, 1.1, 1.51, 1.45], 2.62, 3.24, C(0x74838e)),
        ([4.34, 1.1, 4.51, 1.45], 2.62, 3.24, C(0x74838e)),
        ([1.51, 1.1, 1.67, 1.45], 2.68, 3.24, C(0x74838e)),
        ([4.18, 1.1, 4.34, 1.45], 2.68, 3.24, C(0x74838e)),
        ([1.67, 1.1, 1.84, 1.45], 2.73, 3.24, C(0x74838e)),
        ([4.01, 1.1, 4.18, 1.45], 2.73, 3.24, C(0x74838e)),
        ([1.84, 1.1, 2.0, 1.45], 2.75, 3.24, C(0x74838e)),
        ([3.85, 1.1, 4.01, 1.45], 2.75, 3.24, C(0x74838e)),
        ([2.0, 1.1, 3.85, 1.45], 2.75, 3.24, C(0x74838e)),
        ([5.6, 1.1, 5.76, 1.45], 2.12, 3.24, C(0x74838e)),
        ([9.74, 1.1, 9.9, 1.45], 2.12, 3.24, C(0x74838e)),
        ([5.76, 1.1, 5.93, 1.45], 2.37, 3.24, C(0x74838e)),
        ([9.57, 1.1, 9.74, 1.45], 2.37, 3.24, C(0x74838e)),
        ([5.93, 1.1, 6.09, 1.45], 2.52, 3.24, C(0x74838e)),
        ([9.41, 1.1, 9.57, 1.45], 2.52, 3.24, C(0x74838e)),
        ([6.09, 1.1, 6.26, 1.45], 2.62, 3.24, C(0x74838e)),
        ([9.24, 1.1, 9.41, 1.45], 2.62, 3.24, C(0x74838e)),
        ([6.26, 1.1, 6.42, 1.45], 2.68, 3.24, C(0x74838e)),
        ([9.08, 1.1, 9.24, 1.45], 2.68, 3.24, C(0x74838e)),
        ([6.42, 1.1, 6.59, 1.45], 2.73, 3.24, C(0x74838e)),
        ([8.91, 1.1, 9.08, 1.45], 2.73, 3.24, C(0x74838e)),
        ([6.59, 1.1, 6.75, 1.45], 2.75, 3.24, C(0x74838e)),
        ([8.75, 1.1, 8.91, 1.45], 2.75, 3.24, C(0x74838e)),
        ([6.75, 1.1, 8.75, 1.45], 2.75, 3.24, C(0x74838e)),
        ([0.4, 1.5, 0.7, 1.65], 2.13, 3.24, C(0x74838e)),
        ([0.4, 3.7, 0.7, 3.85], 2.13, 3.24, C(0x74838e)),
        ([0.4, 1.65, 0.7, 1.8], 2.36, 3.24, C(0x74838e)),
        ([0.4, 3.55, 0.7, 3.7], 2.36, 3.24, C(0x74838e)),
        ([0.4, 1.8, 0.7, 1.94], 2.49, 3.24, C(0x74838e)),
        ([0.4, 3.41, 0.7, 3.55], 2.49, 3.24, C(0x74838e)),
        ([0.4, 1.94, 0.7, 2.09], 2.58, 3.24, C(0x74838e)),
        ([0.4, 3.26, 0.7, 3.41], 2.58, 3.24, C(0x74838e)),
        ([0.4, 2.09, 0.7, 2.24], 2.64, 3.24, C(0x74838e)),
        ([0.4, 3.11, 0.7, 3.26], 2.64, 3.24, C(0x74838e)),
        ([0.4, 2.24, 0.7, 2.39], 2.68, 3.24, C(0x74838e)),
        ([0.4, 2.96, 0.7, 3.11], 2.68, 3.24, C(0x74838e)),
        ([0.4, 2.39, 0.7, 2.54], 2.7, 3.24, C(0x74838e)),
        ([0.4, 2.82, 0.7, 2.96], 2.7, 3.24, C(0x74838e)),
        ([0.4, 2.54, 0.7, 2.82], 2.7, 3.24, C(0x74838e)),
        ([10.05, 1.5, 10.35, 1.65], 2.13, 3.24, C(0x74838e)),
        ([10.05, 3.7, 10.35, 3.85], 2.13, 3.24, C(0x74838e)),
        ([10.05, 1.65, 10.35, 1.8], 2.36, 3.24, C(0x74838e)),
        ([10.05, 3.55, 10.35, 3.7], 2.36, 3.24, C(0x74838e)),
        ([10.05, 1.8, 10.35, 1.94], 2.49, 3.24, C(0x74838e)),
        ([10.05, 3.41, 10.35, 3.55], 2.49, 3.24, C(0x74838e)),
        ([10.05, 1.94, 10.35, 2.09], 2.58, 3.24, C(0x74838e)),
        ([10.05, 3.26, 10.35, 3.41], 2.58, 3.24, C(0x74838e)),
        ([10.05, 2.09, 10.35, 2.24], 2.64, 3.24, C(0x74838e)),
        ([10.05, 3.11, 10.35, 3.26], 2.64, 3.24, C(0x74838e)),
        ([10.05, 2.24, 10.35, 2.39], 2.68, 3.24, C(0x74838e)),
        ([10.05, 2.96, 10.35, 3.11], 2.68, 3.24, C(0x74838e)),
        ([10.05, 2.39, 10.35, 2.54], 2.7, 3.24, C(0x74838e)),
        ([10.05, 2.82, 10.35, 2.96], 2.7, 3.24, C(0x74838e)),
        ([10.05, 2.54, 10.35, 2.82], 2.7, 3.24, C(0x74838e)),
    ],
    walls: &[
        (On::Left(0.35), &[sash(&[5.15, 7.65], 0.46, [0.65, 2.55]).panes([1, 1])]),
        (
            On::Right(10.4),
            &[sash(&[5.15, 7.65], 0.46, [0.65, 2.55]).panes([1, 1])],
        ),
        (On::Back(13.9), &[sash(&[9.38], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.35),
            &[sash(&[10.15, 12.65], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(10.4),
            &[sash(&[10.15, 12.65], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Back(26.0),
            &[
                hole(Kind::Glazed, &[4.38], 0.45, [0.0, 2.1]),
                sash(&[1.69, 7.06], 0.42, [0.65, 1.85]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.35),
            &[sash(&[15.41, 18.44, 21.46, 24.49], 0.42, [0.65, 1.85]).panes([1, 1])],
        ),
        (
            On::Right(8.4),
            &[sash(&[15.41, 18.44, 21.46, 24.49], 0.42, [0.65, 1.85]).panes([1, 1])],
        ),
        (
            On::Front(3.9),
            &[
                sash(&[2.0, 2.85, 3.7], 0.38, [0.7, 2.3]).panes([2, 1]),
                hole(Kind::Entrance, &[7.75], 0.85, [0.0, 2.3]),
            ],
        ),
        (On::Front(1.05), &[sash(&[6.45, 7.35], 0.36, [4.1, 4.8]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [3.58, 26.0, 5.17, 27.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([4.38, 27.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [0.35, 1.0, 10.4, 3.9],
            y: [-0.06, 3.25],
            beam: 0.1,
            over: 0.5,
            roof: Crown::Shed(On::Back(0.0), 3.55),
            steps: &[([7.75, 1.0], On::Front(0.0), 2.6, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [7.4, 16.4],
        half: [0.5, 0.4],
        top: 4.7,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[7.75, -4.8], [7.75, -9.8]], 1.6)],
        shrubs: &[
            ([1.3, -0.6], 1.1, 1.3, Mat::DarkLeaf),
            ([3.0, -0.9], 1.2, 1.4, Mat::DarkLeaf),
            ([4.6, -1.2], 1.0, 1.2, Mat::DarkLeaf),
            ([10.7, -0.6], 1.0, 1.9, Mat::DarkLeaf),
            ([1.6, -3.2], 1.1, 1.0, Mat::DarkLeaf),
            ([3.6, -3.6], 1.1, 1.0, Mat::DarkLeaf),
        ],
        trees: &[[-746.5, 275.5, 6.7, 10.6], [-744.5, 269.0, 4.5, 10.1]],
        lot: &[[-744.5, 267.8], [-756.2, 274.9], [-736.4, 302.9], [-727.0, 297.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
