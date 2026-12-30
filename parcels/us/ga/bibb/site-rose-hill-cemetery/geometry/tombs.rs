//! What stands by itself in the grounds: the Dunlap tomb by the gate, the fenced plot of the musicians on the slope to the river, the
//! pavilion and the fences of Oak Ridge, the memorial garden and the plaza by the street, and the shed.

use super::*;

/// The tomb of the Dunlap family, from the left corner of its front, which looks to the drive.
pub static DUNLAP: LazyLock<Site> = LazyLock::new(|| Site::new(-947.9, -512.4, -106.5));
const DUNLAP_SIZE: [f32; 2] = [4.6, 6.4];
const DUNLAP_FOOT: f32 = 19.4;
/// The pavilion by the Madison Street gate, from its south-west corner.
pub static PAVILION: LazyLock<Site> = LazyLock::new(|| Site::new(-1322.3, -508.9, -1.8));
const PAVILION_SIZE: [f32; 2] = [7.1, 4.8];
/// The shed at the east end of Cabiness Ridge: `u` along its gable to the south.
static SHED: LazyLock<Site> = LazyLock::new(|| Site::new(-812.2, -485.7, -5.0));
const SHED_SIZE: [f32; 2] = [5.6, 15.1];

const GRANITE: Ink = C(0xa9a79d);
const PALE: Ink = C(0xb9b7ac);
const JOINT: Ink = C(0x85837b);
const BRONZE: Ink = C(0x3a3a33);
const IRON: Ink = C(0x1f2122);
const MARBLE: Ink = C(0xdedbd0);
const BRICK: Ink = C(0x7c4335);

/// The plot of the musicians, with its iron fence: the corners of the lawn.
pub const PLOT: [[f32; 2]; 6] = [
    [-860.3, -675.8],
    [-857.4, -682.7],
    [-845.0, -678.0],
    [-845.4, -673.6],
    [-847.0, -670.2],
    [-855.5, -673.4],
];
/// The walk above it, and its steps of brick.
const WALK: [[f32; 2]; 5] = [
    [-857.6, -683.2],
    [-856.4, -685.4],
    [-844.6, -680.9],
    [-844.3, -679.0],
    [-845.0, -678.4],
];
/// Two slabs of white marble with their slanting headstones to the north, and a dark one: middle of the slab, and whether it is dark.
pub const GRAVES: [([f32; 2], bool); 3] = [
    ([-858.2, -678.85], false),
    ([-856.5, -677.95], false),
    ([-851.6, -675.9], true),
];
/// The way from the head of a grave to its foot.
const FEET: Vec2 = Vec2::new(-0.42, 0.907);

/// The white plaza by the street, with two pyramids of steps on it.
const PLAZA: [[f32; 2]; 9] = [
    [-961.4, -447.8],
    [-960.2, -449.1],
    [-955.4, -444.7],
    [-947.4, -444.9],
    [-941.4, -440.8],
    [-945.3, -435.0],
    [-949.6, -437.2],
    [-955.0, -441.6],
    [-956.0, -442.6],
];
const PYRAMIDS: [([f32; 2], f32); 2] = [([-951.6, -440.4], 38.0), ([-946.6, -437.6], 38.0)];
const STAR: Vec2 = Vec2::new(-962.4, -474.6);
const RING: Vec2 = Vec2::new(-968.4, -469.8);
/// Benches of stone or concrete: place and the way of their seat's long side.
const BENCHES: [([f32; 2], f32); 3] = [
    ([-953.5, -476.5], 2.0),
    ([-938.0, -440.4], 40.0),
    ([-932.2, -471.6], 0.0),
];

