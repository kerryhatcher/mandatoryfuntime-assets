//! The schoolhouse of 1901-02.

use super::{
    outdoors::{handrail, steps},
    *,
};

/// The pale band at the level of the first floor's sills, and the line of its windows' heads.
const BAND: f32 = 34.0;
pub const FIRST: [f32; 2] = [34.12, 36.85];
pub const SECOND: [f32; 2] = [38.7, 41.2];
/// The underside of the cornice.
const FRIEZE: f32 = 41.65;
/// The windows of the two front wings.
pub const BAYS: [f32; 6] = [1345.35, 1347.5, 1349.65, 1360.75, 1362.9, 1365.05];
/// Where the steps end and the landing begins.
const HEAD: f32 = -981.0;
pub const FOOT: f32 = -982.75;

fn west(x: f32, z: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, z), Vec3::NEG_X)
}

pub fn build(m: &mut Model) {
    let [_, z0, x1, z1] = RECESS;
    m.floor(rect([HEAD, z0, x1, z1]), FLOOR, 2.0, Mat::Stone, Mat::Stone);
    let low = map::ground(Vec2::new(FOOT, MIDDLE));
    let (foot, head) = (Vec2::new(FOOT, MIDDLE), Vec2::new(HEAD, MIDDLE));
    steps(m, foot, head, z1 - z0 - 0.02, [low, FLOOR], Mat::Stone);
    for z in [-3.1, -1.45, 1.45, 3.1] {
        handrail(m, foot + Vec2::Y * z, head + Vec2::Y * z, [low, FLOOR], Mat::Ivy);
    }
    // The ceiling over it, which is the roof's cornice.
    m.floor(rect(RECESS), EAVES, EAVES - FRIEZE, Mat::Roof, Mat::Buff);
}

/// A flat arch of bricks on end over an opening.
fn flat_arch(s: &mut Scene, f: Face, u: f32, v: f32, wide: f32) {
    let h = wide / 2.0;
    poly(
        s,
        C(0xa8492f),
        f,
        &[
            [u - h, v],
            [u + h, v],
            [u + h + 0.14, v + 0.36],
            [u - h - 0.14, v + 0.36],
        ],
        0.012,
    );
    let count = (wide / 0.12) as usize;
    for i in 1..count {
        let t = i as f32 / count as f32 * 2.0 - 1.0;
        bar(
            s,
            C(0xc9a58c),
            f,
            [u + t * h, v],
            [u + t * (h + 0.14), v + 0.36],
            0.012,
            [0.0, 0.016],
        );
    }
}

/// Bricks that stand out in bands at a corner.
fn banded(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let mut v = BAND + 0.25;
    while v < FRIEZE - 0.3 {
        slab(s, C(0x8d3b29), f, [a, b], [v, v + 0.34], [0.0, 0.045]);
        v += 0.46;
    }
}

pub fn draw(s: &mut Scene) {
    // `inside` has the brick walls.
    let [x0, z0, x1, z1] = REAR;
    cube(s, M(Mat::Roof), [x0, x1], [40.9, 41.0], [z0, z1]);
    let [x0, z0, x1, z1] = LINK;
    cube(s, NEW_BRICK, [x0, x1], [27.0, 40.1], [z0, z1]);
    cube(s, M(Mat::Roof), [x0, x1], [40.1, 40.2], [z0, z1]);
    front(s);
    entrance(s);
    sides(s);
    cornice(s);
    roofs(s);
}

