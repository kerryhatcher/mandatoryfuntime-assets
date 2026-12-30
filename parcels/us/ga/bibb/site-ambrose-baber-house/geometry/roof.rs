//! The metal roofs, the cornice and the pediment, and the chimneys.

use super::*;

const TIN: Ink = C(0xbfbdb4);
const SEAM: Ink = C(0xaaa89f);
const OLD: Ink = C(0xb5a99c);
const TOP: f32 = 11.15;
const LIP: f32 = 0.45;

/// A roof over `[x0, z0, x1, z1]` with a level ridge, with seams that run down its slopes. `ridge` has its two ends.
fn hip(s: &mut Scene, paint: Ink, [x0, z0, x1, z1]: [f32; 4], (low, high): (f32, f32), ridge: [[f32; 2]; 2]) {
    let above = Vec3::new((x0 + x1) / 2.0, 900.0, (z0 + z1) / 2.0);
    let ends = ridge.map(|[x, z]| Vec3::new(x, high, z));
    let foot = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[x, z]| Vec3::new(x, low, z));
    for i in 0..4 {
        let (a, b) = (foot[i], foot[(i + 1) % 4]);
        let closest = |p: Vec3| {
            if ends[0].distance(p) < ends[1].distance(p) {
                ends[0]
            } else {
                ends[1]
            }
        };
        let (c, d) = (closest(b), closest(a));
        if c == d {
            sheet3(s, paint, &[a, b, c], above);
        } else {
            sheet3(s, paint, &[a, b, c, d], above);
        }
        // Seams, each up to where the slope ends.
        let count = (a.distance(b) / 0.7) as usize;
        let along = (b - a).normalize();
        for i in 1..count {
            let p = a.lerp(b, i as f32 / count as f32);
            let t = (p - a).dot(along);
            let (from, to) = ((d - a).dot(along), (c - a).dot(along));
            let whole = a.distance(b);
            let part = if t < from {
                t / from
            } else if t > to {
                (whole - t) / (whole - to)
            } else {
                1.0
            };
            let flat = Vec3::new(c.x, a.y, c.z);
            let rise = Vec3::new(c.x, c.y, c.z) - (a + along * (flat - a).dot(along));
            let end = p + rise * part.clamp(0.0, 1.0);
            let line = end - p;
            if line.length() > 0.3 {
                let up = along.cross(line).normalize();
                let up = if up.y < 0.0 { -up } else { up };
                ink(s, SEAM, |batch| {
                    batch.tilted_block(
                        (p + end) / 2.0,
                        line.normalize(),
                        up,
                        Vec3::new(line.length(), 0.05, 0.035),
                    )
                });
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    let z = (FRONT + BACK) / 2.0;
    hip(
        s,
        TIN,
        [WEST - LIP, BACK - LIP, EAST + LIP, FRONT + LIP],
        (EAVES, TOP),
        [[WEST + 5.4, z], [EAST - 5.4, z]],
    );
    let [x0, z0, x1, z1] = WING;
    hip(
        s,
        TIN,
        [x0 - 0.35, z0 - 0.35, x1 + 0.1, z1 + 0.4],
        (LOW_EAVES, 5.5),
        [[x0 + 5.2, (z0 + z1) / 2.0], [x1 + 0.1, (z0 + z1) / 2.0]],
    );
    let [x0, z0, x1, z1] = REAR;
    let x = (x0 + x1) / 2.0;
    hip(
        s,
        OLD,
        [x0 - 0.35, z0 - 0.35, x1 + 0.35, z1 + 1.2],
        (REAR_EAVES, 9.7),
        [[x, z0 + 6.2], [x, z1 + 1.2]],
    );
    let grey = C(0xa6a49d);
    for (plan, y) in [
        (vec![[61.5, -260.5], [75.1, -260.5], [75.1, z0], [61.5, z0]], 3.62),
        (BLOCKS[5].plan.to_vec(), 5.52),
    ] {
        let corners: Vec<Vec3> = plan.iter().map(|&[x, z]| Vec3::new(x, y, z)).collect();
        sheet3(s, grey, &corners, Vec3::new(65.0, 900.0, -250.0));
    }
    cornices(s);
    pediment(s);
    chimneys(s);
}

fn cornices(s: &mut Scene) {
    let bay = [MIDDLE - BAY, MIDDLE + BAY];
    let runs = [
        (south(FRONT), [WEST, bay[0]], true),
        (south(FORWARD), bay, true),
        (south(FRONT), [bay[1], EAST], true),
        (east(EAST), [-FRONT, -BACK], true),
        (north(BACK), [-EAST, -REAR[2]], false),
        (west(WEST), [BACK, FRONT], false),
    ];
    for (n, (f, [u0, u1], key)) in runs.into_iter().enumerate() {
        let out = if n == 1 || n == 0 { 0.0 } else { 1.0 };
        for (v, d) in [([8.2, 8.3], 0.06), ([8.52, 8.66], 0.3), ([8.66, EAVES + 0.02], LIP)] {
            slab(s, WHITE, f, [u0, u1 + d * out], v, [0.0, d]);
        }
        if key {
            // The Greek key, as a row of small hooks.
            let count = ((u1 - u0) / 0.2) as usize;
            for i in 0..count {
                let u = u0 + (i as f32 + 0.5) * (u1 - u0) / count as f32;
                slab(s, WHITE, f, [u - 0.065, u + 0.065], [8.46, 8.5], [0.0, 0.1]);
                slab(s, WHITE, f, [u - 0.065, u - 0.03], [8.34, 8.46], [0.0, 0.1]);
                slab(s, WHITE, f, [u - 0.01, u + 0.065], [8.34, 8.38], [0.0, 0.1]);
            }
        }
    }
    for (f, u, top) in [
        (south(WING[3]), [WING[0] - 0.35, WING[2]], LOW_EAVES),
        (west(WING[0]), [WING[1], WING[3]], LOW_EAVES),
        (north(WING[1]), [-WING[2], -WING[0]], LOW_EAVES),
        (east(REAR[2]), [-REAR[3], -REAR[1]], REAR_EAVES),
        (west(REAR[0]), [REAR[1], REAR[3]], REAR_EAVES),
        (north(REAR[1]), [-REAR[2], -REAR[0]], REAR_EAVES),
    ] {
        slab(s, WHITE, f, u, [top - 0.22, top - 0.02], [0.0, 0.33]);
        slab(s, WHITE, f, u, [top - 0.36, top - 0.22], [0.0, 0.07]);
    }
}

fn pediment(s: &mut Scene) {
    let f = south(FORWARD);
    let (half, peak) = (BAY + 0.4, 11.3);
    prism(
        s,
        PINK,
        f,
        &[
            [MIDDLE - half + 0.5, EAVES],
            [MIDDLE + half - 0.5, EAVES],
            [MIDDLE, peak - 0.25],
        ],
        [-0.4, 0.0],
    );
    let slope = (peak - EAVES) / half;
    for way in [-1.0, 1.0] {
        let end = [MIDDLE + way * half, EAVES + 0.04];
        bar(s, WHITE, f, end, [MIDDLE, peak - 0.04], 0.2, [-0.3, LIP]);
        bar(
            s,
            WHITE,
            f,
            [end[0] - way * 0.75, end[1]],
            [MIDDLE, peak - 0.34],
            0.12,
            [-0.02, 0.2],
        );
        for i in 0..24 {
            let u = way * (0.12 + i as f32 * 0.2);
            let v = peak - slope * u.abs() - 0.5;
            slab(
                s,
                WHITE,
                f,
                [MIDDLE + u - 0.06, MIDDLE + u + 0.06],
                [v - 0.05, v + 0.05],
                [0.0, 0.1],
            );
        }
        // The roof behind it runs back into the slope of the house.
        let z = (FRONT + BACK) / 2.0;
        let corners = [
            [MIDDLE, peak + 0.06, FORWARD + LIP],
            [MIDDLE + way * (half + 0.05), EAVES + 0.12, FORWARD + LIP],
            [MIDDLE + way * (half + 0.05), EAVES + 0.12, FRONT - 0.2],
            [MIDDLE, TOP + 0.05, z],
        ]
        .map(Vec3::from);
        for part in [[0, 1, 2], [0, 2, 3]] {
            sheet3(s, TIN, &part.map(|i| corners[i]), Vec3::new(MIDDLE, 900.0, z));
        }
    }
}

fn chimneys(s: &mut Scene) {
    for x in [58.7, 74.5] {
        for z in [-231.4, -235.9] {
            cube(s, PINK, [x - 0.4, x + 0.4], [EAVES - 0.2, 10.35], [z - 0.7, z + 0.7]);
            cube(s, FAINT, [x - 0.46, x + 0.46], [10.35, 10.5], [z - 0.76, z + 0.76]);
            for at in [-0.42, 0.0, 0.42] {
                lathe(
                    s,
                    WHITE,
                    [x, z + at],
                    &[(10.5, 0.15), (10.7, 0.12), (10.78, 0.17), (10.92, 0.17), (10.94, 0.12)],
                    8,
                    0.0,
                );
            }
        }
    }
    let grey = C(0xc3c5c4);
    cube(s, PINK, [REAR[0] - 0.5, REAR[0] + 0.5], [FOOT, 9.1], [-247.7, -246.7]);
    cube(s, grey, [73.6, 75.0], [7.4, 10.1], [-252.0, -251.2]);
    cube(s, grey, [65.6, 66.7], [10.6, 11.7], [-236.9, -235.8]);
}
