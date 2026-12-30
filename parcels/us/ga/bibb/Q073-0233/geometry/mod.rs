//! 589 College Street: a large white house of 1896 with a porch right across its front that bows out over broad stone steps, with an iron rail on its roof, a gable with a carved fan, and a window of diamond panes.
//!
//! Sources are in `notes/college-street-406-676.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0233"],
    address: "589 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Boards, bowed porch with tall capitals and turned rail, iron rail above, door to the balcony, gable with its fan, small dormer, stone steps, big clipped shrubs; garage, small house in the yard",
            known: Known::Seen,
            from: "Photo of the county assessor of 2023",
        },
        Evidence {
            what: "Diamond panes, iron fence with its gate, brick at the end of the drive",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Pale roof of the porch, terrace, low roofs behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch and bays",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Small house in the yard, on the line to the next lot: 14 by 20 feet, door between two windows and three steps toward the lawn, gable to the street",
            known: Known::Seen,
            from: "Photo of the county assessor of 2023 and the assessor's record; its place is from the county map",
        },
        Evidence {
            what: "Height of the small house in the yard: trees hide it from the lidar",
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
    also: &[Vec2::new(-956.8, 608.1)],
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-904.1, 595.0));

pub static HOME: Home = Home {
    at: [-891.36, 599.52, -104.2],
    floor: 37.28,
    coat: Coat {
        wall: C(0xe9eaea),
        boards: Some(0.14),
        base: C(0xbab6ac),
        trim: C(0xf6f5f1),
        shutter: C(0x2a302e),
        roof: C(0x8b8279),
        door: C(0x4a3428),
    },
    parts: &[
        Part::new([0.9, 4.6, 13.6, 19.2], 8.0, 0.35, Crown::Hip(11.8)),
        Part::new([6.8, 19.2, 13.8, 23.5], 7.9, 0.35, Crown::Deep(8.9)),
        Part::new([2.4, 19.2, 6.8, 23.5], 4.6, 0.12, Crown::Flat(0.0)),
        Part::new([0.9, 23.5, 13.8, 29.6], 3.9, 0.35, Crown::Shed(On::Front(0.0), 5.0)),
        Part::new([-0.5, 10.4, 0.9, 14.4], 8.0, 0.02, Crown::Bare),
        Part::new([13.6, 10.4, 15.1, 14.4], 8.0, 0.02, Crown::Bare),
        Part::new([2.46, 56.84, 14.68, 70.51], 2.2, 0.35, Crown::Hip(5.6)),
        Part::new([19.3, 39.3, 23.6, 45.4], 2.3, 0.35, Crown::Deep(3.8)),
        Part::new([8.5, 4.4, 13.4, 11.0], 8.0, 0.6, Crown::Deep(10.6)).on(7.6),
        Part::new([-0.5, 10.4, 15.1, 14.4], 8.0, 0.4, Crown::Wide(10.5)).on(7.6),
        Part::new([6.4, 5.2, 7.6, 8.0], 10.1, 0.2, Crown::Deep(10.8)).on(8.2),
    ],
    turrets: &[Turret {
        middle: [6.8, 3.2],
        r: 4.95,
        sides: 32,
        from: Some(3.7),
        eaves: 4.42,
        peak: 4.4,
        windows: &[],
    }],
    walls: &[
        (On::Front(4.6), &[hole(Kind::Glazed, &[6.8], 0.48, [0.0, 2.15])]),
        (
            On::Back(19.2),
            &[
                sash(&[1.6], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[1.6], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.9),
            &[
                sash(&[6.0, 8.8, 15.6, 18.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[15.6, 18.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(13.6),
            &[
                sash(&[6.0, 8.8, 15.6, 18.0], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[6.0, 8.8, 15.6, 18.0], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(13.8),
            &[
                sash(&[21.35], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[21.35], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (On::Left(2.4), &[sash(&[21.35], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (On::Front(23.5), &[sash(&[1.6], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Back(29.6),
            &[
                hole(Kind::Glazed, &[8.96], 0.45, [0.0, 2.1]),
                sash(&[2.51, 5.74, 12.19], 0.46, [0.65, 2.75]).panes([1, 1]),
            ],
        ),
        (
            On::Left(0.9),
            &[sash(&[25.02, 28.08], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (
            On::Right(13.8),
            &[sash(&[25.02, 28.08], 0.46, [0.65, 2.75]).panes([1, 1])],
        ),
        (On::Front(10.4), &[sash(&[0.2], 0.46, [0.65, 2.75]).panes([1, 1])]),
        (
            On::Back(14.4),
            &[
                sash(&[0.2], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[0.2], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Left(-0.5),
            &[
                sash(&[12.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(10.4),
            &[
                sash(&[14.35], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[14.35], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Back(14.4),
            &[
                sash(&[14.35], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[14.35], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Right(15.1),
            &[
                sash(&[12.4], 0.46, [0.65, 2.75]).panes([1, 1]),
                sash(&[12.4], 0.46, [4.5, 6.45]).panes([1, 1]),
            ],
        ),
        (
            On::Front(56.84),
            &[
                hole(Kind::Garage, &[4.5], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[8.57], 1.25, [-0.65, 1.5]),
                hole(Kind::Garage, &[12.64], 1.25, [-0.65, 1.5]),
            ],
        ),
        (
            On::Left(19.3),
            &[
                hole(Kind::Door, &[43.1], 0.45, [-0.7, 1.35]),
                sash(&[41.2, 44.5], 0.42, [0.0, 1.45]).panes([3, 4]),
            ],
        ),
        (On::Front(39.3), &[hole(Kind::Louvre, &[21.45], 0.18, [2.75, 3.2])]),
        (
            On::Front(4.6),
            &[
                sash(&[2.8, 4.7, 9.4, 11.8], 0.5, [0.25, 2.8]).panes([1, 1]),
                sash(&[2.6, 3.4, 4.2], 0.34, [5.0, 7.0]).panes([5, 6]),
                hole(Kind::Glazed, &[6.6], 0.46, [4.5, 6.7]),
                sash(&[10.2, 11.7], 0.44, [4.9, 6.9]).panes([1, 1]),
            ],
        ),
        (On::Front(4.4), &[hole(Kind::Louvre, &[10.95], 0.42, [8.7, 9.3])]),
        (On::Front(5.2), &[sash(&[7.0], 0.34, [9.2, 10.0]).panes([1, 1])]),
    ],
    porches: &[
        Porch {
            deck: [3.6, -0.7, 10.0, 1.3],
            y: [-0.06, 4.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[
                [3.9, -0.4],
                [5.75, -0.4],
                [7.85, -0.4],
                [9.7, -0.4],
                [3.9, 1.2],
                [9.7, 1.2],
            ],
            rails: &[
                &[[4.1, -0.4], [5.55, -0.4]],
                &[[8.05, -0.4], [9.5, -0.4]],
                &[[3.9, -0.2], [3.9, 1.0]],
                &[[9.7, -0.2], [9.7, 1.0]],
            ],
            crest: &[&[[3.75, 1.2], [3.75, -0.55], [9.85, -0.55], [9.85, 1.2]]],
            steps: &[([6.8, -0.7], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.7, 1.3, 16.8, 4.6],
            y: [-0.06, 4.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[
                [-0.4, 1.6],
                [3.62, 1.6],
                [10.06, 1.6],
                [13.28, 1.6],
                [16.5, 1.6],
                [-0.4, 4.5],
                [16.5, 4.5],
                [13.68, 4.3],
            ],
            rails: &[
                &[[-0.2, 1.6], [3.42, 1.6]],
                &[[10.26, 1.6], [13.08, 1.6]],
                &[[13.48, 1.6], [16.3, 1.6]],
                &[[-0.4, 1.8], [-0.4, 4.3]],
                &[[16.5, 1.8], [16.5, 4.3]],
                &[[13.88, 4.3], [16.3, 4.3]],
            ],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [-0.7, 4.6, 0.9, 10.4],
            y: [-0.06, 4.05],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Corinthian(0.17),
            posts: &[[-0.4, 4.9], [-0.4, 7.6], [-0.4, 10.3]],
            rails: &[&[[-0.4, 5.1], [-0.4, 7.4]], &[[-0.4, 7.8], [-0.4, 10.1]]],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [8.16, 29.6, 9.76, 30.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.96, 30.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [18.5, 42.3, 19.3, 43.9],
            y: [-0.76, 1.7],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([18.5, 43.1], On::Left(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [2.4, 14.6],
            half: [0.5, 0.4],
            top: 12.4,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [14.0, 12.4],
            half: [0.5, 0.4],
            top: 12.5,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paths: &[(Mat::Stone, &[[6.8, -2.2], [6.8, -9.59]], 2.0)],
        shrubs: &[
            ([2.4, -0.6], 1.5, 1.5, Mat::DarkLeaf),
            ([-0.2, -0.3], 1.3, 1.4, Mat::DarkLeaf),
            ([11.8, -0.5], 1.4, 1.4, Mat::DarkLeaf),
            ([14.4, -0.3], 1.2, 1.3, Mat::DarkLeaf),
        ],
        trees: &[
            [-930.0, 591.0, 6.0, 20.8],
            [-948.0, 598.5, 2.5, 20.2],
            [-931.5, 605.5, 3.0, 20.4],
            [-933.5, 592.5, 3.0, 20.8],
            [-926.5, 609.5, 3.5, 19.1],
            [-929.5, 600.5, 3.0, 18.2],
            [-889.5, 582.0, 7.0, 16.2],
            [-896.0, 582.5, 4.3, 13.7],
            [-900.5, 581.5, 2.5, 13.1],
            [-912.0, 614.0, 2.0, 10.3],
            [-940.5, 621.0, 5.5, 6.4],
            [-901.0, 610.5, 3.0, 5.8],
            [-883.0, 598.0, 4.0, 5.2],
            [-884.0, 602.0, 3.5, 4.6],
            [-928.0, 618.0, 5.0, 3.3],
            [-931.5, 618.5, 2.5, 3.3],
        ],
        lot: &[[-887.9, 575.6], [-961.0, 595.7], [-952.9, 625.3], [-879.7, 606.0]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