fn front(s: &mut Scene) {
    let f = west(FRONT, 0.0);
    for [_, z0, _, z1] in [NORTH_FRONT, SOUTH_FRONT] {
        slab(s, STONE, f, [z0, z1], [BAND - 0.02, BAND + 0.12], [0.0, 0.06]);
        for u in [z0 + 1.35, z1 - 1.75] {
            // Vents: gaps between the bricks of the basement.
            for (i, k) in (0..8).flat_map(|i| (0..4).map(move |k| (i, k))) {
                let u = u + i as f32 * 0.14 + (k % 2) as f32 * 0.07 - 0.5;
                slab(
                    s,
                    C(0x2a1a16),
                    f,
                    [u, u + 0.06],
                    [32.75 + k as f32 * 0.09, 32.82 + k as f32 * 0.09],
                    [0.0, 0.006],
                );
            }
        }
    }
    for u in BAYS {
        for [low, high] in [FIRST, SECOND] {
            window(s, f, u, [low, high], 1.08, (3, 4));
            flat_arch(s, f, u, high, 1.08);
        }
        slab(
            s,
            STONE,
            f,
            [u - 0.66, u + 0.66],
            [SECOND[0] - 0.15, SECOND[0]],
            [0.0, 0.1],
        );
    }
    let [_, r0, back, r1] = RECESS;
    for [a, b] in [
        [r0 - 1.0, r0],
        [r1, r1 + 1.0],
        [NORTH_FRONT[1], NORTH_FRONT[1] + 0.75],
        [SOUTH_FRONT[3] - 0.75, SOUTH_FRONT[3]],
    ] {
        banded(s, f, [a, b]);
    }
    for (z, out) in [(r0, Vec3::Z), (r1, Vec3::NEG_Z)] {
        let g = Face::new(Vec3::new((FRONT + back) / 2.0, 0.0, z), out);
        let half = (back - FRONT) / 2.0;
        let outer = if g.right.x < 0.0 {
            [half - 0.7, half]
        } else {
            [-half, 0.7 - half]
        };
        banded(s, g, outer);
        slab(s, STONE, g, [-half, half], [BAND - 0.02, BAND + 0.12], [0.0, 0.05]);
    }
    for z in [r0 - 1.25, r1 + 1.15, NORTH_FRONT[1] + 0.95, SOUTH_FRONT[3] - 0.95] {
        slab(s, PIPE, f, [z - 0.06, z + 0.06], [32.4, FRIEZE], [0.06, 0.16]);
    }
    // The school's name, in metal letters between the storeys.
    s.letters(
        Mat::Copper,
        "ALEXANDER II",
        f.p(1347.5, 37.95, 0.04),
        f.right,
        f.out,
        0.062,
    );
    // The stone tablet and the bronze one, on the side of the recess.
    let g = Face::new(Vec3::new(-980.4, 0.0, r0), Vec3::Z);
    slab(s, C(0xe2ded2), g, [-0.45, 0.45], [35.1, 35.7], [0.0, 0.05]);
    slab(s, C(0x4a3524), g, [-0.2, 0.25], [34.5, 34.95], [0.0, 0.05]);
}

