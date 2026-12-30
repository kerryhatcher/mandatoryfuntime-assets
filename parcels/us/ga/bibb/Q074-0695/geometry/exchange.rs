//! The corner building: its fronts on Second Street and Poplar Street, its eave and its roof.

use super::*;

const PINK: Ink = C(0xa87860);
const LINE: Ink = C(0x8a5f4c);
const CLAY: Ink = C(0x7c4234);
const CLAY_DARK: Ink = C(0x65352b);
const GRANITE: Ink = C(0xb9b8b2);
const EDGE: Ink = C(0x1c2221);
const ROOF: Ink = C(0xcfccc3);
/// The top of the granite, the moulding between the storeys, and the line of small bricks under the vents.
const BASE: f32 = 2.5;
const BELT: [f32; 2] = [6.75, 7.85];
const DENTS: f32 = 15.15;

/// The steps up to the door between two low walls with urns, and the hedges.
pub fn steps(m: &mut Model) {
    let count = 11;
    let (deep, low) = (0.26, 0.5);
    for i in 0..count {
        let top = low + (FLOOR - low) * (i + 1) as f32 / count as f32;
        let v = -deep * (count - 1 - i) as f32;
        let far = if i + 1 == count { DEEP } else { v };
        m.floor(
            SITE.plan([ENTRY - HALF, v - deep, ENTRY + HALF, far]),
            top,
            top - low + 0.4,
            Mat::Putty,
            Mat::Putty,
        );
    }
    for way in [-1.0, 1.0] {
        let (a, b) = (ENTRY + way * (HALF + 0.02), ENTRY + way * (HALF + 0.62));
        firm(m, Mat::Putty, [a.min(b), -2.2, a.max(b), -0.02], [FOOT, 1.95]);
        m.show(
            Mat::Trim,
            SITE.plan([a.min(b) - 0.04, -2.26, a.max(b) + 0.04, -0.02]),
            1.95,
            2.07,
        );
        // A hedge along each half of the front.
        let (c, d) = (ENTRY + way * (HALF + 0.75), ENTRY + way * 6.6);
        firm(m, Mat::DarkLeaf, [c.min(d), -1.95, c.max(d), -0.75], [FOOT + 0.8, 1.5]);
    }
}

pub fn draw(s: &mut Scene) {
    let street = SITE.facing(0.0);
    let poplar = SITE.right(NORTH);
    let low = |u: f32| Gap::new(u, HALF, [BASE + 0.12, 5.9], HALF);
    let high = |u: f32| Gap::new(u, 1.22, [BELT[1] + 0.02, 14.2], 1.22);
    let fronts = [
        (street, [JOINT, NORTH], ENTRY, 3.4),
        (poplar, [0.0, WEST - 0.1], (WEST - 0.1) / 2.0, 3.68),
    ];
    for (i, (f, [a, b], middle, step)) in fronts.into_iter().enumerate() {
        let entry = i == 0;
        let places = [-1.0, 0.0, 1.0].map(|k| middle + step * k);
        let mut below: Vec<Gap> = places.map(low).into();
        let above = places.map(high);
        if entry {
            below[1].foot = FLOOR;
        } else {
            below.extend([-7.5, 7.5].map(|d| Gap::new(middle + d, 0.84, [BASE + 0.12, 5.2], 0.0)));
        }
        let mut small = Vec::new();
        if !entry {
            small.extend([-7.2, 7.2].map(|d| Gap::new(middle + d, 0.37, [10.3, 11.75], 0.0)));
        }
        // The wall in two parts, with the lines of its lower storey.
        brickwork(s, PINK, f, [a, b], [BASE, BELT[0]], 0.3, &below);
        let up: Vec<_> = above.iter().chain(&small).copied().collect();
        brickwork(s, PINK, f, [a, b], [BELT[1], EAVE - 0.35], 0.3, &up);
        let lines: Vec<f32> = (1..9).map(|k| BASE + 0.47 * k as f32).collect();
        joints(s, LINE, f, [a, b], &lines, &below, 0.42);
        for (k, g) in below.iter().enumerate() {
            if g.rise > 0.1 {
                arch_of_clay(s, f, g, 0.42);
            }
            if entry && k == 1 {
                doorway(s, f, g);
            } else {
                lower_window(s, f, g);
            }
        }
        for g in &above {
            arch_of_clay(s, f, g, 0.4);
            upper_window(s, f, g);
        }
        for g in &small {
            small_window(s, f, g);
        }
        // Vents, and the line of small bricks under them.
        slab(s, CLAY, f, [a, b], [DENTS, DENTS + 0.07], [0.0, 0.09]);
        let count = ((b - a) / 0.24) as usize;
        for k in 0..count {
            let u = a + (b - a) * (k as f32 + 0.5) / count as f32;
            slab(s, CLAY, f, [u - 0.06, u + 0.06], [DENTS - 0.1, DENTS], [0.0, 0.07]);
        }
        for k in -2..=2 {
            let u = middle + 1.72 * k as f32;
            slab(s, C(0x14191a), f, [u - 0.27, u + 0.27], [15.6, 16.15], [0.0, 0.015]);
            for y in [15.72, 15.86, 16.0] {
                slab(s, DARK, f, [u - 0.26, u + 0.26], [y, y + 0.05], [0.0, 0.035]);
            }
        }
        slab(s, LINE, f, [a + 0.4, b - 0.4], [15.42, 15.46], [0.0, 0.02]);
        granite(s, f, [a, b], middle, entry);
    }
    belts(s);
    urns(s);
    roof(s);
}

