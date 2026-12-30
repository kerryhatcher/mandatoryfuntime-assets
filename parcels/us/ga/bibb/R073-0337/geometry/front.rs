//! The front on Poplar Street.

use super::*;

const STEEL: Coat = Coat {
    post: C(0xb3b8ba),
    frame: C(0xb3b8ba),
    field: GLASS,
    line: GLASS,
    rim: C(0xb3b8ba),
    glass: GLASS,
};
const GLASS: Ink = C(0x262d35);
const RED: Ink = C(0x4b1f2b);
/// The middle of the front, and the entrance under the arch: half its width.
const MIDDLE: f32 = 19.36;
const HALF: f32 = 2.13;
const SET: f32 = -0.14;
/// The glass fronts of the four shops, and the head of all doors.
const SHOPFRONTS: [[f32; 2]; 4] = [[4.45, 7.95], [10.0, 13.55], [25.2, 28.75], [31.0, 34.5]];
const HEAD: f32 = -2.95;
/// The two ways in: from and to.
pub const WAYS: [[f32; 2]; 2] = [[10.83, 12.73], [18.41, 20.31]];
/// The openings of the deck above, on both sides of the middle one.
const OPENINGS: [f32; 10] = [2.6, 5.4, 7.75, 10.88, 13.22, 25.5, 27.85, 30.95, 33.3, 36.1];

pub fn doors() -> Vec<Door> {
    let door = |id, hinge: f32, along: f32| Door {
        id,
        label: "Serenity",
        hinge: SITE.p3(hinge, FLOOR, 0.2),
        along: turn(Vec2::new(along, 0.0)),
        into: turn(Vec2::Y),
        width: 0.93,
        height: 2.08,
        mat: Mat::Steel,
        panes: 1,
        open: false,
    };
    let [[a, b], [c, d]] = WAYS;
    vec![
        door("serenity_lounge_l", a, 1.0),
        door("serenity_lounge_r", b, -1.0),
        door("serenity_front_l", c, 1.0),
        door("serenity_front_r", d, -1.0),
    ]
}

