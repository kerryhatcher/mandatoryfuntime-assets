//! The reading room: tall windows, a round end, and a roof in two steps with a row of small windows between them.

use super::*;

/// The foot of the upper step of the roof: how far from the middle, and how high.
const STEP: (f32, f32) = (2.75, 11.25);
const UPPER_EAVES: f32 = 12.25;
const RIDGE: f32 = 14.85;
const CURVE: usize = 20;
/// The upper roof starts inside the slates of the front part.
const START: f32 = 2.6;

pub fn chimney_plans() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    [8.4, 14.9, 21.4]
        .map(|z| (rect([WEST - 0.4, z - 0.45, WEST, z + 0.45]), FOOT, 9.8))
        .to_vec()
}

/// A slope that goes down both sides and round the end, from one height and distance from the middle to another.
fn skirt(s: &mut Scene, paint: Ink, start: f32, (r0, y0): (f32, f32), (r1, y1): (f32, f32)) {
    let line = |r: f32, y: f32| -> Vec<Vec3> {
        let end = round_end(r, CURVE).map(move |[x, z]| Vec3::new(x, y, z));
        [Vec3::new(ROUND[0] + r, y, start)]
            .into_iter()
            .chain(end)
            .chain([Vec3::new(ROUND[0] - r, y, start)])
            .collect()
    };
    let (low, high) = (line(r0, y0), line(r1, y1));
    let upright = (y1 - y0).abs() > (r1 - r0).abs() * 4.0;
    for i in 0..low.len() - 1 {
        let middle = (low[i] + low[i + 1]) / 2.0;
        let out = Vec3::new(middle.x - ROUND[0], 0.0, (middle.z - ROUND[1]).max(0.0)).normalize_or_zero();
        let toward = if upright {
            middle + out * 100.0
        } else {
            middle + Vec3::Y * 300.0
        };
        if high[i].distance(high[i + 1]) < 0.001 {
            sheet3(s, paint, &[low[i], low[i + 1], high[i]], toward);
        } else {
            sheet3(s, paint, &[low[i], low[i + 1], high[i + 1], high[i]], toward);
        }
    }
}

/// Seams down a slope.
fn seams(s: &mut Scene, start: f32, (r0, y0): (f32, f32), (r1, y1): (f32, f32)) {
    let mut seam = |low: Vec3, high: Vec3| {
        let line = (high - low).normalize();
        let flat = line.cross(Vec3::Y).normalize();
        let up = flat.cross(line).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        ink(s, TIN, |batch| {
            batch.tilted_block((low + high) / 2.0, line, up, Vec3::new(low.distance(high), 0.09, 0.045))
        });
    };
    let count = ((ROUND[1] - start) / 0.8) as usize;
    for i in 0..=count {
        let z = start + (ROUND[1] - start) * i as f32 / count as f32;
        for way in [-1.0, 1.0] {
            seam(
                Vec3::new(ROUND[0] + way * r0, y0, z),
                Vec3::new(ROUND[0] + way * r1, y1, z),
            );
        }
    }
    for ([x0, z0], [x1, z1]) in round_end(r0, CURVE)
        .zip(round_end(r1.max(0.05), CURVE))
        .skip(1)
        .take(CURVE - 1)
    {
        seam(Vec3::new(x0, y0, z0), Vec3::new(x1, y1, z1));
    }
}

pub fn draw(s: &mut Scene) {
    roofs(s);
    let f = east();
    let brick_band = |s: &mut Scene, f: Face, u: [f32; 2]| {
        slab(s, DARK, f, u, [HALL_EAVES - 0.42, HALL_EAVES - 0.28], [0.0, 0.07]);
        slab(s, DARK, f, u, [HALL_EAVES - 0.2, HALL_EAVES - 0.05], [0.0, 0.13]);
        slab(s, DARK, f, u, [2.55, 2.7], [0.0, 0.06]);
    };
    let west = Face::new(Vec3::new(WEST, 0.0, 0.0), Vec3::NEG_X);
    brick_band(s, f, [-ROUND[1], -JOINT]);
    brick_band(s, west, [JOINT, ROUND[1]]);
    for i in 0..8 {
        reading_window(s, f, -(7.5 + i as f32 * 1.92), 0.4);
    }
    for i in 0..5 {
        lower_window(s, f, -(8.4 + i as f32 * 3.0));
    }
    for z in [10.6, 12.7, 17.1, 19.2] {
        reading_window(s, west, z, 0.4);
    }
    for z in [13.4, 20.0] {
        slab(
            s,
            PIPE,
            f,
            [-z - 0.05, -z + 0.05],
            [FOOT, HALL_EAVES - 0.1],
            [0.0, 0.15],
        );
    }
    // Round the end the walls are flat pieces, with a window in the middle of some of them.
    let points: Vec<[f32; 2]> = round_end(RADIUS, CURVE).collect();
    for i in 0..CURVE {
        let (a, b) = (Vec2::from(points[i]), Vec2::from(points[i + 1]));
        let middle = (a + b) / 2.0;
        let out = middle - Vec2::from(ROUND);
        let f = Face::new(Vec3::new(middle.x, 0.0, middle.y), Vec3::new(out.x, 0.0, out.y));
        let half = a.distance(b) / 2.0;
        brick_band(s, f, [-half - 0.01, half + 0.01]);
        match i {
            1 | 4 | 7 | 11 => reading_window(s, f, 0.0, 0.36),
            9 => {
                // The back door.
                slab(s, WHITE, f, [-0.42, 0.42], [FOOT, 0.4], [0.0, 0.06]);
                slab(s, C(0x5c5a45), f, [-0.36, 0.36], [FOOT, 0.32], [0.06, 0.09]);
            }
            _ => {}
        }
        if i == 4 {
            lower_window(s, f, 0.0);
        }
    }
    for (plan, _, top) in chimney_plans() {
        let ([x0, z0], [x1, z1]) = (plan[0], plan[2]);
        cube(s, BRICK, [x0, x1 + 0.5], [FOOT, top], [z0, z1]);
        cube(
            s,
            PALE,
            [x0 - 0.06, x1 + 0.56],
            [top, top + 0.14],
            [z0 - 0.06, z1 + 0.06],
        );
    }
    low_part(s);
}

