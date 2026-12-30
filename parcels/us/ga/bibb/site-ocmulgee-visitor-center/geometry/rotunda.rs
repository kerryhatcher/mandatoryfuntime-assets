//! The rotunda: a square room with round corners, whose upper part stands on beams between eight columns and has a band of glass blocks
//! under its ceiling. In front of it is the porch of glass blocks, and under it the room where children learn.

use super::*;

/// The outer wall, and the one of the upper part: half its width and the radius of its corners.
const OUTER: [f32; 2] = [7.42, 3.8];
const UPPER: [f32; 2] = [6.1, 2.5];
const THICK: [f32; 2] = [0.45, 0.4];
/// The ceiling of the bays round the room, that of the way to the south window, and that of the room.
const BAY: f32 = MAIN + 2.75;
const SOUTH: f32 = MAIN + 3.7;
const CEILING: f32 = 16.9;
const LEDGE: f32 = 15.2;
/// The glass blocks: foot and top.
const BAND: [f32; 2] = [15.97, 16.86];
/// The red band of scrolls, and how far from the middle of a side it begins.
const FRIEZE: [f32; 2] = [13.75, 14.42];
const FROM: f32 = 2.75;
/// The porch: how far it comes out from the middle of the rotunda, half its width, and its height.
const PORCH: [f32; 3] = [9.5, 1.9, MAIN + 3.9];
/// The places of the columns beside each way in.
const COLUMN: [f32; 2] = [1.75, 5.72];

/// The outline of a square with round corners.
pub fn rounded(half: f32, r: f32) -> Vec<[f32; 2]> {
    (0..4)
        .flat_map(|k| {
            let [x, y] = [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]][k].map(|t: f32| t * (half - r));
            (0..=BENDS).map(move |i| {
                let a = (90.0 * (k as f32 + i as f32 / BENDS as f32)).to_radians();
                [x + r * a.cos(), y + r * a.sin()]
            })
        })
        .collect()
}

/// The sides, each from its left end to its right one as seen from outside: south, east, north and west.
fn sides([half, r]: [f32; 2]) -> [[[f32; 2]; 2]; 4] {
    let s = half - r;
    [
        [[-s, -half], [s, -half]],
        [[half, -s], [half, s]],
        [[s, half], [-s, half]],
        [[-half, s], [-half, -s]],
    ]
}

pub fn runs() -> Vec<Run> {
    let mut all = Vec::new();
    let [main, low] = [within(PLASTER, MAIN), within(C(0xdfd9c6), LOW)];
    for (k, [a, b]) in sides(OUTER).into_iter().enumerate() {
        let wall = Wall2::new(a, b, [OUTSIDE, main], THICK[0], [SPLIT, LEDGE]);
        all.push(
            match k {
                0 => wall.hole(0.0, 2.75, [MAIN + 0.55, MAIN + 3.6], Fill::Glass(3)),
                1 => wall.open(0.0, 2.2, MAIN, 2.3),
                2 => wall.hole(
                    0.0,
                    1.9,
                    [MAIN, MAIN + 2.12],
                    Fill::Pair(
                        Leaf {
                            id: "ocmulgee_shop_left",
                            label: "Gift shop door",
                            mat: Mat::Steel,
                            panes: 1,
                            back: false,
                            left: true,
                            open: true,
                        },
                        "ocmulgee_shop_right",
                    ),
                ),
                _ => wall.open(0.0, 2.2, MAIN, 2.33),
            }
            .run(),
        );
        let wall = Wall2::new(a, b, [within(PLASTER, LOW), low], THICK[0], [LOW - 0.5, SPLIT]);
        let (id, label) = [
            ("ocmulgee_lab_south", "Rangers' office door"),
            ("ocmulgee_lab_east", "Artifact storage door"),
            ("ocmulgee_lab_north", "Workshop door"),
            ("ocmulgee_lab_west", "Discovery Lab door"),
        ][k];
        all.push(wall.door(0.0, LOW, id, label).run());
    }
    for (k, [a, b]) in sides(UPPER).into_iter().enumerate() {
        let wall = Wall2::new(
            a,
            b,
            [
                OUTSIDE,
                Side {
                    floor: Some(BAY),
                    trim: PLASTER,
                    ..main
                },
            ],
            THICK[1],
            [BAY, 17.3],
        );
        all.push(
            if k == 0 {
                wall.hole(0.0, 3.1, [BAY + 0.03, SOUTH], Fill::Open)
            } else {
                wall
            }
            .run(),
        );
    }
    let [out, half, high] = PORCH;
    let glass = Side {
        wall: BLOCK,
        trim: ALU,
        kind: Kind::Plain,
        floor: Some(MAIN),
    };
    let wall = |a, b| Wall2::new(a, b, [glass, glass], 0.2, [SPLIT, high]);
    let pair = Fill::Pair(
        Leaf {
            id: "ocmulgee_front_left",
            label: "Visitor center door",
            mat: Mat::Steel,
            panes: 1,
            back: false,
            left: true,
            open: false,
        },
        "ocmulgee_front_right",
    );
    all.push(
        wall([out, -half], [out, half])
            .hole(0.0, 1.95, [MAIN, MAIN + 2.2], pair)
            .run(),
    );
    all.push(wall([7.4, -half], [out, -half]).run());
    all.push(wall([out, half], [7.4, half]).run());
    all
}

