//! The pickleball house, the restrooms and the pavilion.

use super::{features::PATIO, *};
use crate::city::world::kit::Frame;

pub const HOUSE: [f32; 4] = [-1075.1, 1342.8, -1059.4, 1357.4];
pub const HOUSE_ROOF: [f32; 2] = [36.4, 39.1];
/// The white metal roof on the south side of the house.
const PORCH: [f32; 4] = [-1075.4, 1357.4, -1059.2, 1362.4];
const PORCH_ROOF: [f32; 2] = [35.8, 36.2];
pub const RESTROOMS: [f32; 4] = [-1095.6, 1452.0, -1088.1, 1460.3];
pub const RESTROOMS_ROOF: [f32; 2] = [34.4, 35.4];
/// The pavilion, which stands askew: `u` runs along it.
const PAVILION: Frame = Frame {
    origin: Vec2::new(-1077.0, 1482.4),
    u: Vec2::new(0.5863, 0.8101),
    v: Vec2::new(0.8101, -0.5863),
};
const LONG: f32 = 12.96;
const WIDE: f32 = 8.05;
const PAVILION_ROOF: [f32; 2] = [34.0, 35.9];

pub fn masses() -> [(Vec<[f32; 2]>, f32, f32); 2] {
    [
        (rect(HOUSE), 31.5, HOUSE_ROOF[1]),
        (rect(RESTROOMS), 30.0, RESTROOMS_ROOF[1]),
    ]
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    masses()
        .into_iter()
        .map(|m| (m.0, m.2))
        .chain([
            (rect(PORCH), PORCH_ROOF[1]),
            (PAVILION.rect([0.0, 0.0, LONG, WIDE]), PAVILION_ROOF[1]),
        ])
        .collect()
}

fn porch_posts() -> impl Iterator<Item = Vec2> {
    (0..5).map(|i| {
        vec2(
            PORCH[0] + 0.4 + i as f32 * (PORCH[2] - PORCH[0] - 0.8) / 4.0,
            PORCH[3] - 0.4,
        )
    })
}

fn pavilion_posts() -> impl Iterator<Item = Vec2> {
    (0..4).flat_map(|i| [0.8, WIDE - 0.8].map(|v| PAVILION.at(0.8 + i as f32 * (LONG - 1.6) / 3.0, v)))
}

/// The tables under the pavilion, and south of the house, with the way that each lies.
fn tables() -> Vec<(Vec2, Vec2)> {
    let inside = (0..3).flat_map(|i| [2.7, 5.4].map(|v| (PAVILION.at(2.8 + i as f32 * 3.7, v), PAVILION.u)));
    inside
        .chain([vec2(-1083.2, 1365.6), vec2(-1072.0, 1367.6), vec2(-1063.8, 1366.4)].map(|p| (p, Vec2::X)))
        .collect()
}

