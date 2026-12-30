//! The roofs of clay tiles, the gables with holes for birds, and the chimneys.

use super::*;

const TILES: [Ink; 5] = [C(0x8a4a2c), C(0x9c5a34), C(0x6e3b2a), C(0x7d5038), C(0x5a352c)];
/// The ridge of the gable from the front to the back, and its eaves.
const RIDGE: f32 = 16.35;
const EAVES: [f32; 2] = [13.1, 19.6];
const FALL: f32 = (45.6 - 42.7) / 3.25;

/// Each slope: its frame, then its corners `[u, y, v]`, first the two at the eaves and then the two at the ridge over them.
fn slopes() -> Vec<(&'static Site, [[f32; 3]; 4])> {
    let north = [[24.3, 43.0, 4.65], [24.3, 43.0, 10.25]];
    vec![
        (
            &SITE,
            [
                [1.4, 42.9, 1.7],
                [16.4, 42.9, 1.7],
                [16.4, 45.6, 5.15],
                [3.5, 45.6, 5.15],
            ],
        ),
        (
            &SITE,
            [
                [16.4, 42.7, 9.9],
                [5.18, 42.7, 9.9],
                [3.5, 45.6, 5.15],
                [16.4, 45.6, 5.15],
            ],
        ),
        (
            &SITE,
            [
                [EAVES[1], 42.7, -0.3],
                [EAVES[1], 42.7, 12.15],
                [RIDGE, 45.6, 12.15],
                [RIDGE, 45.6, -0.3],
            ],
        ),
        (
            &SITE,
            [
                [EAVES[0], 42.7, 12.15],
                [EAVES[0], 42.7, -0.3],
                [RIDGE, 45.6, -0.3],
                [RIDGE, 45.6, 12.15],
            ],
        ),
        (
            &SITE,
            [[RIDGE, 43.0, 4.65], north[0], [21.6, 44.7, 7.45], [RIDGE, 44.7, 7.45]],
        ),
        (
            &SITE,
            [north[1], [RIDGE, 43.0, 10.25], [RIDGE, 44.7, 7.45], [21.6, 44.7, 7.45]],
        ),
        (&SITE, [north[0], north[1], [21.6, 44.7, 7.45], [21.6, 44.7, 7.45]]),
        (
            &WING,
            [
                [-0.55, 43.1, -0.55],
                [12.0, 43.1, -0.55],
                [10.65, 45.6, 2.75],
                [2.75, 45.6, 2.75],
            ],
        ),
        (
            &WING,
            [
                [7.83, 43.1, 6.05],
                [-0.55, 43.1, 6.05],
                [2.75, 45.6, 2.75],
                [10.65, 45.6, 2.75],
            ],
        ),
        (
            &WING,
            [
                [-0.55, 43.1, 6.05],
                [-0.55, 43.1, -0.55],
                [2.75, 45.6, 2.75],
                [2.75, 45.6, 2.75],
            ],
        ),
        (
            &WING,
            [
                [10.4, 42.85, 7.65],
                [6.95, 42.85, 7.65],
                [6.95, 43.62, 5.35],
                [10.4, 43.62, 5.35],
            ],
        ),
    ]
}

/// The outline of the tower's roof: heights and radii.
const CONE: [(f32, f32); 5] = [(44.72, 2.32), (45.3, 1.92), (46.3, 1.26), (47.3, 0.58), (48.12, 0.03)];

/// Rows of tiles in five colours over one slope.
fn tiled(s: &mut Scene, site: &Site, corners: [[f32; 3]; 4], dice: &mut walls::Dice) {
    let [a, b, c, d] = corners.map(|[u, y, v]| site.p3(u, y, v));
    let high = Vec3::Y * 200.0;
    let rows = ((a.lerp(b, 0.5)).distance(d.lerp(c, 0.5)) / 0.3).ceil() as usize;
    for i in 0..rows {
        let (low, top) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
        let (p, q, r, t) = (a.lerp(d, low), b.lerp(c, low), b.lerp(c, top), a.lerp(d, top));
        let long = p.distance(q);
        let mut from = 0.0;
        while from < 1.0 {
            let to = (from + (0.35 + 0.9 * dice.roll()) / long.max(0.1)).min(1.0);
            let paint = TILES[(dice.roll() * 5.0) as usize % 5];
            let strip = [p.lerp(q, from), p.lerp(q, to), t.lerp(r, to), t.lerp(r, from)];
            sheet3(s, paint, &strip, strip[0] + high);
            from = to;
        }
    }
    let under = [a, b, c, d].map(|p| p - Vec3::Y * 0.06);
    sheet3(s, TIMBER, &under, under[0] - high);
    // The gutter.
    let along = (b - a).normalize();
    block(
        s,
        TIMBER,
        (a + b) / 2.0 - Vec3::Y * 0.05,
        along,
        Vec3::new(a.distance(b), 0.12, 0.1),
    );
}

