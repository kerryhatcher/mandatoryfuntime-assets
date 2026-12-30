//! The parish house, the link to the church, and the brick chapel at the back.

use super::*;

const TRIM: Ink = C(0xcabfa9);
const DOOR: Ink = C(0x4b3324);

/// Buttresses of the parish house, between its large windows.
fn buttresses() -> impl Iterator<Item = [f32; 4]> {
    let row = [-178.55, -174.4, -170.2, -166.0];
    let west = row
        .into_iter()
        .map(|z| [PARISH[0] - 0.5, z - 0.35, PARISH[0], z + 0.35]);
    let east = row
        .into_iter()
        .chain([-161.8])
        .map(|z| [PARISH[2], z - 0.35, PARISH[2] + 0.5, z + 0.35]);
    west.chain(east)
}
/// The projecting frame of the front door.
const PORCH: [f32; 4] = [115.3, -180.1, 118.5, -179.0];

/// Wooden sashes with small panes in a plain opening.
fn casement(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], lights: usize) {
    slab(
        s,
        FRAME,
        f,
        [u - half - 0.07, u + half + 0.07],
        [foot, top + 0.07],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - half, u + half], [foot + 0.05, top], 0.06);
    for i in 1..lights {
        let x = u - half + 2.0 * half * i as f32 / lights as f32;
        slab(s, FRAME, f, [x - 0.035, x + 0.035], [foot + 0.05, top], [0.06, 0.095]);
    }
    let rows = ((top - foot) / 0.5).round() as usize;
    for i in 1..rows {
        let v = foot + (top - foot) * i as f32 / rows as f32;
        slab(s, FRAME, f, [u - half, u + half], [v - 0.015, v + 0.015], [0.06, 0.085]);
    }
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.15, u + half + 0.15],
        [foot - 0.14, foot],
        [0.0, 0.14],
    );
}

/// A wide window of the hall under a flat Tudor arch, in three lights.
fn hall_window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, spring]: [f32; 2]) {
    let line = |more: f32| -> Vec<[f32; 2]> {
        [[u - half - more, foot]]
            .into_iter()
            .chain(arch(u, half + more, spring, (half + more) * 0.85, 8))
            .chain([[u + half + more, foot]])
            .collect()
    };
    poly(s, M(Mat::Glass), f, &line(0.0), 0.03);
    band(s, FRAME, f, &line(-0.02), &line(0.12), [0.0, 0.09]);
    for way in [-1.0, 1.0] {
        let x = u + way * half / 3.0;
        slab(
            s,
            FRAME,
            f,
            [x - 0.04, x + 0.04],
            [foot, spring + half * 0.72],
            [0.03, 0.08],
        );
    }
    for i in 1..=5 {
        let v = foot + (spring - foot) * i as f32 / 5.0;
        let thick = if i == 5 { 0.045 } else { 0.015 };
        slab(s, FRAME, f, [u - half, u + half], [v - thick, v + thick], [0.03, 0.065]);
    }
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.2, u + half + 0.2],
        [foot - 0.16, foot],
        [0.0, 0.16],
    );
}

/// The coping of a gable, with a block at each foot.
fn coping(s: &mut Scene, f: Face, half: f32, eave: f32, ridge: f32) {
    for way in [-1.0, 1.0] {
        bar(
            s,
            TRIM,
            f,
            [way * (half + 0.05), eave + 0.32],
            [0.0, ridge + 0.34],
            0.26,
            [-0.42, 0.12],
        );
        slab(
            s,
            TRIM,
            f,
            [way * half - 0.35, way * half + 0.35],
            [eave - 0.3, eave + 0.55],
            [-0.42, 0.14],
        );
    }
}

pub fn draw(s: &mut Scene) {
    hall(s);
    link(s);
    south_wing(s);
    chapel(s);
    for r in buttresses() {
        let [x0, z0, x1, z1] = r;
        cube(s, TAN, [x0, x1], [FOOT, 5.6], [z0, z1]);
        let out = if x0 < PARISH[0] { Vec3::NEG_X } else { Vec3::X };
        let f = side(r, out);
        let above = f.p(0.0, 300.0, 40.0);
        sheet3(
            s,
            TRIM,
            &[
                f.p(-0.35, 5.6, 0.0),
                f.p(0.35, 5.6, 0.0),
                f.p(0.35, 6.4, -0.5),
                f.p(-0.35, 6.4, -0.5),
            ],
            above,
        );
        for way in [-0.35, 0.35] {
            tri(
                s,
                TAN,
                [f.p(way, 5.6, 0.0), f.p(way, 6.4, -0.5), f.p(way, 5.6, -0.5)],
                f.right * way.signum(),
            );
        }
    }
}

