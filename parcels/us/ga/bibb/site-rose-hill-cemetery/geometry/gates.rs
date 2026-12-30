//! The three gates of white painted brick: a high bay with an arch for the drive between lower wings with arches for those on foot,
//! under cornices on small arches. The one on Madison Street leads to Oak Ridge.
//!
//! `u` runs along a gate to the right as seen from the street, `v` inward from its street side. Heights are over the gate's foot.

use super::*;

const WHITE: Ink = C(0xd9d6cb);
const SHADE: Ink = C(0xc4c0b3);
/// How thick the bays and the walls beside them are, about the line that was measured.
const THICK: f32 = 1.05;
const WALL: f32 = 0.36;

/// A part of a gate that ends at the same height: from, to, top, and the width, spring and crown of its arch.
struct Bay {
    u: [f32; 2],
    top: f32,
    arch: [f32; 3],
}

/// A wall beside the bays, from one height to the other.
struct Side {
    u: [f32; 2],
    top: [f32; 2],
}

pub struct Gate {
    pub site: LazyLock<Site>,
    pub foot: f32,
    bays: [Bay; 3],
    sides: &'static [Side],
    /// Piers with a cap: their middle, half their width and their top.
    piers: &'static [[f32; 3]],
    words: [&'static str; 2],
}

pub static MAIN: Gate = Gate {
    site: LazyLock::new(|| Site::new(-944.5, -503.2, -20.9)),
    foot: 19.4,
    bays: [
        Bay {
            u: [2.8, 5.3],
            top: 4.2,
            arch: [1.3, 2.15, 2.8],
        },
        Bay {
            u: [5.3, 10.3],
            top: 5.6,
            arch: [3.2, 2.2, 3.65],
        },
        Bay {
            u: [10.3, 12.5],
            top: 4.2,
            arch: [1.3, 2.15, 2.8],
        },
    ],
    sides: &[
        Side {
            u: [0.5, 2.8],
            top: [1.7, 2.9],
        },
        Side {
            u: [12.5, 15.5],
            top: [2.9, 1.85],
        },
    ],
    piers: &[[0.25, 0.3, 1.8], [15.7, 0.26, 2.0]],
    words: ["Rose Hill Cemetery", "1840."],
};

pub static MADISON: Gate = Gate {
    site: LazyLock::new(|| Site::new(-1333.2, -526.2, -5.05)),
    foot: 19.2,
    bays: [
        Bay {
            u: [1.95, 4.5],
            top: 4.1,
            arch: [1.25, 2.15, 2.8],
        },
        Bay {
            u: [4.5, 9.4],
            top: 5.3,
            arch: [3.2, 2.2, 3.65],
        },
        Bay {
            u: [9.4, 11.9],
            top: 4.1,
            arch: [1.25, 2.15, 2.8],
        },
    ],
    sides: &[
        Side {
            u: [0.7, 1.95],
            top: [2.05, 2.75],
        },
        Side {
            u: [11.9, 14.0],
            top: [2.8, 2.2],
        },
    ],
    piers: &[[0.35, 0.36, 2.2], [14.38, 0.38, 2.4]],
    words: ["Oak Ridge Cemetery", "1840."],
};

pub static COLLEGE: Gate = Gate {
    site: LazyLock::new(|| Site::new(-1179.4, -488.0, -13.1)),
    foot: 6.5,
    bays: [
        Bay {
            u: [2.5, 4.7],
            top: 3.7,
            arch: [1.3, 1.95, 2.6],
        },
        Bay {
            u: [4.7, 9.4],
            top: 5.05,
            arch: [3.3, 2.0, 3.35],
        },
        Bay {
            u: [9.4, 11.7],
            top: 3.7,
            arch: [1.3, 1.95, 2.6],
        },
    ],
    sides: &[
        Side {
            u: [0.6, 2.5],
            top: [1.7, 1.7],
        },
        Side {
            u: [11.7, 14.1],
            top: [1.7, 1.7],
        },
        Side {
            u: [14.7, 20.4],
            top: [1.75, 1.75],
        },
    ],
    piers: &[[0.3, 0.32, 1.85], [14.4, 0.32, 2.0], [20.7, 0.32, 2.1]],
    words: ["Rose Hill Cemetery", "1840."],
};

pub fn all() -> [&'static Gate; 3] {
    [&MAIN, &MADISON, &COLLEGE]
}

/// The wall of pierced blocks to the east of the main gate: the middles of its piers.
fn pierced() -> Vec<Vec2> {
    let (a, b) = (MAIN.site.at(15.7, 0.0), vec2(-912.8, -514.7));
    (0..=6).map(|i| a.lerp(b, i as f32 / 6.0)).collect()
}

/// Low walls that belong to the gates: from, to, top over the ground, and thickness.
pub const LOW: [([f32; 2], [f32; 2], f32, f32); 11] = [
    ([-912.6, -514.6], [-908.8, -504.0], 1.15, 0.4),
    ([-908.8, -504.0], [-904.6, -493.9], 1.15, 0.4),
    ([-904.6, -493.9], [-900.0, -485.0], 1.15, 0.4),
    ([-900.0, -485.0], [-898.1, -479.7], 1.0, 0.4),
    ([-898.1, -479.7], [-894.9, -475.4], 1.0, 0.4),
    ([-894.9, -475.4], [-889.9, -470.0], 0.9, 0.4),
    ([-912.8, -514.7], [-910.8, -515.7], 1.2, 0.3),
    ([-910.8, -515.7], [-917.0, -518.6], 0.45, 0.3),
    ([-1319.6, -525.6], [-1319.4, -519.6], 0.75, 0.32),
    ([-1319.4, -519.6], [-1319.2, -514.0], 0.75, 0.32),
    ([-1319.2, -508.8], [-1319.4, -504.0], 0.45, 0.32),
];

impl Gate {
    /// The parts that stand on the ground: `[u0, v0, u1, v1]` and their top.
    fn blocks(&self) -> Vec<([f32; 4], f32)> {
        let mut all = Vec::new();
        for bay in &self.bays {
            let (m, half) = ((bay.u[0] + bay.u[1]) / 2.0, bay.arch[0] / 2.0);
            all.extend([
                ([bay.u[0], -THICK / 2.0, m - half, THICK / 2.0], bay.top),
                ([m + half, -THICK / 2.0, bay.u[1], THICK / 2.0], bay.top),
            ]);
        }
        all.extend(self.sides.iter().map(|side| {
            (
                [side.u[0], -WALL / 2.0, side.u[1], WALL / 2.0],
                side.top[0].min(side.top[1]),
            )
        }));
        all.extend(
            self.piers
                .iter()
                .map(|&[u, half, top]| ([u - half, -half, u + half, half], top)),
        );
        all
    }

