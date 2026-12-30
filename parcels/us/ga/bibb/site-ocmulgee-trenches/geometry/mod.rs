//! The long trench of Ocmulgee Mounds, a row of pits that people of the Mississippian town dug and later let fill up, with the meadow, the mown
//! field and the trails round it.
//!
//! The ground is the map's own, which is fine here. Sources are in `docs/research/ocmulgee-mounds.md`.

use glam::{IVec2, Vec2, vec2};

use super::{ocmulgee_earth_lodge::tuft, ocmulgee_visitor_center::board, st_joseph_church::shapes::Ink::C};
use crate::{
    batch::contains,
    city::{
        world::{outdoors, parcel::*, runs::Dice},
        *,
    },
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Prehistoric trench, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "The shape of the trench and the ground, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "The trails, the mown field, the tall grass and the bushes in the trench",
            known: Known::Measured,
            from: "The county's aerial photo of 2025",
        },
        Evidence {
            what: "The board at the crossing, which the aerial photo shows only as a dark spot",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1440.0, -1568.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        built(s);
        grass(s);
    },
    ground: |s: &mut Scene, tile: IVec2| {
        for line in TRAILS {
            s.lay_path(tile, Mat::Dirt, line, 1.5, 3);
        }
    },
};

const TRAILS: [&[Vec2]; 2] = [
    &[
        Vec2::new(1385.0, -1622.0),
        Vec2::new(1398.0, -1609.0),
        Vec2::new(1408.0, -1598.0),
        Vec2::new(1416.0, -1589.5),
        Vec2::new(1424.0, -1582.0),
        Vec2::new(1431.0, -1579.6),
    ],
    &[
        Vec2::new(1397.0, -1554.0),
        Vec2::new(1400.0, -1561.0),
        Vec2::new(1411.0, -1568.0),
        Vec2::new(1425.0, -1576.0),
        Vec2::new(1431.0, -1579.6),
        Vec2::new(1449.0, -1584.5),
        Vec2::new(1462.0, -1591.0),
        Vec2::new(1476.0, -1596.0),
        Vec2::new(1488.0, -1595.5),
        Vec2::new(1499.0, -1591.5),
    ],
];
/// The ways that are mown through the meadow.
const MOWN: [&[Vec2]; 3] = [
    &[
        Vec2::new(1431.0, -1579.0),
        Vec2::new(1434.0, -1566.0),
        Vec2::new(1442.0, -1558.0),
        Vec2::new(1456.0, -1549.0),
        Vec2::new(1470.0, -1536.0),
        Vec2::new(1481.0, -1525.0),
        Vec2::new(1500.0, -1518.0),
    ],
    &[
        Vec2::new(1380.0, -1527.0),
        Vec2::new(1395.0, -1537.0),
        Vec2::new(1405.0, -1550.0),
        Vec2::new(1434.0, -1561.0),
    ],
    &[Vec2::new(1481.0, -1529.0), Vec2::new(1500.0, -1542.0)],
];
const FIELD: &[[f32; 2]] = &[
    [1438.0, -1563.0],
    [1455.0, -1571.0],
    [1475.0, -1577.5],
    [1500.0, -1583.0],
    [1500.0, -1546.0],
    [1482.0, -1533.0],
    [1470.0, -1538.0],
    [1452.0, -1554.0],
];
const BUSHES: [(Vec2, f32); 9] = [
    (Vec2::new(1443.0, -1572.0), 1.0),
    (Vec2::new(1451.5, -1574.5), 0.7),
    (Vec2::new(1459.0, -1577.3), 1.0),
    (Vec2::new(1462.0, -1579.0), 0.8),
    (Vec2::new(1469.5, -1581.5), 1.1),
    (Vec2::new(1483.0, -1586.0), 0.8),
    (Vec2::new(1414.0, -1563.5), 0.9),
    (Vec2::new(1420.5, -1565.0), 0.8),
    (Vec2::new(1427.5, -1567.5), 0.9),
];
const BOARD: Vec2 = Vec2::new(1433.2, -1562.4);

fn built(s: &mut Scene) {
    board(s, BOARD, vec2(0.3, -1.0));
    for (p, size) in BUSHES {
        outdoors::shrub(s, p, size, Mat::DarkLeaf);
    }
}

fn grass(s: &mut Scene) {
    let mut dice = Dice(909);
    for i in 0..44 {
        for j in 0..43 {
            let p = vec2(
                1381.0 + 2.7 * (i as f32 + dice.roll()),
                -1627.0 + 2.7 * (j as f32 + dice.roll()),
            );
            let (high, turn) = (0.5 + 0.5 * dice.roll(), dice.roll() * 3.0);
            let short = contains(FIELD, p)
                || TRAILS.iter().any(|line| outdoors::from_line(p, line) < 2.0)
                || MOWN.iter().any(|line| outdoors::from_line(p, line) < 2.4);
            if !short && p.x < 1499.0 && !TREES.iter().any(|[x, z, r, _]| p.distance(vec2(*x, *z)) < *r) {
                tuft(
                    s,
                    p,
                    high,
                    turn,
                    [C(0x8a7d4e), C(0x7d6a48), C(0x5f6e3a), C(0x8f6f45)][(i * 5 + j * 3) % 4],
                );
            }
        }
    }
}

