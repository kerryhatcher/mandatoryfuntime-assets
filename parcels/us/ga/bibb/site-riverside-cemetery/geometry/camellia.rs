//! The Camellia Mausoleum of 1999: an open veranda of eight arches before walls of marble fronts, set into a bank.
//!
//! Places are `[u, v]` from the north-west corner of `HOUSE`: `u` along the open front to the south, `v` in from it to the east.

use super::*;

pub static HOUSE: LazyLock<Site> = LazyLock::new(|| Site::new(-1814.63, -587.72, 71.9));

pub const LONG: f32 = 23.15;
const DEEP: f32 = 7.7;
pub const FLOOR: f32 = 11.33;
const CEILING: f32 = 15.6;
const TOP: f32 = 16.3;
/// Where the marble is: the wall at the back, and the blocks that stand forward at both ends.
const BACK: f32 = 4.6;
const FORWARD: f32 = 3.1;
const BLOCKS: [[f32; 2]; 2] = [[0.33, 3.6], [LONG - 3.6, LONG - 0.33]];
const SPRING: f32 = 14.55;

const STUCCO: Ink = C(0x9a6660);
const FRONTS: Ink = C(0xe2e2de);
const JOINT: Ink = C(0x8f8f8b);
const BRONZE: Ink = C(0x54462f);

/// The middles of the nine pillars.
fn pillars() -> impl Iterator<Item = f32> {
    (0..9).map(|i| 0.24 + (LONG - 0.48) * i as f32 / 8.0)
}

pub fn build(m: &mut Model) {
    let site = &*HOUSE;
    m.floor(
        site.plan([0.02, 0.02, LONG - 0.02, BACK + 0.1]),
        FLOOR,
        0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.solid(
        Mat::Trim,
        site.plan([0.3, BACK, LONG - 0.3, DEEP - 0.2]),
        FLOOR - 0.1,
        CEILING + 0.05,
    );
    for [u0, u1] in BLOCKS {
        m.solid(
            Mat::Trim,
            site.plan([u0, FORWARD, u1, BACK + 0.05]),
            FLOOR - 0.1,
            CEILING + 0.05,
        );
    }
    for u in SKY {
        m.light(site.at(u, 2.0), CEILING - 0.3, 600.0, 8.0);
    }
}

const SKY: [f32; 3] = [5.6, 10.3, 14.7];

const BENCH: [f32; 4] = [LONG - 2.0, -2.3, LONG - 0.7, -1.85];

/// The walls of split blocks that hold the bank at both ends, and the lawn before the south end: from, to and top.
fn retaining() -> Vec<(Vec2, Vec2, f32)> {
    let site = &*HOUSE;
    let mut all = vec![];
    for (line, top) in [
        (vec![[LONG - 0.1, 3.0], [LONG + 2.2, 3.2]], FLOOR + 0.95),
        (vec![[LONG - 0.1, 4.6], [LONG + 3.4, 4.9]], FLOOR + 1.75),
        (vec![[0.1, 3.0], [-2.0, 3.4]], FLOOR + 0.95),
        (vec![[0.1, 4.6], [-2.8, 5.2]], FLOOR + 1.75),
        (
            vec![
                [19.6, -4.4],
                [22.6, -4.3],
                [25.0, -3.5],
                [26.6, -1.9],
                [27.3, 0.2],
                [27.2, 2.6],
            ],
            FLOOR + 0.02,
        ),
    ] {
        let line: Vec<Vec2> = line.into_iter().map(|[u, v]: [f32; 2]| site.at(u, v)).collect();
        all.extend(line.windows(2).map(|w| (w[0], w[1], top)));
    }
    all
}

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    vec![
        (HOUSE.plan([0.0, BACK, LONG, DEEP]), FLOOR - 0.5, TOP),
        (HOUSE.plan([0.0, 0.0, LONG, BACK]), CEILING, TOP),
    ]
}