pub fn build(m: &mut Model) {
    for door in doors() {
        m.stops(&door, false);
    }
    // The canopy bulges out over the pavement.
    let curve: Vec<_> = (0..=12)
        .map(|i| {
            let a = i as f32 / 12.0 * 2.0 - 1.0;
            SITE.at(MIDDLE + a * 2.45, -1.25 * (1.0 - a * a) - 0.05).into()
        })
        .chain([
            SITE.at(MIDDLE + 2.45, -0.02).into(),
            SITE.at(MIDDLE - 2.45, -0.02).into(),
        ])
        .collect();
    m.show(Mat::Cream, curve, -1.93, -1.5);
    m.light(SITE.at(MIDDLE, -1.6), -2.2, 40_000.0, 8.0);
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let arch_way = Gap::new(MIDDLE, HALF, [FOOT + 0.02, 0.48], HALF);
    let upper: Vec<Gap> = OPENINGS.iter().map(|&u| Gap::new(u, 0.54, [2.13, 4.17], 0.0)).collect();
    let great = Gap::new(MIDDLE - 0.02, 0.9, [2.1, 4.33], 0.2);
    let shops = SHOPFRONTS.map(|[a, b]| Gap::new((a + b) / 2.0, (b - a) / 2.0, [FOOT + 0.02, -1.96], 0.0));
    let all: Vec<Gap> = upper.iter().copied().chain([great, arch_way]).chain(shops).collect();
    brickwork(s, BRICK, f, [0.0, EAST], [FOOT, 6.02], 0.3, &all);
    // Tan stone: three bands, lintels with keys, and panels over the shops.
    slab(s, TAN, f, [-0.03, EAST + 0.03], [5.12, 5.46], [0.0, 0.07]);
    slab(s, TAN, f, [-0.03, EAST + 0.03], [1.51, 1.81], [0.0, 0.05]);
    for i in 0..48 {
        // The joints of the bands.
        let u = 0.4 + 0.8 * i as f32;
        for (y, d) in [([5.13, 5.45], 0.072), ([1.52, 1.8], 0.052)] {
            slab(s, C(0x95855f), f, [u - 0.006, u + 0.006], y, [d - 0.01, d + 0.004]);
        }
    }
    for w in &upper {
        slab(s, TAN, f, [w.u - 0.72, w.u + 0.72], [4.18, 4.36], [0.0, 0.05]);
        prism(
            s,
            TAN,
            f,
            &[
                [w.u - 0.1, 4.18],
                [w.u + 0.1, 4.18],
                [w.u + 0.16, 4.44],
                [w.u - 0.16, 4.44],
            ],
            [0.0, 0.075],
        );
        grille(s, f, [w.u - 0.54, w.u + 0.54]);
    }
    poly(
        s,
        C(0x59605c),
        f,
        &[
            [great.u - 0.9, 2.1],
            [great.u + 0.9, 2.1],
            [great.u + 0.9, 4.13],
            [great.u, 4.33],
            [great.u - 0.9, 4.13],
        ],
        -0.2,
    );
    grille(s, f, [great.u - 0.9, great.u + 0.9]);
    hood(s, DARK_BRICK, f, &great, 0.14, 0.0, 0.03);
    for [a, b] in [[4.7, 7.9], [30.8, 34.0], [25.3, 28.5]] {
        slab(s, TAN, f, [a, b], [0.2, 1.0], [0.0, 0.04]);
        slab(s, C(0x95855f), f, [a + 0.35, b - 0.35], [0.38, 0.82], [0.04, 0.046]);
        slab(s, TAN, f, [a + 0.38, b - 0.38], [0.41, 0.79], [0.04, 0.056]);
    }
    pilasters(s, f);
    gable_top(s, f);
    banner(s, f);
    for i in 0..4 {
        shop(s, f, i);
    }
    for [a, b] in [[3.1, 8.65], [8.8, 14.35], [24.35, 29.9], [30.05, 35.6]] {
        awning(s, f, [a, b]);
    }
    entrance(s, f, &arch_way);
    // Goose-neck lamps.
    for u in [6.1, 11.9, 17.6, 21.1, 26.9, 32.5] {
        slab(s, C(0x2a2d30), f, [u - 0.02, u + 0.02], [4.95, 4.99], [0.0, 0.5]);
        let p = f.p(u, 0.0, 0.5);
        lathe(
            s,
            C(0x2a2d30),
            [p.x, p.z],
            &[(4.76, 0.23), (4.84, 0.17), (4.92, 0.05), (5.0, 0.03)],
            10,
            0.0,
        );
    }
}

/// The cream rail in an opening of the deck.
fn grille(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    for y in [2.2, 2.86] {
        slab(s, CREAM, f, [a, b], [y - 0.03, y + 0.03], [-0.13, -0.07]);
    }
    let count = ((b - a) / 0.12) as usize;
    for i in 1..count {
        let u = a + (b - a) * i as f32 / count as f32;
        slab(s, CREAM, f, [u - 0.017, u + 0.017], [2.23, 2.83], [-0.12, -0.08]);
    }
}

/// Flat piers of brick between the bays, with a toothed course between them under the upper band.
fn pilasters(s: &mut Scene, f: Face) {
    let piers = [0.35, 3.4, 9.2, 14.75, 24.0, 29.55, 35.2, 38.25];
    for u in piers {
        for y in [[FOOT, 1.5], [1.82, 5.11]] {
            slab(s, BRICK, f, [u - 0.33, u + 0.33], y, [0.0, 0.045]);
        }
    }
    for w in piers.windows(2) {
        let (a, b) = (w[0] + 0.4, w[1] - 0.4);
        slab(s, DARK_BRICK, f, [a, b], [5.0, 5.1], [0.0, 0.035]);
        let count = ((b - a) / 0.3) as usize;
        for i in 0..=count {
            let u = a + 0.05 + (b - a - 0.1) * i as f32 / count as f32;
            slab(s, DARK_BRICK, f, [u - 0.05, u + 0.05], [4.88, 5.0], [0.0, 0.03]);
        }
    }
}