pub fn draw(s: &mut Scene) {
    let mut dice = walls::Dice(231);
    for (site, corners) in slopes() {
        tiled(s, site, corners, &mut dice);
        // Round tiles along the ridge.
        let [_, _, c, d] = corners.map(|[u, y, v]| site.p3(u, y, v));
        if c.distance(d) > 0.1 {
            block(
                s,
                TILES[2],
                (c + d) / 2.0 + Vec3::Y * 0.01,
                (d - c).normalize(),
                Vec3::new(c.distance(d), 0.09, 0.2),
            );
        }
    }
    let centre = SITE.at(tower::MIDDLE.x, tower::MIDDLE.y).to_array();
    // The cone, in rows of tiles.
    let round = |y: f32| {
        CONE.windows(2)
            .find(|w| y <= w[1].0)
            .map_or(0.03, |w| w[0].1 + (w[1].1 - w[0].1) * (y - w[0].0) / (w[1].0 - w[0].0))
    };
    const ROWS: usize = 14;
    let level = |i: usize| CONE[0].0 + (CONE[4].0 - CONE[0].0) * i as f32 / ROWS as f32;
    let place = |a: f32, r: f32, y: f32| Vec3::new(centre[0] + r * a.cos(), y, centre[1] + r * a.sin());
    for i in 0..ROWS {
        let (y0, y1) = (level(i), level(i + 1));
        const SIDES: usize = 40;
        for k in 0..SIDES {
            let [a, b] = [k, k + 1].map(|k| k as f32 / SIDES as f32 * std::f32::consts::TAU);
            let strip = [
                place(a, round(y0), y0),
                place(b, round(y0), y0),
                place(b, round(y1), y1),
                place(a, round(y1), y1),
            ];
            let far = place((a + b) / 2.0, 50.0, y1 + 50.0);
            sheet3(s, TILES[(dice.roll() * 5.0) as usize % 5], &strip, far);
        }
    }
    drum(s, C(0x3a2c28), centre, (47.95, 0.17), (48.2, 0.02), 10, 0.0);
    let eave: Vec<_> = (0..32)
        .map(|i| {
            let a = i as f32 / 32.0 * std::f32::consts::TAU;
            place(a, 2.3, 44.7)
        })
        .collect();
    sheet3(s, TIMBER, &eave, eave[0] - Vec3::Y * 100.0);
    gables(s);
    chimneys(s);
}

fn gables(s: &mut Scene) {
    let foot = BEAM[1] - 0.03;
    for (f, way) in [(SITE.facing(0.3), 1.0), (SITE.behind(11.93), -1.0)] {
        let mid = RIDGE * way;
        let top = |x: f32| 45.6 - (x - mid).abs() * FALL - 0.07;
        let half = 2.86;
        prism(
            s,
            TIMBER,
            f,
            &[
                [mid - half, foot],
                [mid + half, foot],
                [mid + half, top(mid + half)],
                [mid, top(mid)],
                [mid - half, top(mid - half)],
            ],
            [-0.12, 0.0],
        );
        // The lower edges of its boards.
        for i in 0..14 {
            let y = foot + 0.1 + 0.2 * i as f32;
            let reach = ((45.6 - 0.12 - y) / FALL).min(half);
            slab(s, DARK, f, [mid - reach, mid + reach], [y, y + 0.02], [-0.02, 0.012]);
        }
        // Ten holes for birds.
        for row in 0..4 {
            for k in 0..=row {
                let (u, y) = (mid + (k as f32 - row as f32 / 2.0) * 0.34, 44.92 - 0.27 * row as f32);
                slab(
                    s,
                    C(0x120d0a),
                    f,
                    [u - 0.05, u + 0.05],
                    [y - 0.06, y + 0.06],
                    [-0.02, 0.02],
                );
            }
        }
        for side in [-1.0, 1.0] {
            let end = [mid + side * (RIDGE - EAVES[0]), 42.62];
            bar(s, TIMBER, f, end, [mid, 45.52], 0.16, [0.42, 0.5]);
        }
    }
}

fn pots(s: &mut Scene, site: &Site, at: &[[f32; 2]], y: f32) {
    let clay = C(0xb98a55);
    for &[u, v] in at {
        let p = site.at(u, v).to_array();
        lathe(
            s,
            clay,
            p,
            &[
                (y, 0.15),
                (y + 0.1, 0.15),
                (y + 0.12, 0.11),
                (y + 0.3, 0.13),
                (y + 0.34, 0.16),
                (y + 0.42, 0.16),
                (y + 0.46, 0.12),
                (y + 0.62, 0.14),
            ],
            8,
            0.0,
        );
    }
}

fn chimneys(s: &mut Scene) {
    SITE.chimney(s, RED, [10.6, 4.55], [0.42, 0.42], [44.2, 46.7]);
    pots(s, &SITE, &[[10.6, 4.55]], 46.7);
    SITE.chimney(s, RED, [16.38, 7.75], [0.8, 0.36], [44.6, 47.1]);
    pots(s, &SITE, &[[15.93, 7.75], [16.38, 7.75], [16.83, 7.75]], 47.1);
    // The big one on the terrace, which gets narrower in steps.
    for (i, more) in [0.5, 0.36, 0.22, 0.1].into_iter().enumerate() {
        WING.cuboid(
            s,
            RED,
            [5.85 - more, 6.75 + more],
            [42.6 + 0.16 * i as f32, 42.76 + 0.16 * i as f32],
            [5.4, 5.98 + more * 0.8],
        );
    }
    WING.chimney(s, RED, [6.3, 5.78], [0.45, 0.33], [43.2, 47.0]);
    pots(s, &WING, &[[6.3, 5.78]], 47.0);
    for (f, u) in [
        (WING.behind(6.42), [-7.2, -5.4]),
        (WING.right(7.2), [5.5, 6.42]),
        (WING.left(5.4), [-6.42, -5.5]),
    ] {
        walls::speckle(s, f, u, [FLOOR, 42.6], &[]);
    }
}
