//! The corner of the street: the sign wall and its steps, the walks and the steps to the doors, and the planting.

use std::sync::LazyLock;

use super::*;

/// The sills of the doors of the porch and of the tower.
pub const PORCH_SILL: f32 = 39.3;
pub const TOWER_SILL: f32 = 39.35;

/// The sign wall runs east from its corner, and south beside the steps. `NICHES` are where the metal towers stand.
const SIGN: Vec2 = vec2(-1241.0, 1586.7);
const NORTH_LEG: [f32; 4] = [-1241.25, 1586.45, -1235.5, 1586.95];
const WEST_LEG: [f32; 4] = [-1241.25, 1586.95, -1240.75, 1598.3];
const NICHES: [Vec2; 2] = [vec2(-1241.0, 1591.5), vec2(-1237.0, 1586.7)];
const SIGN_TOP: f32 = 37.25;

/// The wide steps up from the corner: their sides, foot and head. They follow the ground.
const FLIGHT: [f32; 4] = [-1249.4, 1587.9, -1241.3, 1597.6];
/// The steps from the walk on the west to the tower.
const SIDE_FLIGHT: [f32; 4] = [-1253.2, 1608.0, -1248.6, 1610.2];
const PLANTERS: [[f32; 4]; 2] = [[-1252.2, 1588.4, -1249.7, 1591.0], [-1252.3, 1620.2, -1249.2, 1629.6]];
const PEN: [f32; 4] = [-1226.6, 1614.3, -1216.8, 1617.5];
const PLAZA: &[[f32; 2]] = &[
    [-1253.8, 1583.4],
    [-1253.8, 1587.9],
    [-1241.3, 1587.9],
    [-1241.3, 1583.4],
];
const WALKS: [(&[Vec2], f32); 3] = [
    (
        &[
            vec2(-1245.3, 1597.4),
            vec2(-1243.4, 1603.0),
            vec2(-1241.0, 1607.0),
            vec2(-1236.0, 1608.4),
            vec2(-1230.1, 1609.0),
            vec2(-1220.0, 1610.0),
            vec2(-1213.6, 1614.0),
            vec2(-1211.8, 1622.0),
        ],
        2.2,
    ),
    (
        &[vec2(-1248.8, 1609.1), vec2(-1245.4, 1608.6), vec2(-1241.0, 1607.0)],
        2.2,
    ),
    (&[vec2(-1230.1, 1608.6), vec2(-1230.1, 1611.4)], 3.0),
];
const PORCH_X: f32 = -1230.1;
const TOWER_X: f32 = -1245.6;

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let flights = [
        (PORCH_X, 1.6, [1611.2, 1612.9, 1614.62], PORCH_SILL),
        (TOWER_X, 2.1, [1609.6, 1611.7, 1613.62], TOWER_SILL),
    ];
    for (x, half, [foot, head, wall], sill) in flights {
        m.floor(
            rect([x - half, head, x + half, wall]),
            sill,
            0.1,
            Mat::Concrete,
            Mat::Concrete,
        );
        m.show(
            Mat::Concrete,
            rect([x - half, head, x + half, wall - 0.05]),
            37.2,
            sill - 0.1,
        );
        let foot = vec2(x, foot);
        let low = map::ground(foot);
        outdoors::steps(
            &mut m,
            foot,
            vec2(x, head),
            half * 2.0 - 0.6,
            [low, sill],
            Mat::Concrete,
        );
        for side in [-1.0, 1.0] {
            let aside = Vec2::X * side * (half - 0.12);
            outdoors::handrail(&mut m, foot + aside, vec2(x, head) + aside, [low, sill], Mat::Metal);
            outdoors::handrail(
                &mut m,
                vec2(x, head) + aside,
                vec2(x, wall - 0.1) + aside,
                [sill, sill],
                Mat::Metal,
            );
        }
    }
    for x in [-1243.9, -1246.8] {
        let (foot, head) = (vec2(x, FLIGHT[1] + 0.6), vec2(x, FLIGHT[3] - 0.4));
        outdoors::handrail(&mut m, foot, head, [map::ground(foot), map::ground(head)], Mat::Metal);
    }
    m
});

