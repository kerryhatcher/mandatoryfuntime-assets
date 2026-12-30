//! The church itself: the nave between its buttresses, the tower, and the end behind the altar.

use super::*;

const LOUVRE: Ink = C(0x24342d);
const DOOR: Ink = C(0x96502f);
/// Where the buttresses of the nave stand, and how far out they reach at their feet.
const BAYS: usize = 5;
const REACH: f32 = 0.85;

/// The stages of the piers at the corners of the tower: the top of each, and how far it stands from the tower's middle.
const STAGES: [(f32, f32); 3] = [(9.5, 3.2), (15.9, 2.98), (22.2, 2.76)];
/// How far from the middle the inner sides of the piers are.
const INNER: f32 = 1.72;

fn tower_middle() -> [f32; 2] {
    [(TOWER[0] + TOWER[2]) / 2.0, (TOWER[1] + TOWER[3]) / 2.0]
}

const CORNERS: [[f32; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

fn buttress_places() -> impl Iterator<Item = f32> {
    (0..=BAYS).map(|i| NAVE[1] + 0.4 + (NAVE[3] - NAVE[1] - 0.8) * i as f32 / BAYS as f32)
}

/// A tall pointed window with leaded glass, and a hood over it on the front.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], hood: bool) {
    let spring = top - half * 1.6;
    let line = |more: f32| pointed(u, half + more, foot, spring);
    poly(s, LEADED, f, &line(0.0), 0.03);
    band(s, FRAME, f, &line(-0.02), &line(0.13), [0.0, 0.09]);
    slab(
        s,
        FRAME,
        f,
        [u - 0.035, u + 0.035],
        [foot, spring + half * 0.1],
        [0.03, 0.07],
    );
    for way in [-1.0, 1.0] {
        // The mullion parts in two at the top, which makes two small arches.
        let curve = arch(u + way * half / 2.0, half / 2.0, spring, half * 0.9, 6);
        for w in curve.windows(2) {
            bar(s, FRAME, f, w[0], w[1], 0.05, [0.03, 0.068]);
        }
        slab(
            s,
            FRAME,
            f,
            [u + way * half / 2.0 - 0.012, u + way * half / 2.0 + 0.012],
            [foot, spring],
            [0.03, 0.05],
        );
    }
    let rows = ((spring - foot) / 0.75).round() as usize;
    for i in 1..=rows {
        let v = foot + (spring - foot) * i as f32 / rows as f32;
        let thick = if i % 2 == 0 { 0.03 } else { 0.014 };
        slab(s, FRAME, f, [u - half, u + half], [v - thick, v + thick], [0.03, 0.06]);
    }
    slab(
        s,
        DARK,
        f,
        [u - half - 0.2, u + half + 0.2],
        [foot - 0.2, foot],
        [0.0, 0.16],
    );
    if hood {
        label(s, f, u, half + 0.32, spring);
    }
}

/// A moulding over the head of an arch, which turns out at its feet.
fn label(s: &mut Scene, f: Face, u: f32, half: f32, spring: f32) {
    band(
        s,
        DARK,
        f,
        &arch(u, half, spring, half * 1.5, 7),
        &arch(u, half + 0.14, spring, (half + 0.14) * 1.5, 7),
        [0.0, 0.16],
    );
    for way in [-1.0, 1.0] {
        let end = u + way * (half + 0.16);
        slab(
            s,
            DARK,
            f,
            [end - 0.17, end + 0.17],
            [spring - 0.15, spring],
            [0.0, 0.17],
        );
    }
}

/// A pale pinnacle: a square shaft with a small gable on each side, and a tall spike.
fn spike(s: &mut Scene, at: Vec3, half: f32, high: f32) {
    cube(
        s,
        STONE,
        [at.x - half, at.x + half],
        [at.y, at.y + high * 0.42],
        [at.z - half, at.z + half],
    );
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
        let f = Face::new(at + out * half, out);
        prism(
            s,
            STONE,
            f,
            &[
                [-half * 1.25, high * 0.36],
                [half * 1.25, high * 0.36],
                [0.0, high * 0.58],
            ],
            [-0.06, 0.05],
        );
    }
    let y = |t: f32| at.y + high * t;
    lathe(
        s,
        STONE,
        [at.x, at.z],
        &[
            (y(0.42), half * 1.1 * SQRT_2),
            (y(0.9), 0.05),
            (y(0.91), 0.12),
            (y(0.95), 0.12),
            (y(1.0), 0.01),
        ],
        4,
        FRAC_PI_4,
    );
}

