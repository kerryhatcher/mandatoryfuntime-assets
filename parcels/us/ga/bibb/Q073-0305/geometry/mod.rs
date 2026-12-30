//! 635 Orange Street: a big gray wooden house of 1880 with white trim: a half round front of tall white columns from the ground to the roof, curved white steps, an iron balcony over the blue front door, and a wing at each side.
//!
//! Sources are in `notes/orange-street-518-743.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0305"],
    address: "635 Orange St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Gray boards, columns with scrolls, cornice with small blocks, blue double door under a dark pane, iron balcony, curved steps, flight of concrete steps with a rail in its middle, shrubs",
            known: Known::Seen,
            from: "Photo of the county assessor of 2026",
        },
        Evidence {
            what: "Wings with two windows over three, half round ornament, small pediment on the roof, clipped hedges, stone wall, lawn",
            known: Known::Seen,
            from: "Street View of 2023, looked at only",
        },
        Evidence {
            what: "Hipped roof, flat dark roof behind, chimneys, drive and gravel yard, hedge",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Front of 71 feet, half round porch of 35 feet, part behind of 46 by 29 feet",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Walls and roofs, 1.2 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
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

crate::home_detail!(Vec2::new(-746.6, 655.5));

pub static HOME: Home = Home {
    at: [-733.94, 662.29, -104.7],
    floor: 36.69,
    coat: Coat {
        wall: C(0x8b9094),
        boards: Some(0.14),
        base: C(0xe6e5e0),
        trim: C(0xf4f4f1),
        shutter: C(0x2a302e),
        roof: C(0x5e6266),
        door: C(0x3d5a7c),
    },
    parts: &[
        Part::new([-1.0, 3.2, 21.4, 12.0], 7.68, 0.02, Crown::Bare),
        Part::new([-1.0, 0.2, 4.9, 3.2], 7.68, 0.02, Crown::Bare),
        Part::new([15.5, 0.2, 21.4, 3.2], 7.68, 0.02, Crown::Bare),
        Part::new([-1.0, 0.2, 21.4, 12.0], 7.7, 0.35, Crown::Hip(10.5)).on(7.3),
        Part::new([5.2, 12.0, 16.4, 24.9], 9.8, 0.12, Crown::Flat(0.0)),
        Part::new([2.2, 12.0, 5.2, 24.9], 7.6, 0.35, Crown::Shed(On::Right(0.0), 9.7)),
        Part::new([1.0, 12.0, 2.2, 17.3], 7.5, 0.12, Crown::Flat(0.0)),
        Part::new([9.3, 4.0, 11.5, 7.6], 8.6, 0.25, Crown::Deep(9.6)).on(8.2),
    ],
    turrets: &[Turret {
        middle: [10.2, 5.7],
        r: 7.0,
        sides: 40,
        from: Some(6.95),
        eaves: 7.7,
        peak: 7.75,
        windows: &[],
    }],
    lumps: &[
        ([0.2, 0.05, 3.7, 0.2], 2.85, 3.0, C(0xf4f4f1)),
        ([16.7, 0.05, 20.2, 0.2], 2.85, 3.0, C(0xf4f4f1)),
    ],
    walls: &[
        (On::Front(3.2), &[hole(Kind::Glazed, &[10.2], 0.48, [0.0, 2.15])]),
        (
            On::Back(12.0),
            &[
                sash(&[-0.1, 17.65, 20.15], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[-0.1, 17.65, 20.15], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(-1.0),
            &[
                sash(&[4.67, 7.6, 10.53], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.67, 7.6, 10.53], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(21.4),
            &[
                sash(&[4.67, 7.6, 10.53], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[4.67, 7.6, 10.53], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(-1.0),
            &[
                sash(&[1.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Right(4.9), &[sash(&[1.7], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Left(15.5), &[sash(&[1.7], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Right(21.4),
            &[
                sash(&[1.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(24.9),
            &[
                hole(Kind::Glazed, &[12.2], 0.45, [0.0, 2.1]),
                sash(&[6.6, 9.4, 15.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.6, 9.4, 12.2, 15.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(16.4),
            &[
                sash(&[13.61, 16.84, 20.06, 23.29], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[13.61, 16.84, 20.06, 23.29], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(24.9),
            &[
                sash(&[3.7], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[3.7], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(2.2),
            &[
                sash(&[19.12, 22.97], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[19.12, 22.97], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(1.0),
            &[
                sash(&[13.32, 15.98], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[13.32, 15.98], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(3.2),
            &[
                sash(&[6.1, 8.0, 12.4, 14.3], 0.45, [0.4, 2.9]).panes([1, 1]),
                sash(&[6.1, 8.0, 12.4, 14.3], 0.45, [4.5, 6.6]).panes([1, 1]),
                hole(Kind::Glazed, &[10.2], 0.6, [4.2, 6.5]),
            ],
        ),
        (
            On::Front(0.2),
            &[
                sash(&[0.8, 1.95, 3.1, 17.3, 18.45, 19.6], 0.5, [0.6, 2.7]).panes([1, 1]),
                sash(&[1.0, 2.9, 17.5, 19.4], 0.45, [4.5, 6.6]).panes([1, 1]),
            ],
        ),
        (On::Front(4.0), &[hole(Kind::Louvre, &[10.4], 0.35, [8.7, 9.1])]),
    ],
    porches: &[
        Porch {
            deck: [4.9, 0.2, 15.5, 3.2],
            y: [-0.06, 7.3],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Bare,
            post: Post::Corinthian(0.3),
            posts: &[[5.2, 0.5], [15.2, 0.5]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [11.4, 24.9, 13.0, 26.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([12.2, 26.0], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [6.4, -1.0, 14.0, 0.18],
            y: [-0.06, 6.95],
            beam: 0.0,
            over: 0.25,
            roof: Crown::Bare,
            post: Post::Corinthian(0.3),
            posts: &[[6.95, 0.05], [8.65, -0.6], [11.75, -0.6], [13.45, 0.05]],
            steps: &[([10.2, -1.0], On::Front(0.0), 7.0, Mat::Stone)],
            floor: Mat::Stone,
            ..Porch::EMPTY
        },
        Porch {
            deck: [9.0, 2.3, 11.4, 3.2],
            y: [3.95, 6.9],
            beam: 0.0,
            over: 0.25,
            roof: Crown::Bare,
            rails: &[&[[9.1, 3.1], [9.1, 2.4], [11.3, 2.4], [11.3, 3.1]]],
            floor: Mat::Trim,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [4.8, 5.6],
            half: [0.5, 0.4],
            top: 11.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [5.6, 15.4],
            half: [0.5, 0.4],
            top: 11.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[
            (
                Mat::Concrete,
                &[[-4.6, -13.0], [-2.0, -13.0], [-2.0, 26.0], [-4.6, 26.0]],
            ),
            (Mat::Dirt, &[[-3.6, 26.0], [18.0, 26.0], [18.0, 39.5], [-3.6, 39.5]]),
        ],
        paths: &[(Mat::Concrete, &[[10.2, -3.4], [10.2, -11.5]], 2.0)],
        shrubs: &[
            ([6.4, -3.6], 0.9, 1.4, Mat::DarkLeaf),
            ([14.2, -3.6], 0.9, 1.5, Mat::DarkLeaf),
            ([16.6, -2.8], 1.0, 1.6, Mat::DarkLeaf),
            ([2.0, -1.2], 0.7, 0.8, Mat::DarkLeaf),
            ([18.6, -1.2], 0.7, 0.8, Mat::DarkLeaf),
        ],
        hedges: &[
            (&[[0.4, -11.0], [8.6, -11.0]], 1.4, 1.4),
            (&[[11.8, -11.0], [20.4, -11.0]], 1.4, 1.4),
            (&[[1.6, 18.5], [1.6, 24.0]], 1.3, 1.6),
        ],
        trees: &[
            [-768.9, 652.5, 3.5, 11.2],
            [-738.5, 640.0, 2.0, 5.6],
            [-732.0, 648.5, 2.5, 5.0],
            [-730.0, 657.0, 3.0, 4.5],
            [-731.0, 653.5, 2.0, 4.6],
        ],
        lot: &[
            [-731.3, 637.4],
            [-779.8, 651.7],
            [-779.0, 654.5],
            [-775.4, 665.4],
            [-772.5, 676.4],
            [-765.5, 675.6],
            [-723.5, 663.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
