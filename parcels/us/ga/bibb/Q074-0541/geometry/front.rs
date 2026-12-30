//! The four fronts, the landing before two of them, the other walls and the roofs.

use super::*;

const WHITE: Ink = C(0xc9c6bb);
const IRON: Ink = C(0x1d1e20);
const MEMBRANE: Ink = C(0xd5d2c8);
const SET: f32 = -0.1;
/// The head of the shop front of the bookstore, and the top of the ledge over it.
const HEAD: f32 = 20.4;
const LEDGE: f32 = 20.85;

pub fn doors() -> [Door; 2] {
    let leaf = |id, u: f32, way: f32| Door {
        id,
        label: "Bookmark Badger",
        hinge: SITE.p3(u, FLOOR, 0.1),
        along: SITE.0.u * way,
        into: SITE.0.v,
        width: LEAF,
        height: 2.5,
        mat: Mat::Sage,
        panes: 1,
        open: false,
    };
    [
        leaf("bears_books_west", WAY[0] + 0.035, 1.0),
        leaf("bears_books_east", WAY[1] - 0.035, -1.0),
    ]
}

/// The heights of the ramp's rail and floor at a place along the street.
fn slope(u: f32) -> f32 {
    let end = map::ground(SITE.at(LANDING[2], EDGE / 2.0)) + 0.02;
    FLOOR + (end - FLOOR) * ((u - LANDING[1]) / (LANDING[2] - LANDING[1])).clamp(0.0, 1.0)
}