/// The white frame round a doorway that is `half` as wide on each side of `u`.
fn doorway(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    for side in [-1.0, 1.0] {
        let at = u + side * (half + 0.05);
        slab(s, M(Mat::Trim), f, [at - 0.05, at + 0.05], [low, high], [0.0, 0.05]);
    }
    slab(
        s,
        M(Mat::Trim),
        f,
        [u - half - 0.1, u + half + 0.1],
        [high, high + 0.1],
        [0.0, 0.05],
    );
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = HOUSE;
    // `inside` has the brick walls of both buildings.
    cube(
        s,
        M(Mat::Trim),
        [x0 - 0.55, x1 + 0.55],
        [HOUSE_ROOF[0] - 0.12, HOUSE_ROOF[0]],
        [z0 - 0.55, z1 + 0.35],
    );
    s.hip(
        Mat::BrownShingle,
        [x0 - 0.6, z0 - 0.6, x1 + 0.6, z1 + 0.4],
        HOUSE_ROOF[0],
        HOUSE_ROOF[1],
    );
    let zm = (z0 + z1) / 2.0;
    let xm = (x0 + x1) / 2.0;
    let sides = [
        Face::new(Vec3::new(xm, 0.0, z0), Vec3::NEG_Z),
        Face::new(Vec3::new(xm, 0.0, z1), Vec3::Z),
        Face::new(Vec3::new(x0, 0.0, zm), Vec3::NEG_X),
        Face::new(Vec3::new(x1, 0.0, zm), Vec3::X),
    ];
    for (i, f) in sides.into_iter().enumerate() {
        for u in [-5.4, -2.7, 2.7, 5.4] {
            slab(s, M(Mat::Trim), f, [u - 0.62, u + 0.62], [33.95, 35.55], [0.0, 0.05]);
            panel(s, PANE, f, [u - 0.52, u + 0.52], [34.05, 35.45], 0.06);
            slab(s, M(Mat::Trim), f, [u - 0.52, u + 0.52], [34.72, 34.78], [0.06, 0.08]);
        }
        if i < 2 {
            doorway(
                s,
                f,
                0.0,
                inside::WAY,
                [inside::HOUSE_FLOOR, inside::HOUSE_FLOOR + 2.13],
            );
        }
    }
    s.letters(
        Mat::Trim,
        "TATTNALL SQUARE PICKLEBALL",
        sides[0].p(0.0, 36.05, 0.03),
        sides[0].right,
        sides[0].out,
        0.03,
    );
    let [x0, z0, x1, z1] = PORCH;
    let up3 = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (drop, ink, way) in [(0.0, M(Mat::Trim), 40.0), (0.08, M(Mat::Putty), -40.0)] {
        let [low, high] = PORCH_ROOF.map(|y| y - drop);
        sheet3(
            s,
            ink,
            &[up3(x0, low, z1), up3(x1, low, z1), up3(x1, high, z0), up3(x0, high, z0)],
            up3(x0, 36.0 + way, z0),
        );
    }
    cube(
        s,
        M(Mat::Trim),
        [x0, x1],
        [PORCH_ROOF[0] - 0.22, PORCH_ROOF[0]],
        [z1 - 0.06, z1],
    );
    for p in porch_posts() {
        cube(
            s,
            M(Mat::Trim),
            [p.x - 0.07, p.x + 0.07],
            [32.4, PORCH_ROOF[0] - 0.05],
            [p.y - 0.07, p.y + 0.07],
        );
    }
    // The bleachers beside the first court.
    for i in 0..4 {
        let x = -1058.1 + i as f32 * 0.52;
        let y = map::ground(vec2(x, 1348.0)) + 1.6 - i as f32 * 0.38;
        cube(s, M(Mat::Steel), [x, x + 0.34], [y, y + 0.05], [1345.0, 1351.0]);
        for z in [1345.2, 1348.0, 1350.8] {
            cube(s, M(Mat::Metal), [x + 0.14, x + 0.2], [32.5, y], [z - 0.03, z + 0.03]);
        }
    }

    let [x0, z0, x1, z1] = RESTROOMS;
    let (xm, [eaves, ridge]) = ((x0 + x1) / 2.0, RESTROOMS_ROOF);
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        tri(
            s,
            M(Mat::Buff),
            [up3(x0, eaves, z), up3(x1, eaves, z), up3(xm, ridge - 0.05, z)],
            out,
        );
    }
    for x in [x0 - 0.5, x1 + 0.5] {
        outdoors::roof(
            s,
            Mat::Shingle,
            &[
                [x, eaves - 0.12, z0 - 0.5],
                [x, eaves - 0.12, z1 + 0.5],
                [xm, ridge, z1 + 0.5],
                [xm, ridge, z0 - 0.5],
            ],
        );
    }
    let south = Face::new(up3(xm, 0.0, z1), Vec3::Z);
    for (u, name) in [(-inside::WASH_DOOR, "MEN"), (inside::WASH_DOOR, "WOMEN")] {
        doorway(s, south, u, 0.49, [inside::WASH_FLOOR, inside::WASH_FLOOR + 2.11]);
        slab(s, C(0x24415e), south, [u - 0.35, u + 0.35], [33.82, 34.02], [0.0, 0.03]);
        s.letters(Mat::Trim, name, south.p(u, 33.98, 0.035), south.right, south.out, 0.014);
    }

    // The pavilion: posts, each side painted its own colour, under a low hipped roof.
    let [eaves, ridge] = PAVILION_ROOF;
    let at = |u: f32, v: f32, y: f32| {
        let p = PAVILION.at(u, v);
        up3(p.x, y, p.y)
    };
    let along = Vec3::new(PAVILION.u.x, 0.0, PAVILION.u.y);
    for (i, p) in pavilion_posts().enumerate() {
        let y = map::ground(p);
        ink(s, C([0x3f6f9a, 0xb8923a, 0x4f8a5a, 0xa8483a][i / 2]), |b| {
            b.block(
                up3(p.x, (y - 0.3 + eaves) / 2.0, p.y),
                along,
                Vec3::new(0.24, eaves - y + 0.3, 0.24),
            )
        });
    }
    for (u0, v0, u1, v1) in [
        (0.8, 0.8, LONG - 0.8, 0.8),
        (0.8, WIDE - 0.8, LONG - 0.8, WIDE - 0.8),
        (0.8, 0.8, 0.8, WIDE - 0.8),
        (LONG - 0.8, 0.8, LONG - 0.8, WIDE - 0.8),
    ] {
        let (a, b) = (at(u0, v0, eaves - 0.12), at(u1, v1, eaves - 0.12));
        ink(s, C(0x5a4636), |batch| {
            batch.block((a + b) / 2.0, (b - a).normalize(), Vec3::new(a.distance(b), 0.3, 0.18))
        });
    }
    let half = WIDE / 2.0;
    let low = [(0.0, 0.0), (LONG, 0.0), (LONG, WIDE), (0.0, WIDE)];
    let high = [(half, half), (LONG - half, half)];
    for (corners, _) in [
        ([low[0], low[1], high[1], high[0]], 0),
        ([low[2], low[3], high[0], high[1]], 1),
        ([low[1], low[2], high[1], high[1]], 2),
        ([low[3], low[0], high[0], high[0]], 3),
    ] {
        let sheet = |drop: f32| -> Vec<Vec3> {
            corners
                .iter()
                .enumerate()
                .map(|(i, &(u, v))| at(u, v, if i < 2 { eaves } else { ridge } - drop))
                .collect()
        };
        sheet3(s, M(Mat::Shingle), &sheet(0.0), at(half, half, 90.0));
        sheet3(s, C(0x7a6148), &sheet(0.06), at(half, half, -90.0));
    }
    for (p, along) in tables() {
        let (level, side) = (Vec3::new(along.x, 0.0, along.y), along.perp());
        s.mat(Mat::Pine).block(up(p, 0.74), level, Vec3::new(1.85, 0.06, 0.75));
        for end in [-0.62, 0.62] {
            s.mat(Mat::Pine)
                .block(up(p + side * end, 0.44), level, Vec3::new(1.85, 0.05, 0.27));
            s.mat(Mat::Metal)
                .block(up(p + along * end, 0.36), level, Vec3::new(0.07, 0.74, 1.35));
        }
    }
    // The curved wall of stone at the edge of the patio.
    for (a, b) in outdoors::pieces(&PATIO, 0.5) {
        let along = (b - a).normalize();
        s.mat(Mat::Cobble).block(
            up((a + b) / 2.0, 0.18),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(0.54, 0.5, 0.42),
        );
        s.mat(Mat::Stone).block(
            up((a + b) / 2.0, 0.46),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(0.56, 0.07, 0.5),
        );
    }
}
