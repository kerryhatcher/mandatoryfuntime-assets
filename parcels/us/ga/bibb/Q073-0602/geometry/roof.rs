//! The four low gables, the cupola with a window in each of its eight sides, and the chimneys.

use super::*;

const RIDGE: f32 = 50.65;
const TIN: Ink = C(0xdddbd5);
/// The middle of the cupola on the middle line, and how far its walls are from there.
const HUB: f32 = 2.7;
const WIDE: f32 = 3.62;
const TOP: f32 = 53.7;

pub fn draw(s: &mut Scene) {
    let above = Vec3::Y * 900.0;
    for arm in FRONT.iter().chain(&REAR) {
        gable(s, arm);
    }
    // The flat parts between the arms.
    let edge = DOOR[1] - 0.44;
    let far = BACK[1] + 0.44;
    let past = WIDE / std::f32::consts::FRAC_PI_8.cos() * std::f32::consts::FRAC_PI_8.sin();
    let (front, back) = (HUB - WIDE, HUB + WIDE);
    let side = |way: f32| {
        [
            [way * past, back],
            [way * 2.5, back + past - 2.5],
            [way * 2.5, far],
            [way * past, far],
        ]
    };
    for corners in [
        [[-1.1, edge], [1.1, edge], [1.1, front], [-1.1, front]],
        [[-past, back], [past, back], [past, far], [-past, far]],
        side(-1.0),
        side(1.0),
    ] {
        let corners = corners.map(|[u, v]| p3(u, EAVES + 0.01, v));
        sheet3(s, TIN, &corners, corners[0] + above);
    }
    cupola(s);
    for way in [-1.0, 1.0] {
        chimney(s, [way * 4.05, 0.35], way);
        chimney(s, [way * 4.95, 4.75], -way);
    }
    let (left, right) = (REAR[0], REAR[1]);
    for (arm, [o0, s0, o1, s1], y) in [(left, LEFT_ROOM, 47.3), (right, RIGHT_ROOM, 48.0)] {
        let (a, b) = if s1.abs() > s0.abs() {
            (s0, s1 + 0.2)
        } else {
            (s0 - 0.2, s1)
        };
        let ring =
            |y: f32| [arm.at(o0, a), arm.at(o1 + 0.2, a), arm.at(o1 + 0.2, b), arm.at(o0, b)].map(|[u, v]| p3(u, y, v));
        let corners = ring(y + 0.12);
        sheet3(s, TIN, &corners, corners[0] + above);
        let (low, hub) = (ring(y), corners.iter().sum::<Vec3>() / 4.0);
        for i in 0..4 {
            let j = (i + 1) % 4;
            let middle = (low[i] + low[j]) / 2.0;
            sheet3(
                s,
                WHITE,
                &[low[i], low[j], corners[j], corners[i]],
                middle + (middle - hub).with_y(0.0) * 300.0,
            );
        }
        sheet3(s, SHADE, &low, low[0] - above);
    }
}

/// The two slopes of an arm, and the triangle at its end between sloping mouldings.
fn gable(s: &mut Scene, arm: &Arm) {
    let (edge, end) = (arm.half + 0.46, arm.end + 0.46);
    let p = |o: f32, side: f32, y: f32| {
        let [u, v] = arm.at(o, side);
        p3(u, y, v)
    };
    for way in [-1.0, 1.0] {
        // Each slope is cut where the hall goes on up through it.
        let (hub, off) = (
            Vec2::new(0.0, HUB - arm.from).dot(arm.way),
            Vec2::new(0.0, HUB - arm.from).dot(arm.way.perp()),
        );
        let past = WIDE * std::f32::consts::FRAC_PI_8.tan();
        let start = |side: f32| {
            let d = (side - off).abs();
            if d <= past {
                hub + WIDE
            } else if d < WIDE {
                hub + WIDE + past - d
            } else {
                0.5
            }
        };
        let rise = |side: f32| EAVES + 0.02 + (RIDGE - EAVES - 0.02) * (1.0 - side.abs() / edge);
        let mut cuts: Vec<f32> = [0.0, way * edge]
            .into_iter()
            .chain(
                [-WIDE + 0.001, -WIDE - 0.001, -past, past, WIDE - 0.001, WIDE + 0.001]
                    .map(|d| off + d)
                    .into_iter()
                    .filter(|c| c * way > 0.0 && c.abs() < edge),
            )
            .collect();
        cuts.sort_by(f32::total_cmp);
        for w in cuts.windows(2) {
            let corners = [
                p(start(w[0]), w[0], rise(w[0])),
                p(end, w[0], rise(w[0])),
                p(end, w[1], rise(w[1])),
                p(start(w[1]), w[1], rise(w[1])),
            ];
            sheet3(s, TIN, &corners, corners[0] + Vec3::Y * 900.0);
            sheet3(
                s,
                WHITE,
                &corners.map(|c| c - Vec3::Y * 0.02),
                corners[0] - Vec3::Y * 900.0,
            );
        }
        // Standing seams.
        for i in 0..14 {
            let o = 5.6 + i as f32 * 0.75;
            if o > end - 0.2 {
                break;
            }
            let (a, b) = (p(o, way * edge, EAVES + 0.02), p(o, 0.0, RIDGE));
            let along = (b - a).normalize();
            let side = turned(arm.way);
            ink(s, C(0xc4c2bb), |batch| {
                batch.tilted_block(
                    (a + b) / 2.0,
                    along,
                    side.cross(along) * side.cross(along).y.signum(),
                    Vec3::new(a.distance(b), 0.05, 0.03),
                )
            });
        }
    }
    let (f, _) = arm.end();
    let rise = (RIDGE - EAVES) / edge;
    poly(
        s,
        WHITE,
        f,
        &[
            [-arm.half, EAVES],
            [arm.half, EAVES],
            [arm.half, EAVES + 0.46 * rise - 0.05],
            [0.0, RIDGE - 0.05],
            [-arm.half, EAVES + 0.46 * rise - 0.05],
        ],
        0.02,
    );
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [way * edge, EAVES - 0.06],
            [0.0, RIDGE - 0.1],
            0.2,
            [0.0, 0.47],
        );
        bar(
            s,
            SHADE,
            f,
            [way * (edge - 0.35), EAVES - 0.1],
            [0.0, RIDGE - 0.27],
            0.12,
            [0.0, 0.2],
        );
    }
}

