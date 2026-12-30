//! The front: its pilasters, windows, door and the high scrolled wall over them, the two porticoes, and the curved stair with
//! two flights. Places are `[u, v]`.

use super::{
    plan::{FRONT, WINDOWS},
    *,
};

/// The moulding that runs along the front under the high wall.
const BELT: [f32; 2] = [49.92, 50.26];
/// The arches of the porticoes: where they spring, and half their width.
const SPRING: f32 = 48.55;
const HALF: f32 = 0.82;
/// The columns between the arches stand on these.
const RAIL: f32 = PORTICO + 0.86;
/// The middles of the front's two arches, from the middle of the house, and that of the one at the side.
const BAYS: [f32; 2] = [7.92, 9.93];
const COLUMN: f32 = 8.925;
const SIDE: f32 = 1.33;

const YARD: f32 = 43.88;
/// The landing before the front door, whose front is part of a circle.
fn landing() -> Vec<[f32; 2]> {
    let bow = (0..=10).map(|i| {
        let u = 1.75 - 3.5 * i as f32 / 10.0;
        [u, -1.75 - 0.35 * (1.0 - (u / 1.75).powi(2))]
    });
    [[-1.75, 0.0], [1.75, 0.0]].into_iter().chain(bow).collect()
}

/// The middle of a flight, from the landing down to the ground: it bends away from the house.
const FLIGHT: [[f32; 2]; 7] = [
    [1.72, -0.93],
    [2.3, -0.96],
    [2.85, -1.05],
    [3.4, -1.2],
    [3.9, -1.42],
    [4.37, -1.72],
    [4.78, -2.08],
];
const WIDE: f32 = 1.5;
/// The posts at the foot of both flights.
const NEWELS: [[f32; 2]; 4] = [[-5.4, -1.35], [-4.45, -2.85], [5.4, -1.35], [4.45, -2.85]];

/// The two edges of a flight.
fn edges() -> [Vec<[f32; 2]>; 2] {
    [-1.0, 1.0].map(|side| {
        (0..FLIGHT.len())
            .map(|i| {
                let (a, b) = (
                    Vec2::from(FLIGHT[i.saturating_sub(1)]),
                    Vec2::from(FLIGHT[(i + 1).min(FLIGHT.len() - 1)]),
                );
                (Vec2::from(FLIGHT[i]) + (b - a).normalize().perp() * side * WIDE / 2.0).into()
            })
            .collect()
    })
}

fn fall(i: usize) -> f32 {
    PORTICO + (YARD - PORTICO) * i as f32 / (FLIGHT.len() - 1) as f32
}

/// The lines of the balustrades and the height of the floor along them.
fn rails() -> Vec<(Vec<[f32; 2]>, Vec<f32>)> {
    let mut all = Vec::new();
    for way in [-1.0, 1.0] {
        for edge in edges() {
            all.push((
                edge.iter().map(|[u, v]| [u * way, *v]).collect(),
                (0..FLIGHT.len()).map(fall).collect(),
            ));
        }
    }
    let bow: Vec<_> = landing()[2..].iter().map(|&[u, v]| [u, v + 0.09]).collect();
    let count = bow.len();
    all.push((bow, vec![PORTICO; count]));
    all
}

