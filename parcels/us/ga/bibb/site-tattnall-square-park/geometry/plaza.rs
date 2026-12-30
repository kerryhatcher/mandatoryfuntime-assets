//! The fountain and the round place about it, and the entrance at College and Oglethorpe Streets.

use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

use super::*;

pub const CENTRE: Vec2 = vec2(-1129.3, 1417.5);
/// The whole place, the hedge's edges, and the basin.
const OUTER: f32 = 15.0;
const HEDGE: [f32; 2] = [9.8, 11.4];
const BASIN: f32 = 5.0;
/// Half the angle that each of the four hedges takes up. The ways in are between them.
const HALF: f32 = 0.62;
const SEATS: f32 = 8.9;

/// The pillars of the arch.
pub const PILLARS: [Vec2; 2] = [vec2(-1026.5, 1283.4), vec2(-1022.4, 1287.1)];
const PILLAR_TOP: f32 = 3.1;
const BOLLARDS: [Vec2; 2] = [vec2(-1025.0, 1284.75), vec2(-1023.9, 1285.75)];
const BED: &[[f32; 2]] = &[
    [-1024.0, 1268.6],
    [-1018.0, 1268.4],
    [-1013.4, 1270.6],
    [-1010.4, 1275.6],
    [-1010.0, 1281.6],
    [-1012.0, 1281.0],
    [-1015.4, 1276.2],
    [-1020.0, 1272.6],
    [-1024.0, 1271.0],
];

/// The outer edge of the flowers. The shrubs behind them are `BEHIND` metres in from it.
const FLOWERS: [Vec2; 5] = [
    vec2(-1023.4, 1269.4),
    vec2(-1018.2, 1269.2),
    vec2(-1014.0, 1271.4),
    vec2(-1011.2, 1276.0),
    vec2(-1010.7, 1280.6),
];
const BEHIND: f32 = 1.5;

fn at(angle: f32, far: f32) -> Vec2 {
    CENTRE + Vec2::from_angle(angle) * far
}

/// The marble benches: the angle of each, in pairs before the hedges.
fn seats() -> impl Iterator<Item = f32> {
    (0..4).flat_map(|i| [-0.3, 0.3].map(|off| i as f32 * FRAC_PI_2 + off))
}

/// The pieces of the hedges: the two ends of each, on the middle of the hedge.
fn hedges() -> impl Iterator<Item = (f32, f32)> {
    (0..4).flat_map(|i| {
        (0..8).map(move |k| {
            (
                i as f32 * FRAC_PI_2 - HALF + k as f32 * HALF / 4.0,
                i as f32 * FRAC_PI_2 - HALF + (k + 1) as f32 * HALF / 4.0,
            )
        })
    })
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &round(CENTRE, OUTER, 48), 4);
    s.lay(tile, Mat::RedPaver, &round(CENTRE, HEDGE[1], 48), 5);
    for (a, b) in hedges() {
        let bed: Vec<[f32; 2]> = [(a, HEDGE[0]), (b, HEDGE[0]), (b, HEDGE[1]), (a, HEDGE[1])]
            .map(|(angle, far)| at(angle, far).into())
            .to_vec();
        s.lay(tile, Mat::Mulch, &bed, 6);
    }
    // A band of pale stone round the basin.
    s.lay(tile, Mat::Putty, &round(CENTRE, BASIN + 0.7, 40), 6);
    // The entrance: concrete to both streets, and brick laid in diamonds before the arch.
    s.lay(
        tile,
        Mat::Concrete,
        &[
            [-1031.0, 1267.6],
            [-1024.0, 1267.6],
            [-1024.0, 1271.0],
            [-1020.0, 1272.6],
            [-1015.4, 1276.2],
            [-1012.0, 1281.0],
            [-1008.6, 1281.6],
            [-1008.6, 1289.4],
            [-1021.0, 1289.4],
            [-1028.4, 1282.0],
        ],
        2,
    );
    s.lay(
        tile,
        Mat::RedPaver,
        &[
            [-1026.4, 1276.4],
            [-1021.6, 1274.8],
            [-1016.6, 1279.4],
            [-1016.2, 1284.6],
            [-1021.2, 1286.0],
            [-1025.6, 1282.0],
        ],
        3,
    );
    for (i, k) in (0..3).flat_map(|i| (0..2).map(move |k| (i, k))) {
        let p = vec2(
            -1023.6 + i as f32 * 2.2 + k as f32 * 0.6,
            1278.4 + k as f32 * 2.8 + i as f32 * 0.6,
        );
        s.lay(
            tile,
            Mat::Concrete,
            &[[p.x - 0.9, p.y], [p.x, p.y - 0.9], [p.x + 0.9, p.y], [p.x, p.y + 0.9]],
            4,
        );
    }
    s.lay(tile, Mat::Mulch, BED, 3);
}

