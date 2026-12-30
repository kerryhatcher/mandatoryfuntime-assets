//! 807 Cherry St: a cream house of 1895 with a pointed corner turret and a white shop front of one storey, joined by a glazed court to a long gabled hall behind. The low red brick front with a round metal roof beside it is number 815.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0220"],
    address: "807 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream boards, turret with its pointed roof, shop front with black awnings and tall windows, brick front with its red door, red-leaved shrubs, curved walk",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "Round metal roof, glazed fan roof, flat roof with machines, long gabled roof with skylights, stalls",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides and the back",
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
    also: &[
        Vec2::new(-350.4, 123.7),
        Vec2::new(-357.3, 123.3),
        Vec2::new(-360.6, 118.1),
    ],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-353.4, 108.5));

pub static HOME: Home = Home {
    at: [-364.51, 133.85, -0.9],
    floor: 7.78,
    coat: Coat {
        wall: C(0xe9dfc6),
        boards: Some(0.14),
        base: C(0x8d8f8c),
        trim: C(0xf5f2ea),
        shutter: C(0x2a302e),
        roof: C(0x4e5359),
        door: C(0x1e2022),
    },
    parts: &[
        Part::new([10.5, 3.3, 19.9, 14.0], 6.6, 0.35, Crown::Hip(9.4)),
        Part::new([0.0, 20.0, 21.5, 30.5], 7.2, 0.35, Crown::Wide(10.4)),
        Part::new([0.4, 14.0, 19.9, 20.0], 5.6, 0.12, Crown::Flat(0.0)),
        Part::new([3.6, 0.3, 10.0, 13.0], 2.9, 0.12, Crown::Flat(0.0)),
        Part::new([10.5, 0.0, 21.5, 3.3], 3.2, 0.12, Crown::Flat(0.0)),
        Part::new([3.6, 0.3, 10.0, 13.0], 2.92, 0.05, Crown::Deep(4.4)).on(2.8),
        Part::new([3.55, 0.24, 10.05, 0.5], 3.9, 0.02, Crown::Flat(0.0)).on(2.7),
    ],
    turrets: &[Turret {
        middle: [18.6, 4.6],
        r: 1.9,
        sides: 8,
        from: Some(3.0),
        eaves: 7.2,
        peak: 10.6,
        windows: &[(0, [4.3, 6.2]), (1, [4.3, 6.2]), (7, [4.3, 6.2])],
    }],
    lumps: &[
        ([11.2, -0.9, 15.2, 0.0], 2.65, 2.9, C(0x17191b)),
        ([17.4, -0.9, 21.3, 0.0], 2.65, 2.9, C(0x17191b)),
    ],
    walls: &[
        (
            On::Left(10.5),
            &[
                sash(&[5.08, 8.65, 12.22], 0.46, [0.65, 2.55]),
                sash(&[5.08, 8.65, 12.22], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Right(19.9),
            &[
                sash(&[5.08, 8.65, 12.22], 0.46, [0.65, 2.55]),
                sash(&[5.08, 8.65, 12.22], 0.46, [4.05, 5.8]),
            ],
        ),
        (
            On::Front(20.0),
            &[sash(&[20.65], 0.46, [0.65, 2.75]), sash(&[20.65], 0.46, [4.35, 6.3])],
        ),
        (
            On::Back(30.5),
            &[
                hole(Kind::Glazed, &[10.75], 0.45, [0.0, 2.1]),
                sash(&[1.54, 4.61, 7.68, 13.82, 16.89, 19.96], 0.46, [0.65, 2.75]),
                sash(&[1.54, 10.75, 13.82, 19.96], 0.46, [4.35, 6.3]),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[21.75, 25.25, 28.75], 0.46, [0.65, 2.75]),
                sash(&[21.75, 25.25, 28.75], 0.46, [4.35, 6.3]),
                sash(&[25.25], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Right(21.5),
            &[
                sash(&[21.75, 25.25, 28.75], 0.46, [0.65, 2.75]),
                sash(&[21.75, 25.25, 28.75], 0.46, [4.35, 6.3]),
                sash(&[25.25], 0.36, [7.55, 8.65]),
            ],
        ),
        (
            On::Front(14.0),
            &[
                sash(&[2.07, 5.4, 8.73], 0.46, [0.65, 2.4]),
                sash(&[2.07, 5.4, 8.73], 0.46, [3.55, 5.15]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[15.5, 18.5], 0.46, [0.65, 2.4]),
                sash(&[15.5, 18.5], 0.46, [3.55, 5.15]),
            ],
        ),
        (
            On::Right(19.9),
            &[
                sash(&[15.5, 18.5], 0.46, [0.65, 2.4]),
                sash(&[15.5, 18.5], 0.46, [3.55, 5.15]),
            ],
        ),
        (On::Back(13.0), &[sash(&[5.2, 8.4], 0.46, [0.65, 2.55])]),
        (On::Left(3.6), &[sash(&[1.89, 5.06, 8.24, 11.41], 0.46, [0.65, 2.55])]),
        (On::Right(10.0), &[sash(&[1.89, 5.06, 8.24, 11.41], 0.46, [0.65, 2.55])]),
        (On::Front(0.0), &[hole(Kind::Glazed, &[16.2], 0.48, [0.0, 2.15])]),
        (On::Back(3.3), &[sash(&[20.7], 0.46, [0.65, 2.55])]),
        (On::Left(10.5), &[sash(&[1.65], 0.46, [0.65, 2.55])]),
        (On::Right(21.5), &[sash(&[1.65], 0.46, [0.65, 2.55])]),
        (
            On::Front(0.0),
            &[hole(Kind::Fixed([1, 2]), &[12.2, 14.2, 18.4, 20.3], 0.8, [0.5, 2.6])],
        ),
        (On::Front(3.3), &[sash(&[13.0], 0.5, [4.2, 6.0]).shutters()]),
        (
            On::Front(0.3),
            &[
                hole(Kind::Door, &[5.2], 0.48, [0.0, 2.1]),
                hole(Kind::Fixed([3, 1]), &[7.9], 1.2, [0.7, 2.2]),
            ],
        ),
        (On::Back(30.5), &[sash(&[4.0, 8.0, 12.0, 16.0], 0.45, [4.4, 6.2])]),
    ],
    porches: &[
        Porch {
            deck: [15.4, -1.1, 17.0, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([16.2, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.95, 30.5, 11.55, 31.6],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([10.75, 31.6], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [17.4, 9.6],
        half: [0.5, 0.4],
        top: 10.2,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paved: &[
            (Mat::Asphalt, &[[3.0, -8.5], [9.8, -8.5], [9.8, -1.2], [3.0, -1.2]]),
            (Mat::Asphalt, &[[10.2, -8.5], [15.2, -8.5], [15.2, -1.4], [10.2, -1.4]]),
        ],
        shrubs: &[
            ([17.8, -1.0], 0.6, 1.0, Mat::DarkLeaf),
            ([19.0, -1.0], 0.6, 1.0, Mat::DarkLeaf),
            ([20.2, -1.0], 0.6, 1.0, Mat::DarkLeaf),
        ],
        trees: &[[-344.0, 124.5, 1.5, 7.3]],
        lot: &[
            [-343.6, 114.5],
            [-364.6, 114.5],
            [-364.6, 122.9],
            [-355.3, 122.9],
            [-355.3, 136.1],
            [-343.6, 136.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
