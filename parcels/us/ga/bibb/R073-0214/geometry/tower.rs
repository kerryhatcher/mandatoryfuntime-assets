//! The tower on the roof: a brick base, a belfry with columns, four clocks, and the copper dome with its lantern.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::*;

const BASE: f32 = 5.85;
pub const PLAN: [f32; 4] = [MIDDLE.x - BASE, MIDDLE.y - BASE, MIDDLE.x + BASE, MIDDLE.y + BASE];
pub const TOP: f32 = 45.8;

const COPPER: Ink = C(0x6f9f8f);
const PATINA: Ink = C(0x8fb8a8);
/// The dome: where it begins to curve, its radius and its height, had it no lantern.
const SPRING: f32 = 36.0;
const RADIUS: f32 = 5.25;
const RISE: f32 = 5.15;
/// The belfry: half its width between opposite walls, and half the length of each of its four main sides.
const BODY: [f32; 2] = [4.75, 3.3];

/// An outline with eight sides: four long ones `half` metres from the middle, and the cut corners between them.
fn eight([half, side]: [f32; 2]) -> [Vec2; 8] {
    [
        [half, -side],
        [half, side],
        [side, half],
        [-side, half],
        [-half, side],
        [-half, -side],
        [-side, -half],
        [side, -half],
    ]
    .map(|p| MIDDLE + Vec2::from(p))
}

/// A block with that outline.
fn block8(s: &mut Scene, paint: Ink, size: [f32; 2], [low, high]: [f32; 2]) {
    let ring = eight(size);
    let up = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    for i in 0..8 {
        let (a, b) = (ring[i], ring[(i + 1) % 8]);
        let out = ((a + b) / 2.0 - MIDDLE).normalize();
        quad(
            s,
            paint,
            [up(a, low), up(b, low), up(b, high), up(a, high)],
            Vec3::new(out.x, 0.0, out.y),
        );
        for (y, way) in [(low, -Vec3::Y), (high, Vec3::Y)] {
            tri(s, paint, [up(MIDDLE, y), up(a, y), up(b, y)], way);
        }
    }
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = PLAN;
    cube(s, BRICKS, [x0, x1], [20.0, 25.1], [z0, z1]);
    for (low, high, out) in [
        (25.1, 25.75, 0.05),
        (25.35, 25.42, 0.12),
        (25.75, 26.0, 0.2),
        (26.0, 26.3, 0.35),
    ] {
        cube(s, STONE, [x0 - out, x1 + out], [low, high], [z0 - out, z1 + out]);
    }
    block8(s, BRICKS, BODY, [26.3, 31.6]);
    // The beam over the columns, its brackets, the cornice, and the parapet.
    block8(s, STONE, [5.65, 3.55], [31.6, 32.4]);
    block8(s, STONE, [5.95, 3.8], [32.4, 32.62]);
    block8(s, STONE, [6.15, 3.95], [32.62, 32.9]);
    block8(s, STONE, [5.0, 3.2], [32.9, 33.9]);

    let centre = [MIDDLE.x, MIDDLE.y];
    lathe(s, COPPER, centre, &[(33.0, RADIUS), (SPRING, RADIUS)], 40, 0.0);
    let curve: Vec<(f32, f32)> = (0..=14)
        .map(|i| i as f32 / 14.0 * 1.24)
        .map(|a| (SPRING + RISE * a.sin(), RADIUS * a.cos()))
        .collect();
    lathe(s, COPPER, centre, &curve, 40, 0.0);
    // The seams of the copper run up the dome.
    for i in 0..40 {
        let a = (i as f32 + 0.5) / 40.0 * TAU;
        let way = Vec3::new(a.cos(), 0.0, a.sin());
        for pair in curve[..13].windows(2) {
            let [p, q] = [pair[0], pair[1]].map(|(y, r)| Vec3::new(MIDDLE.x, y, MIDDLE.y) + way * (r + 0.02));
            let along = (q - p).normalize();
            let side = Vec3::new(-way.z, 0.0, way.x);
            ink(s, PATINA, |b| {
                b.tilted_block(
                    (p + q) / 2.0,
                    along,
                    side.cross(along),
                    Vec3::new(p.distance(q), 0.05, 0.05),
                )
            });
        }
    }
    lantern(s);

    for turn in 0..4 {
        let a = turn as f32 * FRAC_PI_2;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let f = Face::new(Vec3::new(MIDDLE.x, 0.0, MIDDLE.y), out);
        side(s, f);
        clock(s, f);
    }
}

