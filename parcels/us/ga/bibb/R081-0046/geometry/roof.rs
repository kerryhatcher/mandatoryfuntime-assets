//! The white roof, which hangs over the walls and falls to the back, and what stands on it.

use super::*;

const WHITE: Ink = C(0xe4e2da);
const OVER: f32 = 0.6;
/// The roof's height at the boulevard and at the back.
const HIGH: [f32; 2] = [10.5, 10.12];

fn height(v: f32) -> f32 {
    HIGH[0] + (HIGH[1] - HIGH[0]) * (v + OVER) / (DEEP + 2.0 * OVER)
}

pub fn build(m: &mut Model) {
    // The head of the lift.
    firm(m, Mat::Trim, [19.7, 11.9, 21.3, 13.6], [SOFFIT + 0.2, 11.4]);
}

/// A white roof over `long` by `deep` metres that falls from the front to the back. `high` is its top at both edges,
/// and `raised` the parts of the front edge where panels stand up.
pub fn sheet(site: &Site, s: &mut Scene, [long, deep]: [f32; 2], high: [f32; 2], soffit: f32, raised: &[[f32; 2]]) {
    let height = |v: f32| high[0] + (high[1] - high[0]) * (v + OVER) / (deep + 2.0 * OVER);
    let (a, b) = (-OVER, long + OVER);
    let (p, q) = (-OVER, deep + OVER);
    // The soffit, the edge, and the sheet on top.
    site.cuboid(s, WHITE, [a, b], [soffit, soffit + 0.12], [p, q]);
    for (v, y) in [([p, p + 0.12], high[0]), ([q - 0.12, q], high[1])] {
        site.cuboid(s, WHITE, [a, b], [soffit + 0.12, y - 0.02], v);
    }
    let (lo, hi) = (soffit + 0.12, [height(p) - 0.03, height(q) - 0.03]);
    for u in [[a, a + 0.12], [b - 0.12, b]] {
        site.cuboid(s, WHITE, u, [lo, hi[1]], [p + 0.12, q - 0.12]);
        let f = site.right(u[1]);
        prism(
            s,
            WHITE,
            f,
            &[[p + 0.12, hi[1]], [q - 0.12, hi[1]], [p + 0.12, hi[0]]],
            [-0.12, 0.0],
        );
    }
    let corner = |u: f32, v: f32| site.p3(u, height(v), v);
    quad(
        s,
        WHITE,
        [corner(a, p), corner(b, p), corner(b, q), corner(a, q)],
        Vec3::Y,
    );
    for u in raised {
        site.cuboid(s, WHITE, *u, [high[0] - 0.2, high[0] + 0.45], [p + 0.02, p + 0.1]);
        let count = ((u[1] - u[0]) / 0.55) as usize;
        for i in 0..=count {
            let x = u[0] + 0.02 + (u[1] - u[0] - 0.04) * i as f32 / count as f32;
            site.cuboid(
                s,
                C(0xc9c7be),
                [x - 0.015, x + 0.015],
                [high[0] - 0.2, high[0] + 0.45],
                [p, p + 0.02],
            );
        }
    }
}

/// A round vent or a square machine on a roof, `y` being the roof's height there.
pub fn vent(site: &Site, s: &mut Scene, [u, v]: [f32; 2], y: f32) {
    drum(
        s,
        M(Mat::Metal),
        site.at(u, v).into(),
        (y - 0.05, 0.32),
        (y + 0.35, 0.32),
        12,
        0.0,
    );
}

pub fn machine(site: &Site, s: &mut Scene, [u, v]: [f32; 2], y: f32) {
    site.cuboid(
        s,
        M(Mat::PaintGrey),
        [u - 0.38, u + 0.38],
        [y - 0.05, y + 0.8],
        [v - 0.38, v + 0.38],
    );
    site.cuboid(
        s,
        M(Mat::Charcoal),
        [u - 0.28, u + 0.28],
        [y + 0.8, y + 0.82],
        [v - 0.28, v + 0.28],
    );
}

pub fn draw(s: &mut Scene) {
    // Panels stand up over the blue bays.
    sheet(
        &SITE,
        s,
        [LONG, DEEP],
        HIGH,
        SOFFIT,
        &[[-0.6, 2.6], [12.0, 15.4], [21.4, 25.2]],
    );
    for at in [[2.2, 15.6], [7.0, 15.7], [10.6, 15.7], [19.6, 15.8]] {
        vent(&SITE, s, at, height(at[1]));
    }
    for at in [
        [3.0, 10.6],
        [4.1, 9.9],
        [5.2, 10.8],
        [11.2, 12.0],
        [11.2, 10.5],
        [13.2, 10.7],
        [16.0, 9.0],
        [17.2, 9.0],
    ] {
        machine(&SITE, s, at, height(at[1]));
    }
}