fn bed() -> Vec<[f32; 2]> {
    (0..20)
        .map(|i| Vec2::from_angle(i as f32 / 20.0 * std::f32::consts::TAU) * vec2(5.3, 2.1) + vec2(-1237.7, 1612.2))
        .map(Into::into)
        .collect()
}

/// Each shrub with its size.
fn bushes() -> impl Iterator<Item = (Vec2, f32)> {
    let row = |x: f32, z0: f32, z1: f32| (0..=((z1 - z0) / 1.2) as usize).map(move |i| vec2(x, z0 + i as f32 * 1.2));
    let azaleas = (0..12).map(|i| {
        (
            Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_6) * vec2(3.7, 1.3) + vec2(-1237.7, 1612.2),
            0.6,
        )
    });
    azaleas
        .chain(row(-1213.9, 1619.0, 1629.0).map(|p| (p, 0.5)))
        .chain(row(-1213.9, 1634.0, 1647.0).map(|p| (p, 0.5)))
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for (line, wide) in WALKS {
        s.lay_path(tile, Mat::Concrete, line, wide, 1);
    }
    s.lay(tile, Mat::RedPaver, PLAZA, 2);
    s.lay(tile, Mat::Concrete, &rect(FLIGHT), 1);
    s.lay(tile, Mat::Concrete, &rect(SIDE_FLIGHT), 1);
    s.lay(tile, Mat::Mulch, &bed(), 2);
    s.lay(tile, Mat::Mulch, &rect([-1214.9, 1618.4, -1213.0, 1648.0]), 1);
}

/// Treads that follow the ground, from `a` to `b`.
fn treads(s: &mut Scene, a: Vec2, b: Vec2, wide: f32) {
    let rise = map::ground(b) - map::ground(a);
    let count = (rise / 0.16).round().max(2.0) as usize;
    let along = (b - a).normalize();
    let across = Vec3::new(-along.y, 0.0, along.x);
    let deep = a.distance(b) / count as f32;
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        // Wide steps on ground that also leans sideways are drawn in short lengths.
        let parts = (wide / 1.4).ceil() as usize;
        for k in 0..parts {
            let q = p + Vec2::new(across.x, across.z) * ((k as f32 + 0.5) / parts as f32 - 0.5) * wide;
            s.tinted(if i % 2 == 0 { 0xb9b2a4 } else { 0xaaa394 }, |batch| {
                batch.block(up(q, -0.12), across, Vec3::new(wide / parts as f32, 0.42, deep))
            });
        }
    }
}

pub fn draw(s: &mut Scene) {
    let x = (FLIGHT[0] + FLIGHT[2]) / 2.0;
    treads(s, vec2(x, FLIGHT[1]), vec2(x, FLIGHT[3]), FLIGHT[2] - FLIGHT[0]);
    let z = (SIDE_FLIGHT[1] + SIDE_FLIGHT[3]) / 2.0;
    treads(
        s,
        vec2(SIDE_FLIGHT[0], z),
        vec2(SIDE_FLIGHT[2], z),
        SIDE_FLIGHT[3] - SIDE_FLIGHT[1],
    );
    s.signage(sign);
    for [x0, z0, x1, z1] in PLANTERS {
        let lows = [[x0, z0], [x1, z0], [x0, z1], [x1, z1]].map(|p| map::ground(p.into()));
        let (low, high) = lows
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), &y| (a.min(y), b.max(y)));
        cube(s, BRICK, [x0, x1], [low - 0.3, high + 0.4], [z0, z1]);
        cube(
            s,
            CREAM,
            [x0 - 0.05, x1 + 0.05],
            [high + 0.4, high + 0.5],
            [z0 - 0.05, z1 + 0.05],
        );
        let count = ((z1 - z0) / 1.1) as usize;
        for i in 0..count {
            let z = z0 + (z1 - z0) * (i as f32 + 0.5) / count as f32;
            s.mat(Mat::DarkLeaf).tuft(
                Vec3::new((x0 + x1) / 2.0, high + 0.75, z),
                Vec3::new((x1 - x0) * 0.42, 0.5, 0.75),
            );
        }
    }
    for (p, size) in bushes() {
        shrub(s, p, size, Mat::DarkLeaf);
    }
    // The machines north of the church, behind a dark fence.
    let [x0, z0, x1, z1] = PEN;
    outdoors::fence(
        s,
        &[vec2(x0, z1), vec2(x0, z0), vec2(x1, z0), vec2(x1, z1)],
        1.5,
        (0.16, 0.03),
        Mat::Metal,
    );
    for i in 0..5 {
        let x = x0 + 1.1 + i as f32 * 1.9;
        let p = up(vec2(x, 1615.9), 0.0);
        cube(
            s,
            M(Mat::Steel),
            [x - 0.6, x + 0.6],
            [p.y - 0.2, p.y + 1.1],
            [1615.3, 1616.5],
        );
        lathe(
            s,
            M(Mat::Metal),
            [x, 1615.9],
            &[(p.y + 1.1, 0.45), (p.y + 1.16, 0.45)],
            12,
            0.0,
        );
    }
}