pub fn build(m: &mut Model) {
    let site = &*DUNLAP;
    let [w, _] = DUNLAP_SIZE;
    m.floor(
        site.plan([0.0, 0.15, w, 1.45]),
        DUNLAP_FOOT + 0.52,
        0.9,
        Mat::Trim,
        Mat::Trim,
    );
    m.floor(
        site.plan([0.15, -0.3, w - 0.15, 0.2]),
        DUNLAP_FOOT + 0.34,
        0.9,
        Mat::Trim,
        Mat::Trim,
    );
    m.floor(
        site.plan([0.0, -0.65, w, -0.25]),
        DUNLAP_FOOT + 0.17,
        0.9,
        Mat::Trim,
        Mat::Trim,
    );
    m.sign(
        "Dunlap",
        Mat::Slate,
        site.at(w / 2.0, 0.27),
        DUNLAP_FOOT + 3.72,
        site.facing(0.0).out.xz(),
        0.017,
    );
    let site = &*PAVILION;
    let [w, d2] = PAVILION_SIZE;
    m.floor(
        site.plan([0.35, 0.35, w - 0.35, d2 - 0.35]),
        pavilion_floor(),
        0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.light(site.at(w / 2.0, d2 / 2.0), pavilion_floor() + 2.6, 500.0, 6.0);
}

fn pavilion_floor() -> f32 {
    19.95
}
fn pavilion_posts() -> Vec<[f32; 2]> {
    let [w, d] = PAVILION_SIZE;
    vec![[0.7, 0.7], [w - 0.7, 0.7], [0.7, d - 0.7], [w - 0.7, d - 0.7]]
}

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    let [w, d] = DUNLAP_SIZE;
    vec![
        (DUNLAP.plan([0.0, 1.4, w, d]), DUNLAP_FOOT - 0.6, 24.3),
        (SHED.plan([0.3, 0.3, SHED_SIZE[0] - 0.3, SHED_SIZE[1] - 0.3]), 4.8, 9.3),
    ]
}

fn columns() -> [f32; 4] {
    [0.3, 1.25, DUNLAP_SIZE[0] - 1.25, DUNLAP_SIZE[0] - 0.3]
}

/// The fence round the plot, but for the way in from the foot of the steps.
fn plot_fence() -> Vec<[Vec2; 2]> {
    let p = PLOT.map(Vec2::from);
    let mut all: Vec<[Vec2; 2]> = (0..6).map(|i| [p[i], p[(i + 1) % 6]]).collect();
    // The gate stands open at the east end of the long side.
    all[1][1] = p[1].lerp(p[2], 0.86);
    all
}

/// The fence of iron spears along the east side of Madison Street.
const SPEARS: [&[[f32; 2]]; 2] = [
    &[[-1319.35, -503.8], [-1319.2, -490.2]],
    &[[-1318.2, -485.6], [-1317.3, -470.0], [-1316.6, -449.0]],
];
/// Boulders in a row beside the west walk of Madison Street, and how large they are.
const BOULDERS: [[f32; 3]; 13] = [
    [-1330.2, -524.8, 0.42],
    [-1330.4, -518.6, 0.22],
    [-1330.3, -516.6, 0.22],
    [-1330.3, -514.6, 0.22],
    [-1330.3, -512.6, 0.24],
    [-1330.5, -510.7, 0.24],
    [-1330.5, -509.4, 0.3],
    [-1330.8, -507.3, 0.24],
    [-1330.8, -505.2, 0.22],
    [-1330.8, -502.9, 0.26],
    [-1330.9, -501.4, 0.24],
    [-1329.3, -530.0, 0.26],
    [-1328.3, -529.0, 0.24],
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &wound(WALK.to_vec()), 4);
    s.lay(tile, Mat::Trim, &wound(PLAZA.to_vec()), 4);
    // The paved star and the ring in the memorial garden, with the path between them.
    s.lay(tile, Mat::Mulch, &outdoors::round(STAR, 3.0, 20), 3);
    s.lay(tile, Mat::Mulch, &outdoors::round(RING, 3.1, 24), 3);
    let star: Vec<[f32; 2]> = (0..10)
        .map(|i| (STAR + Vec2::from_angle(i as f32 * TAU / 10.0 + 0.3) * if i % 2 == 0 { 2.5 } else { 1.75 }).into())
        .collect();
    s.lay(tile, Mat::Cobble, &wound(star), 5);
    s.lay(tile, Mat::Cobble, &outdoors::round(RING, 2.0, 24), 5);
    s.lay_path(tile, Mat::Cobble, &[STAR, RING], 1.3, 6);
    s.lay_path(tile, Mat::Cobble, &[STAR, vec2(-958.4, -478.3)], 1.6, 6);
    s.lay(tile, Mat::Mulch, &outdoors::round(RING, 1.1, 16), 7);
    // The walks on both sides of Madison Street.
    s.lay_path(
        tile,
        Mat::Concrete,
        &[
            vec2(-1329.3, -524.5),
            vec2(-1329.5, -505.0),
            vec2(-1330.0, -480.0),
            vec2(-1330.1, -447.0),
        ],
        1.45,
        4,
    );
    s.lay_path(
        tile,
        Mat::Concrete,
        &[vec2(-1320.3, -523.0), vec2(-1320.2, -487.5)],
        1.05,
        4,
    );
    s.lay_path(
        tile,
        Mat::Concrete,
        &[vec2(-1319.3, -485.8), vec2(-1318.4, -469.0), vec2(-1317.7, -449.0)],
        1.2,
        4,
    );
}

