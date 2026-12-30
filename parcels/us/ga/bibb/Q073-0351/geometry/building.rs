//! Draws the house: walls and rooms from the same list that stops a player, then the roofs, porches and stairs.

use super::*;

/// A roof that rises from every side of a rectangle to a ridge along `v`.
struct Hip {
    plan: [f32; 4],
    eaves: f32,
    rise: f32,
    /// How far the ridge stops short of the front and the back.
    ends: [f32; 2],
}

/// The main roof, the part behind it, the small one over the front, and the kitchen's. Where they cross, the
/// highest shows.
const ROOFS: [Hip; 4] = [
    Hip {
        plan: [-0.5, -0.3, 10.2, 12.7],
        eaves: EAVES,
        rise: 2.8,
        ends: [5.6, 5.6],
    },
    Hip {
        plan: [-0.5, 2.0, 8.6, 15.1],
        eaves: EAVES,
        rise: 2.28,
        ends: [4.55, 4.55],
    },
    Hip {
        plan: [2.2, -0.3, 7.6, 6.0],
        eaves: EAVES,
        rise: 1.95,
        ends: [1.9, 0.0],
    },
    Hip {
        plan: [-0.5, 14.6, 4.7, 20.9],
        eaves: KITCHEN_EAVES,
        rise: 1.6,
        ends: [0.0, 2.6],
    },
];

/// The height of the highest roof over a place.

/// A box on a rectangle of the plan.
fn fill(s: &mut Scene, mat: Mat, [u0, v0, u1, v1]: [f32; 4], y0: f32, y1: f32) {
    let middle = spot((u0 + u1) / 2.0, (v0 + v1) / 2.0, (y0 + y1) / 2.0);
    s.mat(mat)
        .block(middle, flat(ACROSS), Vec3::new(u1 - u0, y1 - y0, v1 - v0));
}

fn flat(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

/// A straight bar between two points.
fn bar(s: &mut Scene, mat: Mat, from: Vec3, to: Vec3, wide: f32, high: f32) {
    let along = (to - from).normalize();
    let up = along.cross(Vec3::Y).cross(along).normalize();
    s.mat(mat)
        .tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), high, wide));
}

/// A flat face that looks up, or outwards from the middle of the house.
fn face(s: &mut Scene, mat: Mat, corners: &[Vec3]) {
    let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize();
    let normal = if normal.y < 0.0 { -normal } else { normal };
    for i in 2..corners.len() {
        s.mat(mat).triangle([corners[0], corners[i - 1], corners[i]], normal);
    }
}

fn hip(s: &mut Scene, hip: &Hip) {
    let [u0, v0, u1, v1] = hip.plan;
    let (middle, top) = ((u0 + u1) / 2.0, hip.eaves + hip.rise);
    let [a, b, c, d] = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| spot(u, v, hip.eaves));
    let (front, back) = (spot(middle, v0 + hip.ends[0], top), spot(middle, v1 - hip.ends[1], top));
    face(s, Mat::Shingle, &[b, c, back, front]);
    face(s, Mat::Shingle, &[d, a, front, back]);
    for (end, corners) in hip.ends.into_iter().zip([[a, b, front], [c, d, back]]) {
        if end > 0.0 {
            face(s, Mat::Shingle, &corners);
        }
    }
    // The boards under the edge, which also close the roof from below.
    fill(s, Mat::Trim, hip.plan, hip.eaves - 0.2, hip.eaves - 0.005);
}

/// The roof over the front porch: low, pale, and against the wall.
fn porch_roof(s: &mut Scene) {
    let (low, high) = (37.65, 38.2);
    let [a, b, c, d] = [
        spot(-0.35, -3.4, low),
        spot(10.55, -3.4, low),
        spot(9.5, 0.2, high),
        spot(0.7, 0.2, high),
    ];
    face(s, Mat::Roof, &[a, b, c, d]);
    face(s, Mat::Roof, &[a, d, spot(-0.35, 0.2, low)]);
    face(s, Mat::Roof, &[b, spot(10.55, 0.2, low), c]);
    fill(s, Mat::Trim, [-0.35, -3.4, 10.55, 0.18], PORCH_TOP + 0.1, low - 0.005);
    fill(s, Mat::Trim, [0.0, -3.1, 10.2, 0.18], PORCH_TOP, PORCH_TOP + 0.1);
}