/// A round arch of clay in three rings, with a keystone.
fn arch_of_clay(s: &mut Scene, f: Face, g: &Gap, wide: f32) {
    let ear = 0.32;
    hood(s, CLAY, f, g, wide * 0.42, ear, 0.09);
    let next = Gap {
        half: g.half + wide * 0.42,
        rise: g.rise + wide * 0.42,
        ..*g
    };
    hood(s, CLAY_DARK, f, &next, wide * 0.18, ear, 0.05);
    let last = Gap {
        half: g.half + wide * 0.6,
        rise: g.rise + wide * 0.6,
        ..*g
    };
    hood(s, CLAY, f, &last, wide * 0.4, ear, 0.13);
    let top = g.top();
    slab(
        s,
        CLAY,
        f,
        [g.u - 0.13, g.u + 0.13],
        [top - 0.02, top + wide + 0.1],
        [0.0, 0.2],
    );
}

fn outline(g: &Gap) -> Vec<[f32; 2]> {
    g.head(0.0)
        .into_iter()
        .chain([[g.u + g.half, g.foot], [g.u - g.half, g.foot]])
        .collect()
}

/// A window in an arch of the ground floor: a row of small panes over two sashes, and glass in the round part.
fn lower_window(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b) = (g.u - g.half, g.u + g.half);
    poly(s, GLASS, f, &outline(g), -0.2);
    let d = [-0.2, -0.13];
    for u in [[a, a + 0.09], [b - 0.09, b], [g.u - 0.05, g.u + 0.05]] {
        slab(s, DARK, f, u, [g.foot, g.spring], d);
    }
    let middle = (g.foot + g.spring) / 2.0;
    for y in [
        [g.foot, g.foot + 0.1],
        [middle - 0.03, middle + 0.03],
        [g.spring - 0.09, g.spring + 0.09],
    ] {
        slab(s, DARK, f, [a, b], y, d);
    }
    if g.rise > 0.1 {
        let inner = Gap {
            half: g.half - 0.1,
            rise: g.rise - 0.1,
            ..*g
        };
        band(s, DARK, f, &inner.head(0.0), &g.head(0.0), d);
        slab(s, DARK, f, [g.u - 0.035, g.u + 0.035], [g.spring, g.top() - 0.05], d);
    }
}

