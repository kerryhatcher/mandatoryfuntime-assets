//! The low roofs of grey shingles, their dark red edges, the ceilings under them, and the chimney.

use super::*;

/// The ridge of the long roof runs east, and those of the kitchen, the bedroom wing and the carport north. Each: where the
/// ridge is, its height, and how much the roof falls in a metre to the lower side and to the higher.
const LONG: (f32, f32, [f32; 2]) = (5.8, 56.1, [0.279, 0.279]);
const SPINE: (f32, f32, [f32; 2]) = (9.65, 56.8, [0.2846, 0.278]);
const WING: (f32, f32, [f32; 2]) = (23.05, 55.9, [0.27, 0.27]);
const CARPORT: (f32, f32, [f32; 2]) = (9.8, 56.5, [0.23, 0.23]);
const WALKWAY: (f32, f32, [f32; 2]) = (11.2, 56.17, [0.23, 0.23]);
/// The rafters and the ceiling under them.
const THICK: f32 = 0.17;

fn over((ridge, high, fall): (f32, f32, [f32; 2]), x: f32) -> f32 {
    high - (x - ridge).abs() * fall[usize::from(x > ridge)]
}

/// The ceiling under the long roof, the kitchen's and the bedroom wing's, at `[u, v]`.
pub fn long_under(_: f32, v: f32) -> f32 {
    over(LONG, v) - THICK
}
pub fn spine_under(u: f32, _: f32) -> f32 {
    over(SPINE, u) - THICK
}
pub fn wing_under(u: f32, _: f32) -> f32 {
    over(WING, u) - THICK
}

/// The slopes: two corners at the eaves, and the two over them. Where two roofs meet, each stops at the valley.
fn slopes() -> Vec<[[f32; 3]; 4]> {
    let long = |u: f32, v: f32| [u, over(LONG, v), v];
    let along = |roof: (f32, f32, [f32; 2]), u: f32, v: f32| [u, over(roof, u), v];
    let spine = |u: f32, v: f32| along(SPINE, u, v);
    let mut all = vec![
        [long(0.1, 1.9), long(11.75, 1.9), long(11.75, LONG.0), long(0.1, LONG.0)],
        [
            long(11.75, -1.0),
            long(17.85, -1.0),
            long(17.85, LONG.0),
            long(11.75, LONG.0),
        ],
        [
            long(17.85, 0.6),
            long(28.0, 0.6),
            long(28.0, LONG.0),
            long(17.85, LONG.0),
        ],
        [long(3.5, 10.1), long(0.1, 10.1), long(0.1, LONG.0), long(3.5, LONG.0)],
        [long(3.5, 9.56), long(3.5, 9.56), long(3.5, LONG.0), long(7.19, LONG.0)],
        [
            long(14.5, 8.12),
            long(14.5, 8.12),
            long(12.17, LONG.0),
            long(14.5, LONG.0),
        ],
        [
            long(28.0, 10.1),
            long(14.5, 10.1),
            long(14.5, LONG.0),
            long(28.0, LONG.0),
        ],
        [
            spine(3.5, 17.1),
            spine(3.5, 9.56),
            spine(SPINE.0, 9.56),
            spine(SPINE.0, 17.1),
        ],
        [
            spine(3.5, 9.56),
            spine(3.5, 9.56),
            spine(7.19, LONG.0),
            spine(7.19, 9.56),
        ],
        [
            spine(7.19, 9.56),
            spine(7.19, 4.6),
            spine(SPINE.0, 4.6),
            spine(SPINE.0, 9.56),
        ],
        [
            spine(14.5, 8.12),
            spine(14.5, 17.1),
            spine(SPINE.0, 17.1),
            spine(SPINE.0, 8.12),
        ],
        [
            spine(14.5, 8.12),
            spine(14.5, 8.12),
            spine(12.17, 8.12),
            spine(12.17, LONG.0),
        ],
        [
            spine(12.17, 4.6),
            spine(12.17, 8.12),
            spine(SPINE.0, 8.12),
            spine(SPINE.0, 4.6),
        ],
    ];
    for (roof, eaves, [near, far]) in [
        (WING, [19.3, 27.1], [6.4, 14.0]),
        (CARPORT, [5.9, 14.55], [19.9, 28.4]),
        (WALKWAY, [9.7, 14.55], [17.1, 19.9]),
    ] {
        all.push([
            along(roof, eaves[0], far),
            along(roof, eaves[0], near),
            along(roof, roof.0, near),
            along(roof, roof.0, far),
        ]);
        all.push([
            along(roof, eaves[1], near),
            along(roof, eaves[1], far),
            along(roof, roof.0, far),
            along(roof, roof.0, near),
        ]);
    }
    all
}