pub fn draw(s: &mut Scene) {
    dunlap(s);
    musicians(s);
    pavilion(s);
    shed(s);
    for line in SPEARS {
        for w in line.windows(2) {
            spears(s, w[0].into(), w[1].into(), 1.3);
        }
    }
    for w in [
        [[-1319.6, -525.6], [-1319.4, -519.6]],
        [[-1319.4, -519.6], [-1319.2, -514.0]],
    ] {
        hoops(s, w[0].into(), w[1].into());
    }
    for [x, z, r] in BOULDERS {
        outdoors::boulder(s, vec2(x, z), map::ground(vec2(x, z)), r);
    }
    for (p, turn) in PYRAMIDS {
        let site = Site::new(p[0], p[1], turn);
        let y = map::ground(p.into());
        for i in 0..7 {
            let half = 1.3 - 0.17 * i as f32;
            site.cuboid(
                s,
                if i % 2 == 0 { MARBLE } else { C(0xcbc8bd) },
                [-half, half],
                [y - 0.1 + 0.2 * i as f32, y + 0.12 + 0.2 * i as f32],
                [-half, half],
            );
        }
    }
    for (p, turn) in BENCHES {
        let site = Site::new(p[0], p[1], turn);
        let y = map::ground(p.into());
        site.cuboid(s, GRANITE, [-0.95, 0.95], [y + 0.38, y + 0.5], [-0.24, 0.24]);
        for u in [-0.65, 0.65] {
            site.cuboid(s, GRANITE, [u - 0.09, u + 0.09], [y - 0.15, y + 0.39], [-0.19, 0.19]);
        }
    }
    for i in 0..14 {
        let p = RING + Vec2::from_angle(i as f32 / 14.0 * TAU) * 2.55;
        if p.distance(STAR) > 4.6 {
            graves::bush(s, p, [0.3, 0.26], Mat::FreshLeaf);
        }
    }
}