/// The two storeys in one arch: a pair of windows, panels of dark wood, and a pair with round heads under a flower.
fn upper_window(s: &mut Scene, f: Face, g: &Gap) {
    poly(s, DARK, f, &outline(g), -0.16);
    let (low, high) = (10.15, 11.65);
    for way in [-1.0, 1.0] {
        let u = g.u + way * 0.57;
        slab(
            s,
            GLASS,
            f,
            [u - 0.44, u + 0.44],
            [g.foot + 0.12, low - 0.1],
            [-0.16, -0.15],
        );
        slab(s, DARK, f, [u - 0.44, u + 0.44], [9.0, 9.07], [-0.16, -0.125]);
        let pane = Gap::new(u, 0.42, [high + 0.1, 13.35], 0.42);
        poly(s, GLASS, f, &outline(&pane), -0.15);
        slab(s, DARK, f, [u - 0.42, u + 0.42], [12.4, 12.46], [-0.16, -0.125]);
    }
    let edge = C(0x31403f);
    for y in [low, high - 0.08] {
        slab(s, edge, f, [g.u - g.half, g.u + g.half], [y, y + 0.08], [-0.16, -0.06]);
    }
    slab(
        s,
        edge,
        f,
        [g.u - 0.95, g.u + 0.95],
        [low + 0.3, high - 0.35],
        [-0.16, -0.13],
    );
    slab(
        s,
        DARK,
        f,
        [g.u - 0.88, g.u + 0.88],
        [low + 0.37, high - 0.42],
        [-0.16, -0.122],
    );
    slab(s, edge, f, [g.u - 0.08, g.u + 0.08], [g.foot, 13.2], [-0.16, -0.1]);
    ring(s, edge, f, [g.u, 13.62], 0.2, 0.27, [-0.16, -0.12]);
    for [x, y] in [[0.0, 0.1], [0.1, 0.0], [0.0, -0.1], [-0.1, 0.0]] {
        disc(s, edge, f, [g.u + x, 13.62 + y], 0.07, -0.13);
    }
}

/// A little window in a frame of clay, with a knob above and a drop below.
fn small_window(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b) = (g.u - g.half, g.u + g.half);
    poly(s, GLASS, f, &outline(g), -0.12);
    slab(s, DARK, f, [a, b], [11.0, 11.06], [-0.12, -0.08]);
    for u in [[a - 0.24, a], [b, b + 0.24]] {
        slab(s, CLAY, f, u, [g.foot - 0.1, g.spring + 0.1], [0.0, 0.12]);
    }
    slab(
        s,
        CLAY,
        f,
        [a - 0.32, b + 0.32],
        [g.spring, g.spring + 0.3],
        [0.0, 0.17],
    );
    slab(
        s,
        CLAY_DARK,
        f,
        [a - 0.4, b + 0.4],
        [g.spring + 0.3, g.spring + 0.4],
        [0.0, 0.24],
    );
    prism(
        s,
        CLAY,
        f,
        &[
            [a - 0.1, g.spring + 0.4],
            [b + 0.1, g.spring + 0.4],
            [g.u + 0.22, g.spring + 0.75],
            [g.u, g.spring + 1.15],
            [g.u - 0.22, g.spring + 0.75],
        ],
        [0.0, 0.12],
    );
    slab(s, CLAY, f, [a - 0.34, b + 0.34], [g.foot - 0.22, g.foot], [0.0, 0.19]);
    prism(
        s,
        CLAY,
        f,
        &[
            [g.u - 0.3, g.foot - 0.22],
            [g.u, g.foot - 0.85],
            [g.u + 0.3, g.foot - 0.22],
        ],
        [0.0, 0.1],
    );
}

