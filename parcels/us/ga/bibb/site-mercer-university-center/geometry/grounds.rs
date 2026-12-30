//! Round the center: the terrace before the food court, the plaza before the arena, and what is on the roofs.

use super::*;

const WALL: Mat = Mat::RedBrick;

#[rustfmt::skip]
pub const YARD: Yard = Yard {
    paved: &[
        // The terrace, the way in from the north, the plaza with its rows of brick, and the walk round the south.
        (Mat::Paver, &[[-5.6, -10.8], [-0.1, -10.8], [-0.1, 17.4], [-5.6, 17.4]]),
        (Mat::Concrete, &[[-9.6, 23.4], [-4.5, 23.4], [-4.5, 37.8], [-9.6, 37.8]]),
        (Mat::Paver, &[[117.1, -9.6], [174.0, -9.6], [174.0, 8.2], [117.1, 8.2]]),
        (Mat::Concrete, &[[174.3, -4.0], [178.6, -4.0], [178.6, 40.0], [174.3, 40.0]]),
        (Mat::Concrete, &[[139.9, -18.6], [150.6, -18.6], [150.6, -9.6], [139.9, -9.6]]),
        (Mat::Asphalt, &[[36.0, -8.0], [70.0, -8.0], [70.0, 7.5], [36.0, 7.5]]),
    ],
    paths: &[
        (Mat::RedPaver, &[[128.8, -9.0], [128.8, 7.8]], 2.2), (Mat::RedPaver, &[[139.4, -9.0], [139.4, 7.8]], 2.2), (Mat::RedPaver, &[[149.9, -9.0], [149.9, 7.8]], 2.2), (Mat::RedPaver, &[[160.4, -9.0], [160.4, 7.8]], 2.2),
    ],
    beds: &[&[[76.0, -5.6], [116.0, -5.6], [116.0, 0.2], [76.0, 0.2]], &[[118.0, -20.0], [139.4, -20.0], [139.4, -10.2], [118.0, -10.2]], &[[151.2, -20.0], [166.6, -20.0], [166.6, -10.2], [151.2, -10.2]]],
    hedges: &[(&[[121.0, -16.4], [138.6, -16.4]], 2.4, 1.2), (&[[151.6, -16.2], [175.0, -16.0]], 2.4, 1.2), (&[[-8.4, -10.0], [-8.4, 14.0]], 1.0, 0.8), (&[[-8.4, 40.0], [-8.4, 58.0]], 1.0, 0.8)],
    fences: &[(&[[-5.7, -10.8], [-5.7, 17.2]], 1.0, Fence::Iron), (&[[-0.2, -10.9], [-5.7, -10.9]], 1.0, Fence::Iron)],
    walls: &[(&[[118.6, -9.8], [139.6, -9.8]], 0.4, 0.7, WALL), (&[[151.0, -9.8], [167.8, -9.8]], 0.4, 0.7, WALL), (&[[167.8, -9.8], [167.8, -4.2]], 0.4, 0.7, WALL)],
    ..Yard::EMPTY
};

/// The piers of brick with caps of stone at the plaza and the way in.
const PIERS: [[f32; 2]; 8] = [
    [118.6, -9.8],
    [139.6, -9.8],
    [151.0, -9.8],
    [167.8, -9.8],
    [-9.9, 23.0],
    [-9.9, 38.2],
    [-5.7, -10.9],
    [167.8, -4.0],
];
/// The lamps of the plaza.
const LAMPS: [[f32; 2]; 6] = [
    [123.6, -7.6],
    [134.2, -7.6],
    [155.2, -7.6],
    [165.4, -7.6],
    [176.6, 6.0],
    [176.6, 28.0],
];

pub fn build(m: &mut Model) {
    for [u, v] in PIERS {
        let y = map::ground(at(u, v));
        let plan = |half: f32| plan([u - half, v - half, u + half, v + half]);
        m.solid(Mat::RedBrick, plan(0.35), y - 0.6, y + 1.25);
        m.solid(Mat::Stone, plan(0.42), y + 1.25, y + 1.38);
    }
    // The landing before the doors in the north, and the steps up to it.
    m.floor(
        plan([-6.4, 28.2, -4.2, 33.4]),
        MAIN - 0.03,
        0.6,
        Mat::Paver,
        Mat::Concrete,
    );
    let foot = at(-8.6, 30.8);
    let low = [29.8, 30.8, 31.8]
        .map(|v| map::ground(at(-8.6, v)))
        .into_iter()
        .fold(MAIN - 0.2, f32::min);
    outdoors::steps(m, foot, at(-6.36, 30.8), 2.0, [low, MAIN - 0.04], Mat::Concrete);
    for [u, v] in LAMPS {
        let y = map::ground(at(u, v));
        m.edge(at(u - 0.1, v), at(u + 0.1, v), 0.2, y, y + 3.0);
    }
}

pub fn paint(_: &mut Scene, _: IVec2) {}