fn hall(s: &mut Scene) {
    let (eave, ridge) = (7.9, 10.75);
    let [x0, z0, x1, z1] = PARISH;
    slopes(s, TIN, [x0, z0 + 0.4, x1, z1 - 0.4], (eave, ridge), true, 0.3);
    let half = (x1 - x0) / 2.0;
    for out in [Vec3::NEG_Z, Vec3::Z] {
        let f = side(PARISH, out);
        prism(
            s,
            TAN,
            f,
            &[
                [-half, eave - 0.01],
                [half, eave - 0.01],
                [half, eave + 0.3],
                [0.0, ridge + 0.3],
                [-half, eave + 0.3],
            ],
            [-0.4, 0.0],
        );
        coping(s, f, half, eave, ridge);
    }
    let f = side(PARISH, Vec3::NEG_Z);
    // Four lights high in the gable, over the door.
    slab(s, TRIM, f, [-1.75, 1.75], [5.1, 5.28], [0.0, 0.16]);
    for i in 0..4 {
        let u = -1.2 + i as f32 * 0.8;
        let line = |more: f32| pointed(u, 0.3 + more, 5.28, 7.0);
        poly(s, M(Mat::Glass), f, &line(0.0), 0.03);
        band(s, TRIM, f, &line(-0.01), &line(0.1), [0.0, 0.09]);
        slab(s, TRIM, f, [u - 0.3, u + 0.3], [6.1, 6.16], [0.03, 0.06]);
    }
    for way in [-1.0, 1.0] {
        casement(s, f, way * 4.9, 0.8, [0.4, 2.7], 2);
        slab(s, TAN, f, [way * 7.1 - 0.4, way * 7.1 + 0.4], [FOOT, 6.6], [0.0, 0.4]);
        slab(
            s,
            TRIM,
            f,
            [way * 7.1 - 0.46, way * 7.1 + 0.46],
            [6.6, 6.8],
            [0.0, 0.46],
        );
    }
    front_door(s);
    for out in [Vec3::NEG_X, Vec3::X] {
        let f = side(PARISH, out);
        slab(s, TRIM, f, [-15.2, 15.2], [eave - 0.42, eave - 0.24], [0.0, 0.14]);
        for z in [-176.5, -172.3, -168.1] {
            hall_window(s, f, along(f, z), 1.25, [3.4, 5.7]);
            casement(s, f, along(f, z), 0.9, [-0.6, 1.4], 3);
        }
        for z in [-164.0, -159.8, -155.0, -150.4] {
            // The link covers the west side south of the third window, and the low part the end of the east side.
            if out == Vec3::X && z < -158.0 {
                casement(s, f, along(f, z), 0.7, [3.6, 5.8], 2);
                casement(s, f, along(f, z), 0.7, [-0.6, 1.4], 2);
            }
        }
    }
    let [x0, z0, x1, z1] = PARISH_EAST;
    cube(s, TIN, [x0 - 0.02, x1 + 0.15], [6.1, 6.32], [z0 - 0.1, z1 + 0.1]);
    let f = side(PARISH_EAST, Vec3::X);
    for u in [-3.0, 0.0, 3.0] {
        casement(s, f, u, 0.6, [3.0, 4.8], 2);
    }
    for (x, z) in [(113.0, -174.5), (121.0, -174.5)] {
        cube(s, STONE, [x - 0.65, x + 0.65], [8.4, 11.9], [z - 0.4, z + 0.4]);
        cube(s, TRIM, [x - 0.75, x + 0.75], [11.9, 12.1], [z - 0.5, z + 0.5]);
    }
}