/// The way in: a pair of brown doors under a round light, far back in its arch.
fn doorway(s: &mut Scene, f: Face, g: &Gap) {
    let d = -DEEP;
    let (a, b) = (g.u - g.half, g.u + g.half);
    for (own, way) in [(SITE.right(a), 1.0), (SITE.left(b), -1.0)] {
        let u: [f32; 2] = if way > 0.0 { [0.0, DEEP] } else { [-DEEP, 0.0] };
        slab(s, PINK, own, u, [FLOOR - 0.02, g.spring + 0.02], [-0.05, 0.0]);
    }
    // The vault over it.
    let line = Gap {
        half: g.half - 0.005,
        rise: g.rise - 0.005,
        ..*g
    }
    .head(0.0);
    for w in line.windows(2) {
        let (p, q) = (w[0], w[1]);
        let corners = [
            f.p(p[0], p[1], 0.0),
            f.p(q[0], q[1], 0.0),
            f.p(q[0], q[1], d),
            f.p(p[0], p[1], d),
        ];
        sheet3(s, CLAY_DARK, &corners, f.p(g.u, g.spring, d / 2.0));
    }
    let wood = C(0x43221b);
    poly(s, C(0x38423f), f, &outline(g), d);
    slab(s, wood, f, [a, b], [g.foot, g.spring + 0.05], [d, d + 0.04]);
    for way in [-1.0, 1.0] {
        let u = g.u + way * 0.5;
        slab(
            s,
            C(0x55302a),
            f,
            [u - 0.46, u + 0.46],
            [g.foot + 0.03, g.foot + 2.2],
            [d, d + 0.07],
        );
        slab(
            s,
            C(0x252b2d),
            f,
            [u - 0.3, u + 0.3],
            [g.foot + 1.05, g.foot + 2.02],
            [d, d + 0.078],
        );
        slab(
            s,
            wood,
            f,
            [u - 0.3, u + 0.3],
            [g.foot + 0.2, g.foot + 0.85],
            [d, d + 0.08],
        );
        slab(
            s,
            M(Mat::Gold),
            f,
            [g.u + way * 0.09 - 0.02, g.u + way * 0.09 + 0.02],
            [g.foot + 0.95, g.foot + 1.2],
            [d + 0.07, d + 0.1],
        );
    }
    s.letters(
        Mat::Gold,
        "505",
        f.p(g.u, g.foot + 2.4, d + 0.05),
        f.right,
        f.out,
        0.024,
    );
    slab(s, C(0x2a2521), f, [b + 0.62, b + 0.98], [3.6, 3.85], [0.0, 0.03]);
    slab(s, C(0x9a8a5a), f, [b + 0.62, b + 0.98], [3.15, 3.4], [0.0, 0.03]);
}

/// The base of pale granite, with the windows of the cellar in it.
fn granite(s: &mut Scene, f: Face, [a, b]: [f32; 2], middle: f32, entry: bool) {
    let parts: &[[f32; 2]] = if entry {
        &[[a, middle - HALF], [middle + HALF, b]]
    } else {
        &[[a, b]]
    };
    for &[from, to] in parts {
        let u = [from + 0.006, to - 0.006];
        slab(s, GRANITE, f, u, [FOOT, BASE - 0.12], [-0.3, 0.05]);
        slab(s, GRANITE, f, u, [BASE - 0.12, BASE + 0.115], [-0.12, 0.1]);
        for y in [1.05, 1.75] {
            slab(s, C(0x9b9a94), f, u, [y - 0.01, y + 0.01], [0.0, 0.056]);
        }
    }
    let places: &[f32] = if entry { &[-3.4, 3.4] } else { &[-7.2, -3.68, -0.4, 3.4] };
    for d in places {
        slab(
            s,
            C(0x202526),
            f,
            [middle + d - 0.62, middle + d + 0.62],
            [1.42, 1.98],
            [0.0, 0.062],
        );
        slab(
            s,
            DARK,
            f,
            [middle + d - 0.02, middle + d + 0.02],
            [1.42, 1.98],
            [0.0, 0.075],
        );
    }
}

/// The mouldings that go round both fronts, and the wide eave.
fn belts(s: &mut Scene) {
    let line = [[JOINT, 0.0], [NORTH, 0.0], [NORTH, WEST - 0.1]];
    for (d, y, ink) in [
        (0.12, [BELT[0], BELT[0] + 0.2], CLAY),
        (0.05, [BELT[0] + 0.2, BELT[0] + 0.72], CLAY_DARK),
        (0.2, [BELT[0] + 0.72, BELT[0] + 0.88], CLAY),
        (0.3, [BELT[0] + 0.88, BELT[1]], CLAY),
    ] {
        SITE.run(s, ink, &line, [-0.3, d], y);
    }
    for (d, y) in [
        (0.14, [16.5, 16.62]),
        (0.3, [16.85, 17.05]),
        (0.55, [17.05, 17.25]),
        (1.3, [17.4, 17.55]),
        (1.42, [17.55, EAVE]),
    ] {
        SITE.run(s, EDGE, &line, [-0.3, d], y);
    }
    // Rafters under the eave.
    for (f, [a, b]) in [
        (SITE.facing(0.0), [JOINT, NORTH]),
        (SITE.right(NORTH), [0.0, WEST - 0.1]),
    ] {
        let count = ((b - a) / 0.62) as usize;
        for i in 0..=count {
            let u = a + 0.08 + (b - a - 0.16) * i as f32 / count as f32;
            slab(s, C(0x2a3331), f, [u - 0.07, u + 0.07], [17.25, 17.4], [0.5, 1.22]);
        }
    }
}

