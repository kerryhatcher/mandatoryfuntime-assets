//! The fronts on Second Street and on Poplar Street, the ramp, the other walls and the roof.

use super::*;

const PALE: Ink = C(0xa79f8c);
const SHADE: Ink = C(0x8f8775);
const RED: Ink = C(0x7a1420);
const BLACK: Ink = C(0x1d1d1f);
const GLASS: Ink = C(0x39434c);
const WHITE: Ink = C(0xd8d5cb);

const SKY: Ink = C(0x82bddf);
const SHINGLE: Ink = C(0x4b4c4c);
/// The sill and the head of the shop windows, and the ledge over them.
const SILL: f32 = 1.6;
const HEAD: f32 = 4.4;
const LEDGE: f32 = 5.5;
const SET: f32 = -0.1;
const LINTEL: f32 = FLOOR + 2.29;
/// How far the shop windows go along Poplar Street.
const ALONG: [f32; 2] = [0.95, 7.9];
/// The ramp: where it starts and ends along the street, where the landing ends before number 487, and its outer edge.
const RAMP: [f32; 3] = [0.9, 4.15, 15.2];
const EDGE: f32 = -1.45;
const LOW: f32 = 1.1;

pub fn doors() -> [Door; 2] {
    let leaf = |id, u: f32, way: f32| Door {
        id,
        label: "Saffron Sparrow Table",
        hinge: SITE.p3(u, FLOOR, 0.1),
        along: SITE.0.u * way,
        into: SITE.0.v,
        width: LEAF,
        height: 2.25,
        mat: Mat::Charcoal,
        panes: 1,
        open: false,
    };
    [
        leaf("andalusia_south", WAY[0] + 0.005, 1.0),
        leaf("andalusia_north", WAY[1] - 0.005, -1.0),
    ]
}