pub fn build(m: &mut Model) {
    for [u0, u1] in [[-11.17, -6.98], [6.98, 11.17]] {
        m.floor(area([u0, 0.03, u1, 2.8]), PORTICO, 0.2, Mat::Terracotta, Mat::Concrete);
    }
    m.floor(wound(SITE.outline(&landing())), PORTICO, 0.14, Mat::Stone, Mat::Stone);
    // Under the door's sill.
    m.floor(
        area([-0.72, -0.02, 0.72, 0.1]),
        PORTICO + 0.02,
        0.1,
        Mat::Stone,
        Mat::Stone,
    );
    for way in [-1.0, 1.0] {
        for (i, w) in FLIGHT.windows(2).enumerate() {
            let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
            // A little longer, so that there is no gap at the outside of the bend.
            let by = (b - a).normalize() * 0.12;
            let slope = (fall(i + 1) - fall(i)) / a.distance(b) * 0.12;
            let (a, b) = (a - by, b + by);
            m.ramp(
                SITE.at(a.x * way, a.y),
                SITE.at(b.x * way, b.y),
                WIDE - 0.04,
                fall(i) - slope,
                fall(i + 1) + slope,
                0.05,
                Mat::Stone,
                Mat::Stone,
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    pilasters(s);
    for u in WINDOWS {
        surround(s, u);
    }
    door(s);
    high_wall(s);
    for way in [-1.0, 1.0] {
        portico(s, way);
    }
    stair(s);
}

fn pilasters(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for side in [-1.0_f32, 1.0] {
        for [a, b] in [[3.75, 4.35], [6.4, 7.02]] {
            let (a, b) = if side > 0.0 { (a, b) } else { (-b, -a) };
            slab(s, CREAM, f, [a, b], [45.25, BELT[0]], [-0.01, 0.07]);
            slab(s, CREAM, f, [a - 0.05, b + 0.05], [44.9, 45.25], [-0.01, 0.12]);
            slab(s, CREAM, f, [a - 0.04, b + 0.04], [49.62, 49.7], [-0.01, 0.11]);
        }
        // Panels between them stand out a little.
        let [a, b] = if side > 0.0 { [4.35, 6.4] } else { [-6.4, -4.35] };
        slab(s, CREAM, f, [a, a + 0.1], [45.25, BELT[0]], [-0.01, 0.025]);
        slab(s, CREAM, f, [b - 0.1, b], [45.25, BELT[0]], [-0.01, 0.025]);
    }
    for (y, out) in [
        ([44.9, 45.12], 0.08),
        ([BELT[0], 50.02], 0.09),
        ([50.02, 50.16], 0.14),
        ([50.16, BELT[1]], 0.24),
    ] {
        slab(s, CREAM, f, [-7.02 - out * 0.5, 7.02 + out * 0.5], y, [-0.28, out]);
    }
    // The line of the coursing at the height of the window sills.
    for [a, b] in [
        [-3.75, -3.5],
        [-1.85, -1.2],
        [1.2, 1.85],
        [3.5, 3.75],
        [-6.4, -6.13],
        [-4.47, -4.35],
        [4.35, 4.47],
        [6.13, 6.4],
    ] {
        slab(s, SHADOW, f, [a, b], [45.86, 45.89], [-0.01, 0.006]);
    }
}

/// The frame of a window: ears at its top, a sill, and a broken pediment with a shell.
fn surround(s: &mut Scene, u: f32) {
    let f = SITE.facing(0.0);
    let [low, high] = FRONT;
    let half = 0.46;
    for way in [-1.0, 1.0] {
        let span = |a: f32, b: f32| if way > 0.0 { [u + a, u + b] } else { [u - b, u - a] };
        slab(
            s,
            CREAM,
            f,
            span(half + 0.007, half + 0.2),
            [low - 0.1, high + 0.22],
            [-0.02, 0.05],
        );
        slab(
            s,
            CREAM,
            f,
            span(half + 0.2, half + 0.31),
            [low - 0.1, high + 0.22],
            [-0.02, 0.085],
        );
        slab(
            s,
            CREAM,
            f,
            span(half + 0.31, half + 0.39),
            [high - 0.1, high + 0.22],
            [-0.02, 0.08],
        );
        // Each half of the pediment is a slope that ends in a curl.
        let slope = [
            [half + 0.44, high + 0.34],
            [half + 0.44, high + 0.42],
            [0.16, high + 0.74],
            [0.16, high + 0.62],
        ]
        .map(|[x, y]| [u + x * way, y]);
        prism(s, CREAM, f, &slope, [-0.01, 0.17]);
        ring(s, CREAM, f, [u + 0.17 * way, high + 0.66], 0.03, 0.085, [0.0, 0.18]);
        slab(s, SHADOW, f, span(0.3, 0.52), [high + 0.36, high + 0.45], [-0.01, 0.05]);
    }
    slab(
        s,
        CREAM,
        f,
        [u - half, u + half],
        [high + 0.008, high + 0.22],
        [-0.02, 0.05],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.4, u + half + 0.4],
        [high + 0.22, high + 0.34],
        [-0.01, 0.15],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.42, u + half + 0.42],
        [low - 0.2, low - 0.1],
        [-0.02, 0.17],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half, u + half],
        [low - 0.1, low - 0.009],
        [-0.02, 0.05],
    );
    // The shell, with leaves round it.
    disc(s, CREAM, f, [u, high + 0.52], 0.16, 0.06);
    for i in 0..5 {
        let t = PI * (0.1 + 0.2 * i as f32);
        bar(
            s,
            SHADOW,
            f,
            [u, high + 0.42],
            [u + 0.15 * t.cos(), high + 0.42 + 0.22 * t.sin()],
            0.025,
            [0.05, 0.085],
        );
    }
}