fn urns(s: &mut Scene) {
    for way in [-1.0, 1.0] {
        let p = SITE.at(ENTRY + way * (HALF + 0.32), -1.75);
        lathe(
            s,
            C(0x8f8d84),
            [p.x, p.y],
            &[
                (2.07, 0.16),
                (2.13, 0.16),
                (2.17, 0.07),
                (2.27, 0.08),
                (2.42, 0.27),
                (2.52, 0.3),
                (2.55, 0.24),
            ],
            12,
            0.0,
        );
        for i in 0..7 {
            let a = i as f32 * std::f32::consts::TAU / 7.0;
            let tip = Vec3::new(a.cos() * 0.3, 0.32, a.sin() * 0.3);
            block(
                s,
                M(Mat::Green),
                Vec3::new(p.x, 2.52, p.y) + tip * 0.6,
                tip.normalize(),
                Vec3::new(0.44, 0.05, 0.1),
            );
        }
    }
    for p in [[ENTRY + 4.0, -1.3], [ENTRY - 4.2, -1.3]] {
        let at = SITE.at(p[0], p[1]);
        s.mat(Mat::Bark)
            .block(Vec3::new(at.x, 1.7, at.y), Vec3::X, Vec3::new(0.14, 2.4, 0.14));
        for (i, r) in [1.5_f32, 1.25, 0.9].into_iter().enumerate() {
            s.mat(if i == 1 { Mat::OrangeLeaf } else { Mat::Green })
                .tuft(Vec3::new(at.x, 3.1 + 0.75 * i as f32, at.y), Vec3::new(r, 0.65, r));
        }
    }
}

fn roof(s: &mut Scene) {
    // The eave stands out over both streets, so the roof does too.
    let (n, e) = (NORTH + 1.4, -1.4);
    SITE.level(
        s,
        ROOF,
        &[[JOINT, e], [n, e], [n, WEST], [JOINT, WEST]],
        EAVE + 0.004,
        true,
    );
    // The wall at the back.
    let f = SITE.behind(WEST);
    let windows: Vec<_> = [-18.4, -22.0, -25.6]
        .iter()
        .flat_map(|&u| [[3.0, 5.0], [8.2, 10.2], [12.2, 14.2]].map(|y| Gap::new(u, 0.5, y, 0.0)))
        .collect();
    brickwork(
        s,
        C(0x8a5a47),
        f,
        [0.01 - NORTH, -JOINT],
        [FOOT, EAVE - 0.02],
        0.3,
        &windows,
    );
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: DARK,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, CLAY, f, w);
    }
    // The stair's roof, and the machines.
    SITE.cuboid(s, C(0x86543f), [JOINT + 0.02, 19.9], [EAVE, 20.6], [11.3, 14.3]);
    SITE.cuboid(s, ROOF, [JOINT + 0.02, 20.0], [20.6, 20.7], [11.2, 14.4]);
    for [u, v, r, h] in [
        [21.0, 9.7, 0.55, 1.1],
        [19.6, 9.0, 0.6, 1.2],
        [18.4, 8.9, 0.55, 1.1],
        [16.9, 9.6, 0.45, 0.9],
        [17.2, 18.4, 0.5, 1.0],
        [17.2, 16.9, 0.5, 1.0],
        [17.3, 15.4, 0.5, 1.0],
        [24.2, 4.2, 0.35, 0.5],
        [24.2, 12.4, 0.35, 0.5],
        [24.2, 17.3, 0.35, 0.5],
    ] {
        SITE.cuboid(s, C(0x8f9391), [u - r, u + r], [EAVE, EAVE + h], [v - r, v + r]);
    }
}
