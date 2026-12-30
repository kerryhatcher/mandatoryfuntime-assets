//! What there is to play on, and the sails over it.

use super::*;

/// The decks: plan and height. The first is reached by the ramp, and the last three are the small set in the south.
const DECKS: [([f32; 4], f32); 5] = [
    ([8.6, 3.4, 11.0, 5.8], 0.4),
    ([11.0, 1.9, 14.8, 5.8], 0.9),
    ([11.0, 5.8, 13.4, 7.9], 1.35),
    ([11.0, 10.2, 13.4, 12.6], 1.5),
    ([5.9, 17.6, 7.9, 19.9], 0.6),
];
/// The bridge between the third and the fourth, and the slopes: from, to, width, and both heights.
const BRIDGE: ([f32; 2], [f32; 2], f32, [f32; 2]) = ([12.2, 7.88], [12.2, 10.22], 1.3, [1.35, 1.5]);
const RAMPS: [([f32; 2], [f32; 2], f32, [f32; 2]); 2] = [
    ([9.8, 0.15], [9.8, 3.42], 1.3, [0.02, 0.4]),
    ([7.2, 23.45], [6.9, 19.88], 1.3, [0.02, 0.6]),
];
const SLIDES: [([f32; 2], [f32; 2], f32, [f32; 2]); 2] = [
    ([11.02, 11.3], [7.6, 11.3], 1.6, [1.5, 0.16]),
    ([5.92, 18.9], [4.1, 18.9], 0.62, [0.6, 0.14]),
];
const STAIRS: ([f32; 2], [f32; 2], f32) = ([12.2, 14.3], [12.2, 12.58], 0.95);
/// The sides of the decks that are closed, by the height of their deck.
const CLOSED: [(f32, &[[[f32; 2]; 2]]); 5] = [
    (
        0.4,
        &[
            [[8.6, 3.4], [9.1, 3.4]],
            [[10.5, 3.4], [11.0, 3.4]],
            [[8.6, 3.4], [8.6, 5.8]],
            [[8.6, 5.8], [11.0, 5.8]],
        ],
    ),
    (
        0.9,
        &[
            [[11.0, 1.9], [11.0, 3.4]],
            [[11.0, 1.9], [14.8, 1.9]],
            [[14.8, 1.9], [14.8, 5.8]],
            [[13.4, 5.8], [14.8, 5.8]],
        ],
    ),
    (
        1.35,
        &[
            [[11.0, 5.8], [11.0, 7.9]],
            [[13.4, 5.8], [13.4, 7.9]],
            [[11.0, 7.9], [11.5, 7.9]],
            [[12.9, 7.9], [13.4, 7.9]],
        ],
    ),
    (
        1.5,
        &[
            [[11.0, 10.2], [11.5, 10.2]],
            [[12.9, 10.2], [13.4, 10.2]],
            [[11.0, 10.2], [11.0, 10.45]],
            [[11.0, 12.15], [11.0, 12.6]],
            [[13.4, 10.2], [13.4, 12.6]],
            [[11.0, 12.6], [11.7, 12.6]],
            [[12.7, 12.6], [13.4, 12.6]],
        ],
    ),
    (
        0.6,
        &[
            [[5.9, 17.6], [5.9, 18.55]],
            [[5.9, 19.25], [5.9, 19.9]],
            [[5.9, 17.6], [7.9, 17.6]],
            [[7.9, 17.6], [7.9, 19.9]],
            [[5.9, 19.9], [6.2, 19.9]],
            [[7.6, 19.9], [7.9, 19.9]],
        ],
    ),
];
/// Panels of plastic in the rails: from and to, the height of the deck, the colour, and the disc on it.
const PANELS: [([f32; 2], [f32; 2], f32, Ink, Ink); 8] = [
    ([8.6, 3.9], [8.6, 5.0], 0.4, BROWN, CREAM),
    ([9.2, 5.8], [10.3, 5.8], 0.4, BROWN, CREAM),
    ([11.9, 1.9], [13.0, 1.9], 0.9, CREAM, C(0x2b2f33)),
    ([14.8, 4.9], [14.8, 5.7], 0.9, BROWN, C(0x2b2f33)),
    ([11.0, 6.3], [11.0, 7.4], 1.35, BROWN, LEAF),
    ([5.9, 17.6], [7.9, 17.6], 0.6, LEAF, CREAM),
    ([7.9, 18.7], [7.9, 19.8], 0.6, CREAM, C(0x2b2f33)),
    ([13.4, 10.3], [13.4, 11.2], 1.5, BROWN, LEAF),
];
/// Slides that are closed or wind down, and other things that fill a place: felt as a box so high.
const FILLED: [([f32; 4], f32); 9] = [
    // The tube to the east, the tube to the south-east, the winding slide, and the wall to climb.
    ([13.42, 6.4, 18.9, 7.5], 2.6),
    ([13.42, 11.3, 16.6, 12.5], 2.7),
    ([14.82, 2.5, 17.1, 4.6], 2.2),
    ([13.42, 5.9, 14.2, 6.4], 1.8),
    // The frame of pipes to climb on with its log, the tunnel, the drum and the table like a mushroom.
    ([4.6, 6.6, 7.3, 8.9], 2.0),
    ([5.0, 9.6, 7.4, 10.1], 0.75),
    ([8.0, 17.7, 9.4, 18.6], 1.1),
    ([13.0, 0.75, 13.5, 1.25], 1.1),
    ([1.35, 18.15, 2.05, 18.85], 0.85),
];
/// Where the sails hang: place and height.
const NODES: [([f32; 2], f32); 11] = [
    ([9.0, 0.4], 4.8),
    ([3.0, 6.7], 4.5),
    ([9.2, 6.7], 4.4),
    ([15.8, 0.3], 5.1),
    ([15.6, 6.6], 4.6),
    ([9.1, 13.2], 5.0),
    ([2.75, 14.0], 3.7),
    ([21.7, 10.4], 4.3),
    ([15.4, 13.8], 4.7),
    ([9.3, 20.5], 4.9),
    ([15.5, 20.6], 4.6),
];
const SAILS: [([usize; 3], bool); 10] = [
    ([0, 1, 2], true),
    ([0, 3, 2], false),
    ([3, 2, 4], true),
    ([1, 2, 5], false),
    ([2, 4, 5], false),
    ([5, 4, 8], true),
    ([4, 7, 8], false),
    ([1, 5, 6], true),
    ([5, 8, 9], false),
    ([8, 10, 9], true),
];
/// Both roofs like umbrellas: the middle, half the side, and the heights of rim and top.
const UMBRELLAS: [([f32; 2], f32, [f32; 2]); 2] = [([12.9, 3.85], 2.7, [3.9, 4.9]), ([6.9, 18.75], 2.1, [2.95, 3.7])];
/// The swings: along one beam in two bays.
const SWINGS: ([f32; 3], f32, f32) = ([11.4, 15.5, 19.6], 17.6, 2.5);
const SEATS: [(f32, bool); 4] = [(12.7, false), (14.2, false), (16.8, true), (18.3, true)];
/// The boat at the corner: its middle.
const BOAT: [f32; 2] = [1.4, 3.8];
const RIDER: [f32; 2] = [2.5, 21.2];
/// Benches of wood behind the pad, and the box with books on its post.
const BENCHES: [[f32; 2]; 2] = [[17.6, -1.4], [20.6, 1.0]];
const BOOKS: [f32; 2] = [22.6, 24.2];
const BINS: [([f32; 2], Mat); 2] = [([-6.6, 12.2], Mat::Green), ([-5.7, 12.4], Mat::Charcoal)];

