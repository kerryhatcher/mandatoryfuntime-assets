//! The roofs: the pointed bay, the long slope over the room at the right, the wing, the tower's cap, and the chimneys.

use super::*;

/// The front slope of the wing goes on down to the eaves of the room at the right.
const LOW: [f32; 2] = [7.2, 54.12];
const RIDGE: [f32; 2] = [14.4, 60.9];

fn slope(v: f32) -> f32 {
    LOW[1] + (v - LOW[0]) * (RIDGE[1] - LOW[1]) / (RIDGE[0] - LOW[0])
}

/// A sloping roof as a thin slab. Its corners are `[u, y, v]`, and go round.
fn sheet(s: &mut Scene, corners: [[f32; 3]; 4]) {
    let top = corners.map(|[u, y, v]| p3(u, y, v));
    let low = top.map(|p| p - Vec3::Y * 0.14);
    let hub = top.iter().sum::<Vec3>() / 4.0;
    sheet3(s, SHINGLE, &top, hub + Vec3::Y * 500.0);
    sheet3(s, CREAM, &low, hub - Vec3::Y * 500.0);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let side = (top[i] + top[j]) / 2.0;
        let away = ((side - hub).with_y(0.0)).normalize() * 500.0;
        sheet3(s, CREAM, &[low[i], low[j], top[j], top[i]], side + away);
    }
}

/// A part of the front slope.
fn front(s: &mut Scene, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2]) {
    sheet(
        s,
        [
            [u0, slope(v0), v0],
            [u1, slope(v0), v0],
            [u1, slope(v1), v1],
            [u0, slope(v1), v1],
        ],
    );
}

pub fn draw(s: &mut Scene) {
    porch(s);
    bay(s);
    front(s, [-6.5, 9.4], [11.6, RIDGE[0]]);
    front(s, [-0.1, 8.85], [TOWER[3] - 0.1, 11.6]);
    front(s, [TOWER[2] - 0.1, 8.85], [LOW[0], TOWER[3] - 0.1]);
    sheet(
        s,
        [
            [-6.5, RIDGE[1], RIDGE[0]],
            [9.4, RIDGE[1], RIDGE[0]],
            [9.4, 58.0, 17.5],
            [-6.5, 58.0, 17.5],
        ],
    );
    gables(s);
    // Under the corner that hangs over the cut one, with a carved bracket.
    sheet3(
        s,
        CREAM,
        &[p3(6.8, 53.96, 7.25), p3(8.8, 53.96, 7.25), p3(8.8, 53.96, 9.4)],
        p3(8.0, -900.0, 8.0),
    );
    let f = between(ROOM[1], ROOM[2]).0;
    let at = f.p(0.0, 0.0, 0.0);
    let f = Face::new(at, f.p(-1.0, 0.0, 0.0) - at);
    for way in [-1.0_f32, 1.0] {
        let shape = [[0.0, 53.0], [0.95, 53.85], [0.95, 53.96], [0.0, 53.96]].map(|[u, v]| [u * way, v]);
        if f.p(way, 0.0, 0.0).distance(p3(8.8, 0.0, 7.2)) < f.p(-way, 0.0, 0.0).distance(p3(8.8, 0.0, 7.2)) {
            let mut shape = shape.to_vec();
            if way < 0.0 {
                shape.reverse();
            }
            prism(s, CREAM, f, &shape, [-0.04, 0.04]);
        }
    }
    vent(s);
    // The low parts at the back.
    sheet(
        s,
        [
            [-0.9, 54.35, 17.1],
            [8.95, 54.35, 17.1],
            [8.95, 53.72, 19.7],
            [-0.9, 53.72, 19.7],
        ],
    );
    let (ridge, top) = (-3.4, 55.75);
    sheet(
        s,
        [
            [-5.9, 54.25, 17.1],
            [ridge, top, 17.1],
            [ridge, top, 27.1],
            [-5.9, 54.25, 27.1],
        ],
    );
    sheet(
        s,
        [
            [ridge, top, 17.1],
            [1.4, 53.6, 17.1],
            [1.4, 53.6, 23.5],
            [ridge, top, 23.5],
        ],
    );
    sheet(
        s,
        [
            [ridge, top, 23.5],
            [-0.5, 54.45, 23.5],
            [-0.5, 54.45, 27.1],
            [ridge, top, 27.1],
        ],
    );
    tower(s);
    for ([u, v], r, [low, high]) in [
        ([5.5, 12.1], [0.7, 0.32], [57.0, 62.2]),
        ([-4.6, 8.7], [0.3, 0.42], [57.0, 60.9]),
        ([-3.8, 16.3], [0.55, 0.32], [57.0, 61.2]),
        ([0.1, 17.42], [0.4, 0.3], [FOOT, 61.4]),
    ] {
        cuboid(s, BRICK, [u - r[0], u + r[0]], [low, high - 0.3], [v - r[1], v + r[1]]);
        cuboid(
            s,
            C(0x6c3229),
            [u - r[0] - 0.07, u + r[0] + 0.07],
            [high - 0.3, high - 0.12],
            [v - r[1] - 0.07, v + r[1] + 0.07],
        );
        cuboid(
            s,
            BRICK,
            [u - r[0] - 0.02, u + r[0] + 0.02],
            [high - 0.12, high],
            [v - r[1] - 0.02, v + r[1] + 0.02],
        );
    }
}