/// Granite blocks with a rough face, a porch of four columns under a gable, and doors of bronze.
fn dunlap(s: &mut Scene) {
    let site = &*DUNLAP;
    let [w, d] = DUNLAP_SIZE;
    let (foot, eaves, top) = (DUNLAP_FOOT, 23.45, 24.7);
    let floor = foot + 0.52;
    site.cuboid(s, GRANITE, [0.0, w], [foot - 0.6, eaves], [1.4, d]);
    site.cuboid(s, PALE, [-0.05, w + 0.05], [foot - 0.6, foot + 0.55], [1.38, d + 0.05]);
    // Courses of blocks on the two sides and the back.
    for (f, [a, b]) in [
        (site.left(0.0), [-d, -1.4]),
        (site.right(w), [1.4, d]),
        (site.behind(d), [-w, 0.0]),
    ] {
        for k in 0..5 {
            let y = foot + 0.55 + 0.58 * k as f32;
            let count = if k % 2 == 0 { 4 } else { 3 };
            for i in 0..count {
                let [u0, u1] = [i, i + 1].map(|i| a + (b - a) * i as f32 / count as f32);
                slab(
                    s,
                    if (i + k) % 2 == 0 { GRANITE } else { PALE },
                    f,
                    [u0 + 0.015, u1 - 0.015],
                    [y + 0.015, y + 0.565],
                    [-0.02, 0.05],
                );
            }
        }
    }
    // The porch: columns, the beam with its triglyphs, the gable with a wreath.
    for u in columns() {
        let p = site.at(u, 0.45);
        site.cuboid(s, PALE, [u - 0.25, u + 0.25], [floor - 0.01, floor + 0.09], [0.2, 0.7]);
        lathe(
            s,
            PALE,
            [p.x, p.y],
            &[
                (floor + 0.08, 0.23),
                (floor + 0.16, 0.23),
                (floor + 0.2, 0.18),
                (23.0, 0.155),
                (23.08, 0.2),
                (23.14, 0.23),
            ],
            16,
            0.0,
        );
        site.cuboid(s, PALE, [u - 0.24, u + 0.24], [23.13, 23.22], [0.21, 0.69]);
        for k in 0..3 {
            let u = u - 0.09 + 0.09 * k as f32;
            slab(
                s,
                JOINT,
                site.facing(0.28),
                [u - 0.02, u + 0.02],
                [23.3, 23.56],
                [-0.01, 0.02],
            );
        }
    }
    site.cuboid(s, PALE, [0.02, w - 0.02], [23.2, 23.66], [0.28, 1.45]);
    slab(
        s,
        GRANITE,
        site.facing(0.28),
        [w / 2.0 - 0.72, w / 2.0 + 0.72],
        [23.27, 23.6],
        [-0.01, 0.01],
    );
    let (a, b, m) = (-0.22, w + 0.22, w / 2.0);
    prism(
        s,
        PALE,
        site.facing(0.3),
        &[[0.02, 23.65], [w - 0.02, 23.65], [m, top - 0.18]],
        [0.3 - d, 0.0],
    );
    for (u, sign) in [(a, 1.0), (b, -1.0)] {
        prism(
            s,
            C(0x918f86),
            site.facing(-0.02),
            &[[u, 23.62], [u + sign * 0.001, 23.84], [m, top + 0.04], [m, top - 0.2]],
            [-0.04 - d, 0.0],
        );
    }
    let wreath = site.facing(0.3);
    for i in 0..14 {
        let t = i as f32 / 14.0 * TAU;
        disc(
            s,
            GRANITE,
            wreath,
            [m + 0.2 * t.cos(), 23.98 + 0.2 * t.sin()],
            0.055,
            0.03,
        );
    }
    // The doors.
    let f = site.facing(1.4);
    for [u0, u1] in [[m - 0.72, m - 0.5], [m + 0.5, m + 0.72]] {
        slab(s, PALE, f, [u0, u1], [floor, floor + 2.6], [-0.02, 0.06]);
    }
    slab(
        s,
        PALE,
        f,
        [m - 0.72, m + 0.72],
        [floor + 2.35, floor + 2.62],
        [-0.02, 0.07],
    );
    for side in [-1.0, 1.0] {
        let [u0, u1] = if side < 0.0 {
            [m - 0.5, m - 0.01]
        } else {
            [m + 0.01, m + 0.5]
        };
        slab(s, BRONZE, f, [u0, u1], [floor, floor + 2.35], [-0.02, 0.03]);
        slab(
            s,
            C(0x1b1c1a),
            f,
            [u0 + 0.1, u1 - 0.1],
            [floor + 1.0, floor + 2.2],
            [0.0, 0.042],
        );
        slab(
            s,
            C(0x4a4a40),
            f,
            [u0 + 0.1, u1 - 0.1],
            [floor + 0.15, floor + 0.85],
            [0.0, 0.042],
        );
        for k in 0..3 {
            let u = u0 + 0.16 + 0.085 * k as f32;
            slab(
                s,
                BRONZE,
                f,
                [u - 0.01, u + 0.01],
                [floor + 1.0, floor + 2.2],
                [0.03, 0.055],
            );
        }
    }
    // A narrow window with bars on each side.
    for (f, v) in [(site.right(w), 3.6), (site.left(0.0), -3.6)] {
        slab(
            s,
            C(0x24302c),
            f,
            [v - 0.25, v + 0.25],
            [floor + 1.05, floor + 2.35],
            [-0.02, 0.06],
        );
        for k in 0..4 {
            let u = v - 0.18 + 0.12 * k as f32;
            slab(
                s,
                IRON,
                f,
                [u - 0.012, u + 0.012],
                [floor + 1.05, floor + 2.35],
                [0.05, 0.085],
            );
        }
    }
}

