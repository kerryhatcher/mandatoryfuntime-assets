//! 1066 Magnolia Street: a brick house with two shuttered entrances and a formal garden of clipped hedges behind it.
//!
//! Sources are in `notes/magnolia-street-1055-1088.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0306"],
    address: "1066 Magnolia St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, two chimneys and shuttered entrances, deck and hedge",
            known: Known::Seen,
            from: "Photo of the county assessor of 2014",
        },
        Evidence {
            what: "Arched window, double doors at ground level, curving walk and ivy beds",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Round terrace, garden center ornament, square beds, side hedges and rooftop equipment",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Terrace radius, ornament type, hedge lengths and bed widths",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Unseen openings, exact spacing of posts, sizes of planting and roof fittings",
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

crate::home_detail!(Vec2::new(-736.9, 345.9));

pub static HOME: Home = Home {
    at: [-735.36, 334.24, 149.2],
    floor: 18.65,
    coat: Coat {
        wall: C(0x984d39),
        boards: None,
        base: C(0x803d31),
        trim: C(0x4c3933),
        shutter: C(0x2a302e),
        roof: C(0x393735),
        door: C(0x282323),
    },
    parts: &[
        Part::new([0.0, 1.9, 15.2, 9.6], 3.85, 0.35, Crown::Wide(6.85)),
        Part::new([1.0, 9.6, 13.9, 15.6], 4.4, 0.12, Crown::Flat(0.0)),
    ],
    units: &[([9.1, 9.65], 4.4)],
    walls: &[
        (On::Back(9.6), &[sash(&[14.5], 0.46, [0.65, 2.75])]),
        (
            On::Left(0.0),
            &[sash(&[3.83, 7.67], 0.46, [0.65, 2.75]), sash(&[5.75], 0.36, [4.2, 5.3])],
        ),
        (
            On::Right(15.2),
            &[sash(&[3.83, 7.67], 0.46, [0.65, 2.75]), sash(&[5.75], 0.36, [4.2, 5.3])],
        ),
        (
            On::Back(15.6),
            &[
                hole(Kind::Glazed, &[9.06], 0.45, [1.7, 3.8]),
                sash(&[2.61, 5.84, 12.29], 0.46, [2.05, 3.65]),
            ],
        ),
        (On::Left(1.0), &[sash(&[11.1, 14.1], 0.46, [0.65, 2.75])]),
        (On::Right(13.9), &[sash(&[11.1, 14.1], 0.46, [0.65, 2.75])]),
        (
            On::Front(1.9),
            &[
                hole(Kind::Glazed, &[5.2, 11.6], 0.86, [0.0, 2.5]).shutters(),
                hole(Kind::Arched(3), &[1.9], 0.45, [0.6, 2.5]),
            ],
        ),
    ],
    porches: &[Porch {
        deck: [6.62, 15.6, 11.5, 18.65],
        y: [1.64, 4.1],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([9.06, 18.65], On::Back(0.0), 1.4, Mat::Concrete)],
        floor: Mat::OakFloor,
        ..Porch::EMPTY
    }],
    stacks: &[
        Stack {
            at: [0.6, 6.5],
            half: [0.5, 0.4],
            top: 7.5,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.6, 6.5],
            half: [0.5, 0.4],
            top: 7.45,
            ink: C(0x8a4a38),
        },
    ],
    urns: &[([10.41, 26.0], 1.4, 1.1)],
    yard: Yard {
        beds: &[
            &[[0.9, 35.9], [3.6, 35.9], [3.6, 38.6], [0.9, 38.6]],
            &[[0.9, 39.7], [3.6, 39.7], [3.6, 42.4], [0.9, 42.4]],
            &[[4.7, 35.9], [7.4, 35.9], [7.4, 38.6], [4.7, 38.6]],
            &[[4.7, 39.7], [7.4, 39.7], [7.4, 42.4], [4.7, 42.4]],
            &[[0.7, -3.0], [4.1, -3.0], [4.1, 1.4], [0.7, 1.4]],
            &[[7.0, -2.1], [10.0, -2.1], [10.0, 1.4], [7.0, 1.4]],
        ],
        paved: &[
            (
                Mat::RedPaver,
                &[
                    [14.01, 26.0],
                    [13.83, 27.11],
                    [13.32, 28.12],
                    [12.53, 28.91],
                    [11.52, 29.42],
                    [10.41, 29.6],
                    [9.3, 29.42],
                    [8.29, 28.91],
                    [7.5, 28.12],
                    [6.99, 27.11],
                    [6.81, 26.0],
                    [6.99, 24.89],
                    [7.5, 23.88],
                    [8.29, 23.09],
                    [9.3, 22.58],
                    [10.41, 22.4],
                    [11.52, 22.58],
                    [12.53, 23.09],
                    [13.32, 23.88],
                    [13.83, 24.89],
                ],
            ),
            (Mat::RedPaver, &[[12.5, 35.5], [16.3, 35.5], [16.3, 42.0], [12.5, 42.0]]),
            (Mat::Concrete, &[[15.6, -8.4], [17.7, -8.4], [17.7, 19.0], [15.6, 19.0]]),
        ],
        paths: &[
            (
                Mat::Concrete,
                &[[5.2, 1.9], [5.2, -1.0], [6.3, -3.6], [6.3, -7.0]],
                1.35,
            ),
            (
                Mat::Concrete,
                &[[6.3, -3.6], [10.5, -3.6], [11.6, -1.6], [11.6, 1.9]],
                1.35,
            ),
        ],
        hedges: &[
            (&[[-4.7, 20.0], [-4.7, 49.0]], 0.8, 1.5),
            (&[[16.2, 21.0], [16.2, 32.0]], 0.8, 1.5),
        ],
        trees: &[
            [-722.5, 348.5, 6.5, 15.9],
            [-708.5, 381.5, 6.5, 12.4],
            [-711.5, 386.0, 5.0, 11.3],
            [-705.0, 378.0, 4.5, 10.7],
            [-729.0, 336.0, 2.5, 8.4],
            [-732.0, 354.0, 3.5, 6.8],
            [-719.5, 361.5, 4.0, 3.1],
        ],
        lot: &[[-729.2, 332.9], [-749.1, 345.0], [-720.2, 392.5], [-697.8, 384.3]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