/// The door's frame, with a console at each side, a cornice, two scrolls, and the oval window with a basket of flowers on it.
fn door(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for way in [-1.0, 1.0] {
        let span = |a: f32, b: f32| if way > 0.0 { [a, b] } else { [-b, -a] };
        slab(s, CREAM, f, span(0.708, 0.86), [45.06, 48.3], [-0.02, 0.06]);
        slab(s, CREAM, f, span(0.86, 0.98), [45.06, 48.3], [-0.02, 0.12]);
        slab(s, CREAM, f, span(0.98, 1.3), [45.06, 48.3], [-0.02, 0.045]);
        slab(s, CREAM, f, span(1.02, 1.24), [45.06, 45.4], [0.0, 0.15]);
        slab(s, CREAM, f, span(1.05, 1.21), [45.4, 47.6], [0.0, 0.11]);
        // The console: a curl over a long leaf.
        slab(s, CREAM, f, span(1.02, 1.24), [47.6, 48.2], [0.0, 0.2]);
        ring(s, SHADOW, f, [1.13 * way, 48.05], 0.03, 0.09, [0.2, 0.23]);
        slab(s, SHADOW, f, span(1.1, 1.16), [47.4, 47.9], [0.11, 0.225]);
        // The halves of the curved pediment run up to the oval and end in curls.
        let line: Vec<_> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                [(1.42 - 0.72 * t) * way, 48.78 + 0.14 * t + 0.62 * t * t]
            })
            .collect();
        let over: Vec<_> = line.iter().map(|[u, y]| [u + 0.03 * way, y + 0.15]).collect();
        band(s, CREAM, f, &line, &over, [-0.01, 0.24]);
        ring(s, CREAM, f, [0.7 * way, 49.62], 0.04, 0.12, [-0.01, 0.25]);
        // Leaves hang from the oval over the pediment.
        for i in 0..5 {
            let t = i as f32 / 4.0;
            disc(
                s,
                CREAM,
                f,
                [(0.62 + 0.45 * t) * way, 49.2 - 0.22 * t],
                0.09 - 0.03 * t,
                0.12,
            );
        }
    }
    slab(s, CREAM, f, [-0.98, 0.98], [48.109, 48.3], [-0.02, 0.06]);
    slab(s, CREAM, f, [-1.32, 1.32], [48.3, 48.55], [-0.02, 0.1]);
    slab(s, CREAM, f, [-1.5, 1.5], [48.66, 48.78], [-0.02, 0.28]);
    slab(s, CREAM, f, [-1.4, 1.4], [48.55, 48.66], [-0.02, 0.18]);
    for i in 0..18 {
        let u = -1.36 + 0.16 * i as f32;
        slab(s, SHADOW, f, [u, u + 0.07], [48.57, 48.63], [0.1, 0.215]);
    }
    // The oval window, on both sides of the wall.
    for (f, trim) in [(f, CREAM), (SITE.behind(0.3), WHITE)] {
        let oval = |r: f32| -> Vec<[f32; 2]> {
            circle(0.0, 0.0, 1.0, 0.0, TAU, 28)
                .into_iter()
                .map(|[x, y]| [x * (0.36 + r), 49.42 + y * (0.42 + r)])
                .collect()
        };
        poly(s, C(0x59666b), f, &oval(0.02)[1..], 0.022);
        band(s, trim, f, &oval(0.0), &oval(0.17), [-0.01, 0.13]);
        for k in -3..=3 {
            let u = 0.13 * k as f32;
            for way in [-1.0, 1.0] {
                let x = |t: f32| [u + way * t * 0.5, 49.42 + t * 0.62];
                let inside = |p: &[f32; 2]| (p[0] / 0.36).powi(2) + ((p[1] - 49.42) / 0.42).powi(2) < 1.0;
                let kept: Vec<_> = (-20..=20).map(|i| x(i as f32 / 20.0)).filter(inside).collect();
                if let (Some(a), Some(b)) = (kept.first(), kept.last())
                    && a != b
                {
                    bar(s, trim, f, *a, *b, 0.016, [0.02, 0.036]);
                }
            }
        }
    }
    // The basket.
    prism(
        s,
        CREAM,
        f,
        &[[-0.2, 49.98], [0.2, 49.98], [0.34, 50.55], [-0.34, 50.55]],
        [0.1, 0.36],
    );
    slab(s, SHADOW, f, [-0.36, 0.36], [50.5, 50.58], [0.1, 0.4]);
    let mut dice = Dice(77);
    for i in 0..22 {
        let (t, up) = (i as f32 / 21.0 * 2.0 - 1.0, dice.roll());
        let p = f.p(
            t * 0.48,
            50.6 + 0.42 * up * (1.0 - t * t * 0.7),
            0.2 + 0.12 * dice.roll(),
        );
        ink(s, if i % 4 == 0 { SHADOW } else { CREAM }, |b| {
            b.tuft(p, Vec3::splat(0.1))
        });
    }
}