/// What is the same from near and afar.
fn roofs(s: &mut Scene) {
    for roof in &ROOFS {
        hip(s, roof);
    }
    // On the side of 669 the roof ends in a flat gutter.
    fill(s, Mat::Trim, [10.2, -0.3, 10.7, 12.7], EAVES - 0.2, EAVES - 0.005);
    fill(s, Mat::Shingle, [10.15, -0.3, 10.7, 12.7], EAVES - 0.005, EAVES + 0.02);
    porch_roof(s);
    fill(s, Mat::Trim, [4.1, 14.62, 6.9, 18.5], 37.0, 37.14);
    fill(s, Mat::Shingle, [4.1, 14.62, 6.9, 18.5], 37.14, 37.2);
    for (plan, top) in CHIMNEYS.into_iter().chain([([9.2, 3.3, 9.9, 4.1], 44.3)]) {
        let foot = if plan[0] > 9.0 { UPPER_CEILING + 0.12 } else { FOOT };
        chimney(s, plan, foot, top);
    }
}

fn chimney(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], foot: f32, top: f32) {
    // The kitchen's is painted as far as the roof.
    let painted = if v0 > 20.0 { KITCHEN_EAVES - 0.2 } else { foot };
    if painted > foot {
        fill(s, Mat::GreyBrick, [u0, v0, u1, v1], foot, painted);
    }
    fill(s, Mat::OrangeBrick, [u0, v0, u1, v1], painted, top);
    fill(
        s,
        Mat::OrangeBrick,
        [u0 - 0.06, v0 - 0.06, u1 + 0.06, v1 + 0.06],
        top - 0.3,
        top - 0.08,
    );
    fill(
        s,
        Mat::Rubber,
        [u0 + 0.15, v0 + 0.15, u1 - 0.15, v1 - 0.15],
        top,
        top + 0.01,
    );
}

pub(super) fn contents(s: &mut Scene) {
    roofs(s);
    for run in runs() {
        wall(s, run);
    }
    front_porch(s);
    back_porch(s);
    for ([u, v], y) in LANTERNS {
        s.mat(Mat::SignGlow).lantern(spot(u, v, y), 0.09);
        for up in [-0.16, 0.16] {
            s.mat(Mat::Bark)
                .block(spot(u, v, y + up), flat(ACROSS), Vec3::new(0.17, 0.05, 0.17));
        }
    }
    // The vent of the pipes.
    fill(s, Mat::Steel, post(4.0, 9.7, 0.12), EAVES, 44.0);
    trees(s);
}

/// The height of the boards on the outside walls.
const BOARD: f32 = 0.16;

fn wall(s: &mut Scene, run: &Run) {
    let (from, to) = run.ends();
    for (s0, s1, low, high) in run.pieces(|_| true) {
        fill(s, Mat::Cream, run.part(s0, s1, 0.0, OUTER), low, high);
        // The shadow under each board.
        let first = ((low.max(FLOOR) - FLOOR) / BOARD).ceil() as i32;
        for y in (first..)
            .map(|i| FLOOR + BOARD * i as f32)
            .take_while(|y| *y < high - 0.03)
        {
            fill(s, Mat::Buff, run.part(s0, s1, -0.012, 0.0), y, y + 0.022);
        }
        // Painted brick below the floor, under a white board.
        if low < FLOOR {
            fill(
                s,
                Mat::GreyBrick,
                run.part(s0, s1, -0.04, 0.0),
                low,
                high.min(FLOOR - 0.25),
            );
            fill(s, Mat::Trim, run.part(s0, s1, -0.05, 0.0), FLOOR - 0.25, FLOOR - 0.02);
        }
    }
    // Boards up the corners.
    if run.out.is_some() {
        for (s0, s1) in [(from, from + 0.12), (to - 0.12, to)] {
            fill(
                s,
                Mat::Trim,
                run.part(s0, s1, -0.025, 0.0),
                run.low.max(FLOOR),
                run.high,
            );
        }
    }
    for gap in run.gaps {
        opening(s, run, gap);
    }
}