/// The sloping way up from the corner, and the landing before the doors.
pub fn ramp(m: &mut Model) {
    let v = (EDGE - 0.02) / 2.0;
    m.ramp(
        SITE.at(RAMP[0], v),
        SITE.at(RAMP[1], v),
        -EDGE - 0.02,
        LOW,
        FLOOR - 0.005,
        0.45,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([RAMP[1], EDGE, RAMP[2], -0.02]),
        FLOOR - 0.005,
        0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    // The threshold, between the landing and the floor inside.
    m.floor(
        SITE.plan([WAY[0], -0.02, WAY[1], 0.0]),
        FLOOR - 0.002,
        0.3,
        Mat::Steel,
        Mat::Concrete,
    );
}

pub fn draw(s: &mut Scene) {
    second(s);
    poplar(s);
    awnings(s);
    s.signage(sign);
    railing(s);
    rest(s);
}

fn second(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let windows = [2.05, 4.2, 6.35, 8.5].map(|u| Gap::new(u, 0.5, [5.85, 8.95], 0.36));
    brickwork(s, PALE, f, [0.0, WIDE], [LEDGE, TOP - 0.5], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: BLACK,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        hood(s, BLACK, f, w, 0.17, 0.45, 0.09);
        slab(s, BLACK, f, [w.u - 0.62, w.u + 0.62], [5.7, 5.85], [-0.12, 0.1]);
    }
    // Flat piers between the windows, each with a long sunk panel that is painted red.
    for u in [0.52, 3.12, 5.27, 7.42, 10.1] {
        slab(s, PALE, f, [u - 0.36, u + 0.36], [LEDGE + 0.12, 9.5], [0.0, 0.07]);
        slab(s, RED, f, [u - 0.12, u + 0.12], [6.05, 9.1], [0.0, 0.078]);
        slab(s, SHADE, f, [u - 0.42, u + 0.42], [9.5, 9.66], [0.0, 0.12]);
    }
    // Small sunk panels under the cornice.
    for w in &windows {
        slab(s, SHADE, f, [w.u - 0.42, w.u + 0.42], [9.72, 10.12], [0.0, 0.02]);
        slab(s, C(0x46413a), f, [w.u - 0.36, w.u + 0.36], [9.78, 10.06], [0.0, 0.028]);
    }
    cornice(
        s,
        f,
        [0.0, WIDE],
        &Cornice {
            y: [10.3, TOP],
            out: 0.42,
            board: PALE,
            shelf: PALE,
            brackets: Some((SHADE, 0.45, 0.16)),
            teeth: None,
        },
    );
    // The corner pier, the bands over the glass, and the pier by the neighbour.
    slab(s, PALE, f, [0.0, ALONG[0]], [FOOT, HEAD], [-0.3, 0.004]);
    slab(s, SHADE, f, [-0.03, ALONG[0]], [FOOT, 1.25], [0.0, 0.04]);
    slab(s, PALE, f, [10.35, WIDE], [FOOT, HEAD], [-0.3, 0.0]);
    slab(s, PALE, f, [0.0, WIDE], [HEAD, LEDGE - 0.1], [-0.3, 0.0]);
    slab(s, RED, f, [-0.14, WIDE], [LEDGE - 0.1, LEDGE], [-0.3, 0.14]);
    let coat = Coat {
        post: BLACK,
        frame: BLACK,
        field: C(0x2b2b2e),
        line: BLACK,
        rim: BLACK,
        glass: M(Mat::ClearGlass),
    };
    let y = Levels {
        foot: FOOT + 0.6,
        sill: SILL,
        bar: HEAD,
        head: HEAD,
    };
    shopfront(
        s,
        f,
        [ALONG[0], SET],
        y,
        coat,
        &[(Bay::Glass, 1.7, SET), (Bay::Glass, WAY[0] - ALONG[0] - 1.72, SET)],
    );
    let top = Levels {
        foot: LINTEL,
        sill: LINTEL + 0.06,
        bar: HEAD,
        head: HEAD,
    };
    shopfront(s, f, [WAY[0], SET], top, coat, &[(Bay::Glass, WAY[1] - WAY[0], SET)]);
    shopfront(
        s,
        f,
        [WAY[1] + 0.02, SET],
        y,
        coat,
        &[(Bay::Glass, 1.55, SET), (Bay::Glass, 1.5, SET)],
    );
    // The way to the upper floor, shut.
    let y = Levels {
        foot: FLOOR,
        sill: FLOOR + 0.8,
        bar: FLOOR + 2.2,
        head: HEAD,
    };
    shopfront(
        s,
        f,
        [WAY[1] + 3.07, SET],
        y,
        Coat { glass: GLASS, ..coat },
        &[(Bay::Door, 10.35 - WAY[1] - 3.07, SET)],
    );
    slab(
        s,
        BLACK,
        f,
        [WAY[1] + 3.07, 10.35],
        [FOOT + 0.6, FLOOR - 0.01],
        [-0.2, -0.05],
    );
    s.letters(
        Mat::Trim,
        "497",
        f.p((WAY[0] + WAY[1]) / 2.0, 3.98, SET + 0.03),
        f.right,
        f.out,
        0.03,
    );
}

fn poplar(s: &mut Scene) {
    let f = SITE.left(0.0);
    let windows: Vec<_> = (0..7)
        .map(|i| Gap::new(-(2.0 + 3.2 * i as f32), 0.48, [5.95, 8.2], 0.0))
        .collect();
    let door = Gap::new(-12.9, 0.5, [1.4, 3.55], 0.0);
    brickwork(s, PALE, f, [-REAR, 0.0], [LEDGE, 10.4], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: BLACK,
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        slab(s, BLACK, f, [w.u - 0.66, w.u + 0.66], [8.19, 8.46], [-0.1, 0.08]);
        slab(s, BLACK, f, [w.u - 0.6, w.u + 0.6], [5.82, 5.95], [-0.12, 0.09]);
    }
    cornice(
        s,
        f,
        [-REAR, 0.0],
        &Cornice {
            y: [9.75, 10.62],
            out: 0.3,
            board: PALE,
            shelf: PALE,
            brackets: Some((SHADE, 0.45, 0.16)),
            teeth: None,
        },
    );
    // Under the ledge: brick, but for the shop windows and a door for the staff.
    brickwork(s, PALE, f, [-REAR, -ALONG[1]], [FOOT, LEDGE], 0.3, &[door]);
    slab(s, C(0xb9b19c), f, [-13.4, -12.4], [1.4, 3.55], [-0.14, -0.1]);
    slab(s, SHADE, f, [-13.27, -12.53], [1.55, 3.4], [-0.1, -0.09]);
    slab(s, SHADE, f, [-13.6, -12.2], [3.55, 3.75], [0.0, 0.03]);
    slab(s, PALE, f, [-ALONG[0], 0.0], [FOOT, HEAD], [-0.3, 0.0]);
    slab(s, PALE, f, [-ALONG[1], 0.0], [HEAD, LEDGE - 0.1], [-0.3, 0.0]);
    slab(s, RED, f, [-ALONG[1], 0.14], [LEDGE - 0.1, LEDGE], [-0.3, 0.14]);
    let coat = Coat {
        post: BLACK,
        frame: BLACK,
        field: C(0x2b2b2e),
        line: BLACK,
        rim: BLACK,
        glass: M(Mat::ClearGlass),
    };
    let y = Levels {
        foot: FOOT + 0.6,
        sill: SILL,
        bar: HEAD,
        head: HEAD,
    };
    let each = (ALONG[1] - ALONG[0]) / 4.0;
    shopfront(s, f, [-ALONG[1], SET], y, coat, &[(Bay::Glass, each, SET); 4]);
}

/// Striped awnings along both fronts, that meet at the corner.
fn awnings(s: &mut Scene) {
    const FAR: f32 = 1.2;
    let (high, low, hem) = (LEDGE - 0.12, 3.75, 3.5);
    let step = 0.2;
    // `place` turns a distance along the front and one out from it into the plan.
    let mut row = |end: f32, place: &dyn Fn(f32, f32) -> [f32; 2], f: Face, way: f32| {
        let count = ((end + FAR) / step).round() as usize;
        for i in 0..count {
            let (a, b) = (-FAR + step * i as f32, -FAR + step * (i + 1) as f32);
            let t = |x: f32| (-x / FAR).clamp(0.0, 1.0);
            let corner = |x: f32, t: f32| {
                let [u, v] = place(x, 0.02 + (FAR - 0.02) * t);
                [u, high + (low - high) * t, v]
            };

            let paint = SKY;
            let mut corners = vec![corner(a, t(a)), corner(b, t(b)), corner(b, 1.0)];
            if t(a) < 0.999 {
                corners.push(corner(a, 1.0));
            }
            SITE.slope(s, [paint; 2], &corners);
            slab(
                s,
                paint,
                f,
                if way > 0.0 { [a, b] } else { [-b, -a] },
                [hem, low],
                [FAR - 0.015, FAR],
            );
        }
        let [u, v] = place(end, 0.02);
        let [u1, v1] = place(end, FAR);
        // The closed end.
        let plan = [
            SITE.p3(u, high, v),
            SITE.p3(u1, low, v1),
            SITE.p3(u1, hem, v1),
            SITE.p3(u, hem, v),
        ];
        let out = SITE.turned(Vec2::from(place(end + 1.0, 0.0)) - Vec2::from(place(end, 0.0)));

        sheet3(s, SKY, &plan, plan[0] + out * 900.0);
        sheet3(s, SKY, &plan, plan[0] - out * 900.0);
    };
    row(10.4, &|x, out| [x, -out], SITE.facing(0.0), 1.0);
    row(8.0, &|x, out| [-out, x], SITE.left(0.0), -1.0);
}

/// The tall neon sign at the corner, over the pavement of Poplar Street.
fn sign(s: &mut Scene) {
    let dark = C(0x1f1a1a);
    let v = [0.14, 0.4];
    SITE.cuboid(s, dark, [-1.16, -0.52], [5.95, 9.75], v);
    SITE.cuboid(s, dark, [-1.4, -0.28], [9.75, 10.35], v);
    SITE.cuboid(s, dark, [-1.05, -0.63], [5.83, 5.95], v);
    for y in [6.7, 8.6] {
        SITE.cuboid(s, BLACK, [-0.52, 0.0], [y - 0.04, y + 0.04], [0.23, 0.31]);
    }
    // From the east the north is to the right, and from the west to the left.
    for (f, way) in [(SITE.facing(v[0]), 1.0), (SITE.behind(v[1]), -1.0)] {
        let u = -0.84 * way;

        let name = "SAFFRON SPARROW TABLE";
        let step = 3.35 / name.len() as f32;
        for (i, c) in name.chars().enumerate() {
            s.letters(
                Mat::PaleBlue,
                &c.to_string(),
                f.p(u, 9.4 - step * i as f32, 0.012),
                f.right,
                f.out,
                step / 9.,
            );
        }

        s.letters(Mat::PaleBlue, "497", f.p(u, 10.05, 0.012), f.right, f.out, 0.05);
        for side in [-0.27, 0.27] {
            slab(
                s,
                M(Mat::PaleBlue),
                f,
                [u + side - 0.012, u + side + 0.012],
                [6.05, 9.7],
                [0.0, 0.02],
            );
        }
    }
}

fn railing(s: &mut Scene) {
    let iron = C(0x4a3a34);
    let f = SITE.facing(EDGE + 0.05);
    let at = |u: f32| LOW + (FLOOR - LOW) * ((u - RAMP[0]) / (RAMP[1] - RAMP[0])).clamp(0.0, 1.0);
    let ends = [RAMP[0] + 0.2, RAMP[1], RAMP[2] - 0.05];
    for w in ends.windows(2) {
        for up in [0.5, 0.92] {
            bar(
                s,
                iron,
                f,
                [w[0], at(w[0]) + up],
                [w[1], at(w[1]) + up],
                0.045,
                [-0.022, 0.022],
            );
        }
    }
    let count = 11;
    for i in 0..=count {
        let u = ends[0] + 0.03 + (ends[2] - ends[0] - 0.06) * i as f32 / count as f32;
        slab(
            s,
            iron,
            f,
            [u - 0.022, u + 0.022],
            [at(u) - 0.05, at(u) + 0.93],
            [-0.024, 0.024],
        );
    }
}

fn rest(s: &mut Scene) {
    // Over the neighbour, and at the back.
    let f = SITE.right(WIDE);
    slab(s, PALE, f, [0.31, REAR], [FOOT, 10.95], [-0.3, 0.0]);
    slab(s, WHITE, f, [0.31, REAR], [10.95, 11.02], [-0.34, 0.03]);
    slab(
        s,
        PALE,
        SITE.behind(0.31),
        [0.31 - WIDE, -0.31],
        [10.3, TOP - 0.1],
        [-0.02, 0.0],
    );
    slab(
        s,
        PALE,
        SITE.behind(REAR),
        [0.31 - WIDE, -0.31],
        [FOOT, 10.4],
        [-0.3, 0.0],
    );
    // The ridged roof and the wall across at its end.
    let (ridge, high) = (5.6, 11.6);
    for (u, y) in [(0.3, 10.45), (WIDE - 0.3, 10.75)] {
        SITE.slope(
            s,
            [SHINGLE; 2],
            &[
                [u, y, 0.33],
                [ridge, high, 0.33],
                [ridge, high, REAR - 0.31],
                [u, y, REAR - 0.31],
            ],
        );
    }
    let wall = [
        [0.31, 10.4],
        [WIDE - 0.31, 10.4],
        [WIDE - 0.31, 11.3],
        [ridge, 12.0],
        [0.31, 11.3],
    ];
    prism(s, PALE, SITE.facing(REAR), &wall, [0.0, 0.3]);
    for v in [10.4, 16.4, 22.4] {
        SITE.chimney(s, C(0x7b5446), [0.62, v], [0.28, 0.55], [10.4, 11.75]);
    }
    for [u, v, r] in [[10.0, 22.9, 0.45], [10.0, 21.7, 0.45], [9.9, 20.5, 0.4]] {
        SITE.cuboid(s, C(0x8f9391), [u - r, u + r], [10.7, 11.8], [v - r, v + r]);
    }
    SITE.cuboid(s, C(0x9a9d9c), [8.3, 9.3], [10.9, 11.75], [14.8, 15.7]);
}