fn gable_top(s: &mut Scene, f: Face) {
    let (a, b, peak) = (14.65, 24.2, [19.42, 7.9]);
    let shape = [[a, 6.02], [b, 6.02], [b, 6.05], [peak[0], 7.62], [a, 6.05]];
    prism(s, BRICK, f, &shape, [-0.3, 0.0]);
    poly(s, BRICK, SITE.behind(0.3), &shape.map(|[u, y]| [-u, y]), 0.0);
    for u in [[-0.05, a], [b, EAST + 0.05]] {
        slab(s, TAN, f, u, [6.02, 6.25], [-0.34, 0.06]);
        slab(s, C(0xd8d3c4), f, u, [6.25, 6.33], [-0.36, 0.1]);
    }
    for [from, to] in [[[a, 6.15], [peak[0], 7.72]], [[peak[0], 7.72], [b, 6.15]]] {
        bar(s, TAN, f, from, to, 0.24, [-0.34, 0.06]);
        bar(
            s,
            C(0xd8d3c4),
            f,
            [from[0], from[1] + 0.16],
            [to[0], to[1] + 0.16],
            0.08,
            [-0.36, 0.1],
        );
    }
    s.letters(Mat::Trim, "475", f.p(19.42, 6.62, 0.02), f.right, f.out, 0.05);
}

/// The lounge's banner, over its own shop front.
fn banner(s: &mut Scene, f: Face) {
    slab(s, C(0x191a1e), f, [10.42, 13.5], [-0.12, 1.4], [0.0, 0.03]);
    s.letters(Mat::Coral, "SERENITY", f.p(11.96, 0.72, 0.035), f.right, f.out, 0.058);
    s.letters(
        Mat::Gold,
        "ENTERTAINMENT",
        f.p(11.96, 0.38, 0.035),
        f.right,
        f.out,
        0.026,
    );
    s.letters(Mat::Gold, "COMPLEX", f.p(11.96, 0.12, 0.035), f.right, f.out, 0.026);
}

fn shop(s: &mut Scene, f: Face, i: usize) {
    let [a, b] = SHOPFRONTS[i];
    let y = Levels {
        foot: -5.14,
        sill: -4.2,
        bar: HEAD,
        head: -1.96,
    };
    // Each has a pair of doors in the middle; only the lounge's open.
    let [c, d] = if i == 1 {
        [WAYS[0][0] - 0.07, WAYS[0][1] + 0.07]
    } else {
        [(a + b) / 2.0 - 1.0, (a + b) / 2.0 + 1.0]
    };
    let coat = if i == 3 {
        Coat {
            glass: C(0x6d7a80),
            field: C(0x6d7a80),
            line: C(0x6d7a80),
            ..STEEL
        }
    } else {
        STEEL
    };
    shopfront(
        s,
        f,
        [a, SET],
        y,
        coat,
        &[
            (Bay::Tall, c - a, SET),
            (if i == 1 { Bay::Open } else { Bay::Pair }, d - c, SET),
            (Bay::Tall, b - d, SET),
        ],
    );
    for u in [[a + 0.07, c - 0.07], [d + 0.07, b - 0.07]] {
        slab(s, C(0xb3b8ba), f, u, [-4.2, -4.13], [SET - 0.03, SET + 0.03]);
    }
}

