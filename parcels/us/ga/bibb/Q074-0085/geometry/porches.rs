//! The three porches with their iron rails, the doors, the cheeks of the steps, and the lamps on the wall in front.

use super::*;

pub const RIGHT_STEPS: f32 = 11.2;
pub const LANDING: f32 = 7.9;
/// The two lengths of the wall in front of the sunken court.
pub const COURT: [[f32; 2]; 2] = [[-14.0, -7.7], [1.7, 7.4]];
const CAPS: f32 = 12.1;
const TOP: f32 = 12.88;

/// The posts of each porch.
fn posts() -> impl Iterator<Item = [f32; 2]> {
    let v = DECKS[0][1] + 0.16;
    [
        DECKS[0][0] + 0.14,
        DECKS[0][2] - 0.14,
        DECKS[1][0] + 0.14,
        -2.15,
        DECKS[1][2] - 0.14,
        DECKS[2][0] + 0.14,
        DECKS[2][2] - 0.14,
    ]
    .into_iter()
    .map(move |u| [u, v])
}

/// The rails, each from one end to the other. They leave the heads of the steps open.
fn rails() -> [[[f32; 2]; 2]; 9] {
    let (near, wall) = (DECKS[0][1] + 0.16, HOUSE[1] - 0.02);
    let side = |u: f32| [[u, near], [u, wall]];
    let front = |a: f32, b: f32| [[a, near], [b, near]];
    let [a, b, c] = DECKS;
    [
        side(a[0] + 0.14),
        side(a[2] - 0.14),
        front(-14.5, a[2] - 0.14),
        side(b[0] + 0.14),
        side(b[2] - 0.14),
        front(-2.6, -1.65),
        side(c[0] + 0.14),
        side(c[2] - 0.14),
        front(RIGHT_STEPS + 0.9, c[2] - 0.14),
    ]
}

/// The low walls at the sides of the steps: how far across, from where to where, and the heights at both ends.
const CHEEKS: [(f32, [f32; 2], [f32; 2]); 10] = [
    (-5.05, [-4.03, -1.76], [8.1, 9.2]),
    (-2.55, [-4.03, -1.76], [8.1, 9.2]),
    (-1.65, [-4.03, -1.76], [8.1, 9.2]),
    (0.35, [-4.03, -1.76], [8.1, 9.2]),
    (-16.1, [-3.78, -1.76], [8.0, 9.2]),
    (-14.5, [-3.78, -1.76], [8.0, 9.2]),
    (RIGHT_STEPS - 0.9, [-8.8, -4.2], [6.5, LANDING + 0.4]),
    (RIGHT_STEPS + 0.9, [-8.8, -4.2], [6.5, LANDING + 0.4]),
    (RIGHT_STEPS - 0.9, [-4.2, -1.76], [LANDING + 0.1, 9.2]),
    (RIGHT_STEPS + 0.9, [-4.2, -1.76], [LANDING + 0.1, 9.2]),
];

const LAMPS: [f32; 2] = [-7.55, 1.55];

/// The pier in the wall beside the steps of 931, with a round iron medallion in it.
const PIER: [f32; 4] = [RIGHT_STEPS - 1.02, -5.3, RIGHT_STEPS - 0.78, -4.08];
const PIER_TOP: f32 = LANDING + 1.35;
/// A stone bench and two pots with palms in front of 945, and the white lattice beside its porch.
const BENCH: [f32; 4] = [-13.6, -8.45, -12.2, -8.05];
const POTS: [[f32; 2]; 2] = [[-11.4, -8.3], [-14.3, -8.6]];
const LATTICE: [[f32; 2]; 2] = [[-17.75, -1.6], [-16.45, -1.6]];