fn sign(s: &mut Scene) {
    let foot = 33.7;
    // The two faces with the name, then a gap for each metal tower, and what is beyond the gap.
    cube(
        s,
        BRICK,
        [NORTH_LEG[0], NICHES[1].x - 0.6],
        [foot, SIGN_TOP],
        [NORTH_LEG[1], NORTH_LEG[3]],
    );
    cube(
        s,
        BRICK,
        [NICHES[1].x + 0.6, NORTH_LEG[2]],
        [foot, SIGN_TOP],
        [NORTH_LEG[1], NORTH_LEG[3]],
    );
    cube(
        s,
        BRICK,
        [WEST_LEG[0], WEST_LEG[2]],
        [foot, SIGN_TOP],
        [WEST_LEG[1], NICHES[0].y - 0.6],
    );
    cube(
        s,
        BRICK,
        [WEST_LEG[0], WEST_LEG[2]],
        [foot, SIGN_TOP + 0.45],
        [NICHES[0].y + 0.6, WEST_LEG[3]],
    );
    cube(
        s,
        BRICK,
        [NICHES[1].x - 0.6, NICHES[1].x + 0.6],
        [foot, 35.6],
        [NORTH_LEG[1], NORTH_LEG[3]],
    );
    cube(
        s,
        BRICK,
        [WEST_LEG[0], WEST_LEG[2]],
        [foot, 35.6],
        [NICHES[0].y - 0.6, NICHES[0].y + 0.6],
    );
    let cap = [SIGN_TOP, SIGN_TOP + 0.14];
    cube(
        s,
        CREAM,
        [NORTH_LEG[0] - 0.07, NICHES[1].x - 0.55],
        cap,
        [NORTH_LEG[1] - 0.07, NORTH_LEG[3] + 0.07],
    );
    cube(
        s,
        CREAM,
        [NICHES[1].x + 0.55, NORTH_LEG[2] + 0.07],
        cap,
        [NORTH_LEG[1] - 0.07, NORTH_LEG[3] + 0.07],
    );
    cube(
        s,
        CREAM,
        [WEST_LEG[0] - 0.07, WEST_LEG[2] + 0.07],
        cap,
        [WEST_LEG[1] + 0.07, NICHES[0].y - 0.55],
    );
    cube(
        s,
        CREAM,
        [WEST_LEG[0] - 0.07, WEST_LEG[2] + 0.07],
        cap.map(|y| y + 0.45),
        [NICHES[0].y + 0.55, WEST_LEG[3] + 0.07],
    );

    let north = (Face::new(Vec3::new(-1239.4, 0.0, NORTH_LEG[1]), Vec3::NEG_Z), 1.55, 2.4);
    let west = (Face::new(Vec3::new(WEST_LEG[0], 0.0, 1588.7), Vec3::NEG_X), 1.95, 2.8);
    for (f, half, off) in [north, west] {
        slab(s, CREAM, f, [-half, half], [35.95, 37.05], [0.0, 0.05]);
        slab(
            s,
            C(0xefeadb),
            f,
            [-half + 0.12, half - 0.12],
            [36.05, 36.95],
            [0.05, 0.06],
        );

        s.letters(Mat::Metal, "MACON", f.p(0.0, 36.73, 0.066), f.right, f.out, 0.048);
        s.letters(Mat::Metal, "UNIVERSITY", f.p(0.0, 36.38, 0.066), f.right, f.out, 0.022);
        slab(
            s,
            M(Mat::Metal),
            f,
            [-half + 0.4, half - 0.4],
            [36.14, 36.16],
            [0.06, 0.066],
        );
        slab(s, CREAM, f, [-half, half], [35.42, 35.8], [0.0, 0.05]);

        s.letters(
            Mat::Metal,
            "HISTORIC QUAD NORTH",
            f.p(0.0, 35.61, 0.056),
            f.right,
            f.out,
            half / 78.0,
        );
        // The panel under the metal tower is on the side away from the corner.
        let u = off * f.right.dot(away(f)).signum();
        slab(s, CREAM, f, [u - 0.55, u + 0.55], [35.2, 35.55], [0.0, 0.05]);
        s.letters(Mat::Metal, "FOUNDED 1833", f.p(u, 35.43, 0.056), f.right, f.out, 0.0135);
    }
    for (i, p) in NICHES.into_iter().enumerate() {
        metal_tower(s, p, i == 0);
    }
}

