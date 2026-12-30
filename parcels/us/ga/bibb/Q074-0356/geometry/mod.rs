//! 746 Cherry St: a large house of 1880 in cream stucco with a cupola, a bracketed cornice and a porch on four fluted columns, long used as a funeral home, with a storage building and garages behind.
//!
//! Sources are in `notes/cherry-street-300-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0356"],
    address: "746 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, height of the roofs and machines on them",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Stucco, cornice, chimneys, cupola, five bays with black shutters, porch with its iron rail and stairs to both sides, brick walks, clipped shrubs, flower beds, drives",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "The buildings behind",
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
    also: &[Vec2::new(-240.0, 224.0), Vec2::new(-255.0, 226.0)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-245.0, 178.0));

pub static HOME: Home = Home {
    at: [-233.20, 168.60, 180.0],
    floor: 3.75,
    coat: Coat {
        wall: C(0xe9dfc6),
        boards: None,
        base: C(0xcfc6b0),
        trim: C(0xf5f3ec),
        shutter: C(0x2a302e),
        roof: C(0x4d5257),
        door: C(0xf3f1ea),
    },
    parts: &[
        Part::new(
            [0.0, 0.0, 23.4, 11.6],
            9.7,
            0.0,
            Crown::Deck([4.2, 3.6, 19.2, 8.4], 12.5),
        ),
        Part::new([0.0, 11.6, 23.4, 18.4], 9.7, 0.0, Crown::Flat(0.2)),
        Part::new([11.6, 18.4, 23.4, 25.6], 9.7, 0.0, Crown::Hip(10.4)),
        Part::new([0.0, 18.4, 11.6, 22.6], 6.95, 0.0, Crown::Flat(0.1)),
        Part::new([0.0, 22.6, 11.6, 31.2], 4.4, 0.0, Crown::Flat(0.1)),
        Part::new([11.6, 25.6, 20.0, 31.0], 3.9, 0.0, Crown::Flat(0.1)),
        Part::new([1.0, 49.4, 12.3, 61.3], 7.6, 0.0, Crown::Wide(10.0)),
        Part::new([12.3, 53.0, 28.8, 61.3], 3.9, 0.0, Crown::Flat(0.1)),
    ],
    lumps: &[
        ([-0.55, -0.55, 23.95, 0.0], 9.35, 9.75, C(0xf5f3ec)),
        ([-0.4, -0.4, 23.8, 0.0], 8.95, 9.35, C(0xf5f3ec)),
        ([-0.1, -0.12, 23.5, 0.0], 7.35, 7.55, C(0xf5f3ec)),
        ([0.2, -0.42, 0.4, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([1.3, -0.42, 1.5, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([2.4, -0.42, 2.6, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([3.5, -0.42, 3.7, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([4.6, -0.42, 4.8, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([5.7, -0.42, 5.9, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([6.8, -0.42, 7.0, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([7.9, -0.42, 8.1, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([9.0, -0.42, 9.2, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([10.1, -0.42, 10.3, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([11.2, -0.42, 11.4, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([12.3, -0.42, 12.5, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([13.4, -0.42, 13.6, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([14.5, -0.42, 14.7, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([15.6, -0.42, 15.8, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([16.7, -0.42, 16.9, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([17.8, -0.42, 18.0, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([18.9, -0.42, 19.1, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([20.0, -0.42, 20.2, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([21.1, -0.42, 21.3, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([22.2, -0.42, 22.4, 0.0], 8.6, 8.95, C(0xf5f3ec)),
        ([1.02, -0.06, 1.62, 0.0], 0.5, 3.0, C(0x23272a)),
        ([1.02, -0.06, 1.62, 0.0], 4.7, 6.9, C(0x23272a)),
        ([2.98, -0.06, 3.58, 0.0], 0.5, 3.0, C(0x23272a)),
        ([2.98, -0.06, 3.58, 0.0], 4.7, 6.9, C(0x23272a)),
        ([5.42, -0.06, 6.02, 0.0], 0.5, 3.0, C(0x23272a)),
        ([5.42, -0.06, 6.02, 0.0], 4.7, 6.9, C(0x23272a)),
        ([7.38, -0.06, 7.98, 0.0], 0.5, 3.0, C(0x23272a)),
        ([7.38, -0.06, 7.98, 0.0], 4.7, 6.9, C(0x23272a)),
        ([15.42, -0.06, 16.02, 0.0], 0.5, 3.0, C(0x23272a)),
        ([15.42, -0.06, 16.02, 0.0], 4.7, 6.9, C(0x23272a)),
        ([17.38, -0.06, 17.98, 0.0], 0.5, 3.0, C(0x23272a)),
        ([17.38, -0.06, 17.98, 0.0], 4.7, 6.9, C(0x23272a)),
        ([19.82, -0.06, 20.42, 0.0], 0.5, 3.0, C(0x23272a)),
        ([19.82, -0.06, 20.42, 0.0], 4.7, 6.9, C(0x23272a)),
        ([21.78, -0.06, 22.38, 0.0], 0.5, 3.0, C(0x23272a)),
        ([21.78, -0.06, 22.38, 0.0], 4.7, 6.9, C(0x23272a)),
        ([-0.55, 0.0, 0.0, 18.4], 9.35, 9.75, C(0xf5f3ec)),
        ([23.4, 0.0, 23.95, 25.6], 9.35, 9.75, C(0xf5f3ec)),
    ],
    turrets: &[Turret {
        middle: [11.5, 5.4],
        r: 1.65,
        sides: 8,
        from: Some(12.4),
        eaves: 15.6,
        peak: 16.5,
        windows: &[
            (1, [13.3, 15.0]),
            (3, [13.3, 15.0]),
            (5, [13.3, 15.0]),
            (7, [13.3, 15.0]),
        ],
    }],
    walls: &[
        (
            On::Front(0.0),
            &[
                sash(&[2.3, 6.7, 16.7, 21.1], 0.6, [0.5, 3.0]).panes([2, 2]),
                sash(&[2.3, 6.7, 16.7, 21.1, 11.7], 0.6, [4.7, 6.9]).panes([2, 2]),
                sash(&[10.4, 13.0], 0.3, [4.7, 6.9]).panes([1, 2]),
                hole(Kind::Fixed([3, 1]), &[2.3, 6.7, 11.7, 16.7, 21.1], 0.5, [7.9, 8.6]),
                hole(Kind::Entrance, &[11.7], 0.85, [0.0, 2.6]).head(Head::Cornice),
            ],
        ),
        (
            On::Left(0.0),
            &[
                sash(&[3.0, 7.4, 11.8, 16.0], 0.55, [0.5, 2.9]).panes([2, 2]),
                sash(&[3.0, 7.4, 11.8, 16.0], 0.55, [4.7, 6.9]).panes([2, 2]),
            ],
        ),
        (
            On::Right(23.4),
            &[
                sash(&[3.0, 7.4, 11.8, 16.2, 21.0], 0.55, [0.5, 2.9]).panes([2, 2]),
                sash(&[3.0, 7.4, 11.8, 16.2, 21.0], 0.55, [4.7, 6.9]).panes([2, 2]),
            ],
        ),
        (
            On::Front(49.4),
            &[
                hole(Kind::Garage, &[4.0, 9.2], 1.5, [-0.6, 2.0]),
                sash(&[3.4, 6.6, 9.8], 0.5, [4.4, 6.2]),
            ],
        ),
        (
            On::Front(53.0),
            &[hole(Kind::Garage, &[15.0, 19.0, 23.0, 27.0], 1.5, [-0.6, 2.0])],
        ),
    ],
    porches: &[Porch {
        deck: [7.4, -3.0, 16.0, 0.0],
        y: [-0.05, 3.5],
        beam: 0.5,
        over: 0.4,
        roof: Crown::Flat(0.0),
        post: Post::Corinthian(0.24),
        posts: &[[7.8, -2.6], [10.2, -2.6], [13.2, -2.6], [15.6, -2.6]],
        rails: &[
            &[[8.1, -2.75], [9.9, -2.75]],
            &[[10.5, -2.75], [12.9, -2.75]],
            &[[13.5, -2.75], [15.3, -2.75]],
        ],
        steps: &[
            ([7.4, -1.5], On::Left(0.0), 2.0, Mat::Concrete),
            ([16.0, -1.5], On::Right(0.0), 2.0, Mat::Concrete),
        ],
        floor: Mat::Concrete,
        ..Porch::EMPTY
    }],
    stacks: &[
        Stack {
            at: [4.6, 8.6],
            half: [0.55, 0.45],
            top: 15.0,
            ink: C(0xe9dfc6),
        },
        Stack {
            at: [18.8, 8.6],
            half: [0.55, 0.45],
            top: 15.0,
            ink: C(0xe9dfc6),
        },
    ],
    yard: Yard {
        lawns: &[&[[-1.0, -9.6], [24.4, -9.6], [24.4, -0.1], [-1.0, -0.1]]],
        beds: &[
            &[[0.2, -1.5], [5.4, -1.5], [5.4, -0.2], [0.2, -0.2]],
            &[[18.0, -1.5], [23.2, -1.5], [23.2, -0.2], [18.0, -0.2]],
        ],
        paved: &[
            (Mat::Asphalt, &[[-3.6, -9.6], [-1.0, -9.6], [-1.0, 49.0], [-3.6, 49.0]]),
            (Mat::Asphalt, &[[24.4, -9.6], [28.8, -9.6], [28.8, 52.0], [24.4, 52.0]]),
            (Mat::Asphalt, &[[-1.0, 32.0], [24.4, 32.0], [24.4, 49.0], [-1.0, 49.0]]),
        ],
        paths: &[
            (Mat::RedPaver, &[[4.2, -9.6], [4.2, -1.5], [5.6, -1.5]], 1.4),
            (Mat::RedPaver, &[[19.2, -9.6], [19.2, -1.5], [17.8, -1.5]], 1.4),
        ],
        shrubs: &[
            ([0.8, -0.9], 0.5, 0.75, Mat::DarkLeaf),
            ([1.9, -0.9], 0.5, 0.75, Mat::DarkLeaf),
            ([3.0, -0.9], 0.5, 0.75, Mat::DarkLeaf),
            ([19.8, -0.9], 0.5, 0.75, Mat::DarkLeaf),
            ([20.9, -0.9], 0.5, 0.75, Mat::DarkLeaf),
            ([22.0, -0.9], 0.5, 0.75, Mat::DarkLeaf),
        ],
        lot: &[[-229.8, 162.5], [-264.9, 162.4], [-265.4, 227.0], [-229.8, 227.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