/// The parts of the house from afar: the outline, the height of the eaves, and the highest point.
pub fn blocks() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    let part = |r: [f32; 4], eave: f32, top: f32| (wound(SITE.plan(r)), eave, top);
    vec![
        part([0.8, 3.1, 17.5, 8.7], 55.0, 56.1),
        part([17.5, 1.8, 26.8, 8.9], 54.8, 56.1),
        part([20.4, 8.9, 25.9, 13.1], 54.9, 55.9),
        part([5.2, 8.7, 12.0, 16.0], 55.3, 56.8),
        part([10.9, 16.0, 12.0, 20.7], 55.4, 56.1),
    ]
}

/// The roofs with no rooms under them: over the carport, the walk and the porch.
pub fn shelters() -> Vec<(Vec<[f32; 2]>, f32)> {
    [
        ([5.9, 19.9, 14.55, 28.4], 56.5),
        ([12.0, 8.9, 14.5, 19.9], 55.8),
        ([11.7, -1.0, 17.9, 3.1], 55.3),
    ]
    .map(|(r, top)| (wound(SITE.plan(r)), top))
    .to_vec()
}

/// Where the down pipes are, and how high they go.
pub const DOWN: [[f32; 3]; 7] = [
    [14.3, 9.6, 55.2],
    [19.5, 10.3, 54.8],
    [27.0, 9.4, 54.7],
    [5.0, 16.3, 55.2],
    [0.75, 9.2, 54.9],
    [26.9, 1.65, 54.4],
    [17.9, 1.65, 54.4],
];
const SHINGLES: [Ink; 4] = [C(0x6d655b), C(0x756c61), C(0x655d54), C(0x7a7166)];

fn shingled(s: &mut Scene, corners: [[f32; 3]; 4], dice: &mut Dice) {
    let [a, b, c, d] = corners.map(|[u, y, v]| SITE.p3(u, y, v));
    let high = Vec3::Y * 500.0;
    let rows = (a.lerp(b, 0.5).distance(d.lerp(c, 0.5)) / 0.42).ceil() as usize;
    for i in 0..rows {
        let (low, top) = (i as f32 / rows as f32, (i + 1) as f32 / rows as f32);
        let (p, q, r, t) = (a.lerp(d, low), b.lerp(c, low), b.lerp(c, top), a.lerp(d, top));
        let long = r.distance(t).max(p.distance(q)).max(0.1);
        let mut from = 0.0;
        while from < 1.0 {
            let to = (from + (0.8 + 2.2 * dice.roll()) / long).min(1.0);
            let strip = [p.lerp(q, from), p.lerp(q, to), t.lerp(r, to), t.lerp(r, from)];
            sheet3(s, SHINGLES[(dice.roll() * 4.0) as usize % 4], &strip, strip[0] + high);
            from = to;
        }
    }
    let under = [a, b, c, d].map(|p| p - Vec3::Y * 0.09);
    sheet3(s, C(0x43332c), &under, under[0] - high);
}

