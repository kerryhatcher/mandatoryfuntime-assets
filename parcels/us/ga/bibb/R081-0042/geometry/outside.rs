//! The walls, the front, the roof, and the rooms without a roof.

use super::*;

const DARK: Ink = C(0x3c444c);
const LIGHTER: Ink = C(0x4a535c);
pub const PAVEMENT: [f32; 4] = [-11.7, -2.9, 11.7, 0.0];
const TOP: f32 = -0.6;
/// The bays: their middles, and half the width of the glass.
pub const BAYS: [f32; 4] = [-8.65, -2.9, 2.9, 8.65];
pub const HALF: f32 = 2.3;
/// The head of the glass, and the bar over the doors.
const HEAD: f32 = -3.65;
pub const BAR: f32 = -5.05;
/// The double door and the single one: from and to along the front. Each fills panes of its bay.
pub const DOORS: [[f32; 2]; 2] = [[-5.2, -3.2], [0.6, 1.7]];

/// The height of the roof, which falls to the back.
fn roof(v: f32) -> f32 {
    -1.9 - 0.6 * v / PLAN[3]
}

pub fn build(m: &mut Model) {
    let [w, _, e, back] = PLAN;
    let half = THICK / 2.0;
    let mut holes: Vec<[f32; 4]> = Vec::new();
    for at in BAYS {
        holes.push([at - HALF - w, at + HALF - w, BAR, HEAD]);
        // The glass goes down to a low sill, but for the doors.
        let (a, b) = (at - HALF, at + HALF);
        let door = DOORS.iter().find(|d| d[0] >= a - 0.01 && d[1] <= b + 0.01);
        let to = door.map_or(a, |d| d[1]);
        if let Some(&[from, to]) = door {
            holes.push([from - w, to - w, FLOOR - 0.06, BAR]);
        }
        holes.push([to - w, b - w, FLOOR + 0.2, BAR]);
        firm(m, Mat::ClearGlass, [a, 0.14, b, 0.16], [BAR + 0.05, HEAD]);
        firm(m, Mat::ClearGlass, [to, 0.14, b, 0.16], [FLOOR + 0.2, BAR - 0.05]);
        firm(m, Mat::Charcoal, [a, 0.08, b, 0.22], [BAR - 0.05, BAR + 0.05]);
    }
    m.wall(
        Mat::Charcoal,
        SITE.at(w, half),
        SITE.at(e, half),
        THICK,
        FOOT,
        TOP,
        &holes,
    );
    for u in [w + half, e - half] {
        m.wall(
            Mat::RedBrick,
            SITE.at(u, THICK),
            SITE.at(u, back),
            THICK,
            FOOT,
            -1.55,
            &[],
        );
    }
    m.wall(
        Mat::RedBrick,
        SITE.at(w + THICK, back - half),
        SITE.at(e - THICK, back - half),
        THICK,
        FOOT,
        -2.2,
        &[],
    );
    // The rooms behind: their walls, and what has fallen in.
    let [_, near, _, far] = BEHIND;
    for (plan, top) in [
        ([w, near, w + 0.35, far], -3.95),
        ([e - 0.35, near, e, far], -3.9),
        ([w + 0.35, far - 0.35, e - 0.35, far], -3.9),
        ([-0.35, near, 0.0, far - 0.35], -4.0),
        ([-6.3, near, -6.05, 29.5], -4.9),
    ] {
        firm(m, Mat::RedBrick, plan, [FOOT, top]);
    }
    for (i, [u, v]) in [
        [7.6, 30.5],
        [6.2, 31.6],
        [5.1, 29.8],
        [8.8, 26.9],
        [4.3, 28.6],
        [3.1, 30.4],
        [6.9, 28.9],
        [-3.6, 24.6],
        [-4.8, 26.2],
        [-2.9, 27.9],
        [-5.1, 23.7],
        [-8.6, 30.6],
    ]
    .into_iter()
    .enumerate()
    {
        let (a, b) = (0.45 + 0.13 * (i % 4) as f32, 0.4 + 0.17 * (i % 3) as f32);
        firm(
            m,
            if i % 3 == 0 { Mat::RedBrick } else { Mat::Trim },
            [u - a, v - b, u + a, v + b],
            [FOOT, -6.35 + 0.12 * (i % 5) as f32],
        );
    }
    for [from, to] in DOORS {
        m.floor(
            SITE.plan([from - 0.15, -1.1, to + 0.15, 0.05]),
            FLOOR,
            0.5,
            Mat::Concrete,
            Mat::Concrete,
        );
    }
    // The fence in front, open before the doors.
    for [a, b] in [[w + 0.1, -5.6], [-1.2, e - 0.1]] {
        firm(m, Mat::Charcoal, [a, -1.62, b, -1.58], [-6.72, -6.68]);
        firm(m, Mat::Charcoal, [a, -1.62, b, -1.58], [-7.35, -7.31]);
        let count = ((b - a) / 0.14) as usize;
        for i in 0..=count {
            let u = a + (b - a) * i as f32 / count as f32;
            let wide = if i % 14 == 0 { 0.03 } else { 0.009 };
            show(
                m,
                Mat::Charcoal,
                [u - wide, -1.6 - wide, u + wide, -1.6 + wide],
                [-8.0, if i % 14 == 0 { -6.6 } else { -6.7 }],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    front(s);
    let [w, _, e, back] = PLAN;
    let white = C(0xd9d8d3);
    SITE.slope(
        s,
        [white, M(Mat::Trim)],
        &[
            [w + THICK, roof(THICK), THICK],
            [e - THICK, roof(THICK), THICK],
            [e - THICK, roof(back), back - THICK],
            [w + THICK, roof(back), back - THICK],
        ],
    );
    // The backs of the parapets are covered with the same sheet, and have a metal edge.
    for (a, b, top) in [(w, w + THICK, -1.55), (e - THICK, e, -1.55)] {
        SITE.cuboid(s, white, [a - 0.03, b + 0.03], [top, top + 0.07], [THICK, back]);
    }
    SITE.cuboid(
        s,
        white,
        [w + THICK, e - THICK],
        [-2.2, -2.13],
        [back - THICK - 0.03, back + 0.03],
    );
    // Solar panels in rows on low frames.
    for (v, from, count) in [
        (1.9, 0.1, 5),
        (3.7, 0.1, 5),
        (9.4, 0.1, 5),
        (11.0, 0.1, 5),
        (12.6, 0.1, 5),
        (14.1, 0.1, 4),
        (15.6, 0.1, 2),
    ] {
        for i in 0..count {
            let u = from + i as f32 * 1.98;
            let y = roof(v);
            let p = |u: f32, y: f32, v: f32| SITE.p3(u, y, v);
            quad(
                s,
                C(0x1d2740),
                [
                    p(u, y + 0.38, v),
                    p(u + 1.9, y + 0.38, v),
                    p(u + 1.9, y + 0.18, v + 1.0),
                    p(u, y + 0.18, v + 1.0),
                ],
                Vec3::Y,
            );
            quad(
                s,
                M(Mat::Steel),
                [
                    p(u, y + 0.35, v),
                    p(u + 1.9, y + 0.35, v),
                    p(u + 1.9, y + 0.15, v + 1.0),
                    p(u, y + 0.15, v + 1.0),
                ],
                -Vec3::Y,
            );
            for x in [u + 0.03, u + 1.87] {
                beam(s, Mat::Steel, p(x, y, v + 0.03), p(x, y + 0.36, v + 0.03), 0.05);
                beam(s, Mat::Steel, p(x, y, v + 0.97), p(x, y + 0.17, v + 0.97), 0.05);
            }
        }
    }
    for [u, v] in [[7.8, 7.6], [4.8, 8.4], [-1.1, 8.4], [-6.7, 8.4], [-7.3, 18.3]] {
        SITE.cuboid(
            s,
            M(Mat::PaintGrey),
            [u - 0.5, u + 0.5],
            [roof(v) - 0.05, roof(v) + 0.85],
            [v - 0.5, v + 0.5],
        );
        SITE.cuboid(
            s,
            M(Mat::Charcoal),
            [u - 0.38, u + 0.38],
            [roof(v) + 0.85, roof(v) + 0.88],
            [v - 0.38, v + 0.38],
        );
    }
}

fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let [w, _, e, _] = PLAN;
    // The cornice, and the mouldings under it.
    for (y, out) in [
        ([-0.95, -0.82], 0.12),
        ([-0.82, -0.7], 0.24),
        ([-0.7, TOP], 0.36),
        ([-1.75, -1.65], 0.06),
        ([-2.95, -2.82], 0.07),
        ([-3.3, -3.2], 0.05),
        ([-3.42, -3.3], 0.09),
    ] {
        slab(s, DARK, f, [w - out / 2.0, e + out / 2.0], y, [0.0, out]);
    }
    slab(s, DARK, f, [w - 0.2, e + 0.2], [TOP, TOP + 0.05], [-THICK - 0.03, 0.4]);
    // Piers, with caps that step out and two slots in each.
    for u in [w + 0.38, -5.77, 0.0, 5.77, e - 0.38] {
        slab(s, DARK, f, [u - 0.36, u + 0.36], [FOOT, -3.42], [0.0, 0.09]);
        for (k, half) in [0.42, 0.3, 0.18, 0.08].into_iter().enumerate() {
            let y = -3.42 - 0.13 * k as f32;
            slab(
                s,
                LIGHTER,
                f,
                [u - half, u + half],
                [y - 0.13, y],
                [0.09, 0.17 - 0.02 * k as f32],
            );
        }
        for x in [u - 0.13, u + 0.13] {
            slab(s, C(0x23282d), f, [x - 0.04, x + 0.04], [-6.6, -4.1], [0.09, 0.105]);
        }
        slab(
            s,
            M(Mat::Charcoal),
            f,
            [u - 0.05, u + 0.05],
            [-5.45, -5.1],
            [0.105, 0.22],
        );
    }
    // The frames of the glass: three panes to a bay.
    for at in BAYS {
        let door = DOORS
            .iter()
            .find(|d| d[0] >= at - HALF - 0.01 && d[1] <= at + HALF + 0.01);
        for x in [
            [at - HALF - 0.06, at - HALF + 0.06],
            [at + HALF - 0.06, at + HALF + 0.06],
        ] {
            slab(s, DARK, f, x, [FLOOR + 0.01, HEAD + 0.06], [-0.24, 0.05]);
        }
        slab(
            s,
            DARK,
            f,
            [at - HALF + 0.06, at + HALF - 0.06],
            [HEAD - 0.06, HEAD + 0.06],
            [-0.24, 0.05],
        );
        for x in [at - HALF / 3.0, at + HALF / 3.0] {
            slab(
                s,
                DARK,
                f,
                [x - 0.05, x + 0.05],
                [BAR + 0.05, HEAD - 0.06],
                [-0.22, -0.08],
            );
            if door.is_none_or(|d| x > d[1] + 0.2) {
                slab(
                    s,
                    DARK,
                    f,
                    [x - 0.05, x + 0.05],
                    [FLOOR + 0.2, BAR - 0.05],
                    [-0.22, -0.08],
                );
            }
        }
        if let Some(d) = door {
            slab(
                s,
                DARK,
                f,
                [d[1] - 0.02, d[1] + 0.08],
                [FLOOR + 0.01, BAR - 0.05],
                [-0.24, 0.03],
            );
        }
    }
    slab(s, C(0x2b3138), f, [-3.4, 3.4], [-2.55, -1.92], [0.0, 0.05]);

    s.letters(
        Mat::Trim,
        "MACON MARKET CIRCLE",
        f.p(0.0, -2.23, 0.07),
        f.right,
        f.out,
        0.055,
    );
    s.letters(Mat::Trim, "338 POPLAR", f.p(0.0, -2.7, 0.03), f.right, f.out, 0.025);
}
