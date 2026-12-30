//! Booker T. Washington Park, with its pool, bath house and playground behind the center on Monroe Street.
//!
//! Places are on the map, read from the county's aerial photo of early 2025. See `world::park`. The notes are in `notes/county-parks.md` in the
//! research cache.

use glam::Vec2;

use super::st_joseph_church::shapes::Ink::C;
use crate::{
    city::{
        Mat,
        world::{parcel::*, park::*},
    },
    park_detail,
};

pub static PARCEL: Parcel = Parcel {
    address: "Booker T. Washington Park, 401 Monroe Street",
    evidence: &[
        Evidence {
            what: "Courts, walks, play grounds, fences and what stands in them: places and sizes",
            known: Known::Measured,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "The ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Colours, and what kind of thing each is",
            known: Known::Seen,
            from: "The county aerial photo of early 2025",
        },
        Evidence {
            what: "Heights, and the make of the play sets, tables, benches and fences",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

pub static PARK: Park = Park {
    name: "Booker T. Washington Park",
    areas: &[
        Area(
            Mat::Concrete,
            3,
            &[[-1394.3, 317.6], [-1370.0, 311.0], [-1361.8, 345.0], [-1385.5, 351.6]],
        ),
        Area(
            Mat::Concrete,
            3,
            &[
                [-1370.0, 311.0],
                [-1369.0, 310.8],
                [-1361.2, 338.0],
                [-1358.4, 338.2],
                [-1358.6, 343.0],
                [-1352.0, 350.6],
                [-1360.0, 355.4],
                [-1361.0, 345.0],
            ],
        ),
        Area(
            Mat::Asphalt,
            2,
            &[[-1402.6, 292.0], [-1372.0, 283.0], [-1366.0, 306.0], [-1398.0, 312.6]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-1366.6, 360.0],
                [-1356.4, 357.8],
                [-1354.6, 366.6],
                [-1352.6, 368.6],
                [-1352.4, 372.6],
                [-1355.0, 376.4],
                [-1358.4, 376.2],
                [-1366.4, 369.6],
            ],
        ),
        Area(
            Mat::Dirt,
            2,
            &[[-1385.4, 351.8], [-1379.0, 350.2], [-1376.8, 356.2], [-1383.6, 357.6]],
        ),
    ],
    walks: &[
        Walk(
            Mat::Concrete,
            1.9,
            &[
                [-1424.0, 328.2],
                [-1410.0, 326.4],
                [-1402.4, 319.6],
                [-1396.0, 315.0],
                [-1388.0, 312.8],
                [-1376.6, 310.2],
                [-1367.6, 309.6],
            ],
        ),
        Walk(
            Mat::Concrete,
            1.0,
            &[[-1366.6, 309.8], [-1362.6, 311.6], [-1356.6, 317.6]],
        ),
        Walk(
            Mat::Concrete,
            2.1,
            &[
                [-1423.6, 330.0],
                [-1405.6, 349.0],
                [-1396.4, 358.2],
                [-1387.6, 371.6],
                [-1380.4, 391.0],
            ],
        ),
        Walk(
            Mat::Concrete,
            1.8,
            &[
                [-1387.2, 370.6],
                [-1387.0, 365.6],
                [-1383.6, 361.6],
                [-1376.0, 359.0],
                [-1358.0, 354.6],
            ],
        ),
        Walk(
            Mat::Concrete,
            1.7,
            &[
                [-1355.4, 353.0],
                [-1345.6, 355.6],
                [-1341.8, 362.0],
                [-1340.2, 369.0],
                [-1340.2, 374.6],
            ],
        ),
        Walk(Mat::Concrete, 1.4, &[[-1358.4, 338.4], [-1345.6, 335.2]]),
    ],
    nets: &[Net(
        1.8,
        Mat::Charcoal,
        &[
            [-1377.6, 354.4],
            [-1384.4, 356.4],
            [-1394.4, 317.4],
            [-1370.2, 310.9],
            [-1362.4, 344.6],
        ],
    )],
    lows: &[
        Low(
            0.3,
            0.4,
            Mat::Concrete,
            &[[-1371.2, 361.8], [-1367.6, 373.0], [-1364.6, 372.6]],
        ),
        Low(0.3, 0.4, Mat::Concrete, &[[-1366.4, 377.0], [-1365.2, 381.2]]),
        Low(
            0.25,
            0.3,
            Mat::Concrete,
            &[[-1381.4, 363.8], [-1377.4, 376.6], [-1375.0, 386.0]],
        ),
    ],
    set: &[
        Fix(
            Set::Tower(C(0xe0a02c), C(0x2c4a96), C(0x2c4a96)),
            [-1358.4, 369.0, 85.0],
        ),
        Fix(Set::Dome(0.95, C(0xe0a02c)), [-1364.0, 367.7, 0.0]),
        Fix(Set::Rider(C(0x2c4a96)), [-1361.2, 362.0, 60.0]),
        Fix(Set::Swings(1, C(0x3d464c)), [-1396.4, 311.0, 10.0]),
        Fix(Set::Table, [-1365.4, 315.8, 75.0]),
        Fix(Set::Table, [-1362.2, 326.0, 75.0]),
        Fix(Set::Table, [-1343.4, 362.8, 80.0]),
        Fix(Set::Bench, [-1358.6, 341.6, 260.0]),
        Fix(Set::Bench, [-1382.4, 359.4, 160.0]),
        Fix(Set::Lamp(4.6, 1), [-1392.6, 316.4, 20.0]),
        Fix(Set::Lamp(4.6, 1), [-1377.2, 312.4, 100.0]),
        Fix(Set::Lamp(4.6, 1), [-1395.8, 350.6, 200.0]),
        Fix(Set::Lamp(4.6, 1), [-1384.4, 368.6, 0.0]),
        Fix(Set::Lamp(4.6, 1), [-1372.0, 359.5, 90.0]),
        Fix(Set::Lamp(4.6, 1), [-1343.0, 369.2, 180.0]),
        Fix(Set::Lamp(4.6, 1), [-1363.2, 322.8, 0.0]),
        Fix(Set::Post(1.2, 0.8, C(0x8d8a82)), [-1394.2, 341.8, 0.0]),
    ],
    pools: &[&[[-1387.2, 322.2], [-1375.2, 319.0], [-1369.4, 340.6], [-1381.6, 344.0]]],
    walk: ([-1388.0, 366.0], [-1376.0, 345.0], 46.0),
    ..Park::EMPTY
};
park_detail!(Vec2::new(-1378.0, 345.6), true);
