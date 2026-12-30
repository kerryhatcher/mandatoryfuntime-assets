//! The red metal roof behind its balustrade, the flat top with another one, the dome over the stairs, and the chimneys.

use super::*;

const RAIL: [f32; 4] = [-765.4, -82.9, -751.0, -62.1];
const DECK: [f32; 4] = [-760.4, -78.3, -755.2, -66.4];
const LOW: f32 = 50.02;
const TOP: f32 = 52.4;
/// The middle of the dome, and half the box under it.
const SPOT: [f32; 2] = [-763.0, -72.3];
const BOX: f32 = 2.2;

/// Four slopes between two rectangles, with raised seams.
fn slopes(s: &mut Scene, paint: Ink, low: ([f32; 4], f32), high: ([f32; 4], f32), seams: Option<f32>) {
    let corner = |([x0, z0, x1, z1], y): ([f32; 4], f32), i: usize| {
        [
            Vec3::new(x0, y, z0),
            Vec3::new(x1, y, z0),
            Vec3::new(x1, y, z1),
            Vec3::new(x0, y, z1),
        ][i % 4]
    };
    for i in 0..4 {
        let [a, b, c, d] = [corner(low, i), corner(low, i + 1), corner(high, i + 1), corner(high, i)];
        // The slope at the back has a hole for the box under the dome.
        let hole = seams.is_some() && i == 3;
        if hole {
            let y = |x: f32| a.y + (d.y - a.y) * (x - a.x) / (d.x - a.x);
            let p = |x: f32, z: f32| Vec3::new(x, y(x), z);
            let [x0, x1] = [SPOT[0] - BOX, SPOT[0] + BOX];
            let [z0, z1] = [SPOT[1] - BOX, SPOT[1] + BOX];
            for part in [
                vec![a, p(a.x, z1), p(d.x, z1), d],
                vec![p(b.x, z0), b, c, p(c.x, z0)],
                vec![p(a.x, z1), p(a.x, z0), p(x0, z0), p(x0, z1)],
                vec![p(x1, z1), p(x1, z0), p(d.x, z0), p(d.x, z1)],
            ] {
                sheet3(s, paint, &part, Vec3::new(a.x, 900.0, a.z));
            }
        } else {
            sheet3(s, paint, &[a, b, c, d], Vec3::new(a.x, 900.0, a.z));
        }
        let Some(every) = seams else { continue };
        let along = (b - a).normalize();
        let long = a.distance(b);
        // How far each end of the top edge is in from the end of the low one.
        let (left, right) = ((d - a).dot(along), (b - c).dot(along));
        let rise = d - a - along * left;
        for k in 1..(long / every) as usize {
            let u = k as f32 * every;
            let t = 1.0_f32.min(u / left.max(0.01)).min((long - u) / right.max(0.01));
            let (p, q) = (a + along * u, a + along * u + rise * t);
            if hole && (p.z - SPOT[1]).abs() < BOX + 0.05 {
                continue;
            }
            let up = rise.normalize();
            block3(
                s,
                paint,
                (p + q) / 2.0 + along.cross(up).normalize() * 0.0,
                along,
                up,
                Vec3::new(0.035, p.distance(q), 0.05),
            );
        }
    }
}

fn block3(s: &mut Scene, paint: Ink, centre: Vec3, along: Vec3, up: Vec3, size: Vec3) {
    ink(s, paint, |b| b.tilted_block(centre, along, up, size));
}

