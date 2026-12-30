//! The brick courthouse of 1924: its walls, windows, stone bands and the two fronts with columns.

use super::*;

/// How far the block behind the columns stands out from the wall, half its length, and how far the columns are out.
const PORTICO: f32 = 3.0;
const HALF: f32 = 5.25;
const COLUMN_OUT: f32 = 2.25;
/// Each side of the middle, where the columns are.
const COLUMNS: [f32; 4] = [-4.45, -2.97, 2.97, 4.45];
/// The arch of the way in: half its width, and the height of its floor, its spring and its crown.
const ARCH: [f32; 4] = [2.15, 0.35, 4.0, 4.75];
/// How deep the arch is.
const DEEP: f32 = 2.0;
/// Half the width of the steps, and how far they reach from the arch.
const STEPS: [f32; 2] = [3.2, 4.2];
const STREET: f32 = -1.45;

/// The two fronts with columns: on Mulberry Street and on Second Street.
fn porticos() -> [Face; 2] {
    [
        Face::new(Vec3::new(MIDDLE.x, 0.0, FRONT[3]), Vec3::Z),
        Face::new(Vec3::new(WING[2], 0.0, MIDDLE.y), Vec3::X),
    ]
}

pub fn build(m: &mut Model) {
    for f in porticos() {
        let plan = |u: [f32; 2], d: [f32; 2]| {
            [[u[0], d[0]], [u[0], d[1]], [u[1], d[1]], [u[1], d[0]]]
                .map(|[u, d]| {
                    let p = f.p(u, 0.0, d);
                    [p.x, p.z]
                })
                .to_vec()
        };
        let brick = Mat::RedBrick;
        let [half, floor, spring, _] = ARCH;
        for side in [-1.0f32, 1.0] {
            m.solid(brick, plan([side * half, side * HALF], [0.0, PORTICO]), FOOT, BELT[0]);
        }
        m.solid(brick, plan([-half, half], [0.0, PORTICO - DEEP]), FOOT, BELT[0]);
        m.solid(brick, plan([-HALF, HALF], [0.0, PORTICO]), spring + 1.0, BELT[0]);
        // The floor of the porch, and the steps down to the walk. Two rails run down each side and one in the middle.
        m.floor(
            plan([-half, half], [PORTICO - DEEP, PORTICO + 0.4]),
            floor,
            0.4,
            Mat::Concrete,
            Mat::Concrete,
        );
        let at = |u: f32, d: f32| {
            let p = f.p(u, 0.0, d);
            Vec2::new(p.x, p.z)
        };
        let (top, foot) = (PORTICO + 0.4, PORTICO + STEPS[1]);
        m.ramp(
            at(0.0, foot),
            at(0.0, top),
            STEPS[0] * 2.0,
            STREET,
            floor,
            0.05,
            Mat::Concrete,
            Mat::Concrete,
        );
        let count = 11;
        for i in 0..count {
            let (a, b) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            m.show(
                Mat::Concrete,
                plan([-STEPS[0], STEPS[0]], [foot + (top - foot) * a, top]),
                if i == 0 {
                    FOOT / 2.0
                } else {
                    STREET + (floor - STREET) * a
                },
                STREET + (floor - STREET) * b,
            );
        }
        // Many short pieces pass for a rail that slopes.
        let pieces = 44;
        for (i, u) in (0..pieces).flat_map(|i| [-STEPS[0] + 0.1, 0.0, STEPS[0] - 0.1].map(|u| (i, u))) {
            let [d0, d1] = [i, i + 1].map(|i| foot + (top - foot) * i as f32 / pieces as f32);
            let rise = (floor - STREET) / pieces as f32;
            let y = STREET + rise * (i + 1) as f32;
            m.solid(
                Mat::Metal,
                plan([u - 0.025, u + 0.025], [d1, d0]),
                y + 0.88 - rise,
                y + 0.93,
            );
            if i % 14 == 0 {
                m.show(
                    Mat::Metal,
                    plan([u - 0.02, u + 0.02], [d0 - 0.02, d0 + 0.02]),
                    y - 0.1,
                    y + 0.9,
                );
            }
        }
        // The stone blocks each side of the steps, with a lamp on each.
        for side in [-1.0f32, 1.0] {
            m.solid(
                Mat::Cream,
                plan([side * STEPS[0], side * (STEPS[0] + 1.6)], [PORTICO, foot - 0.6]),
                FOOT / 2.0,
                PLINTH,
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    for m in &MASSES {
        let [x0, z0, x1, z1] = m.plan;
        cube(s, m.ink, [x0, x1], [m.low, m.top], [z0, z1]);
        cube(
            s,
            if m.low > 0.0 { ROOFING } else { STONE },
            [x0 - 0.08, x1 + 0.08],
            [m.top - 0.25, m.top],
            [z0 - 0.08, z1 + 0.08],
        );
        cube(
            s,
            ROOFING,
            [x0 + 0.3, x1 - 0.3],
            [m.top, m.top + 0.02],
            [z0 + 0.3, z1 - 0.3],
        );
    }
    // The low slopes over the north range, and the machines on the roofs.
    for x in [[-31.0, -22.0], [-15.6, -3.0]] {
        hip_roof(s, [x[0], x[1], -114.4, -100.0]);
    }
    for (x, z, long) in [
        (-26.5, -86.0, 7.0),
        (-18.6, -113.0, 3.2),
        (-18.6, -108.8, 3.0),
        (-17.4, -68.6, 2.6),
        (-17.0, -64.6, 2.8),
    ] {
        cube(
            s,
            C(0xb9beb9),
            [x - 1.4, x + 1.4],
            [20.2, 23.0],
            [z - long / 2.0, z + long / 2.0],
        );
    }

    let face = |x: f32, z: f32, out: Vec3| Face::new(Vec3::new(x, 0.0, z), out);
    // Each length of wall: its face, its half length, and its windows, as pairs or single.
    let mulberry = face(MIDDLE.x, FRONT[3], Vec3::Z);
    let second = face(WING[2], MIDDLE.y, Vec3::X);
    dress(
        s,
        mulberry,
        [-15.1, 15.0],
        &[(-11.45, 2), (-6.52, 1), (6.52, 1), (11.45, 2)],
        true,
    );
    dress(
        s,
        second,
        [-11.5, 12.8],
        &[(-9.7, 2), (-6.52, 1), (6.52, 1), (10.4, 2)],
        true,
    );
    dress(s, face(0.65, WING[3], Vec3::Z), [-2.15, 2.15], &[(0.0, 3)], true);
    dress(s, face(0.65, WING[1], Vec3::NEG_Z), [-2.15, 2.15], &[(0.0, 1)], true);
    dress(
        s,
        face(FRONT[2], -67.6, Vec3::X),
        [-7.4, 7.4],
        &[(-3.55, 2), (3.55, 2)],
        true,
    );
    dress(
        s,
        face(NORTH[2], -107.15, Vec3::X),
        [-7.85, 7.85],
        &[(-4.0, 2), (4.0, 2)],
        true,
    );
    dress(s, face(-5.55, NORTH[1], Vec3::NEG_Z), [-4.05, 4.05], &[(0.0, 2)], true);
    dress(s, face(-9.6, -117.75, Vec3::X), [-2.75, 2.75], &[(0.0, 1)], false);
    dress(
        s,
        face(-16.8, -120.5, Vec3::NEG_Z),
        [-7.2, 7.2],
        &[(-4.6, 1), (4.6, 1)],
        false,
    );
    dress(s, face(-27.5, NORTH[1], Vec3::NEG_Z), [-3.5, 3.5], &[(0.0, 2)], false);
    for f in porticos() {
        portico(s, f);
    }
    // The accessible door on Second Street, under a small awning.
    let door = second.moved(6.6, 0.0, 0.0);
    slab(s, STONE, door, [-0.95, 0.95], [-2.2, 1.0], [0.0, 0.3]);
    slab(s, FRAME, door, [-0.6, 0.6], [-1.6, 0.65], [0.3, 0.34]);
    slab(s, PANE, door, [-0.42, 0.42], [-0.6, 0.5], [0.34, 0.35]);
    for (corners, up) in [
        (
            [[-1.1, 1.35, 0.3], [1.1, 1.35, 0.3], [1.1, 0.85, 1.5], [-1.1, 0.85, 1.5]],
            9.0,
        ),
        (
            [[-1.1, 1.3, 0.3], [1.1, 1.3, 0.3], [1.1, 0.8, 1.5], [-1.1, 0.8, 1.5]],
            -9.0,
        ),
    ] {
        sheet3(
            s,
            C(0x33383c),
            &corners.map(|[u, v, d]| door.p(u, v, d)),
            door.p(0.0, up, 0.9),
        );
    }
    slab(s, C(0x33383c), door, [-1.1, 1.1], [0.72, 0.9], [1.46, 1.5]);
}

fn hip_roof(s: &mut Scene, [x0, x1, z0, z1]: [f32; 4]) {
    let low = [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[x, z]| Vec3::new(x, 21.2, z));
    let high = [
        [x0 + 2.6, z0 + 2.6],
        [x1 - 2.6, z0 + 2.6],
        [x1 - 2.6, z1 - 2.6],
        [x0 + 2.6, z1 - 2.6],
    ]
    .map(|[x, z]| Vec3::new(x, 22.3, z));
    let above = Vec3::new((x0 + x1) / 2.0, 60.0, (z0 + z1) / 2.0);
    for i in 0..4 {
        sheet3(
            s,
            ROOFING,
            &[low[i], low[(i + 1) % 4], high[(i + 1) % 4], high[i]],
            above,
        );
    }
    sheet3(s, ROOFING, &high, above);
}

/// The stone bands and the windows of a length of wall, whose ends are at `ends`. Each group of windows has its middle
/// and how many are in it, and 3 is a pair of narrow ones. A `fine` wall has the great cornice.
fn dress(s: &mut Scene, f: Face, ends: [f32; 2], groups: &[(f32, usize)], fine: bool) {
    let [a, b] = ends;
    // The stone foot, with its rounded top, and the belt.
    slab(s, STONE, f, ends, [FOOT, PLINTH - 0.15], [0.0, 0.16]);
    slab(s, STONE, f, ends, [PLINTH - 0.18, PLINTH], [0.0, 0.24]);
    slab(s, STONE, f, ends, [BELT[0], BELT[1]], [0.0, 0.08]);
    slab(s, STONE, f, ends, [BELT[0] - 0.12, BELT[0] + 0.1], [0.0, 0.18]);
    // The brick of the ground storey is in courses with sunk joints.
    let mut y = PLINTH + 0.42;
    while y < BELT[0] - 0.2 {
        slab(s, C(0x6b382d), f, ends, [y, y + 0.05], [0.0, 0.012]);
        y += 0.47;
    }
    beam(s, f, ends, 0.0, fine);
    slab(s, STONE, f, ends, [BEAM[1], 17.0], [0.0, 0.06]);
    slab(s, STONE, f, ends, [20.3, 20.6], [0.0, 0.14]);

    for &(u, count) in groups {
        let (width, places): (f32, &[f32]) = match count {
            2 => (1.42, &[-0.92, 0.92]),
            3 => (0.85, &[-0.62, 0.62]),
            _ => (1.42, &[0.0]),
        };
        let reach = places[places.len() - 1] + width / 2.0;
        for &du in places {
            window(s, f, u + du, [-1.35, -0.4], width, [1, 1], fine);
            window(s, f, u + du, [1.4, 3.55], width, [1, 2], true);
            window(s, f, u + du, [3.95, 4.7], width, [4, 2], true);
            window(s, f, u + du, [6.2, 9.1], width, [1, 2], true);
            if count == 3 {
                // A stair behind: its windows are out of step with the floors.
                window(s, f, u + du, [9.4, 11.1], width, [1, 2], true);
                window(s, f, u + du, [12.3, 13.85], width, [1, 2], true);
            } else {
                window(s, f, u + du, [10.8, 13.85], width, [1, 2], true);
            }
            window(
                s,
                f,
                u + du,
                [17.1, 19.6],
                width,
                [if count == 3 { 3 } else { 4 }, 4],
                true,
            );
        }
        slab(
            s,
            STONE,
            f,
            [u - reach - 0.15, u + reach + 0.15],
            [1.05, 1.3],
            [0.0, 0.16],
        );
        for sill in [6.08, 10.6] {
            slab(
                s,
                STONE,
                f,
                [u - reach - 0.1, u + reach + 0.1],
                [sill, sill + 0.12],
                [0.0, 0.14],
            );
        }
        slab(
            s,
            C(0x7a3f32),
            f,
            [u - reach - 0.1, u + reach + 0.1],
            [9.2, 9.45],
            [0.0, 0.03],
        );
        slab(
            s,
            C(0x7a3f32),
            f,
            [u - reach - 0.1, u + reach + 0.1],
            [13.95, 14.2],
            [0.0, 0.03],
        );
    }
    // Vents in the beam.
    let mut u = a + 3.9;
    while fine && u < b - 1.0 {
        slab(s, C(0x2e2a28), f, [u - 0.27, u + 0.27], [15.05, 15.6], [0.1, 0.115]);
        u += 4.95;
    }
}

/// The stone beam and cornice under the top storey, `out` metres from the wall. A plain one is only a band.
fn beam(s: &mut Scene, f: Face, [a, b]: [f32; 2], out: f32, fine: bool) {
    slab(s, STONE, f, [a, b], [BEAM[0], 15.8], [0.0, out + 0.1]);
    slab(s, STONE, f, [a - 0.06, b + 0.06], [14.86, 14.96], [0.0, out + 0.17]);
    if !fine {
        slab(s, STONE, f, [a, b], [15.8, BEAM[1]], [0.0, out + 0.2]);
        return;
    }
    slab(s, DUSK, f, [a - 0.1, b + 0.1], [15.72, 15.88], [0.0, out + 0.3]);
    slab(s, STONE, f, [a - 0.5, b + 0.5], [15.88, 16.15], [0.0, out + 0.75]);
    slab(s, STONE, f, [a - 0.7, b + 0.7], [16.15, BEAM[1]], [0.0, out + 1.0]);
    let count = ((b - a) / 1.23).round().max(1.0) as usize;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * (b - a) / count as f32;
        slab(
            s,
            STONE,
            f,
            [u - 0.16, u + 0.16],
            [14.96, 15.7],
            [out + 0.1, out + 0.17],
        );
        for k in [-0.055, 0.055] {
            slab(
                s,
                DUSK,
                f,
                [u + k - 0.02, u + k + 0.02],
                [15.0, 15.6],
                [out + 0.17, out + 0.18],
            );
        }
    }
}

/// A window with pale metal frames: `v` is its foot and head, and `panes` how many across and up.
pub fn window(
    s: &mut Scene,
    f: Face,
    u: f32,
    [low, high]: [f32; 2],
    width: f32,
    [across, up]: [usize; 2],
    there: bool,
) {
    if !there {
        return;
    }
    let h = width / 2.0;
    slab(
        s,
        FRAME,
        f,
        [u - h - 0.08, u + h + 0.08],
        [low - 0.06, high + 0.08],
        [0.0, 0.05],
    );
    let glass = if s.random() < 0.22 { M(Mat::LitWindow) } else { PANE };
    panel(s, glass, f, [u - h, u + h], [low, high], 0.056);
    for i in 1..across {
        let x = u - h + width * i as f32 / across as f32;
        slab(s, FRAME, f, [x - 0.02, x + 0.02], [low, high], [0.05, 0.075]);
    }
    for i in 1..up {
        let y = low + (high - low) * i as f32 / up as f32;
        slab(s, FRAME, f, [u - h, u + h], [y - 0.025, y + 0.025], [0.05, 0.08]);
    }
}

/// The brick porch and its arch, the four columns over it, and what they carry.
fn portico(s: &mut Scene, f: Face) {
    let out = f.moved(0.0, 0.0, PORTICO);
    let [half, floor, spring, crown] = ARCH;
    // The arch is cut in the front of the porch, so the wall over it is drawn round the curve.
    let curve = |half: f32, rise: f32, steps: usize| -> Vec<[f32; 2]> {
        (0..=steps)
            .map(|i| {
                let t = i as f32 / steps as f32 * 2.0 - 1.0;
                [half * t, spring + rise * (1.0 - t * t)]
            })
            .collect()
    };
    let inner = curve(half, crown - spring, 12);
    for pair in inner.windows(2) {
        let [p, q] = [pair[0], pair[1]];
        poly(s, BRICKS, out, &[p, q, [q[0], 5.3], [p[0], 5.3]], 0.0);
        // The vault behind it.
        let back = -DEEP;
        sheet3(
            s,
            C(0xc9bfa9),
            &[
                out.p(p[0], p[1], 0.0),
                out.p(q[0], q[1], 0.0),
                out.p(q[0], q[1], back),
                out.p(p[0], p[1], back),
            ],
            out.p(0.0, floor, -1.0),
        );
    }
    let outer = curve(half + 0.55, crown - spring + 0.5, 12);
    band(s, C(0x74392d), out, &inner, &outer, [0.0, 0.05]);
    prism(
        s,
        STONE,
        out,
        &[[-0.2, crown - 0.05], [0.2, crown - 0.05], [0.3, 5.35], [-0.3, 5.35]],
        [0.0, 0.18],
    );
    // The doors: four leaves of pale wood under rows of small panes.
    let doors = f.moved(0.0, 0.0, PORTICO - DEEP);
    let mut head = curve(half, crown - spring, 12);
    head.extend([[half, floor], [-half, floor]]);
    poly(s, FRAME, doors, &head, 0.02);
    for i in 0..6 {
        let u = -half + 0.42 + i as f32 * (2.0 * half - 0.84) / 5.0;
        let edge = i == 0 || i == 5;
        slab(
            s,
            PANE,
            doors,
            [u - 0.26, u + 0.26],
            [if edge { 1.0 } else { 1.35 }, 2.35],
            [0.02, 0.04],
        );
        slab(
            s,
            C(0xb8b39f),
            doors,
            [u - 0.24, u + 0.24],
            [0.5, if edge { 0.85 } else { 1.1 }],
            [0.02, 0.04],
        );
        for (low, high) in [(2.6, 3.35), (3.5, if edge { 3.95 } else { 4.2 })] {
            slab(
                s,
                M(Mat::LitWindow),
                doors,
                [u - 0.26, u + 0.26],
                [low, high],
                [0.02, 0.04],
            );
            slab(s, FRAME, doors, [u - 0.015, u + 0.015], [low, high], [0.04, 0.05]);
            let y = (low + high) / 2.0;
            slab(
                s,
                FRAME,
                doors,
                [u - 0.26, u + 0.26],
                [y - 0.015, y + 0.015],
                [0.04, 0.05],
            );
        }
    }
    // A lantern hangs in the arch.
    let lamp = out.p(0.0, 0.0, -0.8);
    lathe(s, M(Mat::Metal), [lamp.x, lamp.z], &[(4.25, 0.02), (4.7, 0.02)], 6, 0.0);
    lathe(
        s,
        M(Mat::SignGlow),
        [lamp.x, lamp.z],
        &[(3.85, 0.1), (4.2, 0.14), (4.28, 0.03)],
        6,
        0.0,
    );

    // The porch's stone foot, its courses, narrow windows, and the brackets over them.
    for side in [-1.0f32, 1.0] {
        let span = |a: f32, b: f32| if side > 0.0 { [a, b] } else { [-b, -a] };
        slab(s, STONE, out, span(half, HALF), [FOOT, PLINTH], [0.0, 0.16]);
        let mut y = PLINTH + 0.42;
        while y < BELT[0] - 0.2 {
            slab(s, C(0x6b382d), out, span(half + 0.6, HALF), [y, y + 0.05], [0.0, 0.012]);
            y += 0.47;
        }
        window(s, out, side * 3.7, [2.35, 3.55], 0.5, [1, 2], true);
        slab(s, STONE, out, span(3.5, 3.9), [4.5, 5.3], [0.0, 0.22]);
        slab(s, STONE, out, span(3.58, 3.82), [4.2, 4.5], [0.0, 0.12]);
        // The returns to the wall.
        let end = Face::new(
            f.p(side * HALF, 0.0, PORTICO / 2.0),
            if side > 0.0 {
                f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0)
            } else {
                f.p(-1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0)
            },
        );
        slab(
            s,
            STONE,
            end,
            [-PORTICO / 2.0, PORTICO / 2.0],
            [FOOT, PLINTH],
            [0.0, 0.16],
        );
        let lamp = f.p(side * (STEPS[0] + 0.8), 0.0, PORTICO + 1.6);
        lathe(
            s,
            M(Mat::Metal),
            [lamp.x, lamp.z],
            &[
                (PLINTH, 0.17),
                (PLINTH + 0.3, 0.07),
                (PLINTH + 2.1, 0.05),
                (PLINTH + 2.2, 0.12),
            ],
            8,
            0.0,
        );
        lathe(
            s,
            M(Mat::LampPale),
            [lamp.x, lamp.z],
            &[(PLINTH + 2.2, 0.12), (PLINTH + 2.45, 0.2), (PLINTH + 2.7, 0.03)],
            8,
            0.0,
        );
    }
    // The belt, which is also the floor under the columns, and the county's name on it.
    slab(
        s,
        STONE,
        f,
        [-HALF - 0.1, HALF + 0.1],
        [BELT[0], BELT[1]],
        [0.0, PORTICO + 0.1],
    );
    slab(
        s,
        STONE,
        f,
        [-HALF - 0.2, HALF + 0.2],
        [BELT[0] - 0.12, BELT[0] + 0.1],
        [0.0, PORTICO + 0.2],
    );
    let along = f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0);
    let ahead = f.p(0.0, 0.0, 1.0) - f.p(0.0, 0.0, 0.0);
    s.letters(
        Mat::Metal,
        "BIBB COUNTY",
        f.p(0.0, 5.72, PORTICO + 0.12),
        along,
        ahead,
        0.062,
    );
    // Its iron balcony, three windows on each floor, and the stone between them.
    let edge = PORTICO + 0.02;
    for v in [6.2, 6.95] {
        slab(s, IRON, f, [-2.3, 2.3], [v, v + 0.05], [edge, edge + 0.05]);
    }
    for i in 0..=24 {
        let u = -2.3 + i as f32 * 4.6 / 24.0;
        slab(
            s,
            IRON,
            f,
            [u - 0.012, u + 0.012],
            [6.1, 6.95],
            [edge + 0.01, edge + 0.035],
        );
    }
    for i in 0..6 {
        let u = -1.92 + i as f32 * 0.767;
        bar(
            s,
            IRON,
            f,
            [u - 0.36, 6.25],
            [u + 0.36, 6.95],
            0.03,
            [edge, edge + 0.03],
        );
        bar(
            s,
            IRON,
            f,
            [u - 0.36, 6.95],
            [u + 0.36, 6.25],
            0.03,
            [edge, edge + 0.03],
        );
    }
    for (u, width) in [(-1.55, 0.95), (0.0, 1.42), (1.55, 0.95)] {
        window(s, f, u, [6.2, 9.1], width, [1, 2], true);
        window(s, f, u, [10.8, 13.85], width, [1, 2], true);
    }
    slab(s, STONE, f, [-2.12, 2.12], [9.35, 10.55], [0.0, 0.1]);
    s.letters(
        Mat::Charcoal,
        "J. TAYLOR PHILLIPS",
        f.p(0.0, 10.15, 0.12),
        along,
        ahead,
        0.036,
    );
    s.letters(Mat::Charcoal, "COURTHOUSE", f.p(0.0, 9.75, 0.12), along, ahead, 0.036);
    // The columns, in pairs. Each pair carries its own piece of the beam, and a stone on top of that.
    for u in COLUMNS {
        let at = f.p(u, 0.0, COLUMN_OUT);
        cube(
            s,
            STONE,
            [at.x - 0.62, at.x + 0.62],
            [6.1, 6.35],
            [at.z - 0.62, at.z + 0.62],
        );
        lathe(
            s,
            STONE,
            [at.x, at.z],
            &[
                (6.35, 0.62),
                (6.55, 0.6),
                (6.7, 0.52),
                (9.0, 0.52),
                (13.75, 0.43),
                (13.8, 0.48),
                (13.9, 0.44),
                (14.05, 0.44),
                (14.25, 0.6),
            ],
            20,
            0.0,
        );
        cube(
            s,
            STONE,
            [at.x - 0.64, at.x + 0.64],
            [14.25, 14.55],
            [at.z - 0.64, at.z + 0.64],
        );
        let top = f.moved(u, 0.0, 0.0);
        slab(s, STONE, top, [-0.42, 0.42], [16.45, 17.9], [0.0, 1.1]);
        slab(s, STONE, top, [-0.34, 0.34], [17.9, 20.4], [0.0, 0.5]);
        slab(s, DUSK, top, [-0.2, 0.2], [18.2, 20.1], [0.5, 0.52]);
        // The pilaster on the wall behind.
        slab(s, STONE, top, [-0.5, 0.5], [6.1, 14.55], [0.0, 0.14]);
    }
    for side in [-1.0f32, 1.0] {
        let pair = f.moved(side * 3.71, 0.0, 0.0);
        beam(s, pair, [-1.42, 1.42], COLUMN_OUT + 0.45, true);
        // The ends of that piece, which `beam` leaves flat.
        disc(s, DUSK, pair, [0.0, 15.33], 0.24, COLUMN_OUT + 0.56);
        disc(s, STONE, pair, [0.0, 15.33], 0.17, COLUMN_OUT + 0.565);
    }
    for (u, width) in [(-1.45, 1.2), (0.0, 1.2), (1.45, 1.2)] {
        window(s, f, u, [17.1, 19.6], width, [3, 4], true);
    }
    slab(s, BRICKS, f, [-HALF, HALF], [20.0, 21.2], [0.0, 0.3]);
    slab(s, STONE, f, [-HALF - 0.1, HALF + 0.1], [20.9, 21.25], [0.0, 0.45]);
}
