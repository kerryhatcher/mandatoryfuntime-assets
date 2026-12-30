//! Steep slate roofs in bands of colour, with a flat top behind a small cornice, gables, dormers and chimneys.

use super::*;

const DECK: f32 = 47.5;
const RIDGE: f32 = 47.2;
/// The line of the ridge of the gabled wing, and its eaves.
const LINE: f32 = 10.25;
const WING_EAVES: [f32; 2] = [6.55, 13.95];

/// A slope of slate from the eaves `a` to `b` up to the edge `d` to `c`, in bands of three colours.
fn slate(s: &mut Scene, [a, b, c, d]: [Vec3; 4]) {
    let toward = (a + b + c + d) / 4.0 + Vec3::Y * 900.0;
    let marks = [0.0, 0.2, 0.27, 0.34, 0.41, 0.6, 0.67, 0.74, 0.81, 1.0];
    let paints = [
        C(0x59606c),
        C(0x7c5a58),
        C(0x8b9096),
        C(0x7c5a58),
        C(0x59606c),
        C(0x8b9096),
        C(0x7c5a58),
        C(0x8b9096),
        C(0x59606c),
    ];
    for (i, paint) in paints.into_iter().enumerate() {
        let (low, high) = (marks[i], marks[i + 1]);
        sheet3(
            s,
            paint,
            &[a.lerp(d, low), b.lerp(c, low), b.lerp(c, high), a.lerp(d, high)],
            toward,
        );
    }
}

pub fn draw(s: &mut Scene) {
    main_roof(s);
    wing(s);
    pavilion(s);
    dormer(s, facing(1.95), -0.9);
    dormer(s, left(-4.4), -4.55);
    low_roofs(s);
    chimney(s, [7.15, 4.6], [0.42, 0.42], [45.0, 50.1]);
    chimney(s, [-0.8, 10.0], [0.42, 0.42], [47.0, 49.5]);
    chimney(s, [5.1, 12.6], [0.7, 0.45], [44.5, 49.6]);
    chimney(s, [-0.6, 14.1], [0.4, 0.4], [39.5, 42.3]);
}

fn ring(y: f32, [u0, v0, u1, v1]: [f32; 4]) -> [Vec3; 4] {
    [p3(u0, y, v0), p3(u1, y, v0), p3(u1, y, v1), p3(u0, y, v1)]
}

fn main_roof(s: &mut Scene) {
    let (a, b) = (
        ring(EAVES + 0.01, [-4.62, 1.68, 7.8, 12.4]),
        ring(DECK, [-3.4, 2.9, 6.95, 11.3]),
    );
    for i in 0..4 {
        let j = (i + 1) % 4;
        slate(s, [a[i], a[j], b[j], b[i]]);
        // Lead over the edge where two slopes meet.
        let way = (b[i] - a[i]).normalize();
        ink(s, STONE, |batch| {
            batch.tilted_block(
                (a[i] + b[i]) / 2.0,
                way,
                way.cross(level(FRAME.u)).normalize(),
                Vec3::new(a[i].distance(b[i]), 0.1, 0.1),
            )
        });
    }
    crown(s, [-3.55, 2.75, 7.1, 11.45], DECK);
}

/// A small cornice with teeth round a flat top.
fn crown(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], y: f32) {
    cuboid(s, CREAM, [u0, u1], [y - 0.05, y + 0.12], [v0, v1]);
    cuboid(
        s,
        CREAM,
        [u0 - 0.2, u1 + 0.2],
        [y + 0.24, y + 0.38],
        [v0 - 0.2, v1 + 0.2],
    );
    cuboid(
        s,
        CREAM,
        [u0 + 0.02, u1 - 0.02],
        [y + 0.12, y + 0.24],
        [v0 + 0.02, v1 - 0.02],
    );
    cuboid(
        s,
        C(0x4b4a4c),
        [u0 - 0.1, u1 + 0.1],
        [y + 0.38, y + 0.42],
        [v0 - 0.1, v1 + 0.1],
    );
    for (f, line) in [
        (facing(v0), [u0, u1]),
        (behind(v1), [-u1, -u0]),
        (left(u0), [-v1, -v0]),
        (right(u1), [v0, v1]),
    ] {
        let count = ((line[1] - line[0]) / 0.36) as usize;
        for i in 0..count {
            let u = line[0] + (i as f32 + 0.5) * (line[1] - line[0]) / count as f32;
            slab(s, CREAM, f, [u - 0.07, u + 0.07], [y + 0.08, y + 0.24], [0.0, 0.13]);
        }
    }
}

