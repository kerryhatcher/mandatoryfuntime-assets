//! The brick walls: long windows under round hoods of terracotta, the glass doors, and the balcony.

use super::*;

const UPSTAIRS: [f32; 2] = [40.95, 42.6];
const LONG: [f32; 2] = [FLOOR + 0.05, 39.65];

/// A window with a flat head of terracotta on small brackets.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    round(s, f, u, half, [foot, top]);
    slab(
        s,
        DARK,
        f,
        [u - half - 0.14, u + half + 0.14],
        [foot - 0.12, foot],
        [0.0, 0.08],
    );
    slab(
        s,
        TERRA,
        f,
        [u - half - 0.14, u + half + 0.14],
        [top, top + 0.16],
        [0.0, 0.0536],
    );
    slab(
        s,
        TERRA,
        f,
        [u - half - 0.24, u + half + 0.24],
        [top + 0.26, top + 0.36],
        [0.0, 0.16],
    );
    for i in 0..4 {
        let at = u + (i as f32 - 1.5) * half * 0.62;
        slab(
            s,
            TERRA,
            f,
            [at - 0.05, at + 0.05],
            [top + 0.16, top + 0.26],
            [0.0, 0.11],
        );
    }
}

/// A window of a part that has no rooms.
fn blind(s: &mut Scene, f: Face, u: f32, half: f32, y: [f32; 2]) {
    window(s, f, u, half, y);
    sash(s, f, u, half, y);
}

/// The terracotta at both sides.
fn round(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    for way in [-1.0, 1.0] {
        let at = u + way * (half + 0.07);
        slab(s, TERRA, f, [at - 0.07, at + 0.07], [foot, top], [0.0, 0.0535]);
    }
}

/// The frame and the two panes.
fn sash(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(s, WHITE, f, [u - half, u + half], [foot, top], [0.0, 0.035]);
    let middle = (foot + top) / 2.0;
    for v in [[foot + 0.07, middle - 0.03], [middle + 0.03, top - 0.06]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.06, u + half - 0.06], v, 0.04);
    }
}

/// A window down to the floor, with coloured glass at its top and a half round hood over it.
fn long(s: &mut Scene, f: Face, u: f32) {
    let (half, [foot, top]) = (0.42, LONG);
    round(s, f, u, half, [foot, 39.1]);
    slab(s, WHITE, f, [u - half, u + half], [39.1, top], [0.0, 0.035]);
    stained(s, f, [u - half + 0.06, u + half - 0.06], [39.18, top - 0.05]);
    for way in [-1.0, 1.0] {
        let at = u + way * (half + 0.07);
        slab(s, TERRA, f, [at - 0.07, at + 0.07], [39.1, top], [0.0, 0.05]);
    }
    slab(
        s,
        TERRA,
        f,
        [u - half - 0.14, u + half + 0.14],
        [top, top + 0.14],
        [0.0, 0.05],
    );
    for i in 0..4 {
        let at = u + (i as f32 - 1.5) * 0.28;
        slab(
            s,
            DARK,
            f,
            [at - 0.05, at + 0.05],
            [top + 0.14, top + 0.25],
            [0.0, 0.12],
        );
    }
    slab(
        s,
        TERRA,
        f,
        [u - half - 0.26, u + half + 0.26],
        [top + 0.25, top + 0.37],
        [0.0, 0.17],
    );
    let line = |r: f32| arch(u, r, top + 0.37, r, 12);
    poly(s, DARK, f, &line(0.36), 0.03);
    band(s, TERRA, f, &line(0.34), &line(0.6), [0.0, 0.09]);
    ring(s, TERRA, f, [u, top + 0.52], 0.06, 0.13, [0.03, 0.06]);
}

/// Small panes of coloured glass, in a net of lead.
fn stained(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    panel(s, C(0x4a5650), f, [a, b], [low, high], 0.04);
    let count = ((b - a) / 0.14) as usize;
    let wide = (b - a) / count as f32;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * wide;
        let (half, middle) = ((high - low) / 2.0, (low + high) / 2.0);
        let paint = [C(0x8d6a3a), C(0x5b7a66), C(0x7d8f94)][i % 3];
        poly(
            s,
            paint,
            f,
            &[
                [u - wide * 0.42, middle],
                [u, middle - half * 0.85],
                [u + wide * 0.42, middle],
                [u, middle + half * 0.85],
            ],
            0.045,
        );
    }
}

