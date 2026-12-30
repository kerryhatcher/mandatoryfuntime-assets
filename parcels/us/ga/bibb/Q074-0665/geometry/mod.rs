//! 804 Cherry St: a red brick office house in the Georgian way at the corner of New Street, with cream quoins and keystones, black shutters, a middle bay under a pediment and a low gabled wing at each end.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0665"],
    address: "804 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, quoins, keystones, shutters, windows of many panes, middle bay with its pilasters and pediment, white portico, wings, steps with brick cheeks, crape myrtles",
            known: Known::Seen,
            from: "Photos and a plan in papers of the county's design review of 2026, looked at only",
        },
        Evidence {
            what: "A second outside stair was approved in May 2026; it is not in the model",
            known: Known::Seen,
            from: "Papers of the county's design review of 2026",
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

crate::home_detail!(Vec2::new(-365.3, 169.2));

pub static HOME: Home = Home {
    at: [-351.45, 162.07, 179.8],
    floor: 7.82,
    coat: Coat {
        wall: C(0x8e4a3a),
        boards: None,
        base: C(0x7c4032),
        trim: C(0xf3efe2),
        shutter: C(0x1d1f21),
        roof: C(0x595d61),
        door: C(0x2b2f31),
    },
    parts: &[
        Part::new([5.2, 0.5, 22.4, 14.1], 7.5, 0.45, Crown::Hip(10.8)),
        Part::new([0.0, 2.7, 5.2, 12.3], 3.9, 0.45, Crown::Wide(5.8)),
        Part::new([22.4, 2.7, 28.1, 12.3], 3.6, 0.45, Crown::Wide(5.7)),
        Part::new([11.6, 0.3, 16.0, 5.0], 7.5, 0.35, Crown::Deep(9.5)).on(3.4),
    ],
    lumps: &[
        ([5.15, 0.44, 5.5, 0.5], 0.05, 0.55, C(0xe9e2cf)),
        ([5.15, 0.44, 5.65, 0.5], 0.67, 1.17, C(0xe9e2cf)),
        ([5.15, 0.44, 5.5, 0.5], 1.29, 1.79, C(0xe9e2cf)),
        ([5.15, 0.44, 5.65, 0.5], 1.91, 2.41, C(0xe9e2cf)),
        ([5.15, 0.44, 5.5, 0.5], 2.53, 3.03, C(0xe9e2cf)),
        ([5.15, 0.44, 5.65, 0.5], 3.15, 3.65, C(0xe9e2cf)),
        ([5.15, 0.44, 5.5, 0.5], 3.77, 4.27, C(0xe9e2cf)),
        ([5.15, 0.44, 5.65, 0.5], 4.39, 4.89, C(0xe9e2cf)),
        ([5.15, 0.44, 5.5, 0.5], 5.01, 5.51, C(0xe9e2cf)),
        ([5.15, 0.44, 5.65, 0.5], 5.63, 6.13, C(0xe9e2cf)),
        ([5.15, 0.44, 5.5, 0.5], 6.25, 6.75, C(0xe9e2cf)),
        ([5.15, 0.44, 5.65, 0.5], 6.87, 7.37, C(0xe9e2cf)),
        ([22.15, 0.44, 22.45, 0.5], 0.05, 0.55, C(0xe9e2cf)),
        ([22.0, 0.44, 22.45, 0.5], 0.67, 1.17, C(0xe9e2cf)),
        ([22.15, 0.44, 22.45, 0.5], 1.29, 1.79, C(0xe9e2cf)),
        ([22.0, 0.44, 22.45, 0.5], 1.91, 2.41, C(0xe9e2cf)),
        ([22.15, 0.44, 22.45, 0.5], 2.53, 3.03, C(0xe9e2cf)),
        ([22.0, 0.44, 22.45, 0.5], 3.15, 3.65, C(0xe9e2cf)),
        ([22.15, 0.44, 22.45, 0.5], 3.77, 4.27, C(0xe9e2cf)),
        ([22.0, 0.44, 22.45, 0.5], 4.39, 4.89, C(0xe9e2cf)),
        ([22.15, 0.44, 22.45, 0.5], 5.01, 5.51, C(0xe9e2cf)),
        ([22.0, 0.44, 22.45, 0.5], 5.63, 6.13, C(0xe9e2cf)),
        ([22.15, 0.44, 22.45, 0.5], 6.25, 6.75, C(0xe9e2cf)),
        ([22.0, 0.44, 22.45, 0.5], 6.87, 7.37, C(0xe9e2cf)),
        ([11.65, 0.2, 12.0, 0.3], 3.5, 7.3, C(0xf3efe2)),
        ([15.6, 0.2, 15.95, 0.3], 3.5, 7.3, C(0xf3efe2)),
    ],
    walls: &[
        (On::Front(0.5), &[hole(Kind::Glazed, &[13.8], 0.48, [0.0, 2.15])]),
        (
            On::Back(14.1),
            &[
                hole(Kind::Glazed, &[15.23], 0.45, [0.0, 2.1]),
                sash(&[6.63, 9.5, 12.37, 18.1, 20.97], 0.46, [0.65, 2.75])
                    .panes([3, 2])
                    .head(Head::Keyed),
                sash(&[6.63, 9.5, 12.37, 15.23, 18.1, 20.97], 0.46, [4.5, 6.45])
                    .panes([3, 2])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Left(5.2),
            &[
                sash(&[1.5, 13.2], 0.46, [0.65, 2.75]).panes([3, 2]).head(Head::Keyed),
                sash(&[2.2, 5.6, 9.0, 12.4], 0.46, [4.5, 6.45])
                    .panes([3, 2])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Right(22.4),
            &[
                sash(&[1.5, 13.2], 0.46, [0.65, 2.75]).panes([3, 2]).head(Head::Keyed),
                sash(&[2.2, 5.6, 9.0, 12.4], 0.46, [4.5, 6.45])
                    .panes([3, 2])
                    .head(Head::Keyed),
            ],
        ),
        (
            On::Front(2.7),
            &[sash(&[1.3, 3.9], 0.46, [0.65, 2.75])
                .panes([3, 2])
                .head(Head::Keyed)
                .shutters()],
        ),
        (
            On::Back(12.3),
            &[sash(&[1.3, 3.9], 0.46, [0.65, 2.75]).panes([3, 2]).head(Head::Keyed)],
        ),
        (
            On::Left(0.0),
            &[sash(&[4.3, 7.5, 10.7], 0.46, [0.65, 2.75])
                .panes([3, 2])
                .head(Head::Keyed)],
        ),
        (
            On::Front(2.7),
            &[sash(&[23.82, 26.68], 0.46, [0.65, 2.75])
                .panes([3, 2])
                .head(Head::Keyed)
                .shutters()],
        ),
        (
            On::Back(12.3),
            &[sash(&[23.82, 26.68], 0.46, [0.65, 2.75])
                .panes([3, 2])
                .head(Head::Keyed)],
        ),
        (
            On::Right(28.1),
            &[
                sash(&[4.3, 7.5, 10.7], 0.46, [0.65, 2.75])
                    .panes([3, 2])
                    .head(Head::Keyed),
                sash(&[7.5], 0.36, [3.95, 4.76]).panes([3, 2]),
            ],
        ),
        (
            On::Front(0.5),
            &[
                sash(&[7.2, 10.0, 17.6, 20.4], 0.5, [0.6, 2.6])
                    .panes([3, 2])
                    .head(Head::Keyed)
                    .shutters(),
                sash(&[7.2, 10.0, 17.6, 20.4], 0.5, [4.3, 6.2])
                    .panes([3, 2])
                    .head(Head::Keyed)
                    .shutters(),
            ],
        ),
        (
            On::Front(0.3),
            &[
                sash(&[13.8], 0.6, [4.3, 6.2]).panes([3, 2]),
                hole(Kind::Arched(2), &[13.8], 0.5, [7.9, 8.0]),
            ],
        ),
    ],
    porches: &[
        Porch {
            deck: [12.5, -1.1, 15.1, 0.5],
            y: [-0.06, 2.65],
            beam: 0.35,
            over: 0.45,
            roof: Crown::Flat(0.0),
            post: Post::Doric(0.13),
            posts: &[[12.8, -0.8], [14.8, -0.8], [12.8, 0.4], [14.8, 0.4]],
            steps: &[([13.8, -1.1], On::Front(0.0), 1.8, Mat::Concrete)],
            floor: Mat::PaintGrey,
            ..Porch::EMPTY
        },
        Porch {
            deck: [14.43, 14.1, 16.03, 15.2],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([15.23, 15.2], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        paths: &[(Mat::Concrete, &[[13.8, -2.6], [13.8, -6.0]], 1.8)],
        shrubs: &[
            ([6.4, -0.6], 0.6, 0.8, Mat::DarkLeaf),
            ([8.0, -0.6], 0.6, 0.8, Mat::DarkLeaf),
            ([9.6, -0.6], 0.6, 0.8, Mat::DarkLeaf),
            ([18.0, -0.6], 0.6, 0.8, Mat::DarkLeaf),
            ([19.6, -0.6], 0.6, 0.8, Mat::DarkLeaf),
            ([21.2, -0.6], 0.6, 0.8, Mat::DarkLeaf),
        ],
        coolers: &[[32.2, 2.1]],
        trees: &[[-379.0, 160.5, 4.5, 4.6], [-364.5, 177.5, 1.5, 3.9]],
        lot: &[[-345.4, 158.8], [-386.6, 159.4], [-386.6, 178.4], [-345.5, 178.6]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