fn corners([half, r]: [f32; 2], thick: f32, y: [f32; 2], ink: [Ink; 3]) -> impl Iterator<Item = Arc> {
    (0..4).map(move |k| Arc {
        at: [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]][k].map(|t: f32| t * (half - r)),
        r: [r - thick, r],
        turn: [90.0 * k as f32, 90.0 * (k + 1) as f32],
        y,
        ink,
    })
}

pub fn arcs() -> Vec<Arc> {
    let inks = [PLASTER, WHITE, ALU];
    corners(OUTER, THICK[0], [SPLIT, LEDGE], inks)
        .chain(corners(
            OUTER,
            THICK[0],
            [LOW - 0.5, SPLIT],
            [C(0xdfd9c6), PLASTER, WHITE],
        ))
        .chain(corners(UPPER, THICK[1], [BAY, 17.3], inks))
        .collect()
}

pub fn build(m: &mut Model) {
    m.floor(
        HALL.plan([7.33, -PORCH[1], PORCH[0], PORCH[1]]),
        MAIN + 0.003,
        0.25,
        Mat::Butter,
        Mat::Stucco,
    );
    let [s, d] = COLUMN;
    for k in 0..4 {
        for way in [-1.0, 1.0] {
            let turn = |s: f32, d: f32| [[s, -d], [d, s], [s, d], [-d, s]][k];
            let [u, v] = turn(s * way, d);
            m.solid(Mat::Trim, outdoors::round(HALL.at(u, v), 0.36, 16), MAIN, CEILING);
            let top = if k == 0 { SOUTH } else { BAY };
            let ([a, b], [c, e]) = (
                turn(s * way - 0.13, d + 0.2),
                turn(s * way + 0.13, OUTER[0] - THICK[0] + 0.05),
            );
            boxed(m, Mat::Trim, [a.min(c), b.min(e), a.max(c), b.max(e)], [MAIN, top]);
        }
    }
}

/// How far a square with round corners reaches at a distance from its middle line.
fn reach([half, r]: [f32; 2], x: f32) -> f32 {
    let over = (x.abs() - (half - r)).max(0.0);
    half - r + (r * r - over * over).max(0.0).sqrt()
}

