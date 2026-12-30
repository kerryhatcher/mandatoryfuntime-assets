//! 2791 Houston Avenue: the branch of the First National Bank and Trust Company of 1957: a tall block of red-brown brick with a flat roof, a white panel with a row of steel windows and a long white canopy for those who came by car. It has been shut since 2000.
//!
//! Sources are in `notes/outlying-buildings.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P092-0179"],
    address: "2791 Houston Ave",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Brick, pale edge, white panel, steel windows with some boards, low white wing, canopy on thick white posts, yellow posts, cracked paving with weeds",
            known: Known::Seen,
            from: "Photos of the Historic Macon Foundation of 2021 and 2024, looked at only",
        },
        Evidence {
            what: "Roofs, three machines and vents, faded lanes",
            known: Known::Seen,
            from: "County aerial photo of 2025",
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
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(364.7, 3538.1));

pub static HOME: Home = Home {
    at: [359.23, 3559.92, -12.6],
    floor: 33.79,
    coat: Coat {
        wall: C(0x8f4734),
        boards: None,
        base: C(0x7e3d2e),
        trim: C(0xe9e7df),
        shutter: C(0x2a302e),
        roof: C(0x7d7f80),
        door: C(0xe4e2da),
    },
    parts: &[
        Part::new([0.0, 14.2, 19.1, 26.6], 8.1, 0.12, Crown::Flat(0.0)),
        Part::new([7.9, 11.4, 14.3, 14.2], 3.3, 0.12, Crown::Flat(0.0)),
    ],
    skins: &[
        Skin(On::Front(14.2), [2.6, 15.8], [3.4, 7.5], 0.03, C(0xe6e4dc)),
        Skin(On::Front(14.2), [3.05, 4.95], [4.6, 5.6], 0.09, C(0xb08a5c)),
        Skin(On::Front(14.2), [10.85, 12.75], [4.6, 6.6], 0.09, C(0xb08a5c)),
        Skin(On::Front(11.4), [7.9, 14.3], [-0.5, 3.2], 0.02, C(0xe6e4dc)),
    ],
    lumps: &[
        ([7.24, 0.54, 7.36, 0.66], -0.6, 0.5, C(0xd9b32c)),
        ([7.24, 4.34, 7.36, 4.46], -0.6, 0.5, C(0xd9b32c)),
        ([7.24, 8.14, 7.36, 8.26], -0.6, 0.5, C(0xd9b32c)),
        ([16.54, 0.54, 16.66, 0.66], -0.6, 0.5, C(0xd9b32c)),
        ([16.54, 4.34, 16.66, 4.46], -0.6, 0.5, C(0xd9b32c)),
        ([16.54, 8.14, 16.66, 8.26], -0.6, 0.5, C(0xd9b32c)),
        ([15.1, 17.0, 16.2, 18.0], 8.1, 9.0, C(0xb9bcbd)),
        ([15.1, 15.6, 16.0, 16.4], 8.1, 8.9, C(0xb9bcbd)),
        ([11.4, 16.6, 13.4, 17.9], 8.1, 8.7, C(0x8a8d8e)),
    ],
    walls: &[
        (
            On::Back(26.6),
            &[
                hole(Kind::Glazed, &[11.14], 0.45, [0.0, 2.1]),
                sash(&[1.59, 4.78, 7.96, 14.33, 17.51], 0.46, [0.65, 2.75]).panes([3, 3]),
                sash(&[1.59, 4.78, 7.96, 11.14, 14.33, 17.51], 0.46, [4.5, 6.45]).panes([3, 3]),
            ],
        ),
        (On::Left(7.9), &[sash(&[12.8], 0.46, [0.65, 2.55]).panes([3, 3])]),
        (On::Right(14.3), &[sash(&[12.8], 0.46, [0.65, 2.55]).panes([3, 3])]),
        (
            On::Front(14.2),
            &[sash(&[4.0, 6.6, 9.2, 11.8, 14.4], 0.95, [4.6, 6.6]).panes([3, 3])],
        ),
        (On::Front(11.4), &[hole(Kind::Fixed([1, 1]), &[9.6], 0.8, [1.1, 2.3])]),
        (
            On::Right(19.1),
            &[
                hole(Kind::Glazed, &[20.4], 0.9, [0.0, 2.5]),
                sash(&[20.4], 0.9, [4.6, 6.6]).panes([3, 3]),
            ],
        ),
        (On::Left(0.0), &[sash(&[17.0, 23.8], 0.8, [4.6, 6.6]).panes([3, 3])]),
    ],
    porches: &[
        Porch {
            deck: [10.34, 26.6, 11.94, 27.7],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([11.14, 27.7], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.8, -0.4, 16.1, 11.4],
            y: [-0.55, 2.9],
            beam: 0.5,
            over: 0.15,
            roof: Crown::Flat(0.0),
            post: Post::Square(0.28),
            posts: &[
                [8.2, 0.0],
                [12.2, 0.0],
                [15.7, 0.0],
                [8.2, 4.4],
                [12.2, 4.4],
                [15.7, 4.4],
                [8.2, 8.8],
                [12.2, 8.8],
                [15.7, 8.8],
            ],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        shrubs: &[
            ([19.9, 16.0], 0.8, 1.2, Mat::DarkLeaf),
            ([20.0, 23.0], 0.9, 1.6, Mat::DarkLeaf),
            ([3.4, 13.4], 0.6, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [323.0, 3540.5, 5.0, 16.8],
            [334.0, 3589.5, 7.0, 12.4],
            [326.5, 3556.0, 7.0, 11.0],
            [329.5, 3561.0, 4.0, 9.9],
            [358.0, 3588.5, 3.0, 6.7],
            [362.5, 3589.0, 4.5, 5.7],
            [349.0, 3591.0, 2.5, 5.4],
            [337.5, 3541.0, 2.5, 4.5],
            [334.5, 3532.0, 2.0, 5.7],
            [334.0, 3540.5, 3.5, 4.6],
            [354.0, 3531.5, 2.5, 4.0],
            [353.0, 3546.0, 2.0, 3.9],
            [360.0, 3572.0, 2.5, 3.3],
        ],
        lot: &[
            [377.1, 3518.3],
            [321.7, 3535.8],
            [333.3, 3586.6],
            [335.2, 3596.0],
            [395.8, 3582.5],
            [392.2, 3566.4],
            [390.0, 3567.0],
            [389.2, 3564.1],
            [391.5, 3563.5],
            [382.1, 3521.3],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