pub fn build(m: &mut Model) {
    let edge = |m: &mut Model, a: [f32; 2], b: [f32; 2], low: f32, high: f32| {
        m.edge(at(a[0], a[1]), at(b[0], b[1]), 0.08, PAD + low, PAD + high)
    };
    for ([u0, v0, u1, v1], y) in DECKS {
        // They lap a little, so that nobody falls between two.
        m.floor(
            plan([u0 - 0.01, v0 - 0.01, u1 + 0.01, v1 + 0.01]),
            PAD + y,
            0.08,
            Mat::Charcoal,
            Mat::Charcoal,
        );
    }
    for (y, sides) in CLOSED {
        for [a, b] in sides {
            edge(m, *a, *b, -0.3, y + 1.0);
        }
    }
    for (a, b, wide, [y0, y1]) in RAMPS.into_iter().chain([BRIDGE]).chain(SLIDES) {
        let slide = y1 < y0;
        let mat = if slide { Mat::PaintGrey } else { Mat::Charcoal };
        m.ramp(at(a[0], a[1]), at(b[0], b[1]), wide, PAD + y0, PAD + y1, 0.06, mat, mat);
        let (p, q) = (Vec2::from(a), Vec2::from(b));
        let side = (q - p).normalize().perp() * (wide / 2.0 + 0.04);
        for s in [side, -side] {
            edge(m, (p + s).into(), (q + s).into(), -0.3, y0.max(y1) + 0.9);
        }
    }
    let (foot, head, wide) = STAIRS;
    outdoors::steps(
        m,
        at(foot[0], foot[1]),
        at(head[0], head[1]),
        wide,
        [PAD, PAD + 1.49],
        Mat::Putty,
    );
    for d in [-0.55, 0.55] {
        edge(m, [foot[0] + d, foot[1]], [head[0] + d, head[1]], -0.3, 2.4);
    }
    for ([u0, v0, u1, v1], high) in FILLED {
        let v = (v0 + v1) / 2.0;
        m.edge(at(u0, v), at(u1, v), v1 - v0, PAD - 0.3, PAD + high);
    }
    for ([u, v], high) in NODES {
        m.solid(
            Mat::Charcoal,
            outdoors::round(at(u, v), 0.08, 8),
            PAD - 0.3,
            PAD + high + 0.1,
        );
    }
    for ([cu, cv], half, [rim, _]) in UMBRELLAS {
        for (du, dv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let post = Vec2::new(cu + du * half * 0.62, cv + dv * half * 0.62);
            edge(m, [post.x - 0.06, post.y], [post.x + 0.06, post.y], -0.3, rim);
        }
    }
    let (frames, v, high) = SWINGS;
    for u in frames {
        for d in [-0.8, 0.8] {
            m.solid(Mat::Teal, outdoors::round(at(u, v + d), 0.06, 8), PAD - 0.3, PAD + 1.7);
        }
    }
    for (u, _) in SEATS {
        edge(m, [u - 0.32, v], [u + 0.32, v], -0.3, high);
        m.edge(at(u - 0.3, v), at(u + 0.3, v), 0.5, PAD - 0.3, PAD + 1.1);
    }
    let [u, v] = BOAT;
    m.edge(at(u - 0.95, v), at(u + 0.95, v), 3.3, PAD - 0.3, PAD + 1.0);
    let [u, v] = RIDER;
    m.edge(at(u - 0.45, v), at(u + 0.45, v), 0.5, PAD - 0.3, PAD + 0.9);
    for [u, v] in BENCHES {
        let y = map::ground(at(u, v));
        m.edge(at(u - 0.8, v), at(u + 0.8, v), 0.6, y - 0.4, y + 0.9);
    }
    let p = at(BOOKS[0], BOOKS[1]);
    let y = map::ground(p);
    m.show(
        Mat::Pine,
        Model::band(p - U * 0.06, p + U * 0.06, 0.12),
        y - 0.3,
        y + 1.05,
    );
    m.edge(p - U * 0.25, p + U * 0.25, 0.45, y - 0.3, y + 1.8);
    for ([u, v], mat) in BINS {
        let p = at(u, v);
        let y = map::ground(p);
        m.solid(mat, outdoors::round(p, 0.32, 12), y - 0.2, y + 0.95);
    }
}