fn wing(s: &mut Scene) {
    let (u0, u1) = (-7.3, 9.7);
    let eave = EAVES + 0.02;
    let [front, back] = WING_EAVES;
    for slope in [
        [
            p3(u0, eave, front),
            p3(u1, eave, front),
            p3(u1, RIDGE, LINE),
            p3(u0, RIDGE, LINE),
        ],
        [
            p3(u1, eave, back),
            p3(u0, eave, back),
            p3(u0, RIDGE, LINE),
            p3(u1, RIDGE, LINE),
        ],
    ] {
        slate(s, slope);
        sheet3(s, CREAM, &slope.map(|p| p - Vec3::Y * 0.12), slope[0] - Vec3::Y * 900.0);
    }
    cuboid(
        s,
        STONE,
        [u0, u1],
        [RIDGE - 0.04, RIDGE + 0.07],
        [LINE - 0.07, LINE + 0.07],
    );
    let rise = (RIDGE - eave) / (LINE - front);
    let [near, far] = [WING[1], WING[3]];
    let shoulder = eave + (near - front) * rise - 0.13;
    for (f, way) in [(left(WING[0]), -1.0), (right(WING[2]), 1.0)] {
        poly(
            s,
            BRICK,
            f,
            &[
                [way * near, EAVES - 0.1],
                [way * near, shoulder],
                [way * LINE, RIDGE - 0.13],
                [way * far, shoulder],
                [way * far, EAVES - 0.1],
            ],
            0.0,
        );
        // A board under each edge of the roof, a beam across, and a post that hangs from the peak.
        let f = f.moved(0.0, 0.0, 0.34);
        for v in [front, back] {
            bar(
                s,
                CREAM,
                f,
                [way * v, eave - 0.1],
                [way * LINE, RIDGE - 0.12],
                0.24,
                [-0.03, 0.05],
            );
        }
        slab(
            s,
            CREAM,
            f,
            [way * LINE - 1.15, way * LINE + 1.15],
            [46.12, 46.24],
            [-0.05, 0.03],
        );
        slab(
            s,
            CREAM,
            f,
            [way * LINE - 0.06, way * LINE + 0.06],
            [45.75, 47.0],
            [-0.04, 0.06],
        );
        let f = f.moved(0.0, 0.0, -0.34);
        slab(
            s,
            C(0x2b2421),
            f,
            [way * LINE - 0.28, way * LINE + 0.28],
            [44.75, 45.55],
            [0.0, 0.03],
        );
        slab(
            s,
            STONE,
            f,
            [way * LINE - 0.38, way * LINE + 0.38],
            [44.65, 44.75],
            [0.0, 0.06],
        );
    }
}

/// The corners of an octagon whose sides are `r` from the middle of the pavilion.
fn octagon(r: f32, y: f32) -> [Vec3; 8] {
    std::array::from_fn(|i| {
        let a = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_4;
        let long = r / (std::f32::consts::FRAC_PI_8).cos();
        p3(HUB[0] + long * a.cos(), y, HUB[1] + long * a.sin())
    })
}

/// Upright sides, and a flat top.
fn tier(s: &mut Scene, paint: Ink, r: f32, [low, high]: [f32; 2]) {
    let (a, b) = (octagon(r, low), octagon(r, high));
    let hub = p3(HUB[0], low, HUB[1]);
    for i in 0..8 {
        let j = (i + 1) % 8;
        sheet3(
            s,
            paint,
            &[a[i], a[j], b[j], b[i]],
            hub + ((a[i] + a[j]) / 2.0 - hub) * 300.0,
        );
    }
    sheet3(s, paint, &b, hub + Vec3::Y * 900.0);
    sheet3(s, paint, &a, hub - Vec3::Y * 900.0);
}

fn pavilion(s: &mut Scene) {
    let (a, b) = (octagon(3.13, EAVES + 0.02), octagon(1.62, 48.35));
    for i in 0..8 {
        let j = (i + 1) % 8;
        slate(s, [a[i], a[j], b[j], b[i]]);
        let way = (b[i] - a[i]).normalize();
        let side = way.cross(Vec3::Y).normalize();
        ink(s, STONE, |batch| {
            batch.tilted_block(
                (a[i] + b[i]) / 2.0,
                way,
                side.cross(way),
                Vec3::new(a[i].distance(b[i]), 0.09, 0.12),
            )
        });
    }
    tier(s, CREAM, 1.74, [48.33, 48.6]);
    tier(s, CREAM, 1.68, [48.6, 48.78]);
    tier(s, CREAM, 2.02, [48.78, 48.95]);
    let rim = octagon(1.68, 48.62);
    for i in 0..8 {
        let (a, b) = (rim[i], rim[(i + 1) % 8]);
        let middle = (a + b) / 2.0;
        let f = Face::new(middle.with_y(0.0), middle - p3(HUB[0], 48.62, HUB[1]));
        for k in -2..=2 {
            let u = k as f32 * 0.27;
            slab(s, CREAM, f, [u - 0.05, u + 0.05], [48.6, 48.78], [0.0, 0.2]);
        }
    }
    let (rim, peak) = (octagon(1.98, 48.96), p3(HUB[0], 49.25, HUB[1]));
    for i in 0..8 {
        sheet3(
            s,
            C(0x9b5550),
            &[rim[i], rim[(i + 1) % 8], peak],
            peak + Vec3::Y * 900.0,
        );
    }
}

