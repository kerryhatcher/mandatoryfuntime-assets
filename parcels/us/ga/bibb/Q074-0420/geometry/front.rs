//! The front on Poplar Street, the other walls, and the roofs.

use super::*;

const MARBLE: Ink = C(0xb9bbbc);
const JOINT: Ink = C(0x92979b);
const VEIN: Ink = C(0xa3a9af);
const TAUPE: Ink = C(0x6f625c);
const DARK: Ink = C(0x574c48);
const PINK: Ink = C(0xbf9b97);
const GLASS: Ink = C(0x37424a);
const MEMBRANE: Ink = C(0xc6c5c0);
/// The top of the front, and the head of the shop fronts.
const TOP: f32 = 7.95;
const HEAD: f32 = 0.93;
/// The way into the dessert shop: at the pavement, at its door, and how deep.
const WAY: [f32; 2] = [3.3, 5.8];
const INNER: [f32; 2] = [3.92, 5.18];
const DEEP: f32 = 1.15;
const LINTEL: f32 = -0.42;

pub fn door() -> Door {
    Door {
        id: "poplar_530_sweets",
        label: "Sugar Kite Scoops",
        hinge: EAST.p3(INNER[0] + 0.12, FLOOR, DEEP),
        along: EAST.0.u,
        into: EAST.0.v,
        width: 1.02,
        height: 2.3,
        mat: Mat::Navy,
        panes: 1,
        open: false,
    }
}

/// Slabs of marble in courses, with their joints and some veins.
fn marble(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [low, high]: [f32; 2], gaps: &[Gap]) {
    brickwork(s, MARBLE, f, [u0, u1], [low, high], 0.3, gaps);
    let clear = |a: f32, b: f32, y: f32| {
        !gaps
            .iter()
            .any(|g| b > g.u - g.half - 0.05 && a < g.u + g.half + 0.05 && y > g.foot - 0.03 && y < g.top() + 0.03)
    };
    let courses = ((high - low) / 0.62).round();
    let tall = (high - low) / courses;
    for row in 0..courses as i32 {
        let y = low + tall * row as f32;
        let mut u = u0 + if row % 2 == 1 { 0.75 } else { 0.0 };
        while u < u1 - 0.05 {
            let end = (u + 1.5).min(u1);
            if row > 0 && clear(u, end, y) {
                slab(s, JOINT, f, [u, end], [y - 0.007, y + 0.007], [0.0, 0.006]);
            }
            if u > u0 + 0.05 && [0.1, 0.5, 0.9].iter().all(|t| clear(u, u, y + tall * t)) {
                slab(
                    s,
                    JOINT,
                    f,
                    [u - 0.006, u + 0.006],
                    [y + 0.007, y + tall - 0.007],
                    [0.0, 0.006],
                );
            }
            let (a, b) = ([u + 0.2, y + 0.12], [(u + 1.0).min(end - 0.1), y + tall - 0.14]);
            if row % 3 != 1 && b[0] > a[0] + 0.3 && clear(a[0], b[0], y + 0.1) && clear(a[0], b[0], y + tall - 0.1) {
                bar(s, VEIN, f, a, b, 0.03, [0.0, 0.004]);
            }
            u = end;
        }
    }
}

pub fn draw(s: &mut Scene) {
    half(s, EAST.facing(0.0), SWEET.wide, &[1.95, 4.75, 7.55]);
    half(s, WEST.facing(0.0), PIZZA.wide, &[1.75, 4.6, 7.45, 10.3]);
    sweets(s);
    pizza(s);
    rest(s);
}

/// The marble over one of the shops, with a pier at each end, a dark band and square windows.
fn half(s: &mut Scene, f: Face, wide: f32, at: &[f32]) {
    let from = 0.02;
    let windows: Vec<Gap> = at.iter().map(|&u| Gap::new(u, 0.68, [2.72, 4.85], 0.0)).collect();
    marble(s, f, [from, wide], [2.02, TOP], &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: PINK,
                glass: GLASS,
                panes: [3, 4],
                blind: None,
            },
        );
        slab(s, TAUPE, f, [w.u - 0.76, w.u + 0.76], [2.64, 2.72], [-0.1, 0.05]);
    }
    let piers = [[from, 0.55], [wide - 0.42, wide]];
    for u in piers {
        marble(s, f.moved(0.0, 0.0, 0.06), u, [FOOT, 0.9], &[]);
        slab(s, MARBLE, f, u, [2.02, TOP + 0.12], [-0.3, 0.06]);
        slab(s, TAUPE, f, u, [0.9, 2.0], [-0.3, 0.16]);
        slab(s, DARK, f, [u[0] + 0.08, u[1] - 0.08], [1.0, 1.9], [0.16, 0.175]);
    }
    let [a, b] = [0.55, wide - 0.42];
    for (y, d) in [([6.3, 6.95], 0.08), ([6.95, 7.05], 0.16), ([7.05, 7.13], 0.24)] {
        slab(s, TAUPE, f, [a, b], y, [0.0, d]);
    }
    slab(s, DARK, f, [a, b], [6.55, 6.6], [0.08, 0.1]);
    slab(s, C(0xa7aaab), f, [a, b], [TOP, TOP + 0.08], [-0.34, 0.05]);
    // The ledge over the shop front.
    slab(s, TAUPE, f, [a, b], [HEAD, 1.72], [-0.3, 0.05]);
    for (y, d) in [([1.3, 1.36], 0.08), ([1.72, 1.84], 0.14), ([1.84, 1.94], 0.22)] {
        slab(s, TAUPE, f, [a, b], y, [0.0, d]);
    }
    slab(s, C(0xb9bcbd), f, [a, b], [1.94, 2.0], [-0.3, 0.27]);
}

