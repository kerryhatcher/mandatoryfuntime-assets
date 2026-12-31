// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! 1262 Forsyth St: the main parking rows between the pipe rail and the bank, with painted curbs at the entrance.
//!
//! Sources are in `notes/forsyth-open-lots.md` in the research cache.

mod bank;

use glam::Vec2;

use crate::city::{
    Mat,
    world::{home::*, parcel::*},
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0406"],
    address: "1262 Forsyth St",
    evidence: &[
        Evidence {
            what: "The lower mesh fence, gate, steel steps, brick edge and concrete stair to the church",
            known: Known::Seen,
            from: "County aerial surveys of 2025 and 2026, 2025 planning packet and owner-marked street view of December 30, 2026",
        },
        Evidence {
            what: "Height of both fences, hidden ends, terrace return, swing positions, gate swing and chain posts",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The lot and its trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Four rows of angled parking, a long rail, planted islands and painted edges",
            known: Known::Seen,
            from: "Macon-Bibb County aerial photo of 2025",
        },
        Evidence {
            what: "Edges under trees, inferred stripe positions beneath vehicles and small changes in level",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static MODEL: std::sync::LazyLock<crate::city::world::kit::Model> =
    std::sync::LazyLock::new(bank::model);
static DETAIL: Detail = Detail {
    at: Vec2::new(-935.9, 855.6),
    open_ground: true,
    cellars: || HOME.cellars(),
    doors: || HOME.doors(),
    tops: || HOME.tops(),
    contents: |s| {
        HOME.draw(s, &MODEL);
        bank::draw(s);
    },
    ground: |s, tile| HOME.ground(s, tile),
};

pub static HOME: Home = Home {
    at: [-901.69, 862.25, -102.7],
    floor: 28.60,
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                // The stalls run past the stair to the edge of 1240's asphalt.
                [0.34, 1.27],
                [0.0, -1.27],
                [-0.39, -1.28],
                [-0.39, -2.55],
                [0.07, -5.85],
                [0.55, -10.06],
                [5.97, -10.06],
                [6.08, 0.2],
                [34.6, 0.2],
                [35.0, 67.8],
                [6.7, 67.2],
                [6.4, 28.6],
                [0.3, 27.5],
            ],
        )],
        // Leaf litter on the bank between the brick edge and the lower fence.
        beds: &[&[
            [0.65, 24.8],
            [0.65, -10.06],
            [-3.25, -10.06],
            [-3.5, -2.0],
            [-3.9, 24.8],
        ]],
        paths: &[
            (Mat::WhitePaint, &[[0.52, -9.45], [5.4, -6.0]], 0.11),
            (Mat::WhitePaint, &[[0.15, -6.25], [5.4, -2.6]], 0.11),
            (Mat::WhitePaint, &[[-0.1, -3.05], [5.4, 0.8]], 0.11),
            (Mat::YellowPaint, &[[0.3, 2.1], [5.4, 5.67]], 0.11),
            (Mat::YellowPaint, &[[0.3, 5.35], [5.4, 8.92]], 0.11),
            (Mat::YellowPaint, &[[0.3, 8.6], [5.4, 12.17]], 0.11),
            (Mat::YellowPaint, &[[0.3, 11.85], [5.4, 15.42]], 0.11),
            (Mat::YellowPaint, &[[0.3, 15.1], [5.4, 18.67]], 0.11),
            (Mat::YellowPaint, &[[0.3, 18.35], [5.4, 21.92]], 0.11),
            (Mat::YellowPaint, &[[0.3, 21.6], [5.4, 25.17]], 0.11),
            (Mat::YellowPaint, &[[0.3, 24.85], [5.4, 28.42]], 0.11),
            (Mat::YellowPaint, &[[13.5, 6.9], [18.5, 3.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 10.9], [18.5, 7.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 14.9], [18.5, 11.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 18.9], [18.5, 15.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 22.9], [18.5, 19.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 26.9], [18.5, 23.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 30.9], [18.5, 27.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 34.9], [18.5, 31.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 38.9], [18.5, 35.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 42.9], [18.5, 39.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 46.9], [18.5, 43.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 50.9], [18.5, 47.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 54.9], [18.5, 51.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 58.9], [18.5, 55.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 62.9], [18.5, 59.4]], 0.11),
            (Mat::YellowPaint, &[[13.5, 66.9], [18.5, 63.4]], 0.11),
            (Mat::YellowPaint, &[[18.6, 7.3], [23.45, 3.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 11.3], [23.45, 7.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 15.3], [23.45, 11.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 19.3], [23.45, 15.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 23.3], [23.45, 19.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 27.3], [23.45, 23.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 31.3], [23.45, 27.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 35.3], [23.45, 31.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 39.3], [23.45, 35.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 43.3], [23.45, 39.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 47.3], [23.45, 43.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 51.3], [23.45, 47.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 55.3], [23.45, 51.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 59.3], [23.45, 55.9]], 0.11),
            (Mat::YellowPaint, &[[18.6, 63.3], [23.45, 59.9]], 0.11),
            (Mat::YellowPaint, &[[29.9, 1.45], [34.3, 4.61]], 0.11),
            (Mat::YellowPaint, &[[29.9, 4.74], [34.3, 7.9]], 0.11),
            (Mat::YellowPaint, &[[29.9, 8.03], [34.3, 11.19]], 0.11),
            (Mat::YellowPaint, &[[29.9, 11.32], [34.3, 14.48]], 0.11),
            (Mat::YellowPaint, &[[29.9, 14.61], [34.3, 17.77]], 0.11),
            (Mat::YellowPaint, &[[29.9, 17.9], [34.3, 21.06]], 0.11),
            (Mat::YellowPaint, &[[29.9, 21.19], [34.3, 24.35]], 0.11),
            (Mat::YellowPaint, &[[29.9, 24.48], [34.3, 27.64]], 0.11),
            (Mat::YellowPaint, &[[29.9, 27.77], [34.3, 30.93]], 0.11),
            (Mat::YellowPaint, &[[29.9, 31.06], [34.3, 34.22]], 0.11),
            (Mat::YellowPaint, &[[29.9, 34.35], [34.3, 37.51]], 0.11),
            (Mat::YellowPaint, &[[29.9, 37.64], [34.3, 40.8]], 0.11),
            (Mat::YellowPaint, &[[29.9, 40.93], [34.3, 44.09]], 0.11),
            (Mat::YellowPaint, &[[29.9, 44.22], [34.3, 47.38]], 0.11),
            (Mat::YellowPaint, &[[29.9, 47.51], [34.3, 50.67]], 0.11),
            (Mat::YellowPaint, &[[29.9, 50.8], [34.3, 53.96]], 0.11),
            (Mat::YellowPaint, &[[29.9, 54.09], [34.3, 57.25]], 0.11),
            (Mat::YellowPaint, &[[29.9, 57.38], [34.3, 60.54]], 0.11),
            (Mat::YellowPaint, &[[29.9, 60.67], [34.3, 63.83]], 0.11),
            (Mat::YellowPaint, &[[29.9, 63.96], [34.3, 67.12]], 0.11),
            (Mat::YellowPaint, &[[18.55, 2.9], [18.65, 66.8]], 0.12),
        ],
        lot: &[
            [-909.5, 828.5],
            [-976.0, 842.1],
            [-968.8, 870.4],
            [-931.0, 862.3],
            [-928.6, 868.0],
            [-901.7, 862.2],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