/// The trees over 4.5 m high in the lidar survey: place, radius of the crown and height.
#[rustfmt::skip]
pub const TREES: [[f32; 4]; 78] = [
    [1415.5, -1539.0, 5.9, 26.1], [1389.1, -1556.8, 5.8, 24.8], [1422.6, -1622.9, 5.3, 21.9], [1404.9, -1598.2, 5.9, 21.8], [1388.1, -1624.3, 3.2, 20.7], [1387.9, -1563.8, 3.2, 22.2],
    [1422.1, -1536.5, 5.5, 23.1], [1396.7, -1517.4, 5.9, 22.5], [1399.4, -1584.9, 5.9, 20.3], [1396.4, -1593.9, 5.6, 19.8], [1447.6, -1622.0, 5.1, 21.0], [1389.8, -1549.8, 5.3, 20.8],
    [1395.4, -1557.1, 3.9, 20.7], [1482.6, -1617.0, 5.9, 21.7], [1418.8, -1546.4, 5.1, 20.9], [1408.5, -1540.2, 4.1, 20.8], [1468.7, -1609.4, 5.9, 20.5], [1389.9, -1596.9, 6.0, 18.7],
    [1391.2, -1588.4, 3.5, 18.3], [1454.4, -1618.6, 5.7, 19.0], [1446.8, -1513.5, 5.3, 20.5], [1424.1, -1551.2, 5.0, 19.5], [1393.2, -1562.6, 2.7, 18.9], [1397.7, -1603.3, 5.4, 17.4],
    [1408.0, -1590.6, 4.8, 17.6], [1474.6, -1622.4, 5.6, 19.9], [1407.7, -1584.0, 4.3, 17.5], [1428.0, -1622.1, 3.0, 17.2], [1440.6, -1513.0, 3.2, 19.7], [1472.3, -1616.8, 4.9, 20.3],
    [1462.3, -1619.7, 5.5, 18.5], [1416.6, -1529.8, 4.1, 19.0], [1484.1, -1623.7, 3.3, 19.2], [1433.1, -1550.2, 5.8, 18.2], [1398.6, -1511.6, 5.9, 19.1], [1408.0, -1535.5, 3.4, 18.4],
    [1488.5, -1620.6, 4.3, 18.9], [1467.0, -1619.1, 5.2, 18.6], [1441.0, -1621.2, 4.4, 15.9], [1427.8, -1555.5, 3.7, 17.1], [1404.0, -1578.0, 3.6, 16.0], [1409.4, -1603.1, 4.5, 15.0],
    [1389.6, -1603.6, 3.6, 14.7], [1466.6, -1624.4, 1.9, 17.0], [1409.2, -1580.0, 3.5, 14.9], [1387.3, -1591.0, 3.1, 14.5], [1445.9, -1616.4, 3.5, 14.7], [1390.7, -1518.1, 5.4, 16.5],
    [1385.8, -1601.4, 3.7, 14.1], [1405.1, -1515.9, 4.9, 16.6], [1479.6, -1609.6, 4.8, 15.8], [1416.4, -1622.6, 2.6, 12.9], [1475.1, -1605.1, 4.1, 14.8], [1427.7, -1545.4, 2.7, 14.7],
    [1412.0, -1585.7, 2.8, 13.3], [1416.7, -1522.7, 4.5, 15.2], [1396.3, -1524.4, 4.6, 14.9], [1459.0, -1613.2, 2.7, 13.5], [1391.6, -1511.4, 1.7, 15.1], [1412.2, -1598.1, 2.0, 12.6],
    [1468.6, -1602.2, 3.9, 13.4], [1424.3, -1527.0, 4.4, 14.1], [1487.5, -1612.9, 2.9, 13.8], [1478.3, -1602.9, 3.7, 12.8], [1475.1, -1612.0, 1.2, 13.5], [1422.1, -1519.9, 3.4, 13.2],
    [1463.2, -1605.3, 3.7, 11.5], [1402.4, -1522.2, 2.7, 12.5], [1439.2, -1553.3, 3.5, 11.6], [1433.6, -1556.8, 2.6, 11.2], [1390.7, -1524.1, 1.2, 11.6], [1425.6, -1531.7, 1.8, 11.2],
    [1417.3, -1517.2, 2.7, 11.5], [1430.6, -1542.5, 2.7, 9.9], [1424.4, -1543.9, 1.4, 9.8], [1461.6, -1610.1, 2.5, 8.6], [1423.2, -1516.2, 2.2, 9.6], [1426.2, -1518.2, 2.4, 7.7],
];
