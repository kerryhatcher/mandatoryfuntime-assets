//! 311 First Street: the upper car park of First Presbyterian Church at Mulberry Street, with a bank of grass, two beds of clipped bushes, and an old wall down to the larger lot behind.
//!
//! Sources are in `notes/first-street.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0180"],
    address: "311 First St",
    evidence: &[
        Evidence {
            what: "The lot, its paving, beds, walls and trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Bushes, posts, old steps and the vines on the wall",
            known: Known::Seen,
            from: "Planning and zoning packet of Macon-Bibb County of June 2025; Street View of June 2023, looked at only",
        },
        Evidence {
            what: "New fences, lamps and trees were planned in 2025; the aerial photo does not show them, so they are left out",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Where each bay's line lies, to about 0.3 m",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-181.0, 14.0), true);

pub static HOME: Home = Home {
    at: [-193.00, 34.00, 0.0],
    floor: 1.4,
    lumps: &[
        ([26.6, 19.0, 27.6, 20.6], -0.9, -0.35, C(0xb9b6ad)),
        ([25.6, 19.0, 26.6, 20.6], -0.9, -0.1, C(0xb9b6ad)),
        ([25.4, 18.7, 27.8, 19.0], -1.0, 0.0, C(0xaaa79e)),
        ([25.4, 20.6, 27.8, 20.9], -1.0, 0.0, C(0xaaa79e)),
    ],
    yard: Yard {
        lawns: &[&[[23.6, 12.6], [28.4, 12.6], [28.4, 40.0], [23.6, 40.0]]],
        beds: &[
            &[[1.0, 37.8], [7.4, 37.8], [7.4, 42.4], [2.4, 42.4]],
            &[[14.4, 36.4], [22.4, 36.4], [22.4, 42.4], [14.4, 42.4]],
            &[[0.4, 1.0], [4.6, 1.0], [4.6, 8.6], [0.4, 8.6]],
            &[[22.8, 0.6], [27.4, 0.6], [27.4, 6.2], [22.8, 6.2]],
        ],
        paved: &[(
            Mat::Asphalt,
            &[
                [0.2, 0.2],
                [23.6, 0.2],
                [23.6, 36.2],
                [14.2, 36.2],
                [14.2, 42.4],
                [7.6, 42.4],
                [7.6, 37.6],
                [0.2, 37.6],
            ],
        )],
        paths: &[
            (Mat::WhitePaint, &[[0.6, 2.6], [5.6, 2.6]], 0.1),
            (Mat::WhitePaint, &[[0.6, 5.3], [5.6, 5.3]], 0.1),
            (Mat::WhitePaint, &[[0.6, 8.0], [5.6, 8.0]], 0.1),
            (Mat::WhitePaint, &[[0.6, 10.7], [5.6, 10.7]], 0.1),
            (Mat::WhitePaint, &[[0.6, 13.4], [5.6, 13.4]], 0.1),
            (Mat::WhitePaint, &[[0.6, 16.1], [5.6, 16.1]], 0.1),
            (Mat::WhitePaint, &[[0.6, 18.8], [5.6, 18.8]], 0.1),
            (Mat::WhitePaint, &[[0.6, 21.5], [5.6, 21.5]], 0.1),
            (Mat::WhitePaint, &[[0.6, 24.2], [5.6, 24.2]], 0.1),
            (Mat::WhitePaint, &[[0.6, 26.9], [5.6, 26.9]], 0.1),
            (Mat::WhitePaint, &[[0.6, 29.6], [5.6, 29.6]], 0.1),
            (Mat::WhitePaint, &[[0.6, 32.3], [5.6, 32.3]], 0.1),
            (Mat::WhitePaint, &[[17.6, 13.6], [22.8, 13.6]], 0.1),
            (Mat::WhitePaint, &[[17.6, 16.3], [22.8, 16.3]], 0.1),
            (Mat::WhitePaint, &[[17.6, 19.0], [22.8, 19.0]], 0.1),
            (Mat::WhitePaint, &[[17.6, 21.7], [22.8, 21.7]], 0.1),
            (Mat::WhitePaint, &[[17.6, 24.4], [22.8, 24.4]], 0.1),
            (Mat::WhitePaint, &[[17.6, 27.1], [22.8, 27.1]], 0.1),
            (Mat::WhitePaint, &[[17.6, 29.8], [22.8, 29.8]], 0.1),
            (Mat::WhitePaint, &[[17.6, 32.5], [22.8, 32.5]], 0.1),
            (Mat::WhitePaint, &[[17.6, 35.2], [22.8, 35.2]], 0.1),
            (Mat::WhitePaint, &[[9.4, 0.6], [9.4, 5.6]], 0.1),
            (Mat::WhitePaint, &[[12.15, 0.6], [12.15, 5.6]], 0.1),
            (Mat::WhitePaint, &[[14.9, 0.6], [14.9, 5.6]], 0.1),
            (Mat::WhitePaint, &[[17.65, 0.6], [17.65, 5.6]], 0.1),
            (Mat::WhitePaint, &[[20.4, 0.6], [20.4, 5.6]], 0.1),
            (Mat::WhitePaint, &[[23.15, 0.6], [23.15, 5.6]], 0.1),
        ],
        shrubs: &[
            ([2.6, 39.0], 0.6, 0.9, Mat::DarkLeaf),
            ([4.2, 39.0], 0.6, 0.9, Mat::DarkLeaf),
            ([5.8, 39.0], 0.6, 0.9, Mat::DarkLeaf),
            ([3.4, 40.6], 0.6, 0.9, Mat::DarkLeaf),
            ([5.0, 40.6], 0.6, 0.9, Mat::DarkLeaf),
            ([6.6, 40.6], 0.6, 0.9, Mat::DarkLeaf),
            ([15.6, 37.8], 0.6, 0.9, Mat::DarkLeaf),
            ([17.2, 37.8], 0.6, 0.9, Mat::DarkLeaf),
            ([18.8, 37.8], 0.6, 0.9, Mat::DarkLeaf),
            ([20.4, 37.8], 0.6, 0.9, Mat::DarkLeaf),
            ([16.4, 39.6], 0.6, 0.9, Mat::DarkLeaf),
            ([18.0, 39.6], 0.6, 0.9, Mat::DarkLeaf),
            ([19.6, 39.6], 0.6, 0.9, Mat::DarkLeaf),
            ([21.2, 39.6], 0.6, 0.9, Mat::DarkLeaf),
        ],
        hedges: &[(&[[0.9, 9.0], [0.9, 28.0]], 0.5, 1.3)],
        walls: &[
            (&[[0.1, 0.2], [0.1, 40.6]], 0.3, 0.5, Mat::Stucco),
            (&[[0.2, 0.1], [24.6, 0.1]], 0.25, 0.3, Mat::Concrete),
        ],
        trees: &[
            [-191.1, -3.8, 4.0, 9.3],
            [-168.0, 0.5, 2.5, 7.0],
            [-193.1, 17.4, 2.0, 4.7],
            [-193.1, 21.4, 2.0, 4.7],
            [-193.1, 12.9, 2.0, 4.6],
            [-167.0, 30.5, 2.5, 3.8],
        ],
        lot: &[[-193.2, -8.4], [-164.6, -8.4], [-164.6, 34.2], [-193.2, 34.2]],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
