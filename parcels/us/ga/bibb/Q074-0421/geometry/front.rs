//! The front on Poplar Street, the other walls, the roofs, and the gate of the alley.

use super::*;

const BRICK: Ink = C(0x7a4334);
const DARK_BRICK: Ink = C(0x64372b);
const BROWN: Ink = C(0x55443a);
const WHITE: Ink = C(0xc8c4b8);
const YELLOW: Ink = C(0xc2a24c);
const SAGE: Ink = C(0x5f8478);
const GLASS: Ink = C(0x5d6f7c);
const IRON: Ink = C(0x17181a);
const MEMBRANE: Ink = C(0xc6c5c0);
const TOP: f32 = 7.95;
const HEAD: f32 = 2.5;
/// The way in: at the pavement, at its door, and how deep.
const WAY: [f32; 2] = [3.25, 6.65];
const INNER: [f32; 2] = [4.32, 5.58];
const DEEP: f32 = 1.6;
const LINTEL: f32 = -0.1;

pub fn door() -> Door {
    Door {
        id: "poplar_546_coffee",
        label: "Taste and See",
        hinge: SITE.p3(INNER[0] + 0.12, FLOOR, DEEP),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 1.02,
        height: 2.2,
        mat: Mat::Cream,
        panes: 1,
        open: false,
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    let windows = [1.75, 4.15, 6.55, 8.95].map(|u| Gap::new(u, 0.56, [4.0, 6.1], 0.0));
    brickwork(s, BRICK, f, [0.0, wide], [3.32, TOP], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: YELLOW,
                glass: GLASS,
                panes: [1, 2],
                blind: Some((C(0xa9b2b6), 0.5)),
            },
        );
        slab(s, DARK_BRICK, f, [w.u - 0.68, w.u + 0.68], [3.88, 4.0], [-0.1, 0.05]);
        slab(s, DARK_BRICK, f, [w.u - 0.68, w.u + 0.68], [6.1, 6.3], [0.0, 0.02]);
    }
    // A long sunk panel, edged with brick on end.
    for y in [6.72, 7.4] {
        slab(s, DARK_BRICK, f, [0.5, wide - 0.5], [y, y + 0.1], [0.0, 0.025]);
    }
    for u in [0.5, wide - 0.6] {
        slab(s, DARK_BRICK, f, [u, u + 0.1], [6.82, 7.4], [0.0, 0.025]);
    }
    slab(
        s,
        C(0x8a857b),
        f,
        [-0.02, wide + 0.02],
        [TOP, TOP + 0.08],
        [-0.34, 0.05],
    );
    slab(s, BRICK, f, [wide - 0.9, wide], [TOP + 0.08, 8.55], [-0.3, 0.0]);
    slab(
        s,
        C(0x8a857b),
        f,
        [wide - 0.94, wide + 0.03],
        [8.55, 8.63],
        [-0.34, 0.05],
    );
    // Piers, the white frame of the shop front, and the brown ledge over it.
    for u in [[0.0, 0.34], [10.16, wide]] {
        slab(s, BRICK, f, u, [FOOT, 3.32], [-0.3, 0.0]);
    }
    for u in [[0.34, 0.62], [9.88, 10.16]] {
        slab(s, WHITE, f, u, [FOOT, 3.0], [-0.3, 0.03]);
    }
    slab(s, WHITE, f, [0.62, 9.88], [HEAD, 3.0], [-0.3, 0.03]);
    for (y, d) in [([3.0, 3.15], 0.1), ([3.15, 3.24], 0.2), ([3.24, 3.32], 0.28)] {
        slab(s, BROWN, f, [0.34, 10.16], y, [-0.3, d]);
    }
    shop_front(s, f);
    awning(s, f);
    sign(s);
    rest(s);
    gate(s);
}

const SET: f32 = -0.1;