pub fn draw(s: &mut Scene) {
    fountain(s);
    surrounds(s);
    entrance(s);
}

fn fountain(s: &mut Scene) {
    let c = [CENTRE.x, CENTRE.y];
    let y = map::ground(CENTRE);
    // The basin: a stone wall under a pale coping, with the water a little lower.
    lathe(
        s,
        C(0xb3a78f),
        c,
        &[(y - 0.6, BASIN - 0.12), (y + 0.46, BASIN - 0.12)],
        40,
        0.0,
    );
    lathe(
        s,
        M(Mat::Water),
        c,
        &[(y + 0.46, BASIN - 0.5), (y + 0.48, BASIN - 0.5)],
        40,
        0.0,
    );
    for i in 0..40 {
        let (a, b) = (
            at(i as f32 * TAU / 40.0, BASIN - 0.25),
            at((i + 1) as f32 * TAU / 40.0, BASIN - 0.25),
        );
        let along = (b - a).normalize();
        s.mat(Mat::Trim).block(
            Vec3::new((a.x + b.x) / 2.0, y + 0.54, (a.y + b.y) / 2.0),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(a.distance(b) + 0.03, 0.16, 0.55),
        );
    }
    // Four tiers of black iron.
    let tiers = [
        (0.48, 1.7),
        (0.95, 1.78),
        (1.0, 1.86),
        (1.06, 1.86),
        (1.0, 0.62),
        (1.2, 0.46),
        (1.75, 0.3),
        (1.95, 0.42),
        (2.1, 1.1),
        (2.24, 1.4),
        (2.3, 1.4),
        (2.24, 0.36),
        (2.5, 0.22),
        (2.95, 0.18),
        (3.1, 0.28),
        (3.24, 0.74),
        (3.34, 0.92),
        (3.39, 0.92),
        (3.33, 0.2),
        (3.6, 0.13),
        (3.9, 0.12),
        (4.0, 0.18),
        (4.1, 0.42),
        (4.17, 0.52),
        (4.21, 0.52),
        (4.17, 0.12),
        (4.6, 0.08),
        (4.75, 0.17),
        (4.95, 0.12),
        (5.2, 0.02),
    ];
    lathe(s, IRON, c, &tiers.map(|(up, r)| (y + up, r)), 20, 0.0);
    for (up, r) in [(1.07, 1.72), (2.31, 1.28), (3.4, 0.82), (4.22, 0.44)] {
        lathe(s, M(Mat::Water), c, &[(y + up - 0.02, r), (y + up, r)], 20, 0.0);
    }
    // Shells round the rims, with water running from each to the tier below.
    for (n, (up, r, below, wide)) in [
        (1.03, 1.88, 0.5, 2.5),
        (2.27, 1.42, 1.08, 1.6),
        (3.36, 0.94, 2.33, 1.15),
        (4.19, 0.54, 3.42, 0.7),
    ]
    .into_iter()
    .enumerate()
    {
        let count = 12 - n * 2;
        for i in 0..count {
            let way = Vec2::from_angle(i as f32 * TAU / count as f32);
            let (from, to) = (CENTRE + way * r, CENTRE + way * wide);
            s.mat(Mat::Metal)
                .tuft(Vec3::new(from.x, y + up, from.y), Vec3::new(0.11, 0.08, 0.11));
            // Each jet falls in three straight parts.
            let place = |t: f32| {
                let p = from.lerp(to, t);
                Vec3::new(p.x, y + up - (up - below) * t * t, p.y)
            };
            for k in 0..3 {
                let (a, b) = (place(k as f32 / 3.0), place((k + 1) as f32 / 3.0));
                let along = (b - a).normalize();
                let side = Vec3::new(-way.y, 0.0, way.x);
                s.tinted(0xd4e0e4, |batch| {
                    batch.tilted_block(
                        (a + b) / 2.0,
                        along,
                        side.cross(along),
                        Vec3::new(a.distance(b) + 0.01, 0.025, 0.05),
                    )
                });
            }
            s.tinted(0xe3ebee, |batch| {
                batch.tuft(Vec3::new(to.x, y + below + 0.02, to.y), Vec3::new(0.1, 0.05, 0.1))
            });
        }
    }
    s.tinted(0xe3ebee, |batch| {
        for i in 0..5 {
            batch.tuft(
                Vec3::new(c[0], y + 5.25 + i as f32 * 0.14, c[1]),
                Vec3::new(0.05, 0.11, 0.05),
            );
        }
    });
    // Frogs in the basin, spouting inwards.
    for i in 0..4 {
        let way = Vec2::from_angle(FRAC_PI_4 + i as f32 * FRAC_PI_2);
        let p = CENTRE + way * 3.7;
        let place = |far: f32, up: f32| Vec3::new(p.x - way.x * far, y + up, p.y - way.y * far);
        s.mat(Mat::Metal).tuft(place(0.0, 0.62), Vec3::new(0.26, 0.2, 0.26));
        s.mat(Mat::Metal).tuft(place(0.18, 0.78), Vec3::new(0.15, 0.12, 0.15));
        for k in 0..5 {
            let t = (k as f32 + 0.5) / 5.0;
            s.tinted(0xd4e0e4, |batch| {
                batch.tuft(place(0.3 + t * 1.1, 0.8 + 1.4 * t * (1.0 - t)), Vec3::splat(0.05))
            });
        }
    }
}

