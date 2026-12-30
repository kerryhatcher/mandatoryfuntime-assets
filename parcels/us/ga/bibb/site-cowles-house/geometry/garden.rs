//! The oval walk, the gate piers with their steps, the garden house, the court behind, and the hedges.

use super::*;

const OVAL: [f32; 2] = [-731.1, -72.7];
const WIDE: [f32; 2] = [14.3, 7.35];
const GATE: [f32; 2] = [-714.6, -710.4];
const PIERS: [f32; 2] = [-74.95, -70.25];
pub const PAVILION: Vec2 = Vec2::new(-744.9, -36.9);
const COURT: Vec2 = Vec2::new(-779.6, -72.5);
/// Hedges along the foot of the portico.
const HEDGES: [[f32; 4]; 4] = [
    [-749.5, -83.6, -748.6, -75.4],
    [-749.5, -69.6, -748.6, -61.4],
    [-764.6, -60.9, -749.6, -60.0],
    [-764.6, -85.0, -749.6, -84.1],
];

const PATHS: [[f32; 4]; 8] = [
    [-747.5, -74.3, -745.0, -71.1],
    [-717.4, -74.1, GATE[0], -71.1],
    [GATE[1], -74.1, -707.5, -71.1],
    [-748.4, -61.4, -746.9, -44.0],
    [-748.4, -90.0, -746.9, -74.3],
    [-786.0, -73.1, -772.0, -71.9],
    [-780.2, -80.0, -779.0, -65.0],
    [-781.2, -64.0, LINK[0], -61.6],
];

/// The car park at the south, behind its kerb, and the walks beside it.
const CARS: [[f32; 2]; 10] = [
    [-795.0, -42.5],
    [-787.5, -34.6],
    [-785.8, -33.4],
    [-784.8, -34.0],
    [-784.9, -35.2],
    [-788.3, -39.8],
    [-770.0, -39.8],
    [-768.0, -35.0],
    [-768.0, -29.0],
    [-795.0, -28.4],
];
const WALKS: [[f32; 4]; 4] = [
    [-764.3, -58.0, -762.8, -46.8],
    [-780.3, -50.8, -779.4, -43.6],
    [-756.1, -40.4, -755.1, -35.3],
    [-756.6, -35.7, -752.0, -35.2],
];
/// The brick wall that holds the ground of the car park up over the lot at the south.
const WALL: [f32; 4] = [-795.0, -26.45, -767.0, -26.05];
/// The machines at the north wing: their middle, width and depth.
const UNITS: [[f32; 4]; 3] = [
    [-773.55, -95.2, 0.95, 0.95],
    [-771.8, -95.2, 0.95, 0.95],
    [-768.85, -95.15, 1.7, 1.1],
];
/// A clipped round shrub, and the three by the wall.
const SHRUBS: [[f32; 3]; 4] = [
    [-757.4, -38.1, 1.5],
    [-764.0, -25.8, 0.45],
    [-762.9, -25.8, 0.5],
    [-761.8, -25.8, 0.5],
];

fn wall_top(x: f32) -> f32 {
    map::ground(Vec2::new(x, WALL[1] - 0.6)) + 0.35
}

fn oval(by: f32) -> Vec<[f32; 2]> {
    (0..40)
        .map(|i| std::f32::consts::TAU * i as f32 / 40.0)
        .map(|a| [OVAL[0] + (WIDE[0] - by) * a.cos(), OVAL[1] + (WIDE[1] - by) * a.sin()])
        .collect()
}

fn corner(i: usize, r: f32) -> Vec2 {
    PAVILION + Vec2::from_angle(std::f32::consts::FRAC_PI_4 * (i as f32 + 0.5)) * r
}

pub fn ground(s: &mut Scene, tile: glam::IVec2) {
    s.lay(tile, Mat::Lawn, &rect([-792.0, -97.0, -712.0, -33.0]), 1);
    s.lay(tile, Mat::Mulch, &rect([-787.0, -78.5, -773.0, -66.0]), 2);
    s.lay(tile, Mat::TanBrick, &oval(0.0), 3);
    s.lay(tile, Mat::Lawn, &oval(1.4), 4);
    for r in PATHS {
        s.lay(tile, Mat::Concrete, &rect(r), 5);
    }
    s.lay(tile, Mat::Concrete, &round(COURT, 1.9, 20), 6);
    s.lay(tile, Mat::Asphalt, &CARS, 2);
    s.lay(
        tile,
        Mat::Concrete,
        &[
            [-795.2, -42.4],
            [-787.6, -34.5],
            [-785.8, -33.25],
            [-784.65, -33.95],
            [-784.75, -35.2],
            [-784.95, -35.2],
            [-784.85, -34.0],
            [-785.8, -33.45],
            [-787.45, -34.65],
            [-795.0, -42.6],
        ],
        4,
    );
    for r in WALKS {
        s.lay(tile, Mat::Concrete, &rect(r), 5);
    }
    s.lay(tile, Mat::Concrete, &rect([-774.3, -95.9, -767.7, -94.45]), 2);
}

