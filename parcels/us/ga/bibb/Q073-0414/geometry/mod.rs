//! 797 College Street: a red brick house with one tall floor that is an office now. Its front is a half round of six white columns under a cornice with blocks and a roof like a cone, with a white door frame in the middle.
//!
//! Sources are in `notes/college-street-756-826.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0414"],
    address: "797 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Half round of columns, cornice with blocks, brick, white door frame with its gable, a window at each side, pale steps with iron rails, corner piers",
            known: Known::Seen,
            from: "Photo of the county assessor of 2021",
        },
        Evidence {
            what: "Low brick wall at the sidewalk, walk, steps, clipped hedge",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Gray hipped roof, half round front",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 40 feet, low parts behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "The three sides that no photo shows, and how the rooms join",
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

crate::home_detail!(Vec2::new(-925.6, 974.8));

pub static HOME: Home = Home {
    at: [-916.03, 986.66, -62.8],
    floor: 36.59,
    coat: Coat {
        wall: C(0x9c4638),
        boards: None,
        base: C(0xcfccc4),
        trim: C(0xf3f3ef),
        shutter: C(0x2a302e),
        roof: C(0x74777c),
        door: C(0x2b2522),
    },
    parts: &[
        Part::new([0.25, 4.5, 12.4, 22.7], 5.6, 0.35, Crown::Hip(9.3)),
        Part::new([0.25, 22.7, 5.7, 26.4], 5.5, 0.35, Crown::Deep(7.0)),
        Part::new([5.7, 22.7, 8.2, 27.2], 2.3, 0.12, Crown::Flat(0.0)),
        Part::new([8.2, 22.7, 10.4, 25.0], 3.8, 0.12, Crown::Flat(0.0)),
        Part::new([0.1, 4.3, 0.75, 4.95], 5.45, 0.03, Crown::Flat(0.0)).ink(C(0xf3f3ef)),
        Part::new([11.9, 4.3, 12.55, 4.95], 5.45, 0.03, Crown::Flat(0.0)).ink(C(0xf3f3ef)),
    ],
    turrets: &[Turret {
        middle: [6.3, 4.5],
        r: 5.55,
        sides: 28,
        from: Some(5.0),
        eaves: 5.75,
        peak: 8.1,
        windows: &[],
    }],
    lumps: &[
        ([5.45, 4.36, 5.7, 4.5], -0.05, 2.7, C(0xf3f3ef)),
        ([6.9, 4.36, 7.15, 4.5], -0.05, 2.7, C(0xf3f3ef)),
        ([5.3, 4.3, 7.3, 4.5], 2.7, 3.15, C(0xf3f3ef)),
    ],
    walls: &[
        (On::Front(4.5), &[hole(Kind::Glazed, &[6.3], 0.48, [0.0, 2.15])]),
        (On::Back(22.7), &[sash(&[11.42], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Left(0.25),
            &[sash(&[6.02, 9.05, 12.08, 15.12, 18.15, 21.18], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(12.4),
            &[sash(&[6.02, 9.05, 12.08, 15.12, 18.15, 21.18], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Back(26.4), &[sash(&[1.61, 4.34], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(0.25), &[sash(&[24.55], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Back(27.2), &[hole(Kind::Glazed, &[6.95], 0.45, [0.0, 2.1])]),
        (On::Right(8.2), &[sash(&[26.05], 0.42, [0.65, 1.95]).panes([1, 1])]),
        (On::Back(25.0), &[sash(&[9.3], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Right(10.4), &[sash(&[23.85], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(4.5), &[sash(&[2.7, 9.9], 0.55, [0.7, 3.0]).panes([1, 1])]),
    ],
    porches: &[
        Porch {
            deck: [6.15, 27.2, 7.75, 28.3],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.95, 28.3], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [1.4, 2.7, 11.2, 4.5],
            y: [-0.06, 5.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Corinthian(0.26),
            posts: &[[1.54, 2.95], [11.06, 2.95]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [2.9, 0.9, 9.7, 2.7],
            y: [-0.06, 5.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Corinthian(0.26),
            posts: &[[2.7, 1.03], [9.9, 1.03]],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [4.4, -0.7, 8.2, 0.9],
            y: [-0.06, 5.0],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Corinthian(0.26),
            posts: &[[4.75, -0.26], [7.85, -0.26]],
            steps: &[([6.3, -0.7], On::Front(0.0), 2.6, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[
            (Mat::Stone, &[[6.3, 3.0], [6.3, -8.9]], 1.4),
            (Mat::Concrete, &[[6.3, -1.9], [6.3, -7.0]], 1.8),
        ],
        shrubs: &[
            ([11.9, 1.6], 1.4, 2.2, Mat::DarkLeaf),
            ([13.0, 0.2], 1.3, 1.9, Mat::DarkLeaf),
        ],
        trees: &[[-942.0, 960.0, 4.5, 18.3]],
        lot: &[[-908.0, 976.8], [-948.3, 955.2], [-953.9, 966.9], [-913.1, 988.1]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
