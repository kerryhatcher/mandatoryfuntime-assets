//! The main building: its windows, cornice, mansard and dormers, and the tower.

use super::*;

const METAL: Ink = C(0x4a4640);
/// The foot of the windows of each storey, and their height.
const STOREYS: [(f32, f32); 3] = [(39.5, 2.2), (44.1, 3.1), (49.0, 3.1)];
const PAIR: [f32; 2] = [0.95, 1.4];

pub fn draw(s: &mut Scene) {
    let north = |x: f32, z: f32| Face::new(Vec3::new(x, 0.0, z), Vec3::NEG_Z);
    let south = Face::new(Vec3::new(0.0, 0.0, MAIN[3]), Vec3::Z);
    // The windows in pairs, with a dormer over each pair.
    let wings = [
        (-1204.5, MAIN[1]),
        (-1200.4, MAIN[1]),
        (-1195.7, FORWARD[1]),
        (-1184.15, FORWARD[1]),
        (-1179.6, MAIN[1]),
        (-1176.4, MAIN[1]),
    ];
    for (x, z) in wings {
        for (v, high) in STOREYS {
            windows(s, north(x, z), 0.0, v, [PAIR[0], high], 2, PAIR[1]);
        }
        dormer(s, north(x, z));
    }
    for x in [-1204.0, -1200.6, -1178.8, -1176.0] {
        for (v, high) in STOREYS {
            window(s, south, x - south.at.x, v, [PAIR[0], high]);
        }
        dormer(s, Face::new(Vec3::new(x, 0.0, MAIN[3]), Vec3::Z));
    }
    for (x, out) in [(MAIN[0], Vec3::NEG_X), (MAIN[2], Vec3::X)] {
        let f = Face::new(Vec3::new(x, 0.0, (MAIN[1] + MAIN[3]) / 2.0), out);
        for (v, high) in STOREYS {
            windows(s, f, -2.0, v, [PAIR[0], high], 2, PAIR[1]);
            windows(s, f, 2.0, v, [PAIR[0], high], 2, PAIR[1]);
        }
        dormer(s, f);
    }
    // Courses of brick that stand out under each row of windows.
    for y in [43.6, 48.5] {
        for part in [MAIN, FORWARD, TOWER] {
            belt(s, DARK_BRICK, part, 0.05, [y, y + 0.12]);
        }
    }
    for part in [MAIN, FORWARD] {
        belt(s, WHITE, part, 0.1, [EAVES - 0.75, EAVES - 0.25]);
        belt(s, WHITE, part, 0.45, [EAVES - 0.25, EAVES + 0.02]);
        belt(s, METAL, part, 0.55, [EAVES + 0.02, EAVES + 0.14]);
        brackets(s, part, 0.4, EAVES - 0.25, 0.5, 2.05);
    }
    mansard(s, FORWARD, [1.0, 1.0, 1.0, -1.0]);
    mansard(s, MAIN, [1.0, 1.0, 1.0, 1.0]);
    for (x, z) in [
        (-1203.2, 1625.4),
        (-1196.6, 1626.0),
        (-1184.0, 1626.0),
        (-1177.6, 1625.4),
        (-1194.6, 1618.0),
    ] {
        cube(
            s,
            BRICK,
            [x - 0.5, x + 0.5],
            [ROOF - 1.2, ROOF + 1.1],
            [z - 0.35, z + 0.35],
        );
        cube(
            s,
            DARK_BRICK,
            [x - 0.58, x + 0.58],
            [ROOF + 1.1, ROOF + 1.3],
            [z - 0.43, z + 0.43],
        );
    }
    tower(s);
}

/// A band all round a part, standing `out` from its walls.
fn belt(s: &mut Scene, paint: Ink, [x0, z0, x1, z1]: [f32; 4], out: f32, y: [f32; 2]) {
    cube(s, paint, [x0 - out, x1 + out], y, [z0 - out, z1 + out]);
}

/// Small brackets under a cornice, on the front and both ends.
fn brackets(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], deep: f32, top: f32, high: f32, every: f32) {
    let count = ((x1 - x0) / every).round() as usize;
    for i in 0..=count {
        let x = (x0 + 0.1).lerp(x1 - 0.1, i as f32 / count as f32);
        cube(s, WHITE, [x - 0.09, x + 0.09], [top - high, top], [z0 - deep, z0]);
    }
    let count = ((z1 - z0) / every).round() as usize;
    for i in 0..=count {
        let z = (z0 + 0.1).lerp(z1 - 0.1, i as f32 / count as f32);
        for (a, b) in [(x0 - deep, x0), (x1, x1 + deep)] {
            cube(s, WHITE, [a, b], [top - high, top], [z - 0.09, z + 0.09]);
        }
    }
}

