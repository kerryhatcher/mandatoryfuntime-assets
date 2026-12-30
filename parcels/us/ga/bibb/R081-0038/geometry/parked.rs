//! What was parked in the lot when the photo was taken.

use super::*;

/// The stalls in use in each half of a row, by the number of the line before it. A half is known by the middle of its
/// cars: `(row, x, stalls)`.
const TAKEN: [(usize, f32, &[i32]); 9] = [
    (
        0,
        465.7,
        &[
            0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22,
        ],
    ),
    (1, 478.6, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 14, 15, 16, 17]),
    (1, 484.2, &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
    (2, 480.5, &[0, 1, 2, 3, 4, 5, 6]),
    (2, 486.4, &[0, 1, 2, 3, 4, 5]),
    (3, 497.2, &[0, 1, 2, 3, 4, 6, 7, 8, 11, 12, 13, 14, 15, 16, 17]),
    (3, 503.1, &[2, 3, 6, 7, 11, 13, 14]),
    (4, 516.6, &[0, 1, 4, 5, 6, 7, 8, 9, 10, 13, 14]),
    (4, 522.5, &[0, 1, 2, 3, 5, 7, 8, 9, 11, 14]),
];
const LAST: [i32; 13] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13];
/// Cars that stand outside the straight rows, each with its heading.
const LOOSE: [(Vec2, f32); 5] = [
    (Vec2::new(465.6, 239.0), 90.0),
    (Vec2::new(465.2, 243.8), 270.0),
    (Vec2::new(465.0, 250.95), 90.0),
    (Vec2::new(533.8, 235.3), 270.0),
    (Vec2::new(491.4, 266.9), 142.0),
];
/// Trucks with a box behind the cab, all with the cab to the east.
const TRUCKS: [Vec2; 4] = [
    Vec2::new(503.2, 239.2),
    Vec2::new(514.6, 245.2),
    Vec2::new(502.7, 264.0),
    Vec2::new(502.7, 266.75),
];
/// Buses in their lane: the middle, the length, and whether the front is brown.
const BUSES: [(Vec2, f32, bool); 2] = [
    (Vec2::new(497.2, 231.9), 13.2, false),
    (Vec2::new(516.4, 231.8), 11.8, true),
];

/// Every car, with its heading. One in three has been backed in.
pub fn cars() -> Vec<(Vec2, f32)> {
    let mut all = Vec::new();
    for (row, x, stalls) in TAKEN.into_iter().chain([(5, 535.2, &LAST[..])]) {
        let r = &ROWS[row];
        for &k in stalls {
            let turned = (k * 5 + x as i32) % 3 == 0;
            let push = 0.12 * ((k * 7) % 5 - 2) as f32;
            all.push((
                Vec2::new(x + push, r.first + r.step * (k as f32 + 0.5)),
                if turned { 270.0 } else { 90.0 },
            ));
        }
    }
    let ([a, b], step, lines) = SLANT;
    let along = b - a;
    for k in (0..lines - 1).filter(|k| *k != 9) {
        all.push((
            (a + b) / 2.0 + Vec2::Y * step * (k as f32 + 0.5),
            along.x.atan2(along.y).to_degrees(),
        ));
    }
    all.extend(LOOSE);
    all
}

pub fn draw(s: &mut Scene) {
    for (p, heading) in cars() {
        s.car(p.into(), heading);
    }
    for p in TRUCKS {
        truck(s, p);
    }
    for (p, long, brown) in BUSES {
        bus(s, p, long, brown);
    }
}

/// A box over the ground at `p`: along x, up, and along z.
fn part(s: &mut Scene, mat: Mat, p: Vec2, x: [f32; 2], y: [f32; 2], z: [f32; 2]) {
    let middle = up(p, (y[0] + y[1]) / 2.0) + Vec3::new((x[0] + x[1]) / 2.0, 0.0, (z[0] + z[1]) / 2.0);
    s.mat(mat)
        .block(middle, Vec3::X, Vec3::new(x[1] - x[0], y[1] - y[0], z[1] - z[0]));
}

fn truck(s: &mut Scene, p: Vec2) {
    part(s, Mat::WhiteCar, p, [-3.3, 1.35], [0.85, 3.25], [-1.15, 1.15]);
    part(s, Mat::Charcoal, p, [-3.2, 2.9], [0.55, 0.84], [-0.5, 0.5]);
    part(s, Mat::WhiteCar, p, [1.5, 2.75], [0.6, 2.1], [-0.95, 0.95]);
    part(s, Mat::WhiteCar, p, [2.75, 3.3], [0.6, 1.3], [-0.95, 0.95]);
    part(s, Mat::Glass, p, [2.7, 2.79], [1.38, 2.0], [-0.85, 0.85]);
    part(s, Mat::Glass, p, [1.8, 2.55], [1.35, 2.0], [-0.98, 0.98]);
    for x in [-2.1, 2.4] {
        for z in [-0.88, 0.88] {
            part(s, Mat::Rubber, p, [x - 0.4, x + 0.4], [0.02, 0.8], [z - 0.13, z + 0.13]);
        }
    }
    for z in [-0.9, 0.9] {
        part(s, Mat::TailLight, p, [-3.33, -3.29], [0.95, 1.15], [z - 0.1, z + 0.1]);
    }
}

fn bus(s: &mut Scene, p: Vec2, long: f32, brown: bool) {
    let h = long / 2.0;
    let body = if brown { Mat::Maroon } else { Mat::WhiteCar };
    part(s, body, p, [-h, h], [0.35, 1.45], [-1.27, 1.27]);
    part(s, Mat::Glass, p, [-h + 0.05, h - 0.05], [1.45, 2.55], [-1.22, 1.22]);
    part(s, Mat::WhiteCar, p, [-h, h], [2.55, 3.0], [-1.27, 1.27]);
    let posts = (long / 1.7) as usize;
    for i in 0..=posts {
        let x = -h + 0.06 + (long - 0.12) * i as f32 / posts as f32;
        part(s, body, p, [x - 0.06, x + 0.06], [1.44, 2.56], [-1.25, 1.25]);
    }
    for x in [-h + 2.6, h - 3.2] {
        for z in [-1.18, 1.18] {
            part(
                s,
                Mat::Rubber,
                p,
                [x - 0.48, x + 0.48],
                [0.02, 0.98],
                [z - 0.13, z + 0.13],
            );
        }
    }
    part(s, Mat::PaintGrey, p, [-1.2, 1.2], [3.0, 3.22], [-0.8, 0.8]);
}