/// The steps between the two piers at the street.
pub fn gate(m: &mut Model) {
    let z = f32::midpoint(PIERS[0], PIERS[1]);
    let (foot, head) = (Vec2::new(GATE[1], z), Vec2::new(GATE[0], z));
    let levels = [map::ground(foot), map::ground(head) + 0.03];
    steps(m, foot, head, 3.0, levels, Mat::Concrete);
    for at in [z - 1.42, z + 1.42] {
        handrail(m, Vec2::new(foot.x, at), Vec2::new(head.x, at), levels, Mat::Charcoal);
    }
}

pub fn draw(s: &mut Scene) {
    for z in PIERS {
        let low = map::ground(Vec2::new(-714.7, z));
        cube(
            s,
            STUCCO,
            [-715.2, -714.2],
            [low - 0.4, low + 1.75],
            [z - 0.72, z + 0.72],
        );
        cube(
            s,
            WHITE,
            [-715.25, -714.15],
            [low + 1.75, low + 1.88],
            [z - 0.77, z + 0.77],
        );
        for (x, out) in [(-714.2, Vec3::X), (-715.2, -Vec3::X)] {
            let f = Face::new(Vec3::new(x, 0.0, z), out);
            let line = |r: f32| {
                let mut line: Vec<[f32; 2]> = vec![[-r, low + 0.35]];
                line.extend(arch(0.0, r, low + 1.0, r, 12));
                line.push([r, low + 0.35]);
                line
            };
            band(s, WHITE, f, &line(0.42), &line(0.5), [0.0, 0.04]);
        }
    }
    for [x0, z0, x1, z1] in HEDGES {
        let low = map::ground(Vec2::new(f32::midpoint(x0, x1), f32::midpoint(z0, z1)));
        cube(s, M(Mat::DarkLeaf), [x0, x1], [low - 0.5, low + 1.0], [z0, z1]);
    }
    // The fountain in the court.
    let spot = COURT.to_array();
    let low = map::ground(COURT);
    lathe(
        s,
        SHADE,
        spot,
        &[(low - 0.1, 0.62), (low + 0.4, 0.62), (low + 0.4, 0.5)],
        16,
        0.0,
    );
    drum(s, M(Mat::Water), spot, (low + 0.3, 0.52), (low + 0.33, 0.0), 16, 0.0);
    lathe(
        s,
        SHADE,
        spot,
        &[
            (low + 0.3, 0.1),
            (low + 0.9, 0.07),
            (low + 1.0, 0.34),
            (low + 1.05, 0.34),
            (low + 1.05, 0.05),
            (low + 1.3, 0.03),
        ],
        12,
        0.0,
    );
    pavilion(s);
    // The wall steps down with the ground behind it.
    let n = 7;
    for i in 0..n {
        let x = [i, i + 1].map(|i| WALL[0] + (WALL[2] - WALL[0]) * i as f32 / n as f32);
        let top = wall_top(x[0]);
        cube(s, M(Mat::RedBrick), x, [36.5, top], [WALL[1], WALL[3]]);
        cube(
            s,
            SHADE,
            [x[0] - 0.02, x[1] + 0.02],
            [top, top + 0.07],
            [WALL[1] - 0.04, WALL[3] + 0.04],
        );
    }
    for (i, [x, z, a, b]) in UNITS.into_iter().enumerate() {
        let low = map::ground(Vec2::new(x, z));
        let (paint, high) = if i == 2 {
            (C(0xb8a883), 1.15)
        } else {
            (C(0xa9aeac), 0.9)
        };
        cube(
            s,
            paint,
            [x - a / 2.0, x + a / 2.0],
            [low - 0.2, low + high],
            [z - b / 2.0, z + b / 2.0],
        );
        if i < 2 {
            drum(
                s,
                C(0x3a3f40),
                [x, z],
                (low + high, 0.36),
                (low + high + 0.03, 0.36),
                14,
                0.0,
            );
        }
    }
    for [x, z, r] in SHRUBS {
        let low = map::ground(Vec2::new(x, z));
        lathe(
            s,
            M(Mat::DarkLeaf),
            [x, z],
            &[
                (low - 0.2, r * 0.7),
                (low + r * 0.35, r),
                (low + r * 0.85, r * 0.75),
                (low + r * 1.1, 0.05),
            ],
            10,
            0.0,
        );
    }
}