const SET: f32 = -0.1;

fn sweets(s: &mut Scene) {
    let f = EAST.facing(0.0);
    let cream = C(0xb9b2a0);
    let coat = Coat {
        post: cream,
        frame: C(0x8b7f77),
        field: C(0x9b8f86),
        line: DARK,
        rim: PINK,
        glass: M(Mat::ClearGlass),
    };
    let y = Levels {
        foot: FLOOR - 0.1,
        sill: -2.05,
        bar: 0.05,
        head: HEAD,
    };
    let side = (WAY[0] - 0.56) / 2.0;
    shopfront(
        s,
        f,
        [0.56, SET],
        y,
        coat,
        &[
            (Bay::Glass, side, SET),
            (Bay::Glass, side, SET),
            (Bay::Glass, INNER[0] - WAY[0], -DEEP),
        ],
    );
    // Over the door and beside it.
    for u in [[INNER[0], INNER[0] + 0.07], [INNER[1] - 0.07, INNER[1]]] {
        slab(s, cream, f, u, [y.foot, HEAD], [-DEEP - 0.05, 0.05 - DEEP]);
    }
    let top = Levels {
        foot: LINTEL,
        sill: LINTEL + 0.12,
        bar: HEAD,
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
    let far = (SWEET.wide - 0.43 - WAY[1]) / 2.0;
    shopfront(
        s,
        f,
        [INNER[1], -DEEP],
        y,
        coat,
        &[
            (Bay::Glass, WAY[1] - INNER[1], SET),
            (Bay::Glass, far, SET),
            (Bay::Glass, far, SET),
        ],
    );
    // Gold words on the glass.
    for (u, word) in [(1.24, "COFFEE"), (2.6, "GELATO"), (6.58, "SHAKES"), (8.14, "SWEETS")] {
        s.letters(Mat::Gold, word, f.p(u, -1.72, SET + 0.03), f.right, f.out, 0.022);
    }
    // The way in is paved, and has a lamp over it.
    EAST.slope(
        s,
        [C(0x8f8c86); 2],
        &[
            [WAY[0], FLOOR + 0.014, 0.0],
            [WAY[1], FLOOR + 0.014, 0.0],
            [INNER[1], FLOOR + 0.014, DEEP - 0.03],
            [INNER[0], FLOOR + 0.014, DEEP - 0.03],
        ],
    );
    let p = EAST.p3(4.55, HEAD - 0.12, 0.55);
    lathe(
        s,
        M(Mat::SignGlow),
        [p.x, p.z],
        &[(p.y, 0.1), (p.y + 0.05, 0.16), (HEAD + 0.02, 0.17)],
        12,
        0.0,
    );
}

fn pizza(s: &mut Scene) {
    let f = WEST.facing(0.0);
    let coat = Coat {
        post: TAUPE,
        frame: C(0x7d706a),
        field: C(0x85786f),
        line: DARK,
        rim: PINK,
        glass: C(0x46545c),
    };
    let y = Levels {
        foot: PIZZA.stoop - 0.1,
        sill: -2.05,
        bar: 0.05,
        head: HEAD,
    };
    slab(s, TAUPE, f, [0.56, 11.62], [HEAD - 0.05, HEAD - 0.002], [-1.2, -0.02]);
    shopfront(
        s,
        f,
        [0.56, SET],
        y,
        coat,
        &[
            (Bay::Glass, 1.31, SET),
            (Bay::Glass, 1.31, SET),
            (Bay::Blind, 0.1, -0.9),
            (Bay::Door, 0.95, -0.9),
            (Bay::Glass, 0.54, -0.9),
            (Bay::Door, 0.95, -0.9),
            (Bay::Blind, 0.1, SET),
        ],
    );
    let each = (PIZZA.wide - 0.43 - 5.82) / 4.0;
    shopfront(s, f, [5.82, SET], y, coat, &[(Bay::Glass, each, SET); 4]);
    // The black sign, and two bent lamps over it.
    slab(s, C(0x17181b), f, [3.0, 6.7], [1.02, 1.66], [0.05, 0.17]);

    s.letters(Mat::Trim, "PINWHEEL", f.p(3.97, 1.34, 0.18), f.right, f.out, 0.032);
    s.letters(Mat::RedLight, "SLICE CO.", f.p(5.66, 1.34, 0.18), f.right, f.out, 0.032);
    for u in [3.9, 5.8] {
        slab(s, C(0x1d1f22), f, [u - 0.02, u + 0.02], [2.26, 2.3], [0.0, 0.42]);
        let p = f.p(u, 0.0, 0.42);
        lathe(
            s,
            C(0x1d1f22),
            [p.x, p.z],
            &[(2.02, 0.2), (2.12, 0.15), (2.2, 0.05), (2.32, 0.03)],
            10,
            0.0,
        );
    }
}

fn rest(s: &mut Scene) {
    let paints = Paints {
        brick: C(0x84523f),
        cap: C(0x98938a),
        roof: MEMBRANE,
        frame: TAUPE,
        glass: GLASS,
    };
    SWEET.sides(
        s,
        &EAST,
        &paints,
        TOP,
        &[1.9, 4.7, 7.5].map(|u| Gap::new(-u, 0.6, [2.4, 4.4], 0.0)),
    );
    PIZZA.sides(
        s,
        &WEST,
        &paints,
        TOP,
        &[2.0, 4.8, 7.6, 10.4].map(|u| Gap::new(-u, 0.6, [2.9, 4.7], 0.0)),
    );
    for (site, wide, rear, doors) in [
        (&EAST, SWEET.wide, SWEET.rear, [2.2, 6.4]),
        (&WEST, PIZZA.wide, PIZZA.rear, [3.2, 8.6]),
    ] {
        for u in doors.into_iter().filter(|u| *u < wide) {
            slab(
                s,
                C(0x4b5258),
                site.behind(rear),
                [-u - 0.5, 0.5 - u],
                [-2.6, -0.4],
                [0.0, 0.05],
            );
        }
    }
    // The eastern roof has a ridge, hipped at both ends.
    let (a, b, middle) = (0.3, SWEET.wide - 0.3, 4.75);
    let (front, back) = ([middle, 8.3, 2.6], [middle, 8.3, 32.0]);
    let eave = |u: f32, v: f32| [u, if u < middle { 6.65 } else { 6.95 }, v];
    let under = [MEMBRANE; 2];
    EAST.slope(s, under, &[eave(a, 0.3), front, back, eave(a, SWEET.rear - 0.28)]);
    EAST.slope(s, under, &[eave(b, 0.3), front, back, eave(b, SWEET.rear - 0.28)]);
    EAST.slope(s, under, &[eave(a, 0.3), eave(b, 0.3), front]);
    EAST.slope(
        s,
        under,
        &[eave(a, SWEET.rear - 0.28), eave(b, SWEET.rear - 0.28), back],
    );
    // The western one steps down behind a hut.
    let step = 18.4;
    let w = PIZZA.wide;
    WEST.slope(
        s,
        under,
        &[
            [0.3, 7.0, 0.3],
            [w - 0.3, 7.0, 0.3],
            [w - 0.3, 6.7, step],
            [0.3, 6.7, step],
        ],
    );
    WEST.slope(
        s,
        under,
        &[
            [0.3, 5.85, step],
            [w - 0.3, 5.85, step],
            [w - 0.3, 5.5, PIZZA.rear - 0.25],
            [0.3, 5.5, PIZZA.rear - 0.25],
        ],
    );
    slab(
        s,
        C(0xa09c92),
        WEST.behind(step),
        [0.31 - w, -0.31],
        [5.8, 6.72],
        [-0.1, 0.0],
    );
    WEST.cuboid(s, C(0xb3b0a6), [4.05, 8.15], [5.6, 8.45], [17.3, 22.3]);
    WEST.cuboid(s, C(0xc9c8c4), [3.95, 8.25], [8.45, 8.55], [17.2, 22.4]);
    for [u, v] in [
        [1.2, 10.2],
        [1.6, 12.9],
        [2.9, 11.6],
        [4.9, 12.7],
        [6.2, 9.0],
        [6.3, 12.0],
        [7.7, 13.6],
        [9.7, 12.1],
        [2.2, 24.9],
        [2.2, 26.3],
        [0.8, 24.4],
        [10.8, 21.8],
        [10.8, 25.5],
    ] {
        let y: f32 = if v < step { 6.8 } else { 5.7 };
        WEST.cuboid(
            s,
            C(0x7e8385),
            [u - 0.38, u + 0.38],
            [y, y + 0.95],
            [v - 0.38, v + 0.38],
        );
    }
    // The low part behind, with a flat roof.
    let low = WEST.behind(36.9);
    slab(s, C(0x84523f), low, [-w, -0.02], [FOOT, 2.0], [-0.3, 0.0]);
    slab(
        s,
        C(0x84523f),
        WEST.right(w),
        [PIZZA.rear, 36.59],
        [FOOT, 1.98],
        [-0.3, 0.0],
    );
    slab(s, C(0x4b5258), low, [-7.2, -4.8], [-2.45, 0.3], [0.0, 0.05]);
    WEST.cuboid(s, MEMBRANE, [0.0, w + 0.04], [2.0, 2.1], [PIZZA.rear + 0.06, 36.95]);
}