    fn draw(&self, s: &mut Scene) {
        let site = &*self.site;
        let y = |h: f32| self.foot + h;
        for (r, top) in self.blocks().into_iter().take(6) {
            site.cuboid(s, WHITE, [r[0], r[2]], [y(-1.2), y(top)], [r[1], r[3]]);
        }
        for (i, bay) in self.bays.iter().enumerate() {
            let (m, half) = ((bay.u[0] + bay.u[1]) / 2.0, bay.arch[0] / 2.0);
            let [spring, crown] = [y(bay.arch[1]), y(bay.arch[2])];
            graves::arch(
                s,
                WHITE,
                site.facing(-THICK / 2.0),
                [m - half, m + half],
                [spring, crown, y(bay.top)],
                [-THICK, 0.0],
                16,
            );
            // The cornice goes round the ends that are free: those of the middle bay above the wings.
            let ends: [f32; 2] = [if i == 2 { 0.0 } else { 0.12 }, if i == 0 { 0.0 } else { 0.12 }];
            let [a, b] = [bay.u[0], bay.u[1]];
            let half_thick = THICK / 2.0;
            for (h, out) in [([-0.14, 0.02], 0.16), ([-0.28, -0.14], 0.1)] {
                site.cuboid(
                    s,
                    WHITE,
                    [a - ends[0].min(out), b + ends[1].min(out)],
                    h.map(|h| y(bay.top + h)),
                    [-half_thick - out, half_thick + out],
                );
            }
            let count = if i == 1 { 10 } else { 5 };
            for (f, flip) in [(site.facing(-half_thick), 1.0), (site.behind(half_thick), -1.0)] {
                let step = (b - a) / count as f32;
                for k in 0..count {
                    let [c, d] = [a + step * k as f32, a + step * (k + 1) as f32].map(|u| u * flip);
                    let [c, d] = [c.min(d), c.max(d)];
                    graves::arch(
                        s,
                        WHITE,
                        f,
                        [c + 0.09, d - 0.09],
                        [y(bay.top - 0.52), y(bay.top - 0.38), y(bay.top - 0.27)],
                        [-0.01, 0.075],
                        5,
                    );
                    for [p, q] in [[c, c + 0.09], [d - 0.09, d]] {
                        slab(
                            s,
                            WHITE,
                            f,
                            [p, q],
                            [y(bay.top - 0.62), y(bay.top - 0.27)],
                            [-0.01, 0.075],
                        );
                    }
                }
                let [c, d] = [a * flip, b * flip];
                // A line over the arches, never across an opening.
                let line = (bay.top - 1.35).max(bay.arch[2] + 0.04);
                slab(
                    s,
                    SHADE,
                    f,
                    [c.min(d), c.max(d)],
                    [y(line), y(line + 0.07)],
                    [-0.01, 0.03],
                );
            }
        }
        for side in self.sides {
            const PARTS: usize = 12;
            let [a, b] = side.u;
            let f = site.facing(0.0);
            // From one height to the other in a sweep that begins and ends level.
            let edge = |i: usize| {
                let t = i as f32 / PARTS as f32;
                [
                    a + (b - a) * t,
                    y(side.top[0] + (side.top[1] - side.top[0]) * (3.0 - 2.0 * t) * t * t),
                ]
            };
            for i in 0..PARTS {
                let ([u0, y0], [u1, y1]) = (edge(i), edge(i + 1));
                prism(
                    s,
                    WHITE,
                    f,
                    &[[u0, y(-1.2)], [u1, y(-1.2)], [u1, y1], [u0, y0]],
                    [-WALL / 2.0, WALL / 2.0],
                );
                prism(
                    s,
                    WHITE,
                    f,
                    &[[u0, y0 - 0.02], [u1, y1 - 0.02], [u1, y1 + 0.09], [u0, y0 + 0.09]],
                    [-WALL / 2.0 - 0.06, WALL / 2.0 + 0.06],
                );
            }
        }
        for &[u, half, top] in self.piers {
            site.cuboid(s, WHITE, [u - half, u + half], [y(-1.2), y(top)], [-half, half]);
            for (h, out) in [([-0.3, -0.22], 0.05), ([-0.08, 0.06], 0.08)] {
                site.cuboid(
                    s,
                    WHITE,
                    [u - half - out, u + half + out],
                    h.map(|h| y(top + h)),
                    [-half - out, half + out],
                );
            }
        }
    }
}

pub fn build(m: &mut Model) {
    for gate in all() {
        let bay = &gate.bays[1];
        let u = (bay.u[0] + bay.u[1]) / 2.0;
        for (words, below, pixel) in [(gate.words[0], 0.92, 0.0165), (gate.words[1], 1.16, 0.0165)] {
            for (v, out) in [
                (-THICK / 2.0 - 0.012, gate.site.facing(0.0).out),
                (THICK / 2.0 + 0.012, gate.site.behind(0.0).out),
            ] {
                if v < 0.0 || std::ptr::eq(gate, &MAIN) {
                    m.sign(
                        words,
                        Mat::Charcoal,
                        gate.site.at(u, v),
                        gate.foot + bay.top - below,
                        out.xz(),
                        pixel,
                    );
                }
            }
        }
    }
    m.light(MAIN.site.at(7.8, -1.6), MAIN.foot + 5.2, 1200.0, 12.0);
}

fn leaves() -> Vec<[[f32; 2]; 2]> {
    [6.12, 9.48, 3.42, 10.77]
        .into_iter()
        .map(|u| {
            [
                [u, THICK / 2.0 + 0.02],
                [u, THICK / 2.0 + if (5.0..10.0).contains(&u) { 1.6 } else { 1.2 }],
            ]
        })
        .collect()
}

pub fn draw(s: &mut Scene) {
    for gate in all() {
        gate.draw(s);
    }
    let site = &*MAIN.site;
    for [a, b] in leaves() {
        for k in 0..2 {
            let y = MAIN.foot + 0.12 + 0.9 * k as f32;
            graves::iron(s, site, &[[a[0], y, a[1]], [b[0], y, b[1]]]);
        }
    }
    // The bronze plate to the right of the arch, and the bell on the left wing.
    slab(
        s,
        C(0x2f2d28),
        site.facing(-THICK / 2.0),
        [9.75, 10.15],
        [MAIN.foot + 1.62, MAIN.foot + 1.92],
        [-0.01, 0.03],
    );
    bell(s, site.at(4.3, 0.0), MAIN.foot + 4.22);
    for (i, w) in pierced().windows(2).enumerate() {
        lattice(s, w[0], w[1]);
        let p = w[1];
        let y = map::ground(p);
        let along = (w[1] - w[0]).normalize();
        let along = vec3(along.x, 0.0, along.y);
        block(s, WHITE, vec3(p.x, y + 0.75, p.y), along, vec3(0.46, 2.3, 0.46));
        block(s, WHITE, vec3(p.x, y + 1.95, p.y), along, vec3(0.6, 0.12, 0.6));
        let _ = i;
    }
    for &(a, b, top, thick) in &LOW {
        let ink = if a[0] < -1000.0 { WHITE } else { C(0xc9c4b4) };
        graves::level_wall(s, [ink, WHITE], Vec2::from(a), Vec2::from(b), thick, top);
    }
}

/// Four rows of blocks with two round holes each, which look like a net of white bars from afar.
fn lattice(s: &mut Scene, a: Vec2, b: Vec2) {
    let y = map::ground(a).max(map::ground(b));
    let flat = (b - a).normalize();
    let along = vec3(flat.x, 0.0, flat.y);
    let middle = (a + b) / 2.0;
    let long = a.distance(b) - 0.44;
    let mut bar =
        |at: Vec2, y: f32, size: [f32; 3]| block(s, WHITE, vec3(at.x, y, at.y), along, vec3(size[0], size[1], size[2]));
    bar(middle, y - 0.2, [long, 0.9, 0.24]);
    for k in 0..=6 {
        bar(
            middle,
            y + 0.28 + 0.225 * k as f32,
            [long, if k == 6 { 0.1 } else { 0.06 }, if k == 6 { 0.26 } else { 0.18 }],
        );
    }
    let count = (long / 0.225).round() as usize;
    for i in 0..=count {
        bar(
            middle + flat * long * (i as f32 / count as f32 - 0.5),
            y + 0.95,
            [0.055, 1.36, 0.17],
        );
    }
}

fn bell(s: &mut Scene, at: Vec2, y: f32) {
    const IRON: Ink = C(0x24262a);
    let site = &*MAIN.site;
    let u = 4.3;
    for side in [-0.32, 0.32] {
        site.cuboid(
            s,
            IRON,
            [u + side - 0.03, u + side + 0.03],
            [y - 0.02, y + 0.42],
            [-0.05, 0.05],
        );
    }
    site.cuboid(s, IRON, [u - 0.4, u + 0.4], [y - 0.02, y + 0.04], [-0.14, 0.14]);
    lathe(
        s,
        IRON,
        [at.x, at.y],
        &[
            (y + 0.12, 0.26),
            (y + 0.17, 0.24),
            (y + 0.28, 0.17),
            (y + 0.42, 0.14),
            (y + 0.5, 0.07),
            (y + 0.52, 0.0),
        ],
        14,
        0.0,
    );
    site.cuboid(s, IRON, [u - 0.36, u + 0.44], [y + 0.4, y + 0.46], [-0.03, 0.03]);
}