/// The garden house: eight posts, arches cut like leaves, two rows of round flowers, and a wide roof with a ball on it.
fn pavilion(s: &mut Scene) {
    let low = map::ground(PAVILION);
    let spot = PAVILION.to_array();
    let (cream, eaves) = (C(0xe3dac6), low + 3.7);
    drum(
        s,
        SHADE,
        spot,
        (low - 0.3, 1.8),
        (low + 0.03, 1.8),
        8,
        std::f32::consts::FRAC_PI_8,
    );
    for i in 0..8 {
        let (a, b) = (corner(i, 1.6), corner(i + 1, 1.6));
        cube(s, cream, [a.x - 0.1, a.x + 0.1], [low, eaves], [a.y - 0.1, a.y + 0.1]);
        let (middle, half) = ((a + b) / 2.0, a.distance(b) / 2.0);
        let out = (middle - PAVILION).normalize();
        for side in [1.0_f32, -1.0] {
            let f = Face::new(Vec3::new(middle.x, 0.0, middle.y), Vec3::new(out.x, 0.0, out.y) * side);
            // The wall over the arch, in two halves that leave a pointed opening.
            for way in [-1.0_f32, 1.0] {
                let mut line: Vec<[f32; 2]> = vec![[way * half, low + 1.75], [way * 0.5, low + 1.75]];
                line.extend(
                    [[0.56, 1.95], [0.5, 2.2], [0.3, 2.36], [0.1, 2.45], [0.0, 2.65]]
                        .map(|[u, v]: [f32; 2]| [way * u, low + v]),
                );
                line.extend([[0.0, eaves], [way * half, eaves]]);
                let hub = [way * half, eaves];
                for w in line.windows(2) {
                    let corners = [
                        f.p(hub[0], hub[1], 0.03),
                        f.p(w[0][0], w[0][1], 0.03),
                        f.p(w[1][0], w[1][1], 0.03),
                    ];
                    sheet3(s, cream, &corners, corners[0] + f.out * 500.0);
                }
            }
            for u in [-0.29, 0.29] {
                let at = [u, low + 3.2];
                disc(s, C(0x5b574d), f, at, 0.21, 0.036);
                ring(s, cream, f, at, 0.2, 0.25, [0.03, 0.06]);
                for k in 0..6 {
                    let a = std::f32::consts::TAU * k as f32 / 6.0;
                    ring(
                        s,
                        cream,
                        f,
                        [u + 0.12 * a.cos(), at[1] + 0.12 * a.sin()],
                        0.05,
                        0.07,
                        [0.036, 0.05],
                    );
                }
                disc(s, C(0x5b574d), f, [u * 1.25, low + 2.68], 0.12, 0.036);
            }
            for v in [2.88, 3.5] {
                slab(s, cream, f, [-half, half], [low + v, low + v + 0.07], [0.03, 0.07]);
            }
        }
        if i % 2 == 0 {
            let f = Face::new(Vec3::new(middle.x, 0.0, middle.y), Vec3::new(out.x, 0.0, out.y));
            for v in [[0.1, 0.18], [0.72, 0.82]] {
                slab(s, cream, f, [-half, half], [low + v[0], low + v[1]], [-0.04, 0.04]);
            }
            for k in 0..5 {
                let u = (k as f32 - 2.0) * half * 0.36;
                slab(
                    s,
                    cream,
                    f,
                    [u - 0.06, u + 0.06],
                    [low + 0.18, low + 0.72],
                    [-0.02, 0.02],
                );
            }
        }
        // The edge of the roof hangs down in points.
        let (a, b) = (corner(i, 2.45), corner(i + 1, 2.45));
        let middle = (a + b) / 2.0;
        let f = Face::new(Vec3::new(middle.x, 0.0, middle.y), Vec3::new(out.x, 0.0, out.y));
        let half = a.distance(b) / 2.0;
        slab(s, cream, f, [-half, half], [eaves - 0.02, eaves + 0.1], [-0.03, 0.02]);
        for k in 0..12 {
            let (u, r) = (-half + (k as f32 + 0.5) * half / 6.0, half / 12.0);
            poly(
                s,
                cream,
                f,
                &[[u - r, eaves - 0.02], [u, eaves - 0.16], [u + r, eaves - 0.02]],
                0.0,
            );
        }
    }
    let turn = std::f32::consts::FRAC_PI_8;
    drum(s, cream, spot, (eaves - 0.01, 2.45), (eaves, 0.0), 8, turn);
    let under: Vec<Vec3> = (0..8)
        .map(|i| corner(i, 2.44))
        .map(|p| Vec3::new(p.x, eaves - 0.015, p.y))
        .collect();
    sheet3(s, SHADE, &under, Vec3::new(spot[0], -900.0, spot[1]));
    lathe(s, RED, spot, &[(eaves + 0.1, 2.48), (eaves + 0.65, 0.5)], 8, turn);
    lathe(
        s,
        WHITE,
        spot,
        &[
            (eaves + 0.62, 0.55),
            (eaves + 0.8, 0.6),
            (eaves + 1.0, 0.5),
            (eaves + 1.12, 0.2),
            (eaves + 1.2, 0.1),
            (eaves + 1.35, 0.16),
            (eaves + 1.5, 0.08),
            (eaves + 1.8, 0.01),
        ],
        16,
        0.0,
    );
}