/// One side of the tower, whose face starts at its middle.
fn side(s: &mut Scene, f: Face) {
    let base = f.moved(0.0, 0.0, BASE);
    for u in [-3.72, 3.72] {
        ring(s, C(0x5f3228), base, [u, 24.2], 0.4, 0.62, [0.0, 0.05]);
        disc(s, STONE, base, [u, 24.2], 0.4, 0.04);
        for i in 0..6 {
            let (sin, cos) = (i as f32 * PI / 6.0).sin_cos();
            bar(
                s,
                DUSK,
                base,
                [u - 0.38 * cos, 24.2 - 0.38 * sin],
                [u + 0.38 * cos, 24.2 + 0.38 * sin],
                0.05,
                [0.04, 0.06],
            );
        }
    }
    for u in [-0.55, 0.55] {
        fronts::window(s, base, u, [23.6, 24.7], 0.78, [1, 2], true);
        fronts::window(s, base, u, [21.3, 22.35], 0.78, [1, 2], true);
    }
    // The belfry's arched opening, with slats.
    let wall = f.moved(0.0, 0.0, BODY[0]);
    let mut hole = arch(0.0, 1.14, 30.1, 1.14, 16);
    let outer = arch(0.0, 1.44, 30.1, 1.44, 16);
    band(s, STONE, wall, &hole, &outer, [0.0, 0.14]);
    prism(
        s,
        STONE,
        wall,
        &[[-0.13, 31.2], [0.13, 31.2], [0.19, 31.62], [-0.19, 31.62]],
        [0.0, 0.22],
    );
    hole.extend([[1.14, 26.35], [-1.14, 26.35]]);
    poly(s, C(0x231f1d), wall, &hole, 0.02);
    for i in 0..18 {
        let y = 26.5 + i as f32 * 0.26;
        let half = if y > 30.1 {
            (1.14f32.powi(2) - (y - 30.1f32).powi(2)).max(0.0).sqrt()
        } else {
            1.14
        };
        slab(s, C(0x6c675b), wall, [-half, half], [y, y + 0.1], [0.02, 0.09]);
    }
    // Four columns stand before it in two pairs, each pair on one base.
    for way in [-1.0f32, 1.0] {
        slab(
            s,
            STONE,
            f,
            if way > 0.0 { [1.4, 3.4] } else { [-3.4, -1.4] },
            [26.3, 26.6],
            [BODY[0], 5.75],
        );
        for u in [1.8, 3.0] {
            let at = f.p(way * u, 0.0, 5.3);
            lathe(
                s,
                STONE,
                [at.x, at.z],
                &[
                    (26.6, 0.33),
                    (26.75, 0.33),
                    (26.8, 0.27),
                    (28.4, 0.27),
                    (31.2, 0.22),
                    (31.25, 0.25),
                    (31.42, 0.33),
                ],
                14,
                0.0,
            );
            slab(
                s,
                STONE,
                f,
                [way * u - 0.34, way * u + 0.34],
                [31.42, 31.6],
                [4.95, 5.65],
            );
        }
        // The posts of the parapet, and the crossed bars between them.
        for (from, to) in [(1.66, 2.1), (2.75, 3.55)] {
            slab(
                s,
                STONE,
                f,
                if way > 0.0 { [from, to] } else { [-to, -from] },
                [32.9, 34.0],
                [4.9, 5.7],
            );
        }
        let (a, b) = (way * 2.1, way * 2.75);
        for (p, q) in [
            ([a, 33.0], [b, 33.85]),
            ([a, 33.85], [b, 33.0]),
            ([a, 33.42], [b, 33.42]),
        ] {
            bar(s, IRON, f, p, q, 0.05, [5.35, 5.4]);
        }
    }
    let brackets = 7;
    for i in 0..brackets {
        let u = (i as f32 - (brackets - 1) as f32 / 2.0) * 1.1;
        slab(s, STONE, f, [u - 0.14, u + 0.14], [31.85, 32.4], [5.65, 5.78]);
    }
}

