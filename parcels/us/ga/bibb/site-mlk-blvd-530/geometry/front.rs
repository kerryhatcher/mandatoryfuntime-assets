//! The outer walls: four fronts on the boulevard, the brick sides, and the back with its mural.

use super::{
    panels::{Hole, Pane, Run, Skin, Way},
    *,
};

const PALE: u32 = 0xb9b5aa;
const GREY: u32 = 0x5e6167;
const WHITE: u32 = 0xc9c6bc;
const BLUE: u32 = 0x27313f;
const TRIM: Ink = C(0xcfcabd);

/// The arched windows: middle, half width, sill, and where the arch springs.
const TWINS: [[f32; 4]; 2] = [[2.35, 0.62, 1.55, 4.2], [5.95, 0.62, 1.55, 4.2]];
const GREAT: [f32; 4] = [4.0, 1.45, -4.3, -1.95];
const SMALL: [f32; 4] = [25.15, 0.45, 1.5, 2.85];
const BACK: [[f32; 4]; 2] = [[11.3, 0.55, 1.6, 2.7], [18.3, 0.55, 1.6, 2.7]];

/// The porch of number 530, and the doors in the outer walls, from and to along them.
pub const PORCH: [f32; 2] = [5.05, 7.9];
pub const DOOR_548: [f32; 2] = [31.0, 32.1];
pub const SIDE_DOOR: [f32; 2] = [19.6, 20.7];
const HEAD: f32 = F1 + 2.25;

fn sash(u: f32, half: f32, y: [f32; 2]) -> Hole {
    Hole {
        at: [u - half, u + half],
        y,
        pane: Pane::Slim,
    }
}

fn arched([u, half, foot, spring]: [f32; 4], panes: usize) -> Hole {
    Hole {
        at: [u - half, u + half],
        y: [foot, spring + half],
        pane: Pane::Shop(panes),
    }
}

fn shop(at: [f32; 2], y: [f32; 2], panes: usize) -> Hole {
    Hole {
        at,
        y,
        pane: Pane::Shop(panes),
    }
}