/// A stone rail on small posts, with a block every so often.
fn balustrade(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [low, high]: [f32; 2], blocks: [usize; 2]) {
    let corners = [
        Vec2::new(x0, z0),
        Vec2::new(x1, z0),
        Vec2::new(x1, z1),
        Vec2::new(x0, z1),
    ];
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let way = (b - a).normalize();
        let along = Vec3::new(way.x, 0.0, way.y);
        let long = a.distance(b);
        let middle = (a + b) / 2.0;
        for (y0, y1, wide) in [(low, low + 0.16, 0.26), (high - 0.12, high, 0.24)] {
            block(
                s,
                WHITE,
                Vec3::new(middle.x, (y0 + y1) / 2.0, middle.y),
                along,
                Vec3::new(long - 0.3, y1 - y0, wide),
            );
        }
        let n = blocks[i % 2];
        for k in 0..n {
            let p = a.lerp(b, k as f32 / n as f32);
            block(
                s,
                WHITE,
                Vec3::new(p.x, (low + high) / 2.0 + 0.03, p.y),
                along,
                Vec3::new(0.5, high - low + 0.06, 0.36),
            );
            let count = (long / n as f32 / 0.24) as usize;
            for j in 1..count {
                let p = a.lerp(b, (k as f32 + j as f32 / count as f32) / n as f32);
                let (y0, y1) = (low + 0.16, high - 0.12);
                lathe(
                    s,
                    WHITE,
                    p.to_array(),
                    &[(y0, 0.05), (y0 + 0.12, 0.075), (y0 + 0.3, 0.035), (y1, 0.055)],
                    6,
                    0.0,
                );
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    slopes(s, RED, (EAVES, 49.79), (RAIL, LOW), None);
    slopes(s, RED, (RAIL, LOW), (DECK, TOP), Some(0.6));
    let [x0, z0, x1, z1] = DECK;
    let deck: Vec<Vec3> = rect(DECK).into_iter().map(|[x, z]| Vec3::new(x, TOP, z)).collect();
    sheet3(s, C(0xdad5c8), &deck, Vec3::new(x0, 900.0, z0));
    balustrade(s, RAIL, [LOW, 51.0], [5, 7]);
    balustrade(s, [x0 + 0.2, z0 + 0.2, x1 - 0.2, z1 - 0.2], [TOP, 53.3], [2, 4]);
    // The machines and the hatch on the flat top.
    cube(s, C(0xc9c9c5), [-759.0, -757.0], [TOP, 53.2], [-73.8, -70.2]);
    cube(s, RED, [-759.6, -758.4], [TOP, 52.7], [-76.4, -75.0]);
    // The dome, on a square foot, with a ring of glass at the top.
    let spot = SPOT;
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let f = Face::new(Vec3::new(spot[0], 0.0, spot[1]) + out * BOX, out);
        slab(s, WHITE, f, [-BOX, BOX], [50.05, 51.6], [-0.08, 0.0]);
    }
    // What is flat round the foot of the dome.
    for [a, b] in [
        [0.0_f32, 45.0],
        [45.0, 90.0],
        [90.0, 135.0],
        [135.0, 180.0],
        [180.0, 225.0],
        [225.0, 270.0],
        [270.0, 315.0],
        [315.0, 360.0],
    ] {
        let at = |a: f32, r: f32| {
            let (sin, cos) = a.to_radians().sin_cos();
            Vec3::new(spot[0] + r * sin, 51.6, spot[1] + r * cos)
        };
        let square = |a: f32| {
            let (sin, cos) = a.to_radians().sin_cos();
            BOX / sin.abs().max(cos.abs())
        };
        sheet3(
            s,
            WHITE,
            &[at(a, 2.09), at(a, square(a)), at(b, square(b)), at(b, 2.09)],
            Vec3::new(spot[0], 900.0, spot[1]),
        );
    }
    lathe(
        s,
        RED,
        spot,
        &[
            (51.6, 2.1),
            (51.9, 2.05),
            (52.3, 1.85),
            (52.75, 1.45),
            (53.1, 0.95),
            (53.2, 0.75),
        ],
        24,
        0.0,
    );
    lathe(s, M(Mat::Glass), spot, &[(53.2, 0.65), (53.55, 0.65)], 16, 0.0);
    for i in 0..12 {
        let a = std::f32::consts::TAU * i as f32 / 12.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        block(
            s,
            WHITE,
            Vec3::new(spot[0], 53.37, spot[1]) + out * 0.65,
            out,
            Vec3::new(0.06, 0.36, 0.05),
        );
    }
    lathe(
        s,
        WHITE,
        spot,
        &[(53.54, 0.78), (53.62, 0.78), (53.75, 0.4), (53.95, 0.02)],
        16,
        0.0,
    );
    for (x, z) in [(-761.5, -80.3), (-755.7, -80.3), (-761.5, -64.6), (-755.7, -64.6)] {
        chimney(s, [x, z], [50.3, 53.35], [0.6, 0.38]);
    }
}

pub fn chimney(s: &mut Scene, [x, z]: [f32; 2], [low, high]: [f32; 2], [a, b]: [f32; 2]) {
    cube(s, STUCCO, [x - a, x + a], [low, high - 0.3], [z - b, z + b]);
    cube(
        s,
        WHITE,
        [x - a - 0.07, x + a + 0.07],
        [high - 0.3, high - 0.14],
        [z - b - 0.07, z + b + 0.07],
    );
    cube(s, STUCCO, [x - a, x + a], [high - 0.14, high], [z - b, z + b]);
}

/// The hipped roof of a wing or an outbuilding, with a board and pairs of brackets under its eaves.
pub fn hipped(s: &mut Scene, paint: Ink, [x0, z0, x1, z1]: [f32; 4], [low, high]: [f32; 2]) {
    let out = 0.65;
    let half = (x1 - x0) / 2.0;
    let x = f32::midpoint(x0, x1);
    slopes(
        s,
        paint,
        ([x0 - out, z0 - out, x1 + out, z1 + out], low),
        ([x - 0.02, z0 + half, x + 0.02, z1 - half], high),
        None,
    );
    cube(
        s,
        WHITE,
        [x0 - out, x1 + out],
        [low - 0.14, low - 0.01],
        [z0 - out, z1 + out],
    );
    for (f, long) in [
        (Face::new(Vec3::new(x1, 0.0, f32::midpoint(z0, z1)), Vec3::X), z1 - z0),
        (Face::new(Vec3::new(x0, 0.0, f32::midpoint(z0, z1)), -Vec3::X), z1 - z0),
        (Face::new(Vec3::new(x, 0.0, z1), Vec3::Z), x1 - x0),
        (Face::new(Vec3::new(x, 0.0, z0), -Vec3::Z), x1 - x0),
    ] {
        slab(
            s,
            WHITE,
            f,
            [-long / 2.0, long / 2.0],
            [low - 0.5, low - 0.14],
            [0.0, 0.06],
        );
        let count = (long / 1.8).round() as usize;
        for i in 0..=count {
            let u = -long / 2.0 + 0.2 + (long - 0.4) * i as f32 / count as f32;
            for at in [-0.12, 0.12] {
                slab(
                    s,
                    WHITE,
                    f,
                    [u + at - 0.04, u + at + 0.04],
                    [low - 0.3, low - 0.14],
                    [0.06, 0.5],
                );
                slab(
                    s,
                    WHITE,
                    f,
                    [u + at - 0.04, u + at + 0.04],
                    [low - 0.44, low - 0.3],
                    [0.06, 0.25],
                );
            }
        }
    }
}
