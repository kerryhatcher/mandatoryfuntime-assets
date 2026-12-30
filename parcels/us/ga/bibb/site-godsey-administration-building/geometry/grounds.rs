//! The steps at the north door, the walks and paving, and the planting.

use super::*;

/// The height of the north door's sill.
pub const SILL: f32 = 37.0;
const DOOR: f32 = -1129.3;
/// The gate on Coleman Avenue, with the steps up from it.
const GATE: [Vec2; 2] = [vec2(-1129.4, 1586.2), vec2(-1129.4, 1592.4)];
const APRON: &[[f32; 2]] = &[
    [-1135.0, 1636.4],
    [-1124.0, 1636.0],
    [-1114.0, 1636.2],
    [-1112.0, 1633.0],
    [-1111.2, 1625.0],
    [-1106.6, 1624.6],
    [-1105.4, 1636.0],
    [-1104.0, 1650.0],
    [-1108.0, 1649.4],
    [-1118.0, 1644.6],
    [-1126.0, 1640.2],
    [-1133.0, 1640.4],
    [-1137.4, 1643.4],
    [-1138.6, 1641.8],
];
const WALKS: [(&[Vec2], f32, Mat); 4] = [
    (&[vec2(-1129.4, 1592.4), vec2(-1129.3, 1608.6)], 3.2, Mat::RedPaver),
    (
        &[
            vec2(-1163.0, 1611.8),
            vec2(-1150.0, 1611.6),
            vec2(-1140.0, 1610.4),
            vec2(-1129.3, 1608.6),
            vec2(-1116.0, 1609.2),
            vec2(-1109.6, 1613.0),
            vec2(-1108.8, 1625.0),
        ],
        2.2,
        Mat::RedPaver,
    ),
    (
        &[vec2(-1137.6, 1642.4), vec2(-1152.0, 1646.2), vec2(-1168.4, 1653.6)],
        2.4,
        Mat::Concrete,
    ),
    (
        &[vec2(-1151.0, 1612.0), vec2(-1151.0, 1636.0), vec2(-1144.0, 1642.8)],
        1.6,
        Mat::Concrete,
    ),
];
/// The machines north-east of the building, inside a fence.
const PEN: [f32; 4] = [-1104.8, 1608.2, -1099.2, 1618.6];

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let wall = 1612.0;
    m.floor(
        rect([DOOR - 1.9, wall - 1.5, DOOR + 1.9, wall + 0.02]),
        SILL - 0.003,
        0.1,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.show(
        Mat::Concrete,
        rect([DOOR - 1.9, wall - 1.5, DOOR + 1.9, wall]),
        34.9,
        SILL - 0.1,
    );
    // The balcony on the west, and the way in through the porch.
    m.floor(
        rect([-1148.98, 1622.52, -1146.25, 1625.68]),
        39.64,
        0.1,
        Mat::Trim,
        Mat::Trim,
    );
    let (foot, head) = (vec2(DOOR, wall - 3.9), vec2(DOOR, wall - 1.5));
    let low = map::ground(foot);
    outdoors::steps(&mut m, foot, head, 3.4, [low, SILL], Mat::Concrete);
    for way in [-1.0, 1.0] {
        let aside = Vec2::X * way * 1.78;
        outdoors::handrail(&mut m, foot + aside, head + aside, [low, SILL], Mat::Metal);
        outdoors::handrail(
            &mut m,
            head + aside,
            vec2(DOOR, wall - 0.35) + aside,
            [SILL, SILL],
            Mat::Metal,
        );
    }
    m
});

fn bushes() -> impl Iterator<Item = (Vec2, f32)> {
    let row = |x0: f32, x1: f32, z: f32, size: f32| {
        (0..=((x1 - x0) / (size * 2.2)) as usize).map(move |i| (vec2(x0 + i as f32 * size * 2.2, z), size))
    };
    row(-1141.6, -1135.6, 1635.8, 0.7)
        .chain(row(-1122.0, -1116.0, 1635.7, 0.65))
        .chain(row(-1136.0, -1132.6, 1613.6, 0.75))
        .chain(row(-1126.0, -1122.0, 1612.9, 0.75))
        .chain(row(-1143.4, -1137.6, 1612.2, 0.6))
}

fn piers() -> impl Iterator<Item = Vec2> {
    [-1131.9, -1126.9].into_iter().map(|x| vec2(x, 1590.8))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for (line, wide, mat) in WALKS {
        s.lay_path(tile, mat, line, wide, 2);
    }
    s.lay(tile, Mat::Concrete, APRON, 3);
    s.lay(tile, Mat::Concrete, &rect([-1131.0, 1584.4, -1127.8, 1592.4]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1142.4, 1634.5, -1134.8, 1636.4]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1123.0, 1634.5, -1115.1, 1636.0]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1144.0, 1611.0, -1131.4, 1615.0]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1127.0, 1611.6, -1121.0, 1615.0]), 1);
}

pub fn draw(s: &mut Scene) {
    // The steps from the avenue follow the ground, so a player who walks on it walks on them.
    let rise = map::ground(GATE[1]) - map::ground(GATE[0]);
    let count = (rise / 0.15).round().max(2.0) as usize;
    let deep = GATE[0].distance(GATE[1]) / count as f32;
    for i in 0..count {
        let p = GATE[0] + Vec2::Y * (i as f32 + 0.5) * deep;
        s.tinted(if i % 2 == 0 { 0xb9b2a4 } else { 0xaaa394 }, |batch| {
            batch.block(up(p, -0.12), Vec3::X, Vec3::new(3.2, 0.42, deep))
        });
    }
    for p in piers() {
        let y = map::ground(p);
        cube(
            s,
            BRICK,
            [p.x - 0.35, p.x + 0.35],
            [y - 0.4, y + 1.05],
            [p.y - 0.35, p.y + 0.35],
        );
        cube(
            s,
            C(0xc9c2b2),
            [p.x - 0.42, p.x + 0.42],
            [y + 1.05, y + 1.17],
            [p.y - 0.42, p.y + 0.42],
        );
    }
    for (p, size) in bushes() {
        shrub(s, p, size, Mat::DarkLeaf);
    }
    let [x0, z0, x1, z1] = PEN;
    outdoors::fence(
        s,
        &[vec2(x0, z0), vec2(x1, z0), vec2(x1, z1), vec2(x0, z1), vec2(x0, z0)],
        1.8,
        (0.16, 0.03),
        Mat::Metal,
    );
    let y = map::ground(vec2(-1102.0, 1613.0));
    cube(
        s,
        M(Mat::Steel),
        [-1103.6, -1100.2],
        [y - 0.4, y + 2.1],
        [1610.0, 1615.6],
    );
    for i in 0..6 {
        let at = [-1102.7 + (i % 2) as f32 * 1.6, 1611.0 + (i / 2) as f32 * 1.8];
        lathe(s, M(Mat::Metal), at, &[(y + 2.1, 0.6), (y + 2.25, 0.6)], 12, 0.0);
    }
}