/// A steep roof up to a flat deck, `inset` metres in on the west, north, east and south.
fn mansard(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], inset: [f32; 4]) {
    let [w, n, e, so] = inset;
    let o = 0.4;
    let low = [[x0 - o, z0 - o], [x1 + o, z0 - o], [x1 + o, z1 + o], [x0 - o, z1 + o]];
    let high = [[x0 + w, z0 + n], [x1 - e, z0 + n], [x1 - e, z1 - so], [x0 + w, z1 - so]];
    let above = Vec3::new((x0 + x1) / 2.0, 200.0, (z0 + z1) / 2.0);
    let at = |[x, z]: [f32; 2], y: f32| Vec3::new(x, y, z);
    // A part that runs into another has no slope there.
    let sides = if so < 0.0 { vec![0, 1, 3] } else { vec![0, 1, 2, 3] };
    for i in sides {
        let k = (i + 1) % 4;
        let (a, b, c, d) = (
            at(low[i], EAVES + 0.14),
            at(low[k], EAVES + 0.14),
            at(high[k], ROOF),
            at(high[i], ROOF),
        );
        sheet3(s, METAL, &[a, b, c, d], above);
        // Standing seams.
        let count = (a.distance(b) / 0.6) as usize;
        for j in 1..count {
            let t = j as f32 / count as f32;
            let (p, q) = (a.lerp(b, t), d.lerp(c, t));
            let up = (q - p).normalize();
            let across = (b - a).normalize();
            ink(s, C(0x3c3934), |batch| {
                batch.tilted_block(
                    (p + q) / 2.0,
                    up,
                    up.cross(across).normalize(),
                    Vec3::new(p.distance(q), 0.05, 0.04),
                )
            });
        }
    }
    sheet3(s, C(0x8d8b84), &high.map(|p| at(p, ROOF)), above);
}

/// A white dormer with a curved head and a closed front.
fn dormer(s: &mut Scene, wall: Face) {
    let f = wall.moved(0.0, EAVES + 0.14, 0.42);
    slab(s, WHITE, f, [-0.68, 0.68], [0.0, 2.1], [-1.7, 0.0]);
    let head: Vec<[f32; 2]> = arch(0.0, 0.8, 2.1, 0.62, 6);
    prism(s, WHITE, f, &head, [-1.7, 0.12]);
    for u in [-0.68, -0.2, 0.2, 0.68] {
        slab(s, C(0xcfcbb9), f, [u - 0.035, u + 0.035], [0.05, 2.05], [0.0, 0.04]);
    }
    slab(s, WHITE, f, [-0.82, 0.82], [2.05, 2.17], [0.0, 0.14]);
}

