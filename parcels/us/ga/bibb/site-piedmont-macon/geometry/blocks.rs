//! Each building and bridge. A later block takes the place of an earlier one where they share a wall.

use std::{borrow::Cow, sync::LazyLock};

use super::*;

pub const CREAM: Ink = C(0xcfc3a8);
const PALE: Ink = C(0xd8d2c2);
const GREY: Ink = C(0xa8a496);
const DARK: Ink = C(0x33363a);

/// Rows of windows whose sills are at 11.4 m, and every 4.2 m from there.
const fn rows(foot: f32, wide: f32, every: f32) -> Look {
    Look::Rows(Rows {
        first: 7.2 - foot,
        storey: 4.2,
        wide,
        high: 1.8,
        every,
        frame: DARK,
        ledge: None,
    })
}

/// A place in each other building on the map that stood here.
#[rustfmt::skip]
pub static ALSO: [Vec2; 12] = [
    Vec2::new(88.8, -1131.2), Vec2::new(266.4, -1175.8), Vec2::new(201.3, -1346.7), Vec2::new(202.3, -1442.8), Vec2::new(152.6, -1467.2), Vec2::new(14.2, -1299.4), Vec2::new(19.1, -1333.6), Vec2::new(83.5, -1269.5),
    Vec2::new(95.9, -1247.3), Vec2::new(55.7, -1328.2), Vec2::new(82.2, -1314.1), Vec2::new(104.5, -1274.5),
];