pub fn draw(s: &mut Scene) {
    nave(s);
    tower(s);
    chancel(s);
}

fn nave(s: &mut Scene) {
    slopes(
        s,
        TIN,
        [NAVE[0], NAVE[1] - 0.35, NAVE[2], NAVE[3] - 0.05],
        (EAVES, RIDGE),
        true,
        0.35,
    );
    let half = (NAVE[2] - NAVE[0]) / 2.0;
    let north = side(NAVE, Vec3::NEG_Z);
    let south = side(NAVE, Vec3::Z);
    for f in [north, south] {
        prism(
            s,
            PLASTER,
            f,
            &[[-half, EAVES - 0.01], [half, EAVES - 0.01], [0.0, RIDGE - 0.08]],
            [-0.4, 0.0],
        );
    }
    for way in [-1.0, 1.0] {
        bar(
            s,
            C(0xa9764f),
            north,
            [way * (half + 0.3), EAVES - 0.36],
            [0.0, RIDGE - 0.24],
            0.3,
            [0.0, 0.33],
        );
        // A parapet at the back, higher than the roof.
        bar(
            s,
            STONE,
            south,
            [way * (half + 0.1), EAVES + 0.12],
            [0.0, RIDGE + 0.16],
            0.3,
            [-0.35, 0.12],
        );
        window(s, north, way * 5.3, 0.78, [0.9, 6.7], true);
    }
    window(s, south, 0.0, 0.5, [8.2, 10.6], true);
    cube(
        s,
        DARK,
        [NAVE[0] - 0.12, NAVE[2] + 0.12],
        [FOOT, 0.25],
        [NAVE[1] - 0.12, NAVE[3] - 0.01],
    );
    for out in [Vec3::NEG_X, Vec3::X] {
        let f = side(NAVE, out);
        slab(s, DARK, f, [-13.1, 13.1], [EAVES - 0.4, EAVES - 0.16], [0.0, 0.2]);
        let places: Vec<f32> = buttress_places().collect();
        for (i, &z) in places.iter().enumerate() {
            let u = along(f, z);
            slab(s, PLASTER, f, [u - 0.4, u + 0.4], [FOOT, 4.4], [0.0, REACH]);
            prism_side(s, f, u, [4.4, 5.2], [REACH, 0.5]);
            slab(s, PLASTER, f, [u - 0.34, u + 0.34], [4.4, 7.9], [0.0, 0.5]);
            slab(s, STONE, f, [u - 0.42, u + 0.42], [7.9, 8.12], [-0.05, 0.58]);
            slab(s, STONE, f, [u - 0.36, u + 0.36], [8.12, 9.1], [-0.2, 0.52]);
            spike(s, f.p(u, 9.1, 0.16), 0.24, 2.75);
            if let Some(next) = places.get(i + 1) {
                let middle = (z + next) / 2.0;
                // The sacristy and the link stand in front of the last windows.
                if middle < -160.5 {
                    window(s, f, along(f, middle), 0.72, [1.2, 6.5], false);
                }
            }
        }
    }
}

/// The sloping top of a stage of a buttress.
fn prism_side(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2], [far, near]: [f32; 2]) {
    let w = 0.4;
    let above = f.p(u, 300.0, 40.0);
    sheet3(
        s,
        STONE,
        &[
            f.p(u - w, low, far),
            f.p(u + w, low, far),
            f.p(u + w, high, near),
            f.p(u - w, high, near),
        ],
        above,
    );
    for way in [-w, w] {
        tri(
            s,
            PLASTER,
            [
                f.p(u + way, low, far),
                f.p(u + way, high, near),
                f.p(u + way, low, near),
            ],
            f.right * way.signum(),
        );
    }
}

