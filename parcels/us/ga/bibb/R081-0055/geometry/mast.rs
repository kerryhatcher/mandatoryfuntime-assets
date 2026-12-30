//! The mast of the shortwave station: four legs that lean in as far as half way, a box for the motor that turned the
//! antenna, and a boom of two pipes with four rods across it.

use super::*;

const AT: [f32; 2] = [2.45, 25.25];
/// Half the width of the mast at a height.
const WIDTHS: [[f32; 2]; 3] = [[5.62, 2.7], [17.5, 0.8], [30.4, 0.68]];
const BOOM: f32 = 32.65;
/// The ends of the boom on the map, from the west to the east.
const ENDS: [Vec2; 2] = [Vec2::new(502.4, 341.1), Vec2::new(514.8, 351.2)];
/// The rods: how far along the boom, and half their length.
const RODS: [[f32; 2]; 4] = [[0.0, 5.9], [0.38, 5.3], [0.63, 4.8], [1.0, 4.2]];

fn half(y: f32) -> f32 {
    let i = usize::from(y > WIDTHS[1][0]);
    let ([y0, a], [y1, b]) = (WIDTHS[i], WIDTHS[i + 1]);
    a + (b - a) * (y - y0) / (y1 - y0)
}

fn leg(i: usize, y: f32) -> [f32; 2] {
    let (a, b) = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][i % 4];
    [AT[0] + a * half(y), AT[1] + b * half(y)]
}

pub fn draw(s: &mut Scene) {
    let p = |i: usize, y: f32| {
        let [u, v] = leg(i, y);
        SITE.p3(u, y, v)
    };
    let mut levels = vec![5.62, 8.4, 11.0, 13.4, 15.6, 17.5];
    levels.extend((1..=9).map(|i| 17.5 + i as f32 * 12.9 / 9.0));
    for i in 0..4 {
        for pair in levels.windows(2) {
            beam(s, Mat::Steel, p(i, pair[0]), p(i, pair[1]), 0.1);
            beam(s, Mat::Steel, p(i, pair[1]), p(i + 1, pair[1]), 0.045);
            beam(s, Mat::Steel, p(i, pair[0]), p(i + 1, pair[1]), 0.04);
            beam(s, Mat::Steel, p(i + 1, pair[0]), p(i, pair[1]), 0.04);
        }
    }
    let middle = |y: f32| SITE.p3(AT[0], y, AT[1]);
    s.mat(Mat::Charcoal)
        .block(middle(31.0), Vec3::X, Vec3::new(1.5, 1.2, 1.5));
    beam(s, Mat::Steel, middle(31.6), middle(BOOM + 0.7), 0.16);
    let [a, b] = ENDS.map(|p| Vec3::new(p.x, BOOM, p.y));
    let along = (b - a).normalize();
    let aside = along.cross(Vec3::Y).normalize();
    for way in [-0.45, 0.45] {
        beam(s, Mat::Steel, a + aside * way, b + aside * way, 0.11);
    }
    for t in [0.0, 0.13, 0.38, 0.63, 0.87, 1.0] {
        let p = a.lerp(b, t);
        beam(s, Mat::Steel, p - aside * 0.45, p + aside * 0.45, 0.07);
    }
    for [t, long] in RODS {
        let p = a.lerp(b, t) + Vec3::Y * 0.08;
        beam(s, Mat::Metal, p - aside * long, p + aside * long, 0.035);
    }
    // The feed line, down one side.
    beam(
        s,
        Mat::Charcoal,
        middle(BOOM),
        SITE.p3(AT[0] + 1.5, 17.0, AT[1] - 1.6),
        0.02,
    );
    beam(
        s,
        Mat::Charcoal,
        SITE.p3(AT[0] + 1.5, 17.0, AT[1] - 1.6),
        SITE.p3(AT[0] + 3.0, 5.2, AT[1] - 3.2),
        0.02,
    );
}