fn front_door(s: &mut Scene) {
    let f = side(PORCH, Vec3::NEG_Z);
    let (half, sill, spring) = (0.95, grounds::PARISH_SILL, 1.9);
    let line = |more: f32| -> Vec<[f32; 2]> {
        [[-half - more, sill]]
            .into_iter()
            .chain(arch(0.0, half + more, spring, half + more, 8))
            .chain([[half + more, sill]])
            .collect()
    };
    let wide = (PORCH[2] - PORCH[0]) / 2.0;
    for way in [-1.0, 1.0] {
        let (a, b) = (way * half, way * wide);
        slab(s, TAN, f, [a.min(b), a.max(b)], [FOOT, spring], [-1.1, 0.0]);
    }
    // The wall over the arch, cut to its curve.
    let curve = arch(0.0, half, spring, half, 12);
    for w in curve.windows(2) {
        prism(s, TAN, f, &[w[0], w[1], [w[1][0], 3.5], [w[0][0], 3.5]], [-1.1, 0.0]);
    }
    for way in [-1.0, 1.0] {
        let (a, b) = (way * half, way * wide);
        slab(s, TAN, f, [a.min(b), a.max(b)], [spring, 3.5], [-1.1, 0.0]);
    }
    prism(s, TAN, f, &[[-wide, 3.5], [wide, 3.5], [0.0, 4.4]], [-1.1, 0.0]);
    for way in [-1.0, 1.0] {
        bar(s, TRIM, f, [way * (wide + 0.12), 3.5], [0.0, 4.5], 0.2, [-1.1, 0.12]);
    }
    band(s, TRIM, f, &line(0.0), &line(0.14), [0.0, 0.07]);
    let back = side(PARISH, Vec3::NEG_Z);
    poly(s, DOOR, back, &line(-0.01), 0.04);
    slab(
        s,
        C(0x2c1d14),
        back,
        [-0.02, 0.02],
        [sill, spring + half - 0.05],
        [0.04, 0.06],
    );
    for u in [-0.45, 0.45] {
        panel(s, M(Mat::Glass), back, [u - 0.25, u + 0.25], [sill + 1.0, spring], 0.06);
    }
}

fn link(s: &mut Scene) {
    let [x0, z0, x1, z1] = [LINK[0], LINK[1], LINK[2], LINK[3]];
    slopes(s, TIN, [x0 - 0.2, z0, x1, z1], (5.7, 7.9), false, 0.25);
    let west = Face::new(Vec3::new(x0, 0.0, (z0 + z1) / 2.0), Vec3::NEG_X);
    let half = (z1 - z0) / 2.0;
    prism(s, TAN, west, &[[-half, 5.69], [half, 5.69], [0.0, 7.82]], [-0.3, 0.0]);
    // The piece beside the church slopes up to its wall.
    let above = Vec3::new(96.0, 300.0, -159.0);
    let [a0, b0, a1, b1] = LINK_END;
    sheet3(
        s,
        TIN,
        &[
            Vec3::new(a0, 5.66, b0 - 0.25),
            Vec3::new(a1, 5.66, b0 - 0.25),
            Vec3::new(a1, 6.9, b1),
            Vec3::new(a0, 6.9, b1),
        ],
        above,
    );
    tri(
        s,
        TAN,
        [
            Vec3::new(a0 + 0.02, 5.69, b1),
            Vec3::new(a1, 5.69, b1),
            Vec3::new(a1, 6.88, b1),
        ],
        Vec3::Z,
    );
    tri(
        s,
        TAN,
        [
            Vec3::new(a0 + 0.02, 5.69, b1),
            Vec3::new(a1, 6.88, b1),
            Vec3::new(a0 + 0.02, 6.88, b1),
        ],
        Vec3::Z,
    );
    let north = side(LINK, Vec3::NEG_Z);
    for x in [98.4, 100.8, 103.2] {
        casement(s, north, along(north, x), 0.75, [2.6, 4.5], 2);
        // The cloister below: open arches, dark inside.
        let u = along(north, x);
        let line = |more: f32| -> Vec<[f32; 2]> {
            [[u - 0.8 - more, -1.35]]
                .into_iter()
                .chain(arch(u, 0.8 + more, 0.5, 0.75 + more, 7))
                .chain([[u + 0.8 + more, -1.35]])
                .collect()
        };
        poly(s, C(0x2b2723), north, &line(0.0), 0.03);
        band(s, TRIM, north, &line(0.0), &line(0.14), [0.0, 0.1]);
    }
    bay(s);
    let south = side(LINK, Vec3::Z);
    for x in [99.0, 101.0, 104.6] {
        casement(s, south, along(south, x), 0.6, [2.8, 4.7], 2);
        casement(s, south, along(south, x), 0.6, [-0.7, 1.1], 2);
    }
    // The chimney at the corner of the parish house.
    cube(s, TAN, [107.0, 108.2], [FOOT, 13.0], [-151.4, -150.6]);
    cube(s, TRIM, [106.9, 108.3], [13.0, 13.2], [-151.5, -150.5]);
}

