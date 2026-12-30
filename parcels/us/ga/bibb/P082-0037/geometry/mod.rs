//! 1624 Coleman Avenue: the car park beside and behind the shops at 1365 Linden Avenue, whose west wing stands on this lot.
//!
//! Sources are in `notes/coleman-avenue.md` in the research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0037"],
    address: "1624 Coleman Avenue",
    evidence: &[
        Evidence {
            what: "Asphalt, painted spaces, hatched areas, red container and bins",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Heights of the container and the bins",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

crate::home_detail!(Vec2::new(-1401.5, 1610.0), true);

pub static HOME: Home = Home {
    at: [-1404.0, 1632.0, 0.0],
    floor: 33.65,
    // The red container and two bins.
    lumps: &[
        ([4.6, 13.8, 5.3, 18.7], -0.3, 1.5, C(0xb3322b)),
        ([9.2, 10.8, 11.1, 12.1], -0.3, 1.3, C(0x39423d)),
        ([11.6, 10.8, 13.4, 12.1], -0.3, 1.3, C(0x39423d)),
    ],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [-0.6, 45.5],
                [5.4, 45.5],
                [5.4, 13.0],
                [14.4, 13.0],
                [14.4, 0.0],
                [-0.6, 0.0],
            ],
        )],
        paths: &[
            (Mat::WhitePaint, &[[-0.5, 45.0], [4.0, 45.0]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 42.23], [4.0, 42.23]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 39.47], [4.0, 39.47]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 36.7], [4.0, 36.7]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 33.93], [4.0, 33.93]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 31.17], [4.0, 31.17]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 28.4], [4.0, 28.4]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 24.5], [4.0, 24.5]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 21.54], [4.0, 21.54]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 18.59], [4.0, 18.59]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 15.63], [4.0, 15.63]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 12.67], [4.0, 12.67]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 9.71], [4.0, 9.71]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 6.76], [4.0, 6.76]], 0.1),
            (Mat::WhitePaint, &[[-0.5, 3.8], [4.0, 3.8]], 0.1),
            (
                Mat::WhitePaint,
                &[[-0.5, 27.8], [3.9, 27.8], [3.9, 25.0], [-0.5, 25.0], [-0.5, 27.8]],
                0.12,
            ),
            (Mat::WhitePaint, &[[-0.5, 25.0], [0.23, 27.8]], 0.12),
            (Mat::WhitePaint, &[[0.23, 25.0], [0.97, 27.8]], 0.12),
            (Mat::WhitePaint, &[[0.97, 25.0], [1.7, 27.8]], 0.12),
            (Mat::WhitePaint, &[[1.7, 25.0], [2.43, 27.8]], 0.12),
            (Mat::WhitePaint, &[[2.43, 25.0], [3.17, 27.8]], 0.12),
            (Mat::WhitePaint, &[[3.17, 25.0], [3.9, 27.8]], 0.12),
            (
                Mat::YellowPaint,
                &[[-0.5, 3.3], [4.0, 3.3], [4.0, 0.3], [-0.5, 0.3], [-0.5, 3.3]],
                0.12,
            ),
            (Mat::YellowPaint, &[[-0.5, 0.3], [0.25, 3.3]], 0.12),
            (Mat::YellowPaint, &[[0.25, 0.3], [1.0, 3.3]], 0.12),
            (Mat::YellowPaint, &[[1.0, 0.3], [1.75, 3.3]], 0.12),
            (Mat::YellowPaint, &[[1.75, 0.3], [2.5, 3.3]], 0.12),
            (Mat::YellowPaint, &[[2.5, 0.3], [3.25, 3.3]], 0.12),
            (Mat::YellowPaint, &[[3.25, 0.3], [4.0, 3.3]], 0.12),
        ],
        lot: &[
            [-1387.37, 1588.56],
            [-1404.63, 1588.75],
            [-1404.24, 1631.8],
            [-1386.98, 1631.7],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