fn roofs(s: &mut Scene) {
    let slope = (STEP.1 - HALL_EAVES) / (RADIUS - STEP.0);
    let lip = 0.3;
    let edge = (RADIUS + lip, HALL_EAVES - lip * slope + 0.05);
    skirt(s, TIN, JOINT, edge, STEP);
    seams(s, JOINT + 0.4, edge, STEP);
    skirt(
        s,
        PIPE,
        JOINT,
        (RADIUS + lip + 0.02, edge.1 - 0.12),
        (RADIUS + lip + 0.02, edge.1 + 0.03),
    );
    // The row of small windows, in a white frame.
    skirt(s, WHITE, START, (STEP.0, STEP.1 - 0.3), (STEP.0, UPPER_EAVES));
    let pane = |s: &mut Scene, f: Face| {
        slab(
            s,
            C(0x2c3944),
            f,
            [-0.24, 0.24],
            [STEP.1 + 0.2, UPPER_EAVES - 0.15],
            [-0.02, 0.03],
        )
    };
    let count = ((ROUND[1] - JOINT) / 0.62) as usize;
    for i in 0..count {
        let z = JOINT + (i as f32 + 0.5) * (ROUND[1] - JOINT) / count as f32;
        for way in [-1.0, 1.0] {
            pane(s, Face::new(Vec3::new(ROUND[0] + way * STEP.0, 0.0, z), Vec3::X * way));
        }
    }
    for i in 0..13 {
        let a = PI * (i as f32 + 0.5) / 13.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        pane(s, Face::new(Vec3::new(ROUND[0], 0.0, ROUND[1]) + out * STEP.0, out));
    }
    let upper = (STEP.0 + 0.38, UPPER_EAVES - 0.05);
    skirt(s, TIN, START, upper, (0.0, RIDGE));
    seams(s, JOINT, upper, (0.0, RIDGE));
    skirt(
        s,
        PIPE,
        START,
        (upper.0 + 0.02, upper.1 - 0.1),
        (upper.0 + 0.02, upper.1 + 0.03),
    );
    cube(
        s,
        TIN,
        [ROUND[0] - 0.07, ROUND[0] + 0.07],
        [RIDGE - 0.05, RIDGE + 0.08],
        [START, ROUND[1]],
    );
}

/// A window nearly five metres high in two parts, with a carved panel between them.
fn reading_window(s: &mut Scene, f: Face, u: f32, half: f32) {
    window(s, f, u, half, [3.2, 5.7]);
    slab(s, C(0xc9b9a4), f, [u - half, u + half], [5.8, 6.05], [0.0, 0.05]);
    window(s, f, u, half, [6.13, 7.75]);
    slab(s, PALE, f, [u - half - 0.18, u + half + 0.18], [7.83, 8.12], [0.0, 0.1]);
    slab(
        s,
        PALE,
        f,
        [u - half - 0.18, u + half + 0.18],
        [2.98, 3.17],
        [0.0, 0.13],
    );
}

fn lower_window(s: &mut Scene, f: Face, u: f32) {
    window(s, f, u, 0.45, [-0.4, 1.5]);
    slab(s, PALE, f, [u - 0.65, u + 0.65], [1.58, 1.85], [0.0, 0.1]);
    slab(s, PALE, f, [u - 0.6, u + 0.6], [-0.62, -0.43], [0.0, 0.07]);
}

/// The square part beside the round end, under a low roof.
fn low_part(s: &mut Scene) {
    let [x0, z0, x1, z1] = BACK;
    let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    lathe_square(s, [x, z], [(x1 - x0) / 2.0 + 0.25, (z1 - z0) / 2.0 + 0.25], [6.58, 7.6]);
    let f = Face::new(Vec3::new(x0, 0.0, z), Vec3::NEG_X);
    window(s, f, 0.0, 0.4, [3.4, 5.4]);
    slab(s, DARK, f, [-1.7, 1.7], [6.3, 6.5], [0.0, 0.08]);
}

/// A low roof with four slopes that meet in a point.
fn lathe_square(s: &mut Scene, [x, z]: [f32; 2], [half_x, half_z]: [f32; 2], [low, high]: [f32; 2]) {
    let corner = |sx: f32, sz: f32| Vec3::new(x + sx * half_x, low, z + sz * half_z);
    let ring = [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(1.0, 1.0),
        corner(-1.0, 1.0),
    ];
    for i in 0..4 {
        sheet3(
            s,
            TIN,
            &[ring[i], ring[(i + 1) % 4], Vec3::new(x, high, z)],
            Vec3::new(x, 300.0, z),
        );
    }
}