/// The bay with battlements, over the door from the garden.
fn bay(s: &mut Scene) {
    let f = side(BAY, Vec3::NEG_Z);
    let [x0, z0, x1, _] = BAY;
    let half = (x1 - x0) / 2.0;
    cube(s, TIN, [x0 + 0.1, x1], [7.3, 7.62], [z0 + 0.36, -160.2]);
    slab(s, TRIM, f, [-half - 0.05, half + 0.05], [7.0, 7.16], [-0.3, 0.12]);
    for i in 0..3 {
        let u = -half + 0.4 + i as f32 * (half * 2.0 - 0.8) / 2.0;
        slab(s, TAN, f, [u - 0.4, u + 0.4], [7.6, 8.15], [-0.35, 0.0]);
        slab(s, TRIM, f, [u - 0.4, u + 0.4], [8.15, 8.25], [-0.38, 0.05]);
    }
    ring(s, TRIM, f, [0.0, 6.1], 0.36, 0.46, [0.0, 0.1]);
    for i in 0..4 {
        let a = i as f32 * TAU / 4.0;
        disc(
            s,
            DARK,
            f,
            [a.cos() * 0.16, 6.1 + a.sin() * 0.16],
            0.14,
            0.03 + i as f32 * 0.004,
        );
    }
    casement(s, f, 0.0, 1.05, [3.0, 4.9], 3);
    slab(s, TRIM, f, [-1.4, 1.4], [2.35, 2.55], [0.0, 0.18]);
    let sill = -1.45;
    let line = |more: f32| -> Vec<[f32; 2]> {
        [[-0.75 - more, sill]]
            .into_iter()
            .chain(arch(0.0, 0.75 + more, 0.6, 0.65 + more, 7))
            .chain([[0.75 + more, sill]])
            .collect()
    };
    poly(s, DOOR, f, &line(0.0), 0.04);
    band(s, TRIM, f, &line(0.0), &line(0.2), [0.0, 0.12]);
}

fn south_wing(s: &mut Scene) {
    let (eave, ridge) = (5.0, 7.9);
    let [x0, z0, x1, z1] = SOUTH_WING;
    slopes(s, TIN, [x0, z0, x1, z1 + 0.05], (eave, ridge), true, 0.3);
    let f = side(SOUTH_WING, Vec3::Z);
    let half = (x1 - x0) / 2.0;
    prism(
        s,
        TAN,
        f,
        &[[-half, eave - 0.01], [half, eave - 0.01], [0.0, ridge - 0.08]],
        [-0.35, 0.0],
    );
    for way in [-1.0, 1.0] {
        bar(
            s,
            TRIM,
            f,
            [way * (half + 0.3), eave - 0.24],
            [0.0, ridge - 0.08],
            0.18,
            [0.0, 0.16],
        );
    }
    for u in [-3.2, 0.0, 3.2] {
        casement(s, f, u, 0.65, [0.0, 2.2], 2);
        casement(s, f, u, 0.65, [3.4, 5.0], 2);
    }
    for out in [Vec3::NEG_X, Vec3::X] {
        let f = side(SOUTH_WING, out);
        for u in [-5.4, -1.8, 1.8, 5.4] {
            casement(s, f, u, 0.65, [2.8, 4.4], 2);
            casement(s, f, u, 0.65, [-0.4, 1.4], 2);
        }
    }
}

