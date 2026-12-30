//! 1605 Montpelier Avenue: the block of shops and restaurants of Mercer Village at the corner of Coleman and Montpelier Avenues, with its car park.
//!
//! Places are in the block coordinates of the map, and heights are above the lab's floor, 103.0 m above sea level. None of it
//! can be walked into. Sources are in `notes/linden-avenue.md` in the research cache.

use std::borrow::Cow;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    Mat, Scene,
    world::{
        campus::{self, Block, Look, Rows},
        home::*,
        kit::Model,
        parcel::*,
    },
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["P082-0035"],
    address: "1605 Montpelier Avenue",
    evidence: &[
        Evidence {
            what: "Outline, heights of the roofs, the two walls that stand over them, machines on the roof, trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025",
        },
        Evidence {
            what: "Car park and its spaces",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The front on the avenue: red brick, wide shop windows on a brick base",
            known: Known::Seen,
            from: "Street View of June 2023",
        },
        Evidence {
            what: "The walls at the sides and the back",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The insides are left out: neither a photo nor a plan of them was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

const BRICK: Ink = C(0x8d5a48);

const P0: [[f32; 2]; 14] = [
    [-1422.96, 1653.96],
    [-1399.26, 1653.31],
    [-1398.43, 1673.61],
    [-1399.54, 1674.38],
    [-1399.09, 1675.02],
    [-1407.2, 1680.66],
    [-1407.64, 1680.02],
    [-1408.81, 1680.83],
    [-1408.34, 1681.5],
    [-1415.43, 1686.43],
    [-1415.89, 1685.76],
    [-1416.64, 1686.28],
    [-1417.01, 1665.65],
    [-1422.85, 1661.42],
];

/// Shop windows, one row.
const SHOP: Look = Look::Rows(Rows {
    first: 0.35,
    storey: 9.0,
    wide: 2.3,
    high: 2.3,
    every: 3.1,
    frame: M(Mat::Charcoal),
    ledge: None,
});

static BLOCKS: [Block; 1] = [Block {
    plan: Cow::Borrowed(&P0),
    foot: 36.2,
    top: 41.1,
    wall: BRICK,
    look: SHOP,
}];

/// The machines on the roof: place, size and the height of the roof there.
const MACHINES: [([f32; 2], [f32; 3], f32); 2] = [
    ([-1411.3, 1665.0], [1.8, 1.1, 1.4], 41.1),
    ([-1405.3, 1661.0], [1.8, 1.1, 1.4], 41.1),
];

static DETAIL: Detail = Detail {
    at: Vec2::new(-1408.0, 1665.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || campus::tops(&BLOCKS),

    contents: |s| {
        campus::draw(s, &BLOCKS, C(0xd8d6cd));
        machines(s);
        HOME.draw(s, &Model::default());
    },
    ground: |s, tile| HOME.ground(s, tile),
};

fn machines(s: &mut Scene) {
    for (p, size, roof) in MACHINES {
        block(
            s,
            C(0x9a9d9e),
            Vec3::new(p[0], roof + size[1] / 2.0 - 0.02, p[1]),
            Vec3::X,
            size.into(),
        );
        drum(
            s,
            M(Mat::Charcoal),
            p,
            (roof + size[1] - 0.02, size[2] * 0.3),
            (roof + size[1] + 0.03, size[2] * 0.3),
            10,
            0.0,
        );
    }
}

/// What stands on the walls and the ground round it.
pub static HOME: Home = Home {
    at: [-1423.0, 1690.0, 0.0],
    floor: 36.5,
    lumps: &[
        ([7.8, 23.0, 8.15, 35.7], 4.5, 5.4, C(0x8d5a48)),
        ([14.8, 10.0, 15.15, 36.0], 4.5, 5.4, C(0x8d5a48)),
    ],
    yard: Yard {
        paved: &[(
            Mat::Asphalt,
            &[
                [1.5, 54.7],
                [49.4, 54.7],
                [49.4, 37.8],
                [34.0, 27.4],
                [29.0, 21.5],
                [25.6, 21.5],
                [25.6, 37.4],
                [1.5, 37.4],
            ],
        )],
        paths: &[
            (Mat::WhitePaint, &[[27.0, 53.0], [32.0, 53.0]], 0.1),
            (Mat::WhitePaint, &[[27.0, 50.33], [32.0, 50.33]], 0.1),
            (Mat::WhitePaint, &[[27.0, 47.67], [32.0, 47.67]], 0.1),
            (Mat::WhitePaint, &[[27.0, 45.0], [32.0, 45.0]], 0.1),
            (Mat::WhitePaint, &[[27.0, 42.33], [32.0, 42.33]], 0.1),
            (Mat::WhitePaint, &[[27.0, 39.67], [32.0, 39.67]], 0.1),
            (Mat::WhitePaint, &[[27.0, 37.0], [32.0, 37.0]], 0.1),
            (Mat::WhitePaint, &[[27.0, 34.33], [32.0, 34.33]], 0.1),
            (Mat::WhitePaint, &[[27.0, 31.67], [32.0, 31.67]], 0.1),
            (Mat::WhitePaint, &[[27.0, 29.0], [32.0, 29.0]], 0.1),
            (Mat::WhitePaint, &[[43.5, 53.0], [48.5, 53.0]], 0.1),
            (Mat::WhitePaint, &[[43.5, 50.0], [48.5, 50.0]], 0.1),
            (Mat::WhitePaint, &[[43.5, 47.0], [48.5, 47.0]], 0.1),
            (Mat::WhitePaint, &[[43.5, 44.0], [48.5, 44.0]], 0.1),
            (Mat::WhitePaint, &[[43.5, 41.0], [48.5, 41.0]], 0.1),
            (Mat::WhitePaint, &[[43.5, 38.0], [48.5, 38.0]], 0.1),
            (Mat::WhitePaint, &[[2.0, 54.4], [2.0, 49.6]], 0.1),
            (Mat::WhitePaint, &[[4.86, 54.4], [4.86, 49.6]], 0.1),
            (Mat::WhitePaint, &[[7.71, 54.4], [7.71, 49.6]], 0.1),
            (Mat::WhitePaint, &[[10.57, 54.4], [10.57, 49.6]], 0.1),
            (Mat::WhitePaint, &[[13.43, 54.4], [13.43, 49.6]], 0.1),
            (Mat::WhitePaint, &[[16.29, 54.4], [16.29, 49.6]], 0.1),
            (Mat::WhitePaint, &[[19.14, 54.4], [19.14, 49.6]], 0.1),
            (Mat::WhitePaint, &[[22.0, 54.4], [22.0, 49.6]], 0.1),
            (Mat::Mulch, &[[22.6, 52.0], [24.4, 52.0]], 1.8),
            (Mat::Mulch, &[[40.6, 51.0], [42.4, 51.0]], 1.8),
            (Mat::Mulch, &[[29.1, 49.5], [30.9, 49.5]], 1.8),
            (Mat::Mulch, &[[5.1, 52.0], [6.9, 52.0]], 1.8),
            (Mat::Mulch, &[[24.6, 45.0], [26.4, 45.0]], 1.8),
            (Mat::Mulch, &[[24.1, 41.0], [25.9, 41.0]], 1.8),
        ],
        trees: &[
            [-1395.0, 1668.6, 3.5, 15.7],
            [-1399.5, 1638.0, 2.0, 11.6],
            [-1381.5, 1639.0, 5.5, 9.3],
            [-1423.5, 1665.0, 3.0, 9.1],
            [-1393.0, 1640.5, 6.0, 8.9],
            [-1397.6, 1657.8, 2.5, 8.5],
            [-1370.0, 1647.5, 6.0, 8.2],
            [-1417.0, 1638.0, 4.5, 7.6],
            [-1423.0, 1647.0, 5.5, 7.0],
            [-1397.5, 1645.0, 3.5, 6.5],
            [-1398.0, 1649.0, 3.5, 6.4],
            [-1397.6, 1653.3, 2.5, 7.5],
            [-1373.3, 1648.0, 4.0, 6.7],
            [-1374.5, 1653.0, 5.0, 5.1],
        ],
        lot: &[
            [-1369.7, 1634.66],
            [-1422.14, 1635.02],
            [-1428.05, 1642.36],
            [-1428.24, 1662.05],
            [-1420.15, 1668.87],
            [-1419.8, 1690.21],
            [-1393.73, 1671.89],
            [-1388.5, 1664.48],
            [-1371.91, 1652.82],
            [-1369.59, 1648.9],
        ],
        ..Yard::EMPTY
    },
    ..Home::EMPTY
};
