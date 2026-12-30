//! 892 Cherry St: Temple Beth Israel, the synagogue of 1902 at the corner of Spring Street: a cream classical hall behind a front of columns, with a white dome on a drum of small windows, and flat-roofed wings behind.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0338"],
    address: "892 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Cream walls, columns, flat entablature and parapet, tall windows, low hipped roof, drum with its ring of windows, white dome, wing with arched and square windows",
            known: Known::Seen,
            from: "A picture of the district from above, looked at only",
        },
        Evidence {
            what: "Lawn with its walk, trimmed shrubs, covered entry at the back, car park",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "It was completed in 1902 and has one dome",
            known: Known::Seen,
            from: "Wikipedia, Temple Beth Israel (Macon, Georgia)",
        },
        Evidence {
            what: "The number of columns, the doors and the sides",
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

crate::home_detail!(Vec2::new(-482.8, 186.3));

pub static HOME: Home = Home {
    at: [-463.11, 159.70, 179.3],
    floor: 12.23,
    coat: Coat {
        wall: C(0xe9dfc4),
        boards: None,
        base: C(0xcfc6ae),
        trim: C(0xf5f1e4),
        shutter: C(0x2a302e),
        roof: C(0x5a4a3e),
        door: C(0x5a3a24),
    },
    parts: &[
        Part::new(
            [16.2, 4.4, 35.8, 24.7],
            7.6,
            0.5,
            Crown::Deck([25.0, 10.0, 28.6, 14.0], 10.4),
        ),
        Part::new([16.2, 24.7, 34.4, 43.2], 4.6, 0.12, Crown::Flat(0.0)),
        Part::new([0.0, 24.7, 16.2, 42.0], 3.3, 0.12, Crown::Flat(0.0)),
        Part::new([18.0, 0.4, 35.6, 4.5], 8.3, 0.06, Crown::Flat(0.0)).on(6.6),
    ],
    turrets: &[
        Turret {
            middle: [26.8, 12.0],
            r: 3.5,
            sides: 24,
            from: Some(8.6),
            eaves: 11.4,
            peak: 11.6,
            windows: &[
                (0, [10.1, 10.9]),
                (2, [10.1, 10.9]),
                (4, [10.1, 10.9]),
                (6, [10.1, 10.9]),
                (8, [10.1, 10.9]),
                (10, [10.1, 10.9]),
                (12, [10.1, 10.9]),
                (14, [10.1, 10.9]),
                (16, [10.1, 10.9]),
                (18, [10.1, 10.9]),
                (20, [10.1, 10.9]),
                (22, [10.1, 10.9]),
            ],
        },
        Turret {
            middle: [26.8, 12.0],
            r: 3.1,
            sides: 24,
            from: Some(11.4),
            eaves: 12.3,
            peak: 12.6,
            windows: &[],
        },
        Turret {
            middle: [26.8, 12.0],
            r: 2.3,
            sides: 24,
            from: Some(12.4),
            eaves: 13.0,
            peak: 13.9,
            windows: &[],
        },
    ],
    walls: &[
        (On::Front(4.4), &[hole(Kind::Glazed, &[26.8], 0.48, [0.0, 2.15])]),
        (On::Back(24.7), &[sash(&[35.1], 0.46, [0.65, 2.75])]),
        (
            On::Back(43.2),
            &[
                hole(Kind::Glazed, &[26.82], 0.45, [0.0, 2.1]),
                sash(&[17.72, 20.75, 23.78, 29.85, 32.88], 0.46, [0.65, 2.75]),
            ],
        ),
        (
            On::Right(34.4),
            &[sash(&[26.24, 29.32, 32.41, 35.49, 38.58, 41.66], 0.46, [0.65, 2.75])],
        ),
        (
            On::Front(24.7),
            &[sash(&[1.62, 4.86, 8.1, 11.34, 14.58], 0.46, [0.65, 2.55])],
        ),
        (
            On::Back(42.0),
            &[sash(&[1.62, 4.86, 8.1, 11.34, 14.58], 0.46, [0.65, 2.55])],
        ),
        (
            On::Left(0.0),
            &[sash(&[26.14, 29.02, 31.91, 34.79, 37.67, 40.56], 0.46, [0.65, 2.55])],
        ),
        (
            On::Front(4.4),
            &[
                hole(Kind::Entrance, &[22.6, 31.0], 0.6, [0.0, 2.5]),
                hole(Kind::Fixed([2, 4]), &[22.6, 26.8, 31.0], 0.6, [3.6, 5.6]),
            ],
        ),
        (
            On::Left(16.2),
            &[hole(Kind::Arched(2), &[7.6, 11.4, 15.2, 19.0, 22.4], 0.65, [1.4, 5.0])],
        ),
        (
            On::Right(35.8),
            &[hole(Kind::Arched(2), &[7.6, 11.4, 15.2, 19.0, 22.4], 0.65, [1.4, 5.0])],
        ),
    ],
    porches: &[
        Porch {
            deck: [26.02, 43.2, 27.62, 44.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([26.82, 44.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [18.0, 0.4, 35.6, 4.4],
            y: [-0.06, 6.1],
            beam: 0.6,
            over: 0.05,
            roof: Crown::Bare,
            post: Post::Corinthian(0.36),
            posts: &[
                [18.6, 1.0],
                [21.7, 1.0],
                [24.9, 1.0],
                [28.7, 1.0],
                [31.9, 1.0],
                [35.0, 1.0],
            ],
            steps: &[([26.8, 0.4], On::Front(0.0), 9.0, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.8, 42.0, 13.9, 47.6],
            y: [-0.6, 2.3],
            beam: 0.3,
            over: 0.1,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.12),
            posts: &[[11.1, 47.3], [13.6, 47.3], [11.1, 44.6], [13.6, 44.6]],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[26.8, 2.9], [26.8, -0.5]], 3.0)],
        shrubs: &[
            ([15.2, 6.0], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 8.4], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 10.8], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 13.2], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 15.6], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 18.0], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 20.4], 0.6, 1.0, Mat::DarkLeaf),
            ([15.2, 22.8], 0.6, 1.0, Mat::DarkLeaf),
        ],
        coolers: &[[10.2, 23.0]],
        trees: &[[-465.0, 178.5, 2.5, 6.1]],
        lot: &[
            [-463.7, 160.9],
            [-500.4, 160.7],
            [-500.2, 202.1],
            [-463.6, 201.7],
            [-463.9, 162.5],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