fn shop_front(s: &mut Scene, f: Face) {
    let coat = Coat {
        post: BROWN,
        frame: WHITE,
        field: C(0x5c7566),
        line: BROWN,
        rim: BROWN,
        glass: M(Mat::ClearGlass),
    };
    let y = Levels {
        foot: FLOOR - 0.1,
        sill: -1.55,
        bar: 1.0,
        head: HEAD,
    };
    shopfront(
        s,
        f,
        [0.63, SET],
        y,
        coat,
        &[(Bay::Glass, WAY[0] - 0.63, SET), (Bay::Glass, INNER[0] - WAY[0], -DEEP)],
    );
    for u in [[INNER[0], INNER[0] + 0.07], [INNER[1] - 0.07, INNER[1]]] {
        slab(s, WHITE, f, u, [y.foot, HEAD], [-DEEP - 0.05, 0.05 - DEEP]);
    }
    let top = Levels {
        foot: LINTEL,
        sill: LINTEL + 0.1,
        bar: 1.0,
        head: HEAD,
    };
    shopfront(
        s,
        f,
        [INNER[0] + 0.07, -DEEP],
        top,
        coat,
        &[(Bay::Glass, INNER[1] - INNER[0] - 0.14, -DEEP)],
    );
    shopfront(
        s,
        f,
        [INNER[1], -DEEP],
        y,
        coat,
        &[(Bay::Glass, WAY[1] - INNER[1], SET), (Bay::Glass, 9.87 - WAY[1], SET)],
    );
    for u in WAY {
        slab(
            s,
            WHITE,
            f,
            [u - 0.08, u + 0.08],
            [FLOOR - 0.1, HEAD - 0.01],
            [SET - 0.07, 0.02],
        );
    }
    s.letters(
        Mat::Trim,
        "COFFEE & PASTRIES",
        f.p(8.3, -1.2, SET + 0.03),
        f.right,
        f.out,
        0.022,
    );
    SITE.slope(
        s,
        [C(0x8f8c86); 2],
        &[
            [WAY[0], FLOOR + 0.014, 0.0],
            [WAY[1], FLOOR + 0.014, 0.0],
            [INNER[1], FLOOR + 0.014, DEEP - 0.03],
            [INNER[0], FLOOR + 0.014, DEEP - 0.03],
        ],
    );
}

/// The green awning, with words along its edge and closed ends.
fn awning(s: &mut Scene, f: Face) {
    let (a, b, far) = (0.42, 10.08, 1.25);
    let (high, low, hem) = (2.62, 1.12, 0.84);
    let ink = [SAGE, C(0x46635a)];
    SITE.slope(
        s,
        ink,
        &[[a, high, -0.04], [b, high, -0.04], [b, low, -far], [a, low, -far]],
    );
    slab(s, SAGE, f, [a, b], [hem, low], [far - 0.02, far]);
    for u in [a, b] {
        let own = SITE.right(u);
        for (own, sign) in [(own, 1.0), (SITE.left(u), -1.0)] {
            poly(
                s,
                SAGE,
                own,
                &[
                    [-0.04 * sign, high],
                    [-0.04 * sign, hem],
                    [-far * sign, hem],
                    [-far * sign, low],
                ],
                0.001,
            );
        }
    }
    s.letters(
        Mat::Trim,
        "COFFEE - TEA - BREAKFAST - LUNCH - DESSERTS - SMOOTHIES - MILKSHAKES",
        f.p(5.25, 0.98, far + 0.008),
        f.right,
        f.out,
        0.019,
    );
    // Bent lamps over it.
    for u in [1.4, 4.0, 6.6, 9.2] {
        slab(s, C(0x6d7275), f, [u - 0.015, u + 0.015], [2.88, 2.91], [0.03, 0.4]);
        let p = f.p(u, 0.0, 0.4);
        lathe(
            s,
            C(0x7d8285),
            [p.x, p.z],
            &[(2.72, 0.14), (2.8, 0.1), (2.92, 0.03)],
            10,
            0.0,
        );
    }
}

