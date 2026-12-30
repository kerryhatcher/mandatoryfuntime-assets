//! The party walls, the roofs that are left, and what lies where the others were.

use super::*;

const TAR: Ink = C(0x4b4a4a);
const PALE: Ink = C(0x8f8c86);
const WORN: Ink = C(0x75736f);

/// The roofs that are left: the plan `[x0, z0, x1, z1]`, and the heights at its west and east ends.
pub const ROOFS: [([f32; 4], [f32; 2]); 9] = [
    ([503.2, 356.7, 520.6, 371.0], [-1.95, -1.25]),
    ([496.2, 364.9, 503.2, 371.0], [-1.95, -1.95]),
    ([496.2, 345.6, 502.9, 353.4], [-1.85, -1.85]),
    ([496.2, 371.4, 507.0, 386.0], [2.9, 2.65]),
    ([507.0, 381.3, 520.0, 386.0], [2.65, 2.45]),
    ([501.6, 386.4, 533.5, 403.2], [3.3, 4.0]),
    ([471.9, 385.4, 484.4, 401.4], [-0.5, -0.45]),
    ([484.4, 385.4, 498.6, 401.4], [-0.4, -0.2]),
    ([498.6, 386.4, 501.6, 401.4], [1.7, 1.75]),
];
/// The south-west building, whose roof has a ridge from east to west.
const GABLED: [f32; 4] = [471.9, 401.4, 501.6, 417.2];
const RIDGE: [f32; 2] = [409.2, 2.0];
const EAVES: f32 = 0.5;