fn runs() -> Vec<Run> {
    let west = |span, y, skin, holes| Run {
        way: Way::West,
        face: 0.0,
        span,
        y,
        skin,
        holes,
    };
    let upper = [1.35, 3.2];
    let door = |at| Hole {
        at,
        y: [F1 - 0.06, HEAD],
        pane: Pane::Doors,
    };
    vec![
        west(
            [0.0, NORTH],
            [FOOT, 0.45],
            Skin::Paint(BLUE),
            vec![
                shop([0.75, 4.75], [-3.95, -0.4], 3),
                Hole {
                    at: PORCH,
                    y: [F1 - 0.06, -0.4],
                    pane: Pane::Doors,
                },
            ],
        ),
        west(
            [0.0, NORTH],
            [0.45, 7.75],
            Skin::Paint(PALE),
            TWINS.iter().map(|&w| arched(w, 2)).collect(),
        ),
        west(
            [NORTH, MIDDLE],
            [FOOT, 0.15],
            Skin::Paint(WHITE),
            vec![shop([18.5, 19.7], [-2.1, -0.1], 1)],
        ),
        west(
            [NORTH, MIDDLE],
            [0.15, 5.5],
            Skin::Paint(GREY),
            [9.8, 10.8, 13.7, 14.7, 17.5, 18.5, 20.9]
                .iter()
                .map(|&u| sash(u, 0.42, [1.45, 3.75]))
                .collect(),
        ),
        west(
            [MIDDLE, SOUTH],
            [FOOT, 0.3],
            Skin::Paint(BLUE),
            vec![
                shop([22.6, 24.3], [-3.85, -0.5], 2),
                shop([24.6, 25.9], [-3.85, -0.5], 1),
                shop([26.2, 27.9], [-3.85, -0.5], 2),
            ],
        ),
        west(
            [MIDDLE, SOUTH],
            [0.3, 5.1],
            Skin::Paint(PALE),
            vec![sash(23.25, 0.48, upper), arched(SMALL, 1), sash(27.05, 0.48, upper)],
        ),
        west(
            [SOUTH, LONG],
            [FOOT, 0.3],
            Skin::Paint(BLUE),
            vec![
                shop([28.9, 30.5], [-3.85, -1.75], 1),
                shop([28.9, 30.5], [-1.65, -0.5], 1),
                door(DOOR_548),
                shop([32.1, 32.55], [F1 + 0.1, HEAD], 1),
                shop([31.0, 32.55], [HEAD + 0.1, -0.5], 1),
                shop([32.9, 34.5], [-3.85, -1.75], 1),
                shop([32.9, 34.5], [-1.65, -0.5], 1),
                shop([34.8, 36.45], [-3.85, -1.75], 1),
                shop([34.8, 36.45], [-1.65, -0.5], 1),
            ],
        ),
        west(
            [SOUTH, LONG],
            [0.3, 5.1],
            Skin::Paint(PALE),
            [29.6, 31.55, 33.5, 35.45]
                .iter()
                .map(|&u| sash(u, 0.44, upper))
                .collect(),
        ),
        // The brick sides and backs.
        Run {
            way: Way::North,
            face: 0.0,
            span: [0.0, SHORT],
            y: [FOOT, 7.55],
            skin: Skin::Red,
            holes: vec![],
        },
        Run {
            way: Way::South,
            face: NORTH,
            span: [0.0, SHORT],
            y: [4.95, 7.55],
            skin: Skin::Red,
            holes: vec![],
        },
        Run {
            way: Way::East,
            face: SHORT,
            span: [0.0, NORTH],
            y: [FOOT, 7.4],
            skin: Skin::Red,
            holes: vec![arched(GREAT, 5), sash(1.7, 0.5, [1.7, 3.7]), sash(6.3, 0.5, [1.7, 3.7])],
        },
        Run {
            way: Way::North,
            face: NORTH,
            span: [SHORT, DEEP],
            y: [FOOT, 6.1],
            skin: Skin::Red,
            holes: vec![],
        },
        Run {
            way: Way::East,
            face: DEEP,
            span: [NORTH, SOUTH],
            y: [FOOT, 5.95],
            skin: Skin::Red,
            holes: BACK.iter().map(|&w| arched(w, 2)).collect(),
        },
        Run {
            way: Way::East,
            face: DEEP,
            span: [SOUTH, LONG],
            y: [FOOT, 5.0],
            skin: Skin::Red,
            holes: vec![sash(34.4, 0.5, [1.6, 3.2])],
        },
        Run {
            way: Way::South,
            face: LONG,
            span: [0.0, DEEP],
            y: [FOOT, 4.9],
            skin: Skin::Red,
            holes: [2.0, 5.7, 9.2, 13.0, 16.6, 20.4, 25.0]
                .iter()
                .map(|&v| sash(v, 0.45, [1.5, 3.2]))
                .chain([
                    door(SIDE_DOOR),
                    sash(23.6, 0.5, [-3.6, -1.7]),
                    sash(25.8, 0.5, [-3.6, -1.7]),
                ])
                .collect(),
        },
    ]
}

pub fn build(m: &mut Model) {
    panels::build(&SITE, m, &runs(), [-1.0; 2]);
    for (u, v) in [(6.4, 0.6), (31.6, -0.9)] {
        m.light(SITE.at(u, v), -1.1, 40_000.0, 8.0);
    }
    m.light(SITE.at(LONG + 0.9, 20.2), -1.6, 35_000.0, 8.0);
}

