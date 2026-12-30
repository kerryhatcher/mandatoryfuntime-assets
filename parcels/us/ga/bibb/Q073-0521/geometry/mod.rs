//! 730 College Street: the Joseph Neel House, a Tudor house of 1910 by Neel Reid: dark red brick between two gabled wings, one of them half-timbered, three arches to a porch under a terrace, and three little dormers over them.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0521"],
    address: "730 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, two gabled wings, timbered gable, three arches, terrace with a brick parapet, three dormers, groups of tall windows, brick walls at both sides, stone steps, post lamp",
            known: Known::Seen,
            from: "Photo of the county assessor of 2024",
        },
        Evidence {
            what: "Row of gables at the back, white flat roof, curved drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Porch between two terraces, low parts behind",
            known: Known::Measured,
            from: "Sketch with lengths in the county assessor's record",
        },
        Evidence {
            what: "Its architect and year",
            known: Known::Seen,
            from: "Plans of the design review board of 2023",
        },
        Evidence {
            what: "The arches between the piers are drawn as a deep beam. Trees hide the southern half from the lidar, so it mirrors the northern half",
            known: Known::Guess,
            from: "",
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

crate::home_detail!(Vec2::new(-801.5, 881.3));

pub static HOME: Home = Home {
    at: [-806.34, 865.75, 116.3],
    floor: 40.91,
    coat: Coat {
        wall: C(0x7f4b3d),
        boards: None,
        base: C(0x6d3f34),
        trim: C(0xf0ebdf),
        shutter: C(0x2a302e),
        roof: C(0x4e4644),
        door: C(0x3a2620),
    },
    parts: &[
        Part::new([1.0, 3.9, 21.8, 14.2], 7.4, 0.35, Crown::Wide(10.3)),
        Part::new([1.0, 14.2, 21.8, 17.6], 7.4, 0.12, Crown::Flat(0.0)),
        Part::new([9.4, 18.9, 18.4, 24.4], 3.5, 0.12, Crown::Flat(0.0)),
        Part::new([1.0, 2.9, 6.6, 9.6], 7.4, 0.3, Crown::Deep(11.0)),
        Part::new([16.6, 2.9, 22.2, 9.6], 7.4, 0.02, Crown::Bare),
        Part::new([16.6, 2.9, 22.2, 9.6], 7.45, 0.5, Crown::Deep(11.0))
            .on(7.4)
            .ink(C(0xece5d6)),
        Part::new([2.0, 10.0, 7.0, 18.8], 7.45, 0.35, Crown::Deep(10.1)).on(7.3),
        Part::new([7.4, 10.0, 11.8, 18.8], 7.45, 0.35, Crown::Deep(10.1)).on(7.3),
        Part::new([13.4, 10.0, 18.4, 18.8], 7.45, 0.35, Crown::Deep(10.1)).on(7.3),
        Part::new([2.0, 17.6, 18.4, 18.8], 7.4, 0.02, Crown::Bare),
        Part::new([7.65, 5.4, 9.15, 8.4], 9.2, 0.25, Crown::Deep(9.9)).on(7.9),
        Part::new([10.85, 5.4, 12.35, 8.4], 9.2, 0.25, Crown::Deep(9.9)).on(7.9),
        Part::new([14.05, 5.4, 15.55, 8.4], 9.2, 0.25, Crown::Deep(9.9)).on(7.9),
        Part::new([6.7, 0.0, 16.5, 0.3], 4.95, 0.03, Crown::Flat(0.0)).on(4.15),
        Part::new([6.7, 0.3, 7.0, 2.9], 4.95, 0.03, Crown::Flat(0.0)).on(4.15),
        Part::new([16.2, 0.3, 16.5, 2.9], 4.95, 0.03, Crown::Flat(0.0)).on(4.15),
    ],
    skins: &[
        Skin(On::Front(2.9), [16.7, 22.1], [7.33, 7.51], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [17.15, 17.29], [7.45, 7.94], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [17.77, 17.91], [7.45, 8.73], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [18.4, 18.54], [7.45, 9.52], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [19.02, 19.16], [7.45, 10.31], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [19.64, 19.78], [7.45, 10.31], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [20.26, 20.4], [7.45, 9.52], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [20.89, 21.03], [7.45, 8.73], 0.04, C(0x3a2c26)),
        Skin(On::Front(2.9), [21.51, 21.65], [7.45, 7.94], 0.04, C(0x3a2c26)),
    ],
    walls: &[
        (On::Front(3.9), &[hole(Kind::Glazed, &[11.6], 0.48, [0.0, 2.15])]),
        (
            On::Left(1.0),
            &[
                sash(&[5.62, 9.05, 12.48], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[5.62, 9.05, 12.48], 0.46, [4.45, 6.4]).panes([3, 4]),
                sash(&[9.05], 0.36, [7.75, 8.85]).panes([3, 4]),
            ],
        ),
        (On::Right(21.8), &[sash(&[9.05], 0.36, [7.75, 8.85]).panes([3, 4])]),
        (
            On::Left(1.0),
            &[
                sash(&[15.9], 0.46, [0.65, 2.75]).panes([3, 4]),
                sash(&[15.9], 0.46, [4.45, 6.4]).panes([3, 4]),
            ],
        ),
        (
            On::Back(24.4),
            &[
                hole(Kind::Glazed, &[13.9], 0.45, [0.0, 2.1]),
                sash(&[10.9, 16.9], 0.46, [0.65, 2.75]).panes([3, 4]),
            ],
        ),
        (
            On::Left(9.4),
            &[sash(&[20.27, 23.02], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Right(18.4),
            &[sash(&[20.27, 23.02], 0.46, [0.65, 2.75]).panes([3, 4])],
        ),
        (
            On::Right(22.2),
            &[
                sash(&[4.4, 7.6], 0.45, [0.6, 2.7]).panes([3, 4]),
                sash(&[4.4, 7.6], 0.45, [4.7, 6.6]).panes([3, 4]),
            ],
        ),
        (
            On::Right(21.8),
            &[
                sash(&[11.4, 15.4], 0.45, [0.6, 2.7]).panes([3, 4]),
                sash(&[11.4, 15.4], 0.45, [4.7, 6.6]).panes([3, 4]),
            ],
        ),
        (
            On::Back(18.8),
            &[
                sash(&[3.4, 5.6, 8.4], 0.45, [0.6, 2.7]).panes([3, 4]),
                sash(&[3.4, 5.6, 8.4, 10.8, 14.6, 17.2], 0.45, [4.7, 6.6]).panes([3, 4]),
            ],
        ),
        (
            On::Front(3.9),
            &[
                sash(&[8.3, 14.9], 0.7, [0.4, 2.7]).panes([3, 4]),
                sash(&[10.4, 11.2, 12.0, 12.8], 0.36, [4.9, 6.6]).panes([3, 3]),
                sash(&[8.1, 15.1], 0.45, [4.9, 6.6]).panes([3, 3]),
            ],
        ),
        (
            On::Front(2.9),
            &[
                sash(&[2.7, 3.6, 4.5, 5.4, 18.0, 18.9, 19.8, 20.7], 0.4, [0.6, 2.9]).panes([3, 4]),
                sash(&[2.9, 3.8, 4.7, 18.5, 19.4, 20.3], 0.4, [4.7, 6.6]).panes([3, 4]),
                sash(&[3.8], 0.4, [8.1, 9.1]).panes([2, 3]),
            ],
        ),
        (
            On::Front(5.4),
            &[sash(&[8.4, 11.6, 14.8], 0.42, [8.45, 9.15]).panes([4, 3])],
        ),
    ],
    porches: &[
        Porch {
            deck: [6.7, 0.0, 16.5, 3.9],
            y: [-0.06, 3.0],
            beam: 1.2,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Brick(0.45),
            posts: &[
                [7.0, 0.3],
                [10.07, 0.3],
                [13.13, 0.3],
                [16.2, 0.3],
                [7.0, 3.8],
                [16.2, 3.8],
            ],
            steps: &[([11.6, 0.0], On::Front(0.0), 1.8, Mat::Stone)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [13.1, 24.4, 14.7, 25.5],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([13.9, 25.5], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    stacks: &[
        Stack {
            at: [1.6, 11.4],
            half: [0.5, 0.4],
            top: 12.6,
            ink: C(0x8a4a38),
        },
        Stack {
            at: [12.2, 13.4],
            half: [0.5, 0.4],
            top: 12.2,
            ink: C(0x8a4a38),
        },
    ],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [10.72, -19.98],
                [1.1, -9.11],
                [-5.2, 1.16],
                [-7.92, 14.32],
                [-5.64, 23.25],
                [5.59, 36.62],
                [9.69, 31.95],
                [1.05, 20.99],
                [-3.27, 13.27],
                [-1.98, 2.75],
                [3.8, -6.66],
                [13.23, -17.62],
            ],
        )],
        paths: &[(Mat::Stone, &[[11.6, -1.5], [11.6, -20.7]], 2.6)],
        shrubs: &[
            ([5.5, 0.0], 0.5, 1.13, Mat::DarkLeaf),
            ([5.5, -1.1], 0.5, 0.93, Mat::DarkLeaf),
            ([16.5, -1.1], 0.5, 1.24, Mat::DarkLeaf),
            ([18.7, 1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([19.8, -1.1], 0.5, 1.15, Mat::DarkLeaf),
            ([4.4, 1.1], 0.5, 1.6, Mat::DarkLeaf),
            ([6.6, -1.1], 0.5, 0.98, Mat::DarkLeaf),
            ([7.7, -1.1], 0.5, 1.02, Mat::DarkLeaf),
            ([8.8, -1.1], 0.5, 1.08, Mat::DarkLeaf),
        ],
        trees: &[
            [-811.5, 891.5, 5.0, 29.4],
            [-807.5, 893.0, 5.6, 29.6],
            [-823.5, 876.0, 7.0, 29.0],
            [-821.5, 882.0, 7.0, 28.1],
            [-825.0, 872.0, 7.0, 22.9],
            [-768.0, 902.5, 6.0, 11.5],
            [-775.0, 901.0, 7.0, 9.4],
            [-811.0, 866.0, 2.0, 9.0],
            [-792.0, 881.0, 2.0, 9.4],
            [-789.0, 894.0, 2.0, 6.4],
            [-806.5, 868.0, 3.5, 4.1],
        ],
        lot: &[
            [-807.0, 860.0],
            [-828.0, 862.5],
            [-831.1, 880.9],
            [-799.9, 900.2],
            [-763.7, 905.4],
            [-768.1, 888.0],
            [-778.6, 851.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