/// A dormer with an arched window under a steep gable. The face is at its front.
fn dormer(s: &mut Scene, f: Face, u: f32) {
    let (low, top, peak) = (44.6, 46.2, 47.15);
    slab(s, CREAM, f, [u - 0.55, u + 0.55], [low, top], [-1.3, 0.0]);
    prism(
        s,
        CREAM,
        f,
        &[[u - 0.55, top], [u + 0.55, top], [u, peak - 0.1]],
        [-1.3, 0.0],
    );
    let shape = |r: f32, foot: f32| {
        let mut line = arch(u, r, 45.85, r, 6);
        line.extend([[u + r, foot], [u - r, foot]]);
        line
    };
    prism(s, STONE, f, &shape(0.4, low + 0.12), [0.0, 0.05]);
    poly(s, M(Mat::Glass), f, &shape(0.31, low + 0.22), 0.056);
    slab(s, CREAM, f, [u - 0.31, u + 0.31], [45.45, 45.51], [0.05, 0.07]);
    for way in [-1.0, 1.0] {
        let (a, b) = ([u + way * 0.85, top - 0.22], [u, peak]);
        // The slope of its roof, and the board at its front.
        let corners = [
            f.p(a[0], a[1], 0.25),
            f.p(b[0], b[1], 0.25),
            f.p(b[0], b[1], -1.6),
            f.p(a[0], a[1], -1.6),
        ];
        sheet3(s, C(0x59606c), &corners, corners[0] + Vec3::Y * 900.0);
        sheet3(
            s,
            CREAM,
            &corners.map(|p| p - Vec3::Y * 0.05),
            corners[0] - Vec3::Y * 900.0,
        );
        bar(
            s,
            CREAM,
            f,
            [a[0], a[1] - 0.06],
            [b[0], b[1] - 0.07],
            0.13,
            [0.14, 0.27],
        );
        slab(
            s,
            CREAM,
            f,
            [u + way * 0.62 - 0.05, u + way * 0.62 + 0.05],
            [45.6, 46.12],
            [0.0, 0.16],
        );
    }
    slab(
        s,
        CREAM,
        f,
        [u - 0.04, u + 0.04],
        [peak - 0.3, peak + 0.22],
        [0.16, 0.24],
    );
}

fn low_roofs(s: &mut Scene) {
    let felt = C(0x6f6b66);
    let [u0, v0, u1, v1] = LOW;
    cuboid(s, CREAM, [u0 - 0.2, u1 + 0.2], [39.35, 39.62], [v0 + 0.04, v1 - 0.02]);
    cuboid(s, felt, [u0 - 0.15, u1 + 0.15], [39.62, 39.72], [v0 + 0.05, v1]);
    let [k0, w0, k1, w1] = KITCHEN;
    cuboid(s, felt, [k0 - 0.2, k1 + 0.05], [39.12, 39.24], [w0 + 0.02, w1 + 0.25]);
    let [b0, b1, b2, b3] = porch::BACK;
    cuboid(s, felt, [b0 + 0.06, b2 + 0.15], [39.1, 39.22], [b1 + 0.02, b3 + 0.15]);
    let [t0, x0, t1, x1] = STAIR;
    cuboid(s, felt, [t0 + 0.02, t1 + 0.15], [35.7, 35.8], [x0 - 0.1, x1 + 0.2]);
}

/// Brick with two bands of stone and a head that spreads.
fn chimney(s: &mut Scene, [u, v]: [f32; 2], [w, d]: [f32; 2], [low, high]: [f32; 2]) {
    let mut part = |paint: Ink, more: f32, y: [f32; 2]| {
        cuboid(s, paint, [u - w - more, u + w + more], y, [v - d - more, v + d + more])
    };
    part(BRICK, 0.0, [low, high - 0.5]);
    part(STONE, 0.03, [high - 1.1, high - 0.97]);
    part(BRICK, 0.06, [high - 0.5, high - 0.36]);
    part(BRICK, 0.12, [high - 0.36, high - 0.1]);
    part(STONE, 0.08, [high - 0.1, high]);
    part(C(0x2b2421), -0.12, [high, high + 0.02]);
}
