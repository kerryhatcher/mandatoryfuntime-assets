//! 355 Vista Circle: a low house of 1961 with one storey under a wide shallow roof, far back in woods.
//!
//! Sources are in `notes/vineville-and-cherokee-heights.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["O064-0079"],
    address: "355 Vista Circle",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Woods up to the road, mail box and drive; nothing of the house can be seen",
            known: Known::Seen,
            from: "Street picture of August 2026, looked at only",
        },
        Evidence {
            what: "Grey roof in a T, one white vent",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "All walls, windows, colours and the door",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-4113.1, 788.5));

pub static HOME: Home = Home {
    at: [-4126.30, 779.22, 71.0],
    floor: 24.53,
    coat: Coat {
        wall: C(0x9a6b52),
        boards: None,
        base: C(0x8a5a44),
        trim: C(0xe9e6dd),
        shutter: C(0x2a302e),
        roof: C(0x5b5e61),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([7.9, 0.0, 18.8, 22.0], 2.7, 0.7, Crown::Deep(4.4)),
        Part::new([0.0, 0.0, 7.9, 8.1], 2.7, 0.7, Crown::Wide(3.9)),
        Part::new([18.8, 0.0, 26.2, 8.2], 2.7, 0.7, Crown::Wide(3.9)),
        Part::new([5.3, 14.1, 7.9, 22.0], 2.80, 0.7, Crown::Shed(On::Right(0.0), 3.4)),
        Part::new([18.8, 14.1, 21.3, 22.0], 2.6, 0.7, Crown::Shed(On::Left(0.0), 3.2)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Glazed, &[13.4], 0.48, [0.0, 2.15]),
                sash(&[9.26, 11.99, 14.71, 17.44], 0.46, [0.65, 2.35]).panes([1, 1]),
            ],
        ),
        (
            On::Back(22.0),
            &[
                hole(Kind::Glazed, &[14.71], 0.45, [0.0, 2.1]),
                sash(&[9.26, 11.99, 17.44], 0.46, [0.65, 2.35]).panes([1, 1]),
            ],
        ),
        (On::Left(7.9), &[sash(&[9.5, 12.5], 0.46, [0.65, 2.35]).panes([1, 1])]),
        (
            On::Right(18.8),
            &[sash(&[9.65, 12.55], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Front(0.0),
            &[sash(&[1.32, 3.95, 6.58], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Back(8.1),
            &[sash(&[1.32, 3.95, 6.58], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Left(0.0),
            &[sash(&[1.35, 4.05, 6.75], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Front(0.0),
            &[sash(&[20.65, 24.35], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Back(8.2),
            &[sash(&[20.65, 24.35], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (
            On::Right(26.2),
            &[sash(&[1.37, 4.1, 6.83], 0.46, [0.65, 2.35]).panes([1, 1])],
        ),
        (On::Front(14.1), &[sash(&[6.6], 0.42, [0.65, 2.25]).panes([1, 1])]),
        (On::Back(22.0), &[sash(&[6.6], 0.42, [0.65, 2.25]).panes([1, 1])]),
        (
            On::Left(5.3),
            &[sash(&[15.42, 18.05, 20.68], 0.42, [0.65, 2.25]).panes([1, 1])],
        ),
        (On::Front(14.1), &[sash(&[20.05], 0.42, [0.65, 2.25]).panes([1, 1])]),
        (On::Back(22.0), &[sash(&[20.05], 0.42, [0.65, 2.25]).panes([1, 1])]),
        (
            On::Right(21.3),
            &[sash(&[15.42, 18.05, 20.68], 0.42, [0.65, 2.25]).panes([1, 1])],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.6, -1.1, 14.2, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.4, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.91, 22.0, 15.51, 23.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([14.71, 23.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[Stack {
        at: [10.0, 12.0],
        half: [0.5, 0.4],
        top: 5.4,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[13.4, -1.5], [13.4, -21.4]], 1.2)],
        trees: &[
            [-4090.0, 771.5, 7.0, 35.5],
            [-4090.0, 778.0, 7.0, 34.8],
            [-4074.5, 777.0, 7.0, 35.7],
            [-4079.5, 767.0, 7.0, 34.6],
            [-4094.5, 760.0, 7.0, 33.5],
            [-4081.0, 780.5, 7.0, 33.2],
            [-4089.0, 762.5, 7.0, 32.6],
            [-4091.0, 788.5, 7.0, 31.4],
            [-4116.0, 768.5, 7.0, 30.7],
            [-4134.1, 797.5, 7.0, 26.2],
            [-4138.0, 784.0, 7.0, 25.8],
            [-4133.5, 803.0, 6.5, 25.2],
            [-4132.5, 789.0, 7.0, 23.4],
            [-4099.5, 795.0, 4.9, 22.6],
            [-4123.0, 807.5, 7.0, 15.5],
            [-4126.5, 815.0, 7.0, 14.7],
        ],
        lot: &[
            [-4064.8, 783.0],
            [-4088.4, 743.8],
            [-4148.5, 787.1],
            [-4147.0, 788.5],
            [-4143.2, 794.0],
            [-4139.9, 799.8],
            [-4130.0, 819.0],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