fn yard(s: &mut Scene) {
    let [u0, v0, u1, v1] = PIER;
    SITE.cuboid(s, STUCCO, [u0, u1], [FOOT, PIER_TOP], [v0, v1]);
    SITE.cuboid(
        s,
        WHITE,
        [u0 - 0.05, u1 + 0.05],
        [PIER_TOP, PIER_TOP + 0.08],
        [v0 - 0.05, v1 + 0.05],
    );
    for (f, way) in [(SITE.left(u0), -1.0), (SITE.right(u1), 1.0)] {
        let at = [(v0 + v1) / 2.0 * way, PIER_TOP - 0.45];
        disc(s, C(0x8a5a50), f, at, 0.21, 0.004);
        ring(s, C(0x1d2021), f, at, 0.17, 0.23, [0.0, 0.03]);
        for i in 0..4 {
            let turn = i as f32 * std::f32::consts::FRAC_PI_4;
            let by = [0.18 * turn.cos(), 0.18 * turn.sin()];
            bar(
                s,
                C(0x1d2021),
                f,
                [at[0] - by[0], at[1] - by[1]],
                [at[0] + by[0], at[1] + by[1]],
                0.02,
                [0.004, 0.02],
            );
        }
    }
    let ground = |u: f32, v: f32| map::ground(SITE.at(u, v));
    let [u0, v0, u1, v1] = BENCH;
    let y = ground((u0 + u1) / 2.0, v0);
    SITE.cuboid(s, M(Mat::Stone), [u0, u1], [y + 0.38, y + 0.47], [v0, v1]);
    for u in [u0 + 0.2, u1 - 0.36] {
        SITE.cuboid(
            s,
            M(Mat::Stone),
            [u, u + 0.16],
            [y - 0.05, y + 0.38],
            [v0 + 0.05, v1 - 0.05],
        );
    }
    for [u, v] in POTS {
        let y = ground(u, v);
        drum(
            s,
            M(Mat::Terracotta),
            SITE.at(u, v).into(),
            (y - 0.03, 0.17),
            (y + 0.42, 0.25),
            12,
            0.0,
        );
        s.mat(Mat::FreshLeaf)
            .tuft(up(SITE.at(u, v), y + 0.62), Vec3::new(0.38, 0.3, 0.38));
    }
    // Thin white laths, crossed, in a frame.
    let ([a, v], [b, _]) = (LATTICE[0], LATTICE[1]);
    let low = ground((a + b) / 2.0, v) + 0.25;
    let high = FLOOR + 0.9;
    for y in [low, high - 0.07] {
        SITE.cuboid(s, WHITE, [a, b], [y, y + 0.07], [v - 0.03, v + 0.03]);
    }
    for u in [a, b - 0.07] {
        SITE.cuboid(
            s,
            WHITE,
            [u, u + 0.07],
            [low - 0.3, high + 0.05],
            [v - 0.035, v + 0.035],
        );
    }
    for f in [SITE.facing(v), SITE.behind(v)] {
        let way = if (f.out - SITE.facing(v).out).length() < 0.01 {
            1.0
        } else {
            -1.0
        };
        let tall = high - low;
        for i in 0..12 {
            let along = i as f32 / 11.0;
            let (u, y) = (a + (b - a) * along, low + tall * along);
            bar(
                s,
                WHITE,
                f,
                [u * way, low],
                [b * way, low + tall * (1.0 - along)],
                0.03,
                [0.002, 0.012],
            );
            bar(
                s,
                WHITE,
                f,
                [a * way, y],
                [(a + (b - a) * (1.0 - along)) * way, high],
                0.03,
                [0.002, 0.012],
            );
            bar(
                s,
                SHADE,
                f,
                [u * way, high],
                [b * way, low + tall * along],
                0.03,
                [0.014, 0.022],
            );
            bar(s, SHADE, f, [a * way, y], [u * way, low], 0.03, [0.014, 0.022]);
        }
    }
}

