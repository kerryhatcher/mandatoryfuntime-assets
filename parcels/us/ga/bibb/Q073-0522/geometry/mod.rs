//! 746 College Street: Father John Cuddy Hall, the middle school of Mount de Sales Academy, of 2014: two wings of red brick under low hipped roofs with a flat middle between them, and a cream gable with a cross over a great arched door.
//!
//! Sources are in `notes/college-street-626-746.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0522"],
    address: "746 College St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, cream gable and frieze, arched door, triple window, large windows in pairs, lamps",
            known: Known::Seen,
            from: "Photo of the county assessor of 2020",
        },
        Evidence {
            what: "Cross on the gable, bank with ivy, brick wall at the sidewalk",
            known: Known::Seen,
            from: "Street View of 2021, looked at only",
        },
        Evidence {
            what: "Hipped wings, flat roof with its machines and screens, canopy at the back",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "That this is Cuddy Hall: the only new building that the school names and that fits",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Walls and roofs, 1.3 m south of the outline in the county map",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Inside: only what the school says, no plan was found",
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

crate::home_detail!(Vec2::new(-818.6, 924.3));

pub static HOME: Home = Home {
    at: [-817.92, 895.22, 121.7],
    floor: 40.97,
    coat: Coat {
        wall: C(0x9b4836),
        boards: None,
        base: C(0xd9cdb4),
        trim: C(0xe8dec8),
        shutter: C(0x2a302e),
        roof: C(0x8b8b88),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.9, 3.2, 18.5, 28.4], 9.3, 0.35, Crown::Hip(12.8)).brackets(),
        Part::new([18.5, 3.2, 31.2, 28.4], 8.45, 0.12, Crown::Flat(0.0)),
        Part::new([31.2, 3.2, 49.0, 28.4], 9.3, 0.35, Crown::Hip(12.8)).brackets(),
        Part::new([20.4, 2.0, 28.8, 7.0], 9.5, 0.3, Crown::Deep(11.3)),
        Part::new([20.4, 24.6, 28.8, 29.6], 9.0, 0.3, Crown::Deep(11.2)),
        Part::new([19.9, 15.6, 29.3, 15.9], 10.9, 0.03, Crown::Flat(0.0))
            .on(8.4)
            .ink(C(0xc9c6bd)),
        Part::new([26.8, 11.3, 27.1, 15.6], 10.9, 0.03, Crown::Flat(0.0))
            .on(8.4)
            .ink(C(0xc9c6bd)),
        Part::new([26.8, 11.0, 30.0, 11.3], 10.9, 0.03, Crown::Flat(0.0))
            .on(8.4)
            .ink(C(0xc9c6bd)),
    ],
    skins: &[
        Skin(On::Front(2.0), [20.4, 28.8], [7.8, 9.5], 0.04, C(0xe8dec8)),
        Skin(On::Front(2.0), [22.4, 26.8], [9.5, 10.1], 0.04, C(0xe8dec8)),
        Skin(On::Front(3.2), [0.9, 18.5], [8.3, 9.3], 0.04, C(0xe8dec8)),
        Skin(On::Front(3.2), [31.2, 49.0], [8.3, 9.3], 0.04, C(0xe8dec8)),
        Skin(On::Front(3.2), [0.9, 20.4], [0.2, 0.5], 0.04, C(0xe8dec8)),
        Skin(On::Front(3.2), [28.8, 49.0], [0.2, 0.5], 0.04, C(0xe8dec8)),
    ],
    walls: &[
        (
            On::Left(0.9),
            &[
                sash(
                    &[4.78, 7.92, 11.07, 14.23, 17.38, 20.52, 23.67, 26.82],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 2]),
                sash(
                    &[4.78, 7.92, 11.07, 14.23, 17.38, 20.52, 23.67, 26.82],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([2, 2]),
            ],
        ),
        (
            On::Right(49.0),
            &[
                sash(
                    &[4.78, 7.92, 11.07, 14.23, 17.38, 20.52, 23.67, 26.82],
                    0.46,
                    [0.65, 2.75],
                )
                .panes([2, 2]),
                sash(
                    &[4.78, 7.92, 11.07, 14.23, 17.38, 20.52, 23.67, 26.82],
                    0.46,
                    [4.5, 6.45],
                )
                .panes([2, 2]),
            ],
        ),
        (
            On::Front(3.2),
            &[
                sash(
                    &[2.7, 5.0, 8.4, 10.7, 14.1, 16.4, 33.2, 35.5, 38.9, 41.2, 44.6, 46.9],
                    0.85,
                    [0.9, 3.1],
                )
                .panes([2, 2]),
                sash(
                    &[2.7, 5.0, 8.4, 10.7, 14.1, 16.4, 33.2, 35.5, 38.9, 41.2, 44.6, 46.9],
                    0.85,
                    [5.0, 7.2],
                )
                .panes([2, 2]),
            ],
        ),
        (
            On::Front(2.0),
            &[
                hole(Kind::Arched(5), &[24.6], 1.5, [-0.3, 3.0]),
                sash(&[23.0, 24.6, 26.2], 0.72, [4.9, 7.4]).panes([1, 2]),
            ],
        ),
        (
            On::Back(28.4),
            &[
                sash(
                    &[2.7, 5.0, 8.4, 10.7, 14.1, 16.4, 33.2, 35.5, 38.9, 41.2, 44.6, 46.9],
                    0.85,
                    [0.9, 3.1],
                )
                .panes([2, 2]),
                sash(
                    &[2.7, 5.0, 8.4, 10.7, 14.1, 16.4, 33.2, 35.5, 38.9, 41.2, 44.6, 46.9],
                    0.85,
                    [5.0, 7.2],
                )
                .panes([2, 2]),
            ],
        ),
        (
            On::Back(29.6),
            &[
                hole(Kind::Entrance, &[24.6], 1.5, [-0.3, 2.6]),
                sash(&[23.0, 24.6, 26.2], 0.72, [4.9, 7.4]).panes([1, 2]),
            ],
        ),
    ],
    yard: Yard {
        paths: &[
            (
                Mat::Concrete,
                &[
                    [20.93, 30.43],
                    [15.65, 34.23],
                    [11.55, 39.92],
                    [10.11, 46.08],
                    [10.56, 51.06],
                    [13.89, 58.99],
                    [16.38, 66.39],
                ],
                2.0,
            ),
            (
                Mat::Concrete,
                &[
                    [20.93, 30.43],
                    [28.46, 31.55],
                    [33.37, 36.93],
                    [35.85, 44.33],
                    [47.32, 46.7],
                    [59.3, 48.21],
                ],
                2.0,
            ),
            (
                Mat::Asphalt,
                &[[-20.27, 54.38], [-11.71, 49.08], [-0.7, 46.46], [8.2, 47.26]],
                3.4,
            ),
            (Mat::RedPaver, &[[10.76, 48.83], [25.7, 47.47], [42.01, 45.78]], 4.6),
            (
                Mat::Concrete,
                &[[36.72, 29.59], [39.4, 34.77], [51.78, 31.83], [63.32, 28.37]],
                1.6,
            ),
        ],
        trees: &[
            [-831.0, 884.5, 7.0, 28.2],
            [-819.0, 892.5, 7.0, 25.0],
            [-791.0, 904.0, 7.0, 17.7],
            [-781.5, 903.5, 7.0, 9.5],
            [-779.5, 917.5, 2.5, 7.6],
            [-788.0, 920.5, 2.5, 6.0],
            [-787.0, 948.5, 6.0, 5.2],
            [-771.5, 923.0, 2.0, 5.0],
            [-779.5, 939.5, 3.0, 5.1],
            [-834.5, 950.0, 3.0, 4.4],
            [-782.0, 944.0, 2.5, 4.9],
            [-780.0, 937.0, 2.0, 4.5],
            [-808.5, 953.5, 1.5, 4.9],
            [-784.5, 945.0, 3.5, 4.3],
            [-782.5, 940.5, 2.0, 4.4],
            [-808.5, 962.5, 2.0, 4.1],
        ],
        lot: &[
            [-799.9, 900.2],
            [-831.1, 880.9],
            [-859.1, 938.2],
            [-802.8, 972.7],
            [-757.8, 929.3],
            [-763.7, 905.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