pub fn landing(m: &mut Model) {
    let [a, b, c] = LANDING;
    m.floor(
        SITE.plan([a, EDGE, b, -0.02]),
        FLOOR - 0.005,
        0.7,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([WAY[0], -0.04, WAY[1], 0.02]),
        FLOOR - 0.002,
        0.3,
        Mat::Steel,
        Mat::Concrete,
    );
    let v = (EDGE - 0.02) / 2.0;
    m.ramp(
        SITE.at(b - 0.02, v),
        SITE.at(c, v),
        -EDGE - 0.02,
        FLOOR - 0.006,
        slope(c),
        0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.light(SITE.at((WAY[0] + WAY[1]) / 2.0, -0.6), 20.0, 8_000.0, 5.0);
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    grey(s, f);
    blue(s, f);
    books_front(s, f);
    red(s, f);
    railing(s);
    rest(s);
}

/// A window with a pale board round it, behind the face of the wall.
fn framed(s: &mut Scene, f: Face, w: &Gap, how: Sash) {
    glazed(s, f, w, 0.12, how);
    slab(
        s,
        WHITE,
        f,
        [w.u - w.half - 0.06, w.u + w.half + 0.06],
        [w.foot - 0.1, w.foot - 0.008],
        [-0.1, 0.06],
    );
}

/// Number 841, whose front no photo shows: plain, with a door between two windows.
fn grey(s: &mut Scene, f: Face) {
    let h = &HOUSES[0];
    let above = [2.3, 4.05, 5.8].map(|u| Gap::new(u, 0.5, [21.6, 23.2], 0.0));
    let below = [
        Gap::new(2.1, 0.75, [18.1, 20.0], 0.0),
        Gap::new(6.0, 0.75, [18.1, 20.0], 0.0),
    ];
    let all: Vec<_> = above.iter().chain(&below).copied().collect();
    brickwork(s, h.wall, f, [0.75, 7.3], [FOOT, h.top], 0.3, &all);
    for w in &all {
        framed(
            s,
            f,
            w,
            Sash {
                frame: WHITE,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
    }
    slab(s, WHITE, f, [3.4, 4.7], [17.1, 19.7], [0.0, 0.03]);
    slab(s, C(0x4a4d4e), f, [3.5, 4.6], [17.1, 19.6], [0.0, 0.045]);
    slab(s, WHITE, f, [0.75, 7.3], [h.top - 0.12, h.top], [0.0, 0.05]);
}

fn blue(s: &mut Scene, f: Face) {
    let h = &HOUSES[1];
    let windows = [
        Gap::new(8.5, 0.55, [17.95, 20.2], 0.0),
        Gap::new(13.2, 0.55, [17.95, 20.2], 0.0),
    ];
    let door = Gap::new(10.9, 1.1, [FOOT, 20.2], 0.0);
    brickwork(
        s,
        h.wall,
        f,
        [7.3, 14.75],
        [FOOT, h.top - 0.55],
        0.3,
        &[windows[0], door, windows[1]],
    );
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: PALE,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        slab(
            s,
            C(0x1d3a4a),
            f,
            [w.u - 0.65, w.u + 0.65],
            [17.8, 17.942],
            [-0.1, 0.08],
        );
    }
    for u in [8.5, 10.85, 13.2] {
        slab(s, PALE, f, [u - 0.62, u + 0.62], [20.9, 21.45], [0.0, 0.02]);
    }
    let y = Levels {
        foot: 17.02,
        sill: 17.85,
        bar: 19.65,
        head: 20.2,
    };
    let coat = Coat {
        post: PALE,
        frame: PALE,
        field: PALE,
        line: WHITE,
        rim: PALE,
        glass: GLASS,
    };
    shopfront(s, f, [9.8, SET], y, coat, &[(Bay::Pair, 2.2, SET)]);
    slab(s, WHITE, f, [9.8, 12.0], [FOOT, 17.02], [-0.3, -0.02]);
    cornice(
        s,
        f,
        [7.3, 14.75],
        &Cornice {
            y: [h.top - 0.55, h.top],
            out: 0.25,
            board: PALE,
            shelf: PALE,
            brackets: Some((WHITE, 0.18, 0.09)),
            teeth: None,
        },
    );
}

fn books_front(s: &mut Scene, f: Face) {
    let h = &HOUSES[2];
    let windows = [16.0, 17.75, 19.5, 21.25].map(|u| Gap::new(u, 0.47, [22.25, 24.65], 0.16));
    brickwork(s, h.wall, f, [14.75, 22.55], [LEDGE, h.top - 0.55], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: PALE,
                glass: GLASS,
                panes: [2, 1],
                blind: Some((C(0xc3cad0), 0.95)),
            },
        );
        hood(s, C(0x7f3f2c), f, w, 0.2, 0.0, 0.03);
    }
    slab(s, C(0xb9b3a2), f, [14.75, 22.55], [22.1, 22.242], [0.0, 0.09]);
    // A band of brick laid in blocks that turn.
    for i in 0..15 {
        let u = 15.0 + 0.5 * i as f32;
        for k in 0..4 {
            let line = C(0x74382a);
            if i % 2 == 0 {
                panel(
                    s,
                    line,
                    f,
                    [u, u + 0.42],
                    [21.32 + 0.12 * k as f32, 21.335 + 0.12 * k as f32],
                    0.004,
                );
            } else {
                panel(
                    s,
                    line,
                    f,
                    [u + 0.05 + 0.1 * k as f32, u + 0.065 + 0.1 * k as f32],
                    [21.27, 21.75],
                    0.004,
                );
            }
        }
    }
    cornice(
        s,
        f,
        [14.75, 22.55],
        &Cornice {
            y: [h.top - 0.6, h.top],
            out: 0.35,
            board: PALE,
            shelf: PALE,
            brackets: None,
            teeth: None,
        },
    );
    // The ledge over the shop front.
    slab(s, CREAM, f, [14.75, 22.55], [HEAD, LEDGE - 0.12], [-0.3, 0.05]);
    slab(s, CREAM, f, [14.75, 22.55], [LEDGE - 0.12, LEDGE], [-0.3, 0.22]);
    for u in [[14.75, 15.2], [22.3, 22.55]] {
        slab(s, CREAM, f, u, [FOOT, HEAD], [-0.3, 0.0]);
    }
    let coat = Coat {
        post: GREEN,
        frame: CREAM,
        field: CREAM,
        line: PALE,
        rim: GREEN,
        glass: M(Mat::ClearGlass),
    };
    let y = Levels {
        foot: FLOOR - 0.6,
        sill: FLOOR + 0.72,
        bar: HEAD,
        head: HEAD,
    };
    shopfront(s, f, [15.2, SET], y, coat, &[(Bay::Glass, 1.8, SET)]);
    shopfront(s, f, [19.18, SET], y, coat, &[(Bay::Glass, 1.84, SET)]);
    let over = Levels {
        foot: LINTEL,
        sill: LINTEL + 0.06,
        bar: HEAD,
        head: HEAD,
    };
    shopfront(s, f, [WAY[0], SET], over, coat, &[(Bay::Glass, WAY[1] - WAY[0], SET)]);
    // The bars across the large windows.
    for [a, b] in [[15.2, 17.0], [19.18, 21.02]] {
        let m = (a + b) / 2.0;
        slab(
            s,
            GREEN,
            f,
            [m - 0.025, m + 0.025],
            [FLOOR + 0.78, HEAD],
            [SET - 0.03, SET + 0.03],
        );
        slab(
            s,
            GREEN,
            f,
            [a + 0.07, b - 0.07],
            [FLOOR + 1.95, FLOOR + 2.0],
            [SET - 0.026, SET + 0.026],
        );
    }
    // The way to the upper floor, shut.
    let side = Levels {
        foot: FLOOR,
        sill: FLOOR + 0.85,
        bar: LINTEL,
        head: HEAD,
    };
    shopfront(
        s,
        f,
        [21.32, SET],
        side,
        Coat {
            frame: GREEN,
            field: GREEN,
            line: C(0x334b47),
            glass: GLASS,
            ..coat
        },
        &[(Bay::Door, 0.98, SET)],
    );
    // Slender square pillars with a round flower at half their height.
    for (u, wide) in [(17.14, 0.28), (19.03, 0.3), (21.17, 0.3)] {
        slab(s, CREAM, f, [u - wide / 2.0, u + wide / 2.0], [FOOT, HEAD], [-0.3, 0.0]);
        slab(
            s,
            CREAM,
            f,
            [u - wide / 2.0 + 0.03, u + wide / 2.0 - 0.03],
            [FLOOR, HEAD - 0.3],
            [0.0, 0.07],
        );
        slab(
            s,
            CREAM,
            f,
            [u - wide / 2.0, u + wide / 2.0],
            [FLOOR, FLOOR + 0.35],
            [0.0, 0.1],
        );
        slab(
            s,
            CREAM,
            f,
            [u - wide / 2.0, u + wide / 2.0],
            [HEAD - 0.3, HEAD - 0.12],
            [0.0, 0.12],
        );
        disc(s, PALE, f, [u, FLOOR + 1.6], 0.09, 0.085);
        disc(s, CREAM, f, [u, FLOOR + 1.6], 0.05, 0.092);
    }
    for (i, n) in ["8", "3", "5"].into_iter().enumerate() {
        s.letters(
            Mat::Charcoal,
            n,
            f.p(19.03, FLOOR + 2.75 - 0.2 * i as f32, 0.076),
            f.right,
            f.out,
            0.02,
        );
    }
    // The sign on its scrolled arm, over the doors.
    let u = 18.1;
    SITE.cuboid(s, IRON, [u - 0.02, u + 0.02], [20.95, 21.95], [-0.04, 0.0]);
    SITE.cuboid(s, IRON, [u - 0.015, u + 0.015], [21.2, 21.24], [-1.27, -0.04]);
    let own = SITE.right(u + 0.02);
    for (a, b) in [([-0.05, 21.8], [-0.5, 21.42]), ([-0.5, 21.42], [-1.2, 21.24])] {
        bar(s, IRON, own, a, b, 0.03, [-0.035, -0.005]);
    }
    let y = [20.62, 21.12];
    SITE.cuboid(s, CREAM, [u - 0.014, u + 0.014], y, [-1.15, -0.24]);
    for (f, at) in [(SITE.right(u + 0.014), -0.695), (SITE.left(u - 0.014), 0.695)] {
        s.letters(Mat::Teal, "BOOKMARK", f.p(at, 20.92, 0.004), f.right, f.out, 0.017);
        s.letters(Mat::Orange, "BADGER", f.p(at, 20.73, 0.004), f.right, f.out, 0.012);
    }
}