/// A tube of brown plastic along a line.
fn tube(s: &mut Scene, line: &[Vec3], r: f32) {
    const SIDES: usize = 10;
    let ring = |i: usize| {
        let (a, b) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Y).normalize();
        let up = side.cross(along);
        (0..SIDES)
            .map(|k| {
                let g = k as f32 / SIDES as f32 * std::f32::consts::TAU;
                line[i] + side * g.cos() * r + up * g.sin() * r
            })
            .collect::<Vec<_>>()
    };
    for i in 1..line.len() {
        let (a, b) = (ring(i - 1), ring(i));
        let middle = (line[i - 1] + line[i]) / 2.0;
        for k in 0..SIDES {
            let n = (k + 1) % SIDES;
            let face = [a[k], a[n], b[n], b[k]];
            let out = (face[0] + face[2]) / 2.0;
            sheet3(s, BROWN, &face, out + (out - middle) * 4.0);
            sheet3(s, C(0x5e524b), &face, middle);
        }
    }
}

pub fn draw(s: &mut Scene) {
    // Rails: two bars and rods between them, on posts with caps.
    for (y, sides) in CLOSED {
        for [a, b] in sides {
            for h in [0.12, 0.95] {
                beam(s, GREEN, up(a[0], a[1], y + h), up(b[0], b[1], y + h), 0.05, 0.05);
            }
            let long = Vec2::from(*a).distance(Vec2::from(*b));
            let count = (long / 0.13).round().max(1.0) as usize;
            for i in 1..count {
                let p = Vec2::from(*a).lerp(Vec2::from(*b), i as f32 / count as f32);
                beam(s, GREEN, up(p.x, p.y, y + 0.12), up(p.x, p.y, y + 0.95), 0.02, 0.02);
            }
        }
    }
    for ([u0, v0, u1, v1], y) in DECKS {
        for [u, v] in [[u0, v0], [u1, v0], [u1, v1], [u0, v1]] {
            let p = at(u, v);
            drum(s, GREEN, p.into(), (PAD - 0.2, 0.06), (PAD + y + 1.25, 0.06), 8, 0.0);
            drum(
                s,
                GREEN,
                p.into(),
                (PAD + y + 1.25, 0.075),
                (PAD + y + 1.33, 0.03),
                8,
                0.0,
            );
        }
    }
    for (a, b, y, mat, disc) in PANELS {
        let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
        let along = (q - p).normalize();
        let wide = p.distance(q);
        let middle = lift((p + q) / 2.0, PAD + y + 0.52);
        block(s, mat, middle, way(along), Vec3::new(wide, 0.95, 0.075));
        let out = way(along.perp());
        let r = (wide * 0.36).min(0.38);
        for side in [-1.0, 1.0] {
            let c = middle + out * side * 0.043;
            let rim: Vec<Vec3> = (0..16)
                .map(|i| {
                    let g = i as f32 / 16.0 * std::f32::consts::TAU;
                    c + way(along) * g.cos() * r + Vec3::Y * g.sin() * r
                })
                .collect();
            sheet3(s, disc, &rim, c + out * side);
        }
    }
    // Side rails of the ramps and the bridge, and the high sides of the slides.
    for (a, b, wide, [y0, y1]) in RAMPS.into_iter().chain([BRIDGE]) {
        let (p, q) = (Vec2::from(a), Vec2::from(b));
        let side = (q - p).normalize().perp() * (wide / 2.0 + 0.03);
        for d in [side, -side] {
            let (p, q) = (p + d, q + d);
            for h in [0.1, 0.35, 0.62, 0.9] {
                beam(s, GREEN, up(p.x, p.y, y0 + h), up(q.x, q.y, y1 + h), 0.045, 0.045);
            }
            for i in 0..=3 {
                let f = i as f32 / 3.0;
                let r = p.lerp(q, f);
                let y = y0 + (y1 - y0) * f;
                beam(s, GREEN, up(r.x, r.y, -0.05), up(r.x, r.y, y + 0.95), 0.06, 0.06);
            }
        }
    }
    for (a, b, wide, [y0, y1]) in SLIDES {
        let (p, q) = (Vec2::from(a), Vec2::from(b));
        let side = (q - p).normalize().perp();
        let lanes = if wide > 1.0 { 3 } else { 1 };
        for i in 0..=lanes {
            let d = side * wide * (i as f32 / lanes as f32 - 0.5);
            let high = if i == 0 || i == lanes { 0.16 } else { 0.08 };
            beam(
                s,
                BROWN,
                up((p + d).x, (p + d).y, y0 + high / 2.0 - 0.06),
                up((q + d).x, (q + d).y, y1 + high / 2.0 - 0.06),
                high + 0.12,
                0.06,
            );
        }
    }
    // The hood over the top of the wide slide.
    for d in [10.5, 12.1] {
        beam(s, BROWN, up(10.98, d, 1.5), up(10.98, d, 3.42), 0.1, 0.1);
    }
    beam(s, BROWN, up(10.98, 10.45, 3.48), up(10.98, 12.15, 3.48), 0.14, 0.12);
    // An arch of cream over the stairs, with their high sides.
    for d in [-0.55, 0.55] {
        beam(s, CREAM, up(12.2 + d, 12.62, 1.4), up(12.2 + d, 12.62, 3.45), 0.1, 0.22);
        beam(
            s,
            BROWN,
            up(12.2 + d, 14.25, 0.12),
            up(12.2 + d, 12.65, 1.62),
            0.3,
            0.06,
        );
    }
    beam(s, CREAM, up(11.6, 12.62, 3.55), up(12.8, 12.62, 3.55), 0.25, 0.1);
    // Tubes: one straight to the east, one to the south-east in the front.
    let straight: Vec<Vec3> = [
        [13.4, 6.95, 1.85],
        [14.2, 6.95, 1.75],
        [15.4, 6.95, 1.25],
        [16.8, 6.95, 0.7],
        [17.8, 6.95, 0.45],
        [18.8, 6.95, 0.42],
    ]
    .map(|[u, v, y]| up(u, v, y))
    .to_vec();
    tube(s, &straight, 0.4);
    let short: Vec<Vec3> = [
        [13.4, 11.9, 2.0],
        [14.0, 11.9, 1.85],
        [15.2, 11.9, 1.05],
        [15.9, 11.9, 0.55],
        [16.5, 11.9, 0.44],
    ]
    .map(|[u, v, y]| up(u, v, y))
    .to_vec();
    tube(s, &short, 0.42);
    // The slide that winds down round a post.
    let (cu, cv) = (16.0, 3.55);
    drum(
        s,
        BROWN,
        at(cu, cv).into(),
        (PAD - 0.1, 0.09),
        (PAD + 1.9, 0.09),
        8,
        0.0,
    );
    const TURNS: usize = 14;
    let step = |i: usize, r: f32, y: f32| {
        let f = i as f32 / TURNS as f32;
        let g = std::f32::consts::PI * (1.0 + 1.5 * f);
        up(cu + g.cos() * r, cv + g.sin() * r, 0.95 - 0.8 * f + y)
    };
    for i in 0..TURNS {
        let bed = [
            step(i, 0.2, 0.0),
            step(i, 0.95, 0.0),
            step(i + 1, 0.95, 0.0),
            step(i + 1, 0.2, 0.0),
        ];
        sheet3(s, BROWN, &bed, bed[0] + Vec3::Y * 9.0);
        sheet3(s, C(0x6f625a), &bed, bed[0] - Vec3::Y * 9.0);
        let rim = [
            step(i, 0.95, -0.03),
            step(i, 1.0, 0.32),
            step(i + 1, 1.0, 0.32),
            step(i + 1, 0.95, -0.03),
        ];
        let middle = up(cu, cv, 0.8);
        sheet3(s, BROWN, &rim, middle);
        sheet3(s, BROWN, &rim, rim[1] * 2.0 - middle);
    }
    // The wall to climb, with its holds.
    let (low, high) = (
        [up(14.15, 5.95, 0.0), up(14.15, 6.38, 0.0)],
        [up(13.45, 5.95, 1.6), up(13.45, 6.38, 1.6)],
    );
    for toward in [up(18.0, 6.2, 2.0), up(12.0, 6.2, 0.0)] {
        sheet3(s, CREAM, &[low[0], low[1], high[1], high[0]], toward);
    }
    for i in 0..5 {
        let p = low[i % 2]
            .lerp(high[i % 2], 0.12 + i as f32 * 0.18)
            .lerp(low[1 - i % 2].lerp(high[1 - i % 2], 0.12 + i as f32 * 0.18), 0.25);
        block(s, C(0xb5532f), p + way(U) * 0.03, way(U), Vec3::new(0.08, 0.07, 0.1));
    }
    // Pipes to climb on, and the log beside them.
    for [u, v] in [[4.7, 6.8], [7.2, 6.8], [4.7, 8.8], [7.2, 8.8], [5.95, 7.8]] {
        beam(s, GREEN, up(u, v, 0.0), up(u, v, 1.95), 0.09, 0.09);
    }
    for (y, v) in [(0.35, 6.8), (0.9, 6.8), (1.5, 6.8), (0.6, 8.8), (1.2, 8.8), (1.8, 8.8)] {
        beam(s, GREEN, up(4.7, v, y), up(7.2, v, y), 0.05, 0.05);
    }
    for (y, u) in [(0.45, 4.7), (1.1, 4.7), (1.8, 4.7), (0.45, 7.2), (1.1, 7.2), (1.8, 7.2)] {
        beam(s, GREEN, up(u, 6.8, y), up(u, 8.8, y), 0.05, 0.05);
    }
    for i in 0..5 {
        beam(
            s,
            GREEN,
            up(4.9 + i as f32 * 0.55, 6.8, 1.85),
            up(4.9 + i as f32 * 0.55, 8.8, 1.85),
            0.04,
            0.04,
        );
    }
    tube(
        s,
        &[up(5.0, 9.85, 0.45), up(6.2, 9.85, 0.45), up(7.4, 9.85, 0.45)],
        0.22,
    );
    for u in [5.4, 7.0] {
        beam(s, GREEN, up(u, 9.85, 0.0), up(u, 9.85, 0.3), 0.08, 0.08);
    }
    tube(
        s,
        &[up(7.95, 18.15, 0.55), up(8.7, 18.15, 0.55), up(9.4, 18.15, 0.55)],
        0.42,
    );
    // The drum, the table like a mushroom, and the rider on its spring.
    drum(s, GREEN, at(13.25, 1.0).into(), (PAD, 0.05), (PAD + 0.7, 0.05), 8, 0.0);
    drum(
        s,
        GREEN,
        at(13.25, 1.0).into(),
        (PAD + 0.7, 0.2),
        (PAD + 1.05, 0.2),
        10,
        0.0,
    );
    drum(s, CREAM, at(1.7, 18.5).into(), (PAD, 0.22), (PAD + 0.3, 0.17), 10, 0.0);
    drum(
        s,
        CREAM,
        at(1.7, 18.5).into(),
        (PAD + 0.3, 0.17),
        (PAD + 0.7, 0.3),
        10,
        0.0,
    );
    drum(
        s,
        CREAM,
        at(1.7, 18.5).into(),
        (PAD + 0.7, 0.35),
        (PAD + 0.8, 0.33),
        10,
        0.0,
    );
    let [u, v] = RIDER;
    drum(s, C(0x2b2f33), at(u, v).into(), (PAD, 0.12), (PAD + 0.35, 0.1), 8, 0.0);
    block(s, C(0x2452a8), up(u, v, 0.5), way(U), Vec3::new(0.75, 0.28, 0.22));
    block(s, C(0x2452a8), up(u + 0.3, v, 0.74), way(U), Vec3::new(0.18, 0.3, 0.2));
    block(
        s,
        C(0xd9b632),
        up(u - 0.08, v, 0.66),
        way(U),
        Vec3::new(0.3, 0.05, 0.26),
    );
    // The boat: two benches with high backs that face each other over a table.
    let [bu, bv] = BOAT;
    for side in [-1.0_f32, 1.0] {
        for i in 0..8 {
            let point = |i: usize| {
                let g = std::f32::consts::PI * i as f32 / 8.0;
                [bu + g.cos() * 0.92, bv + side * (0.55 + g.sin() * 1.05)]
            };
            let (a, b) = (point(i), point(i + 1));
            beam(s, C(0x1c6b55), up(a[0], a[1], 0.42), up(b[0], b[1], 0.42), 0.8, 0.1);
        }
        block(
            s,
            C(0x1c6b55),
            up(bu, bv + side * 1.05, 0.32),
            way(U),
            Vec3::new(1.4, 0.12, 0.5),
        );
    }
    drum(s, BROWN, at(bu, bv).into(), (PAD, 0.08), (PAD + 0.62, 0.08), 8, 0.0);
    drum(
        s,
        CREAM,
        at(bu, bv).into(),
        (PAD + 0.62, 0.48),
        (PAD + 0.67, 0.48),
        14,
        0.0,
    );
    // Swings: a beam on arches of pipe, with belts in one bay and seats with backs in the other.
    let (frames, v, high) = SWINGS;
    beam(s, GREEN, up(frames[0], v, high), up(frames[2], v, high), 0.1, 0.1);
    for u in frames {
        for d in [-1.0, 1.0] {
            let points = [
                up(u, v + d * 0.8, 1.6),
                up(u, v + d * 0.76, 2.05),
                up(u, v + d * 0.5, 2.4),
                up(u, v, 2.52),
            ];
            for w in points.windows(2) {
                beam(s, GREEN, w[0], w[1], 0.11, 0.11);
            }
        }
    }
    for (u, tall) in SEATS {
        for d in [-0.26, 0.26] {
            beam(s, C(0x30343a), up(u + d, v, 0.55), up(u + d, v, high), 0.02, 0.02);
        }
        if tall {
            block(s, BROWN, up(u, v, 0.45), way(U), Vec3::new(0.46, 0.08, 0.4));
            block(s, BROWN, up(u, v + 0.2, 0.78), way(U), Vec3::new(0.46, 0.62, 0.07));
            block(
                s,
                C(0xe0b42c),
                up(u, v - 0.12, 0.72),
                way(U),
                Vec3::new(0.4, 0.07, 0.07),
            );
        } else {
            block(s, C(0x2f5fa0), up(u, v, 0.5), way(U), Vec3::new(0.52, 0.03, 0.15));
        }
    }
    umbrellas(s);
    sails(s);
    for [u, v] in BENCHES {
        let y = map::ground(at(u, v));
        let wood = C(0x8a6a4a);
        let on = |du: f32, dv: f32, h: f32| lift(at(u + du, v + dv), y + h);
        for i in 0..3 {
            block(
                s,
                wood,
                on(0.0, 0.18 - i as f32 * 0.17, 0.45),
                way(U),
                Vec3::new(1.55, 0.05, 0.14),
            );
            block(
                s,
                wood,
                on(0.0, -0.27, 0.6 + i as f32 * 0.14),
                way(U),
                Vec3::new(1.55, 0.11, 0.04),
            );
        }
        for du in [-0.65, 0.65] {
            block(s, wood, on(du, 0.0, 0.2), way(V), Vec3::new(0.45, 0.42, 0.09));
            block(s, wood, on(du, -0.24, 0.45), way(V), Vec3::new(0.09, 0.9, 0.09));
        }
    }
    // The box with books: teal, with a door of glass and a small roof.
    let p = at(BOOKS[0], BOOKS[1]);
    let y = map::ground(p);
    block(s, C(0x1f8f97), lift(p, y + 1.38), way(U), Vec3::new(0.46, 0.64, 0.4));
    block(
        s,
        C(0xdfe9ea),
        lift(p - U * 0.235, y + 1.36),
        way(U),
        Vec3::new(0.02, 0.44, 0.2),
    );
    block(s, C(0x18727a), lift(p, y + 1.72), way(U), Vec3::new(0.58, 0.05, 0.52));
}

