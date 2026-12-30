//! The flat roof of the front, the red hipped roofs behind it with their solar panels, and the chimneys.

use super::*;

const PITCH: f32 = 46.3;
const OUT: f32 = 0.45;

/// A hipped roof over `[u0, v0, u1, v1]` with a ridge between two places.
fn hip(s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], low: f32, [a, b]: [[f32; 2]; 2], high: f32) {
    let above = p3((u0 + u1) / 2.0, 900.0, (v0 + v1) / 2.0);
    let c = |u: f32, v: f32| p3(u, low, v);
    let (a, b) = (p3(a[0], high, a[1]), p3(b[0], high, b[1]));
    let flat = (a - b).normalize_or_zero().dot(level(FRAME.u)).abs() > 0.5;
    if flat {
        sheet3(s, paint, &[c(u0, v0), c(u1, v0), b, a], above);
        sheet3(s, paint, &[c(u0, v1), c(u1, v1), b, a], above);
        sheet3(s, paint, &[c(u0, v0), c(u0, v1), a], above);
        sheet3(s, paint, &[c(u1, v0), c(u1, v1), b], above);
    } else {
        sheet3(s, paint, &[c(u0, v0), c(u0, v1), b, a], above);
        sheet3(s, paint, &[c(u1, v0), c(u1, v1), b, a], above);
        sheet3(s, paint, &[c(u0, v0), c(u1, v0), a], above);
        sheet3(s, paint, &[c(u0, v1), c(u1, v1), b], above);
    }
}

pub fn draw(s: &mut Scene) {
    let low = EAVES + 0.05;
    // The flat part. Its edge goes round the beam of the columns.
    let (a, b) = (MIDDLE - 6.62, MIDDLE + 6.62);
    cuboid(s, CREAM, [a, b], [44.1, 44.38], [2.3, 12.1]);
    let top = [
        p3(a + 0.04, 44.4, 2.34),
        p3(b - 0.04, 44.4, 2.34),
        p3(b - 0.04, 44.4, 12.1),
        p3(a + 0.04, 44.4, 12.1),
    ];
    sheet3(s, C(0xb5b3aa), &top, p3(0.0, 900.0, 7.0));
    let main = [EAST - OUT, 11.8, WEST + OUT, BACK + OUT];
    let block = [EAST - OUT, TURN - OUT, -0.9, 17.4];
    let ridge = (main[1] + main[3]) / 2.0;
    hip(s, RED, main, low, [[-5.0, ridge], [3.4, ridge]], PITCH);
    hip(s, RED, block, low, [[-4.67, 13.3], [-4.67, ridge]], PITCH);
    cuboid(s, CREAM, [main[0], main[2]], [low - 0.17, low - 0.01], [12.1, main[3]]);
    cuboid(s, CREAM, [block[0], a], [low - 0.17, low - 0.01], [block[1], 12.1]);
    // The part with cut corners.
    let hub = Vec2::new(-4.6, 19.0);
    let edge = CUT.map(|p| hub + (Vec2::from(p) - hub) * 1.16);
    for i in 1..6 {
        let (a, b) = (edge[i], edge[(i + 1) % 6]);
        sheet3(
            s,
            RED,
            &[
                p3(a.x, low - 0.01, a.y),
                p3(b.x, low - 0.01, b.y),
                p3(hub.x, 45.05, hub.y),
            ],
            p3(hub.x, 900.0, hub.y),
        );
        let (a3, b3) = (p3(a.x, low - 0.1, a.y), p3(b.x, low - 0.1, b.y));
        let away = (a3 + b3) / 2.0 - p3(hub.x, low - 0.1, hub.y);
        sheet3(
            s,
            CREAM,
            &[
                a3 - Vec3::Y * 0.08,
                b3 - Vec3::Y * 0.08,
                b3 + Vec3::Y * 0.085,
                a3 + Vec3::Y * 0.085,
            ],
            a3 + away * 500.0,
        );
    }
    let under: Vec<Vec3> = edge.iter().map(|p| p3(p.x, low - 0.18, p.y)).collect();
    sheet3(s, CREAM, &under, p3(hub.x, -900.0, hub.y));
    // The low part at the back: flat in the middle, with a hip at each side.
    let [u0, v0, u1, v1] = REAR;
    cuboid(s, CREAM, [u0 - 0.4, u1 + 0.4], [LOW - 0.12, LOW], [v0, v1 + 0.4]);
    let flat = [
        p3(-2.8, LOW + 0.05, v0),
        p3(2.6, LOW + 0.05, v0),
        p3(2.6, LOW + 0.05, v1 + 0.38),
        p3(-2.8, LOW + 0.05, v1 + 0.38),
    ];
    sheet3(s, C(0xb5b3aa), &flat, p3(0.0, 900.0, 22.0));
    hip(
        s,
        RED,
        [u0 - 0.4, v0 - 2.0, -2.7, v1 + 0.4],
        LOW + 0.01,
        [[-5.2, v0], [-5.2, 22.7]],
        41.55,
    );
    hip(
        s,
        RED,
        [2.5, v0 - 2.0, u1 + 0.4, v1 + 0.4],
        LOW + 0.01,
        [[5.4, v0], [5.4, 22.4]],
        41.8,
    );
    // The closed end of the west porch.
    let [u0, v0, u1, v1] = CLOSED;
    cuboid(s, CREAM, [u0, u1 + 0.35], [LOW - 0.12, LOW], [v0 - 0.35, v1 + 0.35]);
    let above = p3(u0, 900.0, 9.0);
    sheet3(
        s,
        RED,
        &[
            p3(u1 + 0.35, LOW + 0.01, v0 - 0.35),
            p3(u1 + 0.35, LOW + 0.01, v1 + 0.35),
            p3(u0, 41.05, v1),
            p3(u0, 41.05, v0 + 1.2),
        ],
        above,
    );
    sheet3(
        s,
        RED,
        &[
            p3(u1 + 0.35, LOW + 0.01, v0 - 0.35),
            p3(u0, LOW + 0.01, v0 - 0.35),
            p3(u0, 41.05, v0 + 1.2),
        ],
        above,
    );
    sheet3(
        s,
        RED,
        &[
            p3(u1 + 0.35, LOW + 0.01, v1 + 0.35),
            p3(u0, LOW + 0.01, v1 + 0.35),
            p3(u0, 41.05, v1),
        ],
        above,
    );
    solar(s, main, low, ridge);
    for ([u, v], [low, high]) in [
        ([-4.9, 12.5], [44.6, 47.3]),
        ([4.0, 17.0], [44.6, 47.0]),
        ([5.4, 9.6], [44.3, 45.9]),
    ] {
        chimney(s, [u, v], [low, high]);
    }
}