fn surrounds(s: &mut Scene) {
    let middle = (HEDGE[0] + HEDGE[1]) / 2.0;
    for (a, b) in hedges() {
        let (p, q) = (at(a, middle), at(b, middle));
        let along = (q - p).normalize();
        s.mat(Mat::DarkLeaf).block(
            up((p + q) / 2.0, 0.42),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(p.distance(q) + 0.12, 0.9, 1.15),
        );
    }
    for a in seats() {
        let (p, way) = (at(a, SEATS), Vec2::from_angle(a));
        let level = Vec3::new(-way.y, 0.0, way.x);
        s.mat(Mat::Trim).block(up(p, 0.46), level, Vec3::new(1.6, 0.11, 0.5));
        for end in [-0.55, 0.55] {
            s.mat(Mat::Trim)
                .block(up(p, 0.18) + level * end, level, Vec3::new(0.16, 0.46, 0.42));
        }
    }
    // The stones let into the ground at the four ways in. One is known to say JUSTICE.
    for i in 0..4 {
        let way = Vec2::from_angle(FRAC_PI_4 + i as f32 * FRAC_PI_2);
        let p = CENTRE + way * 12.6;
        let (out, right) = (Vec3::new(way.x, 0.0, way.y), Vec3::new(way.y, 0.0, -way.x));
        s.tinted(0x8f8b83, |batch| {
            batch.block(up(p, 0.045), right, Vec3::new(2.2, 0.05, 0.6))
        });
        if i == 3 {
            s.letters_along(Mat::Trim, "JUSTICE", up(p, 0.075), (right, -out), Vec3::Y, 0.045);
        }
    }
}

