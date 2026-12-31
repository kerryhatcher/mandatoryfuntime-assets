// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! 402 Third St: two old shops at the corner of Cherry and Third Streets: a long pink one with a corbelled cornice and shop fronts on both streets, and a narrow cream one beside it with round-headed windows.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0329"],
    address: "402 Third St",
    evidence: &[
        Evidence {
            what: "Plan, roofs and chimney",
            known: Known::Measured,
            from: "[(24.3, 1.75), (31.95, 1.75), (39.6, 1.75)]",
        },
        Evidence {
            what: "Both fronts, colours, cornice, windows, shop fronts and awnings: the blue and the red ones are of 2026",
            known: Known::Seen,
            from: "Street View of November 2021, looked at only; photos of a rental listing of 2026, looked at only",
        },
        Evidence {
            what: "Two young street trees replace the old crowns on the rebuilt Cherry sidewalk",
            known: Known::Seen,
            from: "County aerial and two oblique photos of the completed sidewalk, 2026. See notes/third-cherry.md",
        },
        Evidence {
            what: "Bed edges, sapling sizes and positions within about a meter",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The back",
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

crate::home_detail!(Vec2::new(240.0, 172.0), true);

pub static HOME: Home = Home {
    at: [255.40, 165.90, 180.0],
    floor: -2.02,
    coat: Coat {
        wall: C(0xc9ab9c),
        boards: None,
        base: C(0x8d7f74),
        trim: C(0xe9e4da),
        shutter: C(0x2a302e),
        roof: C(0xe2e2dc),
        door: C(0x3a3f45),
    },
    parts: &[
        Part::new([0.0, 0.0, 32.2, 12.5], 9.3, 0.0, Crown::Flat(0.0)),
        Part::new([0.0, 12.5, 32.0, 20.4], 9.5, 0.0, Crown::Flat(0.0)).ink(C(0xd9c9a0)),
    ],
    skins: &[
        Skin(On::Front(0.0), [1.9, 16.9], [-0.3, 3.05], 0.03, C(0xe9e6de)),
        Skin(On::Front(0.0), [1.9, 16.9], [3.05, 4.1], 0.12, C(0x34373b)),
        Skin(On::Front(0.0), [16.9, 32.2], [-0.3, 3.6], 0.03, C(0x5a6470)),
        Skin(On::Right(32.2), [0.0, 12.5], [-0.3, 3.6], 0.03, C(0x5a6470)),
    ],
    lumps: &[
        ([-0.05, -0.28, 32.45, 0.0], 8.75, 9.15, C(0xb9907e)),
        ([-0.02, -0.14, 32.35, 0.0], 8.1, 8.3, C(0xb9907e)),
        ([32.2, 0.0, 32.48, 12.5], 8.75, 9.15, C(0xb9907e)),
        ([32.2, 0.0, 32.34, 12.5], 8.1, 8.3, C(0xb9907e)),
        ([32.0, 12.6, 32.2, 20.3], 9.5, 9.85, C(0xd9c9a0)),
        ([9.0, -0.16, 9.2, -0.12], 3.3, 3.9, C(0xd8b14a)),
        ([0.1, -0.24, 0.45, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([1.0, -0.24, 1.35, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([1.9, -0.24, 2.25, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([2.8, -0.24, 3.15, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([3.7, -0.24, 4.05, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([4.6, -0.24, 4.95, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([5.5, -0.24, 5.85, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([6.4, -0.24, 6.75, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([7.3, -0.24, 7.65, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([8.2, -0.24, 8.55, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([9.1, -0.24, 9.45, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([10.0, -0.24, 10.35, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([10.9, -0.24, 11.25, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([11.8, -0.24, 12.15, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([12.7, -0.24, 13.05, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([13.6, -0.24, 13.95, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([14.5, -0.24, 14.85, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([15.4, -0.24, 15.75, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([16.3, -0.24, 16.65, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([17.2, -0.24, 17.55, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([18.1, -0.24, 18.45, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([19.0, -0.24, 19.35, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([19.9, -0.24, 20.25, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([20.8, -0.24, 21.15, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([21.7, -0.24, 22.05, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([22.6, -0.24, 22.95, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([23.5, -0.24, 23.85, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([24.4, -0.24, 24.75, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([25.3, -0.24, 25.65, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([26.2, -0.24, 26.55, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([27.1, -0.24, 27.45, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([28.0, -0.24, 28.35, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([28.9, -0.24, 29.25, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([29.8, -0.24, 30.15, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([30.7, -0.24, 31.05, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([31.6, -0.24, 31.95, 0.0], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 0.2, 32.44, 0.55], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 1.1, 32.44, 1.45], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 2.0, 32.44, 2.35], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 2.9, 32.44, 3.25], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 3.8, 32.44, 4.15], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 4.7, 32.44, 5.05], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 5.6, 32.44, 5.95], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 6.5, 32.44, 6.85], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 7.4, 32.44, 7.75], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 8.3, 32.44, 8.65], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 9.2, 32.44, 9.55], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 10.1, 32.44, 10.45], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 11.0, 32.44, 11.35], 8.35, 8.75, C(0xc9ab9c)),
        ([32.2, 11.9, 32.44, 12.25], 8.35, 8.75, C(0xc9ab9c)),
    ],
    awnings: &[
        Awning {
            on: On::Front(0.0),
            span: [22.4, 32.2],
            top: 3.55,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x1f47c4),
        },
        Awning {
            on: On::Right(32.2),
            span: [0.0, 11.6],
            top: 3.55,
            down: 0.9,
            out: 1.3,
            edge: 0.22,
            ink: C(0x1f47c4),
        },
        Awning {
            on: On::Right(32.0),
            span: [13.2, 19.8],
            top: 3.7,
            down: 1.0,
            out: 1.4,
            edge: 0.22,
            ink: C(0xc8322b),
        },
    ],
    units: &[
        ([16.0, 8.6], 9.35),
        ([17.2, 8.6], 9.35),
        ([18.4, 8.6], 9.35),
        ([16.0, 9.9], 9.35),
        ([17.2, 9.9], 9.35),
        ([18.4, 9.9], 9.35),
    ],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(
                    &[1.6, 5.0, 8.4, 11.8, 15.4, 18.8, 22.4, 26.0, 29.8],
                    0.5,
                    [4.9, 6.9],
                ),
                hole(Kind::Fixed([2, 1]), &[4.3, 13.9], 1.9, [0.7, 2.9]),
                hole(Kind::Shop, &[9.1], 0.95, [0.0, 2.4]),
                hole(Kind::Fixed([1, 1]), &[7.4, 10.8], 0.55, [0.4, 2.9]),
                hole(Kind::Door, &[18.0], 0.6, [0.0, 2.5]).head(Head::Pediment),
                hole(Kind::Glazed, &[21.5], 0.48, [0.0, 2.2]),
                hole(Kind::Fixed([2, 1]), &[24.6, 29.9], 1.6, [0.6, 2.9]),
                hole(Kind::Shop, &[27.3], 0.75, [0.0, 2.4]),
            ],
        ),
        (
            On::Right(32.2),
            &[
                sash(&[2.2, 5.0, 7.8, 10.6], 0.5, [4.9, 6.9]),
                hole(Kind::Fixed([2, 1]), &[2.6, 9.6], 1.5, [0.6, 2.9]),
                hole(Kind::Shop, &[6.0], 0.8, [0.0, 2.4]),
            ],
        ),
        (
            On::Right(32.0),
            &[
                hole(Kind::Arched(2), &[14.4, 16.5, 18.6], 0.5, [5.1, 7.0]),
                hole(Kind::Fixed([2, 1]), &[14.55, 18.45], 1.12, [0.6, 2.8]),
                hole(Kind::Shop, &[16.5], 0.75, [0.0, 2.4]),
            ],
        ),
    ],
    stacks: &[Stack {
        at: [27.6, 11.8],
        half: [0.5, 0.4],
        top: 10.9,
        ink: C(0x8a4a38),
    }],
    yard: Yard {
        // Use the strip layer above the corner's raised concrete island.
        paths: &[
            (Mat::Mulch, &[[30.0, -9.9], [27.8, -7.7]], 2.2),
            (Mat::Mulch, &[[17.4, -4.8], [14.6, -4.8]], 2.4),
        ],
        trees: &[[227.0, 157.9, 1.0, 4.0], [239.4, 161.1, 1.25, 4.4]],
        lot: &[
            [255.0, 165.9],
            [223.0, 165.9],
            [223.0, 186.1],
            [255.0, 186.1],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