/// Which way along the wall leads away from the corner.
fn away(f: Face) -> Vec3 {
    Vec3::new(f.at.x - SIGN.x, 0.0, f.at.z - SIGN.y).normalize_or_zero()
}

/// A small dark metal tower with a red open spire, like those of the campus.
fn metal_tower(s: &mut Scene, p: Vec2, belfry: bool) {
    let red = C(0x8d4a3d);
    let dark = C(0x4a4450);
    let (half, foot, top) = (0.32, 35.7, 37.2);
    cube(s, dark, [p.x - half, p.x + half], [foot, top], [p.y - half, p.y + half]);
    for out in [Vec3::NEG_Z, Vec3::NEG_X, Vec3::Z, Vec3::X] {
        let f = Face::new(Vec3::new(p.x, 0.0, p.y) + out * half, out);
        prism(
            s,
            dark,
            f,
            &[[-half, top - 0.01], [half, top - 0.01], [0.0, top + 0.3]],
            [-0.05, 0.02],
        );
        for u in [-0.14, 0.14] {
            poly(
                s,
                C(0x6b6573),
                f,
                &[
                    [u - 0.08, 36.2],
                    [u + 0.08, 36.2],
                    [u + 0.08, 36.6],
                    [u, 36.78],
                    [u - 0.08, 36.6],
                ],
                0.02,
            );
        }
    }
    let tip = if belfry { 39.5 } else { 39.0 };
    let deck = if belfry { 38.5 } else { 38.2 };
    for (sx, sz) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let at = |r: f32, y: f32| Vec3::new(p.x + sx * r, y, p.y + sz * r);
        for (a, b) in [
            (at(half, top), at(0.16, deck)),
            (at(0.16, deck), at(0.2, deck + 0.4)),
            (at(0.2, deck + 0.4), at(0.0, tip)),
        ] {
            let way = (b - a).normalize();
            ink(s, red, |batch| {
                batch.tilted_block(
                    (a + b) / 2.0,
                    way,
                    way.any_orthonormal_vector(),
                    Vec3::new(a.distance(b), 0.035, 0.035),
                )
            });
        }
    }
    for (y, r) in [(deck, 0.2), (deck + 0.4, 0.24)] {
        for side in [-1.0, 1.0] {
            cube(
                s,
                red,
                [p.x - r, p.x + r],
                [y - 0.02, y + 0.02],
                [p.y + side * r - 0.02, p.y + side * r + 0.02],
            );
            cube(
                s,
                red,
                [p.x + side * r - 0.02, p.x + side * r + 0.02],
                [y - 0.019, y + 0.019],
                [p.y - r, p.y + r],
            );
        }
    }
}