/// The dark sign that stands out from the wall at the alley, and the green cup before it.
fn sign(s: &mut Scene) {
    let (u, near) = (10.3, 0.12);
    let dark = C(0x2b2a30);
    let plan = |v: [f32; 2]| [-v[1], -v[0]];
    SITE.cuboid(
        s,
        dark,
        [u - 0.12, u + 0.12],
        [4.35, 7.75],
        plan([near + 0.35, near + 0.95]),
    );
    SITE.cuboid(
        s,
        dark,
        [u - 0.14, u + 0.14],
        [3.75, 4.55],
        plan([near + 0.36, near + 1.75]),
    );
    for y in [4.9, 7.2] {
        SITE.cuboid(
            s,
            IRON,
            [u - 0.03, u + 0.03],
            [y - 0.03, y + 0.03],
            plan([0.0, near + 0.36]),
        );
    }
    // On the one side the street is to the right, on the other to the left.
    for (f, out) in [(SITE.left(u - 0.12), 1.0), (SITE.right(u + 0.12), -1.0)] {
        for (i, c) in "TASTE&SEE".chars().enumerate() {
            s.letters(
                Mat::Trim,
                &c.to_string(),
                f.p(out * (near + 0.65), 7.5 - 0.31 * i as f32, 0.008),
                f.right,
                f.out,
                0.034,
            );
        }
        let g = f.moved(out * (near + 1.2), 0.0, 0.03);
        slab(s, dark, g, [-0.72, 0.72], [4.55, 6.0], [-0.12, 0.0]);
        let cup = [
            [-0.42, 5.42],
            [-0.36, 4.98],
            [-0.2, 4.72],
            [0.2, 4.72],
            [0.36, 4.98],
            [0.42, 5.42],
        ];
        prism(
            s,
            M(Mat::Trim),
            g,
            &cup.map(|[a, y]| [a * 1.1, 5.08 + (y - 5.08) * 1.1]),
            [0.0, 0.03],
        );
        prism(s, C(0x2f9e54), g, &cup, [0.0, 0.05]);
        ring(s, C(0x2f9e54), g, [out * 0.48, 5.12], 0.12, 0.2, [0.0, 0.04]);
        for a in [-0.15, 0.1] {
            for (i, y) in [5.5, 5.62, 5.74].into_iter().enumerate() {
                let x = a + if i % 2 == 0 { 0.0 } else { 0.07 };
                bar(
                    s,
                    M(Mat::Trim),
                    g,
                    [x, y],
                    [a + if i % 2 == 0 { 0.07 } else { 0.0 }, y + 0.12],
                    0.04,
                    [0.0, 0.03],
                );
            }
        }
        for (y, word) in [(4.3, "COFFEE SHOP"), (4.02, "& GALLERY")] {
            s.letters(
                Mat::Trim,
                word,
                f.p(out * (near + 1.05), y, 0.03),
                f.right,
                f.out,
                0.018,
            );
        }
    }
}

