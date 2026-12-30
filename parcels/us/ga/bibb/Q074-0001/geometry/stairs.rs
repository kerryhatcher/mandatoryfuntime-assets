//! The horseshoe steps: two flights that curve down from one landing, with iron rails, and a niche between them.

use super::*;

pub const LANDING: [f32; 4] = [MIDDLE - 1.1, -2.6, MIDDLE + 1.1, EDGE];
/// The inside and the outside of a flight, from the middle of its curve.
const NEAR: f32 = 1.75;
const FAR: f32 = 3.05;
const PARTS: usize = 12;
const CENTRE: f32 = -4.3;

/// A place on a flight: `way` is -1 at the left, and `part` goes from 0 at the landing to 1 at its foot.
fn place(way: f32, r: f32, part: f32) -> [f32; 2] {
    let a = FRAC_PI_2 * part;
    [MIDDLE + way * (1.1 + r * a.sin()), CENTRE + r * a.cos()]
}

fn low() -> f32 {
    map::ground(at(MIDDLE - 3.5, CENTRE)).max(map::ground(at(MIDDLE + 3.5, CENTRE)))
}

/// The height of a flight after so many of its parts.
fn height(i: usize) -> f32 {
    FLOOR - (FLOOR - low()) * i as f32 / (PARTS + 1) as f32
}

/// The outline of every tread, with its height.
pub fn treads() -> impl Iterator<Item = (Vec<[f32; 2]>, f32)> {
    [-1.0, 1.0].into_iter().flat_map(|way| {
        (0..PARTS).map(move |i| {
            let (a, b) = (i as f32 / PARTS as f32, (i + 1) as f32 / PARTS as f32);
            (
                FRAME.outline(&[
                    place(way, NEAR, a),
                    place(way, FAR, a),
                    place(way, FAR, b),
                    place(way, NEAR, b),
                ]),
                height(i + 1),
            )
        })
    })
}

fn rod(s: &mut Scene, a: Vec3, b: Vec3, wide: f32) {
    let way = (b - a).normalize();
    let side = if way.y.abs() > 0.8 { level(FRAME.u) } else { Vec3::Y };
    ink(s, IRON, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            way,
            (side - way * side.dot(way)).normalize(),
            Vec3::new(a.distance(b), wide, wide),
        )
    });
}

pub fn draw(s: &mut Scene) {
    let tall = 0.85;
    for way in [-1.0, 1.0] {
        for (r, lean) in [(NEAR + 0.04, -0.1), (FAR - 0.04, 0.1)] {
            let count = PARTS * 3;
            let foot = |i: usize| {
                let part = i as f32 / count as f32;
                let p = place(way, r, part);
                p3(
                    p[0],
                    FLOOR - (FLOOR - low()) * (part * PARTS as f32 + 0.5) / (PARTS + 1) as f32,
                    p[1],
                )
            };
            // The pickets lean out at their tops.
            let head = |i: usize| {
                let p = place(way, r + lean, i as f32 / count as f32);
                p3(p[0], foot(i).y + tall, p[1])
            };
            let bend = |i: usize| foot(i).lerp(foot(i).with_y(foot(i).y + tall), 0.7);
            for i in 0..=count {
                rod(s, foot(i) - Vec3::Y * 0.1, bend(i), 0.014);
                rod(s, bend(i), head(i), 0.014);
                if i > 0 {
                    rod(s, head(i - 1), head(i), 0.035);
                    rod(s, foot(i - 1) + Vec3::Y * 0.1, foot(i) + Vec3::Y * 0.1, 0.018);
                }
            }
            // A post at the foot, with a ball of brass.
            let end = place(way, r, 1.0);
            let p = at(end[0], end[1]);
            let y = low();
            drum(s, IRON, [p.x, p.y], (y - 0.1, 0.03), (y + tall + 0.12, 0.03), 8, 0.0);
            lathe(
                s,
                C(0xb08d3e),
                [p.x, p.y],
                &[
                    (y + tall + 0.12, 0.02),
                    (y + tall + 0.16, 0.055),
                    (y + tall + 0.21, 0.065),
                    (y + tall + 0.26, 0.05),
                    (y + tall + 0.29, 0.005),
                ],
                10,
                0.0,
            );
        }
    }
    let f = facing(LANDING[1] + 0.05);
    for y in [0.1, tall] {
        slab(
            s,
            IRON,
            f,
            [LANDING[0], LANDING[2]],
            [FLOOR + y - 0.03, FLOOR + y],
            [-0.015, 0.015],
        );
    }
    for i in 0..=18 {
        let u = LANDING[0] + 0.02 + (LANDING[2] - LANDING[0] - 0.04) * i as f32 / 18.0;
        slab(
            s,
            IRON,
            f,
            [u - 0.007, u + 0.007],
            [FLOOR, FLOOR + tall],
            [-0.007, 0.007],
        );
    }
    niche(s);
}

/// The rough wall under the landing, and its niche with a small figure on a stand.
fn niche(s: &mut Scene) {
    let f = facing(LANDING[1]);
    slab(
        s,
        STUCCO,
        f,
        [LANDING[0], LANDING[2]],
        [FOOT, FLOOR - 0.16],
        [0.0, 0.05],
    );
    let shape = |r: f32, low: f32| {
        let mut line = arch(MIDDLE, r, 39.75, r, 8);
        line.extend([[MIDDLE + r, low], [MIDDLE - r, low]]);
        line
    };
    prism(s, SHADE, f, &shape(0.42, 38.95), [0.05, 0.08]);
    poly(s, C(0x5f5a50), f, &shape(0.32, 39.0), 0.085);
    let c = at(MIDDLE, LANDING[1] - 0.16);
    lathe(
        s,
        WHITE,
        [c.x, c.y],
        &[
            (38.9, 0.13),
            (39.0, 0.13),
            (39.02, 0.08),
            (39.3, 0.1),
            (39.52, 0.07),
            (39.66, 0.1),
            (39.74, 0.035),
            (39.78, 0.06),
            (39.87, 0.055),
            (39.92, 0.01),
        ],
        10,
        0.0,
    );
}
