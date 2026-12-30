//! The steps at the door, the drive, the walks and the planting.

use std::sync::LazyLock;

use super::*;

/// The height of the door's sill.
pub const SILL: f32 = 40.45;
const DOOR: f32 = 1676.8;
pub const SHELTER: [f32; 4] = [-1250.0, 1662.2, -1241.0, 1668.4];

const DRIVE: &[[f32; 2]] = &[
    [-1219.8, 1657.4],
    [-1217.0, 1659.2],
    [-1215.2, 1662.4],
    [-1215.0, 1666.0],
    [-1215.0, 1672.2],
    [-1213.2, 1672.2],
    [-1213.0, 1668.6],
    [-1208.0, 1669.8],
    [-1205.4, 1670.6],
    [-1205.4, 1667.4],
    [-1209.6, 1663.4],
    [-1211.0, 1657.4],
];
const WALKS: [(&[Vec2], f32); 3] = [
    (
        &[vec2(-1214.1, 1671.6), vec2(-1213.8, 1676.8), vec2(-1218.0, 1676.8)],
        2.4,
    ),
    (
        &[
            vec2(-1254.0, 1693.2),
            vec2(-1236.0, 1693.2),
            vec2(-1220.0, 1692.9),
            vec2(-1213.8, 1687.0),
            vec2(-1213.8, 1676.8),
        ],
        1.8,
    ),
    (
        &[vec2(-1246.2, 1693.2), vec2(-1246.2, 1688.6), vec2(-1244.2, 1688.6)],
        1.6,
    ),
];

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let wall = BAY[2] + 0.12;
    let edge = BAY[2] + 1.15;
    m.floor(
        rect([wall - 0.1, DOOR - 1.5, edge, DOOR + 1.5]),
        SILL,
        0.1,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.show(
        Mat::Concrete,
        rect([wall, DOOR - 1.5, edge, DOOR + 1.5]),
        39.0,
        SILL - 0.1,
    );
    let foot = vec2(edge + 1.7, DOOR);
    let low = map::ground(foot);
    outdoors::steps(&mut m, foot, vec2(edge, DOOR), 3.0, [low, SILL], Mat::Concrete);
    outdoors::handrail(&mut m, foot, vec2(edge, DOOR), [low, SILL], Mat::Metal);
    m
});

/// The blocks of stone on each side of the steps, in two heights, with the bases of the columns.
fn cheeks() -> [[f32; 4]; 4] {
    let part = |z0: f32, z1: f32, deep: f32| [BAY[2], DOOR + z0, BAY[2] + deep, DOOR + z1];
    [
        part(-3.95, -1.55, 1.0),
        part(-2.6, -1.55, 2.5),
        part(1.55, 3.95, 1.0),
        part(1.55, 2.6, 2.5),
    ]
}

pub fn posts() -> impl Iterator<Item = Vec2> {
    let [x0, z0, x1, z1] = SHELTER;
    [x0, (x0 + x1) / 2.0, x1]
        .into_iter()
        .flat_map(move |x| [vec2(x, z0 + 0.1), vec2(x, z1 - 0.3)])
}

fn bushes() -> impl Iterator<Item = (Vec2, f32)> {
    let row = |x: f32, z0: f32, z1: f32, size: f32| {
        (0..=((z1 - z0) / 1.4) as usize).map(move |i| (vec2(x, z0 + i as f32 * 1.4), size))
    };
    let north = (0..5).map(|i| (vec2(-1235.6 + i as f32 * 2.3, 1660.4), 0.75));
    row(-1221.4, 1663.4, 1669.6, 0.6)
        .chain(row(-1218.6, 1679.6, 1682.6, 0.5))
        .chain(row(-1218.6, 1671.0, 1674.0, 0.5))
        .chain(row(-1221.4, 1684.4, 1690.4, 0.6))
        .chain(north)
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Mulch, &rect([-1222.6, 1662.0, -1220.4, 1670.6]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1222.6, 1683.0, -1220.4, 1691.4]), 1);
    s.lay(tile, Mat::Mulch, &rect([-1236.8, 1659.4, -1225.0, 1661.6]), 1);
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::Concrete, line, wide, 2);
    }
    s.lay(tile, Mat::Concrete, DRIVE, 3);
    s.lay(tile, Mat::Concrete, &rect(SHELTER), 2);
}

pub fn draw(s: &mut Scene) {
    for (i, [x0, z0, x1, z1]) in cheeks().into_iter().enumerate() {
        // The first of each pair is the base of the columns, which is drawn with the front.
        if i % 2 == 1 {
            for (far, top) in [(x1, 39.95), (x1 - 0.75, 40.45)] {
                cube(s, STONE, [x0 + 0.96, far], [38.6, top - 0.12], [z0, z1]);
                cube(
                    s,
                    PALE,
                    [x0 + 1.01, far + 0.05],
                    [top - 0.12, top],
                    [z0 - 0.02, z1 + 0.02],
                );
            }
        }
    }
    for (p, size) in bushes() {
        shrub(s, p, size, Mat::DarkLeaf);
    }
}