/// Low walls of brick round the beds outside the fence, and beside the walk: from, to and thickness.
const BEDS: &[([f32; 2], [f32; 2], f32)] = &[
    ([-859.6, -674.2], [-856.0, -672.8], 0.3),
    ([-856.0, -672.8], [-849.2, -669.9], 0.3),
    ([-849.2, -669.9], [-845.2, -668.3], 0.3),
    ([-845.2, -668.3], [-843.6, -671.0], 0.3),
    ([-843.6, -671.0], [-842.6, -674.4], 0.3),
    ([-842.6, -674.4], [-844.0, -675.2], 0.3),
    ([-857.9, -683.3], [-856.4, -686.8], 0.24),
    ([-856.4, -686.8], [-853.0, -684.4], 0.24),
    ([-856.6, -685.7], [-849.0, -682.8], 0.24),
];

/// The hedge along the fence below, what grows behind the headstones, and the long grass beside the slabs: place, half the size and leaf.
fn bushes() -> Vec<(Vec2, [f32; 2], Mat)> {
    let mut all = Vec::new();
    let p = PLOT.map(Vec2::from);
    let inward = (p[1] - p[0]).normalize() * 0.75;
    for w in [[p[4], p[5]], [p[5], p[0]]] {
        all.extend(
            outdoors::pieces(&[w[0] + inward, w[1] + inward], 1.3)
                .into_iter()
                .map(|(a, b)| ((a + b) / 2.0, [0.75, 0.5], Mat::DarkLeaf)),
        );
    }
    for (p, _) in GRAVES {
        let p = Vec2::from(p);
        for side in [-1.0, 1.0] {
            all.push((p - FEET * 1.97 + FEET.perp() * side * 0.45, [0.55, 0.5], Mat::DarkLeaf));
            all.extend((0..7).map(|k| {
                (
                    p + FEET * (-1.0 + 0.36 * k as f32) + FEET.perp() * side * 0.72,
                    [0.22, 0.15],
                    Mat::FreshLeaf,
                )
            }));
        }
    }
    all
}

/// The plot on the slope: two white slabs and a dark one, with slanting headstones before a hedge, in grass that is kept long.
fn musicians(s: &mut Scene) {
    let up = |p: Vec2| map::ground(p);
    for (p, dark) in GRAVES {
        let p = Vec2::from(p);
        let y = up(p);
        let along = vec3(FEET.x, 0.0, FEET.y);
        let ink = if dark { C(0x3c4043) } else { MARBLE };
        block(s, PALE, vec3(p.x, y + 0.02, p.y), along, vec3(2.5, 0.3, 1.06));
        block(s, ink, vec3(p.x, y + 0.24, p.y), along, vec3(2.36, 0.16, 0.92));
        // The headstone leans back: a wedge across the slab's head.
        let head = p - FEET * 1.42;
        let f = Face::new(vec3(head.x, 0.0, head.y), Vec3::new(-FEET.y, 0.0, FEET.x));
        let d = |t: f32| {
            if f.right.dot(vec3(FEET.x, 0.0, FEET.y)) > 0.0 {
                t
            } else {
                -t
            }
        };
        prism(
            s,
            if dark { C(0x4b4f52) } else { C(0xc6c4bb) },
            f,
            &[
                [d(-0.24), y - 0.1],
                [d(0.24), y - 0.1],
                [d(0.24), y + 0.3],
                [d(-0.02), y + 0.72],
                [d(-0.24), y + 0.72],
            ],
            [-0.48, 0.48],
        );
        if !dark {
            angel(s, p + FEET * 1.5);
        }
    }
    for (at, half, leaf) in bushes() {
        graves::bush(s, at, half, leaf);
    }
    for [a, b] in plot_fence() {
        bars(s, a, b, 1.5);
    }
    for &(a, b, thick) in BEDS {
        graves::level_wall(s, [BRICK, BRICK], a.into(), b.into(), thick, 0.12);
    }
    // Steps of brick, which lie in the slope.
    let (a, b) = (vec2(-846.4, -681.6), vec2(-848.9, -682.6));
    let n = (b - a).perp().normalize();
    for i in 0..6 {
        let q = a.lerp(b, i as f32 / 5.0);
        let y = up(q);
        block(
            s,
            BRICK,
            vec3(q.x, y + 0.02, q.y),
            vec3(n.x, 0.0, n.y),
            vec3(1.2, 0.12, 0.3),
        );
    }
}