pub fn draw(s: &mut Scene) {
    let line = |[half, r]: [f32; 2], less: f32| rounded(half - less, r - less);
    HALL.level(s, CARPET, &line(OUTER, 0.44), MAIN + 0.012, true);
    HALL.level(s, C(0xe4e2d8), &line(UPPER, 0.39), CEILING, false);
    HALL.level(s, C(0xb3afa3), &line(UPPER, 0.2), 17.1, true);
    for i in -9..=9 {
        let x = i as f32 * 0.61;
        let e = reach([UPPER[0] - 0.4, UPPER[1] - 0.4], x);
        for (u, v) in [([x - 0.01, x + 0.01], [-e, e]), ([-e, e], [x - 0.01, x + 0.01])] {
            HALL.level(
                s,
                C(0xbdbab0),
                &[[u[0], v[0]], [u[1], v[0]], [u[1], v[1]], [u[0], v[1]]],
                CEILING - 0.008 - if u[1] > 1.0 { 0.004 } else { 0.0 },
                false,
            );
        }
    }
    // The ledge outside, and the ceiling of the bays.
    for (outer, inner, y, toward) in [
        (line(OUTER, 0.44), line(UPPER, 0.0), 15.0, true),
        (line(OUTER, 0.44), line(UPPER, 0.0), BAY + 0.004, false),
    ] {
        let n = outer.len();
        for i in 0..n {
            let j = (i + 1) % n;
            if !toward && i == 3 * (BENDS + 1) - 1 {
                // The way to the south window is higher.
                for u in [-1.0, 1.0] {
                    let x = 1.62 * u;
                    let [p, q] = [outer[if u < 0.0 { i } else { j }], inner[if u < 0.0 { i } else { j }]];
                    HALL.level(s, PLASTER, &[p, [x, p[1]], [x, q[1]], q], y, false);
                }
                HALL.level(
                    s,
                    PLASTER,
                    &[
                        [-1.62, outer[i][1]],
                        [1.62, outer[i][1]],
                        [1.62, inner[i][1]],
                        [-1.62, inner[i][1]],
                    ],
                    SOUTH,
                    false,
                );
                continue;
            }
            HALL.level(
                s,
                if toward { C(0xb3afa3) } else { PLASTER },
                &[outer[i], outer[j], inner[j], inner[i]],
                y,
                toward,
            );
        }
    }
    for (k, [a, b]) in sides(UPPER).into_iter().enumerate() {
        let (f, long) = edge(a, b);
        let middle = long / 2.0;
        for u in [
            [0.1, middle - 1.75],
            [middle - 1.3, middle + 1.3],
            [middle + 1.75, long - 0.1],
        ] {
            blocks(s, f, u, BAND, 0.02);
            blocks(
                s,
                Face::new(f.p(0.0, 0.0, -THICK[1]), -f.out),
                [-u[1], -u[0]],
                BAND,
                0.02,
            );
        }
        slab(s, ALU, f, [0.0, long], [17.2, 17.33], [-0.42, 0.04]);
        // The band of scrolls ends before the middle of each side.
        let (f, long) = edge(sides(OUTER)[k][0], sides(OUTER)[k][1]);
        let end = long / 2.0 - FROM;
        for u in [[0.0, end], [long - end, long]] {
            slab(s, RED, f, u, FRIEZE, [-0.02, 0.03]);
            scroll(s, f, (u[0] + u[1]) / 2.0, end);
        }
        slab(s, ALU, f, [0.0, long], [LEDGE - 0.1, LEDGE + 0.03], [-0.47, 0.04]);
        // The red foot on the terrace.
        let parts: &[[f32; 2]] = match k {
            0 => &[[0.0, 2.17], [5.07, 7.24]],
            1 => &[[0.0, 1.72], [5.52, 7.24]],
            3 => &[[5.45, 7.24]],
            _ => &[],
        };
        for &[a, b] in parts {
            slab(s, RED, f, [a, b], [TERRACE + 0.13, TERRACE + 0.78], [-0.02, 0.03]);
            slab(s, GREY, f, [a, b], [TERRACE, TERRACE + 0.13], [-0.02, 0.04]);
        }
    }
    for arc in corners(OUTER, THICK[0], [SPLIT, LEDGE], [RED; 3]) {
        arc.band(s, RED, OUTER[1] + 0.03, FRIEZE, true);
        for (i, w) in arc.line(OUTER[1] + 0.03).windows(2).enumerate() {
            let (p, q) = (HALL.at(w[0][0], w[0][1]), HALL.at(w[1][0], w[1][1]));
            let m = arc.place(20.0, (i as f32 + 0.5) / BENDS as f32);
            let c = p.midpoint(q);
            let out = (HALL.at(m[0], m[1]) - c).normalize();
            scroll(
                s,
                Face::new(Vec3::new(c.x, 0.0, c.y), Vec3::new(out.x, 0.0, out.y)),
                0.0,
                p.distance(q),
            );
            // Thin edges close the band.
        }
        if arc.turn[0] != 90.0 {
            arc.band(s, RED, OUTER[1] + 0.03, [TERRACE + 0.13, TERRACE + 0.78], true);
            arc.band(s, GREY, OUTER[1] + 0.04, [TERRACE, TERRACE + 0.13], true);
        }
    }
    for arc in corners(UPPER, THICK[1], BAND, [BLOCK; 3]) {
        for (i, _) in (0..BENDS).enumerate() {
            for (r, sign) in [(UPPER[1] + 0.005, 1.0), (UPPER[1] - THICK[1] - 0.005, -1.0)] {
                let [a, b] = [i, i + 1]
                    .map(|i| arc.place(r, i as f32 / BENDS as f32))
                    .map(|p| HALL.at(p[0], p[1]));
                let c = a.midpoint(b);
                let m = arc.place(r + 5.0 * sign, (i as f32 + 0.5) / BENDS as f32);
                let out = (HALL.at(m[0], m[1]) - c).normalize();
                let half = a.distance(b) / 2.0;
                if i != 4 {
                    blocks(
                        s,
                        Face::new(Vec3::new(c.x, 0.0, c.y), Vec3::new(out.x, 0.0, out.y)),
                        [-half, half],
                        BAND,
                        0.012,
                    );
                }
            }
        }
    }
    porch(s);
}

/// One scroll of the red band: rings, and strokes that lead from it.
fn scroll(s: &mut Scene, f: Face, u: f32, wide: f32) {
    let ink = C(0x8e2d1c);
    let y = (FRIEZE[0] + FRIEZE[1]) / 2.0;
    for r in [0.09, 0.17, 0.25] {
        ring(s, ink, f, [u, y], r - 0.032, r, [0.03, 0.038]);
    }
    let h = wide / 2.0;
    for (v, way) in [(FRIEZE[0] + 0.03, -1.0), (FRIEZE[1] - 0.03, 1.0)] {
        slab(s, ink, f, [u - h, u + h], [v - 0.012, v + 0.012], [0.03, 0.036]);
        bar(
            s,
            ink,
            f,
            [u - h * way + 0.02 * way, v],
            [u - 0.2 * way, y + 0.16 * way],
            0.03,
            [0.03, 0.037],
        );
    }
}