pub fn draw(s: &mut Scene) {
    for p in posts() {
        pillar(s, &PAINT, &SITE, p, [FLOOR, CAPS], 0.075);
    }
    for [a, b] in rails() {
        iron_rail(s, &SITE, &[[a[0], FLOOR, a[1]], [b[0], FLOOR, b[1]]]);
    }
    for (u, [near, far], [low, high]) in CHEEKS {
        let f = SITE.right(u);
        let shape = [[near, FOOT], [far, FOOT], [far, high], [near, low]];
        let paint = if u < -14.0 { M(Mat::Ivy) } else { STUCCO };
        prism(s, paint, f, &shape, [-0.09, 0.09]);
        poly(
            s,
            paint,
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            },
            &shape.map(|[u, v]| [-u, v]),
            0.09,
        );
    }
    yard(s);
    for u in outside::BACK_DOORS {
        for by in [-0.72, 0.72] {
            let (v, foot) = (LOW[3], map::ground(SITE.at(u, LOW[3] + 4.2)));
            iron_rail(
                s,
                &SITE,
                &[
                    [u + by, FLOOR, v + 0.06],
                    [u + by, FLOOR, v + 1.4],
                    [u + by, foot, v + 4.2],
                ],
            );
        }
    }
    for (i, deck) in DECKS.into_iter().enumerate() {
        roof(s, deck, [C(0x8f9694), C(0x4a4e51), C(0xa5523f)][i]);
    }
    for i in [5, 6, 11] {
        door(s, bay(i));
    }
    for u in LAMPS {
        SITE.cuboid(s, M(Mat::Concrete), [u - 0.17, u + 0.17], [FOOT, 8.15], [-5.17, -4.83]);
        SITE.cuboid(s, C(0x1d2021), [u - 0.03, u + 0.03], [8.15, 9.05], [-5.03, -4.97]);
        lantern(s, SITE.p3(u, 9.05, -5.0), 9.45);
    }
}

fn roof(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], paint: Ink) {
    let back = v1 - 0.01;
    SITE.cuboid(s, WHITE, [u0 + 0.05, u1 - 0.05], [CAPS, 12.45], [v0 + 0.05, back]);
    for (more, y) in [(0.12, [12.45, 12.52]), (0.24, [12.52, 12.6]), (0.32, [12.6, 12.7])] {
        SITE.cuboid(
            s,
            if more < 0.2 { SHADE } else { WHITE },
            [u0 - more, u1 + more],
            y,
            [v0 - more, back],
        );
    }
    let (a, b) = ([u0 - 0.32, 12.7, v0 - 0.32], [u1 + 0.32, 12.7, v0 - 0.32]);
    let (c, d) = ([u1 - 0.1, TOP, -0.2], [u0 + 0.1, TOP, -0.2]);
    SITE.slope(s, [paint, WHITE], &[a, b, c, d]);
    SITE.slope(s, [paint, WHITE], &[b, [b[0], 12.7, -0.2], c]);
    SITE.slope(s, [paint, WHITE], &[[a[0], 12.7, -0.2], a, d]);
    // Cut brackets under the beam at each side of the front posts.
    let f = SITE.facing(v0 + 0.16);
    for [u, _] in posts().filter(|p| p[0] > u0 && p[0] < u1) {
        for way in [-1.0, 1.0] {
            let tip = u + way * 0.42;
            if tip > u0 && tip < u1 {
                let shape = [
                    [u + way * 0.08, CAPS],
                    [tip, CAPS],
                    [u + way * 0.24, CAPS - 0.1],
                    [u + way * 0.14, CAPS - 0.32],
                    [u + way * 0.08, CAPS - 0.36],
                ];
                poly(s, WHITE, f, &shape, 0.02);
                poly(
                    s,
                    WHITE,
                    Face {
                        right: -f.right,
                        out: -f.out,
                        ..f
                    },
                    &shape.map(|[u, v]| [-u, v]),
                    0.02,
                );
            }
        }
    }
}

/// A door of four panels, with narrow panes at its sides and over it.
fn door(s: &mut Scene, u: f32) {
    let f = SITE.facing(HOUSE[1]);
    slab(s, WHITE, f, [u - 0.88, u + 0.88], [FLOOR, 11.95], [0.0, 0.05]);
    leaf(
        s,
        f.moved(0.0, 0.0, 0.05),
        [u, 0.47],
        [FLOOR, 11.35],
        [C(0x262b2a), C(0xb9b4a8)],
    );
    for way in [-1.0, 1.0] {
        let x = u + way * 0.68;
        panel(s, M(Mat::LitWindow), f, [x - 0.12, x + 0.12], [9.85, 11.35], 0.06);
        panel(s, M(Mat::LitWindow), f, [x - 0.12, x + 0.12], [11.5, 11.8], 0.06);
    }
    panel(s, M(Mat::LitWindow), f, [u - 0.45, u + 0.45], [11.5, 11.8], 0.06);
}