fn tower(s: &mut Scene) {
    let [x0, z0, x1, z1] = TOWER;
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    let f = Face::new(Vec3::new(x, 0.0, z0), Vec3::NEG_Z);
    for (v, high) in [(44.3, 3.2), (49.1, 3.2)] {
        windows(s, f, 0.0, v, [0.92, high], 3, 1.3);
    }
    belt(s, DARK_BRICK, TOWER, 0.05, [53.5, 53.62]);
    let sides = [
        f,
        Face::new(Vec3::new(x0, 0.0, z), Vec3::NEG_X),
        Face::new(Vec3::new(x1, 0.0, z), Vec3::X),
        Face::new(Vec3::new(x, 0.0, z1), Vec3::Z),
    ];
    for f in sides {
        let y = if f.out == Vec3::Z { 0.0 } else { 54.0 };
        // Five narrow windows with leaded panes. Those on the back are hidden by the roof.
        for i in (0..5).filter(|_| y > 0.0) {
            let u = (i as f32 - 2.0) * 0.82;
            slab(s, WHITE, f, [u - 0.24, u + 0.24], [y, y + 2.4], [0.0, 0.04]);
            panel(s, M(Mat::Glass), f, [u - 0.17, u + 0.17], [y + 0.06, y + 2.32], 0.05);
            for k in 1..6 {
                slab(
                    s,
                    M(Mat::Metal),
                    f,
                    [u - 0.17, u + 0.17],
                    [y + k as f32 * 0.38 - 0.012, y + k as f32 * 0.38 + 0.012],
                    [0.05, 0.065],
                );
            }
            prism(
                s,
                DARK_BRICK,
                f,
                &[
                    [u - 0.26, y + 2.4],
                    [u + 0.26, y + 2.4],
                    [u + 0.34, y + 2.72],
                    [u - 0.34, y + 2.72],
                ],
                [0.0, 0.03],
            );
        }
        if y > 0.0 {
            slab(s, STONE, f, [-2.15, 2.15], [y - 0.2, y], [0.0, 0.1]);
        }
    }
    // The great cornice over the brick, and the wooden stages above it.
    let part = |half: f32| [x - half, z - half, x + half, z + half];
    belt(s, WHITE, TOWER, 0.12, [TOWER_BRICK - 0.1, TOWER_BRICK + 0.4]);
    brackets_round(s, [x, z], 3.35, 0.55, TOWER_BRICK + 0.72, 11);
    belt(s, WHITE, TOWER, 0.7, [TOWER_BRICK + 0.72, TOWER_BRICK + 0.98]);
    belt(s, METAL, TOWER, 0.78, [TOWER_BRICK + 0.98, TOWER_BRICK + 1.08]);
    belt(s, WHITE, part(3.0), 0.0, [58.3, 59.45]);
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        cube(
            s,
            WHITE,
            [x + a * 2.6 - 0.5, x + a * 2.6 + 0.5],
            [58.35, 59.6],
            [z + b * 2.6 - 0.5, z + b * 2.6 + 0.5],
        );
    }
    belt(s, WHITE, part(2.5), 0.0, [59.45, 62.3]);
    brackets_round(s, [x, z], 2.5, 0.32, 62.4, 9);
    belt(s, WHITE, part(2.5), 0.12, [62.0, 62.12]);
    belt(s, WHITE, part(2.5), 0.45, [62.4, 62.75]);
    belt(s, METAL, part(2.5), 0.52, [62.75, 62.85]);
    belt(s, WHITE, part(1.6), 0.0, [62.85, 66.2]);
    belt(s, WHITE, part(1.6), 0.14, [65.7, 65.85]);
    belt(s, WHITE, part(1.6), 0.42, [66.2, 66.5]);
    belt(s, METAL, part(1.6), 0.48, [66.5, 66.6]);
    belt(s, WHITE, part(1.1), 0.0, [66.6, 66.95]);
    for out in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X] {
        clock(s, Face::new(Vec3::new(x, 60.85, z) + out * 2.5, out));
        let f = Face::new(Vec3::new(x, 62.85, z) + out * 1.6, out);
        // The belfry: a louvred arch between pilasters.
        for u in [-1.42, -1.08, 1.08, 1.42] {
            slab(s, WHITE, f, [u - 0.12, u + 0.12], [0.1, 2.85], [0.0, 0.08]);
        }
        let curve = |half: f32| -> Vec<[f32; 2]> {
            [[-half, 0.35]]
                .into_iter()
                .chain(arch(0.0, half, 1.55, half * 1.25, 6))
                .chain([[half, 0.35]])
                .collect()
        };
        band(s, WHITE, f, &curve(0.6), &curve(0.76), [0.0, 0.1]);
        poly(s, C(0x5a554b), f, &curve(0.6), 0.02);
        for i in 0..11 {
            let v = 0.45 + i as f32 * 0.17;
            let half = if v < 1.55 {
                0.6
            } else {
                0.6 * (1.0 - ((v - 1.55) / 0.75).powi(2)).max(0.05)
            };
            slab(s, C(0x8a8475), f, [-half, half], [v, v + 0.07], [0.02, 0.07]);
        }
    }
    drum(
        s,
        C(0x77736d),
        [x, z],
        (66.95, 1.28),
        (71.4, 0.07),
        8,
        std::f32::consts::FRAC_PI_8,
    );
    s.mat(Mat::Metal)
        .tuft(Vec3::new(x, 71.5, z), Vec3::new(0.12, 0.18, 0.12));
    door(s, f);
}

/// Blocks under a cornice, on all four sides of a square stage.
fn brackets_round(s: &mut Scene, [x, z]: [f32; 2], half: f32, deep: f32, top: f32, count: usize) {
    for out in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X] {
        let f = Face::new(Vec3::new(x, 0.0, z) + out * half, out);
        for i in 0..count {
            let u = (i as f32 / (count - 1) as f32 - 0.5) * (half * 2.0 - 0.2);
            slab(s, WHITE, f, [u - 0.08, u + 0.08], [top - 0.28, top], [0.0, deep]);
        }
    }
}

