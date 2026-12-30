//! 794 Cherry St: a pink classical house of about 1920 at the corner of New Street, with cream pilasters, swags under its cornice, two dormers and dark green shutters. Beside it are a small fountain garden and a car park with pink lines.
//!
//! Sources are in `notes/cherry-street-765-973.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0658"],
    address: "794 Cherry St",
    evidence: &[
        Evidence {
            what: "Plan, eaves, ridges and chimneys of all parts, walks and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Pink walls, cream trim, pilasters, pediment with its half-round window, swags, dormers, shutters, door with its hood and iron balcony, lanterns, ramp, fountain with tiers, pink lines and flowers",
            known: Known::Seen,
            from: "Street View of June 2023, looked at only",
        },
        Evidence {
            what: "White middle of the roof, garden round the fountain, car park and its lines",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The sides and the back",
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

crate::home_detail!(Vec2::new(-313.1, 171.1));

pub static HOME: Home = Home {
    at: [-306.90, 163.02, 179.0],
    floor: 5.15,
    coat: Coat {
        wall: C(0xe6b3b4),
        boards: None,
        base: C(0xd9cfc0),
        trim: C(0xf3ead6),
        shutter: C(0x1f3a2c),
        roof: C(0x55595e),
        door: C(0xf4f1e8),
    },
    parts: &[
        Part::new(
            [0.4, 0.0, 12.9, 16.75],
            6.8,
            0.55,
            Crown::Deck([4.4, 4.2, 8.8, 12.8], 9.3),
        ),
        Part::new([4.9, -0.1, 8.4, 4.0], 6.95, 0.3, Crown::Deep(8.5)).on(6.7),
        Part::new([2.2, 2.2, 3.8, 5.0], 8.6, 0.2, Crown::Deep(9.3)).on(6.9),
        Part::new([9.5, 2.2, 11.1, 5.0], 8.6, 0.2, Crown::Deep(9.3)).on(6.9),
    ],
    lumps: &[
        ([0.42, -0.12, 0.87, 0.0], -0.1, 6.6, C(0xf3ead6)),
        ([5.0, -0.12, 5.45, 0.0], -0.1, 6.6, C(0xf3ead6)),
        ([7.85, -0.12, 8.3, 0.0], -0.1, 6.6, C(0xf3ead6)),
        ([12.43, -0.12, 12.88, 0.0], -0.1, 6.6, C(0xf3ead6)),
        ([0.4, -0.07, 12.9, 0.0], 6.35, 6.6, C(0xf3ead6)),
        ([2.65, -0.09, 3.35, 0.0], 6.12, 6.3, C(0xf8f2e2)),
        ([9.95, -0.09, 10.65, 0.0], 6.12, 6.3, C(0xf8f2e2)),
        ([5.9, -0.75, 7.4, 0.0], 3.72, 3.86, C(0xf3ead6)),
        ([-5.4, 0.4, -3.4, 2.4], -1.0, -0.35, C(0xcfc8ba)),
        ([-4.8, 1.0, -4.0, 1.8], -0.35, 0.25, C(0xcfc8ba)),
        ([-4.55, 1.25, -4.25, 1.55], 0.25, 0.7, C(0xcfc8ba)),
    ],
    walls: &[
        (On::Front(0.0), &[hole(Kind::Glazed, &[6.65], 0.48, [0.0, 2.15])]),
        (
            On::Back(16.75),
            &[
                hole(Kind::Glazed, &[8.21], 0.45, [0.0, 2.1]),
                sash(&[1.96, 5.09, 11.34], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.96, 5.09, 8.21, 11.34], 0.46, [4.15, 5.9]).panes([3, 2]),
            ],
        ),
        (
            On::Left(0.4),
            &[
                sash(&[1.68, 5.03, 8.38, 11.72, 15.07], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.68, 5.03, 8.38, 11.72, 15.07], 0.46, [4.15, 5.9]).panes([3, 2]),
            ],
        ),
        (
            On::Right(12.9),
            &[
                sash(&[1.68, 5.03, 8.38, 11.72, 15.07], 0.46, [0.65, 2.55]).panes([3, 2]),
                sash(&[1.68, 5.03, 8.38, 11.72, 15.07], 0.46, [4.15, 5.9]).panes([3, 2]),
            ],
        ),
        (
            On::Front(0.0),
            &[
                sash(&[2.0, 4.0, 9.3, 11.3], 0.48, [0.6, 2.6]).panes([3, 2]).shutters(),
                sash(&[2.0, 4.0, 9.3, 11.3], 0.48, [4.2, 6.0]).panes([3, 2]).shutters(),
                hole(Kind::Glazed, &[6.65], 0.45, [3.95, 6.0]),
            ],
        ),
        (On::Front(-0.1), &[hole(Kind::Arched(2), &[6.65], 0.42, [7.15, 7.25])]),
        (On::Front(2.2), &[sash(&[3.0, 10.3], 0.4, [7.5, 8.5]).panes([2, 1])]),
    ],
    porches: &[
        Porch {
            deck: [5.85, -1.1, 7.45, 0.0],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([6.65, -1.1], On::Front(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
        Porch {
            deck: [7.41, 16.75, 9.01, 17.85],
            y: [-0.06, 2.4],
            beam: 0.4,
            over: 0.25,
            roof: Crown::Bare,
            steps: &[([8.21, 17.85], On::Back(0.0), 1.4, Mat::Concrete)],
            floor: Mat::Concrete,
            ..Porch::EMPTY
        },
    ],
    yard: Yard {
        beds: &[&[[-0.6, -3.2], [-8.6, -3.2], [-8.6, 5.2], [-0.6, 5.2]]],
        paved: &[
            (Mat::Asphalt, &[[-2.6, 6.0], [-21.5, 6.0], [-21.5, 20.0], [-2.6, 20.0]]),
            (Mat::Asphalt, &[[-9.2, -3.4], [-21.5, -3.4], [-21.5, 6.0], [-9.2, 6.0]]),
            (Mat::Paver, &[[-7.0, -1.2], [-1.8, -1.2], [-1.8, 4.0], [-7.0, 4.0]]),
        ],
        paths: &[
            (Mat::Concrete, &[[6.65, -1.5], [6.65, -5.42]], 1.6),
            (Mat::WhitePaint, &[[-2.8, 8.4], [-7.6, 8.4]], 0.1),
            (Mat::WhitePaint, &[[-2.8, 11.15], [-7.6, 11.15]], 0.1),
            (Mat::WhitePaint, &[[-2.8, 13.9], [-7.6, 13.9]], 0.1),
            (Mat::WhitePaint, &[[-2.8, 16.65], [-7.6, 16.65]], 0.1),
            (Mat::WhitePaint, &[[-2.8, 19.4], [-7.6, 19.4]], 0.1),
            (Mat::WhitePaint, &[[-21.2, -1.0], [-16.4, -1.0]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 1.52], [-16.4, 1.52]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 4.05], [-16.4, 4.05]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 6.57], [-16.4, 6.57]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 9.1], [-16.4, 9.1]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 11.62], [-16.4, 11.62]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 14.15], [-16.4, 14.15]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 16.68], [-16.4, 16.68]], 0.1),
            (Mat::WhitePaint, &[[-21.2, 19.2], [-16.4, 19.2]], 0.1),
        ],
        shrubs: &[
            ([2.0, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([3.4, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([9.6, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([11.2, -1.0], 0.6, 0.8, Mat::DarkLeaf),
            ([-8.0, -2.6], 0.5, 0.7, Mat::DarkLeaf),
            ([-8.0, 4.6], 0.5, 0.7, Mat::DarkLeaf),
            ([-1.2, -2.6], 0.5, 0.7, Mat::DarkLeaf),
            ([-1.2, 4.6], 0.5, 0.7, Mat::DarkLeaf),
        ],
        trees: &[
            [-284.5, 161.0, 1.5, 10.2],
            [-284.0, 163.0, 3.0, 5.7],
            [-283.0, 169.0, 2.0, 4.5],
            [-283.0, 173.5, 1.5, 4.7],
        ],
        lot: &[
            [-280.8, 157.7],
            [-321.6, 157.8],
            [-321.4, 182.2],
            [-281.5, 182.3],
            [-280.6, 161.6],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