/// Dark panels on both slopes of the main roof, in rows.
fn solar(s: &mut Scene, main: [f32; 4], low: f32, ridge: f32) {
    let steep = (PITCH - low) / (ridge - main[1]);
    for (row, [a, b], front) in [
        ([12.4, 13.3], [0.2, 3.2], true),
        ([13.4, 14.3], [-0.4, 3.0], true),
        ([16.0, 16.9], [-2.9, 2.2], false),
        ([17.0, 17.9], [-1.8, 2.2], false),
    ] {
        let y = |v: f32| low + 0.09 + steep * if front { v - main[1] } else { main[3] - v };
        let count = ((b - a) / 1.0_f32).round() as usize;
        for i in 0..count {
            let wide = (b - a) / count as f32;
            let (u0, u1) = (a + i as f32 * wide + 0.02, a + (i + 1) as f32 * wide - 0.02);
            let corners = [
                p3(u0, y(row[0]), row[0]),
                p3(u1, y(row[0]), row[0]),
                p3(u1, y(row[1]), row[1]),
                p3(u0, y(row[1]), row[1]),
            ];
            sheet3(s, C(0x2a3038), &corners, p3(0.0, 900.0, ridge));
        }
    }
}

fn chimney(s: &mut Scene, [u, v]: [f32; 2], [low, high]: [f32; 2]) {
    cuboid(s, BRICK, [u - 0.5, u + 0.5], [low, high - 0.35], [v - 0.34, v + 0.34]);
    cuboid(
        s,
        TERRA,
        [u - 0.56, u + 0.56],
        [high - 0.35, high - 0.22],
        [v - 0.4, v + 0.4],
    );
    cuboid(
        s,
        TERRA,
        [u - 0.62, u + 0.62],
        [high - 0.22, high],
        [v - 0.46, v + 0.46],
    );
}
