//! The steps at the door and from Coleman Avenue, the brick walks, the fountain circle, and the patio.

use std::{
    f32::consts::{FRAC_PI_2, FRAC_PI_4},
    sync::LazyLock,
};

use super::*;

/// The height of the door's sill.
pub const SILL: f32 = 38.85;
const DOOR: f32 = -1189.95;
/// The gate on Coleman Avenue: the foot and the head of its steps.
const GATE: [Vec2; 2] = [vec2(-1190.4, 1586.0), vec2(-1190.4, 1592.6)];
const CIRCLE: Vec2 = vec2(-1172.0, 1639.0);
const FORECOURT: &[[f32; 2]] = &[
    [-1200.0, 1613.2],
    [-1199.6, 1611.4],
    [-1195.0, 1609.4],
    [-1192.0, 1604.0],
    [-1191.9, 1592.6],
    [-1188.9, 1592.6],
    [-1187.4, 1603.0],
    [-1180.0, 1610.4],
    [-1180.0, 1612.6],
];
const PATIO: &[[f32; 2]] = &[
    [-1213.0, 1629.6],
    [-1213.0, 1650.4],
    [-1209.0, 1649.6],
    [-1204.0, 1647.0],
    [-1201.2, 1642.4],
    [-1200.8, 1637.0],
    [-1203.0, 1632.8],
    [-1207.0, 1630.6],
];
const WALKS: [(&[Vec2], f32); 4] = [
    (
        &[
            vec2(-1199.0, 1612.2),
            vec2(-1204.6, 1612.8),
            vec2(-1209.4, 1616.4),
            vec2(-1211.8, 1622.0),
            vec2(-1212.0, 1629.8),
        ],
        2.2,
    ),
    (&[vec2(-1171.8, 1627.6), vec2(-1171.8, 1634.0)], 2.0),
    (
        &[
            vec2(-1171.8, 1644.0),
            vec2(-1171.6, 1650.0),
            vec2(-1168.0, 1653.0),
            vec2(-1160.0, 1649.4),
            vec2(-1151.0, 1645.0),
        ],
        2.2,
    ),
    (
        &[
            vec2(-1181.0, 1611.4),
            vec2(-1174.0, 1615.6),
            vec2(-1171.8, 1620.0),
            vec2(-1171.8, 1627.6),
        ],
        2.0,
    ),
];
const UMBRELLAS: [Vec2; 3] = [vec2(-1203.6, 1634.6), vec2(-1202.9, 1638.4), vec2(-1204.0, 1643.0)];
/// The low walls round the machines behind the hall.
const PEN: [f32; 4] = [-1204.4, 1660.0, -1198.4, 1666.8];
const BENCHES: [(Vec2, Vec2); 4] = [
    (vec2(-1176.4, 1639.0), vec2(1.0, 0.0)),
    (vec2(-1167.6, 1639.0), vec2(-1.0, 0.0)),
    (vec2(-1187.2, 1600.0), vec2(-1.0, 0.0)),
    (vec2(-1193.7, 1600.0), vec2(1.0, 0.0)),
];

/// The walls along the avenue, on each side of the gate.
const STREET: [[Vec2; 2]; 2] = [
    [vec2(-1235.2, 1586.4), vec2(-1192.4, 1586.4)],
    [vec2(-1188.4, 1586.4), vec2(-1160.0, 1586.4)],
];

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let front = TOWER[1];
    m.floor(
        rect([DOOR - 2.4, front - 1.5, DOOR + 2.4, front + 0.02]),
        SILL,
        0.1,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.show(
        Mat::Concrete,
        rect([DOOR - 2.4, front - 1.5, DOOR + 2.4, front]),
        37.4,
        SILL - 0.1,
    );
    let foot = vec2(DOOR, front - 2.9);
    outdoors::steps(
        &mut m,
        foot,
        vec2(DOOR, front - 1.5),
        4.8,
        [map::ground(foot), SILL],
        Mat::Concrete,
    );
    m
});

/// The piers at the gate, the rim of the fountain, and the four at the corners of its circle.
fn piers() -> impl Iterator<Item = Vec2> {
    let around = (0..4).map(|i| CIRCLE + Vec2::from_angle(FRAC_PI_4 + i as f32 * FRAC_PI_2) * 4.7);
    [vec2(-1192.8, 1590.4), vec2(-1188.0, 1590.4)].into_iter().chain(around)
}