/// The cornice under the eaves of the parts behind the front.
fn cornice(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: f32) {
    slab(s, CREAM, f, [a, b], [top - 0.42, top - 0.1], [0.0, 0.06]);
    let count = ((b - a) / 0.45) as usize;
    for i in 0..=count {
        let u = a + 0.07 + i as f32 * (b - a - 0.14) / count as f32;
        slab(s, CREAM, f, [u - 0.05, u + 0.05], [top - 0.22, top - 0.1], [0.06, 0.38]);
    }
}

pub fn draw(s: &mut Scene) {
    let f = facing(FRONT);
    for u in [-4.65, -2.45, 2.45, 4.65] {
        long(s, f, MIDDLE + u);
        window(s, f, MIDDLE + u, 0.38, UPSTAIRS);
    }
    for way in [-1.0, 1.0] {
        let u = MIDDLE + way * (HALF - 0.22);
        slab(s, BRICK, f, [u - 0.22, u + 0.22], [FLOOR, 42.6], [0.0, 0.08]);
        slab(s, TERRA, f, [u - 0.26, u + 0.26], [42.6, 43.1], [0.0, 0.135]);
    }
    entrance(s, f);
    // The east side: two windows of the front part, and four of the block behind, on each floor.
    let side = left(MIDDLE - HALF);
    window(s, side, -7.9, 0.45, UPSTAIRS);
    window(s, side, -7.9, 0.45, LONG);
    let east = left(EAST);
    for v in [11.9, 16.3] {
        window(s, east, -v, 0.45, UPSTAIRS);
        window(s, east, -v, 0.45, LONG);
    }
    window(s, facing(TURN), -7.0, 0.35, UPSTAIRS);
    cornice(s, east, [-BACK, -TURN], EAVES);
    cornice(s, facing(TURN), [EAST, MIDDLE - HALF], EAVES);
    cornice(s, side, [-TURN, -FRONT], EAVES);
    let west = right(WEST);
    for v in [14.2, 16.6] {
        window(s, west, v, 0.45, UPSTAIRS);
        window(s, west, v, 0.45, [37.8, 39.6]);
    }
    window(s, right(MIDDLE + HALF), 7.9, 0.45, UPSTAIRS);
    cornice(s, west, [TURN, BACK], EAVES);
    cornice(s, right(MIDDLE + HALF), [FRONT, TURN], EAVES);
    cornice(s, behind(BACK), [-WEST, 2.2], EAVES);
    for u in [0.0, 4.0] {
        window(s, behind(BACK), -u, 0.42, [41.7, 43.2]);
    }
    back(s);
    // The closed end of the west porch has a plain white door.
    let f = facing(CLOSED[1]);
    slab(
        s,
        WHITE,
        f,
        [CLOSED[0] + 0.1, CLOSED[2] - 0.1],
        [FLOOR, 39.9],
        [0.0, 0.03],
    );
    slab(s, C(0xd9d6cb), f, [6.9, 7.85], [FLOOR, 39.0], [0.03, 0.05]);
    slab(s, M(Mat::Metal), f, [7.7, 7.76], [37.85, 37.95], [0.05, 0.08]);
    for v in [8.0, 11.0] {
        blind(s, right(CLOSED[2]), v, 0.5, [37.8, 39.5]);
    }
}

/// The back: the part with cut corners upstairs, and the low part under it.
fn back(s: &mut Scene) {
    for i in 2..6 {
        let (a, b) = (at(CUT[i][0], CUT[i][1]), at(CUT[(i + 1) % 6][0], CUT[(i + 1) % 6][1]));
        let middle = (a + b) / 2.0;
        let way = (b - a).normalize();
        let mut out = Vec2::new(-way.y, way.x);
        if out.dot(middle - at(-4.6, 19.0)) < 0.0 {
            out = -out;
        }
        let f = Face::new(Vec3::new(middle.x, 0.0, middle.y), level(out));
        let half = a.distance(b) / 2.0;
        cornice(s, f, [-half, half], EAVES);
        blind(s, f, 0.0, 0.36, [42.0, 43.3]);
    }
    let [u0, v0, u1, v1] = REAR;
    let (l, r, f) = (left(u0), right(u1), behind(v1));
    for v in [19.2, 23.0] {
        window(s, l, -v, 0.48, [37.7, 39.6]);
        window(s, r, v, 0.48, [37.7, 39.6]);
    }
    for u in [-5.4, -3.0, 5.2] {
        window(s, f, -u, 0.48, [37.7, 39.6]);
    }
    for (f, line) in [(l, [-v1, -v0]), (r, [v0, v1]), (f, [-u1, -u0])] {
        slab(s, CREAM, f, line, [LOW - 0.4, LOW - 0.1], [0.0, 0.06]);
    }
}