/// The frame of a window or door, and the glass of a window.
fn opening(s: &mut Scene, run: &Run, gap: &Gap) {
    let (s0, s1) = (gap.at - gap.width / 2.0, gap.at + gap.width / 2.0);
    let (low, high) = (run.floor + gap.sill, run.floor + gap.head);
    let (near, far) = (-0.03, run.thickness() + 0.03);
    if gap.door.is_none() && !gap.is_window() && gap.head > 2.2 {
        // The hallway just ends here, without a frame.
        fill(
            s,
            Mat::OakFloor,
            run.part(s0, s1, 0.0, run.thickness()),
            run.floor - 0.05,
            run.floor + 0.004,
        );
        return;
    }
    for (a, b) in [(s0 - 0.11, s0 + 0.02), (s1 - 0.02, s1 + 0.11)] {
        fill(s, Mat::Trim, run.part(a, b, near, far), low, high + 0.02);
    }
    fill(
        s,
        Mat::Trim,
        run.part(s0 - 0.14, s1 + 0.14, near - 0.015, far + 0.015),
        high - 0.02,
        high + 0.16,
    );
    fill(
        s,
        Mat::Trim,
        run.part(s0 - 0.18, s1 + 0.18, near - 0.05, far + 0.05),
        high + 0.16,
        high + 0.2,
    );
    let middle = run.thickness() / 2.0;
    let pane = |s: &mut Scene, a: f32, b: f32, y0: f32, y1: f32| {
        fill(
            s,
            Mat::ClearGlass,
            run.part(a, b, middle - 0.005, middle + 0.005),
            y0,
            y1,
        );
    };
    if !gap.is_window() {
        // The threshold, or the floor between two rooms.
        fill(
            s,
            Mat::OakFloor,
            run.part(s0, s1, -0.04, far + 0.03),
            low - 0.05,
            low + 0.008,
        );
        // A light over the front door.
        if gap.has_transom() {
            pane(s, s0, s1, run.floor + 2.16, high - 0.02);
            fill(
                s,
                Mat::Trim,
                run.part(s0, s1, 0.02, run.thickness() - 0.02),
                run.floor + 2.08,
                run.floor + 2.16,
            );
        }
        return;
    }
    pane(s, s0, s1, low, high);
    fill(
        s,
        Mat::Trim,
        run.part(s0 - 0.16, s1 + 0.16, -0.08, far + 0.04),
        low - 0.07,
        low + 0.02,
    );
    // The upper sash has two rows of three panes, and the lower one a single pane. A wide window is a pair.
    // The small one by the front door has three rows of four, and does not open.
    let bar = |s: &mut Scene, a: f32, b: f32, y0: f32, y1: f32| {
        fill(s, Mat::Trim, run.part(a, b, middle - 0.03, middle + 0.03), y0, y1)
    };
    let fixed = high - low < 1.0;
    let (sash, rows, columns) = if fixed { (low, 3, 4) } else { ((low + high) / 2.0, 2, 3) };
    for i in 0..rows {
        let y = sash + (high - sash) * i as f32 / rows as f32;
        let half = if i == 0 { 0.025 } else { 0.01 };
        bar(s, s0, s1, y - half, y + half);
    }
    let lights = if gap.width > 1.5 { 2 } else { 1 };
    let each = gap.width / lights as f32;
    for i in 0..lights {
        for k in 1..columns {
            let at = s0 + each * (i as f32 + k as f32 / columns as f32);
            bar(s, at - 0.01, at + 0.01, sash, high);
        }
        if i > 0 {
            bar(s, s0 + each * i as f32 - 0.07, s0 + each * i as f32 + 0.07, low, high);
        }
    }
    // Dark shutters on the front, but not on the small window by the door.
    if run.out == Some(STREET) && gap.width > 0.9 {
        for (a, b) in [(s0 - 0.56, s0 - 0.13), (s1 + 0.13, s1 + 0.56)] {
            fill(s, Mat::Charcoal, run.part(a, b, -0.05, 0.0), low - 0.03, high + 0.03);
            for i in 0..12 {
                let y = low + 0.06 + (high - low - 0.12) * i as f32 / 12.0;
                fill(s, Mat::Metal, run.part(a + 0.05, b - 0.05, -0.062, -0.05), y, y + 0.03);
            }
        }
    }
}

