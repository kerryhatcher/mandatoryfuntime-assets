//! 577 Third St: a low brick building of 1930 round a paved yard at the corner of Plum Street, painted white under a coping of red clay tiles, and the office of a firm of mediators.
//!
//! Sources are in `notes/downtown-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q082-0473"],
    address: "577 Third St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "White brick, clay tiles, black window of steel with small panes, pier of bare brick with its upright sign, ramp with a black rail",
            known: Known::Seen,
            from: "Photo at the preservation awards of the Historic Macon Foundation, looked at only of 2019",
        },
        Evidence {
            what: "The slanted corner is drawn square; which wall has the large window; the other windows and doors",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The sides and the back",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[Vec2::new(149.7, 475.4)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(155.0, 460.0), true);

pub static HOME: Home = Home {
    at: [171.30, 492.40, 270.0],
    floor: -3.3,
    coat: Coat {
        wall: C(0xe6e3da),
        boards: None,
        base: C(0xd6d2c8),
        trim: C(0x1d1e21),
        shutter: C(0x2a302e),
        roof: C(0xdad9d4),
        door: C(0x1d1e21),
    },
    parts: &[
        Part::new([22.2, 0.0, 30.0, 16.7], 5.0, 0.0, Crown::Flat(0.0)),
        Part::new([30.0, 0.0, 37.1, 18.6], 3.95, 0.0, Crown::Shed(On::Left(0.0), 5.0)),
        Part::new([0.0, 16.7, 30.0, 28.6], 5.7, 0.0, Crown::Flat(0.0)),
        Part::new([30.0, 18.6, 37.1, 28.6], 3.95, 0.0, Crown::Shed(On::Left(0.0), 5.0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [36.0, 37.1], [-0.1, 3.9], 0.06, C(0x94513a)),
        Skin(On::Front(0.0), [29.5, 30.5], [-0.1, 5.0], 0.05, C(0x94513a)),
    ],
    lumps: &[
        ([22.1, -0.12, 30.1, 0.22], 5.0, 5.16, C(0xa3512f)),
        ([22.1, 16.48, 30.1, 16.82], 5.0, 5.16, C(0xa3512f)),
        ([22.08, 0.0, 22.42, 16.7], 5.0, 5.16, C(0xa3512f)),
        ([29.78, 0.0, 30.12, 16.7], 5.0, 5.16, C(0xa3512f)),
        ([-0.1, 16.58, 30.1, 16.92], 5.7, 5.86, C(0xa3512f)),
        ([-0.1, 28.38, 30.1, 28.72], 5.7, 5.86, C(0xa3512f)),
        ([-0.12, 16.7, 0.22, 28.6], 5.7, 5.86, C(0xa3512f)),
        ([29.78, 16.7, 30.12, 28.6], 5.7, 5.86, C(0xa3512f)),
        ([29.95, -0.75, 30.05, -0.06], 1.9, 4.6, C(0x1b1c1f)),
        ([31.2, -3.6, 31.25, -0.1], 0.75, 0.8, C(0x1b1c1f)),
        ([33.2, -3.6, 33.25, -0.1], 0.75, 0.8, C(0x1b1c1f)),
        ([31.2, -3.6, 31.25, -3.55], -0.4, 0.75, C(0x1b1c1f)),
        ([31.2, -2.9, 31.25, -2.85], -0.4, 0.75, C(0x1b1c1f)),
        ([31.2, -2.2, 31.25, -2.15], -0.4, 0.75, C(0x1b1c1f)),
        ([31.2, -1.5, 31.25, -1.45], -0.4, 0.75, C(0x1b1c1f)),
        ([31.2, -0.8, 31.25, -0.75], -0.4, 0.75, C(0x1b1c1f)),
        ([33.2, -3.6, 33.25, -3.55], -0.4, 0.75, C(0x1b1c1f)),
        ([33.2, -2.9, 33.25, -2.85], -0.4, 0.75, C(0x1b1c1f)),
        ([33.2, -2.2, 33.25, -2.15], -0.4, 0.75, C(0x1b1c1f)),
        ([33.2, -1.5, 33.25, -1.45], -0.4, 0.75, C(0x1b1c1f)),
        ([33.2, -0.8, 33.25, -0.75], -0.4, 0.75, C(0x1b1c1f)),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                hole(Kind::Fixed([5, 3]), &[26.2], 2.5, [0.45, 3.4]),
                hole(Kind::Glazed, &[32.2], 0.5, [0.0, 2.2]),
                hole(Kind::Fixed([3, 2]), &[34.6], 0.9, [0.9, 2.6]),
            ],
        ),
        (
            On::Left(22.2),
            &[
                hole(Kind::Fixed([4, 3]), &[3.0, 7.2, 11.4], 1.3, [0.8, 3.2]),
                hole(Kind::Glazed, &[14.6], 0.5, [0.0, 2.2]),
            ],
        ),
        (
            On::Front(16.7),
            &[
                hole(Kind::Fixed([4, 3]), &[3.0, 8.0, 18.0], 1.3, [0.8, 3.2]),
                hole(Kind::Glazed, &[13.0], 0.5, [0.0, 2.2]),
            ],
        ),
        (
            On::Left(0.0),
            &[hole(Kind::Fixed([3, 3]), &[19.5, 22.6, 25.7], 1.1, [0.9, 3.1])],
        ),
        (
            On::Right(37.1),
            &[hole(Kind::Fixed([3, 2]), &[4.0, 8.0, 12.0, 22.0], 0.9, [1.0, 2.4])],
        ),
    ],
    yard: Yard {
        coolers: &[[42.3, 26.6], [40.8, 26.6], [39.4, 26.6], [37.9, 26.6]],
        paved: &[
            (Mat::Concrete, &[[-0.4, 0.0], [22.0, 0.0], [22.0, 16.5], [-0.4, 16.5]]),
            (Mat::RedPaver, &[[13.6, 8.9], [16.4, 8.9], [16.4, 11.7], [13.6, 11.7]]),
            (
                Mat::Concrete,
                &[[31.2, -3.6], [33.25, -3.6], [33.25, -0.05], [31.2, -0.05]],
            ),
        ],
        shrubs: &[
            ([19.0, 10.3], 0.55, 0.95, Mat::Olive),
            ([14.9, 10.3], 0.55, 0.95, Mat::Olive),
            ([7.1, 10.3], 0.55, 0.95, Mat::Olive),
            ([2.9, 10.3], 0.55, 0.95, Mat::Olive),
            ([2.9, 14.3], 0.55, 0.95, Mat::Olive),
        ],
        lot: &[[142.4, 455.2], [175.0, 447.2], [175.0, 492.4], [142.4, 492.4]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
