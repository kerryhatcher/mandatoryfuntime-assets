//! 578 College Street: a big gray stucco house of 1905 with seven flats, behind a magnolia. Its porch has wide arches under a wall with battlements, and a round bay stands over it under a gable. A brick house with four flats is at the back.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0252"],
    address: "578 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray stucco, porch with its battlements, door between lights under an arch, stone steps with urns, low rail, stone walk",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
        Evidence {
            what: "Gable with two windows, balcony on the round bay, white chimney, wall of pale blocks, ivy bank",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Brick house at the back: two floors, outside stair, balcony on thin posts",
            known: Known::Seen,
            from: "Photo of the county assessor of 2019",
        },
        Evidence {
            what: "Dark roof with a flat top",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 43 feet, brick house of 46 by 32 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The arches between the piers are drawn as a deep beam",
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
    also: &[Vec2::new(-816.0, 566.2)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-838.6, 570.2));

pub static HOME: Home = Home {
    at: [-855.02, 565.80, 74.0],
    floor: 38.67,
    coat: Coat {
        wall: C(0x8f9094),
        boards: None,
        base: C(0x86878a),
        trim: C(0xf0eee9),
        shutter: C(0x2a302e),
        roof: C(0x54575c),
        door: C(0xefece4),
    },
    parts: &[
        Part::new(
            [2.2, 4.5, 15.6, 22.6],
            8.2,
            0.35,
            Crown::Deck([6.4, 9.0, 11.8, 18.0], 11.9),
        ),
        Part::new([4.3, 22.6, 9.8, 28.2], 7.1, 0.35, Crown::Shed(On::Front(0.0), 8.5)),
        Part::new([2.2, 22.6, 4.3, 28.0], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([9.8, 24.0, 13.0, 28.4], 4.0, 0.12, Crown::Flat(0.0)),
        Part::new([4.53, 28.67, 15.25, 43.82], 5.2, 0.35, Crown::Hip(7.4)).ink(C(0x8a4a3c)),
        Part::new([5.9, 4.3, 12.1, 10.0], 8.1, 0.5, Crown::Deep(11.4)).on(7.7),
        Part::new([2.2, 0.0, 2.65, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([3.7, 0.0, 4.15, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([5.2, 0.0, 5.65, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([6.7, 0.0, 7.15, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([8.2, 0.0, 8.65, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([9.7, 0.0, 10.15, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([11.2, 0.0, 11.65, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([12.7, 0.0, 13.15, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
        Part::new([14.2, 0.0, 14.65, 0.25], 4.95, 0.02, Crown::Flat(0.0)).on(4.5),
    ],
    turrets: &[Turret {
        middle: [9.0, 4.6],
        r: 2.6,
        sides: 14,
        from: Some(4.25),
        eaves: 7.5,
        peak: 7.5,
        windows: &[
            (0, [5.0, 6.9]),
            (1, [5.0, 6.9]),
            (2, [5.0, 6.9]),
            (12, [5.0, 6.9]),
            (13, [5.0, 6.9]),
        ],
    }],
    walls: &[
        (On::Front(4.5), &[hole(Kind::Glazed, &[8.8], 0.48, [0.0, 2.15])]),
        (
            On::Back(22.6),
            &[
                sash(&[11.25, 14.15], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.2, 11.25, 14.15], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.2),
            &[
                sash(&[6.01, 9.03, 12.04, 15.06, 18.08, 21.09], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.01, 9.03, 12.04, 15.06, 18.08, 21.09], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(15.6),
            &[
                sash(&[6.01, 9.03, 12.04, 15.06, 18.08, 21.09], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.01, 9.03, 12.04, 15.06, 18.08, 21.09], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(28.2),
            &[
                sash(&[5.67, 8.43], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[5.67, 8.43], 0.46, [4.3, 6.25]).panes([1, 1]),
            ],
        ),
        (On::Left(4.3), &[sash(&[24.0, 26.8], 0.46, [4.3, 6.25]).panes([1, 1])]),
        (On::Right(9.8), &[sash(&[24.0, 26.8], 0.46, [4.3, 6.25]).panes([1, 1])]),
        (On::Back(28.0), &[sash(&[3.25], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(2.2),
            &[sash(&[23.95, 26.65], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(24.0), &[sash(&[11.4], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(13.0), &[sash(&[26.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Front(28.67),
            &[
                sash(&[5.83, 8.43, 14.09], 0.42, [0.65, 2.2]).panes([1, 1]),
                sash(&[5.83, 8.43, 14.09], 0.42, [3.35, 4.75]).panes([1, 1]),
            ],
        ),
        (
            On::Back(43.82),
            &[
                hole(Kind::Glazed, &[9.89], 0.45, [0.0, 2.1]),
                sash(&[6.32, 13.46], 0.42, [0.65, 2.2]).panes([1, 1]),
                sash(&[6.32, 9.89, 13.46], 0.42, [3.35, 4.75]).panes([1, 1]),
            ],
        ),
        (
            On::Left(4.53),
            &[
                sash(&[30.19, 33.22, 36.25, 39.27, 42.3], 0.42, [0.65, 2.2]).panes([1, 1]),
                sash(&[30.19, 33.22, 36.25, 39.27, 42.3], 0.42, [3.35, 4.75]).panes([1, 1]),
            ],
        ),
        (
            On::Right(15.25),
            &[
                sash(&[30.19, 33.22, 36.25, 39.27, 42.3], 0.42, [0.65, 2.2]).panes([1, 1]),
                sash(&[30.19, 33.22, 36.25, 39.27, 42.3], 0.42, [3.35, 4.75]).panes([1, 1]),
            ],
        ),
        (
            On::Front(4.5),
            &[
                sash(&[4.6, 6.3, 11.5, 13.4], 0.5, [0.5, 2.6]).panes([1, 1]),
                sash(&[3.8, 13.9], 0.5, [5.0, 7.0]).panes([1, 1]),
            ],
        ),
        (On::Front(4.3), &[sash(&[8.4, 9.6], 0.4, [8.5, 9.9]).panes([1, 1])]),
    ],
    porches: &[
        Porch {
            deck: [2.2, 0.0, 15.4, 4.5],
            y: [-0.06, 3.2],
            beam: 1.0,
            over: 0.35,
            roof: Crown::Flat(0.35),
            post: Post::Brick(0.3),
            posts: &[
                [2.5, 0.3],
                [6.7, 0.3],
                [10.9, 0.3],
                [15.1, 0.3],
                [2.5, 4.4],
                [15.1, 4.4],
            ],
            rails: &[
                &[[2.7, 0.3], [6.5, 0.3]],
                &[[11.1, 0.3], [14.9, 0.3]],
                &[[2.5, 0.5], [2.5, 4.2]],
                &[[15.1, 0.5], [15.1, 4.2]],
            ],
            steps: &[([8.8, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.09, 43.82, 10.69, 44.92],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([9.89, 44.92], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.6, 12.4],
            half: [0.5, 0.4],
            top: 13.2,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [13.4, 16.6],
            half: [0.5, 0.4],
            top: 13.0,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[8.8, -1.5], [8.8, -4.9]], 2.2)],
        shrubs: &[([3.3, -2.2], 0.5, 1.6, Mat::DarkLeaf)],
        lot: &[[-811.3, 553.0], [-857.4, 566.1], [-853.0, 582.4], [-806.9, 568.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