fn front_porch(s: &mut Scene) {
    let [u0, v0, u1, _] = PORCH;
    fill(s, Mat::RedBrick, [u0, v0 + 0.03, u1, 0.2], FOOT, FRONT_PORCH - 0.12);
    planks(s, [u0 - 0.03, v0 - 0.03, u1 + 0.03, 0.2], FRONT_PORCH);
    // Flat columns on both sides of the front door carry a board and a cornice.
    let (a, b) = (
        FRONT_DOOR.at - FRONT_DOOR.width / 2.0,
        FRONT_DOOR.at + FRONT_DOOR.width / 2.0,
    );
    let face = |s: &mut Scene, from: f32, to: f32, deep: f32, y0: f32, y1: f32| {
        fill(
            s,
            Mat::Trim,
            [from, 0.2 - deep, to, 0.2],
            FRONT_PORCH + y0,
            FRONT_PORCH + y1,
        )
    };
    for (from, to) in [(a - 0.3, a - 0.08), (b + 0.08, b + 0.3)] {
        face(s, from, to, 0.08, 0.0, 2.75);
        face(s, from - 0.02, to + 0.02, 0.11, 0.0, 0.3);
        for y in [2.2, 2.72] {
            face(s, from - 0.03, to + 0.03, 0.13, y, y + 0.07);
        }
        for i in 0..3 {
            let u = from + 0.045 + 0.055 * i as f32;
            fill(
                s,
                Mat::Stone,
                [u, 0.2 - 0.084, u + 0.02, 0.12],
                FRONT_PORCH + 0.4,
                FRONT_PORCH + 2.1,
            );
        }
    }
    face(s, a - 0.3, b + 0.3, 0.09, 2.79, 2.98);
    face(s, a - 0.4, b + 0.4, 0.2, 2.98, 3.08);
    for (i, u) in COLUMNS.into_iter().enumerate() {
        // The piers towards 645 are bare brick, and the others are painted.
        let pier = if i == 0 { Mat::RedBrick } else { Mat::TowerWall };
        fill(s, pier, post(u, COLUMN_LINE, 0.5), FRONT_PORCH, FRONT_PORCH + 0.85);
        fill(
            s,
            Mat::Trim,
            post(u, COLUMN_LINE, 0.58),
            FRONT_PORCH + 0.85,
            FRONT_PORCH + 0.93,
        );
        // The column narrows on the way up.
        let (foot, top) = (FRONT_PORCH + 0.93, PORCH_TOP - 0.12);
        let ring = |width: f32, y: f32| {
            let [u0, v0, u1, v1] = post(u, COLUMN_LINE, width);
            [spot(u0, v0, y), spot(u1, v0, y), spot(u1, v1, y), spot(u0, v1, y)]
        };
        let (low, high) = (ring(0.38, foot), ring(0.26, top));
        for (k, out) in [-BACK, ACROSS, BACK, -ACROSS].into_iter().enumerate() {
            let next = (k + 1) % 4;
            s.mat(Mat::Trim)
                .quad([low[k], low[next], high[next], high[k]], flat(out));
        }
        fill(s, Mat::Trim, post(u, COLUMN_LINE, 0.4), top, PORCH_TOP);
    }
    // The number, down the second column from the door's side.
    for (i, digit) in ["6", "5", "9"].into_iter().enumerate() {
        let at = spot(COLUMNS[1], COLUMN_LINE - 0.19, FRONT_PORCH + 1.95 - 0.22 * i as f32);
        s.letters(Mat::Charcoal, digit, at, -flat(ACROSS), -flat(BACK), 0.022);
    }
    // The swing hangs at the end towards 669, and looks along the porch.
    let (u, v) = (9.0, -1.5);
    fill(
        s,
        Mat::OakFloor,
        [u - 0.25, v - 0.65, u + 0.25, v + 0.65],
        FRONT_PORCH + 0.42,
        FRONT_PORCH + 0.47,
    );
    fill(
        s,
        Mat::OakFloor,
        [u + 0.22, v - 0.65, u + 0.27, v + 0.65],
        FRONT_PORCH + 0.5,
        FRONT_PORCH + 0.95,
    );
    for (du, dv) in [(-0.22, -0.62), (0.22, -0.62), (-0.22, 0.62), (0.22, 0.62)] {
        bar(
            s,
            Mat::Metal,
            spot(u + du, v + dv, FRONT_PORCH + 0.45),
            spot(u, v + dv, PORCH_TOP),
            0.015,
            0.015,
        );
    }
    // Low plants along the porch, but not across the path.
    for i in 0..9 {
        let at = on_ground(place([2.9 + 0.8 * i as f32, -3.55]).into());
        let size = 0.22 + 0.14 * s.random();
        s.mat(Mat::DarkLeaf)
            .tuft(at + Vec3::Y * size * 0.6, Vec3::new(size * 1.2, size, size * 1.2));
    }
}

/// Old grey boards that run back from the street.
fn planks(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], top: f32) {
    fill(s, Mat::PaintGrey, [u0, v0, u1, v1], top - 0.12, top);
    for i in 1..((u1 - u0) / 0.14) as usize {
        let u = u0 + 0.14 * i as f32;
        fill(s, Mat::Charcoal, [u - 0.005, v0, u + 0.005, v1], top, top + 0.002);
    }
}

