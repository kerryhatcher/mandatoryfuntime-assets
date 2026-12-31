//! 623 Arlington Place: a low cream house of about 1900 with gold-brown trim, now an office.
//!
//! Sources are in `notes/arlington-place-lots.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0355"],
    address: "623 Arlington Pl",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Colours, window hoods, bay with a diamond vent and roof of the north side",
            known: Known::Seen,
            from: "Background of photos of 605 in a sales listing, looked at only",
        },
        Evidence {
            what: "Steep front gable bay with ochre-brown trim and dark semicircular louver, paired front windows, brick-piered porch and brick steps, red mulch front bed",
            known: Known::Seen,
            from: "Ground-level walk photos of December 2026",
        },
        Evidence {
            what: "The south side and back",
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

crate::home_detail!(Vec2::new(-1052.4, 696.1));

pub static HOME: Home = Home {
    at: [-1039.24, 698.39, -104.0],
    floor: 33.26,
    coat: Coat {
        wall: C(0xf0e8cc),
        boards: Some(0.14),
        base: C(0x8c4a2b),
        trim: C(0x7a481e),
        shutter: C(0x2a302e),
        roof: C(0x464a4f),
        door: C(0x3a2a22),
    },
    parts: &[
        Part::new([0.24, 1.4, 6.4, 14.0], 3.84, 0.35, Crown::Deep(7.05)),
        Part::new([6.4, 3.4, 13.0, 24.0], 5.48, 0.12, Crown::Flat(0.0)),
        Part::new([0.24, 14.0, 6.4, 22.2], 2.43, 0.35, Crown::Shed(On::Front(0.0), 3.41)),
    ],
    walls: &[
        (
            On::Front(1.4),
            &[
                sash(&[2.72, 3.88], 0.44, [0.75, 2.72])
                    .panes([3, 3])
                    .head(Head::Cornice),
                hole(Kind::Louvre, &[3.32], 0.55, [4.65, 5.28]),
            ],
        ),
        (
            On::Left(0.24),
            &[sash(&[2.97, 6.12, 9.28, 12.43], 0.46, [0.65, 2.75])
                .panes([3, 3])
                .head(Head::Cornice)],
        ),
        (
            On::Right(6.4),
            &[sash(&[2.3], 0.46, [0.65, 2.75]).panes([3, 3]).head(Head::Cornice)],
        ),
        (
            On::Front(3.4),
            &[
                hole(Kind::Glazed, &[7.6], 0.48, [0.0, 2.15]),
                sash(&[11.35], 0.46, [0.65, 2.34]).panes([3, 3]).head(Head::Cornice),
            ],
        ),
        (
            On::Back(24.0),
            &[
                hole(Kind::Glazed, &[11.35], 0.45, [0.0, 2.1]),
                sash(&[8.05], 0.46, [0.65, 2.34]).panes([3, 3]).head(Head::Cornice),
                sash(&[8.05, 11.35], 0.46, [3.49, 5.03])
                    .panes([3, 3])
                    .head(Head::Cornice),
            ],
        ),
        (
            On::Left(6.4),
            &[
                sash(&[23.1], 0.46, [0.65, 2.34]).panes([3, 3]).head(Head::Cornice),
                sash(&[15.67, 19.0, 22.33], 0.46, [3.49, 5.03])
                    .panes([3, 3])
                    .head(Head::Cornice),
            ],
        ),
        (
            On::Right(13.0),
            &[
                sash(&[4.87, 7.81, 10.76, 13.7, 16.64, 19.59, 22.53], 0.46, [0.65, 2.34])
                    .panes([3, 3])
                    .head(Head::Cornice),
                sash(&[4.87, 7.81, 10.76, 13.7, 16.64, 19.59, 22.53], 0.46, [3.49, 5.03])
                    .panes([3, 3])
                    .head(Head::Cornice),
            ],
        ),
        (
            On::Back(22.2),
            &[sash(&[1.78, 4.86], 0.42, [0.65, 2.08])
                .panes([3, 3])
                .head(Head::Cornice)],
        ),
        (
            On::Left(0.24),
            &[sash(&[15.37, 18.1, 20.83], 0.42, [0.65, 2.08])
                .panes([3, 3])
                .head(Head::Cornice)],
        ),
    ],
    porches: &[
        Porch {
            deck: [6.4, 0.2, 13.0, 3.4],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.35,
            roof: Crown::Flat(0.0),
            post: Post::Pier(0.18, 0.95),
            posts: &[[6.7, 0.5], [9.7, 0.5], [12.7, 0.5], [12.7, 3.3]],
            rails: &[&[[9.9, 0.5], [12.5, 0.5]], &[[12.7, 0.7], [12.7, 3.1]]],
            steps: &[([7.6, 0.2], On::Front(0.0), 1.8, Mat::RedBrick)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [10.55, 24.0, 12.15, 25.1],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.35, 25.1], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        beds: &[&[[0.1, -0.8], [6.4, -0.8], [6.4, 1.4], [0.1, 1.4]]],
        paved: &[(
            Mat::Asphalt,
            &[
                [-3.2, -8.4],
                [-0.8, -8.4],
                [-0.8, 24.6],
                [13.6, 24.6],
                [13.6, 33.4],
                [-3.2, 33.4],
            ],
        )],
        paths: &[(Mat::Concrete, &[[7.6, -1.3], [7.6, -10.7]], 1.4)],
        shrubs: &[
            ([0.4, 0.5], 0.45, 0.55, Mat::DarkLeaf),
            ([11.8, -0.4], 0.48, 0.52, Mat::DarkLeaf),
        ],
        coolers: &[[-1.0, 15.7], [-0.6, 14.1], [-1.0, 12.4]],
        trees: &[
            [-1072.1, 692.4, 4.0, 11.9],
            [-1037.0, 697.5, 2.5, 6.8],
            [-1062.5, 703.5, 1.5, 6.8],
        ],
        lot: &[
            [-1034.5, 682.4],
            [-1075.2, 693.1],
            [-1072.7, 704.5],
            [-1075.4, 705.4],
            [-1074.2, 710.6],
            [-1030.4, 698.4],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
