//! The gardens: the sunken pool between raised beds and high hedges at the left of the house, the pergola with its niche,
//! the terrace and lawn behind, the scrolled walls, and the walk between cypresses. Places are `[u, v]`.

use super::*;

pub const YARD: f32 = 43.86;
/// The terrace behind, the lawn it looks over, and the lower walk.
const TERRACE: f32 = 43.9;
const LAWN: [f32; 4] = [-8.0, 18.6, 8.0, 30.5];
const LOW: f32 = 42.05;

/// The hedges: their plans, and how high they are.
pub const HEDGES: [([f32; 4], f32); 8] = [
    ([-39.8, -5.6, -15.0, -2.4], 2.2),
    ([-39.8, 9.4, -15.0, 12.5], 2.1),
    ([-17.6, -2.4, -15.0, 2.5], 2.2),
    ([-17.6, 4.6, -15.0, 9.4], 2.1),
    ([13.3, -5.9, 16.9, 2.7], 1.8),
    ([16.9, -5.9, 23.2, -2.7], 1.8),
    ([4.4, 14.9, 12.9, 16.5], 0.8),
    ([-8.0, 15.0, -4.5, 16.5], 0.8),
];
/// The pool, inside its edge of stone.
const POOL: [f32; 4] = [-34.0, 3.05, -23.3, 4.55];
/// The round beds and their radius.
const ROUNDS: [[f32; 2]; 6] = [
    [-36.9, 0.1],
    [-28.7, 0.0],
    [-20.5, -0.1],
    [-36.8, 7.4],
    [-28.6, 7.3],
    [-20.6, 7.2],
];
const R: f32 = 1.35;
const CURB: f32 = 0.4;
/// The columns of the pergola.
const COLUMNS: [[f32; 2]; 10] = [
    [-40.4, -1.9],
    [-40.4, 0.4],
    [-40.4, 2.7],
    [-40.4, 5.0],
    [-40.4, 7.4],
    [-40.4, 9.8],
    [-44.0, 0.4],
    [-44.0, 2.7],
    [-44.0, 5.0],
    [-44.0, 7.4],
];
const NICHE: [f32; 2] = [-47.0, 3.85];
/// The piers with obelisks on the terrace: places, half the width, and the height.
const PIERS: [([f32; 2], f32); 4] = [
    ([-3.95, 16.9], 0.33),
    ([3.95, 16.9], 0.33),
    ([-3.95, 19.4], 0.4),
    ([3.95, 19.4], 0.4),
];
/// The cypresses beside the walk.
const CYPRESSES: [[f32; 3]; 12] = [
    [-6.0, 33.4, 9.2],
    [5.6, 33.0, 10.4],
    [-5.8, 36.6, 8.6],
    [5.9, 36.4, 9.6],
    [-6.1, 39.8, 9.4],
    [5.7, 39.6, 8.8],
    [-5.9, 43.0, 9.0],
    [5.8, 43.0, 10.6],
    [-6.0, 46.2, 8.2],
    [5.6, 46.4, 9.2],
    [-5.7, 49.4, 8.8],
    [5.9, 49.6, 8.4],
];
/// The balustrade at the end of the lawn: its two parts.
const RAILS: [[f32; 2]; 2] = [[-7.7, -1.45], [1.45, 7.7]];

/// The four long beds as slices across them, each a plan with four corners: their ends follow the round beds.
fn beds() -> Vec<Vec<[f32; 4]>> {
    let reach = R + 0.85;
    let mut all = Vec::new();
    for (row, [v0, v1]) in [(0, [-1.55, 1.6]), (3, [5.75, 9.0])] {
        for i in 0..2 {
            let (a, b) = (ROUNDS[row + i], ROUNDS[row + i + 1]);
            let count = 9;
            let bed = (0..count)
                .map(|k| {
                    let (p, q) = (
                        v0 + (v1 - v0) * k as f32 / count as f32,
                        v0 + (v1 - v0) * (k + 1) as f32 / count as f32,
                    );
                    let middle = (p + q) / 2.0;
                    let end = |c: [f32; 2]| (reach * reach - (middle - c[1]).powi(2)).max(0.0).sqrt();
                    [a[0] + end(a), p, b[0] - end(b), q]
                })
                .collect();
            all.push(bed);
        }
    }
    all
}