pub fn build(m: &mut Model) {
    let brick = Mat::RedBrick;
    let [_, ab, bc, cd, south] = LINES;
    let inner = EAST - THICK;
    // From east to west, between the four shells.
    for (plan, top) in [
        ([496.2, ab - 0.2, 520.4, ab + 0.2], 3.05),
        ([520.4, ab - 0.2, EAST, ab + 0.2], 2.45),
        ([498.6, bc - 0.2, EAST, bc + 0.2], 4.4),
        ([496.2, bc - 0.2, 498.6, bc + 0.2], 3.05),
        ([501.6, cd - 0.2, EAST, cd + 0.2], 4.35),
        ([501.6, south - 0.2, EAST, south + 0.2], 4.2),
        // From north to south.
        ([520.6, 357.2, 521.0, ab - 0.2], -1.1),
        ([503.2, 357.2, 503.6, ab - 0.2], -1.85),
        ([496.2, ab + 0.2, 496.6, bc - 0.2], 3.05),
        ([501.6, bc + 0.2, 502.0, cd - 0.2], 3.55),
        ([501.6, cd + 0.2, 502.0, south - 0.2], -0.3),
        ([471.9, 385.4, 472.3, 401.4], -0.25),
        ([484.2, 385.8, 484.6, 401.4], 0.0),
        ([472.3, 385.4, 498.6, 385.8], -0.1),
        ([498.2, 386.4, 498.6, 401.4], 0.0),
        // The south-west building.
        ([471.9, 401.4, 501.6, 401.8], 0.45),
        ([471.9, 416.8, 501.6, 417.2], 0.4),
        ([471.9, 401.8, 472.3, 416.8], 0.4),
        ([501.2, 401.8, 501.6, 416.8], 0.4),
        // The two low pieces in the yard behind 503.
        ([496.2, 364.9, 503.2, 365.3], -1.85),
        ([496.2, 353.0, 502.9, 353.4], -1.75),
        ([496.2, 345.6, 496.6, 353.0], -1.75),
        ([496.6, 345.6, 502.9, 346.0], -1.75),
        ([496.2, 353.4, 496.6, 364.9], -3.3),
        ([496.2, 365.3, 496.6, 371.0], -0.9),
    ] {
        firm(m, brick, plan, [FOOT, top]);
    }
    // The floors that lie open.
    for (plan, y) in [
        ([521.0, 357.2, inner, ab - 0.2], -6.6),
        ([496.6, 353.4, 503.2, 364.9], -6.8),
        ([502.0, cd + 0.2, inner, south - 0.2], -5.0),
        ([496.6, ab + 0.2, inner, bc - 0.2], -6.0),
    ] {
        m.floor(rect(plan), y, 1.5, Mat::Concrete, Mat::Concrete);
    }
    // What is left of the upper floor at the front of the second shell.
    m.floor(
        rect([521.0, ab + 0.2, inner, bc - 0.2]),
        -1.4,
        0.3,
        Mat::Pine,
        Mat::Pine,
    );
    for x in [507.0, 514.0, 521.2, 527.4] {
        for z in [376.4, 381.2] {
            firm(
                m,
                Mat::Charcoal,
                [x - 0.1, z - 0.1, x + 0.1, z + 0.1],
                [-6.0, if x < 521.0 { 2.0 } else { -1.7 }],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    for (i, ([x0, z0, x1, z1], [a, b])) in ROOFS.into_iter().enumerate() {
        let ink = [TAR, TAR, TAR, PALE, WORN, WORN, WORN, PALE, WORN][i];
        // Each stops a little short of the walls round it, and lies on a deck of boards.
        let (x0, z0, x1, z1) = (x0 + 0.06, z0 + 0.06, x1 - 0.06, z1 - 0.06);
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let corners = [at(x0, a, z0), at(x1, b, z0), at(x1, b, z1), at(x0, a, z1)];
        sheet3(s, ink, &corners, corners[0] + Vec3::Y * 1000.0);
        let under = corners.map(|p| p - Vec3::Y * 0.18);
        sheet3(s, M(Mat::Pine), &under, under[0] - Vec3::Y * 1000.0);
        for (p, q) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            let out = (corners[p] + corners[q] - corners[0] - corners[2]).with_y(0.0);
            sheet3(
                s,
                ink,
                &[corners[p], corners[q], under[q], under[p]],
                corners[p] + out * 1000.0,
            );
        }
    }
    gabled(s);
    on_the_roofs(s);
    second(s);
    fourth(s);
    rubble(s, [521.6, 358.0, 532.8, 370.4], -6.6, 14, 1);
    rubble(s, [497.4, 354.4, 502.6, 364.2], -6.8, 6, 5);
    west_sides(s);
}

fn gabled(s: &mut Scene) {
    let [x0, z0, x1, z1] = GABLED;
    let [ridge, top] = RIDGE;
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (z, y) in [(z0 + 0.4, EAVES), (z1 - 0.4, EAVES - 0.1)] {
        let sheet = [
            at(x0 + 0.4, y, z),
            at(x1 - 0.4, y, z),
            at(x1 - 0.4, top, ridge),
            at(x0 + 0.4, top, ridge),
        ];
        sheet3(s, TAR, &sheet, sheet[0] + Vec3::Y * 1000.0);
    }
    // The end walls stand above the roof, with a pale edge.
    for (x, f) in [(x0, west(x0)), (x1, east(x1))] {
        let turn = if x == x0 { 1.0 } else { -1.0 };
        let line = [
            [z0 * turn, 0.4],
            [z1 * turn, 0.4],
            [z1 * turn, 0.95],
            [ridge * turn, top + 0.5],
            [z0 * turn, 1.0],
        ];
        prism(s, M(Mat::RedBrick), f, &line, [-THICK, 0.0]);
        poly(
            s,
            M(Mat::RedBrick),
            Face::new(Vec3::new(x + if x == x0 { THICK } else { -THICK }, 0.0, 0.0), -f.out),
            &line.map(|[u, y]| [-u, y]),
            0.0,
        );
        for (a, b) in [(line[2], line[3]), (line[3], line[4])] {
            let mid = f.out * -(THICK / 2.0);
            bar3(
                s,
                M(Mat::Concrete),
                f.p(a[0], a[1] + 0.03, 0.0) + mid,
                f.p(b[0], b[1] + 0.03, 0.0) + mid,
                0.46,
            );
        }
    }
}

/// The height of a roof at a place on it.
fn roof(i: usize, x: f32) -> f32 {
    let ([x0, _, x1, _], [a, b]) = ROOFS[i];
    a + (b - a) * (x - x0) / (x1 - x0)
}

fn on_the_roofs(s: &mut Scene) {
    // Round vents.
    for (i, [x, z]) in [
        (5, [519.3, 389.9]),
        (5, [529.0, 389.4]),
        (5, [529.3, 390.8]),
        (5, [525.2, 398.9]),
        (5, [519.2, 400.7]),
        (6, [479.9, 389.5]),
        (6, [476.0, 391.1]),
        (6, [481.9, 391.4]),
        (6, [482.9, 390.6]),
        (6, [476.0, 398.6]),
        (6, [481.9, 398.8]),
    ] {
        let y = roof(i, x);
        let at = Vec3::new(x, y, z);
        for (r, low, high) in [(0.2, -0.05, 0.5), (0.36, 0.5, 0.85)] {
            for (turn, more) in [(Vec3::X, 0.0), (Vec3::new(1.0, 0.0, 1.0).normalize(), 0.03)] {
                block(
                    s,
                    RUST,
                    at + Vec3::Y * ((low + high) / 2.0 + more),
                    turn,
                    Vec3::new(r * 1.7, high - low, r * 1.7),
                );
            }
        }
    }
    // The skylight, and the hatch beside it.
    let y = roof(5, 522.9);
    let sky = |x0: f32, x1: f32, z0: f32, z1: f32, low: f32, high: f32| {
        (
            Vec3::new((x0 + x1) / 2.0, (low + high) / 2.0, (z0 + z1) / 2.0),
            Vec3::new(x1 - x0, high - low, z1 - z0),
        )
    };
    let (at, size) = sky(521.5, 524.2, 393.5, 397.3, y - 0.1, y + 0.4);
    block(s, M(Mat::Steel), at, Vec3::X, size);
    for i in 0..6 {
        let z = 393.62 + 0.61 * i as f32;
        let (at, size) = sky(521.62, 524.08, z, z + 0.5, y + 0.4, y + 0.45);
        block(s, C(0x8fa09c), at, Vec3::X, size);
    }
    let (at, size) = sky(525.0, 527.0, 394.1, 395.4, y, y + 0.25);
    block(s, C(0x4a4c40), at, Vec3::X, size);
    // The flue at the south-east corner of the third shell.
    let (at, size) = sky(526.6, 527.4, 401.9, 402.9, 3.7, 5.2);
    block(s, M(Mat::RedBrick), at, Vec3::X, size);
    // Low boxes on the gabled roof.
    for [x, z] in [[480.4, 407.2], [489.7, 404.9], [496.8, 405.0]] {
        let y = EAVES + (RIDGE[1] - EAVES) * (z - 401.8) / (RIDGE[0] - 401.8);
        block(
            s,
            M(Mat::PaintGrey),
            Vec3::new(x, y + 0.1, z),
            Vec3::X,
            Vec3::new(1.7, 0.7, 1.3),
        );
    }
}

/// The second shell: bare joists where the roof has gone, and the roof itself in a heap below.
fn second(s: &mut Scene) {
    for i in 0..13 {
        let x = 520.6 + 0.62 * i as f32;
        bar3(
            s,
            M(Mat::Pine),
            Vec3::new(x, 2.2, if i % 4 == 1 { 383.0 } else { 381.2 }),
            Vec3::new(x, 2.2, 386.0),
            0.12,
        );
    }
    for z in [381.2, 376.4] {
        let to = if z > 380.0 { 527.4 } else { 514.0 };
        bar3(
            s,
            M(Mat::Charcoal),
            Vec3::new(507.0, 2.12, z),
            Vec3::new(to, 2.12, z),
            0.22,
        );
    }
    bar3(
        s,
        M(Mat::Charcoal),
        Vec3::new(527.4, -1.4, 381.2),
        Vec3::new(527.4, 2.1, 381.2),
        0.2,
    );
    boards(s, [507.8, 372.4, 520.2, 380.6], [-5.9, -3.6], 60);
    rubble(s, [508.0, 372.6, 520.0, 380.4], -6.0, 26, 3);
    boards(s, [521.8, 372.4, 532.6, 385.0], [-1.35, -0.7], 26);
}

/// The fourth shell has trusses over it, and no roof.
fn fourth(s: &mut Scene) {
    let (a, b) = (LINES[3] + 0.2, LINES[4] - 0.2);
    for x in [505.8, 509.6, 513.2, 516.8, 520.4, 524.2, 527.8] {
        let mat = if x > 527.0 { M(Mat::Trim) } else { RUST };
        let at = |z: f32, y: f32| Vec3::new(x, y, z);
        let high = |z: f32| 3.0 + 0.9 * (1.0 - ((z - (a + b) / 2.0) / ((b - a) / 2.0)).abs());
        bar3(s, mat, at(a, 2.4), at(b, 2.4), 0.14);
        bar3(s, mat, at(a, high(a)), at((a + b) / 2.0, high((a + b) / 2.0)), 0.14);
        bar3(s, mat, at((a + b) / 2.0, high((a + b) / 2.0)), at(b, high(b)), 0.14);
        for i in 0..6 {
            let [p, q] = [i, i + 1].map(|i| a + (b - a) * i as f32 / 6.0);
            let (low, up) = if i % 2 == 0 { (p, q) } else { (q, p) };
            bar3(s, mat, at(low, 2.4), at(up, high(up)), 0.07);
        }
    }
    for z in [406.2, 409.4, 412.8] {
        bar3(s, RUST, Vec3::new(520.4, 2.5, z), Vec3::new(527.8, 2.5, z), 0.09);
    }
    boards(s, [502.8, 404.4, 516.0, 416.2], [-4.95, -4.0], 60);
    rubble(s, [502.8, 404.4, 532.4, 416.2], -5.0, 40, 7);
}

/// A number from 0 to 1 which looks drawn by lot, and is the same every time.
fn lot(i: usize, k: usize) -> f32 {
    ((i as f32 * 12.989 + k as f32 * 78.233).sin() * 43758.547).rem_euclid(1.0)
}

/// Boards that have fallen every way over a plan.
fn boards(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [low, high]: [f32; 2], count: usize) {
    for i in 0..count {
        let at = Vec3::new(x0 + (x1 - x0) * lot(i, 1), 0.0, z0 + (z1 - z0) * lot(i, 2));
        let long = 1.2 + 2.0 * lot(i, 3);
        let way = Vec3::new((lot(i, 4) * 6.3).cos(), 0.0, (lot(i, 4) * 6.3).sin()) * long;
        let end = (at + way).clamp(Vec3::new(x0, 0.0, z0), Vec3::new(x1, 0.0, z1));
        if end.distance(at) > 0.4 {
            let [a, b] = [5, 6].map(|k| low + (high - low) * lot(i, k));
            bar3(
                s,
                if i % 3 == 0 { M(Mat::Pine) } else { M(Mat::PaintGrey) },
                at + Vec3::Y * a,
                end + Vec3::Y * b,
                0.1 + 0.08 * lot(i, 7),
            );
        }
    }
}

/// Lumps of brick and roofing on a floor.
fn rubble(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], floor: f32, count: usize, seed: usize) {
    for i in 0..count {
        let k = seed * 10;
        let (wide, high) = (0.4 + 0.9 * lot(i, k + 3), 0.12 + 0.3 * lot(i, k + 4));
        let at = Vec3::new(
            x0 + (x1 - x0) * lot(i, k + 1),
            floor + high / 2.0,
            z0 + (z1 - z0) * lot(i, k + 2),
        );
        let turn = lot(i, k + 5) * 3.0;
        let ink = [M(Mat::RedBrick), C(0x9a968c), C(0x5a5650)][i % 3];
        block(
            s,
            ink,
            at,
            Vec3::new(turn.cos(), 0.0, turn.sin()),
            Vec3::new(wide, high, wide * 0.7),
        );
    }
}

/// Closed windows to the west, and the frame of a small canopy over the grass.
fn west_sides(s: &mut Scene) {
    let (board, block_grey) = (C(0x7d6c52), C(0x8d8c88));
    for (i, z) in [388.4, 391.8, 395.2, 398.6, 404.4, 408.0, 411.6, 415.0]
        .into_iter()
        .enumerate()
    {
        street::opening(
            s,
            west(471.9),
            z,
            0.6,
            [-3.4, -1.6],
            if i % 2 == 0 { board } else { block_grey },
        );
        slab(
            s,
            M(Mat::Concrete),
            west(471.9),
            [z - 0.72, z + 0.72],
            [-3.54, -3.4],
            [0.0, 0.08],
        );
    }
    for z in [374.6, 378.8, 383.2] {
        street::opening(
            s,
            west(496.2),
            z,
            0.6,
            [-0.6, 1.3],
            if z > 378.0 { board } else { block_grey },
        );
        street::opening(s, west(496.2), z, 0.6, [-4.4, -2.5], block_grey);
    }
    let post = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for z in [377.4, 380.8, 384.2] {
        bar3(s, RUST, post(493.2, 1.75, z), post(496.2, 1.9, z), 0.12);
        bar3(s, RUST, post(493.4, 1.7, z), post(496.2, 0.2, z), 0.08);
    }
    for i in 0..12 {
        let z = 377.4 + 0.62 * i as f32;
        bar3(s, M(Mat::Pine), post(493.1, 1.87, z), post(496.2, 2.02, z), 0.07);
    }
    let sheet = [
        post(493.1, 1.94, 378.2),
        post(496.2, 2.09, 378.2),
        post(496.2, 2.09, 382.4),
        post(493.1, 1.94, 382.4),
    ];
    sheet3(s, C(0x8c3b33), &sheet, sheet[0] + Vec3::Y * 1000.0);
    let under = sheet.map(|p| p - Vec3::Y * 0.02);
    sheet3(s, C(0x8c3b33), &under, under[0] - Vec3::Y * 1000.0);
}