/// The wall over the front that hides the roof: round heads with a medallion at both sides, and between them two scrolls up to
/// a small pediment with an obelisk.
fn high_wall(s: &mut Scene) {
    let (front, back) = (SITE.facing(0.0), SITE.behind(0.35));
    let foot = BELT[1] - 0.02;
    let scroll = |k: usize| {
        let t = k as f32 / 10.0;
        let a = t * PI / 2.0;
        [3.78 - 1.48 * a.sin(), 51.32 + 1.42 * (1.0 - a.cos())]
    };
    let half: Vec<_> = (0..=10).map(scroll).collect();
    let mut middle = vec![[-3.78, foot], [3.78, foot]];
    middle.extend(half.iter().copied());
    middle.extend([[2.3, 53.05], [-2.3, 53.05]]);
    middle.extend(half.iter().rev().map(|[u, y]| [-u, *y]));
    prism(s, ROSE, front, &middle, [-0.35, 0.0]);
    poly(s, STUCCO, back, &middle, 0.0);
    for way in [-1.0_f32, 1.0] {
        let line: Vec<_> = half
            .iter()
            .enumerate()
            .map(|(i, [u, y])| {
                let a = i as f32 / 10.0 * PI / 2.0;
                [(u + 0.012 * a.sin()) * way, y + 0.012 * a.cos()]
            })
            .chain([[2.312 * way, 53.05]])
            .collect();
        let under: Vec<_> = half
            .iter()
            .enumerate()
            .map(|(i, [u, y])| {
                let a = i as f32 / 10.0 * PI / 2.0;
                [(u - 0.2 * a.sin()) * way, y - 0.2 * a.cos()]
            })
            .chain([[2.1 * way, 53.05]])
            .collect();
        band(s, CREAM, front, &under, &line, [-0.36, 0.09]);
        // The piers with their caps and balls.
        for [a, b] in [[3.75, 4.35], [6.4, 7.02]] {
            let span = |by: f32| {
                let (a, b) = ((a - by) * way, (b + by) * way);
                [a.min(b), a.max(b)]
            };
            slab(s, CREAM, front, span(0.0), [foot, 51.12], [-0.4, 0.08]);
            slab(s, CREAM, front, span(0.05), [foot, foot + 0.2], [-0.42, 0.12]);
            slab(s, CREAM, front, span(0.06), [51.12, 51.22], [-0.44, 0.14]);
            slab(s, CREAM, front, span(0.12), [51.22, 51.36], [-0.5, 0.2]);
            slab(s, CREAM, front, span(-0.12), [51.36, 51.56], [-0.34, 0.02]);
            ball(s, C(0xb3a890), SITE.at((a + b) / 2.0 * way, 0.16), 51.56, 0.3);
        }
        let u = 5.375 * way;
        let head = circle(u, 51.0, 1.03, 0.0, PI, 16);
        let shape: Vec<_> = [[u - 1.03, foot], [u + 1.03, foot]]
            .into_iter()
            .chain(head.iter().copied())
            .collect();
        prism(s, STUCCO, front, &shape, [-0.35, 0.0]);
        poly(
            s,
            STUCCO,
            back,
            &shape.iter().map(|[u, y]| [-u, *y]).collect::<Vec<_>>(),
            0.0,
        );
        band(
            s,
            CREAM,
            front,
            &circle(u, 51.0, 0.86, 0.0, PI, 16),
            &circle(u, 51.0, 1.08, 0.0, PI, 16),
            [-0.38, 0.14],
        );
        ring(s, CREAM, front, [u, 51.0], 0.58, 0.8, [-0.01, 0.09]);
        disc(s, CREAM, front, [u, 51.0], 0.58, 0.02);
        // Crossed sprigs in the medallion.
        for (a, b) in [([-0.32, -0.3], [0.32, 0.34]), ([0.32, -0.3], [-0.32, 0.34])] {
            bar(
                s,
                SHADOW,
                front,
                [u + a[0], 51.0 + a[1]],
                [u + b[0], 51.0 + b[1]],
                0.045,
                [0.02, 0.06],
            );
            for k in 1..5 {
                let t = k as f32 / 5.0;
                disc(
                    s,
                    SHADOW,
                    front,
                    [u + a[0] + (b[0] - a[0]) * t, 51.0 + a[1] + (b[1] - a[1]) * t + 0.05],
                    0.07,
                    0.05 + 0.004 * k as f32,
                );
            }
        }
    }
    // The pediment.
    for (y, half, out) in [([53.05, 53.18], 2.42, 0.14), ([53.18, 53.3], 2.56, 0.24)] {
        slab(s, CREAM, front, [-half, half], y, [-0.42, out]);
    }
    prism(
        s,
        ROSE,
        front,
        &[[-2.4, 53.3], [2.4, 53.3], [0.0, 54.15]],
        [-0.35, 0.05],
    );
    poly(s, STUCCO, back, &[[-2.4, 53.3], [2.4, 53.3], [0.0, 54.15]], 0.0);
    for way in [-1.0, 1.0] {
        bar(s, CREAM, front, [2.6 * way, 53.34], [0.0, 54.26], 0.17, [-0.42, 0.24]);
    }
    let p = SITE.at(0.0, 0.16);
    let turn = PI / 4.0 + SITE.0.u.to_angle();
    lathe(
        s,
        C(0xa59a80),
        p.to_array(),
        &[
            (54.1, 0.42),
            (54.42, 0.42),
            (54.44, 0.36),
            (54.52, 0.36),
            (54.54, 0.3),
            (55.5, 0.16),
            (55.62, 0.02),
        ],
        4,
        turn,
    );
    // A drop of leaves in the middle, and garlands to both sides.
    let mut dice = Dice(31);
    let mut leaf = |s: &mut Scene, u: f32, y: f32, r: f32| {
        let paint = if dice.roll() < 0.3 { SHADOW } else { CREAM };
        ink(s, paint, |b| b.tuft(front.p(u, y, 0.06), Vec3::new(r, r, r * 0.8)));
    };
    slab(s, CREAM, front, [-0.13, 0.13], [51.35, 52.9], [-0.01, 0.05]);
    for i in 0..12 {
        leaf(s, 0.0, 51.4 + 0.12 * i as f32, 0.09 + 0.012 * i as f32);
    }
    for way in [-1.0, 1.0] {
        for i in 0..18 {
            let t = i as f32 / 17.0;
            leaf(s, (0.2 + 1.7 * t) * way, 52.65 - 0.42 * (PI * t).sin(), 0.1);
        }
        for i in 0..5 {
            leaf(s, 1.92 * way, 52.6 - 0.14 * i as f32, 0.11 - 0.012 * i as f32);
        }
    }
}