/// The high walls of the garden: a line, how high they are, and whether they have panels to both sides.
pub fn walls() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (vec![[-29.3, -17.9], [-34.6, -17.7], [-39.8, -17.5]], 2.9),
        (
            vec![[-39.8, -17.5], [-41.4, -17.0], [-42.7, -16.0], [-43.7, -14.4]],
            2.9,
        ),
        (
            vec![
                [-43.7, -14.4],
                [-45.8, -9.8],
                [-48.0, -5.0],
                [-51.1, -0.4],
                [-54.2, 4.3],
                [-57.3, 8.9],
                [-60.4, 13.5],
            ],
            2.5,
        ),
        (vec![[-60.4, 13.5], [-58.6, 19.9]], 2.5),
        (
            vec![
                [-58.6, 19.9],
                [-52.8, 19.9],
                [-47.0, 19.9],
                [-41.2, 19.9],
                [-35.4, 19.9],
                [-29.6, 19.9],
                [-23.8, 19.9],
                [-18.0, 19.9],
            ],
            2.8,
        ),
        // Beside the walk of the cypresses.
        (
            vec![
                [-8.3, 31.0],
                [-8.3, 37.2],
                [-8.3, 43.4],
                [-8.3, 49.6],
                [-8.3, 55.8],
                [-8.3, 61.5],
            ],
            2.0,
        ),
        (
            vec![
                [8.3, 31.0],
                [8.3, 37.2],
                [8.3, 43.4],
                [8.3, 49.6],
                [8.3, 55.8],
                [8.3, 61.5],
            ],
            2.0,
        ),
    ]
}

/// The highest and the lowest ground beside a line.
fn ground(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    let (p, q) = (SITE.at(a[0], a[1]), SITE.at(b[0], b[1]));
    let side = (q - p).normalize_or_zero().perp() * 0.7;
    let all = [p, q, p + side, p - side, q + side, q - side, (p + q) / 2.0].map(map::ground);
    [
        all.into_iter().fold(f32::MAX, f32::min),
        all.into_iter().fold(f32::MIN, f32::max),
    ]
}

pub fn build(m: &mut Model) {
    let (stone, stucco) = (Mat::Stone, Mat::Putty);
    // The terrace with its round step, and five steps up to the sun parlor.
    m.floor(area([-3.9, 16.02, 3.9, 18.7]), TERRACE, 0.5, Mat::Paver, stone);
    let half: Vec<_> = (0..=12)
        .map(|i| {
            let t = PI * i as f32 / 12.0;
            [1.6 * t.cos(), 18.7 + 1.6 * t.sin()]
        })
        .collect();
    m.floor(wound(SITE.outline(&half)), TERRACE - 0.004, 0.3, Mat::Paver, stone);
    m.floor(area([-1.2, 16.0, 1.2, 16.4]), PARLOR - 0.05, 0.7, stone, stone);
    let count = 4;
    let rise = (PARLOR - 0.03 - TERRACE) / (count + 1) as f32;
    m.ramp(
        SITE.at(0.0, 17.5),
        SITE.at(0.0, 16.4),
        2.4,
        TERRACE,
        PARLOR - 0.03,
        0.02,
        stone,
        stone,
    );
    for i in 0..count {
        let v = 16.4 + 0.275 * i as f32;
        m.show(
            stone,
            area([-1.2, v, 1.2, v + 0.275]),
            YARD - 0.1,
            PARLOR - 0.03 - rise * (i + 1) as f32 + 0.06,
        );
    }
    // The lawn is held up at its far end.
    m.floor(area(LAWN), YARD, 2.2, Mat::Lawn, stucco);
    m.floor(area([-1.38, 29.0, 1.38, 30.7]), YARD + 0.012, 2.2, Mat::Paver, stucco);
    // The steps down: straight between the piers, and then in half circles.
    outdoors::steps(
        m,
        SITE.at(0.0, 33.4),
        SITE.at(0.0, 30.7),
        2.7,
        [LOW, YARD + 0.012],
        stone,
    );
}