fn red(s: &mut Scene, f: Face) {
    let h = &HOUSES[3];
    let windows = [
        Gap::new(24.08, 0.45, [20.95, 22.9], 0.0),
        Gap::new(26.63, 0.45, [20.95, 22.9], 0.0),
    ];
    let shop = Gap::new(25.6, 2.65, [FOOT, 19.95], 0.0);
    let all = [windows[0], shop, windows[1]];
    brickwork(s, h.wall, f, [22.55, 28.7], [FOOT, h.top], 0.3, &all);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: WHITE,
                glass: GLASS,
                panes: [1, 1],
                blind: Some((C(0x9fa9b3), 0.95)),
            },
        );
        slab(
            s,
            h.wall,
            f,
            [w.u - 0.55, w.u + 0.55],
            [w.foot - 0.1, w.foot - 0.008],
            [-0.1, 0.06],
        );
    }
    slab(s, WHITE, f, [22.55, 28.73], [h.top - 0.06, h.top + 0.02], [-0.32, 0.06]);
    slab(
        s,
        C(0x8f3832),
        f,
        [22.55, 28.7],
        [h.top - 0.45, h.top - 0.3],
        [0.0, 0.04],
    );
    // The shop front: two doors and two windows, all with a light over them.
    let (a, b) = (22.95, 28.25);
    slab(s, CREAM, f, [a, b], [FOOT, 19.95], [-0.3, SET]);
    for [c, d] in [[23.12, 24.0], [24.42, 25.55], [25.8, 26.68], [26.92, 28.08]] {
        slab(s, C(0x223a44), f, [c, d], [19.35, 19.8], [SET, SET + 0.03]);
        slab(s, GLASS, f, [c + 0.06, d - 0.06], [19.41, 19.74], [SET, SET + 0.037]);
    }
    let blue = C(0x33566a);
    for [c, d] in [[23.12, 24.0], [25.8, 26.68]] {
        let y = slope((c + d) / 2.0);
        slab(s, blue, f, [c, d], [y, 19.02], [SET, SET + 0.04]);
        slab(s, GLASS, f, [c + 0.15, d - 0.15], [y + 0.95, 18.87], [SET, SET + 0.047]);
        slab(
            s,
            C(0x2a485a),
            f,
            [c + 0.15, d - 0.15],
            [y + 0.2, y + 0.75],
            [SET, SET + 0.047],
        );
    }
    for [c, d] in [[24.42, 25.55], [26.92, 28.08]] {
        slab(s, blue, f, [c, d], [17.75, 19.0], [SET, SET + 0.03]);
        slab(s, GLASS, f, [c + 0.07, d - 0.07], [17.82, 18.93], [SET, SET + 0.037]);
    }
    s.letters(
        Mat::Charcoal,
        "827",
        f.p(24.98, 19.18, SET + 0.006),
        f.right,
        f.out,
        0.02,
    );
}