fn chapel(s: &mut Scene) {
    let [x0, z0, x1, z1] = CHAPEL;
    let (eave, ridge) = (4.2, 9.1);
    slopes(s, GREEN, [x0 - 0.3, z0, x1 + 0.3, z1], (eave, ridge), false, 0.35);
    let half = (z1 - z0) / 2.0;
    for out in [Vec3::NEG_X, Vec3::X] {
        let f = side(CHAPEL, out);
        prism(
            s,
            BRICK,
            f,
            &[[-half, eave - 0.01], [half, eave - 0.01], [0.0, ridge - 0.1]],
            [-0.35, 0.0],
        );
        for way in [-1.0, 1.0] {
            bar(
                s,
                C(0x3f5f4f),
                f,
                [way * (half + 0.3), eave - 0.4],
                [0.0, ridge - 0.12],
                0.24,
                [0.0, 0.3],
            );
        }
        // The round window of the gable, and a pair of pointed ones below.
        ring(s, C(0x7f4632), f, [0.0, 5.3], 1.2, 1.5, [0.0, 0.08]);
        disc(s, FRAME, f, [0.0, 5.3], 1.2, 0.03);
        for i in 0..6 {
            let a = i as f32 * TAU / 6.0;
            ring(
                s,
                C(0x8a8778),
                f,
                [a.cos() * 0.72, 5.3 + a.sin() * 0.72],
                0.28,
                0.34,
                [0.03, 0.07],
            );
        }
        for u in [-3.9, 3.9] {
            let line = |more: f32| pointed(u, 0.4 + more, -0.2, 1.6);
            poly(s, LEADED, f, &line(0.0), 0.03);
            band(s, FRAME, f, &line(-0.01), &line(0.1), [0.0, 0.07]);
        }
    }
    let above = Vec3::new(80.0, 300.0, -134.0);
    let [a0, b0, a1, b1] = CHAPEL_AISLE;
    sheet3(
        s,
        GREEN,
        &[
            Vec3::new(a0 - 0.3, 3.9, b0 - 0.2),
            Vec3::new(a1 + 0.2, 3.9, b0 - 0.2),
            Vec3::new(a1 + 0.2, 2.72, b1 + 0.3),
            Vec3::new(a0 - 0.3, 2.72, b1 + 0.3),
        ],
        above,
    );
    for (x, out) in [(a0, Vec3::NEG_X), (a1, Vec3::X)] {
        tri(
            s,
            BRICK,
            [Vec3::new(x, 2.69, b0), Vec3::new(x, 3.8, b0), Vec3::new(x, 2.69, b1)],
            out,
        );
    }
    let [c0, d0, c1, d1] = CHAPEL_BACK;
    cube(s, GREEN, [c0 - 0.15, c1 + 0.15], [2.45, 2.62], [d0 + 0.02, d1 - 0.02]);
    // The door on the alley, under a red awning.
    let f = side(CHAPEL_AISLE, Vec3::Z);
    slab(s, FRAME, f, [-1.0, 1.0], [-2.0, 0.35], [0.0, 0.07]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            C(0x5a2a22),
            f,
            [way * 0.47 - 0.42, way * 0.47 + 0.42],
            [-2.0, 0.25],
            [0.07, 0.1],
        );
    }
    let red = C(0xb8323a);
    sheet3(
        s,
        red,
        &[
            f.p(-2.7, 1.75, 0.02),
            f.p(2.7, 1.75, 0.02),
            f.p(2.7, 0.95, 1.5),
            f.p(-2.7, 0.95, 1.5),
        ],
        above,
    );
    sheet3(
        s,
        red,
        &[
            f.p(-2.7, 1.73, 0.02),
            f.p(2.7, 1.73, 0.02),
            f.p(2.7, 0.93, 1.5),
            f.p(-2.7, 0.93, 1.5),
        ],
        f.p(0.0, -300.0, 0.0),
    );
    slab(s, red, f, [-2.7, 2.7], [0.66, 0.95], [1.46, 1.5]);
    let f = Face::new(Vec3::new(86.1, 0.0, CHAPEL[3]), Vec3::Z);
    for u in [-1.6, 0.6] {
        casement(s, f, u, 0.5, [0.2, 2.0], 2);
    }
}