/// A column, or a square pier if `flat`, from the balustrade to the arches.
fn column(s: &mut Scene, u: f32, v: f32) {
    let p = SITE.at(u, v).to_array();
    lathe(
        s,
        CREAM,
        p,
        &[
            (RAIL + 0.08, 0.2),
            (RAIL + 0.16, 0.2),
            (RAIL + 0.22, 0.165),
            (RAIL + 0.3, 0.155),
            (SPRING - 0.32, 0.135),
            (SPRING - 0.3, 0.16),
            (SPRING - 0.26, 0.135),
            (SPRING - 0.17, 0.14),
            (SPRING - 0.09, 0.2),
        ],
        16,
        0.0,
    );
    SITE.cuboid(
        s,
        CREAM,
        [u - 0.21, u + 0.21],
        [SPRING - 0.09, SPRING - 0.004],
        [v - 0.16, v + 0.21],
    );
}

/// The portico at one side: two arches on the front and one at the end, over a balustrade.
fn portico(s: &mut Scene, way: f32) {
    let both = |a: f32, b: f32| {
        let (a, b) = (a * way, b * way);
        [a.min(b), a.max(b)]
    };
    let (front, inner) = (SITE.facing(0.0), SITE.behind(0.3));
    let gaps: Vec<_> = BAYS
        .iter()
        .map(|u| Gap::new(u * way, HALF, [SPRING, SPRING + HALF], HALF))
        .collect();
    let turned: Vec<_> = gaps.iter().map(|g| Gap { u: -g.u, ..*g }).collect();
    let [a, b] = both(7.0, 11.2);
    brickwork(s, ROSE, front, [a, b], [SPRING, HIGH], 0.15, &gaps);
    brickwork(s, RUST, inner, [-b, -a], [SPRING, HIGH - 0.24], 0.15, &turned);
    // The end: an arch, and then the wall of the room behind.
    let end = if way > 0.0 { SITE.right(11.2) } else { SITE.left(-11.2) };
    let inside = if way > 0.0 { SITE.left(10.9) } else { SITE.right(-10.9) };
    let along = |v: f32| v * way;
    let side = |f: Face, turn: f32, ink: Ink, s: &mut Scene, top: f32| {
        let gap = Gap::new(along(SIDE) * turn, HALF, [SPRING, SPRING + HALF], HALF);
        let ends = [along(0.302) * turn, along(2.3) * turn];
        brickwork(
            s,
            ink,
            f,
            [ends[0].min(ends[1]), ends[0].max(ends[1])],
            [SPRING, top],
            0.15,
            &[gap],
        );
        band(s, CREAM, f, &gap.head(0.0), &gap.head(0.15), [-0.01, 0.05]);
    };
    side(end, 1.0, ROSE, s, HIGH);
    side(inside, -1.0, RUST, s, HIGH - 0.24);
    for g in &gaps {
        band(s, CREAM, front, &g.head(0.0), &g.head(0.15), [-0.01, 0.05]);
    }
    for g in &turned {
        band(s, CREAM, inner, &g.head(0.0), &g.head(0.12), [-0.01, 0.03]);
    }
    let block =
        |s: &mut Scene, ink: Ink, u: [f32; 2], y: [f32; 2], v: [f32; 2]| SITE.cuboid(s, ink, both(u[0], u[1]), y, v);
    // The foot of the walls, the pedestals, and the piers.
    block(s, C(0xb9ab96), [7.0, 11.2], [FOOT, 44.72], [0.0, 0.3]);
    block(s, C(0xb9ab96), [10.9, 11.2], [FOOT, 44.72], [0.3, 2.3]);
    block(s, CREAM, [7.0, 11.24], [44.72, PORTICO + 0.1], [-0.05, 0.3]);
    block(s, CREAM, [10.9, 11.24], [44.72, PORTICO + 0.1], [0.3, 2.3]);
    for (u, v) in [
        ([7.02, 7.1], [0.0, 0.3]),
        ([COLUMN - 0.21, COLUMN + 0.21], [-0.03, 0.33]),
        ([10.75, 11.23], [-0.03, 0.45]),
        ([10.87, 11.23], [2.15, 2.3]),
    ] {
        block(s, CREAM, u, [PORTICO + 0.1, RAIL + 0.08], v);
    }
    for (u, v) in [
        ([7.02, 7.1], [0.02, 0.3]),
        ([10.75, 11.2], [0.004, 0.45]),
        ([10.9, 11.2], [2.15, 2.296]),
    ] {
        block(s, CREAM, u, [RAIL + 0.08, SPRING], v);
        block(
            s,
            CREAM,
            [u[0] - 0.05, u[1] + 0.05],
            [SPRING - 0.14, SPRING - 0.004],
            [v[0] - 0.05, v[1] + 0.03],
        );
    }
    column(s, COLUMN * way, 0.15);
    // The balustrades, with their rails.
    for [a, b] in [[7.1, COLUMN - 0.21], [COLUMN + 0.21, 10.75]] {
        block(s, CREAM, [a, b], [RAIL - 0.06, RAIL + 0.06], [0.0, 0.29]);
        for i in 0..4 {
            let u = a + (b - a) * (i as f32 + 0.5) / 4.0;
            baluster(
                s,
                CREAM,
                SITE.at(u * way, 0.15),
                PORTICO + 0.1,
                RAIL - 0.06 - PORTICO - 0.1,
            );
        }
    }
    block(s, CREAM, [10.91, 11.2], [RAIL - 0.06, RAIL + 0.06], [0.45, 2.15]);
    for i in 0..5 {
        baluster(
            s,
            CREAM,
            SITE.at(11.05 * way, 0.62 + 0.34 * i as f32),
            PORTICO + 0.1,
            RAIL - 0.06 - PORTICO - 0.1,
        );
    }
    // Small openings under the floor, with bars.
    for u in [8.0, 10.0] {
        slab(s, BLACK, front, both(u - 0.2, u + 0.2), [44.18, 44.45], [-0.01, 0.006]);
        for i in 0..5 {
            let u = u - 0.16 + 0.08 * i as f32;
            slab(
                s,
                C(0x5b4a3a),
                front,
                both(u - 0.008, u + 0.008),
                [44.18, 44.45],
                [0.0, 0.014],
            );
        }
    }
    // A lantern hangs from the ceiling.
    let (p, top) = (SITE.at(9.1 * way, 1.5), HIGH - 0.26);
    drum(s, BLACK, p.to_array(), (top - 0.8, 0.012), (top, 0.012), 6, 0.0);
    lathe(
        s,
        BLACK,
        p.to_array(),
        &[(top - 1.24, 0.02), (top - 1.2, 0.09), (top - 1.17, 0.1)],
        6,
        0.0,
    );
    lathe(
        s,
        C(0xd6b877),
        p.to_array(),
        &[(top - 1.17, 0.09), (top - 0.9, 0.1)],
        6,
        0.0,
    );
    lathe(s, BLACK, p.to_array(), &[(top - 0.9, 0.12), (top - 0.8, 0.03)], 6, 0.0);
}