fn entrance(s: &mut Scene) {
    let across = (PILLARS[1] - PILLARS[0]).normalize();
    let out = Vec3::new(across.y, 0.0, -across.x);
    let base = PILLARS.map(map::ground);
    let ground = base[0].max(base[1]);
    for p in PILLARS {
        let f = Face::new(Vec3::new(p.x, ground, p.y), out);
        slab(s, C(0xa89a84), f, [-0.5, 0.5], [-0.6, 0.55], [-0.5, 0.5]);
        slab(s, STONE, f, [-0.53, 0.53], [0.55, 0.65], [-0.53, 0.53]);
        slab(s, BRICK_RED, f, [-0.4, 0.4], [0.65, PILLAR_TOP - 0.2], [-0.4, 0.4]);
        slab(
            s,
            STONE,
            f,
            [-0.52, 0.52],
            [PILLAR_TOP - 0.2, PILLAR_TOP],
            [-0.52, 0.52],
        );
        let corner = |a: f32, b: f32| f.p(a * 0.46, PILLAR_TOP, b * 0.46);
        let top = f.p(0.0, PILLAR_TOP + 0.35, 0.0);
        for (a, b) in [
            ((-1.0, 1.0), (1.0, 1.0)),
            ((1.0, 1.0), (1.0, -1.0)),
            ((1.0, -1.0), (-1.0, -1.0)),
            ((-1.0, -1.0), (-1.0, 1.0)),
        ] {
            sheet3(
                s,
                STONE,
                &[corner(a.0, a.1), corner(b.0, b.1), top],
                top + Vec3::Y * 40.0,
            );
        }
        ink(s, STONE, |batch| batch.tuft(top + Vec3::Y * 0.12, Vec3::splat(0.18)));
    }
    let plaque = |i: usize| Face::new(Vec3::new(PILLARS[i].x, ground, PILLARS[i].y), out);
    for (i, lines) in [
        (1, ["HISTORIC", "TATTNALL", "SQUARE PARK", "EST. 1853"]),
        (0, ["", "EAST", "ENTRANCE", ""]),
    ] {
        let f = plaque(i);
        slab(s, C(0x23262a), f, [-0.32, 0.32], [1.35, 2.0], [0.4, 0.44]);
        for (k, line) in lines.into_iter().enumerate() {
            s.letters(
                Mat::Trim,
                line,
                f.p(0.0, 1.92 - k as f32 * 0.14, 0.445),
                f.right,
                f.out,
                0.0088,
            );
        }
    }
    // The arch between them: two iron bows, with the name following the curve.
    let mid = (PILLARS[0] + PILLARS[1]) / 2.0;
    let f = Face::new(Vec3::new(mid.x, ground + PILLAR_TOP - 0.35, mid.y), out);
    let half = PILLARS[0].distance(PILLARS[1]) / 2.0 - 0.4;
    let rise = 0.95;
    let radius = (half * half + rise * rise) / (2.0 * rise);
    let centre = rise - radius;
    let from = (half / radius).asin();
    for r in [radius, radius + 0.55] {
        let curve = |extra: f32| circle(0.0, centre, r + extra, FRAC_PI_2 - from, FRAC_PI_2 + from, 18);
        band(s, IRON, f, &curve(0.0), &curve(0.07), [-0.04, 0.04]);
    }
    let text = "TATTNALL SQUARE PARK";
    let count = text.len();
    for face in [f, Face::new(f.at, -out)] {
        for (i, c) in text.chars().enumerate() {
            let a = FRAC_PI_2 + from * 0.92 * (1.0 - 2.0 * (i as f32 + 0.5) / count as f32);
            let r = radius + 0.31;
            let (right, above) = (
                face.right * a.sin() - Vec3::Y * a.cos(),
                face.right * a.cos() + Vec3::Y * a.sin(),
            );
            // The letters' own place is the middle of their top row.
            s.letters_along(
                Mat::Metal,
                &c.to_string(),
                face.p(r * a.cos(), centre + r * a.sin(), 0.02) + above * 0.11,
                (right, above),
                face.out,
                0.036,
            );
        }
    }
    for p in BOLLARDS {
        lathe(
            s,
            IRON,
            [p.x, p.y],
            &[
                (map::ground(p) - 0.1, 0.1),
                (map::ground(p) + 0.85, 0.08),
                (map::ground(p) + 0.9, 0.12),
                (map::ground(p) + 1.02, 0.03),
            ],
            10,
            0.0,
        );
    }
    // The flower bed: yellow at the edge, wine red within, and shrubs behind.
    for (inset, colour, size) in [
        (0.0, Mat::Yellow, 0.2),
        (0.75, Mat::Plum, 0.26),
        (BEHIND, Mat::DarkLeaf, 0.4),
    ] {
        for (a, b) in outdoors::pieces(&FLOWERS, 0.55) {
            let p = (a + b) / 2.0 + (b - a).normalize().perp() * inset;
            if contains(BED, p) {
                s.mat(colour).tuft(up(p, size * 0.6), Vec3::new(size, size * 0.8, size));
            }
        }
    }
}