/// Low evergreens along the foot of the front.
fn bushes() -> impl Iterator<Item = Vec2> {
    let row = |x0: f32, x1: f32, z: f32| (0..=((x1 - x0) / 1.3) as usize).map(move |i| vec2(x0 + i as f32 * 1.3, z));
    row(-1205.8, -1199.4, 1617.8)
        .chain(row(-1197.4, -1193.9, 1613.9))
        .chain(row(-1185.6, -1182.0, 1613.9))
        .chain(row(-1180.6, -1175.0, 1617.8))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::Concrete, line, wide, 1);
    }
    s.lay(tile, Mat::RedPaver, FORECOURT, 2);
    s.lay(tile, Mat::RedPaver, PATIO, 2);
    s.lay(tile, Mat::Mulch, &round(vec2(-1208.0, 1637.4), 2.4, 16), 3);
    s.lay(tile, Mat::Concrete, &round(CIRCLE, 5.9, 32), 2);
    s.lay(tile, Mat::RedPaver, &round(CIRCLE, 5.4, 32), 3);
    s.lay(tile, Mat::Mulch, &rect([-1206.6, 1616.4, -1198.2, 1619.0]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1181.6, 1616.4, -1174.3, 1619.0]), 1);
    s.lay(tile, Mat::Concrete, &rect([-1192.0, 1584.0, -1188.8, 1592.6]), 1);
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
    for (a, b) in STREET.iter().flat_map(|line| outdoors::pieces(line, 2.0)) {
        let p = (a + b) / 2.0;
        let grounds = [-0.8, 0.8].map(|off| map::ground(p + Vec2::Y * off));
        let top = grounds[0].max(grounds[1]) + 0.35;
        let low = grounds[0].min(grounds[1]) - 0.4;
        cube(s, BRICK, [a.x, b.x], [low, top], [p.y - 0.18, p.y + 0.18]);
        cube(s, C(0xc9c2b2), [a.x, b.x], [top, top + 0.1], [p.y - 0.25, p.y + 0.25]);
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
    for (p, out) in BENCHES {
        bench(s, p, out, Mat::Charcoal);
    }
    for p in bushes() {
        shrub(s, p, 0.55, Mat::DarkLeaf);
    }
    // The fountain: a basin of four lobes, with a bowl on a stem.
    let y = map::ground(CIRCLE);
    let stone = C(0xc9c2b2);
    for i in 0..4 {
        let p = CIRCLE + Vec2::from_angle(i as f32 * FRAC_PI_2) * 0.75;
        lathe(
            s,
            stone,
            [p.x, p.y],
            &[(y - 0.2, 0.8), (y + 0.42 + i as f32 * 0.002, 0.8)],
            14,
            0.0,
        );
        lathe(
            s,
            M(Mat::Water),
            [p.x, p.y],
            &[(y + 0.4, 0.62), (y + 0.44 + i as f32 * 0.002, 0.62)],
            14,
            0.0,
        );
    }
    lathe(
        s,
        stone,
        [CIRCLE.x, CIRCLE.y],
        &[
            (y + 0.3, 0.22),
            (y + 1.0, 0.12),
            (y + 1.15, 0.5),
            (y + 1.25, 0.55),
            (y + 1.25, 0.1),
            (y + 1.6, 0.05),
        ],
        12,
        0.0,
    );
    // Orange umbrellas over the tables of the patio.
    for p in UMBRELLAS {
        let y = map::ground(p);
        drum(s, M(Mat::Metal), [p.x, p.y], (y + 0.7, 0.55), (y + 0.75, 0.55), 12, 0.0);
        drum(s, M(Mat::Metal), [p.x, p.y], (y - 0.05, 0.05), (y + 2.6, 0.04), 6, 0.0);
        drum(s, C(0xd2612a), [p.x, p.y], (y + 2.15, 1.3), (y + 2.65, 0.03), 8, 0.0);
    }
    s.mat(Mat::DarkLeaf)
        .tuft(up(vec2(-1208.0, 1637.4), 0.8), Vec3::new(1.5, 1.0, 1.5));
    let [x0, z0, x1, z1] = PEN;
    let y = map::ground(vec2(x0, z1)).min(map::ground(vec2(x0, z0))) - 0.4;
    cube(s, BRICK, [x0, x1], [y, 40.8], [z0, z0 + 0.25]);
    cube(s, BRICK, [x0, x1], [y, 40.8], [z1 - 0.25, z1]);
    cube(s, BRICK, [x0, x0 + 0.25], [y, 40.8], [z0 + 0.25, z1 - 0.25]);
    cube(s, BRICK, [x1 - 0.25, x1], [y, 40.8], [z0 + 0.25, z1 - 0.25]);
    for z in [1661.8, 1664.6] {
        cube(s, M(Mat::Steel), [-1203.2, -1200.0], [39.0, 40.6], [z - 0.9, z + 0.9]);
    }
}
