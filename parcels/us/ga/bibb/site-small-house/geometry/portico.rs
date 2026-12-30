//! The portico: four fluted columns between square pillars, the deep beam they carry with its wreaths, the doorway and the
//! small balcony over it.

use super::*;

/// The head of the columns, the string of beads, and the top of the frieze.
const CAPS: f32 = 60.1;
const BEADS: f32 = 60.65;
const FRIEZE: f32 = 61.4;
const CEILING: f32 = 60.75;
/// The front of the square pillars and of the beam.
const NEAR: f32 = 1.1;
/// How thick the beam is.
const DEEP: f32 = 0.85;
const COLUMNS: [f32; 4] = [-4.27, -1.16, 1.96, 5.07];
const PILLARS: [f32; 2] = [-7.5, 8.3];
const LINE_V: f32 = NEAR + 0.44;

pub fn draw(s: &mut Scene) {
    for u in COLUMNS {
        doric(s, &PAINT, &SITE, [u, LINE_V], [FLOOR, CAPS], 0.4);
    }
    for u in PILLARS {
        anta(s, [u - 0.5, NEAR, u + 0.5, NEAR + 1.0]);
        // Its partner against the wall.
        anta(s, [u - 0.5, HOUSE[1] - 0.16, u + 0.5, HOUSE[1]]);
    }
    beam(s);
    let [u0, v0, u1, _] = HOUSE;
    SITE.level(
        s,
        WHITE,
        &[
            [u0 + 0.8, NEAR + DEEP],
            [u1 - 0.8, NEAR + DEEP],
            [u1 - 0.8, v0],
            [u0 + 0.8, v0],
        ],
        CEILING,
        false,
    );
    let wall = SITE.facing(v0);
    doorway(s, wall);
    balcony(s, wall);
    for u in [-6.25, -3.15, 3.95, 7.05] {
        window(
            s,
            &PAINT,
            wall,
            [u, 0.47],
            [FLOOR + 0.1, 56.1],
            Sash {
                panes: [1, 1],
                shutters: true,
                cornice: true,
            },
        );
        window(
            s,
            &PAINT,
            wall,
            [u, 0.47],
            [58.5, 60.3],
            Sash {
                panes: [3, 3],
                shutters: false,
                cornice: true,
            },
        );
    }
    // The dark green edge of the floor.
    SITE.cuboid(
        s,
        GREEN,
        [PORCH[0] - 0.04, PORCH[2] + 0.04],
        [FLOOR - 0.12, FLOOR - 0.01],
        [PORCH[1] - 0.04, PORCH[1]],
    );
    for u in [PORCH[0], PORCH[2]] {
        SITE.cuboid(
            s,
            GREEN,
            [u - 0.04, u + 0.04],
            [FLOOR - 0.12, FLOOR - 0.01],
            [PORCH[1], HOUSE[1]],
        );
    }
}

fn anta(s: &mut Scene, [a, b, c, d]: [f32; 4]) {
    SITE.cuboid(s, WHITE, [a, c], [FLOOR, CAPS - 0.34], [b, d]);
    for (more, y) in [
        (0.05, [FLOOR, FLOOR + 0.2]),
        (0.03, [CAPS - 0.34, CAPS - 0.27]),
        (0.0, [CAPS - 0.27, CAPS - 0.2]),
        (0.06, [CAPS - 0.2, CAPS - 0.12]),
        (0.1, [CAPS - 0.12, CAPS]),
    ] {
        SITE.cuboid(s, WHITE, [a - more, c + more], y, [b - more, d]);
    }
}