/// A small white figure that kneels.
fn angel(s: &mut Scene, p: Vec2) {
    let y = map::ground(p);
    let at = [p.x, p.y];
    block(
        s,
        MARBLE,
        vec3(p.x, y + 0.05, p.y),
        vec3(FEET.x, 0.0, FEET.y),
        vec3(0.3, 0.2, 0.3),
    );
    lathe(
        s,
        MARBLE,
        at,
        &[
            (y + 0.14, 0.12),
            (y + 0.24, 0.11),
            (y + 0.34, 0.06),
            (y + 0.37, 0.035),
            (y + 0.39, 0.05),
            (y + 0.44, 0.055),
            (y + 0.48, 0.0),
        ],
        10,
        0.0,
    );
    let back = p - FEET * 0.09;
    for side in [-1.0, 1.0] {
        let q = back + FEET.perp() * side * 0.05;
        beam(
            s,
            MARBLE,
            vec3(q.x, y + 0.18, q.y),
            vec3(q.x - FEET.x * 0.06, y + 0.42, q.y - FEET.y * 0.06),
            [0.03, 0.1],
        );
    }
}

/// Plain bars between two rails.
fn bars(s: &mut Scene, a: Vec2, b: Vec2, high: f32) {
    for (a, b) in outdoors::pieces(&[a, b], 2.3) {
        let [p, q] = [a, b].map(|p| outdoors::up(p, 0.0));
        for y in [0.12, high - 0.12] {
            beam(s, IRON, p + Vec3::Y * y, q + Vec3::Y * y, [0.03, 0.035]);
        }
        let count = (a.distance(b) / 0.13).round().max(1.0) as usize;
        let flat = (q - p).with_y(0.0).normalize();
        for i in 0..count {
            let r = p.lerp(q, i as f32 / count as f32);
            let wide = if i == 0 { 0.06 } else { 0.018 };
            block(
                s,
                IRON,
                r + Vec3::Y * (high / 2.0 - 0.05),
                flat,
                vec3(wide, high + 0.1, wide),
            );
        }
    }
}

/// Bars that end in spears, with shorter ones between them below the middle rail.
fn spears(s: &mut Scene, a: Vec2, b: Vec2, high: f32) {
    for (a, b) in outdoors::pieces(&[a, b], 2.4) {
        let [p, q] = [a, b].map(|p| outdoors::up(p, 0.0));
        for y in [0.15, 0.5, high - 0.2] {
            beam(s, IRON, p + Vec3::Y * y, q + Vec3::Y * y, [0.03, 0.04]);
        }
        let count = (a.distance(b) / 0.1).round().max(1.0) as usize;
        let flat = (q - p).with_y(0.0).normalize();
        for i in 0..count {
            let r = p.lerp(q, i as f32 / count as f32);
            let top = if i == 0 {
                high + 0.12
            } else if i % 2 == 0 {
                high
            } else {
                0.68
            };
            let wide = if i == 0 { 0.055 } else { 0.018 };
            block(
                s,
                IRON,
                r + Vec3::Y * (top / 2.0 - 0.05),
                flat,
                vec3(wide, top + 0.1, wide),
            );
            block(
                s,
                IRON,
                r + Vec3::Y * (top + 0.04),
                flat,
                vec3(wide + 0.032, 0.05, 0.02),
            );
            block(s, IRON, r + Vec3::Y * (top + 0.09), flat, vec3(0.02, 0.06, 0.018));
        }
        block(s, GRANITE, p, flat, vec3(0.3, 0.36, 0.26));
    }
}