/// The roof of the porch rises from its edge to the walls, and is flat before the tower.
fn porch(s: &mut Scene) {
    let line = [
        [-5.6, 7.5],
        [-5.6, 4.95],
        [-3.6, 2.92],
        [2.6, 2.92],
        [4.6, 4.92],
        [4.6, 8.4],
    ];
    let (edge, inner) = (offset(&line, 0.52), offset(&line, -3.2));
    let rise = |p: [f32; 2], y: f32| p3(p[0], y, p[1]);
    let above = p3(0.0, 900.0, 5.0);
    for i in 1..line.len() {
        sheet3(
            s,
            SHINGLE,
            &[
                rise(edge[i - 1], 54.0),
                rise(edge[i], 54.0),
                rise(inner[i], 55.25),
                rise(inner[i - 1], 55.25),
            ],
            above,
        );
    }
    let flat: Vec<Vec3> = inner.iter().map(|&p| rise(p, 55.25)).collect();
    sheet3(s, SHINGLE, &flat, above);
}

fn bay(s: &mut Scene) {
    run(s, CREAM, &BAY, [0.0, 0.42], [EAVES - 0.2, EAVES]);
    let edge = offset(&BAY, 0.45)
        .into_iter()
        .map(|[u, v]| p3(u, EAVES + 0.01, v))
        .collect::<Vec<_>>();
    let (tip, end) = (p3(-2.85, 60.1, 7.8), p3(-2.85, 60.1, 13.6));
    let above = p3(-2.85, 900.0, 8.0);
    sheet3(s, SHINGLE, &[edge[0], edge[1], tip, end], above);
    for i in 1..4 {
        sheet3(s, SHINGLE, &[edge[i], edge[i + 1], tip], above);
    }
    sheet3(s, SHINGLE, &[edge[4], p3(0.3, EAVES + 0.01, 12.2), end, tip], above);
}

/// The walls under the ends of the roofs.
fn gables(s: &mut Scene) {
    let ends = [
        [WING[1], EAVES - 0.05],
        [WING[3], EAVES - 0.05],
        [WING[3], 58.25],
        [RIDGE[0], RIDGE[1] - 0.1],
        [WING[1], slope(WING[1]) - 0.1],
    ];
    let r = right(WING[2]);
    poly(s, BLUE, r, &ends, 0.0);
    let turned: Vec<[f32; 2]> = ends.iter().rev().map(|&[v, y]| [-v, y]).collect();
    let l = left(WING[0]);
    poly(s, BLUE, l, &turned, 0.0);
    // The side of the room at the right, under the long slope.
    poly(
        s,
        BLUE,
        right(ROOM[2][0]),
        &[
            [7.3, 54.05],
            [12.05, 54.05],
            [12.05, slope(12.05) - 0.1],
            [7.3, slope(7.3) - 0.1],
        ],
        0.0,
    );
    // The end of the kitchen.
    poly(
        s,
        BLUE,
        behind(KITCHEN[3]),
        &[[0.9, 54.15], [5.5, 54.15], [5.5, 54.35], [3.4, 55.65], [0.9, 54.55]],
        0.0,
    );
    poly(
        s,
        BLUE,
        right(KITCHEN[2]),
        &[[23.4, 54.15], [26.7, 54.15], [26.7, 54.5], [23.4, 54.5]],
        0.0,
    );
}