pub static BLOCKS: LazyLock<Vec<Block>> = LazyLock::new(|| {
    let mut all = Vec::new();
    let mut add = |plan: Vec<[f32; 2]>, foot: f32, top: f32, wall: Ink, look: Look| {
        all.push(Block {
            plan: Cow::Owned(plan),
            foot,
            top,
            wall,
            look,
        })
    };
    let r = |plan: [f32; 4]| FRAME.rect(plan);
    let o = |plan: &[[f32; 2]]| FRAME.outline(plan);
    let blank = Look::Blank;

    // The main hospital: the low parts behind, the ring of wards, and the two wings in front.
    add(r([-46.4, -66.0, 23.5, -46.5]), 4.0, 16.5, CREAM, rows(4.0, 1.6, 6.0));
    add(r([-58.0, -64.5, -46.4, -46.0]), 1.5, 13.5, CREAM, blank);
    add(r([-38.5, -46.5, 38.4, -14.3]), 4.0, 16.4, CREAM, blank);
    add(r([23.5, -66.5, 42.4, -46.5]), 4.0, 12.6, CREAM, blank);
    add(r([42.4, -54.0, 61.8, -44.8]), 4.0, 12.6, CREAM, blank);
    add(r([-61.5, -41.0, -53.4, -8.0]), 4.0, 13.1, CREAM, rows(4.0, 1.6, 6.0));
    add(r([-53.4, -50.5, -38.5, 2.3]), 4.0, 27.9, CREAM, rows(4.0, 3.4, 4.15));
    add(r([38.4, -51.0, 53.1, 2.3]), 4.0, 27.9, CREAM, rows(4.0, 3.4, 4.15));
    add(r([-38.5, -14.3, 38.4, 2.3]), 4.0, 27.9, CREAM, rows(4.0, 3.4, 4.15));
    add(r([-7.2, 2.3, 7.4, 14.8]), 4.0, 28.6, CREAM, blank);
    add(r([-31.5, 2.3, -7.2, 29.5]), 4.0, 16.4, CREAM, rows(4.0, 3.4, 4.15));
    add(r([7.4, 2.3, 39.5, 31.0]), 4.0, 16.4, CREAM, rows(4.0, 3.4, 4.15));
    add(r([-34.6, 21.8, -31.5, 29.2]), 4.0, 20.3, CREAM, blank);
    // On its roofs.
    add(r([-22.6, 11.0, -14.7, 23.8]), 16.3, 20.8, PALE, blank);
    add(r([15.2, 14.2, 31.0, 23.0]), 16.3, 20.0, PALE, blank);
    add(r([-23.2, -13.5, -5.7, -5.0]), 27.8, 34.5, PALE, blank);
    add(r([6.5, -13.5, 23.5, -5.0]), 27.8, 34.5, PALE, blank);
    add(r([-5.7, -5.6, 6.5, -5.0]), 27.8, 34.5, PALE, blank);
    add(r([-43.4, -9.5, -38.8, -3.4]), 27.8, 32.0, PALE, blank);
    add(r([38.8, -50.8, 42.6, -44.5]), 27.8, 31.4, PALE, blank);
    add(r([-19.5, -33.0, -0.5, -16.5]), 16.3, 18.5, GREY, blank);
    add(r([-37.0, -59.5, -15.0, -50.5]), 16.4, 18.8, GREY, blank);
    // The halls to building A, and A itself.
    add(r([53.1, -44.8, 61.6, -9.8]), 4.0, 16.5, CREAM, rows(4.0, 1.6, 6.0));
    add(r([53.1, -9.8, 74.5, -2.4]), 4.0, 16.5, CREAM, rows(4.0, 1.6, 6.0));
    add(r([66.0, -64.5, 74.5, -9.8]), 4.0, 16.5, CREAM, rows(4.0, 1.6, 6.0));
    add(r([67.6, -80.5, 100.0, -64.5]), 4.0, 16.5, CREAM, rows(4.0, 1.6, 4.2));
    add(r([84.5, -90.5, 92.5, -80.5]), 4.0, 14.5, CREAM, blank);
    add(r([74.5, -64.5, 100.0, 4.5]), 4.0, 24.2, CREAM, rows(4.0, 2.4, 4.2));
    add(r([100.0, -39.0, 129.5, -23.0]), 4.0, 16.4, CREAM, rows(4.0, 2.4, 4.2));
    // The emergency room in building B.
    add(r([51.5, 10.0, 64.0, 16.4]), 4.0, 12.2, CREAM, blank);
    add(r([55.0, -2.4, 64.0, 10.0]), 4.0, 12.2, CREAM, blank);
    add(r([64.0, -2.4, 74.5, 16.4]), 4.0, 16.5, CREAM, blank);
    add(
        o(&[
            [51.6, 16.4],
            [51.6, 36.0],
            [72.4, 56.7],
            [86.4, 70.3],
            [105.5, 70.3],
            [105.5, 46.2],
            [98.4, 45.8],
            [75.6, 23.5],
            [75.6, 16.4],
        ]),
        4.0,
        20.4,
        CREAM,
        rows(4.0, 2.8, 4.2),
    );
    add(r([75.6, 8.0, 87.0, 22.8]), 12.2, 13.1, PALE, blank);
    add(
        o(&[[99.5, 22.5], [86.4, 33.2], [93.9, 41.0], [106.5, 30.0]]),
        11.2,
        12.0,
        PALE,
        blank,
    );
    // Building C, with its bridge and porches.
    add(
        o(&[[-65.6, 24.8], [-88.8, 64.7], [-60.1, 81.9], [-36.8, 41.6]]),
        1.0,
        18.1,
        GREY,
        rows(1.0, 2.4, 4.0),
    );
    add(
        o(&[[-61.0, 37.0], [-49.3, 46.5], [-58.5, 65.1], [-69.0, 59.0]]),
        18.0,
        22.7,
        PALE,
        blank,
    );
    add(
        o(&[[-42.6, 2.3], [-46.2, 2.3], [-53.4, 32.4], [-49.6, 34.6]]),
        13.0,
        17.2,
        PALE,
        Look::Rows(Rows {
            first: 1.0,
            storey: 9.0,
            wide: 9.0,
            high: 1.6,
            every: 9.0,
            frame: DARK,
            ledge: None,
        }),
    );
    add(
        o(&[[-44.8, 57.2], [-49.8, 65.6], [-42.6, 69.9], [-37.8, 61.4]]),
        9.2,
        10.0,
        PALE,
        blank,
    );
    add(
        o(&[[-86.8, 70.4], [-89.4, 75.2], [-35.0, 106.4], [-32.4, 101.6]]),
        5.2,
        5.6,
        PALE,
        blank,
    );
    // Building E.
    add(r([-102.0, -16.4, -73.0, -8.4]), 1.5, 16.7, CREAM, rows(1.5, 2.4, 4.2));
    add(r([-77.5, -8.4, -73.0, 13.0]), 1.5, 16.7, CREAM, rows(1.5, 2.4, 4.2));
    add(r([-98.8, -8.4, -77.5, 12.3]), 1.5, 24.9, CREAM, rows(1.5, 2.4, 4.2));
    add(r([-119.7, -8.4, -98.8, 11.0]), 1.5, 20.7, CREAM, rows(1.5, 2.4, 4.2));
    add(r([-112.0, 11.0, -99.2, 22.0]), 1.5, 16.5, CREAM, rows(1.5, 2.4, 4.2));
    add(r([-99.2, 12.3, -80.5, 35.0]), 1.5, 20.7, CREAM, rows(1.5, 2.4, 4.2));
    add(r([-99.5, -31.8, -87.0, -16.4]), 1.5, 12.5, CREAM, rows(1.5, 2.4, 4.2));
    add(
        o(&[
            [-73.0, 0.6],
            [-61.0, -8.0],
            [-53.4, -8.0],
            [-53.4, -2.3],
            [-60.4, -2.3],
            [-73.0, 7.2],
        ]),
        12.6,
        16.7,
        PALE,
        Look::Rows(Rows {
            first: 1.0,
            storey: 9.0,
            wide: 9.0,
            high: 1.5,
            every: 9.0,
            frame: DARK,
            ledge: None,
        }),
    );
    add(r([-100.4, 35.0, -90.0, 41.4]), 7.4, 8.2, PALE, blank);
    // Building D, and the medical offices by Coliseum Drive. These are in places on the map.
    let low = |first: f32| {
        Look::Rows(Rows {
            first,
            storey: 3.8,
            wide: 2.0,
            high: 1.6,
            every: 4.0,
            frame: DARK,
            ledge: None,
        })
    };
    add(
        vec![[55.8, -1121.4], [110.6, -1150.2], [120.6, -1131.0], [65.8, -1102.3]],
        -5.5,
        4.6,
        C(0x8a6a50),
        low(2.9),
    );
    add(
        vec![
            [284.0, -1192.0],
            [320.3, -1209.7],
            [331.4, -1189.4],
            [319.5, -1182.9],
            [322.0, -1178.5],
            [294.5, -1172.5],
        ],
        -4.0,
        5.4,
        CREAM,
        low(5.6),
    );
    add(
        vec![
            [253.4, -1177.2],
            [268.7, -1149.2],
            [322.0, -1178.5],
            [315.6, -1184.8],
            [295.0, -1174.2],
            [284.0, -1192.8],
        ],
        -4.0,
        10.3,
        CREAM,
        low(2.4),
    );
    all
});