fn entrance(s: &mut Scene) {
    let f = west(RECESS[2], MIDDLE);
    let spring = 35.55;
    let pi = std::f32::consts::PI;
    slab(s, STONE, f, [-3.25, -1.7], [BAND - 0.02, BAND + 0.12], [0.0, 0.05]);
    slab(s, STONE, f, [1.7, 3.25], [BAND - 0.02, BAND + 0.12], [0.0, 0.05]);
    // The wide arch of bricks, four rings of them.
    for ring in 0..4 {
        let r = 1.42 + ring as f32 * 0.19;
        let ink = if ring % 2 == 0 { C(0xa8492f) } else { C(0x98402a) };
        band(
            s,
            ink,
            f,
            &circle(0.0, spring, r, 0.0, pi, 24),
            &circle(0.0, spring, r + 0.18, 0.0, pi, 24),
            [0.0, 0.03],
        );
    }
    // The green frame, with panes over and beside the doors.
    poly(s, GREEN, f, &circle(0.0, spring, 1.4, 0.0, pi, 24), 0.03);
    band(
        s,
        C(0x2d5a50),
        f,
        &circle(0.0, spring, 1.28, 0.0, pi, 24),
        &circle(0.0, spring, 1.4, 0.0, pi, 24),
        [0.03, 0.09],
    );
    band(
        s,
        C(0x2d5a50),
        f,
        &circle(0.0, spring, 0.84, 0.0, pi, 20),
        &circle(0.0, spring, 0.93, 0.0, pi, 20),
        [0.03, 0.09],
    );
    for (from, to) in [(0.12, 0.98), (1.1, 2.04), (2.16, 3.02)] {
        let steps = 8;
        band(
            s,
            PANE,
            f,
            &circle(0.0, spring, 0.96, from, to, steps),
            &circle(0.0, spring, 1.24, from, to, steps),
            [0.03, 0.05],
        );
    }
    s.letters(Mat::Gold, "1156", f.p(0.0, spring + 1.17, 0.06), f.right, f.out, 0.026);
    for side in [-1.0, 1.0] {
        let at = |a: f32, b: f32| if side < 0.0 { [-b, -a] } else { [a, b] };
        slab(s, GREEN, f, at(0.84, 1.4), [FLOOR, spring], [0.0, 0.03]);
        panel(s, PANE, f, at(0.98, 1.24), [FLOOR + 0.75, spring - 0.15], 0.04);
        slab(s, C(0x2d5a50), f, at(0.84, 0.93), [FLOOR, spring], [0.03, 0.09]);
        // Slim windows on both sides, and a lamp.
        let u = side * 2.72;
        window(s, f, u, FIRST, 0.42, (1, 4));
        flat_arch(s, f, u, FIRST[1], 0.42);
        window(s, f, u, [SECOND[0] - 0.1, SECOND[1]], 0.42, (1, 4));
        slab(
            s,
            M(Mat::SignGlow),
            f,
            [side * 2.3 - 0.05, side * 2.3 + 0.05],
            [35.7, 35.9],
            [0.0, 0.12],
        );
    }
    poly(s, C(0x24493f), f, &circle(0.0, spring, 0.8, 0.0, pi, 18), 0.045);
    // The great window over the door.
    window(s, f, 0.0, [38.6, 40.75], 1.62, (4, 4));
    for side in [-1.0, 1.0] {
        window(s, f, side * 1.14, [38.6, 40.75], 0.5, (1, 4));
    }
    flat_arch(s, f, 0.0, 40.75, 2.8);
    slab(s, STONE, f, [-3.22, 3.22], [38.4, 38.58], [0.0, 0.1]);
}

/// The sides and the back, which no photo shows, take after the front.
fn sides(s: &mut Scene) {
    let faces = [
        (
            Face::new(Vec3::new(0.0, 0.0, NORTH_FRONT[1]), Vec3::NEG_Z),
            vec![-979.6, -976.4, -973.2],
        ),
        (
            Face::new(Vec3::new(0.0, 0.0, SOUTH_FRONT[3]), Vec3::Z),
            vec![-979.6, -976.4, -973.2],
        ),
        (
            Face::new(Vec3::new(0.0, 0.0, NORTH_BACK[1]), Vec3::NEG_Z),
            vec![-966.8, -963.1, -959.4],
        ),
        (
            Face::new(Vec3::new(0.0, 0.0, SOUTH_BACK[3]), Vec3::Z),
            vec![-966.8, -963.1, -959.4],
        ),
        (
            Face::new(Vec3::new(NORTH_BACK[2], 0.0, 0.0), Vec3::X),
            vec![1344.0, 1346.6, 1349.2],
        ),
        (
            Face::new(Vec3::new(SOUTH_BACK[2], 0.0, 0.0), Vec3::X),
            vec![1362.3, 1364.9, 1367.5],
        ),
    ];
    for (f, places) in faces {
        for place in places {
            let u = (f.right.x + f.right.z) * place;
            for [low, high] in [FIRST, SECOND] {
                window(s, f, u, [low, high], 1.08, (3, 4));
                flat_arch(s, f, u, high, 1.08);
                slab(s, STONE, f, [u - 0.66, u + 0.66], [low - 0.15, low], [0.0, 0.1]);
            }
        }
    }
}