/// The wall in the corners over an arched window, outside and inside.
fn corners(s: &mut Scene, [u, half, _, spring]: [f32; 4], out: Face, inside: Face, paint: Ink) {
    let top = spring + half;
    for (f, sign, ink, d) in [
        (out, 1.0, paint, [-0.2, 0.05]),
        (inside, -1.0, M(Mat::Trim), [-0.05, 0.004]),
    ] {
        // The lining inside is a little behind the edge of the wall, as both would flicker in one plane.
        let wide = if sign < 0.0 { half + 0.003 } else { half };
        for pair in arch(sign * u, wide, spring, half, 14).windows(2) {
            let ([a, p], [b, q]) = (pair[0], pair[1]);
            if (a - b).abs() > 0.002 {
                prism(s, ink, f, &[[a, p], [b, q], [b, top], [a, top]], d);
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    panels::draw(&SITE, s, &runs(), 0.0);
    let (f, inside) = (SITE.facing(0.0), SITE.behind(0.2));
    let hood = |s: &mut Scene, f: Face, w: [f32; 4], side: f32, ink: Ink| {
        let [u, half, foot, spring] = w;
        band(
            s,
            ink,
            f,
            &arch(side * u, half, spring, half, 14),
            &arch(side * u, half + 0.18, spring, half + 0.18, 14),
            [0.05, 0.13],
        );
        for d in [-1.0, 1.0] {
            let a = side * u + d * (half + 0.09);
            slab(s, ink, f, [a - 0.09, a + 0.09], [foot, spring], [0.05, 0.13]);
        }
        slab(
            s,
            ink,
            f,
            [side * u - half - 0.25, side * u + half + 0.25],
            [foot - 0.14, foot],
            [0.05, 0.18],
        );
    };
    for w in TWINS.into_iter().chain([SMALL]) {
        corners(s, w, f, inside, C(PALE));
        hood(s, f, w, 1.0, TRIM);
    }
    let (back, within) = (SITE.behind(DEEP), SITE.facing(DEEP - 0.2));
    for w in BACK {
        let turned = |[u, h, a, b]: [f32; 4]| [-u, h, a, b];
        corners(s, turned(w), back, within, M(Mat::RedBrick));
        hood(s, back, w, -1.0, C(0x6b3127));
    }
    let (court, lobby) = (SITE.behind(SHORT), SITE.facing(SHORT - 0.2));
    corners(s, [-GREAT[0], GREAT[1], GREAT[2], GREAT[3]], court, lobby, C(0xd5d3cd));
    // The bars across the great window.
    for y in [-3.4, -2.65, -1.9, -1.2] {
        slab(
            s,
            C(0x22262b),
            court,
            [-GREAT[0] - 1.4, -GREAT[0] + 1.4],
            [y - 0.02, y + 0.02],
            [-0.08, -0.05],
        );
    }
    number_530(s, f);
    number_536(s, f);
    number_540_and_548(s, f);
    // Sills and heads of the sashes.
    for run in runs() {
        for h in run.holes.iter().filter(|h| h.pane == Pane::Slim) {
            let paint = if run.skin == Skin::Red { C(0x8a8378) } else { TRIM };
            let [a, b] = [h.at[0] - 0.08, h.at[1] + 0.08];
            for y in [[h.y[0] - 0.12, h.y[0] - 0.005], [h.y[1] + 0.005, h.y[1] + 0.14]] {
                run.cuboid(&SITE, s, paint, [a, b], y, [0.055, 0.13]);
            }
        }
    }
    mural(s, court, [-NORTH + 0.06, -0.06], [-4.95, 0.2]);
    mural(s, SITE.left(NORTH), [-DEEP + 0.02, -SHORT - 0.1], [-5.7, 0.2]);
    mural(s, back, [-LONG + 0.02, -NORTH - 0.02], [-5.9, 0.2]);
}

fn number_530(s: &mut Scene, f: Face) {
    let line = C(0xa8a499);
    // A cornice between the storeys, panels, a round vent, and corbels under the top.
    slab(s, TRIM, f, [0.0, NORTH], [0.42, 0.66], [0.05, 0.28]);
    slab(s, TRIM, f, [0.0, NORTH], [7.62, 7.82], [0.0, 0.2]);
    ring(s, TRIM, f, [4.15, 5.95], 0.36, 0.52, [0.05, 0.13]);
    disc(s, C(0x20252b), f, [4.15, 5.95], 0.36, 0.07);
    for u in [[0.8, 3.2], [5.1, 7.4]] {
        slab(s, line, f, u, [5.65, 6.1], [0.05, 0.09]);
    }
    slab(s, line, f, [3.0, 5.3], [6.85, 7.2], [0.05, 0.1]);
    slab(s, line, f, [3.6, 4.7], [4.85, 5.05], [0.05, 0.1]);
    for i in 0..22 {
        let u = 0.45 + 0.35 * i as f32;
        if !(2.85..5.45).contains(&u) {
            slab(s, line, f, [u - 0.08, u + 0.08], [6.75, 7.15], [0.05, 0.14]);
        }
    }
    for u in [0.06, NORTH - 0.24] {
        slab(s, TRIM, f, [u, u + 0.18], [0.7, 7.6], [0.05, 0.14]);
    }
    s.letters(Mat::Trim, "530", f.p(6.5, -0.2, 0.06), f.right, f.out, 0.03);
}

fn number_536(s: &mut Scene, f: Face) {
    // Piers on the blind ground floor, a pale cornice, and a dark parapet with two low gables.
    for u in [8.3, 15.0, 21.6] {
        slab(s, C(0x9c9384), f, [u, u + 0.3], [-4.7, 0.1], [0.05, 0.14]);
        slab(s, C(0x857b6c), f, [u - 0.05, u + 0.35], [-4.75, -4.1], [0.05, 0.2]);
    }
    slab(s, C(0x7a7d82), f, [NORTH, MIDDLE], [0.02, 0.28], [0.052, 0.13]);
    slab(s, C(0xcdbf9f), f, [NORTH, MIDDLE], [4.72, 5.12], [0.05, 0.18]);
    slab(s, C(0xd8ccb0), f, [NORTH, MIDDLE], [5.12, 5.3], [0.05, 0.4]);
    let dark = C(0x54565b);
    let top = [
        [NORTH, 5.4],
        [MIDDLE, 5.4],
        [MIDDLE, 6.25],
        [21.3, 6.25],
        [21.3, 6.5],
        [19.9, 6.5],
        [17.9, 7.0],
        [16.0, 6.5],
        [15.7, 6.5],
        [15.7, 6.25],
        [14.5, 6.25],
        [14.5, 6.5],
        [14.1, 6.5],
        [11.9, 7.1],
        [9.8, 6.5],
        [9.0, 6.5],
        [9.0, 6.25],
        [NORTH, 6.25],
    ];
    // It is drawn in upright strips, for it is not convex.
    let mut cuts: Vec<f32> = top.iter().map(|p| p[0]).collect();
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let height = |u: f32| match u {
        u if (9.8..11.9).contains(&u) => 6.5 + 0.6 * (u - 9.8) / 2.1,
        u if (11.9..14.1).contains(&u) => 7.1 - 0.6 * (u - 11.9) / 2.2,
        u if (16.0..17.9).contains(&u) => 6.5 + 0.5 * (u - 16.0) / 1.9,
        u if (17.9..19.9).contains(&u) => 7.0 - 0.5 * (u - 17.9) / 2.0,
        u if (9.0..14.5).contains(&u) || (15.7..21.3).contains(&u) => 6.5,
        _ => 6.25,
    };
    for pair in cuts.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let (p, q) = (height(a + 0.001), height(b - 0.001));
        for f in [f, SITE.behind(0.28)] {
            let sign = if f.out == SITE.facing(0.0).out { 1.0 } else { -1.0 };
            poly(
                s,
                dark,
                f,
                &[[sign * a, 5.3], [sign * b, 5.3], [sign * b, q], [sign * a, p]],
                0.02,
            );
        }
        let at = |u: f32, y: f32, v: f32| SITE.p3(u, y, v);
        quad(
            s,
            TRIM,
            [
                at(a, p + 0.03, -0.06),
                at(b, q + 0.03, -0.06),
                at(b, q + 0.03, 0.34),
                at(a, p + 0.03, 0.34),
            ],
            Vec3::Y,
        );
        for (v, out) in [(-0.06, -SITE.0.v), (0.34, SITE.0.v)] {
            quad(
                s,
                TRIM,
                [
                    at(a, p - 0.05, v),
                    at(b, q - 0.05, v),
                    at(b, q + 0.03, v),
                    at(a, p + 0.03, v),
                ],
                Vec3::new(out.x, 0.0, out.y),
            );
        }
    }
    // A plain sign by the lobby, a call box, and a round plaque.
    slab(s, C(0xe3e1da), f, [9.0, 11.6], [-2.6, -1.4], [0.05, 0.1]);
    s.letters(
        Mat::Charcoal,
        "MERCER MUSIC",
        f.p(10.3, -1.78, 0.105),
        f.right,
        f.out,
        0.027,
    );
    s.letters(
        Mat::Charcoal,
        "AT CAPRICORN",
        f.p(10.3, -2.2, 0.105),
        f.right,
        f.out,
        0.027,
    );
    disc(s, C(0x23332f), f, [15.15, -2.4], 0.28, 0.17);
    ring(s, C(0xb9bdb8), f, [15.15, -2.4], 0.25, 0.3, [0.14, 0.185]);
}

fn number_540_and_548(s: &mut Scene, f: Face) {
    slab(s, TRIM, f, [MIDDLE, LONG], [0.18, 0.42], [0.052, 0.3]);
    slab(s, TRIM, f, [MIDDLE, LONG], [4.98, 5.18], [0.0, 0.24]);
    let count = 40;
    for i in 0..count {
        let u = MIDDLE + 0.2 + (LONG - MIDDLE - 0.4) * i as f32 / (count - 1) as f32;
        slab(s, C(0xa8a499), f, [u - 0.08, u + 0.08], [4.35, 4.7], [0.05, 0.15]);
    }
    slab(s, C(0xa8a499), f, [MIDDLE, LONG], [4.7, 4.84], [0.05, 0.16]);
    for u in [MIDDLE + 0.02, SOUTH - 0.1, LONG - 0.24] {
        slab(s, TRIM, f, [u, u + 0.2], [0.45, 4.95], [0.05, 0.12]);
    }
    // A curved crest over number 548.
    let middle = 32.6;
    let crest = arch(middle, 1.1, 5.35, 0.55, 12);
    let mut shape = vec![[middle - 1.5, 5.15], [middle + 1.5, 5.15], [middle + 1.5, 5.35]];
    shape.extend(crest.iter().rev());
    shape.push([middle - 1.5, 5.35]);
    prism(s, C(PALE), f, &shape, [-0.25, 0.02]);
    let behind: Vec<_> = shape.iter().map(|&[u, y]| [-u, y]).collect();
    poly(s, C(PALE), SITE.behind(0.25), &behind, 0.0);
    s.letters(Mat::Trim, "548", f.p(31.75, -1.2, 0.03), f.right, f.out, 0.035);
}

/// Black bars in steps on a white ground: like the mural there, but our own.
fn mural(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    let half = 0.3;
    let clear = |u: f32, y: f32| {
        // Nothing is painted over the great window or a stair's window.
        !(f.out == SITE.behind(SHORT).out
            && a > -NORTH
            && (u + GREAT[0]).abs() < GREAT[1] + 0.35
            && y < GREAT[3] + GREAT[1] + 0.35)
    };
    let (across, up) = (((b - a) / half) as i32, ((high - low) / half) as i32);
    if a > -NORTH {
        let (l, r) = (-GREAT[0] - GREAT[1], -GREAT[0] + GREAT[1]);
        for (u, y) in [
            ([a, l], [low, high]),
            ([r, b], [low, high]),
            ([l, r], [GREAT[3] + GREAT[1], high]),
        ] {
            slab(s, C(0xd5d3cd), f, u, y, [0.052, 0.075]);
        }
    } else {
        slab(s, C(0xd5d3cd), f, [a, b], [low, high], [0.052, 0.075]);
    }
    for i in 1..across {
        for j in 1..up {
            let (p, q) = ((i + j) / 2, (i - j + 400) / 2);
            let lot = |x: i32, y: i32| ((x as f32 * 12.989 + y as f32 * 78.233).sin() * 43758.547).rem_euclid(1.0);
            let black = if (p / 2 + q / 3) % 2 == 0 {
                lot(p / 4, q) > 0.45
            } else {
                lot(p, q / 4 + 90) > 0.5
            };
            let (u, y) = (a + half * i as f32, low + half * j as f32);
            if (i + j) % 2 == 0 && black && clear(u, y) {
                poly(
                    s,
                    C(0x17181b),
                    f,
                    &[[u - half, y], [u, y - half], [u + half, y], [u, y + half]],
                    0.092,
                );
            }
        }
    }
}