/// Black pipes on posts along the landing and down beside the ramp, and across between the two.
fn railing(s: &mut Scene) {
    let f = SITE.facing(EDGE + 0.05);
    let [a, b, c] = LANDING;
    for [p, q] in [[a + 0.1, b], [b, c]] {
        for up in [0.3, 0.62, 0.95] {
            bar(
                s,
                IRON,
                f,
                [p, slope(p) + up],
                [q, slope(q) + up],
                0.045,
                [-0.022, 0.022],
            );
        }
    }
    let count = 10;
    for i in 0..=count {
        let u = a + 0.13 + (c - a - 0.18) * i as f32 / count as f32;
        slab(
            s,
            IRON,
            f,
            [u - 0.023, u + 0.023],
            [slope(u) - 0.05, slope(u) + 0.97],
            [-0.024, 0.024],
        );
    }
}

fn rest(s: &mut Scene) {
    for (i, h) in HOUSES.iter().enumerate() {
        let count = h.plan.len();
        let parapet = h.roof + 0.3;
        // All its walls but the one on the street.
        for k in 1..count {
            let (a, b) = (h.plan[k], h.plan[(k + 1) % count]);
            let (f, long) = side(SITE.at(a[0], a[1]), SITE.at(b[0], b[1]));
            let u = [
                if k == 1 { 0.31 } else { 0.0 },
                if k == count - 1 { long - 0.31 } else { long },
            ];
            slab(s, h.wall, f, u, [FOOT, parapet], [-0.3, 0.0]);
            slab(s, C(0xb9b7ae), f, u, [parapet, parapet + 0.06], [-0.31, 0.03]);
        }
        let [p, q] = [h.plan[0][0], h.plan[1][0]];
        slab(
            s,
            h.wall,
            SITE.behind(0.31),
            [0.02 - q, -p - 0.02],
            [h.roof - 0.1, h.top - 0.03],
            [-0.02, 0.0],
        );
        SITE.level(s, MEMBRANE, h.plan, h.roof + 0.002 * i as f32, true);
    }
    for [u, v, r, y] in [
        [9.4, 4.5, 0.45, 21.1],
        [10.9, 5.4, 0.45, 21.1],
        [12.4, 6.3, 0.45, 21.1],
        [11.2, 8.2, 0.45, 21.1],
        [18.0, 9.0, 0.3, 25.0],
        [19.6, 16.5, 0.4, 25.0],
        [19.0, 21.0, 0.4, 25.0],
        [25.0, 4.0, 0.35, 23.8],
    ] {
        SITE.cuboid(s, C(0x8f9391), [u - r, u + r], [y - 0.05, y + 0.8], [v - r, v + r]);
    }
}