fn umbrellas(s: &mut Scene) {
    let cloth = C(0xe6dccb);
    for ([cu, cv], half, [rim, top]) in UMBRELLAS {
        // Each side hangs in from its corners, and the cloth rises steeply to the top.
        let corner = |i: usize| {
            let g = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_2;
            Vec2::new(g.cos(), g.sin()) * half * std::f32::consts::SQRT_2
        };
        let edge = |i: usize, f: f32| {
            let p = corner(i).lerp(corner(i + 1), f);
            p * (1.0 - 0.72 * f * (1.0 - f))
        };
        let point = |p: Vec2, inner: f32| {
            let h = rim + (top - rim) * inner.powf(1.6);
            up(cu + p.x * (1.0 - inner), cv + p.y * (1.0 - inner), h)
        };
        for i in 0..4 {
            for k in 0..6 {
                let (a, b) = (edge(i, k as f32 / 6.0), edge(i, (k + 1) as f32 / 6.0));
                for (from, to) in [(0.0, 0.45), (0.45, 0.8), (0.8, 0.97)] {
                    let face = [point(a, from), point(b, from), point(b, to), point(a, to)];
                    sheet3(s, cloth, &face, face[0] + Vec3::Y * 30.0);
                    sheet3(s, C(0xb9ae9d), &face, face[0] - Vec3::Y * 30.0);
                }
            }
            let c = corner(i);
            beam(
                s,
                GREEN,
                up(cu, cv, rim - 0.12),
                up(cu + c.x, cv + c.y, rim - 0.02),
                0.08,
                0.08,
            );
            let post = c * 0.62;
            beam(
                s,
                GREEN,
                up(cu + post.x, cv + post.y, 0.0),
                up(cu + post.x, cv + post.y, rim - 0.05),
                0.1,
                0.1,
            );
        }
        drum(
            s,
            GREEN,
            at(cu, cv).into(),
            (PAD + top - 0.06, 0.14),
            (PAD + top + 0.08, 0.1),
            8,
            0.0,
        );
    }
}

fn sails(s: &mut Scene) {
    for ([a, b, c], pale) in SAILS {
        let [a, b, c] = [a, b, c].map(|i| {
            let ([u, v], y) = NODES[i];
            up(u, v, y)
        });
        let middle = (a + b + c) / 3.0 - Vec3::Y * 0.25;
        // The hem of each side curves in.
        let mut rim = Vec::new();
        for (p, q) in [(a, b), (b, c), (c, a)] {
            for i in 0..8 {
                let f = i as f32 / 8.0;
                rim.push(p.lerp(q, f).lerp(middle, 0.95 * f * (1.0 - f)));
            }
        }
        let (over, under) = if pale {
            (C(0xe9e4d8), C(0xbdb8ad))
        } else {
            (C(0x9dbdab), C(0x7d9a8a))
        };
        for i in 0..rim.len() {
            let face = [middle, rim[i], rim[(i + 1) % rim.len()]];
            sheet3(s, over, &face, middle + Vec3::Y * 30.0);
            sheet3(s, under, &face, middle - Vec3::Y * 30.0);
        }
    }
}