/// A clock in its round case, which stands out from the dome.
fn clock(s: &mut Scene, f: Face) {
    let (y, r) = (34.65, 1.62);
    let middle = [0.0, y];
    ring(s, C(0x26292b), f, middle, r - 0.14, r, [4.2, 5.75]);
    ring(s, C(0xe4dfcd), f, middle, r - 0.62, r - 0.14, [5.55, 5.66]);
    disc(s, C(0x8fbab0), f, middle, r - 0.62, 5.62);
    for hour in 0..12 {
        let (sin, cos) = (hour as f32 * TAU / 12.0).sin_cos();
        let mark = |k: f32| [sin * k, y + cos * k];
        bar(
            s,
            C(0x1d1f20),
            f,
            mark(1.08),
            mark(1.4),
            if hour % 3 == 0 { 0.15 } else { 0.09 },
            [5.66, 5.68],
        );
    }
    // Seven minutes past five.
    for (turn, long, wide) in [(0.117, 1.2, 0.08), (0.426, 0.8, 0.12)] {
        let (sin, cos) = (turn as f32 * TAU).sin_cos();
        bar(
            s,
            C(0x1d1f20),
            f,
            [-sin * 0.2, y - cos * 0.2],
            [sin * long, y + cos * long],
            wide,
            [5.69, 5.72],
        );
    }
    disc(s, C(0x1d1f20), f, middle, 0.12, 5.73);
    slab(s, COPPER, f, [-0.6, 0.6], [y + r - 0.05, y + r + 0.18], [4.3, 5.7]);
}

/// The stone lantern on the dome, a ring of small columns under a copper cap.
fn lantern(s: &mut Scene) {
    let centre = [MIDDLE.x, MIDDLE.y];
    lathe(
        s,
        STONE,
        centre,
        &[
            (40.6, 1.75),
            (41.0, 1.7),
            (41.15, 1.25),
            (41.5, 1.1),
            (41.65, 1.22),
            (41.9, 1.15),
            (42.05, 1.0),
        ],
        20,
        0.0,
    );
    lathe(s, PANE, centre, &[(42.05, 0.62), (44.5, 0.62)], 8, 0.0);
    for i in 0..8 {
        let (sin, cos) = ((i as f32 + 0.5) / 8.0 * TAU).sin_cos();
        let at = [centre[0] + cos * 0.8, centre[1] + sin * 0.8];
        lathe(
            s,
            STONE,
            at,
            &[(42.05, 0.14), (42.2, 0.11), (44.35, 0.09), (44.5, 0.14)],
            8,
            0.0,
        );
    }
    lathe(
        s,
        STONE,
        centre,
        &[(44.5, 0.95), (44.8, 0.95), (44.82, 1.15), (44.95, 1.15)],
        20,
        0.0,
    );
    let cap: Vec<(f32, f32)> = (0..=6)
        .map(|i| i as f32 / 6.0 * FRAC_PI_2)
        .map(|a| (44.95 + 0.85 * a.sin(), 0.95 * a.cos()))
        .collect();
    lathe(s, COPPER, centre, &cap, 20, 0.0);
}