/// Two glass doors under a leaded light, with fluted piers that hold the balcony.
fn entrance(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    for u in [[m - 1.0, m - 0.8], [m + 0.8, m + 1.0]] {
        slab(s, TERRA, f, u, [FLOOR, 39.25], [0.0, 0.0435]);
    }
    slab(s, TERRA, f, [m - 1.0, m + 1.0], [39.25, 40.3], [0.0, 0.0435]);
    slab(s, WHITE, f, [m - 0.72, m + 0.72], [39.25, 39.9], [0.0435, 0.05]);
    stained(s, f.moved(0.0, 0.0, 0.015), [m - 0.62, m + 0.62], [39.3, 39.8]);
    for way in [-1.0, 1.0] {
        let u = m + way * 1.14;
        slab(s, TERRA, f, [u - 0.15, u + 0.15], [FLOOR, 39.5], [0.0, 0.08]);
        for i in 0..3 {
            let at = u + (i as f32 - 1.0) * 0.08;
            slab(s, DARK, f, [at - 0.015, at + 0.015], [FLOOR + 0.3, 39.4], [0.08, 0.085]);
        }
        for (v, d) in [
            ([39.5, 39.75], 0.2),
            ([39.75, 40.0], 0.35),
            ([40.0, 40.2], 0.6),
            ([40.2, 40.35], 0.85),
        ] {
            slab(s, PALE, f, [u - 0.11, u + 0.11], v, [0.0, d]);
        }
    }
    // The balcony, with cut corners and a rail whose bars bend out.
    let edge = |grow: f32| {
        [
            [m - 1.55 - grow, 0.0],
            [m - 1.55 - grow, 0.75],
            [m - 1.05, 1.15 + grow],
            [m + 1.05, 1.15 + grow],
            [m + 1.55 + grow, 0.75],
            [m + 1.55 + grow, 0.0],
        ]
    };
    for (low, high, grow) in [(40.35, 40.5, -0.08), (40.5, 40.72, 0.0), (40.72, 40.8, 0.06)] {
        let line = edge(grow);
        let at = |y: f32| line.map(|[u, d]| f.p(u, y, d));
        let hub = f.p(m, (low + high) / 2.0, 0.3);
        sheet3(s, CREAM, &at(high), hub + Vec3::Y * 500.0);
        sheet3(s, CREAM, &at(low), hub - Vec3::Y * 500.0);
        for i in 1..6 {
            let (a, b) = (at(low), at(high));
            let middle = (a[i - 1] + b[i]) / 2.0;
            sheet3(
                s,
                CREAM,
                &[a[i - 1], a[i], b[i], b[i - 1]],
                middle + (middle - hub) * 500.0,
            );
        }
    }
    let line = edge(-0.06);
    for w in line.windows(2) {
        let (a, b) = (f.p(w[0][0], 0.0, w[0][1]), f.p(w[1][0], 0.0, w[1][1]));
        let long = a.distance(b);
        let along = (b - a) / long;
        let mut out = along.cross(Vec3::Y);
        if out.dot((a + b) / 2.0 - f.p(m, 0.0, 0.3)) < 0.0 {
            out = -out;
        }
        for (y, d) in [(40.88, 0.0), (41.68, 0.0)] {
            block(
                s,
                M(Mat::Charcoal),
                (a + b) / 2.0 + Vec3::Y * y + out * d,
                along,
                Vec3::new(long, 0.035, 0.035),
            );
        }
        let count = (long / 0.15).ceil() as usize;
        for i in 0..count {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            for (y0, y1, d) in [(40.88, 41.05, 0.03), (41.05, 41.3, 0.06), (41.3, 41.68, 0.015)] {
                block(
                    s,
                    M(Mat::Charcoal),
                    p + Vec3::Y * ((y0 + y1) / 2.0) + out * d,
                    along,
                    Vec3::new(0.018, y1 - y0, 0.018),
                );
            }
        }
    }
    for way in [-1.0, 1.0] {
        let u = m + way * 0.53;
        slab(s, TERRA, f, [u - 0.07, u + 0.07], [40.8, 42.9], [0.0, 0.05]);
        let p = f.p(m + way * 1.42, 38.9, 0.07);
        drum(s, M(Mat::LitGlass), [p.x, p.z], (38.7, 0.05), (38.95, 0.07), 6, 0.0);
        drum(s, M(Mat::Charcoal), [p.x, p.z], (38.95, 0.08), (39.07, 0.01), 6, 0.0);
    }
    slab(s, TERRA, f, [m - 0.6, m + 0.6], [42.85, 42.98], [0.0, 0.06]);
}