fn beam(s: &mut Scene) {
    let [u0, v0, u1, _] = HOUSE;
    SITE.cuboid(s, WHITE, [u0, u1], [CAPS, TOP], [NEAR, NEAR + DEEP]);
    for u in [[u0, u0 + DEEP], [u1 - DEEP, u1]] {
        SITE.cuboid(s, WHITE, u, [CAPS, TOP], [NEAR + DEEP, v0]);
    }
    for (f, line, count) in [
        (SITE.facing(NEAR), [u0, u1], 16),
        (SITE.left(u0), [-v0, -NEAR], 3),
        (SITE.right(u1), [NEAR, v0], 3),
    ] {
        slab(s, WHITE, f, line, [BEADS, BEADS + 0.05], [0.0, 0.06]);
        let beads = ((line[1] - line[0]) / 0.11) as usize;
        for i in 0..beads {
            let u = line[0] + (i as f32 + 0.5) * (line[1] - line[0]) / beads as f32;
            slab(s, SHADE, f, [u - 0.028, u + 0.028], [BEADS - 0.05, BEADS], [0.0, 0.045]);
        }
        slab(s, WHITE, f, line, [FRIEZE, TOP], [0.0, 0.08]);
        for i in 0..count {
            wreath(
                s,
                f,
                [line[0] + (i as f32 + 0.5) * (line[1] - line[0]) / count as f32, 61.05],
            );
        }
    }
}

/// Two sprays of laurel that meet at the foot and almost close at the top.
fn wreath(s: &mut Scene, f: Face, [u, y]: [f32; 2]) {
    let at = |r: f32, a: f32| [u + r * a.sin(), y - r * a.cos()];
    for way in [-1.0, 1.0] {
        for i in 0..7 {
            let a = 0.16 + i as f32 * 0.4;
            bar(
                s,
                SHADE,
                f,
                at(0.235, way * a),
                at(0.24, way * (a + 0.42)),
                0.075,
                [0.0, 0.04],
            );
            bar(
                s,
                WHITE,
                f,
                at(0.235, way * (a + 0.1)),
                at(0.3, way * (a + 0.4)),
                0.035,
                [0.0, 0.05],
            );
        }
    }
    slab(s, WHITE, f, [u - 0.05, u + 0.05], [y - 0.3, y - 0.2], [0.0, 0.055]);
}

fn doorway(s: &mut Scene, f: Face) {
    slab(s, WHITE, f, [MIDDLE - 1.4, MIDDLE + 1.4], [FLOOR, 57.2], [0.0, 0.05]);
    let near = f.moved(0.0, 0.0, 0.05);
    leaf(s, near, [MIDDLE, 0.55], [FLOOR, 55.7], [WHITE, SHADE]);
    let glass = M(Mat::Glass);
    for way in [-1.0, 1.0] {
        let u = MIDDLE + way * 0.86;
        panel(s, glass, near, [u - 0.15, u + 0.15], [54.25, 55.7], 0.01);
        slab(s, WHITE, near, [u - 0.012, u + 0.012], [54.25, 55.7], [0.01, 0.03]);
        for i in 1..5 {
            let y = 54.25 + i as f32 * 0.29;
            slab(
                s,
                WHITE,
                near,
                [u - 0.15, u + 0.15],
                [y - 0.012, y + 0.012],
                [0.01, 0.028],
            );
        }
        slab(s, SHADE, near, [u - 0.13, u + 0.13], [53.6, 54.1], [0.0, 0.02]);
        for at in [0.64, 1.08] {
            let u = MIDDLE + way * at;
            slab(s, WHITE, near, [u - 0.05, u + 0.05], [FLOOR, 56.15], [0.0, 0.05]);
        }
        let u = MIDDLE + way * 1.27;
        slab(s, WHITE, near, [u - 0.11, u + 0.11], [FLOOR, 56.2], [0.0, 0.1]);
        lantern(s, f.p(MIDDLE + way * 2.0, 55.75, 0.2), 56.1);
    }
    panel(s, glass, near, [MIDDLE - 1.0, MIDDLE + 1.0], [55.82, 56.12], 0.01);
    for i in 1..14 {
        let u = MIDDLE - 1.0 + i as f32 / 7.0;
        slab(s, WHITE, near, [u - 0.01, u + 0.01], [55.82, 56.12], [0.01, 0.028]);
    }
    for (y, out) in [([56.2, 56.32], 0.14), ([56.75, 56.85], 0.16), ([56.85, 57.0], 0.24)] {
        slab(
            s,
            WHITE,
            near,
            [MIDDLE - 1.4 - out * 0.4, MIDDLE + 1.4 + out * 0.4],
            y,
            [0.0, out],
        );
    }
    // The street number, as three plain figures.
    for (i, strokes) in [
        &[[0.0, 1.0, 0.0, -1.0]][..],
        &[
            [0.6, 1.0, -0.6, 1.0],
            [-0.6, 1.0, -0.6, 0.1],
            [-0.6, 0.1, 0.6, 0.1],
            [0.6, 0.1, 0.6, -1.0],
            [0.6, -1.0, -0.6, -1.0],
        ],
        &[
            [0.6, 1.0, -0.6, 1.0],
            [-0.6, 1.0, -0.6, -1.0],
            [-0.6, -1.0, 0.6, -1.0],
            [0.6, -1.0, 0.6, 0.1],
            [0.6, 0.1, -0.6, 0.1],
        ],
    ]
    .into_iter()
    .enumerate()
    {
        let u = MIDDLE + (i as f32 - 1.0) * 0.14;
        for &[a, b, c, d] in strokes {
            bar(
                s,
                C(0x4a4a46),
                near,
                [u + a * 0.045, 56.53 + b * 0.07],
                [u + c * 0.045, 56.53 + d * 0.07],
                0.016,
                [0.0, 0.012],
            );
        }
    }
}