fn clock(s: &mut Scene, f: Face) {
    disc(s, M(Mat::Metal), f, [0.0, 0.0], 0.98, 0.03);
    disc(s, C(0xf4f1e4), f, [0.0, 0.0], 0.92, 0.045);
    ring(s, WHITE, f, [0.0, 0.0], 0.96, 1.08, [0.0, 0.08]);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let way = [a.sin(), a.cos()];
        let wide = if i % 3 == 0 { 0.13 } else { 0.075 };
        bar(
            s,
            M(Mat::Metal),
            f,
            way.map(|c| c * 0.62),
            way.map(|c| c * 0.86),
            wide,
            [0.045, 0.06],
        );
    }
    // Five minutes to five, as in the photo.
    for (a, long, wide) in [(147.5_f32, 0.5, 0.075), (330.0, 0.78, 0.05)] {
        let a = a.to_radians();
        bar(
            s,
            M(Mat::Metal),
            f,
            [0.0, 0.0],
            [a.sin() * long, a.cos() * long],
            wide,
            [0.06, 0.08],
        );
    }
}

/// The door, in a deep pointed arch of rough stone, with the sign over it.
fn door(s: &mut Scene, f: Face) {
    let f = f.moved(0.0, grounds::SILL, 0.0);
    let curve = |half: f32, rise: f32| -> Vec<[f32; 2]> {
        [[-half, 0.0]]
            .into_iter()
            .chain(arch(0.0, half, 2.1, rise, 7))
            .chain([[half, 0.0]])
            .collect()
    };
    let rings = [curve(1.15, 1.45), curve(1.42, 1.75), curve(1.8, 2.1), curve(2.12, 2.4)];
    band(s, WHITE, f, &rings[0], &rings[1], [0.0, 0.06]);
    band(s, C(0xa99c86), f, &rings[1], &rings[2], [0.0, 0.18]);
    band(s, STONE, f, &rings[2], &rings[3], [0.0, 0.3]);
    // Joints between the stones.
    for (inner, outer, d) in [(&rings[1], &rings[2], 0.185), (&rings[2], &rings[3], 0.305)] {
        for (a, b) in inner.iter().zip(outer).skip(1) {
            bar(s, C(0x857a68), f, *a, *b, 0.03, [d - 0.01, d]);
        }
        for v in [0.45, 0.9, 1.35, 1.8] {
            for side in [-1.0, 1.0] {
                bar(
                    s,
                    C(0x857a68),
                    f,
                    [inner[0][0] * side, v],
                    [outer[0][0] * side, v],
                    0.03,
                    [d - 0.01, d],
                );
            }
        }
    }
    poly(s, C(0x2a2622), f, &rings[0], 0.02);
    for u in [-0.57, 0.57] {
        slab(s, C(0x35251c), f, [u - 0.54, u + 0.54], [0.02, 2.05], [0.02, 0.07]);
        slab(
            s,
            C(0xb08d46),
            f,
            [u - u.signum() * 0.44 - 0.03, u - u.signum() * 0.44 + 0.03],
            [0.95, 1.25],
            [0.07, 0.12],
        );
    }
    // The window over the doors, with curved bars, and the lantern before it.
    slab(s, WHITE, f, [-1.15, 1.15], [2.05, 2.17], [0.02, 0.09]);
    let head = arch(0.0, 1.1, 2.17, 1.3, 7);
    poly(s, M(Mat::Glass), f, &head, 0.04);
    for (a, b) in [
        ([-0.55, 2.17], [0.32, 3.1]),
        ([0.55, 2.17], [-0.32, 3.1]),
        ([0.0, 2.17], [0.0, 3.42]),
    ] {
        bar(s, WHITE, f, a, b, 0.05, [0.04, 0.07]);
    }
    slab(s, M(Mat::Metal), f, [-0.16, 0.16], [2.5, 3.0], [0.35, 0.65]);
    slab(s, M(Mat::SignGlow), f, [-0.12, 0.12], [2.55, 2.92], [0.33, 0.67]);
    slab(s, M(Mat::Metal), f, [-0.03, 0.03], [3.0, 3.08], [0.0, 0.5]);
    slab(s, C(0xd9d3c4), f, [-1.4, 1.4], [4.6, 5.05], [0.0, 0.06]);

    s.letters(Mat::Metal, "CHAPEL", f.p(0.0, 4.825, 0.065), f.right, f.out, 0.034);
}