fn rest(s: &mut Scene) {
    let (wide, rear) = (ROW.wide, ROW.rear);
    let stucco = C(0x9a7a66);
    let paints = Paints {
        brick: stucco,
        cap: C(0x8f8a80),
        roof: MEMBRANE,
        frame: WHITE,
        glass: GLASS,
    };
    ROW.sides(
        s,
        &SITE,
        &paints,
        TOP,
        &[2.4, 5.4, 8.4].map(|u| Gap::new(-u, 0.55, [3.9, 5.8], 0.0)),
    );
    // Windows on the alley, upstairs.
    let f = SITE.right(wide);
    for i in 0..8 {
        let g = Gap::new(3.0 + 4.2 * i as f32, 0.55, [3.9, 5.8], 0.0);
        slab(
            s,
            WHITE,
            f,
            [g.u - 0.6, g.u + 0.6],
            [g.foot - 0.05, g.spring + 0.05],
            [0.0, 0.03],
        );
        for y in [[g.foot, 4.82], [4.88, g.spring]] {
            slab(s, GLASS, f, [g.u - 0.54, g.u + 0.54], y, [0.0, 0.042]);
        }
    }
    let middle = 5.3;
    let under = [MEMBRANE; 2];
    let (front, back) = ([middle, 8.1, 5.6], [middle, 8.1, rear - 0.28]);
    let corner = |u: f32, v: f32| [u, 7.05, v];
    let (a, b) = (0.3, wide - 0.3);
    SITE.slope(s, under, &[corner(a, 0.3), front, back, corner(a, rear - 0.28)]);
    SITE.slope(s, under, &[corner(b, 0.3), front, back, corner(b, rear - 0.28)]);
    SITE.slope(s, under, &[corner(a, 0.3), corner(b, 0.3), front]);
    prism(
        s,
        stucco,
        SITE.behind(rear),
        &[[-b, 7.07], [-a, 7.07], [-middle, 8.16]],
        [-0.28, 0.0],
    );
    for [u, v] in [[4.6, 11.4], [7.3, 14.0], [7.3, 26.2], [4.3, 33.8]] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.36, u + 0.36], [7.3, 8.5], [v - 0.36, v + 0.36]);
    }
    SITE.cuboid(s, C(0xb5b2a8), [7.3, 9.8], [7.1, 8.8], [31.8, 34.6]);
    // The low part between, with a dark hood, and the long wing with its ridge.
    let shed = C(0x86533f);
    let (from, to) = (WING[0], WING[1]);
    for (f, way) in [(SITE.left(0.02), -1.0), (SITE.right(wide), 1.0)] {
        let along = |a: f32, b: f32| if way > 0.0 { [a, b] } else { [-b, -a] };
        slab(s, shed, f, along(rear, from), [FOOT, 2.0], [-0.3, 0.0]);
        slab(s, shed, f, along(from, to - 0.31), [FOOT, 2.8], [-0.3, 0.0]);
    }
    SITE.slope(
        s,
        under,
        &[
            [0.0, 1.95, rear],
            [wide, 1.95, rear],
            [wide, 1.9, from],
            [0.0, 1.9, from],
        ],
    );
    SITE.cuboid(s, C(0x6a3a30), [2.8, 6.5], [3.7, 4.1], [rear + 0.3, rear + 1.9]);
    for u in [3.1, 6.2] {
        SITE.cuboid(s, IRON, [u - 0.05, u + 0.05], [1.95, 3.7], [rear + 1.0, rear + 1.1]);
    }
    for u in [7.7, 9.3] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.4, u + 0.4], [1.9, 2.8], [rear + 0.4, rear + 1.2]);
    }
    let tin = [C(0x97999a), C(0x6d6f70)];
    for u in [-0.12, wide + 0.12] {
        SITE.slope(
            s,
            tin,
            &[
                [middle, 4.62, from - 0.1],
                [middle, 4.62, to + 0.12],
                [u, 2.74, to + 0.12],
                [u, 2.74, from - 0.1],
            ],
        );
    }
    let end = [
        [-wide, FOOT],
        [-0.02, FOOT],
        [-0.02, 2.74],
        [-middle, 4.56],
        [-wide, 2.74],
    ];
    prism(s, shed, SITE.behind(to), &end, [-0.3, 0.0]);
    let near = [[0.02, 1.9], [wide, 1.9], [wide, 2.74], [middle, 4.56], [0.02, 2.74]];
    prism(s, shed, SITE.facing(from), &near, [-0.2, 0.0]);
    let f = SITE.behind(to);
    slab(s, C(0x565c60), f, [-7.0, -4.0], [-3.0, 0.2], [0.0, 0.05]);
    for i in 1..8 {
        let y = -3.0 + 0.4 * i as f32;
        slab(s, C(0x3f4448), f, [-6.98, -4.02], [y - 0.01, y + 0.01], [0.05, 0.06]);
    }
}

/// Black iron over the way to the alley.
fn gate(s: &mut Scene) {
    let f = SITE.facing(0.8);
    let (a, b) = (ROW.wide + 0.04, 13.9);
    for y in [-2.2, -0.2, 0.0] {
        slab(s, IRON, f, [a, b], [y, y + 0.05], [-0.025, 0.025]);
    }
    let count = 24;
    for i in 0..=count {
        let u = a + 0.02 + (b - a - 0.04) * i as f32 / count as f32;
        let post = i % 12 == 0;
        let half = if post { 0.04 } else { 0.011 };
        slab(
            s,
            IRON,
            f,
            [u - half, u + half],
            [-2.45, if post { 0.22 } else { 0.12 }],
            [-half - 0.02, half + 0.02],
        );
    }
}