/// The iron on the low white wall by the gate: bars joined by round hoops.
fn hoops(s: &mut Scene, a: Vec2, b: Vec2) {
    let y = map::ground(a).max(map::ground(b)) + 0.75;
    let [p, q] = [a, b].map(|p| vec3(p.x, y, p.y));
    for h in [0.12, 0.62] {
        beam(s, IRON, p + Vec3::Y * h, q + Vec3::Y * h, [0.035, 0.035]);
    }
    let count = (a.distance(b) / 0.3).round() as usize;
    let flat = (q - p).normalize();
    let step = p.distance(q) / count as f32;
    for i in 0..=count {
        let r = p + flat * step * i as f32;
        block(s, IRON, r + Vec3::Y * 0.36, flat, vec3(0.03, 0.75, 0.03));
        if i < count {
            for k in 0..6 {
                let on = |k: usize| {
                    let t = PI * k as f32 / 6.0;
                    r + flat * (step / 2.0 - step / 2.0 * t.cos()) + Vec3::Y * (0.72 + step / 2.0 * t.sin())
                };
                beam(s, IRON, on(k), on(k + 1), [0.028, 0.028]);
            }
        }
    }
}

fn pavilion(s: &mut Scene) {
    let site = &*PAVILION;
    let [w, d] = PAVILION_SIZE;
    let y = pavilion_floor();
    for [u, v] in pavilion_posts() {
        site.cuboid(
            s,
            C(0xd5d2c7),
            [u - 0.17, u + 0.17],
            [y - 0.6, 22.5],
            [v - 0.17, v + 0.17],
        );
        site.cuboid(
            s,
            C(0xd5d2c7),
            [u - 0.22, u + 0.22],
            [y - 0.6, y + 0.18],
            [v - 0.22, v + 0.22],
        );
    }
    for (a, b) in [
        ([0.6, 0.7], [w - 0.6, 0.7]),
        ([0.6, d - 0.7], [w - 0.6, d - 0.7]),
        ([0.7, 0.6], [0.7, d - 0.6]),
        ([w - 0.7, 0.6], [w - 0.7, d - 0.6]),
    ] {
        beam(
            s,
            C(0xd5d2c7),
            site.p3(a[0], 22.44, a[1]),
            site.p3(b[0], 22.44, b[1]),
            [0.2, 0.22],
        );
    }
    site.level(
        s,
        C(0xcfccc0),
        &[[0.05, 0.05], [w - 0.05, 0.05], [w - 0.05, d - 0.05], [0.05, d - 0.05]],
        22.56,
        false,
    );
    let half = d / 2.0;
    site.hip(
        s,
        M(Mat::Slate),
        [0.0, 0.0, w, d],
        [half, half - 0.02, w - half, half + 0.02],
        [22.6, 23.8],
    );
}

/// Boards under a low roof of brown metal, with a wide door in the south gable.
fn shed(s: &mut Scene) {
    let site = &*SHED;
    let [w, d] = SHED_SIZE;
    let low = 4.6;
    site.cuboid(s, C(0x8d877a), [0.3, w - 0.3], [low, 8.9], [0.3, d - 0.3]);
    site.gable(
        s,
        [C(0x4f3d33), C(0x6b5c50), C(0x8d877a)],
        [0.0, 0.0, w, d],
        true,
        [8.75, 9.85],
        0.3,
    );
    let f = site.facing(0.3);
    let y = map::ground(site.at(w / 2.0, -0.5));
    slab(
        s,
        C(0x5d574c),
        f,
        [w / 2.0 - 1.3, w / 2.0 + 1.3],
        [y - 0.1, y + 2.35],
        [-0.02, 0.05],
    );
    for k in 0..5 {
        slab(
            s,
            C(0x6f685b),
            f,
            [w / 2.0 - 1.22, w / 2.0 + 1.22],
            [y + 0.05 + 0.46 * k as f32, y + 0.46 + 0.46 * k as f32],
            [0.0, 0.065],
        );
    }
    for (f, a) in [
        (site.left(0.3), [-d + 0.3, -0.3]),
        (site.right(w - 0.3), [0.3, d - 0.3]),
    ] {
        let count = 24;
        for i in 0..count {
            let u = a[0] + (a[1] - a[0]) * (i as f32 + 0.5) / count as f32;
            slab(s, C(0x7c766a), f, [u - 0.02, u + 0.02], [low, 8.7], [-0.01, 0.02]);
        }
    }
}
