//! 525 Pio Nono Avenue: Fire Station No. 6: red brick, one storey, with a gable over one great door in the middle and a lower wing at each side.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O074-0023"],
    address: "525 Pio Nono Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, gable with white eaves, arched engine door with a red surround, white glazed door, red side door, wide windows, name, brick chimney, apron with yellow lines, flagpole, tall lattice mast, lawn",
            known: Known::Seen,
            from: "Street picture of August 2026, looked at only",
        },
        Evidence {
            what: "Brown roof, flat roof behind with machines, apron, paving",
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

crate::home_detail!(Vec2::new(-2869.0, 1527.5));

pub static HOME: Home = Home {
    at: [-2852.84, 1526.23, -124.1],
    floor: 47.62,
    coat: Coat {
        wall: C(0x9c4a36),
        boards: None,
        base: C(0x86402f),
        trim: C(0xf4f3ef),
        shutter: C(0x2a302e),
        roof: C(0x7c6250),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.0, 2.6, 15.2, 23.3], 3.0, 0.5, Crown::Deep(6.4)),
        Part::new([1.0, 23.3, 16.9, 27.8], 3.0, 0.12, Crown::Flat(0.0)),
        Part::new([10.6, 0.0, 15.2, 2.6], 2.9, 0.5, Crown::Hip(4.0)),
        Part::new([0.6, 0.0, 5.0, 2.6], 2.9, 0.5, Crown::Hip(4.0)),
        Part::new([4.9, 2.4, 10.6, 8.0], 3.4, 0.4, Crown::Deep(6.3)).on(3.0),
    ],
    signs: &[Plate {
        on: On::Front(2.4),
        at: [7.7, 4.0],
        text: "FIRE STATION NO. 6",
        dot: 0.024,
        mat: Mat::Maroon,
        board: Plank::None,
    }],
    skins: &[
        Skin(On::Front(2.6), [5.35, 5.63], [0.0, 3.2], 0.06, C(0xa82a24)),
        Skin(On::Front(2.6), [9.17, 9.42], [0.0, 3.2], 0.06, C(0xa82a24)),
        Skin(On::Front(2.6), [5.35, 9.42], [2.95, 3.2], 0.06, C(0xa82a24)),
    ],
    walls: &[
        (On::Front(2.6), &[sash(&[7.6], 0.36, [3.35, 4.45]).panes([2, 1])]),
        (On::Back(23.3), &[sash(&[7.6], 0.36, [3.35, 4.45]).panes([2, 1])]),
        (
            On::Left(0.0),
            &[sash(&[4.08, 7.04, 9.99, 12.95, 15.91, 18.86, 21.82], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (
            On::Right(15.2),
            &[sash(&[4.08, 7.04, 9.99, 12.95, 15.91, 18.86, 21.82], 0.46, [0.65, 2.55]).panes([2, 1])],
        ),
        (On::Front(23.3), &[sash(&[16.05], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Back(27.8),
            &[
                hole(Kind::Glazed, &[8.95], 0.45, [0.0, 2.1]),
                sash(&[2.59, 5.77, 12.13, 15.31], 0.46, [0.65, 2.55]).panes([2, 1]),
            ],
        ),
        (On::Left(1.0), &[sash(&[25.55], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Right(16.9), &[sash(&[25.55], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Left(10.6), &[sash(&[1.3], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Right(15.2), &[sash(&[1.3], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Left(0.6), &[sash(&[1.3], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (On::Right(5.0), &[sash(&[1.3], 0.46, [0.65, 2.55]).panes([2, 1])]),
        (
            On::Front(2.6),
            &[
                hole(Kind::Garage, &[7.4], 1.75, [0.0, 2.9]),
                hole(Kind::Door, &[9.9], 0.45, [0.0, 2.1]),
            ],
        ),
        (On::Front(0.0), &[sash(&[2.8, 12.9], 0.9, [0.8, 2.3]).panes([2, 1])]),
    ],
    porches: &[Porch {
        deck: [8.15, 27.8, 9.75, 28.9],
        y: [-0.06, 2.4],
        beam: 0.4,
        over: 0.25,
        roof: Crown::Bare,
        steps: &[([8.95, 28.9], On::Back(0.0), 1.4, Mat::Concrete)],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    stacks: &[Stack {
        at: [12.4, 5.4],
        half: [0.5, 0.4],
        top: 7.6,
        ink: C(0x9a4c38),
    }],
    yard: Yard {
        shrubs: &[
            ([13.0, -1.0], 0.6, 0.7, Mat::DarkLeaf),
            ([14.4, -1.0], 0.6, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [-2894.0, 1525.5, 4.0, 8.1],
            [-2896.5, 1519.0, 3.0, 7.4],
            [-2883.0, 1519.5, 2.5, 3.7],
        ],
        lot: &[
            [-2857.3, 1507.7],
            [-2860.5, 1507.9],
            [-2862.1, 1508.3],
            [-2868.6, 1511.4],
            [-2870.5, 1512.0],
            [-2878.6, 1513.2],
            [-2888.4, 1514.3],
            [-2892.8, 1515.8],
            [-2897.0, 1517.9],
            [-2901.5, 1521.4],
            [-2880.9, 1551.3],
            [-2845.2, 1525.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
