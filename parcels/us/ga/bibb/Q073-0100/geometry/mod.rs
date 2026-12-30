//! 397 College Street: a cream stucco house at the corner of Georgia Avenue, a brick Victorian of about 1889 that Neel Reid made into a French villa in 1911.
//!
//! Sources are in `notes/georgia-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0100"],
    address: "397 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream stucco, wing with arches below and triple windows over them, carved swags, urns on its edge, eight-sided and round bays, iron balconies, white chimneys, black roof, clipped hedge, tall narrow evergreens",
            known: Known::Seen,
            from: "Three photos of 2011 on Wikimedia Commons",
        },
        Evidence {
            what: "Walk, steps, hedge, car park and the low wing behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "North and west sides",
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
    also: &[Vec2::new(-1002.9, 243.3)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-996.5, 260.5));

pub static HOME: Home = Home {
    at: [-981.79, 273.58, -104.4],
    floor: 38.19,
    coat: Coat {
        wall: C(0xeee2cb),
        boards: None,
        base: C(0xe2d6bf),
        trim: C(0xf6efdf),
        shutter: C(0x2a302e),
        roof: C(0x35373b),
        door: C(0x4a3a2a),
    },
    parts: &[
        Part::new(
            [3.46, 5.75, 26.63, 17.22],
            8.0,
            0.35,
            Crown::Deck([10.0, 10.6, 20.0, 12.4], 12.6),
        ),
        Part::new([9.9, 0.2, 17.34, 5.75], 8.3, 0.12, Crown::Flat(0.0)),
        Part::new([10.29, 17.22, 26.63, 19.2], 7.7, 0.12, Crown::Flat(0.0)),
        Part::new([26.63, 11.21, 40.44, 16.14], 4.2, 0.12, Crown::Flat(0.0)),
    ],
    turrets: &[
        Turret {
            middle: [4.4, 8.6],
            r: 3.1,
            sides: 8,
            from: None,
            eaves: 8.02,
            peak: 10.6,
            windows: &[
                (5, [0.9, 2.9]),
                (6, [0.9, 2.9]),
                (7, [0.9, 2.9]),
                (5, [4.6, 6.8]),
                (6, [4.6, 6.8]),
                (7, [4.6, 6.8]),
            ],
        },
        Turret {
            middle: [3.0, 14.4],
            r: 2.2,
            sides: 14,
            from: None,
            eaves: 7.6,
            peak: 7.6,
            windows: &[
                (9, [4.6, 6.6]),
                (11, [4.6, 6.6]),
                (13, [4.6, 6.6]),
                (9, [0.9, 2.8]),
                (11, [0.9, 2.8]),
                (13, [0.9, 2.8]),
            ],
        },
    ],
    urns: &[
        ([10.2, 0.5], 8.3, 1.1),
        ([13.6, 0.5], 8.3, 1.1),
        ([17.0, 0.5], 8.3, 1.1),
        ([10.2, 3.0], 8.3, 1.1),
        ([17.0, 3.0], 8.3, 1.1),
        ([10.2, 5.4], 8.3, 1.1),
    ],
    walls: &[
        (
            On::Front(5.75),
            &[
                sash(&[5.01, 8.11, 18.82, 21.94, 25.07], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[5.01, 8.11, 18.82, 21.94, 25.07], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Back(17.22),
            &[
                sash(&[5.11, 8.41], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[5.11, 8.41], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Left(3.46),
            &[
                sash(&[7.18, 10.05, 12.92, 15.79], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[7.18, 10.05, 12.92, 15.79], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Right(26.63),
            &[
                sash(&[7.1, 9.8], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[7.18, 10.05, 12.92, 15.79], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (On::Front(0.2), &[hole(Kind::Glazed, &[13.6], 0.48, [0.0, 2.15])]),
        (
            On::Right(17.34),
            &[
                sash(&[1.59, 4.36], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[1.59, 4.36], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Back(19.2),
            &[
                hole(Kind::Glazed, &[18.46], 0.45, [0.0, 2.1]),
                sash(&[11.92, 15.19, 21.73, 25.0], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[11.92, 15.19, 18.46, 21.73, 25.0], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Left(10.29),
            &[
                sash(&[18.21], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[18.21], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Right(26.63),
            &[
                sash(&[18.21], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[18.21], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (
            On::Front(11.21),
            &[sash(&[28.36, 31.81, 35.26, 38.71], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (
            On::Back(16.14),
            &[sash(&[28.36, 31.81, 35.26, 38.71], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (
            On::Right(40.44),
            &[sash(&[12.44, 14.91], 0.46, [0.65, 2.75]).panes([3, 3])],
        ),
        (
            On::Front(0.2),
            &[
                hole(Kind::Arched(2), &[11.3, 15.9], 0.75, [0.1, 2.5]),
                hole(Kind::Fixed([4, 4]), &[11.3, 13.6, 15.9], 0.8, [4.7, 7.0]),
            ],
        ),
        (
            On::Left(9.9),
            &[
                hole(Kind::Arched(2), &[1.9, 4.3], 0.75, [0.1, 2.5]),
                hole(Kind::Fixed([4, 4]), &[1.9, 4.3], 0.8, [4.7, 7.0]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.8, -0.9, 14.4, 0.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.6, -0.9], On::Front(0.0), 1.4, Mat::Stone)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [17.66, 19.2, 19.26, 20.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([18.46, 20.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [11.1, 11.4],
            half: [0.5, 0.4],
            top: 15.7,
            ink: C(0xf0e9da),
        },
        Stack {
            at: [5.4, 16.0],
            half: [0.5, 0.4],
            top: 14.4,
            ink: C(0xf0e9da),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[13.6, -1.3], [13.6, -15.95]], 1.4)],
        shrubs: &[
            ([38.5, 1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([38.5, -1.1], 0.5, 1.56, Mat::DarkLeaf),
            ([15.4, -1.1], 0.5, 1.56, Mat::DarkLeaf),
            ([18.7, -1.1], 0.5, 1.58, Mat::DarkLeaf),
        ],
        trees: &[
            [-979.5, 272.5, 4.0, 10.3],
            [-991.5, 247.5, 2.0, 10.5],
            [-995.5, 238.0, 7.0, 8.3],
            [-992.0, 274.5, 2.5, 8.4],
            [-986.5, 265.5, 1.5, 8.3],
            [-989.0, 255.0, 1.5, 6.9],
        ],
        hedges: &[
            (&[[28.0, -14.0], [17.4, -12.5]], 1.1, 1.1),
            (
                &[[11.2, -12.6], [4.7, -12.1], [0.2, -9.7], [-4.6, -2.5], [-5.8, 4.8]],
                1.1,
                1.1,
            ),
        ],
        lot: &[[-991.2, 230.5], [-1010.9, 235.6], [-998.5, 279.4], [-978.7, 274.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
