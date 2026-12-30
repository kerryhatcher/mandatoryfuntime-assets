//! The doors and windows, the roofs, the brick gables with diamonds of open bricks, and the chimneys.

use super::*;

/// The ridge, and the edges of the main roof, each as `[v, y]`.
const RIDGE: [f32; 2] = [8.2, 27.5];
const FRONT: [f32; 2] = [3.45, 24.2];
const REAR: [f32; 2] = [13.2, 24.0];

const SASH: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(HOUSE[1]);
    for i in 0..6 {
        let u = HOUSE[0] + HOME * i as f32;
        door(s, f, u + 1.0);
        window(s, &PAINT, f, [u + 3.25, 0.5], [20.95, 22.95], SASH);
        lintel(s, f, u + 3.25, 0.66);
        lintel(s, f, u + 1.0, 0.68);
    }
    roofs(s);
    for u in [HOUSE[0], HOUSE[2]] {
        end(s, u);
    }
    // The wall in the middle that would stop a fire.
    let f = SITE.right(-0.5);
    let shape = parapet(0.22);
    prism(s, WALL, f, &shape, [-0.17, 0.17]);
    poly(
        s,
        WALL,
        Face {
            right: -f.right,
            out: -f.out,
            ..f
        },
        &shape.map(|[u, v]| [-u, v]),
        0.17,
    );
    for (u, half) in [
        (HOUSE[0] + 0.45, 0.4),
        (-5.2, 0.45),
        (4.1, 0.45),
        (HOUSE[2] - 0.45, 0.4),
    ] {
        SITE.chimney(s, M(Mat::RedBrick), [u, RIDGE[0]], [half, 0.5], [26.8, 28.7]);
    }
    // Small vents along the back of the ridge.
    for i in 0..11 {
        let u = -12.2 + i as f32 * 2.4;
        SITE.cuboid(s, C(0xa9adac), [u - 0.12, u + 0.12], [26.9, 27.28], [8.75, 8.99]);
    }
}

fn door(s: &mut Scene, f: Face, u: f32) {
    slab(s, WHITE, f, [u - 0.56, u + 0.56], [FLOOR, 22.95], [0.0, 0.04]);
    leaf(
        s,
        f.moved(0.0, 0.0, 0.04),
        [u, 0.45],
        [FLOOR, 22.5],
        [C(0x33423c), C(0x25312c)],
    );
    panel(s, M(Mat::Glass), f, [u - 0.45, u + 0.45], [22.58, 22.85], 0.05);
}

/// Bricks set on end over an opening.
fn lintel(s: &mut Scene, f: Face, u: f32, half: f32) {
    poly(
        s,
        SHADE,
        f,
        &[
            [u - half + 0.06, 22.98],
            [u + half - 0.06, 22.98],
            [u + half, 23.0],
            [u + half + 0.02, 22.999],
            [u + half + 0.02, 23.0],
            [u - half - 0.02, 23.0],
        ],
        0.012,
    );
}

/// The outline of a gable that stands so much above the roof, as `[v, y]`.
fn parapet(over: f32) -> [[f32; 2]; 5] {
    let (a, b) = ([FRONT[0] + 0.1, FRONT[1] + 0.07], [REAR[0] - 0.1, REAR[1] + 0.07]);
    [
        [a[0], a[1] - 0.6],
        [a[0], a[1] + over],
        [RIDGE[0], RIDGE[1] + over],
        [b[0], b[1] + over],
        [b[0], b[1] - 0.6],
    ]
}

fn roofs(s: &mut Scene) {
    let (l, r) = (HOUSE[0] + 0.02, HOUSE[2] - 0.02);
    let under = [ROOF, WHITE];
    SITE.slope(
        s,
        under,
        &[
            [l, FRONT[1], FRONT[0]],
            [r, FRONT[1], FRONT[0]],
            [r, RIDGE[1], RIDGE[0]],
            [l, RIDGE[1], RIDGE[0]],
        ],
    );
    SITE.slope(
        s,
        under,
        &[
            [l, RIDGE[1], RIDGE[0]],
            [r, RIDGE[1], RIDGE[0]],
            [r, REAR[1], REAR[0]],
            [l, REAR[1], REAR[0]],
        ],
    );
    // The tops of the long walls, between the two roofs.
    SITE.cuboid(s, WALL, [l, r], [TOP - 0.05, 24.44], [HOUSE[1], HOUSE[1] + 0.1]);
    SITE.cuboid(s, WALL, [l, r], [TOP - 0.05, 24.34], [HOUSE[3] - 0.1, HOUSE[3]]);
    // The porches have lower slopes of their own, a little under the edges of the main roof.
    let (l, r) = (HOUSE[0] - 0.15, HOUSE[2] + 0.15);
    for ([v0, y0], [v1, y1]) in [
        ([PORCH[1] - 0.25, 23.15], [HOUSE[1] - 0.01, 23.92]),
        ([BACK[3] + 0.25, 23.1], [HOUSE[3] + 0.01, 23.85]),
    ] {
        SITE.slope(s, under, &[[l, y0, v0], [r, y0, v0], [r, y1, v1], [l, y1, v1]]);
        let edge = if v0 < v1 { [v0, v0 + 0.08] } else { [v0 - 0.08, v0] };
        SITE.cuboid(s, WHITE, [l, r], [y0 - 0.14, y0 - 0.012], edge);
        for (f, way) in [(SITE.left(HOUSE[0] - 0.05), -1.0), (SITE.right(HOUSE[2] + 0.05), 1.0)] {
            let inner = if v0 < v1 { v0 + 0.3 } else { v0 - 0.3 };
            poly(
                s,
                WHITE,
                f,
                &[
                    [inner * way, 23.05],
                    [v1 * way, 23.05],
                    [v1 * way, y1 - 0.04],
                    [inner * way, y0 + 0.08],
                ],
                0.0,
            );
        }
    }
}

/// An end wall: painted brick up past the roof, with two diamonds of open bricks and two windows.
fn end(s: &mut Scene, u: f32) {
    let (f, way) = if u < 0.0 {
        (SITE.left(u), -1.0)
    } else {
        (SITE.right(u), 1.0)
    };
    let shape = parapet(0.2).map(|[v, y]| [v * way, y]);
    let inner = Face {
        right: -f.right,
        out: -f.out,
        ..f
    };
    prism(s, WALL, f, &shape, [-0.3, 0.04]);
    poly(s, WALL, inner, &shape.map(|[u, v]| [-u, v]), 0.3);
    for w in shape[1..4].windows(2) {
        bar(
            s,
            SHADE,
            f,
            [w[0][0], w[0][1] - 0.05],
            [w[1][0], w[1][1] - 0.05],
            0.1,
            [0.04, 0.08],
        );
    }
    for v in [6.4, 10.0] {
        for (i, j) in (0..4).flat_map(|i| (0..4).map(move |j| (i, j))) {
            let (x, y) = (v * way + (i as f32 - j as f32) * 0.11, 25.1 + (i + j) as f32 * 0.09);
            poly(
                s,
                C(0x23201d),
                f,
                &[
                    [x - 0.05, y - 0.032],
                    [x + 0.05, y - 0.032],
                    [x + 0.05, y + 0.032],
                    [x - 0.05, y + 0.032],
                ],
                0.045,
            );
        }
        window(s, &PAINT, f, [(v - 0.3) * way, 0.46], [20.95, 22.95], SASH);
    }
}