fn tower(s: &mut Scene) {
    let [x, z] = tower_middle();
    for [sx, sz] in CORNERS {
        let mut foot = FOOT;
        for (i, (top, far)) in STAGES.into_iter().enumerate() {
            let (cx, cz, half) = (
                x + sx * (INNER + far) / 2.0,
                z + sz * (INNER + far) / 2.0,
                (far - INNER) / 2.0,
            );
            cube(s, PLASTER, [cx - half, cx + half], [foot, top], [cz - half, cz + half]);
            cube(
                s,
                DARK,
                [cx - half - 0.07, cx + half + 0.07],
                [top, top + 0.16],
                [cz - half - 0.07, cz + half + 0.07],
            );
            let next = if i < 2 { half - 0.05 } else { 0.38 };
            lathe(
                s,
                DARK,
                [cx, cz],
                &[(top + 0.16, half * SQRT_2), (top + 0.75, next * SQRT_2)],
                4,
                FRAC_PI_4,
            );
            foot = top;
        }
        cube(
            s,
            DARK,
            [x + sx * 2.46 - 0.86, x + sx * 2.46 + 0.86],
            [FOOT, 0.2],
            [z + sz * 2.46 - 0.86, z + sz * 2.46 + 0.86],
        );
        spike(s, Vec3::new(x + sx * 2.24, 22.7, z + sz * 2.24), 0.36, 4.0);
    }
    // The flat roof inside the battlements.
    cube(
        s,
        TIN,
        [TOWER[0] + 0.3, TOWER[2] - 0.3],
        [22.3, 22.65],
        [TOWER[1] + 0.3, TOWER[3] - 0.3],
    );
    for out in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X] {
        let f = side(TOWER, out);
        slab(s, DARK, f, [-INNER, INNER], [22.0, 22.25], [0.0, 0.16]);
        slab(s, PLASTER, f, [-1.9, 1.9], [22.25, 23.1], [-0.3, 0.06]);
        for i in 0..3 {
            let u = -1.15 + i as f32 * 1.15;
            slab(s, PLASTER, f, [u - 0.32, u + 0.32], [23.1, 23.75], [-0.3, 0.06]);
            slab(s, DARK, f, [u - 0.36, u + 0.36], [23.75, 23.85], [-0.34, 0.1]);
        }
        // The round opening, and the tall one of the belfry, both with slats.
        ring(s, DARK, f, [0.0, 20.5], 0.5, 0.68, [0.0, 0.12]);
        disc(s, LOUVRE, f, [0.0, 20.5], 0.5, 0.03);
        belfry(s, f);
        slab(s, DARK, f, [-INNER, INNER], [12.1, 12.28], [0.0, 0.1]);
    }
    front(s);
}

fn belfry(s: &mut Scene, f: Face) {
    let (half, foot, spring) = (0.78, 13.8, 17.4);
    let line = |more: f32| pointed(0.0, half + more, foot, spring);
    poly(s, LOUVRE, f, &line(0.0), 0.03);
    band(s, DARK, f, &line(-0.01), &line(0.12), [0.0, 0.1]);
    label(s, f, 0.0, half + 0.36, spring);
    slab(s, LOUVRE, f, [-0.04, 0.04], [foot, spring + 0.9], [0.03, 0.12]);
    let count = 16;
    for i in 0..count {
        let v = foot + 0.12 + i as f32 * (spring - foot) / count as f32;
        slab(
            s,
            C(0x33473e),
            f,
            [-half + 0.02, half - 0.02],
            [v, v + 0.07],
            [0.03, 0.09],
        );
    }
    slab(s, DARK, f, [-half - 0.2, half + 0.2], [foot - 0.18, foot], [0.0, 0.18]);
}