/// The dark red boards along the edge of a gable, from one eave over the ridge to the other: the face, its places and heights.
fn rakes(s: &mut Scene, f: Face, points: &[[f32; 2]]) {
    for w in points.windows(2) {
        bar(
            s,
            RED,
            f,
            [w[0][0], w[0][1] - 0.1],
            [w[1][0], w[1][1] - 0.1],
            0.22,
            [-0.03, 0.03],
        );
    }
}

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(1952);
    for corners in slopes() {
        shingled(s, corners, &mut dice);
    }
    // The gutters.
    let long = |v: f32| over(LONG, v);
    let gutters = [
        ([0.1, 1.9], [11.7, 1.9], long(1.9)),
        ([11.7, -1.0], [17.9, -1.0], long(-1.0)),
        ([17.9, 0.6], [28.0, 0.6], long(0.6)),
        ([0.1, 10.1], [3.5, 10.1], long(10.1)),
        ([14.5, 10.1], [19.4, 10.1], long(10.1)),
        ([3.5, 9.7], [3.5, 17.1], over(SPINE, 3.5)),
        ([14.5, 8.2], [14.5, 17.1], over(SPINE, 14.5)),
        ([19.3, 10.1], [19.3, 14.0], over(WING, 19.3)),
        ([27.1, 9.9], [27.1, 14.0], over(WING, 27.1)),
        ([5.9, 19.9], [5.9, 28.4], over(CARPORT, 5.9)),
        ([14.55, 17.1], [14.55, 28.4], over(CARPORT, 14.55)),
        ([9.7, 17.1], [9.7, 19.9], over(WALKWAY, 9.7)),
    ];
    for (a, b, y) in gutters {
        let (p, q) = (SITE.p3(a[0], y - 0.07, a[1]), SITE.p3(b[0], y - 0.07, b[1]));
        block(
            s,
            RED,
            (p + q) / 2.0,
            (q - p).normalize(),
            Vec3::new(p.distance(q), 0.14, 0.12),
        );
    }
    // Down pipes.
    for [u, v, y] in DOWN {
        SITE.cuboid(
            s,
            OCHRE,
            [u - 0.04, u + 0.04],
            [map::ground(SITE.at(u, v)), y],
            [v - 0.04, v + 0.04],
        );
    }
    let line = |roof: (f32, f32, [f32; 2]), a: f32, b: f32, way: f32| -> Vec<[f32; 2]> {
        [a, roof.0, b].map(|x| [x * way, over(roof, x)]).to_vec()
    };
    rakes(s, SITE.left(0.1), &line(LONG, 1.9, 10.1, -1.0));
    rakes(s, SITE.right(28.0), &line(LONG, 0.6, 10.1, 1.0));
    rakes(s, SITE.behind(17.1), &line(SPINE, 3.5, 14.5, -1.0));
    rakes(s, SITE.behind(14.0), &line(WING, 19.3, 27.1, -1.0));
    rakes(s, SITE.behind(28.4), &line(CARPORT, 5.9, 14.55, -1.0));
    rakes(s, SITE.facing(4.6), &line(SPINE, 7.3, 12.05, 1.0));
    // The louvred gable over the long roof, and the louvres in the end by the bedrooms.
    let f = SITE.facing(4.95);
    prism(
        s,
        C(0x3b211c),
        f,
        &[[7.6, 55.8], [11.75, 55.8], [SPINE.0, 56.65]],
        [-0.05, 0.0],
    );
    for i in 0..5 {
        let y = 55.92 + 0.12 * i as f32;
        let half = (56.68 - y) / 0.29;
        slab(
            s,
            RED,
            f,
            [SPINE.0 - half.min(2.0), SPINE.0 + half.min(2.0)],
            [y, y + 0.05],
            [-0.02, 0.03],
        );
    }
    let f = SITE.right(26.86);
    for i in 0..5 {
        let y = 54.95 + 0.16 * i as f32;
        let half = ((55.86 - y) / LONG.2[0]).min(2.9);
        slab(s, BEAM, f, [LONG.0 - half, LONG.0 + half], [y, y + 0.09], [-0.03, 0.03]);
    }
    chimney(s);
    ceilings(s);
}