/// The pale frieze and the gutter over it, all round.
fn cornice(s: &mut Scene) {
    let x = [FRONT, -969.4, -956.8];
    let runs = [
        (Vec3::NEG_X, FRONT, NORTH_FRONT[1], SOUTH_FRONT[3]),
        (Vec3::NEG_Z, NORTH_FRONT[1], x[0], x[1]),
        (Vec3::Z, SOUTH_FRONT[3], x[0], x[1]),
        (Vec3::NEG_Z, NORTH_BACK[1], x[1], x[2]),
        (Vec3::Z, SOUTH_BACK[3], x[1], x[2]),
        (Vec3::X, x[2], NORTH_BACK[1], NORTH_BACK[3]),
        (Vec3::X, x[2], SOUTH_BACK[1], SOUTH_BACK[3]),
    ];
    for (out, at, a, b) in runs {
        let origin = if out.x != 0.0 {
            Vec3::new(at, 0.0, (a + b) / 2.0)
        } else {
            Vec3::new((a + b) / 2.0, 0.0, at)
        };
        let (f, h) = (Face::new(origin, out), (b - a) / 2.0);
        slab(s, CREAM, f, [-h - 0.05, h + 0.05], [FRIEZE, EAVES - 0.12], [0.0, 0.09]);
        slab(
            s,
            CREAM,
            f,
            [-h - 0.18, h + 0.18],
            [EAVES - 0.3, EAVES - 0.12],
            [0.0, 0.26],
        );
        slab(
            s,
            PIPE,
            f,
            [-h - 0.28, h + 0.28],
            [EAVES - 0.12, EAVES + 0.04],
            [0.0, 0.38],
        );
    }
}

fn roofs(s: &mut Scene) {
    let e = EAVES + 0.04;
    s.hip(
        TIN,
        [FRONT - 0.3, NORTH_FRONT[1] - 0.3, -962.5, NORTH_FRONT[3] + 0.5],
        e,
        RIDGE - 0.02,
    );
    s.hip(
        TIN,
        [FRONT - 0.3, SOUTH_FRONT[1] - 0.5, -962.5, SOUTH_FRONT[3] + 0.3],
        e,
        RIDGE - 0.02,
    );
    // The pavilions behind have their ridges across.
    for [x0, z0, x1, z1] in [NORTH_BACK, SOUTH_BACK] {
        let xm = (x0 + x1) / 2.0;
        for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
            tri(
                s,
                BRICK,
                [
                    Vec3::new(x0, e - 0.05, z),
                    Vec3::new(x1, e - 0.05, z),
                    Vec3::new(xm, RIDGE - 0.06, z),
                ],
                out,
            );
        }
        for x in [x0 - 0.3, x1 + 0.3] {
            roof(
                s,
                TIN,
                &[
                    [x, e, z0 - 0.3],
                    [x, e, z1 + 0.3],
                    [xm, RIDGE, z1 + 0.3],
                    [xm, RIDGE, z0 - 0.3],
                ],
            );
        }
    }
    let (ridge, z0, z1) = (-973.3, 1348.0, 1362.4);
    roof(
        s,
        TIN,
        &[
            [RECESS[2] + 0.4, e, z0],
            [RECESS[2] + 0.4, e, z1],
            [ridge, RIDGE + 0.02, z1],
            [ridge, RIDGE + 0.02, z0],
        ],
    );
    roof(
        s,
        TIN,
        &[
            [-966.0, e, z0],
            [-966.0, e, z1],
            [ridge, RIDGE + 0.02, z1],
            [ridge, RIDGE + 0.02, z0],
        ],
    );
    // The seams of the metal, on the slopes that face the street.
    for (z0, z1) in [
        (NORTH_FRONT[1] - 0.3, NORTH_FRONT[3] + 0.5),
        (SOUTH_FRONT[1] - 0.5, SOUTH_FRONT[3] + 0.3),
    ] {
        let (half, mid) = ((z1 - z0) / 2.0, (z0 + z1) / 2.0);
        for i in 1..20 {
            let z = z0 + (z1 - z0) * i as f32 / 20.0;
            let share = 1.0 - (z - mid).abs() / half;
            let (a, b) = (
                Vec3::new(FRONT - 0.3, e, z),
                Vec3::new(FRONT - 0.3 + half * share, e + (RIDGE - e) * share, z),
            );
            let along = (b - a).normalize();
            s.mat(Mat::Slate).tilted_block(
                (a + b) / 2.0,
                along,
                Vec3::Z.cross(along).abs(),
                Vec3::new(a.distance(b), 0.05, 0.03),
            );
        }
    }
}