/// The door in its deep arch, the row of small battlements over it, and the shield.
fn front(s: &mut Scene) {
    let f = side(TOWER, Vec3::NEG_Z);
    let sill = grounds::SILL;
    let line = |half: f32| pointed(0.0, half, sill, 3.3);
    band(s, DARK, f, &line(1.27), &line(1.6), [0.0, 0.3]);
    poly(s, DOOR, f, &line(1.27), 0.03);
    slab(s, C(0x5d2f1b), f, [-0.02, 0.02], [sill, 5.2], [0.03, 0.045]);
    slab(s, C(0x7c4126), f, [-1.27, 1.27], [3.2, 3.36], [0.03, 0.1]);
    for way in [-1.0, 1.0] {
        for i in 0..6 {
            let v = sill + 0.18 + i as f32 * 0.57;
            slab(
                s,
                C(0xa9623d),
                f,
                [(way * 0.62) - 0.45, way * 0.62 + 0.45],
                [v, v + 0.42],
                [0.03, 0.065],
            );
        }
        slab(
            s,
            C(0x2a2622),
            f,
            [way * 0.1 - 0.03, way * 0.1 + 0.03],
            [sill + 1.0, sill + 1.3],
            [0.03, 0.1],
        );
    }
    slab(s, DARK, f, [-INNER, INNER], [6.3, 6.5], [0.0, 0.34]);
    slab(s, PLASTER, f, [-INNER, INNER], [6.5, 6.85], [0.0, 0.24]);
    for i in 0..4 {
        let u = -1.29 + i as f32 * 0.86;
        slab(s, PLASTER, f, [u - 0.24, u + 0.24], [6.85, 7.25], [0.0, 0.24]);
        slab(s, DARK, f, [u - 0.28, u + 0.28], [7.25, 7.33], [0.0, 0.29]);
    }
    prism(
        s,
        C(0xe6e2d8),
        f,
        &[
            [-0.6, 10.3],
            [-0.6, 9.4],
            [-0.45, 9.12],
            [0.0, 8.95],
            [0.45, 9.12],
            [0.6, 9.4],
            [0.6, 10.3],
            [0.0, 10.22],
        ],
        [0.0, 0.08],
    );
    // The lantern that hangs before the door, and the plate beside it.
    slab(s, M(Mat::Metal), f, [-0.02, 0.02], [4.6, 5.3], [0.36, 0.4]);
    slab(s, M(Mat::Metal), f, [-0.02, 0.02], [5.26, 5.3], [0.0, 0.4]);
    slab(s, M(Mat::Metal), f, [-0.17, 0.17], [4.02, 4.08], [0.21, 0.55]);
    slab(s, M(Mat::SignGlow), f, [-0.13, 0.13], [4.08, 4.5], [0.25, 0.51]);
    slab(s, M(Mat::Metal), f, [-0.17, 0.17], [4.5, 4.6], [0.21, 0.55]);
}

/// The end behind the altar has a roof with many folds and a small gable at the back.
fn chancel(s: &mut Scene) {
    let (top, eave) = (7.75, 5.72);
    let middle = 87.3;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let above = at(middle, 300.0, -155.0);
    let peak = at(middle, top, -156.6);
    let edge = [
        at(82.1, eave, -157.6),
        at(82.1, eave, -154.2),
        at(84.6, eave, -152.3),
        at(90.0, eave, -152.3),
        at(92.7, eave, -154.2),
        at(92.7, eave, -157.6),
    ];
    let wall = at(middle, top, -157.6);
    sheet3(s, TIN, &[edge[0], edge[1], peak, wall], above);
    sheet3(s, TIN, &[edge[1], edge[2], peak], above);
    sheet3(s, TIN, &[edge[3], edge[4], peak], above);
    sheet3(s, TIN, &[edge[4], edge[5], wall, peak], above);
    let back = Face::new(at(middle, 0.0, -152.6), Vec3::Z);
    for way in [-1.0, 1.0] {
        sheet3(
            s,
            TIN,
            &[
                at(middle + way * 2.8, eave - 0.02, -152.35),
                at(middle, 7.45, -152.35),
                peak,
                at(middle + way * 2.8, eave - 0.02, -152.9),
            ],
            above,
        );
        bar(s, STONE, back, [way * 2.7, eave + 0.02], [0.0, 7.45], 0.18, [0.0, 0.26]);
    }
    prism(
        s,
        PLASTER,
        back,
        &[[-2.55, eave - 0.03], [2.55, eave - 0.03], [0.0, 7.4]],
        [-0.25, 0.0],
    );
    window(s, back, 0.0, 0.55, [2.9, 5.9], true);
    // The flat roofs of the sacristy and the passage, inside low parapets.
    for (part, y) in [(SACRISTY, 6.4), (PASSAGE, 4.6)] {
        let [x0, z0, x1, z1] = part;
        let (x1, z0) = if y > 5.0 { (x1, z0) } else { (x1, z0 + 0.01) };
        cube(
            s,
            TIN,
            [x0 + 0.02, x1 - 0.02],
            [y - 0.3, y + 0.02],
            [z0 + 0.02, z1 - 0.02],
        );
        cube(s, STONE, [x0 - 0.1, x0 + 0.25], [y - 0.05, y + 0.25], [z0, z1 + 0.1]);
        cube(s, STONE, [x0 + 0.25, x1], [y - 0.05, y + 0.25], [z1 - 0.25, z1 + 0.1]);
    }
    let west = side(SACRISTY, Vec3::NEG_X);
    for u in [-1.7, 1.7] {
        window(s, west, u, 0.42, [1.2, 3.9], false);
    }
    // The tall chimney of the boiler.
    cube(s, STONE, [92.5, 93.4], [FOOT, 12.0], [-154.3, -153.4]);
    cube(s, STONE, [92.4, 93.5], [12.0, 12.3], [-154.4, -153.3]);
}