pub fn octagon(r: f32) -> [[f32; 2]; 8] {
    let long = r / std::f32::consts::FRAC_PI_8.cos();
    // From left to right as seen from outside, from the front.
    std::array::from_fn(|i| {
        let a = (i as f32 - 0.5) * std::f32::consts::FRAC_PI_4;
        [long * a.sin(), HUB - long * a.cos()]
    })
}

fn cupola(s: &mut Scene) {
    let walls = octagon(WIDE);
    let eaves = octagon(WIDE + 0.5).map(|[u, v]| p3(u, TOP, v));
    let peak = p3(0.0, 54.65, HUB);
    for i in 0..8 {
        let (a, b) = (walls[i], walls[(i + 1) % 8]);
        let (f, half) = between(a, b);
        clapboards(s, LINE, f, [-half + 0.14, -0.56], [50.0, 52.7], 0.17);
        clapboards(s, LINE, f, [0.56, half - 0.14], [50.0, 52.7], 0.17);
        for way in [-1.0, 1.0] {
            slab(
                s,
                WHITE,
                f,
                [way * (half - 0.07) - 0.07, way * (half - 0.07) + 0.07],
                [EAVES, 52.7],
                [0.0, 0.03],
            );
            slab(
                s,
                SHUTTER,
                f,
                [way * 0.81 - 0.22, way * 0.81 + 0.22],
                [50.75, 52.39],
                [0.0, 0.06],
            );
        }
        for (d, y) in [
            (0.07, [52.7, 53.0]),
            (0.13, [53.0, 53.06]),
            (0.05, [53.06, 53.36]),
            (0.36, [53.45, 53.58]),
            (0.5, [53.58, TOP]),
        ] {
            let wide = half + d * std::f32::consts::FRAC_PI_8.tan();
            slab(s, WHITE, f, [-wide, wide], y, [-0.3, d]);
        }
        for k in 0..14 {
            let u = -half + (k as f32 + 0.5) * half / 7.0;
            slab(s, WHITE, f, [u - 0.05, u + 0.05], [53.36, 53.45], [0.0, 0.22]);
        }
        sheet3(
            s,
            TIN,
            &[eaves[i] + Vec3::Y * 0.01, eaves[(i + 1) % 8] + Vec3::Y * 0.01, peak],
            peak + Vec3::Y * 900.0,
        );
        let seam = peak - eaves[i];
        let side = seam.cross(Vec3::Y).normalize();
        ink(s, C(0xc4c2bb), |batch| {
            batch.tilted_block(
                (peak + eaves[i]) / 2.0 + Vec3::Y * 0.01,
                seam.normalize(),
                side.cross(seam.normalize()),
                Vec3::new(seam.length(), 0.06, 0.05),
            )
        });
    }
}

/// A plain tall chimney of painted brick, square to an arm.
fn chimney(s: &mut Scene, [u, v]: [f32; 2], way: f32) {
    let along = turned(Vec2::new(FRAC_1_SQRT_2, way * FRAC_1_SQRT_2));
    let mut part = |paint: Ink, [w, d]: [f32; 2], [low, high]: [f32; 2]| {
        block(
            s,
            paint,
            p3(u, (low + high) / 2.0, v),
            along,
            Vec3::new(w, high - low, d),
        )
    };
    let brick = C(0x6e4a40);
    part(brick, [1.05, 0.55], [49.6, 54.5]);
    part(brick, [1.15, 0.65], [54.5, 54.75]);
    part(C(0x2b2421), [0.8, 0.3], [54.75, 54.77]);
}