/// A striped awning.
fn awning(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let (top, eave, foot, out) = (-0.42, -1.68, -1.94, 1.1);
    let count = ((b - a) / 0.16).round() as usize;
    for i in 0..count {
        let (p, q) = (
            a + (b - a) * i as f32 / count as f32,
            a + (b - a) * (i + 1) as f32 / count as f32,
        );
        let ink = [C(0x5d4a40), C(0x9a8570), C(0x5d4a40), C(0x75604f)][i % 4];
        let toward = f.p(p, 6.0, 9.0);
        sheet3(
            s,
            ink,
            &[
                f.p(p, top, 0.02),
                f.p(q, top, 0.02),
                f.p(q, eave, out),
                f.p(p, eave, out),
            ],
            toward,
        );
        sheet3(
            s,
            ink,
            &[
                f.p(p, eave, out),
                f.p(q, eave, out),
                f.p(q, foot, out),
                f.p(p, foot, out),
            ],
            toward,
        );
        sheet3(
            s,
            C(0x4a3b34),
            &[
                f.p(p, top - 0.02, 0.02),
                f.p(q, top - 0.02, 0.02),
                f.p(q, eave - 0.02, out - 0.02),
                f.p(p, eave - 0.02, out - 0.02),
            ],
            f.p(p, -9.0, 0.1),
        );
        sheet3(
            s,
            C(0x4a3b34),
            &[
                f.p(p, eave, out - 0.02),
                f.p(q, eave, out - 0.02),
                f.p(q, foot, out - 0.02),
                f.p(p, foot, out - 0.02),
            ],
            f.p(p, eave, 0.0),
        );
    }
    for (u, way) in [(a, -9.0), (b, 9.0)] {
        let side = [
            f.p(u, top, 0.02),
            f.p(u, eave, out),
            f.p(u, foot, out),
            f.p(u, foot, 0.02),
        ];
        sheet3(s, C(0x5d4a40), &side, f.p(u + way, eave, 0.5));
        sheet3(
            s,
            C(0x4a3b34),
            &side.map(|p| p - f.right * way.signum() * 0.02),
            f.p(u - way, eave, 0.5),
        );
    }
}

/// The entrance: glass under an arch of brick, a canopy on rods, and three stone keys.
fn entrance(s: &mut Scene, f: Face, o: &Gap) {
    let (u, half, spring) = (o.u, o.half, o.spring);
    let steel = C(0xb3b8ba);
    // The half round window.
    let round = arch(u, half, spring, half, 10);
    poly(s, C(0x46525c), f, &round, SET);
    let inner = arch(u, half - 0.07, spring, half - 0.07, 10);
    band(s, steel, f, &inner, &round, [SET - 0.04, SET + 0.05]);
    for x in [u - 0.95, u + 0.95] {
        slab(
            s,
            steel,
            f,
            [x - 0.03, x + 0.03],
            [spring, spring + 1.86],
            [SET - 0.03, SET + 0.04],
        );
    }
    slab(
        s,
        steel,
        f,
        [u - half, u + half],
        [-1.92, -1.5],
        [SET - 0.03, SET + 0.04],
    );
    let y = Levels {
        foot: -5.14,
        sill: -4.2,
        bar: HEAD,
        head: -1.92,
    };
    let [c, d] = [WAYS[1][0] - 0.07, WAYS[1][1] + 0.07];
    shopfront(
        s,
        f,
        [u - half, SET],
        y,
        Coat {
            rim: steel,
            glass: RED,
            ..STEEL
        },
        &[
            (Bay::Tall, c - u + half, SET),
            (Bay::Open, d - c, SET),
            (Bay::Tall, u + half - d, SET),
        ],
    );
    for x in [[u - half + 0.07, c - 0.07], [d + 0.07, u + half - 0.07]] {
        slab(s, steel, f, x, [-4.2, -4.13], [SET - 0.03, SET + 0.03]);
    }
    // Rings of brick, keys and imposts.
    band(
        s,
        DARK_BRICK,
        f,
        &arch(u, half + 0.02, spring, half + 0.02, 10),
        &arch(u, half + 0.16, spring, half + 0.16, 10),
        [0.0, 0.03],
    );
    band(
        s,
        DARK_BRICK,
        f,
        &arch(u, half + 0.34, spring, half + 0.34, 10),
        &arch(u, half + 0.42, spring, half + 0.42, 10),
        [0.0, 0.03],
    );
    for side in [-1.0, 1.0] {
        slab(
            s,
            TAN,
            f,
            [u + side * (half + 0.23) - 0.22, u + side * (half + 0.23) + 0.22],
            [-1.92, -1.62],
            [0.0, 0.06],
        );
    }
    for turn in [45.0_f32, 90.0, 135.0] {
        let way = Vec2::from_angle(turn.to_radians());
        let at = |r: f32| -> [f32; 2] { [u + way.x * r, spring + way.y * r] };
        bar(s, TAN, f, at(half + 0.01), at(half + 0.42), 0.3, [0.0, 0.08]);
        let [x, y] = at(half + 0.2);
        beam(s, Mat::Steel, f.p(x, y, 0.08), f.p(u + way.x * 0.5, -1.48, 1.05), 0.05);
    }
}