/// The top of a tower over its walls: a gable with a round window on each side, and the spire behind them.
fn spire(s: &mut Scene, [u0, v0]: [f32; 2]) {
    let (half, foot) = (3.0, 13.2);
    let (u, v) = (u0 + half, v0 + half);
    let middle = p3(u, 0.0, v);
    let at = |out: Vec3, right: Vec3, a: f32, y: f32, far: f32| middle + out * far + right * a + Vec3::Y * y;
    for (out, right) in [
        (along(), -inward()),
        (-along(), inward()),
        (inward(), along()),
        (-inward(), -along()),
    ] {
        // The gable, with a ledge of stone up both sides.
        let p = |a: f32, y: f32, far: f32| at(out, right, a, y, far);
        tri(
            s,
            BRICK,
            [
                p(-half, foot, half + 0.01),
                p(half, foot, half + 0.01),
                p(0.0, foot + 2.9, half + 0.01),
            ],
            out,
        );
        for side in [-1.0, 1.0] {
            beam(
                s,
                STONE,
                p(side * (half + 0.15), foot - 0.1, half - 0.05),
                p(0.0, foot + 2.95, half - 0.05),
                0.2,
                0.4,
            );
            // The roof of the gable runs back into the spire.
            let normal = (right * side * 2.9 + Vec3::Y * half).normalize();
            tri(
                s,
                M(Mat::PaintGrey),
                [
                    p(side * half, foot, half - 0.1),
                    p(0.0, foot + 2.9, half - 0.1),
                    p(0.0, foot + 2.9, 0.9),
                ],
                normal,
            );
        }
        let ring = |r: f32, i: usize| {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            p(r * a.cos(), foot + 0.95 + r * a.sin(), half + 0.03)
        };
        for i in 0..16 {
            tri(
                s,
                M(Mat::Glass),
                [p(0.0, foot + 0.95, half + 0.025), ring(0.62, i), ring(0.62, i + 1)],
                out,
            );
            beam(s, STONE, ring(0.68, i), ring(0.68, i + 1), 0.14, 0.1);
        }
        beam(
            s,
            WHITE,
            p(-0.62, foot + 0.95, half + 0.04),
            p(0.62, foot + 0.95, half + 0.04),
            0.05,
            0.04,
        );
        beam(
            s,
            WHITE,
            p(0.0, foot + 0.33, half + 0.04),
            p(0.0, foot + 1.57, half + 0.04),
            0.05,
            0.04,
        );
        // The spire.
        tri(
            s,
            M(Mat::PaintGrey),
            [
                p(-half + 0.1, foot + 0.1, half - 0.1),
                p(half - 0.1, foot + 0.1, half - 0.1),
                middle + Vec3::Y * 21.4,
            ],
            (out * 8.2 + Vec3::Y * half).normalize(),
        );
    }
    drum(
        s,
        M(Mat::Metal),
        [middle.x, middle.z],
        (MAIN + 21.2, 0.07),
        (MAIN + 22.4, 0.02),
        6,
        0.0,
    );
}

/// A row of skylights with a ridge, along the hall.
fn skylight(s: &mut Scene, [a, b]: [f32; 2]) {
    let (v0, v1, y, top) = (26.4, 29.0, 8.02, 9.0);
    let v = (v0 + v1) / 2.0;
    cuboid(s, WHITE, [a - 0.1, b + 0.1], [y, y + 0.2], [v0 - 0.1, v1 + 0.1]);
    let glass = M(Mat::Glass);
    quad(
        s,
        glass,
        [p3(a, y + 0.2, v0), p3(b, y + 0.2, v0), p3(b, top, v), p3(a, top, v)],
        (Vec3::Y * (v1 - v0) / 2.0 - inward() * 0.78).normalize(),
    );
    quad(
        s,
        glass,
        [p3(a, y + 0.2, v1), p3(b, y + 0.2, v1), p3(b, top, v), p3(a, top, v)],
        (Vec3::Y * (v1 - v0) / 2.0 + inward() * 0.78).normalize(),
    );
    for (u, out) in [(a, -along()), (b, along())] {
        tri(s, glass, [p3(u, y + 0.2, v0), p3(u, y + 0.2, v1), p3(u, top, v)], out);
    }
    let count = ((b - a) / 1.9).round() as usize;
    for i in 0..=count {
        let u = a + (b - a) * i as f32 / count as f32;
        for side in [v0, v1] {
            beam(s, WHITE, p3(u, y + 0.22, side), p3(u, top + 0.02, v), 0.05, 0.05);
        }
    }
    beam(s, WHITE, p3(a, top + 0.02, v), p3(b, top + 0.02, v), 0.06, 0.06);
}

pub fn draw(s: &mut Scene) {
    for corner in [[-6.3, 17.6], [117.05, 7.45], [168.0, 8.45]] {
        spire(s, corner);
    }
    for span in [[2.2, 17.2], [24.4, 32.0], [35.4, 50.2], [53.8, 57.0], [76.0, 98.0]] {
        skylight(s, if span[1] > 95.0 { [76.0, 95.6] } else { span });
    }
    // The pyramid of glass over the lounge.
    let ([u0, v0, u1, v1], y) = ([104.0, 15.8, 109.4, 21.4], 5.87);
    let top = p3((u0 + u1) / 2.0, y + 1.9, (v0 + v1) / 2.0);
    let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| p3(u, y + 0.2, v));
    cuboid(s, WHITE, [u0 - 0.1, u1 + 0.1], [y, y + 0.2], [v0 - 0.1, v1 + 0.1]);
    for (i, out) in [-inward(), along(), inward(), -along()].into_iter().enumerate() {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        tri(s, M(Mat::Glass), [a, b, top], (out * 1.7 + Vec3::Y * 2.7).normalize());
        beam(s, WHITE, a, top, 0.07, 0.07);
        for part in [0.25, 0.5, 0.75] {
            beam(s, WHITE, a.lerp(b, part), top, 0.04, 0.04);
        }
    }
    for [u, v] in LAMPS {
        outdoors::lantern(s, at(u, v));
    }
}