/// The wooden chimney of the 1980s on the west end, with its metal cap.
fn chimney(s: &mut Scene) {
    SITE.cuboid(s, OCHRE, [0.18, 0.77], [48.0, 57.1], [5.15, 6.45]);
    SITE.cuboid(s, BLACK, [0.1, 0.85], [57.1, 57.16], [5.07, 6.53]);
    for i in 0..3 {
        let y = 57.2 + 0.1 * i as f32;
        SITE.cuboid(s, C(0x5a5552), [0.24, 0.71], [y, y + 0.05], [5.3, 6.3]);
    }
    // Vents of the kitchen and the heater.
    for [u, v] in [[6.7, 12.5], [8.0, 9.2]] {
        let y = over(SPINE, u);
        drum(
            s,
            C(0x5a5552),
            SITE.at(u, v).to_array(),
            (y - 0.1, 0.07),
            (y + 0.4, 0.07),
            10,
            0.0,
        );
        drum(
            s,
            C(0x5a5552),
            SITE.at(u, v).to_array(),
            (y + 0.4, 0.12),
            (y + 0.46, 0.1),
            10,
            0.0,
        );
    }
}

fn ceilings(s: &mut Scene) {
    let far = Vec3::Y * 500.0;
    let brown = C(0x6f625a);
    let [rest, bay] = [320.0, 345.0].map(|x| on([x, 0.0])[1]);
    // The vaults over the living room, the den and the porch: from and to along the house, and across.
    let vaults = [([356.0, 650.0], [156.0, 0.0]), ([803.0, 1037.0], [156.0, 0.0])];
    for ([y0, y1], [x, _]) in vaults {
        let ([u0, v0], u1) = (on([x, y0]), on([x, y1])[0]);
        for [a, b] in [[v0, LONG.0], [LONG.0, bay]] {
            let corners = [[u0, a], [u1, a], [u1, b], [u0, b]].map(|[u, v]| SITE.p3(u, long_under(u, v), v));
            sheet3(s, brown, &corners, corners[0] - far);
        }
        // Beams that show under it, and the open grid before the windows.
        for i in 1..6 {
            let u = u0 + (u1 - u0) * i as f32 / 6.0;
            let f = SITE.left(u);
            let mut line = vec![
                [-v0 - 0.02, long_under(u, v0) - 0.02],
                [-LONG.0, long_under(u, LONG.0) - 0.02],
                [-rest, long_under(u, rest) - 0.02],
            ];
            line.push([-rest, SOFFIT + 0.12]);
            for w in line[..3].windows(2) {
                bar(
                    s,
                    CEDAR,
                    f,
                    [w[0][0], w[0][1] - 0.09],
                    [w[1][0], w[1][1] - 0.09],
                    0.17,
                    [-0.04, 0.04],
                );
            }
        }
        let f = SITE.facing(rest);
        let (first, last) = (on([0.0, y0])[0] + 0.14, on([0.0, y1])[0] - 0.14);
        let ink = if y0 < 500.0 { CEDAR } else { C(0x1b5563) };
        slab(s, ink, f, [first, last], [SOFFIT - 0.02, SOFFIT + 0.16], [-0.04, 0.0]);
        for i in 0..=((last - first) / 0.8) as usize {
            let u = first + 0.05 + 0.8 * i as f32;
            SITE.cuboid(
                s,
                ink,
                [u - 0.025, u + 0.025],
                [SOFFIT, SOFFIT + 0.12],
                [rest + 0.04, bay - 0.01],
            );
        }
        // The wall over the bays with the windows.
        let upper = if y0 < 500.0 { C(0x7f7269) } else { TEAL };
        slab(
            s,
            upper,
            SITE.facing(bay),
            [first - 0.02, last + 0.02],
            [SOFFIT + 0.01, long_under(0.0, bay) + 0.05],
            [-0.05, 0.0],
        );
    }
    let porch = [[36.0, 800.0], [36.0, 1041.0], [156.0, 1041.0], [156.0, 800.0]].map(|p| {
        let [u, v] = on(p);
        SITE.p3(u, long_under(u, v), v)
    });
    sheet3(s, brown, &porch, porch[0] - far);
    let kitchen = |a: f32, b: f32| {
        [[548.0, a], [548.0, b], [680.0, b], [680.0, a]].map(|p| {
            let [u, v] = on(p);
            SITE.p3(u, spine_under(u, v), v)
        })
    };
    let peak = SPINE.0 / SCALE + 324.9;
    for corners in [kitchen(533.0, peak), kitchen(peak, 812.0)] {
        sheet3(s, C(0x8f857b), &corners, corners[0] - far);
    }
    // The flat ones: a rectangle of the plan, its height and its colour.
    let boards = C(0x655a54);
    let flat: [([f32; 4], f32, Ink); 13] = [
        ([340.0, 577.0, 548.0, 812.0], CLOTH, brown),
        ([345.0, 352.0, 392.0, 592.0], SOFFIT, boards),
        ([276.0, 592.0, 392.0, 812.0], SOFFIT + 0.004, boards),
        ([345.0, 803.0, 384.0, 1037.0], SOFFIT, boards),
        ([156.0, 650.0, 276.0, 803.0], SOFFIT - 0.1, C(0xb0613f)),
        ([293.0, 1037.0, 384.0, 1246.0], 54.5, C(0x54483f)),
        ([384.0, 1150.0, 560.0, 1376.0], 54.52, C(0x5d5049)),
        ([293.0, 1246.0, 392.0, 1412.0], 54.5, PALE),
        ([103.0, 1041.0, 293.0, 1180.0], 54.1, C(0x5d5049)),
        ([103.0, 1180.0, 205.0, 1271.0], 54.1, PALE),
        ([205.0, 1180.0, 293.0, 1249.0], 54.5, C(0x54483f)),
        ([103.0, 1271.0, 205.0, 1412.0], 54.1, C(0x5d5049)),
        ([205.0, 1249.0, 293.0, 1412.0], 54.1, C(0x5d5049)),
    ];
    for ([x0, y0, x1, y1], y, ink) in flat {
        SITE.level(
            s,
            ink,
            &[on([x0, y0]), on([x0, y1]), on([x1, y1]), on([x1, y0])],
            y,
            false,
        );
    }
    // The shelf over the way between the rooms, open to the dining room, with red slats behind it.
    let ([u0, v0], [u1, v1]) = (on([342.0, 590.0]), on([392.0, 810.0]));
    SITE.cuboid(s, C(0x6f625a), [u0, u1], [SOFFIT + 0.006, SOFFIT + 0.09], [v0, v1]);
    let f = SITE.behind(v0 + 0.02);
    slab(s, C(0x33120f), f, [-u1, -u0], [SOFFIT + 0.09, CLOTH], [-0.04, 0.0]);
    for i in 0..6 {
        let y = SOFFIT + 0.13 + 0.11 * i as f32;
        slab(s, C(0x7d211a), f, [-u1, -u0], [y, y + 0.07], [0.0, 0.03]);
    }
    for (k, ink) in [C(0x8c6a2f), C(0x3e5a52), C(0x7b2a21), C(0xb59a62), C(0x2f3b3a)]
        .into_iter()
        .enumerate()
    {
        let p = SITE.at(u0 + 0.6 + 1.05 * k as f32, v1 - 0.35);
        let y = SOFFIT + 0.09;
        lathe(
            s,
            ink,
            p.to_array(),
            &[
                (y, 0.06),
                (y + 0.12, 0.12),
                (y + 0.24, 0.09),
                (y + 0.3 + 0.04 * k as f32, 0.04),
            ],
            10,
            0.0,
        );
    }
}