/// A hedge that grows a little unevenly.
fn hedge(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], tall: f32, dice: &mut Dice) {
    let low = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
        .map(|[u, v]| map::ground(SITE.at(u, v)))
        .into_iter()
        .fold(f32::MAX, f32::min);
    let ink = M(Mat::DarkLeaf);
    SITE.cuboid(
        s,
        ink,
        [u0 + 0.22, u1 - 0.22],
        [low - 0.1, YARD.max(low) + tall - 0.2],
        [v0 + 0.22, v1 - 0.22],
    );
    let step = 0.55;
    let (across, along) = (((u1 - u0) / step).round() as usize, ((v1 - v0) / step).round() as usize);
    let mut tuft = |s: &mut Scene, u: f32, y: f32, v: f32| {
        let size = 0.3 + 0.08 * dice.roll();
        let mat = if dice.roll() < 0.35 {
            Mat::FreshLeaf
        } else {
            Mat::DarkLeaf
        };
        let p = SITE.p3(u, y + 0.08 * dice.roll(), v);
        s.mat(mat).tuft(p, Vec3::splat(size));
    };
    let high = low + tall - 0.28;
    for i in 0..=across {
        for j in 0..=along {
            let (u, v) = (
                u0 + 0.28 + (u1 - u0 - 0.56) * i as f32 / across as f32,
                v0 + 0.28 + (v1 - v0 - 0.56) * j as f32 / along as f32,
            );
            tuft(s, u, high, v);
            if i == 0 || i == across || j == 0 || j == along {
                let mut y = low + 0.22;
                while y < high - 0.2 {
                    tuft(s, u, y, v);
                    y += 0.5;
                }
            }
        }
    }
}

/// A wall of stucco with a coping, piers at its ends, and a pale panel with hollow corners on both sides.
fn panelled(s: &mut Scene, a: [f32; 2], b: [f32; 2], tall: f32, bend: bool) {
    let [low, high] = ground(a, b);
    let top = high + tall;
    for (p, q) in [(a, b), (b, a)] {
        let (f, half) = SITE.between(p, q);
        slab(
            s,
            if bend { C(0xb97a62) } else { RUST_WALL },
            f,
            [-half - 0.004, half + 0.004],
            [low - 0.5, top - 0.16],
            [-0.02, 0.13],
        );
        if p == a {
            slab(
                s,
                CREAM,
                f,
                [-half - 0.02, half + 0.02],
                [top - 0.16, top],
                [-0.22, 0.22],
            );
        }
        if half > 1.6 {
            let (w, y0, y1, r) = (half - 0.55, high + 0.35, top - 0.42, 0.22);
            let mut shape = Vec::new();
            for (cu, cy, from) in [(w, y0, PI), (w, y1, 1.5 * PI), (-w, y1, TAU), (-w, y0, 0.5 * PI)] {
                shape.extend((0..=4).map(|i| {
                    let t = from - PI / 2.0 * i as f32 / 4.0;
                    [cu + r * t.cos(), cy + r * t.sin()]
                }));
            }
            poly(s, C(0xd3b8a4), f, &shape, 0.18);
        }
    }
    for p in [a, b] {
        let half = if bend { 0.0 } else { 0.24 };
        if half > 0.0 {
            SITE.cuboid(
                s,
                C(0xb97a62),
                [p[0] - half, p[0] + half],
                [low - 0.5, top - 0.14],
                [p[1] - half, p[1] + half],
            );
            SITE.cuboid(
                s,
                CREAM,
                [p[0] - half - 0.05, p[0] + half + 0.05],
                [top - 0.14, top + 0.03],
                [p[1] - half - 0.05, p[1] + half + 0.05],
            );
        }
    }
}