/// A wall over a round arch between two posts, as thick as from one distance to the other.
fn arch(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: f32, depth: [f32; 2]) {
    let rise = (top - SPRING - 0.12).min((b - a) / 2.0);
    graves::arch(s, STUCCO, f, [a, b], [SPRING, SPRING + rise, top], depth, 14);
}

pub fn draw(s: &mut Scene) {
    let site = &*HOUSE;
    let all: Vec<f32> = pillars().collect();
    for &u in &all {
        site.cuboid(
            s,
            STUCCO,
            [u - 0.21, u + 0.21],
            [FLOOR - 0.6, SPRING + 0.02],
            [0.03, 0.45],
        );
        site.cuboid(s, STUCCO, [u - 0.26, u + 0.26], [SPRING - 0.2, SPRING], [-0.02, 0.5]);
        site.cuboid(s, STUCCO, [u - 0.21, u + 0.21], [SPRING, CEILING + 0.02], [0.03, 0.45]);
    }
    let front = site.facing(0.03);
    for w in all.windows(2) {
        arch(s, front, [w[0] + 0.205, w[1] - 0.205], CEILING + 0.02, [-0.42, 0.0]);
    }
    // The walls at the ends, with a narrow arch from the corner pillar.
    for (f, u, flip) in [
        (site.right(LONG - 0.03), [LONG - 0.33, LONG], 1.0),
        (site.left(0.03), [0.0, 0.33], -1.0),
    ] {
        site.cuboid(s, STUCCO, u, [FLOOR - 0.8, TOP - 0.02], [1.9, DEEP]);
        let ends = [0.445, 1.905];
        arch(
            s,
            f,
            if flip > 0.0 { ends } else { [-ends[1], -ends[0]] },
            CEILING + 0.02,
            [-0.3, 0.0],
        );
    }
    site.cuboid(
        s,
        STUCCO,
        [0.33, LONG - 0.33],
        [FLOOR + 0.4, TOP - 0.02],
        [DEEP - 0.22, DEEP],
    );
    // The band over the arches with its mouldings, and the roof.
    for (y, d) in [
        ([CEILING, CEILING + 0.22], 0.0),
        ([CEILING + 0.22, CEILING + 0.32], 0.06),
        ([CEILING + 0.32, TOP - 0.1], 0.03),
        ([TOP - 0.1, TOP], 0.12),
    ] {
        site.cuboid(s, STUCCO, [-d, LONG + d], y, [-d, 0.4]);
        for u in [[-d, 0.36], [LONG - 0.36, LONG + d]] {
            site.cuboid(s, STUCCO, u, y, [0.4, DEEP + d]);
        }
    }
    site.cuboid(
        s,
        C(0x5f5f5c),
        [0.36, LONG - 0.36],
        [TOP - 0.14, TOP - 0.06],
        [0.4, DEEP - 0.1],
    );
    site.level(
        s,
        C(0xe9e6df),
        &[
            [0.37, 0.41],
            [LONG - 0.37, 0.41],
            [LONG - 0.37, BACK + 0.02],
            [0.37, BACK + 0.02],
        ],
        CEILING,
        false,
    );
    for u in SKY {
        // A roof light with three bars: glass overhead, and its raised frame.
        site.cuboid(s, C(0xd7dadb), [u - 0.6, u + 0.6], [TOP - 0.08, TOP + 0.1], [0.75, 3.2]);
        site.cuboid(
            s,
            M(Mat::Glass),
            [u - 0.5, u + 0.5],
            [TOP + 0.1, TOP + 0.13],
            [0.85, 3.1],
        );
        site.level(
            s,
            C(0xaebccb),
            &[[u - 0.5, 0.85], [u + 0.5, 0.85], [u + 0.5, 3.1], [u - 0.5, 3.1]],
            CEILING - 0.012,
            false,
        );
        for v in [1.41, 1.98, 2.54] {
            site.cuboid(
                s,
                C(0xe9e6df),
                [u - 0.5, u + 0.5],
                [CEILING - 0.03, CEILING + 0.01],
                [v - 0.025, v + 0.025],
            );
        }
        site.cuboid(
            s,
            M(Mat::SignGlow),
            [u - 2.0, u - 1.75],
            [CEILING - 0.04, CEILING + 0.01],
            [1.85, 2.1],
        );
    }
    let [low, high] = [BLOCKS[0], BLOCKS[1]];
    for (f, a, b, wide) in [
        (site.facing(BACK), low[1], high[0], 0.93),
        (site.facing(FORWARD), low[0], low[1], 1.09),
        (site.facing(FORWARD), high[0], high[1], 1.09),
        (site.right(low[1]), FORWARD, BACK, 1.5),
        (site.left(high[0]), -BACK, -FORWARD, 1.5),
    ] {
        fronts(s, f, [a, b], wide);
    }
    // A bench of stone on the lawn, and the walls that hold the bank.
    let [u0, v0, u1, v1] = BENCH;
    site.cuboid(s, C(0xcfcec8), [u0, u1], [FLOOR + 0.32, FLOOR + 0.44], [v0, v1]);
    for u in [u0 + 0.2, u1 - 0.2] {
        site.cuboid(
            s,
            C(0xcfcec8),
            [u - 0.08, u + 0.08],
            [FLOOR - 0.2, FLOOR + 0.33],
            [v0 + 0.05, v1 - 0.05],
        );
    }
    for (a, b, top) in retaining() {
        let (d, out) = ((b - a).normalize(), (b - a).normalize().perp());
        let count = (a.distance(b) / 0.42).ceil() as usize;
        for row in 0..10 {
            let y = top - 0.2 * row as f32;
            for i in 0..=count {
                let shift = if row % 2 == 0 { 0.0 } else { 0.5 };
                let [t0, t1] = [i as f32 - shift, i as f32 + 1.0 - shift].map(|t| (t / count as f32).clamp(0.0, 1.0));
                if t1 - t0 < 0.01 {
                    continue;
                }
                let p = a.lerp(b, (t0 + t1) / 2.0);
                if y < map::ground(p + out * 0.3).min(map::ground(p - out * 0.3)) - 0.1 {
                    continue;
                }
                block(
                    s,
                    C([0x8b867c, 0x7f7a71, 0x969086][(i + row) % 3]),
                    vec3(p.x, y - 0.1, p.y),
                    vec3(d.x, 0.0, d.y),
                    vec3(a.distance(b) * (t1 - t0) - 0.012, 0.19, 0.29),
                );
            }
        }
    }
}