/// The balcony over the door, with glazed doors behind it.
fn balcony(s: &mut Scene, f: Face) {
    let (out, half, y) = (1.15, 1.32, [57.45, 57.85]);
    let v = HOUSE[1] - out;
    SITE.cuboid(s, WHITE, [MIDDLE - half, MIDDLE + half], y, [v, HOUSE[1]]);
    SITE.cuboid(
        s,
        WHITE,
        [MIDDLE - half - 0.05, MIDDLE + half + 0.05],
        [y[1], y[1] + 0.06],
        [v - 0.05, HOUSE[1]],
    );
    let (l, r) = (MIDDLE - half + 0.06, MIDDLE + half - 0.06);
    for line in [
        [[l, HOUSE[1]], [l, v + 0.06]],
        [[l, v + 0.06], [r, v + 0.06]],
        [[r, v + 0.06], [r, HOUSE[1]]],
    ] {
        balusters(s, WHITE, &SITE, &line, y[1] + 0.06);
    }
    // Turned brackets under it.
    for u in [MIDDLE - half + 0.12, MIDDLE + half - 0.12] {
        let side = SITE.right(u);
        bar(
            s,
            WHITE,
            side,
            [HOUSE[1] - 0.03, 56.95],
            [v + 0.25, y[0]],
            0.1,
            [-0.05, 0.05],
        );
    }
    slab(s, WHITE, f, [MIDDLE - 1.22, MIDDLE + 1.22], [57.92, 60.55], [0.0, 0.05]);
    let glass = M(Mat::Glass);
    for (u, half, across) in [(-0.92, 0.17, 2), (-0.3, 0.26, 3), (0.3, 0.26, 3), (0.92, 0.17, 2)] {
        let u = MIDDLE + u;
        panel(s, glass, f, [u - half, u + half], [58.6, 59.95], 0.06);
        for i in 1..across {
            let x = u - half + half * 2.0 * i as f32 / across as f32;
            slab(s, WHITE, f, [x - 0.011, x + 0.011], [58.6, 59.95], [0.06, 0.075]);
        }
        for i in 1..5 {
            let y = 58.6 + i as f32 * 0.27;
            slab(s, WHITE, f, [u - half, u + half], [y - 0.011, y + 0.011], [0.06, 0.073]);
        }
    }
    for (a, b) in [(-1.09, -0.75), (-0.6, 0.6), (0.75, 1.09)] {
        panel(s, glass, f, [MIDDLE + a, MIDDLE + b], [60.12, 60.42], 0.06);
    }
}