const RUST_WALL: Ink = C(0xc0765a);

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(97);
    for (r, tall) in HEDGES {
        hedge(s, r, tall, &mut dice);
    }
    for (line, tall) in walls() {
        let bend = line.len() == 4 && tall > 2.8;
        for w in line.windows(2) {
            panelled(s, w[0], w[1], tall, bend);
        }
    }
    parterre(s, &mut dice);
    pergola(s, &mut dice);
    terrace(s);
    side_walls(s);
    end(s);
    for [u, v, tall] in CYPRESSES {
        let p = SITE.at(u, v);
        let y = map::ground(p);
        drum(s, M(Mat::Bark), p.to_array(), (y - 0.1, 0.16), (y + 1.0, 0.12), 8, 0.0);
        for (up, wide, high) in [
            (0.3, 1.25, 0.24),
            (0.5, 1.05, 0.26),
            (0.72, 0.72, 0.24),
            (0.88, 0.38, 0.14),
        ] {
            s.mat(Mat::DarkLeaf)
                .tuft(Vec3::new(p.x, y + tall * up, p.y), Vec3::new(wide, tall * high, wide));
        }
    }
}

fn parterre(s: &mut Scene, dice: &mut Dice) {
    let (stone, side) = (C(0xb3a893), C(0x9a8f7c));
    // The pool with a broad edge.
    let [u0, v0, u1, v1] = POOL;
    let y = map::ground(SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
    for r in [
        [u0 - 0.3, v0 - 0.3, u1 + 0.3, v0],
        [u0 - 0.3, v1, u1 + 0.3, v1 + 0.3],
        [u0 - 0.3, v0, u0, v1],
        [u1, v0, u1 + 0.3, v1],
    ] {
        SITE.cuboid(s, stone, [r[0], r[2]], [y - 0.3, y + 0.24], [r[1], r[3]]);
    }
    SITE.level(
        s,
        C(0x27302a),
        &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
        y + 0.12,
        true,
    );
    // Curbs round the beds, with grass and small wild plants in them.
    let soil = C(0x6f6b45);
    let mut plants = |s: &mut Scene, u: f32, v: f32, y: f32| {
        let size = 0.07 + 0.1 * dice.roll();
        s.mat(if dice.roll() < 0.4 {
            Mat::DarkLeaf
        } else {
            Mat::FreshLeaf
        })
        .tuft(SITE.p3(u, y + size * 0.4, v), Vec3::new(size, size * 0.8, size));
    };
    for [u, v] in ROUNDS {
        let p = SITE.at(u, v);
        let y = map::ground(p);
        lathe(
            s,
            side,
            p.to_array(),
            &[(y - 0.3, R - 0.06), (y + CURB - 0.1, R - 0.06)],
            28,
            0.0,
        );
        lathe(
            s,
            stone,
            p.to_array(),
            &[
                (y + CURB - 0.1, R),
                (y + CURB, R),
                (y + CURB, R - 0.3),
                (y + CURB - 0.1, R - 0.3),
            ],
            28,
            0.0,
        );
        drum(
            s,
            soil,
            p.to_array(),
            (y + CURB - 0.1, R - 0.29),
            (y + CURB - 0.05, R - 0.29),
            28,
            0.0,
        );
        for i in 0..18 {
            let (t, r) = (i as f32 * 2.4, 0.95 * (i as f32 / 18.0).sqrt());
            plants(s, u + r * t.cos(), v + r * t.sin(), y + CURB - 0.05);
        }
    }
    for bed in beds() {
        let y = map::ground(SITE.at((bed[4][0] + bed[4][2]) / 2.0, (bed[4][1] + bed[4][3]) / 2.0));
        let (first, last) = (bed[0], bed[bed.len() - 1]);
        for r in &bed {
            SITE.cuboid(
                s,
                soil,
                [r[0] + 0.1, r[2] - 0.1],
                [y - 0.3, y + CURB - 0.05],
                [r[1].max(first[1] + 0.1), r[3].min(last[3] - 0.1)],
            );
        }
        for v in [[first[1], first[1] + 0.26], [last[3] - 0.26, last[3]]] {
            let r = if v[0] == first[1] { first } else { last };
            SITE.cuboid(s, stone, [r[0], r[2]], [y - 0.3, y + CURB], v);
        }
        // The curved ends as short straight stones.
        for w in bed.windows(2) {
            for (i, way) in [(0, 1.0), (2, -1.0)] {
                let (a, b) = (
                    [w[0][i] + 0.13 * way, (w[0][1] + w[0][3]) / 2.0],
                    [w[1][i] + 0.13 * way, (w[1][1] + w[1][3]) / 2.0],
                );
                let (p, q) = (
                    SITE.p3(a[0], y + CURB / 2.0 - 0.151, a[1]),
                    SITE.p3(b[0], y + CURB / 2.0 - 0.151, b[1]),
                );
                let along = (q - p).normalize();
                block(
                    s,
                    stone,
                    (p + q) / 2.0,
                    along,
                    Vec3::new(p.distance(q) + 0.05, CURB + 0.296, 0.26),
                );
            }
        }
        for i in 0..26 {
            let r = bed[1 + i % (bed.len() - 2)];
            let t = 0.1 + 0.8 * ((i * 7) % 26) as f32 / 26.0;
            plants(s, r[0] + (r[2] - r[0]) * t, (r[1] + r[3]) / 2.0, y + CURB - 0.05);
        }
    }
}

fn pergola(s: &mut Scene, dice: &mut Dice) {
    let pale = C(0xc6bda8);
    let y = map::ground(SITE.at(-42.0, 3.8));
    let top = y + 2.65;
    for [u, v] in COLUMNS {
        lathe(
            s,
            pale,
            SITE.at(u, v).to_array(),
            &[
                (y - 0.3, 0.22),
                (y + 0.1, 0.22),
                (y + 0.12, 0.17),
                (top - 0.14, 0.145),
                (top - 0.12, 0.19),
                (top, 0.19),
            ],
            14,
            0.0,
        );
    }
    let wood = C(0x8d877a);
    SITE.cuboid(s, wood, [-40.49, -40.31], [top, top + 0.16], [-2.2, 10.1]);
    SITE.cuboid(s, wood, [-44.09, -43.91], [top, top + 0.16], [0.1, 7.7]);
    for i in 0..9 {
        let v = 0.3 + 0.88 * i as f32;
        SITE.cuboid(s, wood, [-44.5, -39.9], [top + 0.16, top + 0.27], [v - 0.05, v + 0.05]);
    }
    // Evergreens have grown over all but its east end.
    for i in 0..70 {
        let (u, v) = (-46.5 + 6.6 * dice.roll(), -3.2 + 9.6 * dice.roll());
        let size = 0.55 + 0.5 * dice.roll();
        s.mat(if i % 3 == 0 { Mat::FreshLeaf } else { Mat::DarkLeaf }).tuft(
            SITE.p3(u, top + 0.5 + 1.1 * dice.roll(), v),
            Vec3::new(size, size * 0.7, size),
        );
    }
    // The niche at its end: a wall with an arch, two pilasters and a pediment.
    let [u, v] = NICHE;
    let g = map::ground(SITE.at(u, v)) - 0.1;
    let f = SITE.right(u + 0.4);
    let gap = Gap::new(v, 0.5, [g + 0.55, g + 2.4], 0.5);
    brickwork(s, C(0xb97a62), f, [v - 1.2, v + 1.2], [g - 0.2, g + 3.0], 0.4, &[gap]);
    slab(
        s,
        C(0x8f7566),
        f,
        [v - 0.56, v + 0.56],
        [g + 0.5, g + 2.45],
        [-0.44, -0.4],
    );
    band(s, CREAM, f, &gap.head(0.0), &gap.head(0.13), [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        let c = v + way * 0.92;
        slab(s, CREAM, f, [c - 0.15, c + 0.15], [g, g + 2.85], [0.0, 0.08]);
        slab(s, CREAM, f, [c - 0.19, c + 0.19], [g + 2.7, g + 2.85], [0.0, 0.12]);
    }
    slab(s, CREAM, f, [v - 1.3, v + 1.3], [g + 2.85, g + 3.06], [-0.45, 0.17]);
    prism(
        s,
        CREAM,
        f,
        &[[v - 1.3, g + 3.06], [v + 1.3, g + 3.06], [v, g + 3.55]],
        [-0.42, 0.13],
    );
    slab(s, C(0xa89b86), f, [v - 0.65, v + 0.65], [g, g + 0.52], [0.0, 0.3]);
}

fn terrace(s: &mut Scene) {
    // Piers in bands of rose and cream, each with an obelisk.
    for ([u, v], half) in PIERS {
        for i in 0..5 {
            let y = YARD - 0.2 + 0.32 * i as f32;
            let (ink, by) = if i % 2 == 0 { (CREAM, 0.03) } else { (RUST_WALL, 0.0) };
            SITE.cuboid(
                s,
                ink,
                [u - half - by, u + half + by],
                [y, y + 0.32],
                [v - half - by, v + half + by],
            );
        }
        let y = YARD + 1.4;
        SITE.cuboid(
            s,
            CREAM,
            [u - half - 0.09, u + half + 0.09],
            [y, y + 0.12],
            [v - half - 0.09, v + half + 0.09],
        );
        SITE.cuboid(
            s,
            CREAM,
            [u - half * 0.7, u + half * 0.7],
            [y + 0.12, y + 0.3],
            [v - half * 0.7, v + half * 0.7],
        );
        let turn = PI / 4.0 + SITE.0.u.to_angle();
        lathe(
            s,
            C(0xc9bf9f),
            SITE.at(u, v).to_array(),
            &[(y + 0.3, half * 0.72), (y + 1.35, half * 0.36), (y + 1.5, 0.01)],
            4,
            turn,
        );
    }
    // Rails of iron by the steps.
    for u in [-1.28, 1.28] {
        let line = [
            [u, PARLOR - 0.03, 16.14],
            [u, PARLOR - 0.03, 16.42],
            [u, TERRACE, 17.48],
        ];
        for w in line.windows(2) {
            let at = |i: usize, up: f32| SITE.p3(w[i][0], w[i][1] + up, w[i][2]);
            beam(s, BLACK, at(0, 0.86), at(1, 0.86), [0.035, 0.03]);
        }
        for v in [16.16, 16.42, 16.78, 17.13, 17.46] {
            let foot = if v < 16.43 {
                PARLOR - 0.03
            } else {
                PARLOR - 0.03 + (TERRACE - PARLOR + 0.03) * (v - 16.42) / 1.06
            };
            SITE.cuboid(
                s,
                BLACK,
                [u - 0.011, u + 0.011],
                [TERRACE - 0.02, foot + 0.86],
                [v - 0.011, v + 0.011],
            );
        }
    }
}

/// The walls at both sides of the lawn. Each has a high part with an oval opening under a curved pediment.
fn side_walls(s: &mut Scene) {
    let tall = YARD + 2.4;
    for way in [-1.0_f32, 1.0] {
        let u = 8.3 * way;
        SITE.cuboid(s, RUST_WALL, [u - 0.16, u + 0.16], [41.5, tall - 0.16], [19.9, 22.6]);
        SITE.cuboid(s, RUST_WALL, [u - 0.16, u + 0.16], [41.5, tall - 0.16], [27.4, 31.2]);
        for v in [[19.9, 22.6], [27.4, 31.2]] {
            SITE.cuboid(s, CREAM, [u - 0.23, u + 0.23], [tall - 0.16, tall], v);
        }
        // The high part, whose shape is the same on both faces.
        let (inner, outer) = if way > 0.0 {
            (SITE.left(u - 0.18), SITE.right(u + 0.18))
        } else {
            (SITE.right(u + 0.18), SITE.left(u - 0.18))
        };
        for (f, turn) in [(inner, -way), (outer, way)] {
            let c = 25.0 * turn;
            let sweep: Vec<[f32; 2]> = (0..=8)
                .map(|i| {
                    let a = PI / 2.0 * i as f32 / 8.0;
                    [
                        2.1 - 1.2 * a.sin(),
                        tall + 0.75 - 0.72 * a.cos().mul_add(1.0, 0.0) + 0.72 * (1.0 - a.cos()),
                    ]
                })
                .collect();
            let mut shape = vec![[c - 2.4, 41.5], [c + 2.4, 41.5], [c + 2.4, tall + 0.1]];
            shape.extend(sweep.iter().map(|[x, y]| [c + x, *y]));
            shape.extend(sweep.iter().rev().map(|[x, y]| [c - x, *y]));
            shape.push([c - 2.4, tall + 0.1]);
            prism(s, RUST_WALL, f, &shape, [-0.18, 0.0]);
            for m in [-1.0, 1.0] {
                let line: Vec<_> = sweep.iter().map(|[x, y]| [c + x * m, *y]).collect();
                let over: Vec<_> = line.iter().map(|[x, y]| [*x + 0.05 * m, y + 0.13]).collect();
                band(s, CREAM, f, &line, &over, [-0.18, 0.07]);
                slab(
                    s,
                    CREAM,
                    f,
                    [c + m * 0.85 - 0.07, c + m * 0.85 + 0.07],
                    [YARD, tall + 0.76],
                    [0.0, 0.03],
                );
                let x = c + m * 1.62;
                slab(
                    s,
                    C(0xdcc7a6),
                    f,
                    [x - 0.5, x + 0.5],
                    [YARD + 0.35, tall - 0.4],
                    [0.0, 0.02],
                );
            }
            slab(s, CREAM, f, [c - 2.4, c + 2.4], [tall - 0.24, tall - 0.08], [0.0, 0.04]);
            slab(
                s,
                C(0xdcc7a6),
                f,
                [c - 0.6, c + 0.6],
                [YARD + 0.35, tall - 0.4],
                [0.0, 0.02],
            );
            // The oval, dark as the trees behind it.
            let oval = |r: f32| -> Vec<[f32; 2]> {
                circle(0.0, 0.0, 1.0, 0.0, TAU, 20)
                    .into_iter()
                    .map(|[x, y]| [c + x * (0.24 + r), tall + 0.36 + y * (0.33 + r)])
                    .collect()
            };
            poly(s, C(0x2c3a28), f, &oval(0.0)[1..], 0.03);
            band(s, CREAM, f, &oval(0.0), &oval(0.09), [0.0, 0.05]);
            let bow = |r: f32| circle(c, tall + 0.02, r, PI * 0.25, PI * 0.75, 10);
            let head: Vec<_> = bow(1.5)
                .into_iter()
                .chain([[c - 1.06, tall + 0.85], [c + 1.06, tall + 0.85]])
                .collect();
            prism(s, C(0xcdb68e), f, &head, [-0.18, 0.02]);
            band(s, CREAM, f, &bow(1.42), &bow(1.58), [-0.18, 0.13]);
            slab(
                s,
                CREAM,
                f,
                [c - 1.12, c + 1.12],
                [tall + 0.78, tall + 0.9],
                [-0.18, 0.12],
            );
        }
        for v in [22.75, 27.25] {
            SITE.cuboid(
                s,
                RUST_WALL,
                [u - 0.24, u + 0.24],
                [41.5, tall + 0.95],
                [v - 0.24, v + 0.24],
            );
            SITE.cuboid(
                s,
                CREAM,
                [u - 0.3, u + 0.3],
                [tall + 0.95, tall + 1.08],
                [v - 0.3, v + 0.3],
            );
            ball(s, C(0xb3a890), SITE.at(u, v), tall + 1.08, 0.2);
        }
        let turn = PI / 4.0 + SITE.0.u.to_angle();
        lathe(
            s,
            C(0xb3a890),
            SITE.at(u, 25.0).to_array(),
            &[(tall + 1.5, 0.16), (tall + 1.7, 0.16), (tall + 2.15, 0.03)],
            4,
            turn,
        );
    }
}

/// The balustrade at the end of the lawn, and the round steps before it.
fn end(s: &mut Scene) {
    for [a, b] in RAILS {
        SITE.cuboid(s, CREAM, [a, b], [YARD + 0.004, YARD + 0.16], [30.24, 30.49]);
        SITE.cuboid(s, CREAM, [a, b], [YARD + 0.8, YARD + 0.96], [30.21, 30.52]);
        let count = 14;
        for i in 0..count {
            let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
            baluster(s, CREAM, SITE.at(u, 30.365), YARD + 0.16, 0.64);
        }
    }
    for u in [-1.6, 1.6] {
        SITE.cuboid(s, CREAM, [u - 0.21, u + 0.21], [41.5, YARD + 1.02], [30.12, 30.62]);
        SITE.cuboid(
            s,
            CREAM,
            [u - 0.26, u + 0.26],
            [YARD + 1.02, YARD + 1.12],
            [30.07, 30.67],
        );
    }
}