fn back_porch(s: &mut Scene) {
    planks(s, [4.1, 14.6, DECK[2], DECK[3]], BACK_PORCH);
    fill(s, Mat::GreyBrick, PIER, FOOT, BACK_PORCH - 0.2);
    // The board over the wide window upstairs.
    fill(s, Mat::Sage, [1.6, 14.6, 3.6, 14.63], UPSTAIRS + 1.2, EAVES - 0.25);
    fill(
        s,
        Mat::Trim,
        [4.1, 14.6, DECK[2], DECK[3]],
        BACK_PORCH - 0.2,
        BACK_PORCH - 0.12,
    );
    for v in [15.9, 18.2] {
        fill(s, Mat::Stone, post(DECK[2] - 0.06, v, 0.12), BACK_PORCH - 0.2, 37.0);
    }
    // Red treads between painted sides.
    fill(
        s,
        Mat::GreyBrick,
        [LANDING[0], 14.62, LANDING[2], LANDING[3]],
        FOOT,
        BACK_PORCH - 0.12,
    );
    fill(
        s,
        Mat::Terracotta,
        [LANDING[0], 14.62, LANDING[2], LANDING[3]],
        BACK_PORCH - 0.12,
        BACK_PORCH,
    );
    const RISERS: usize = 14;
    let [u0, v0, u1, v1] = BACK_STAIRS;
    let heights = (BACK_PORCH, YARD);
    let (drop, run) = ((BACK_PORCH - YARD) / RISERS as f32, (v1 - v0) / RISERS as f32);
    for i in 0..RISERS {
        let (v, y) = (v0 + run * i as f32, BACK_PORCH - drop * (i as f32 + 0.5));
        fill(s, Mat::GreyBrick, [u0, v, u1, v + run], FOOT, y - drop - 0.04);
        fill(s, Mat::RedBrick, [u0, v, u1, v + run], y - drop - 0.04, y - 0.05);
        // Each tread is a row of bricks on edge, a little brighter.
        fill(
            s,
            Mat::Terracotta,
            [u0 - 0.01, v, u1 + 0.01, v + run + 0.02],
            y - 0.05,
            y,
        );
    }
    // Rails: old white wood round the porch, and an iron pipe down the stairs.
    let mut fence = |mat: Mat, from: [f32; 2], to: [f32; 2], y: (f32, f32)| {
        let (a, b) = (spot(from[0], from[1], y.0), spot(to[0], to[1], y.1));
        bar(s, mat, a + Vec3::Y * RAIL, b + Vec3::Y * RAIL, 0.05, 0.05);
        let count = (a.distance(b) / 0.14).round() as usize;
        for i in 0..=count {
            let at = a.lerp(b, i as f32 / count as f32);
            s.mat(mat)
                .block(at + Vec3::Y * RAIL / 2.0, flat(ACROSS), Vec3::new(0.03, RAIL, 0.03));
        }
    };
    let deck = (BACK_PORCH, BACK_PORCH);
    fence(
        Mat::Stone,
        [DECK[2] - 0.04, LANDING[3] + 0.1],
        [DECK[2] - 0.04, DECK[3] - 0.04],
        deck,
    );
    fence(
        Mat::Stone,
        [4.15, DECK[3] - 0.04],
        [DECK[2] - 0.04, DECK[3] - 0.04],
        deck,
    );
    fence(
        Mat::Metal,
        [LANDING[2] - 0.04, 14.65],
        [LANDING[2] - 0.04, LANDING[3]],
        deck,
    );
    fence(Mat::Metal, [u1 - 0.04, v0], [u1 - 0.04, v1], heights);
}

fn trees(s: &mut Scene) {
    for (at, height, radius) in TREES {
        let base = on_ground(place(at).into());
        let (deep, trunk) = (height * 0.34, 0.12 + height * 0.022);
        s.mat(Mat::Bark).block(
            base + Vec3::Y * height * 0.3,
            flat(ACROSS),
            Vec3::new(trunk, height * 0.6, trunk),
        );
        for i in 0..7 {
            let turn = Quat::from_rotation_y(i as f32 * PI / 3.0);
            let (aside, up, size) = if i == 6 {
                (Vec3::ZERO, 0.66, 0.8)
            } else {
                (turn * Vec3::X * radius * 0.5, 0.52 + 0.12 * s.random(), 0.6)
            };
            s.mat(Mat::FreshLeaf).tuft(
                base + aside + Vec3::Y * height * up,
                Vec3::new(radius, deep, radius) * size,
            );
        }
    }
}

/// The concrete path from the sidewalk to the porch, with its brick edges.
pub(super) fn ground(s: &mut Scene, tile: IVec2) {
    s.paint_in(tile, Mat::Concrete, &outline([0.9, -15.6, 2.3, PORCH[1]]), -1);
    for u in [0.8, 2.3] {
        s.paint_in(tile, Mat::RedPaver, &outline([u, -13.0, u + 0.1, PORCH[1]]), -1);
    }
}