/// Marble fronts in five rows on a wall, with plates that have no names and a few flowers.
fn fronts(s: &mut Scene, f: Face, [a, b]: [f32; 2], wide: f32) {
    let count = ((b - a) / wide).round().max(1.0) as usize;
    let wide = (b - a) / count as f32;
    let tall = (CEILING - FLOOR - 0.02) / 6.0;
    let mut dice = Dice((f.at.x * 7.0) as i32 as u32 ^ count as u32);
    for i in 0..count {
        for k in 0..6 {
            let (u, y) = (a + wide * i as f32, FLOOR + 0.01 + tall * k as f32);
            slab(
                s,
                FRONTS,
                f,
                [u + 0.004, u + wide - 0.004],
                [y + 0.004, y + tall - 0.004],
                [-0.01, 0.02],
            );
            slab(s, JOINT, f, [u - 0.02, u + 0.02], [y - 0.02, y + 0.02], [0.0, 0.03]);
            if dice.roll() < 0.62 {
                slab(
                    s,
                    BRONZE,
                    f,
                    [u + wide * 0.22, u + wide * 0.78],
                    [y + tall * 0.42, y + tall * 0.58],
                    [0.0, 0.034],
                );
            }
            if dice.roll() < 0.12 {
                let p = f.p(u + wide * 0.86, y + tall * 0.5, 0.08);
                s.mat(if dice.roll() < 0.5 { Mat::Rose } else { Mat::Butter })
                    .tuft(p, Vec3::splat(0.08));
            }
        }
    }
}