/// A small three-sided dormer with slats.
fn vent(s: &mut Scene) {
    let (u, v, low, high) = (5.0, 8.35, 55.1, 56.95);
    let f = facing(v);
    let deep = LOW[0] + (high - LOW[1]) * (RIDGE[0] - LOW[0]) / (RIDGE[1] - LOW[1]);
    let tip = p3(u, high + 0.05, v - 0.15);
    let end = p3(u, high + 0.05, deep + 0.1);
    for way in [-1.0, 1.0] {
        let foot = p3(u + way * 1.12, low - 0.05, v - 0.15);
        sheet3(
            s,
            SHINGLE,
            &[tip, foot, p3(u + way * 1.12, low - 0.05, v + 0.2), end],
            p3(u + way * 300.0, 700.0, v),
        );
    }
    poly(
        s,
        CREAM,
        f,
        &[[u - 1.1, low - 0.05], [u + 1.1, low - 0.05], [u, high + 0.03]],
        0.02,
    );
    poly(
        s,
        SHUTTER,
        f,
        &[[u - 0.78, low + 0.1], [u + 0.78, low + 0.1], [u, high - 0.32]],
        0.03,
    );
    for i in 0..9 {
        let y = low + 0.16 + i as f32 * 0.14;
        let half = 0.78 * (high - 0.32 - y) / (high - 0.42 - low);
        slab(s, C(0x25383f), f, [u - half, u + half], [y, y + 0.05], [0.03, 0.05]);
    }
}

/// The tower's cornice, its hollow-sided cap with a round window on each side, and the iron on top.
fn tower(s: &mut Scene) {
    let [u0, v0, u1, v1] = TOWER;
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    let square = |s: &mut Scene, paint: Ink, r: f32, y: [f32; 2]| cuboid(s, paint, [u - r, u + r], y, [v - r, v + r]);
    square(s, CREAM, 1.8, [TOWER_TOP - 0.18, TOWER_TOP]);
    square(s, CREAM, 2.05, [TOWER_TOP, TOWER_TOP + 0.14]);
    let steps = [(61.04, 2.02), (61.16, 1.5), (61.42, 1.3), (61.8, 1.17), (62.45, 1.07)];
    let corners = |(y, r): (f32, f32)| {
        [
            p3(u - r, y, v - r),
            p3(u + r, y, v - r),
            p3(u + r, y, v + r),
            p3(u - r, y, v + r),
        ]
    };
    let hub = p3(u, 61.0, v);
    for w in steps.windows(2) {
        let (a, b) = (corners(w[0]), corners(w[1]));
        for i in 0..4 {
            let j = (i + 1) % 4;
            let side = (a[i] + a[j]) / 2.0;
            sheet3(
                s,
                SHINGLE,
                &[a[i], a[j], b[j], b[i]],
                side + (side - hub).with_y(0.0) * 300.0 + Vec3::Y * 200.0,
            );
        }
    }
    square(s, CREAM, 1.13, [62.45, 62.55]);
    square(s, CREAM, 1.24, [62.55, 62.75]);
    for f in [
        facing(v - 1.1).moved(u, 0.0, 0.0),
        behind(v + 1.1).moved(-u, 0.0, 0.0),
        left(u - 1.1).moved(-v, 0.0, 0.0),
        right(u + 1.1).moved(v, 0.0, 0.0),
    ] {
        ring(s, CREAM, f, [0.0, 61.9], 0.22, 0.4, [-0.1, 0.17]);
        disc(s, M(Mat::Glass), f, [0.0, 61.9], 0.23, 0.12);
        // Iron points along the edge.
        for i in 0..11 {
            let x = -1.1 + i as f32 * 0.22;
            let tall = if i % 10 == 0 { 0.55 } else { 0.3 };
            slab(
                s,
                M(Mat::Charcoal),
                f,
                [x - 0.012, x + 0.012],
                [62.75, 62.75 + tall],
                [-0.024, 0.0],
            );
            if i % 10 != 0 {
                slab(
                    s,
                    M(Mat::Charcoal),
                    f,
                    [x - 0.045, x + 0.045],
                    [62.93, 62.96],
                    [-0.02, -0.004],
                );
            }
        }
        slab(s, M(Mat::Charcoal), f, [-1.1, 1.1], [62.83, 62.855], [-0.022, -0.002]);
    }
}