fn porch(s: &mut Scene) {
    let [out, half, high] = PORCH;
    for (f, u, gap) in [
        (HALL.right(out), [-half, half], true),
        (HALL.facing(-half), [7.44, out], false),
        (HALL.behind(half), [-out, -7.44], false),
    ] {
        let parts = if gap {
            vec![[u[0], -1.07], [1.07, u[1]]]
        } else {
            vec![u]
        };
        for p in parts {
            blocks(s, f, p, [TERRACE + 0.8, MAIN + 3.2], 0.03);
            slab(s, RED, f, p, [TERRACE + 0.13, TERRACE + 0.8], [-0.02, 0.05]);
            slab(s, GREY, f, p, [TERRACE, TERRACE + 0.13], [-0.02, 0.06]);
        }
        if gap {
            blocks(s, f, [-1.07, 1.07], [MAIN + 2.56, MAIN + 3.2], 0.03);
            slab(s, ALU, f, [-1.25, 1.25], [MAIN + 2.36, MAIN + 2.52], [0.0, 0.4]);
        }
        slab(
            s,
            ALU,
            f,
            [u[0] - 0.06, u[1] + 0.06],
            [MAIN + 3.2, high + 0.03],
            [-0.15, 0.09],
        );
        slab(
            s,
            C(0xa3a7a7),
            f,
            [u[0] - 0.07, u[1] + 0.07],
            [MAIN + 3.68, MAIN + 3.72],
            [0.0, 0.1],
        );
    }
    let within = [
        (
            Face::new(HALL.p3(out - 0.2, 0.0, 0.0), HALL.turned(-Vec2::X)),
            [-half + 0.25, half - 0.25],
            true,
        ),
        (HALL.behind(-half + 0.2), [-out + 0.2, -7.44], false),
        (HALL.facing(half - 0.2), [7.44, out - 0.2], false),
    ];
    for (f, u, gap) in within {
        let parts = if gap {
            vec![[u[0], -1.07], [1.07, u[1]]]
        } else {
            vec![u]
        };
        for p in parts {
            blocks(s, f, p, [MAIN + 0.8, MAIN + 3.26], 0.02);
        }
    }
    HALL.level(
        s,
        PLASTER,
        &[
            [7.4, -half + 0.1],
            [out - 0.1, -half + 0.1],
            [out - 0.1, half - 0.1],
            [7.4, half - 0.1],
        ],
        MAIN + 3.26,
        false,
    );
    HALL.level(
        s,
        C(0xb3afa3),
        &[[7.4, -half], [out, -half], [out, half], [7.4, half]],
        high - 0.05,
        true,
    );
    // Yellow tiles, laid aslant.
    for i in -9..=9 {
        let x = i as f32 * 0.3;
        for way in [-1.0, 1.0] {
            let (a, b) = (vec2(-1.0, x - way), vec2(1.0, x + way));
            // Cut off at the walls.
            let cut = |p: Vec2, q: Vec2| {
                let t = ((p.y.clamp(-1.65, 1.65) - p.y) / (q.y - p.y)).clamp(0.0, 1.0);
                p.lerp(q, t)
            };
            let (p, q) = (cut(a, b), cut(b, a));
            if p.distance(q) > 0.1 && p.y.abs() < 1.66 && q.y.abs() < 1.66 {
                let [p, q] = [p, q].map(|p| vec2(8.4 + p.x * 0.95, p.y));
                let side = (q - p).perp().normalize() * 0.006;
                HALL.level(
                    s,
                    C(0xa9935c),
                    &[p - side, q - side, q + side, p + side].map(Into::into),
                    MAIN + if way > 0.0 { 0.012 } else { 0.018 },
                    true,
                );
            }
        }
    }
    // A shield over the door.
    let f = HALL.right(out + 0.09);
    let y = MAIN + 3.5;
    prism(
        s,
        C(0x6b3a22),
        f,
        &[
            [-0.05, y - 0.42],
            [0.05, y - 0.42],
            [0.27, y + 0.1],
            [0.3, y + 0.32],
            [0.0, y + 0.42],
            [-0.3, y + 0.32],
            [-0.27, y + 0.1],
        ],
        [0.0, 0.06],
    );
    prism(
        s,
        C(0xb98a4a),
        f,
        &[[0.0, y - 0.3], [0.2, y + 0.1], [0.0, y + 0.2], [-0.2, y + 0.1]],
        [0.055, 0.075],
    );
}