/// A rail over balusters, along a line whose floor has these heights.
fn balustrade(s: &mut Scene, line: &[[f32; 2]], y: &[f32], every: f32) {
    let place = |i: usize, up: f32| SITE.p3(line[i][0], y[i] + up, line[i][1]);
    for i in 0..line.len() - 1 {
        // Each piece is a little longer than its line, to close the bends.
        let more = |up: f32| {
            let (a, b) = (place(i, up), place(i + 1, up));
            let by = (b - a).normalize() * 0.02;
            (a - by, b + by)
        };
        for (up, size) in [(0.85, [0.27, 0.12]), (0.075, [0.23, 0.13])] {
            let (a, b) = more(up);
            beam(s, CREAM, a, b, size);
        }
        let (a, b) = (Vec2::from(line[i]), Vec2::from(line[i + 1]));
        let count = (a.distance(b) / every).round().max(1.0) as usize;
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let p = a.lerp(b, t);
            baluster(s, CREAM, SITE.at(p.x, p.y), y[i] + (y[i + 1] - y[i]) * t + 0.1, 0.7);
        }
    }
}

fn stair(s: &mut Scene) {
    let grey = C(0x8d877b);
    // The round front of the landing, with a band under its rail.
    let bow = landing()[2..].to_vec();
    for w in bow.windows(2) {
        let (f, half) = SITE.between(w[1], w[0]);
        slab(
            s,
            C(0x7f7a70),
            f,
            [-half - 0.004, half + 0.004],
            [FOOT, PORTICO - 0.14],
            [-0.1, 0.0],
        );
        slab(
            s,
            CREAM,
            f,
            [-half - 0.01, half + 0.01],
            [PORTICO - 0.14, PORTICO + 0.01],
            [-0.1, 0.06],
        );
    }
    let count = 8;
    let [near, far] = edges();
    // A place along an edge, from 0 at the landing to 1 at the foot.
    let along = |edge: &[[f32; 2]], t: f32| {
        let x = t * (edge.len() - 1) as f32;
        let i = (x as usize).min(edge.len() - 2);
        Vec2::from(edge[i]).lerp(Vec2::from(edge[i + 1]), x - i as f32)
    };
    let rise = (PORTICO - YARD) / count as f32;
    for way in [-1.0, 1.0] {
        let at = |p: Vec2, y: f32| SITE.p3(p.x * way, y, p.y);
        for i in 0..count {
            let (t0, t1) = (i as f32 / count as f32, (i + 1) as f32 / count as f32 + 0.012);
            let y = PORTICO - rise * i as f32 + 0.004;
            let [a, b, c, d] = [
                along(&near, t0),
                along(&far, t0),
                along(&far, t1.min(1.0)),
                along(&near, t1.min(1.0)),
            ];
            sheet3(
                s,
                grey,
                &[at(a, y), at(b, y), at(c, y), at(d, y)],
                at(a, y) + Vec3::Y * 500.0,
            );
            let out = (at(c, y) - at(b, y)).normalize() * 500.0;
            sheet3(
                s,
                C(0x6f6a60),
                &[at(c, y - rise), at(d, y - rise), at(d, y), at(c, y)],
                at(c, y) + out,
            );
        }
        // The sides of the flight, down to the ground.
        for (edge, other) in [(&near, &far), (&far, &near)] {
            for i in 0..edge.len() - 1 {
                let (a, b) = (Vec2::from(edge[i]), Vec2::from(edge[i + 1]));
                let sheet = [
                    at(a, FOOT),
                    at(b, FOOT),
                    at(b, fall(i + 1) + 0.02),
                    at(a, fall(i) + 0.02),
                ];
                let away = at(a, 0.0) - at(Vec2::from(other[i]), 0.0);
                sheet3(s, C(0xb5aa98), &sheet, sheet[0] + away * 500.0);
            }
        }
    }
    for (line, y) in rails() {
        let every = if y[0] == y[y.len() - 1] { 0.36 } else { 0.3 };
        balustrade(s, &line, &y, every);
    }
    for [u, v] in NEWELS.into_iter().chain([[-1.72, -1.72], [1.72, -1.72]]) {
        let foot = if u.abs() < 2.0 { PORTICO } else { FOOT };
        let top = if u.abs() < 2.0 { PORTICO + 0.95 } else { YARD + 1.08 };
        let half = if u.abs() < 2.0 { 0.17 } else { 0.24 };
        SITE.cuboid(s, CREAM, [u - half, u + half], [foot, top], [v - half, v + half]);
        SITE.cuboid(
            s,
            CREAM,
            [u - half - 0.05, u + half + 0.05],
            [top, top + 0.1],
            [v - half - 0.05, v + half + 0.05],
        );
    }
    // The pot of elephant ears by the door.
    let p = SITE.at(1.2, -0.42);
    lathe(
        s,
        M(Mat::Terracotta),
        p.to_array(),
        &[
            (PORTICO, 0.14),
            (PORTICO + 0.36, 0.2),
            (PORTICO + 0.37, 0.23),
            (PORTICO + 0.44, 0.23),
            (PORTICO + 0.42, 0.18),
        ],
        14,
        0.0,
    );
    super::inside::leaves(
        s,
        Vec3::new(p.x, PORTICO + 0.42, p.y),
        0.38,
        [Mat::FreshLeaf, Mat::DarkLeaf],
        11,
    );
}
