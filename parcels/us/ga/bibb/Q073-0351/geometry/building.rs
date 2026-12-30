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

/// A flat shape on `[u, y]`, given by the corners of a convex outline, as thick as `v0` to `v1`.
fn slab(s: &mut Scene, mat: Mat, corners: &[[f32; 2]], v0: f32, v1: f32) {
    let middle = corners.iter().map(|&c| Vec2::from(c)).sum::<Vec2>() / corners.len() as f32;
    for (v, out) in [(v0, -BACK), (v1, BACK)] {
        for i in 2..corners.len() {
            s.mat(mat).triangle(
                [corners[0], corners[i - 1], corners[i]].map(|[u, y]| spot(u, v, y)),
                flat(out),
            );
        }
    }
    for (i, &a) in corners.iter().enumerate() {
        let b = corners[(i + 1) % corners.len()];
        let edge = Vec2::from(b) - Vec2::from(a);
        let out = edge.perp().normalize();
        let out = if out.dot(Vec2::from(a) - middle) < 0.0 {
            -out
        } else {
            out
        };
        let normal = flat(ACROSS) * out.x + Vec3::Y * out.y;
        s.mat(mat).quad(
            [
                spot(a[0], v0, a[1]),
                spot(b[0], v0, b[1]),
                spot(b[0], v1, b[1]),
                spot(a[0], v1, a[1]),
            ],
            normal,
        );
    }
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
    floors_and_ceilings(s);
    first_flight(s);
    second_flight(s);
    fireplaces(s);
    old_stairs(s);
    for slant in &SLANTS {
        slanted(s, slant);
    }
    upstairs(s);
    kitchen_fittings(s);
    office(s);
    furniture(s);
    front_porch(s);
    back_porch(s);
    for (at, kind, drop) in lamps() {
        lamp(s, at, kind, drop);
    }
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
        let deep = run.thickness();
        let Some(_) = run.out else {
            for face in [0.0, deep] {
                paint(s, run, (s0, s1), (low, high), (INNER / 2.0, face), run.floor);
            }
            continue;
        };
        fill(s, Mat::Cream, run.part(s0, s1, 0.0, OUTER / 2.0), low, high);
        // The plaster stops short of the corners, where the next wall's boards are.
        let inner = (s0.max(from + 0.1), s1.min(to - 0.1));
        for (floor, y0, y1) in [
            (OFFICE, low, high.min(OFFICE_CEILING)),
            (run.floor, low.max(OFFICE_CEILING), high),
        ] {
            if y1 - y0 > 0.005 {
                paint(s, run, inner, (y0, y1), (OUTER / 2.0, deep), floor);
            }
        }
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

/// One side of a piece of wall, from `core` in the middle of it to `face`, as the room on that side has it.
fn paint(
    s: &mut Scene,
    run: &Run,
    (s0, s1): (f32, f32),
    (low, high): (f32, f32),
    (core, face): (f32, f32),
    floor: f32,
) {
    if s1 - s0 < 0.01 {
        return;
    }
    let into = (face - core).signum();
    let axis = if run.is_across() { 0 } else { 1 };
    let rooms = if floor > FLOOR { &UPPER_ROOMS[..] } else { &ROOMS[..] };
    let mut cuts: Vec<f32> = rooms
        .iter()
        .flat_map(|room| [room.plan[axis], room.plan[axis + 2]])
        .filter(|cut| *cut > s0 && *cut < s1)
        .collect();
    cuts.extend([s0, s1]);
    cuts.sort_by(f32::total_cmp);
    for ends in cuts.windows(2).filter(|ends| ends[1] - ends[0] > 0.001) {
        let (a, b) = (ends[0], ends[1]);
        // The plan of the wall 10 cm in front of this part of it.
        let [u0, v0, u1, v1] = run.part(a, b, face + into * 0.1, face + into * 0.12);
        let room = room_at([(u0 + u1) / 2.0, (v0 + v1) / 2.0], run, floor);
        fill(s, room.walls, run.part(a, b, core, face), low, high);
        let mut strip = |mat: Mat, proud: f32, y0: f32, y1: f32| {
            let (y0, y1) = (y0.max(low), y1.min(high));
            if y1 - y0 > 0.005 {
                fill(s, mat, run.part(a, b, face, face + into * proud), y0, y1);
            }
        };
        if let Some((mat, up)) = room.low {
            strip(mat, 0.012, floor, floor + up);
            strip(Mat::Trim, 0.045, floor + up, floor + up + 0.05);
        }
        if room.boards {
            for y in (1..24)
                .map(|i| floor + BOARD * i as f32)
                .take_while(|y| *y < room.ceiling)
            {
                strip(Mat::PaintGrey, 0.004, y, y + 0.012);
            }
        }
        strip(Mat::Trim, 0.025, floor, floor + 0.2);
        strip(Mat::Trim, 0.05, room.ceiling - 0.13, room.ceiling);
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

fn floors_and_ceilings(s: &mut Scene) {
    for plan in DOWN {
        fill(s, Mat::OakFloor, plan, FLOOR - 0.3, FLOOR);
    }
    for plan in UP {
        fill(s, Mat::Trim, plan, CEILING, UPSTAIRS - 0.03);
        fill(s, Mat::OakFloor, plan, UPSTAIRS - 0.03, UPSTAIRS);
    }
    for plan in [DOWN[0], DOWN[1]] {
        fill(s, Mat::Trim, plan, UPPER_CEILING, UPPER_CEILING + 0.1);
    }
    fill(s, Mat::Trim, DOWN[2], KITCHEN_CEILING, KITCHEN_CEILING + 0.08);
    // White round tiles with black dots between them, in the kitchen and the pantry.
    const TILE: f32 = 0.11;
    const DOT: f32 = 0.026;
    for [u0, v0, u1, v1] in [[OUTER, 16.33, 3.9, 20.2], [OUTER, 14.5, 1.7, 16.33]] {
        fill(s, Mat::Trim, [u0, v0, u1, v1], FLOOR, FLOOR + 0.005);
        let count = |length: f32| ((length - TILE) / TILE) as usize;
        for (i, j) in (0..=count(u1 - u0)).flat_map(|i| (0..=count(v1 - v0)).map(move |j| (i, j))) {
            let (u, v) = (u0 + TILE * (i as f32 + 0.5), v0 + TILE * (j as f32 + 0.5));
            s.mat(Mat::Rubber).quad(
                [[DOT, 0.0], [0.0, DOT], [-DOT, 0.0], [0.0, -DOT]].map(|[du, dv]| spot(u + du, v + dv, FLOOR + 0.009)),
                Vec3::Y,
            );
        }
    }
}

/// The first flight, from the foyer to the landing over the closet.
fn first_flight(s: &mut Scene) {
    const TREADS: usize = 13;
    let [u0, v0, u1, v1] = STAIRS;
    let heights = (FLOOR, TURN_Y);
    let run = (v1 - v0) / TREADS as f32;
    for i in 0..TREADS {
        let (v, y) = (v0 + run * i as f32, FLOOR + RISE * (i + 1) as f32);
        // The lowest step is wider, and goes round the post.
        let side = if i == 0 { u1 + 0.24 } else { u1 };
        fill(
            s,
            Mat::Trim,
            [u0, v, side, v + run],
            (y - RISE - 0.2).max(FLOOR),
            y - 0.03,
        );
        fill(s, Mat::OakFloor, [u0, v - 0.025, side + 0.02, v + run], y - 0.03, y);
        for at in [v + run * 0.25, v + run * 0.75] {
            let rail = on_stairs(STAIRS, heights, at) + RAIL;
            if i > 0 {
                fill(s, Mat::Trim, post(u1 + 0.03, at, 0.03), y, rail);
            }
        }
        // The wall under the stairs, and the board along its top.
        if i > 0 {
            fill(s, Mat::Putty, [u1, v, u1 + 0.05, v + run], FLOOR, y - RISE - 0.05);
            fill(s, Mat::Trim, [u1, v, u1 + 0.05, v + run], y - RISE - 0.05, y - 0.03);
        }
    }
    let rail = |v: f32| spot(u1 + 0.03, v, on_stairs(STAIRS, heights, v) + RAIL);
    bar(s, Mat::OakFloor, rail(v0 + run), rail(6.75), 0.07, 0.06);
    let board = |v: f32| spot(u1 + 0.035, v, on_stairs(STAIRS, heights, v) - 0.12);
    bar(s, Mat::Trim, board(v0 + run), board(v1), 0.07, 0.28);
    let foot = v0 + run * 0.7;
    fill(s, Mat::Trim, post(u1 + 0.06, foot, 0.14), FLOOR, FLOOR + 1.3);
    fill(s, Mat::OakFloor, post(u1 + 0.06, foot, 0.19), FLOOR + 1.3, FLOOR + 1.35);
    // Wainscot climbs the wall beside the stairs.
    let line = |v: f32, up: f32| spot(u0 + 0.02, v, on_stairs(STAIRS, heights, v) + up);
    s.mat(Mat::Trim).quad(
        [line(v0, 0.0), line(v1, 0.0), line(v1, 0.85), line(v0, 0.85)],
        flat(ACROSS),
    );
    bar(s, Mat::Trim, line(v0, 0.87), line(v1, 0.87), 0.09, 0.06);
    for i in 0..9 {
        let v = v0 + 0.1 + (v1 - v0) / 9.0 * i as f32;
        let (a, b) = (v, v + 0.28);
        for (from, to) in [
            (line(a, 0.25), line(b, 0.25)),
            (line(a, 0.72), line(b, 0.72)),
            (line(a, 0.25), line(a, 0.7201)),
            (line(b, 0.25), line(b, 0.7201)),
        ] {
            let along = (to - from).normalize();
            let up = flat(ACROSS);
            s.mat(Mat::Stone)
                .tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), 0.016, 0.025));
        }
    }
}

/// The landing, the closet under it, and the second flight, which turns left over the dining room.
fn second_flight(s: &mut Scene) {
    const TREADS: usize = 5;
    let [u0, v0, u1, v1] = SECOND;
    let (near, far) = (v0 + INNER / 2.0, v1 - INNER / 2.0);
    let run = (u1 - u0) / TREADS as f32;
    fill(s, Mat::OakFloor, [OUTER, v0 - 0.02, u0, far], TURN_Y - 0.03, TURN_Y);
    fill(s, Mat::Trim, [OUTER, v0, u0, far], TURN_Y - 0.18, TURN_Y - 0.03);
    for i in 0..TREADS {
        let (u, y) = (u0 + run * i as f32, TURN_Y + RISE * (i + 1) as f32);
        fill(s, Mat::Trim, [u, near, u + run, far], y - RISE - 0.01, y - 0.03);
        fill(s, Mat::OakFloor, [u - 0.025, near, u + run, far], y - 0.03, y);
        for at in [u + run * 0.25, u + run * 0.75] {
            fill(s, Mat::Trim, post(at, v0, 0.03), y, on_second(at) + RAIL);
        }
    }
    // The last riser, up to the hall.
    fill(
        s,
        Mat::Trim,
        [u1 - 0.02, near, u1, far],
        UPSTAIRS - RISE - 0.01,
        UPSTAIRS - 0.03,
    );
    // The slope that hangs over the dining room.
    slab(
        s,
        Mat::Olive,
        &[[u0, TURN_Y - 0.3], [u1, CEILING], [u1, UPSTAIRS - RISE], [u0, TURN_Y]],
        near,
        far,
    );
    // The wall towards the foyer ends below the stairs, with a board along them and the rail above it.
    let below = [[u0, FLOOR], [u1, FLOOR], [u1, CEILING], [u0, TURN_Y - 0.1]];
    slab(s, Mat::Putty, &below, v0 - INNER / 2.0, v0);
    slab(s, Mat::TanBrick, &below, v0, near);
    slab(
        s,
        Mat::Trim,
        &[
            [u0, TURN_Y - 0.2],
            [u0, TURN_Y + 0.12],
            [u1, UPSTAIRS + 0.03],
            [u1, CEILING],
        ],
        v0 - INNER / 2.0 - 0.02,
        near + 0.005,
    );
    bar(
        s,
        Mat::OakFloor,
        spot(u0, v0, TURN_Y + RAIL),
        spot(u1, v0, UPSTAIRS + RAIL),
        0.07,
        0.06,
    );
    // Panels climb the wall on the other side.
    let line = |u: f32, up: f32| [u, on_second(u) + up];
    slab(
        s,
        Mat::Trim,
        &[line(u0, 0.0), line(u1, 0.0), line(u1, 0.85), line(u0, 0.85)],
        far - 0.012,
        far,
    );
    bar(
        s,
        Mat::Trim,
        spot(u0, far - 0.02, TURN_Y + 0.87),
        spot(u1, far - 0.02, UPSTAIRS + 0.87),
        0.06,
        0.06,
    );
    for i in 0..3 {
        let a = u0 + 0.1 + 0.44 * i as f32;
        let (b, edge) = (a + 0.34, 0.03);
        slab(
            s,
            Mat::Stone,
            &[line(a, 0.25), line(b, 0.25), line(b, 0.72), line(a, 0.72)],
            far - 0.02,
            far - 0.01,
        );
        slab(
            s,
            Mat::Trim,
            &[
                line(a + edge, 0.29),
                line(b - edge, 0.29),
                line(b - edge, 0.68),
                line(a + edge, 0.68),
            ],
            far - 0.024,
            far - 0.01,
        );
    }
    // The posts, and the balustrade beside the stairwell.
    for (u, v, foot) in [
        (u0 + 0.05, v0 - 0.02, TURN_Y - 0.35),
        (u1, v0, CEILING - 0.03),
        (u1, WELL + 0.12, UPSTAIRS),
    ] {
        let top = foot.max(if u > 2.0 { UPSTAIRS } else { TURN_Y }) + 1.05;
        fill(s, Mat::Trim, post(u, v, 0.14), foot, top);
        fill(s, Mat::OakFloor, post(u, v, 0.2), top, top + 0.05);
    }
    let count = 12;
    for i in 1..count {
        fill(
            s,
            Mat::Trim,
            post(u1, WELL + 0.12 + (v0 - WELL - 0.12) * i as f32 / count as f32, 0.035),
            UPSTAIRS,
            UPSTAIRS + RAIL,
        );
    }
    fill(
        s,
        Mat::OakFloor,
        [u1 - 0.04, WELL + 0.12, u1 + 0.04, v0],
        UPSTAIRS + RAIL - 0.03,
        UPSTAIRS + RAIL + 0.03,
    );
    fill(s, Mat::Trim, [u1 - 0.03, WELL, u1, v0], CEILING, UPSTAIRS + 0.06);
    fill(s, Mat::Trim, [OUTER, WELL, u1, WELL + INNER / 2.0], CEILING, UPSTAIRS);
    fill(s, Mat::Trim, [u0, v0 - 0.082, u1, v0 - 0.07], FLOOR, FLOOR + 0.95);
    fill(s, Mat::Trim, [u0, v0 - 0.115, u1, v0 - 0.07], FLOOR + 0.95, FLOOR + 1.0);
    fill(s, Mat::Trim, [u0, near, u1, near + 0.025], FLOOR, FLOOR + 0.2);
    // The wall between the second flight and the dining room is a triangle.
    for (mat, a, b) in [(Mat::Putty, far, v1), (Mat::Olive, v1, v1 + INNER / 2.0)] {
        slab(s, mat, &[[u0, TURN_Y - 0.3], [u1, CEILING], [u0, CEILING]], a, b);
        fill(s, mat, [u0, a, u1, b], CEILING, UPSTAIRS);
    }
    // The wall under the landing, towards the foyer and towards 669, with the closet's door.
    fill(s, Mat::Putty, [OUTER, v0 - 0.02, u0, v0], FLOOR, TURN_Y - 0.2);
    fill(
        s,
        Mat::Olive,
        [u0 - 0.08, v0, u0, v1 + INNER / 2.0],
        FLOOR,
        TURN_Y - 0.18,
    );
    panelled_door(s, [u0, 7.22], [0.0, 1.0], [1.0, 0.0], 0.78, FLOOR);
}

/// A white door that stays shut, in its frame: the foot of its left end, the way along it, and the way it faces.
fn panelled_door(s: &mut Scene, [u, v]: [f32; 2], along: [f32; 2], out: [f32; 2], width: f32, foot: f32) {
    let mut piece = |mat: Mat, from: f32, to: f32, y0: f32, y1: f32, proud: f32| {
        let middle = spot(u, v, foot + (y0 + y1) / 2.0) + flat(way(along)) * (from + to) / 2.0;
        s.mat(mat)
            .block(middle, flat(way(along)), Vec3::new(to - from, y1 - y0, proud * 2.0));
    };
    piece(Mat::Trim, 0.0, width, 0.0, 2.02, 0.02);
    for i in 0..6 {
        let y = 0.12 + 0.315 * i as f32;
        piece(Mat::Stone, 0.12, width - 0.12, y, y + 0.22, 0.026);
    }
    piece(Mat::Trim, -0.1, 0.0, 0.0, 2.02, 0.045);
    piece(Mat::Trim, width, width + 0.1, 0.0, 2.02, 0.045);
    piece(Mat::Trim, -0.12, width + 0.12, 2.02, 2.16, 0.055);
    let knob = spot(u, v, foot + 0.95) + flat(way(along)) * (width - 0.07) + flat(way(out)) * 0.05;
    s.mat(Mat::Gold).block(knob, flat(ACROSS), Vec3::splat(0.05));
}

fn fireplaces(s: &mut Scene) {
    // The one in the living room looks to the street, and the one in the front room to 645.
    for (i, plan) in FIREPLACES.into_iter().enumerate() {
        let [u0, v0, u1, v1] = plan;
        fill(s, if i == 0 { Mat::Butter } else { Mat::Putty }, plan, FLOOR, CEILING);
        let (from, to) = if i == 0 { (u0, u1) } else { (v0, v1) };
        let mut front = |mat: Mat, a: f32, b: f32, deep: f32, y0: f32, y1: f32| {
            let plan = if i == 0 {
                [a, v0 - deep, b, v0]
            } else {
                [u0 - deep, a, u0, b]
            };
            fill(s, mat, plan, FLOOR + y0, FLOOR + y1);
        };
        // A white mantel round a black front, with a black hearth.
        front(Mat::Charcoal, from + 0.12, to - 0.12, 0.02, 0.0, 1.1);
        front(Mat::Rubber, from + 0.38, to - 0.38, 0.03, 0.05, 0.75);
        front(Mat::Trim, from, from + 0.17, 0.07, 0.0, 1.1);
        front(Mat::Trim, to - 0.17, to, 0.07, 0.0, 1.1);
        front(Mat::Trim, from, to, 0.07, 1.05, 1.27);
        front(Mat::Trim, from - 0.08, to + 0.08, 0.2, 1.27, 1.32);
        front(Mat::Charcoal, from, to, 0.45, 0.0, 0.012);
        front(Mat::Trim, from, to, 0.05, 3.17, 3.3);
    }
}

/// The old stairs to the back porch, and the bathroom under them.
fn old_stairs(s: &mut Scene) {
    // Their post still stands in the hallway, where the lowest step was.
    fill(s, Mat::Trim, post(2.77, 13.77, 0.14), FLOOR, FLOOR + 1.1);
    fill(s, Mat::Trim, post(2.77, 13.77, 0.19), FLOOR + 1.1, FLOOR + 1.15);
    let [u0, v0, u1, v1] = OLD_FLIGHT;
    const TREADS: usize = 5;
    let (run, rise) = (
        (u1 - u0) / TREADS as f32,
        (OLD_LANDING - FLOOR - OLD_SILL) / TREADS as f32,
    );
    for i in 0..TREADS {
        let (u, y) = (u1 - run * (i + 1) as f32, FLOOR + OLD_SILL + rise * i as f32);
        // Only boards, since the pantry is below. The wall under the door's sill is the first riser.
        fill(s, Mat::Trim, [u - 0.02, v0, u, v1], y - 0.03, y + rise - 0.03);
        fill(s, Mat::Stone, [u, v0, u + run + 0.025, v1], y - 0.03, y);
    }
    fill(
        s,
        Mat::Stone,
        [OUTER, v0, u0 + 0.025, v1],
        OLD_LANDING - 0.03,
        OLD_LANDING,
    );
    // The second flight, back over the bathroom, as far as the floor that was laid over it.
    let [b0, w0, b1, w1] = UNDER_LANDING;
    fill(s, Mat::Stone, [b0, w0, b1, w1 + 0.14], OLD_LANDING, OLD_LANDING + 0.02);
    // The board beside the top steps, up to the other half of the landing.
    fill(s, Mat::Trim, [u0, v0 - 0.03, 1.2, v0], FLOOR + 1.3, OLD_LANDING);
    let face = b1 - 0.08;
    let foot = OLD_LANDING - 0.05;
    let soffit = |u: f32| (foot + (BATHROOM_CEILING - foot) * (u - face) / (SLOPE_END - face)).min(BATHROOM_CEILING);
    for i in 0..8 {
        let (u, y) = (b1 + 0.18 * i as f32, OLD_LANDING + 0.185 * (i + 1) as f32);
        // The low steps are only boards, so that they stay above the bathroom's sloping ceiling.
        let depth = if y - 0.2 > soffit(u + 0.18) + 0.01 { 0.18 } else { 0.02 };
        fill(
            s,
            Mat::Trim,
            [u, w0, u + depth, w1 + 0.12],
            (y - 0.2).max(soffit(u + depth) + 0.01),
            y - 0.03,
        );
        fill(s, Mat::Stone, [u - 0.02, w0, u + 0.18, w1 + 0.12], y - 0.03, y);
    }
    // Bare boards on rafters slope down to the outside wall.
    let (low, high) = (CEILING - 0.6, CEILING - 0.02);
    slab(
        s,
        Mat::Stone,
        &[[OUTER, low], [2.03, high], [2.03, CEILING], [OUTER, CEILING]],
        w0,
        v1,
    );
    for v in [12.7, 13.3, 13.9, 14.3] {
        bar(
            s,
            Mat::Trim,
            spot(OUTER, v, low - 0.04),
            spot(2.03, v, high - 0.04),
            0.05,
            0.1,
        );
    }

    // In the bathroom, a blue frame round the place of the toilet, below the landing.
    let (from, to, head) = (w0 + 0.07, w0 + 0.75, FLOOR + 1.52);
    let edge = to + 0.13;
    fill(s, Mat::PaleBlue, [face, w0, b1, from], FLOOR, OLD_LANDING - 0.05);
    fill(s, Mat::PaleBlue, [face, to, b1, edge], FLOOR, OLD_LANDING - 0.05);
    fill(s, Mat::PaleBlue, [face, from, b1, to], head, OLD_LANDING - 0.05);
    fill(
        s,
        Mat::PaleBlue,
        [face - 0.02, w0, b1 + 0.04, edge],
        OLD_LANDING - 0.05,
        OLD_LANDING,
    );
    // Its boarded walls are blue below and white above.
    for (mat, y0, y1) in [(Mat::PaleBlue, 0.0, 1.12), (Mat::Cream, 1.12, 1.6)] {
        for plan in [
            [b0, w0, b0 + 0.02, to],
            [b0, w0, face, w0 + 0.02],
            [b0, to, face, to + 0.02],
        ] {
            fill(s, mat, plan, FLOOR + y0, FLOOR + y1);
        }
    }
    fill(
        s,
        Mat::Cream,
        [b0, w0, face, to + 0.02],
        FLOOR + 1.6,
        OLD_LANDING - 0.05,
    );
    // Beside it, below a beam, the frame of the narrow door to the pantry, and the boards that part the two.
    fill(s, Mat::Stone, [b0, to + 0.02, face, to + 0.05], FLOOR, OLD_LANDING);
    fill(s, Mat::Putty, [face, edge, b1, w1], FLOOR + 1.52, OLD_LANDING);
    fill(s, Mat::Trim, [face, NOOK_DOOR.0[1], b1, w1], FLOOR, FLOOR + 1.52);
    // Joists under its half of the landing.
    for u in [0.35, 0.75] {
        fill(
            s,
            Mat::Stone,
            [u, edge, u + 0.05, v1],
            OLD_LANDING - 0.12,
            OLD_LANDING - 0.03,
        );
    }
    // The slanting strip on the wall, along the first flight behind it.
    bar(
        s,
        Mat::Putty,
        spot(b1 + 0.01, w1, FLOOR + 1.33),
        spot(1.76, w1, FLOOR + 0.88),
        0.03,
        0.05,
    );
    // The slope under the second flight, and the flat ceiling of narrow boards by the door.
    slab(
        s,
        Mat::Putty,
        &[
            [face, foot],
            [SLOPE_END, BATHROOM_CEILING],
            [SLOPE_END, BATHROOM_CEILING + 0.01],
            [face, foot + 0.01],
        ],
        w0,
        w1,
    );
    fill(
        s,
        Mat::Trim,
        [SLOPE_END - 0.03, w0, 2.68, w1],
        BATHROOM_CEILING,
        BATHROOM_CEILING + 0.03,
    );
    for i in 1..14 {
        let v = w0 + 0.09 * i as f32;
        fill(
            s,
            Mat::Stone,
            [SLOPE_END, v - 0.004, 2.68, v + 0.004],
            BATHROOM_CEILING - 0.003,
            BATHROOM_CEILING,
        );
    }
    // The basin on its cabinet, the mirror over it, and a rail for towels.
    let [c0, d0, c1, d1] = CABINET;
    let middle = (c0 + c1) / 2.0;
    fill(
        s,
        Mat::Trim,
        [c0 + 0.02, d0 + 0.02, c1 - 0.02, d1],
        FLOOR + 0.05,
        FLOOR + 0.82,
    );
    for (a, b) in [(c0 + 0.05, middle - 0.01), (middle + 0.01, c1 - 0.05)] {
        fill(s, Mat::Stone, [a, d0 + 0.01, b, d0 + 0.02], FLOOR + 0.1, FLOOR + 0.6);
    }
    fill(
        s,
        Mat::Stone,
        [c0 + 0.05, d0 + 0.01, c1 - 0.05, d0 + 0.02],
        FLOOR + 0.64,
        FLOOR + 0.79,
    );
    fill(s, Mat::WhiteCar, CABINET, FLOOR + 0.82, FLOOR + 0.86);
    fill(
        s,
        Mat::Cream,
        [c0 + 0.13, d0 + 0.07, c1 - 0.13, d1 - 0.1],
        FLOOR + 0.86,
        FLOOR + 0.863,
    );
    fill(
        s,
        Mat::Steel,
        [middle - 0.015, d1 - 0.17, middle + 0.015, d1 - 0.05],
        FLOOR + 0.93,
        FLOOR + 0.95,
    );
    fill(
        s,
        Mat::Steel,
        [middle - 0.08, d1 - 0.08, middle + 0.08, d1 - 0.04],
        FLOOR + 0.86,
        FLOOR + 0.94,
    );
    fill(
        s,
        Mat::Trim,
        [c0 + 0.02, d1 - 0.05, c1 - 0.02, d1],
        FLOOR + 1.12,
        FLOOR + 1.84,
    );
    fill(
        s,
        Mat::SilverCar,
        [c0 + 0.1, d1 - 0.054, c1 - 0.1, d1 - 0.05],
        FLOOR + 1.2,
        FLOOR + 1.76,
    );
    fill(
        s,
        Mat::Steel,
        [b1 + 0.05, d1 - 0.07, c0 - 0.06, d1 - 0.055],
        FLOOR + 1.53,
        FLOOR + 1.545,
    );
    // The fire extinguisher by the pantry.
    s.mat(Mat::RedCloth)
        .block(spot(1.84, 14.8, FLOOR + 1.2), flat(ACROSS), Vec3::new(0.12, 0.4, 0.12));
    s.mat(Mat::Rubber)
        .block(spot(1.84, 14.8, FLOOR + 1.44), flat(ACROSS), Vec3::new(0.05, 0.08, 0.1));
}

/// A wall that runs askew, with the frame of its door.
fn slanted(s: &mut Scene, slant: &Slant) {
    let (along, _) = slant.axes();
    let mut block = |mat: Mat, a: f32, b: f32, d0: f32, d1: f32, y0: f32, y1: f32| {
        let [u, v] = slant.at((a + b) / 2.0, (d0 + d1) / 2.0);
        s.mat(mat).block(
            spot(u, v, UPSTAIRS + (y0 + y1) / 2.0),
            flat(way(along.into())),
            Vec3::new(b - a, y1 - y0, (d1 - d0).abs()),
        );
    };
    let (half, length) = (INNER / 2.0, slant.length());
    let high = UPPER_CEILING - UPSTAIRS;
    for (a, b, y0, y1) in slant.pieces() {
        // The ends reach into the walls that they meet.
        let (a, b) = (if a == 0.0 { -0.03 } else { a }, if b == length { b + 0.03 } else { b });
        for (mat, side) in slant.sides.into_iter().zip([1.0, -1.0]) {
            block(mat, a, b, 0.0, half * side, y0, y1);
            if y0 == 0.0 {
                block(Mat::Trim, a, b, half * side, (half + 0.025) * side, 0.0, 0.2);
            }
            block(Mat::Trim, a, b, half * side, (half + 0.05) * side, high - 0.13, high);
        }
    }
    if slant.door.is_some() {
        let (a, b) = ((length - SLANT_DOOR) / 2.0, (length + SLANT_DOOR) / 2.0);
        for (a, b) in [(a - 0.11, a + 0.02), (b - 0.02, b + 0.11)] {
            block(Mat::Trim, a, b, -half - 0.03, half + 0.03, 0.0, 2.12);
        }
        block(Mat::Trim, a - 0.14, b + 0.14, -half - 0.045, half + 0.045, 2.08, 2.26);
        block(Mat::Trim, a - 0.18, b + 0.18, -half - 0.08, half + 0.08, 2.26, 2.3);
        block(Mat::OakFloor, a, b, -half - 0.03, half + 0.03, -0.05, 0.008);
    }
}

/// What stands in the rooms upstairs.
fn upstairs(s: &mut Scene) {
    let mut part = |mat: Mat, plan: [f32; 4], y0: f32, y1: f32| fill(s, mat, plan, UPSTAIRS + y0, UPSTAIRS + y1);
    // White mantels: a flat one behind the bed, and one on the chimney breast.
    part(Mat::Sunny, BREAST, 0.0, UPPER_CEILING - UPSTAIRS);
    part(
        Mat::Trim,
        [BREAST[0] - 0.05, BREAST[1] - 0.05, BREAST[2], BREAST[3] + 0.05],
        UPPER_CEILING - UPSTAIRS - 0.13,
        UPPER_CEILING - UPSTAIRS,
    );
    for (face, out, v0, v1) in [(OUTER, 1.0, 2.95, 3.85), (BREAST[0], -1.0, BREAST[1], BREAST[3])] {
        let mut front = |mat: Mat, a: f32, b: f32, deep: f32, y0: f32, y1: f32| {
            let edge = face + out * deep;
            part(mat, [face.min(edge), a, face.max(edge), b], y0, y1);
        };
        front(Mat::Rubber, v0 + 0.17, v1 - 0.17, 0.02, 0.0, 0.85);
        front(Mat::Trim, v0, v0 + 0.17, 0.07, 0.0, 1.05);
        front(Mat::Trim, v1 - 0.17, v1, 0.07, 0.0, 1.05);
        front(Mat::Trim, v0, v1, 0.07, 0.85, 1.12);
        front(Mat::Trim, v0 - 0.06, v1 + 0.06, 0.18, 1.12, 1.17);
    }
    // The corners that stick out into the hall and the front bedroom have a bead on their lower part.
    for (u, v, mat) in [
        (3.43, 5.37, Mat::Butter),
        (4.33, 6.27, Mat::Butter),
        (5.17, 3.63, Mat::Sunny),
    ] {
        part(mat, post(u, v, 0.05), 0.0, UPPER_CEILING - UPSTAIRS - 0.13);
        part(Mat::Trim, post(u, v, 0.06), 0.0, 1.35);
        part(Mat::Trim, post(u, v, 0.075), 1.25, 1.3);
    }
    // The small bedroom: a bed with a padded head, a worktable and a dresser.
    let [u0, v0, u1, v1] = BED;
    part(Mat::Charcoal, [u0, v0, u0 + 0.07, v1], 0.0, 1.05);
    part(Mat::Metal, [u0 + 0.07, v0, u1, v1], 0.25, 0.32);
    part(Mat::Trim, [u0 + 0.08, v0 + 0.03, u1 - 0.02, v1 - 0.03], 0.32, 0.55);
    part(Mat::Stone, [u0 + 0.15, v0 + 0.4, u0 + 0.5, v1 - 0.4], 0.55, 0.64);
    for (u, v) in [
        (u0 + 0.1, v0 + 0.05),
        (u1 - 0.05, v0 + 0.05),
        (u0 + 0.1, v1 - 0.05),
        (u1 - 0.05, v1 - 0.05),
    ] {
        part(Mat::Metal, post(u, v, 0.05), 0.0, 0.32);
    }
    let [u0, v0, u1, v1] = WORKTABLE;
    part(Mat::Slate, WORKTABLE, 0.72, 0.76);
    for (u, v) in [
        (u0 + 0.06, v0 + 0.06),
        (u1 - 0.06, v0 + 0.06),
        (u0 + 0.06, v1 - 0.06),
        (u1 - 0.06, v1 - 0.06),
    ] {
        part(Mat::Pine, post(u, v, 0.09), 0.0, 0.72);
    }
    let [u0, v0, u1, v1] = DRESSER;
    part(Mat::Lemon, DRESSER, 0.08, 0.78);
    part(Mat::Stone, [u0 - 0.02, v0, u1 + 0.02, v1 + 0.02], 0.78, 0.8);
    for i in 0..4 {
        let y = 0.12 + 0.165 * i as f32;
        part(Mat::Cream, [u0 + 0.04, v1, u1 - 0.04, v1 + 0.012], y, y + 0.14);
        for u in [u0 + 0.22, u1 - 0.22] {
            part(
                Mat::Gold,
                [u - 0.04, v1 + 0.012, u + 0.04, v1 + 0.03],
                y + 0.06,
                y + 0.08,
            );
        }
    }
    // The front bedroom: a dark loft bed with steps below the wide window, and an oak bed by the other one.
    let [u0, v0, u1, v1] = LOFT;
    for (u, v) in [
        (u0 + 0.04, v0 + 0.04),
        (u1 - 0.04, v0 + 0.04),
        (u0 + 0.04, v1 - 0.04),
        (u1 - 0.04, v1 - 0.04),
    ] {
        part(Mat::BlackCar, post(u, v, 0.08), 0.0, 1.6);
    }
    part(Mat::BlackCar, LOFT, 1.12, 1.22);
    part(Mat::Trim, [u0 + 0.08, v0 + 0.06, u1 - 0.08, v1 - 0.06], 1.22, 1.36);
    for y in [1.42, 1.55] {
        for v in [v0, v1 - 0.04] {
            part(Mat::BlackCar, [u0, v, u1, v + 0.04], y, y + 0.06);
        }
        part(Mat::BlackCar, [u0, v0, u0 + 0.04, v1], y, y + 0.06);
    }
    let [u0, v0, u1, v1] = LOFT_STEPS;
    for i in 0..4 {
        part(
            Mat::BlackCar,
            [u0, v0, u1, v1 - 0.25 * i as f32],
            0.3 * i as f32,
            0.3 * (i + 1) as f32 - 0.01,
        );
    }
    let [u0, v0, u1, v1] = OAK_BED;
    for (u, high) in [(u0, 0.75), (u1 - 0.06, 1.1)] {
        part(Mat::Bark, [u, v0, u + 0.06, v1], 0.05, high);
    }
    for v in [v0, v1 - 0.05] {
        part(Mat::Bark, [u0, v, u1, v + 0.05], 0.22, 0.42);
    }
    part(Mat::Navy, [u0 + 0.06, v0 + 0.05, u1 - 0.06, v1 - 0.05], 0.3, 0.6);
    // Shelves in the closet of the front bedroom, and a rail in the other.
    for i in 0..5 {
        let y = 0.45 + 0.38 * i as f32;
        part(Mat::Trim, [4.47, 2.17, 4.72, 3.55], y, y + 0.025);
    }
    part(Mat::Steel, [4.74, 0.4, 4.77, 2.03], 1.72, 1.75);
    part(Mat::Trim, [4.47, 0.4, 4.85, 2.03], 1.8, 1.825);
    // The filing cabinet by the stairs.
    let [u0, _, u1, v1] = FILES;
    part(Mat::Buff, FILES, 0.0, 1.32);
    for i in 0..4 {
        let y = 0.04 + 0.32 * i as f32;
        part(Mat::Cream, [u0 + 0.02, v1, u1 - 0.02, v1 + 0.012], y, y + 0.3);
        part(
            Mat::Steel,
            [(u0 + u1) / 2.0 - 0.07, v1 + 0.012, (u0 + u1) / 2.0 + 0.07, v1 + 0.035],
            y + 0.15,
            y + 0.17,
        );
    }
    // The closet beside the hall has a rack of steel shelves.
    let [u0, v0, u1, v1] = RACK;
    for (u, v) in [(u0, v0), (u1 - 0.03, v0), (u0, v1 - 0.03), (u1 - 0.03, v1 - 0.03)] {
        part(Mat::Steel, [u, v, u + 0.03, v + 0.03], 0.0, 1.6);
    }
    for i in 0..4 {
        part(Mat::Stone, RACK, 0.15 + 0.47 * i as f32, 0.18 + 0.47 * i as f32);
    }
    // The bathroom: white tiles, and a tub on feet below the window.
    part(Mat::Trim, [OUTER, 9.62, 2.78, 12.13], 0.0, 0.006);
    for i in 1..8 {
        part(
            Mat::PaintGrey,
            [OUTER + 0.33 * i as f32, 9.62, OUTER + 0.33 * i as f32 + 0.006, 12.13],
            0.006,
            0.007,
        );
        part(
            Mat::PaintGrey,
            [OUTER, 9.62 + 0.33 * i as f32, 2.78, 9.62 + 0.33 * i as f32 + 0.006],
            0.006,
            0.007,
        );
    }
    let [u0, v0, u1, v1] = TUB;
    part(Mat::WhiteCar, [u0 + 0.06, v0 + 0.08, u1 - 0.06, v1 - 0.08], 0.14, 0.24);
    for plan in [
        [u0, v0, u0 + 0.06, v1],
        [u1 - 0.06, v0, u1, v1],
        [u0, v0, u1, v0 + 0.06],
        [u0, v1 - 0.06, u1, v1],
    ] {
        part(Mat::WhiteCar, plan, 0.2, 0.6);
    }
    for (u, v) in [
        (u0 + 0.12, v0 + 0.2),
        (u1 - 0.12, v0 + 0.2),
        (u0 + 0.12, v1 - 0.2),
        (u1 - 0.12, v1 - 0.2),
    ] {
        part(Mat::Steel, post(u, v, 0.07), 0.0, 0.2);
    }
    // The hatch to the attic, with its cord.
    let high = UPPER_CEILING - UPSTAIRS;
    part(Mat::Stone, [3.25, 8.5, 4.0, 9.9], high - 0.03, high);
    part(Mat::Trim, [3.33, 8.58, 3.92, 9.82], high - 0.04, high - 0.03);
    part(Mat::Stone, [3.62, 9.7, 3.625, 9.705], high - 0.9, high - 0.04);
    // A narrow door that stays shut, between the bathroom and the end of the hall.
    panelled_door(s, [2.92, 11.6], [0.0, 1.0], [1.0, 0.0], 0.42, UPSTAIRS);
}

/// Doors of cupboards along a face at `v` or `u`: raised panels, each with a knob.
fn cupboards(s: &mut Scene, plan: [f32; 4], (y0, y1): (f32, f32), out: [f32; 2], count: usize) {
    fill(s, Mat::BlackCar, plan, FLOOR + y0, FLOOR + y1);
    let [u0, v0, u1, v1] = plan;
    for i in 0..count {
        let share = |at: f32| (i as f32 + at) / count as f32;
        let (a, b) = (share(0.0), share(1.0));
        let front = if out[0] != 0.0 {
            [u1, v0 + (v1 - v0) * a + 0.03, u1 + 0.02, v0 + (v1 - v0) * b - 0.03]
        } else if out[1] > 0.0 {
            [u0 + (u1 - u0) * a + 0.03, v1, u0 + (u1 - u0) * b - 0.03, v1 + 0.02]
        } else {
            [u0 + (u1 - u0) * a + 0.03, v0 - 0.02, u0 + (u1 - u0) * b - 0.03, v0]
        };
        fill(s, Mat::Charcoal, front, FLOOR + y0 + 0.04, FLOOR + y1 - 0.04);
        let knob = [
            (front[0] + front[2]) / 2.0 + out[0] * 0.02,
            (front[1] + front[3]) / 2.0 + out[1] * 0.02,
        ];
        fill(
            s,
            Mat::Steel,
            post(knob[0], knob[1], 0.03),
            FLOOR + (y0 + y1) / 2.0 - 0.015,
            FLOOR + (y0 + y1) / 2.0 + 0.015,
        );
    }
}

fn kitchen_fittings(s: &mut Scene) {
    let (east, street, yard) = (TO_669, STREET, YARD_SIDE);
    for (plan, out, count) in COUNTERS
        .into_iter()
        .zip([east, yard, street])
        .zip([6, 2, 1])
        .map(|((plan, out), count)| (plan, out, count))
    {
        cupboards(s, plan, (0.08, 0.88), out, count);
        fill(s, Mat::Trim, plan, FLOOR + 0.88, FLOOR + 0.92);
    }
    // On the wall towards 645: the sink under the window, the dishwasher, and the stove with a microwave over it.
    fill(s, Mat::Steel, [0.3, 17.25, 0.7, 17.95], FLOOR + 0.92, FLOOR + 0.925);
    fill(s, Mat::Steel, post(0.27, 17.6, 0.03), FLOOR + 0.92, FLOOR + 1.2);
    fill(s, Mat::SilverCar, [0.8, 18.05, 0.85, 18.65], FLOOR + 0.1, FLOOR + 0.87);
    fill(s, Mat::SilverCar, [0.25, 18.7, 0.86, 19.46], FLOOR + 0.05, FLOOR + 0.93);
    fill(s, Mat::BlackCar, [0.3, 18.74, 0.8, 19.42], FLOOR + 0.93, FLOOR + 0.95);
    fill(s, Mat::BlackCar, [0.86, 18.8, 0.87, 19.36], FLOOR + 0.3, FLOOR + 0.68);
    fill(s, Mat::Steel, [0.88, 18.78, 0.91, 19.38], FLOOR + 0.74, FLOOR + 0.77);
    fill(s, Mat::SilverCar, [0.2, 18.7, 0.6, 19.46], FLOOR + 1.45, FLOOR + 1.85);
    fill(s, Mat::BlackCar, [0.6, 18.76, 0.61, 19.25], FLOOR + 1.5, FLOOR + 1.8);
    cupboards(s, [0.2, 18.2, 0.54, 18.7], (1.45, 2.35), east, 1);
    cupboards(s, [0.2, 18.7, 0.54, 19.46], (1.86, 2.35), east, 2);
    cupboards(s, [0.2, 19.46, 0.54, 20.2], (1.45, 2.35), east, 1);
    cupboards(s, [0.54, 19.86, 1.2, 20.2], (1.45, 2.35), street, 2);
    // The tall cupboard in front of the chimney.
    cupboards(s, CUPBOARD, (0.08, 1.05), street, 2);
    cupboards(s, CUPBOARD, (1.05, 2.4), street, 2);
    fill(s, Mat::Butter, [1.25, 19.95, 1.95, 20.2], FLOOR + 2.4, KITCHEN_CEILING);
    // The fridge between its black sides, and the cupboard over it.
    let [u0, v0, u1, v1] = FRIDGE;
    fill(s, Mat::BlackCar, [u1 - 0.04, v0, u1, v1 - 0.05], FLOOR, FLOOR + 2.35);
    fill(
        s,
        Mat::SilverCar,
        [u0 + 0.03, v0, u1 - 0.05, v1],
        FLOOR + 0.03,
        FLOOR + 1.78,
    );
    let middle = (u0 + u1) / 2.0;
    fill(
        s,
        Mat::Rubber,
        [middle - 0.005, v1, middle + 0.005, v1 + 0.004],
        FLOOR + 0.7,
        FLOOR + 1.77,
    );
    fill(
        s,
        Mat::Rubber,
        [u0 + 0.03, v1, u1 - 0.05, v1 + 0.004],
        FLOOR + 0.69,
        FLOOR + 0.7,
    );
    for u in [middle - 0.05, middle + 0.05] {
        fill(
            s,
            Mat::Steel,
            [u - 0.015, v1 + 0.03, u + 0.015, v1 + 0.06],
            FLOOR + 0.8,
            FLOOR + 1.6,
        );
    }
    cupboards(s, [u0, v0, u1 - 0.04, v1 - 0.1], (1.82, 2.35), yard, 2);
    // The pantry's shelves.
    for i in 0..6 {
        fill(
            s,
            Mat::Trim,
            SHELVES,
            FLOOR + 0.35 + 0.36 * i as f32,
            FLOOR + 0.38 + 0.36 * i as f32,
        );
    }
    fill(s, Mat::Trim, PANTRY_COUNTER, FLOOR + 0.86, FLOOR + 0.9);
    fill(s, Mat::Trim, PANTRY_COUNTER, FLOOR + 0.5, FLOOR + 0.53);
}

/// The office under the kitchen: a desk with two screens, a chair, and a bookcase.
fn office(s: &mut Scene) {
    let [u0, v0, u1, v1] = OFFICE_PLAN;
    fill(s, Mat::Concrete, [u0, v0, u1, v1], OFFICE - 0.2, OFFICE);
    fill(s, Mat::Trim, [u0, v0, u1, v1], OFFICE_CEILING, OFFICE_CEILING + 0.018);
    let mut part = |mat: Mat, [u0, v0, u1, v1]: [f32; 4], y0: f32, y1: f32| {
        fill(s, mat, [u0, v0, u1, v1], OFFICE + y0, OFFICE + y1)
    };
    let [u0, v0, u1, v1] = DESK;
    part(Mat::Pine, DESK, 0.71, 0.75);
    for v in [v0 + 0.04, v1 - 0.04] {
        part(Mat::Charcoal, [u0 + 0.05, v - 0.02, u1 - 0.05, v + 0.02], 0.0, 0.71);
    }
    let middle = (v0 + v1) / 2.0;
    for v in [middle - 0.33, middle + 0.33] {
        part(Mat::Rubber, [u0 + 0.2, v - 0.3, u0 + 0.23, v + 0.3], 0.88, 1.24);
        part(Mat::Navy, [u0 + 0.23, v - 0.285, u0 + 0.233, v + 0.285], 0.895, 1.225);
        part(Mat::Rubber, [u0 + 0.12, v - 0.1, u0 + 0.3, v + 0.1], 0.75, 0.765);
        part(Mat::Rubber, [u0 + 0.17, v - 0.02, u0 + 0.2, v + 0.02], 0.76, 1.0);
    }
    part(
        Mat::Rubber,
        [u1 - 0.26, middle - 0.22, u1 - 0.1, middle + 0.22],
        0.75,
        0.77,
    );
    // The chair stands half under the desk.
    let u = u1 + 0.02;
    part(Mat::Charcoal, post(u, middle, 0.48), 0.44, 0.52);
    part(
        Mat::Charcoal,
        [u + 0.2, middle - 0.22, u + 0.26, middle + 0.22],
        0.58,
        1.08,
    );
    part(
        Mat::Rubber,
        [u + 0.2, middle - 0.03, u + 0.23, middle + 0.03],
        0.46,
        0.6,
    );
    part(Mat::Rubber, post(u, middle, 0.06), 0.06, 0.44);
    part(
        Mat::Rubber,
        [u - 0.26, middle - 0.03, u + 0.26, middle + 0.03],
        0.02,
        0.06,
    );
    part(
        Mat::Rubber,
        [u - 0.03, middle - 0.26, u + 0.03, middle + 0.26],
        0.02,
        0.06,
    );
    let [u0, v0, u1, v1] = BOOKCASE;
    part(Mat::Bark, [u0, v1 - 0.02, u1, v1], 0.0, 1.8);
    for u in [u0, u1 - 0.03] {
        part(Mat::Bark, [u, v0, u + 0.03, v1], 0.0, 1.8);
    }
    let books = [Mat::Maroon, Mat::Navy, Mat::Olive, Mat::Buff, Mat::Teal, Mat::Charcoal];
    for shelf in 0..6 {
        let y = 0.05 + 0.345 * shelf as f32;
        part(Mat::Bark, [u0, v0, u1, v1], y, y + 0.025);
        for i in 0..if shelf < 5 { 31 } else { 0 } {
            let u = u0 + 0.06 + 0.055 * i as f32;
            let k = (i * 7 + shelf * 5) % 11;
            part(
                books[k % books.len()],
                [u, v0 + 0.06, u + 0.045, v1 - 0.03],
                y + 0.025,
                y + 0.2 + 0.008 * k as f32,
            );
        }
    }
}

/// A table with its top at the usual height. `edge` is how far its legs stand in.
fn table(s: &mut Scene, top: Mat, legs: Mat, [u0, v0, u1, v1]: [f32; 4], edge: f32) {
    fill(s, top, [u0, v0, u1, v1], FLOOR + 0.71, FLOOR + 0.76);
    for (u, v) in [
        (u0 + edge, v0 + edge),
        (u1 - edge, v0 + edge),
        (u0 + edge, v1 - edge),
        (u1 - edge, v1 - edge),
    ] {
        fill(s, legs, post(u, v, 0.08), FLOOR, FLOOR + 0.71);
    }
}

fn furniture(s: &mut Scene) {
    table(s, Mat::Pine, Mat::OakFloor, DINING_TABLE, 0.2);
    table(s, Mat::Pine, Mat::Trim, KITCHEN_TABLE, 0.08);
    // Chairs, pushed in under the dining table.
    let [u0, v0, u1, v1] = DINING_TABLE;
    for (u, v, back) in [
        (u0 + 0.12, v0 + 0.55, -1.0),
        (u0 + 0.12, v1 - 0.55, -1.0),
        (u1 - 0.12, v0 + 0.55, 1.0),
        (u1 - 0.12, v1 - 0.55, 1.0),
    ] {
        fill(s, Mat::OakFloor, post(u, v, 0.42), FLOOR + 0.43, FLOOR + 0.46);
        for (du, dv) in [(-0.18, -0.18), (0.18, -0.18), (-0.18, 0.18), (0.18, 0.18)] {
            let top = if du * back > 0.0 { 0.95 } else { 0.43 };
            fill(s, Mat::OakFloor, post(u + du, v + dv, 0.035), FLOOR, FLOOR + top);
        }
        for i in 0..4 {
            fill(
                s,
                Mat::OakFloor,
                post(u + 0.18 * back, v - 0.11 + 0.073 * i as f32, 0.018),
                FLOOR + 0.46,
                FLOOR + 0.9,
            );
        }
        fill(
            s,
            Mat::OakFloor,
            [u + 0.18 * back - 0.02, v - 0.21, u + 0.18 * back + 0.02, v + 0.21],
            FLOOR + 0.88,
            FLOOR + 0.97,
        );
    }
    piano(s);
    bench(s);
    // The washer and the dryer, under the laundry's window.
    let [u0, v0, u1, v1] = WASHERS;
    let middle = (v0 + v1) / 2.0;
    for (mat, a, b) in [(Mat::WhiteCar, v0, middle - 0.02), (Mat::Charcoal, middle + 0.02, v1)] {
        fill(s, mat, [u0, a, u1, b], FLOOR, FLOOR + 0.98);
        fill(
            s,
            Mat::BlackCar,
            [u0 - 0.012, a + 0.12, u0, b - 0.12],
            FLOOR + 0.25,
            FLOOR + 0.72,
        );
        fill(
            s,
            Mat::Steel,
            [u0 - 0.01, a + 0.05, u0, b - 0.05],
            FLOOR + 0.82,
            FLOOR + 0.93,
        );
    }
    // The bathroom's toilet.
    let [u0, v0, u1, v1] = TOILET;
    fill(s, Mat::WhiteCar, [u0, v0, u0 + 0.2, v1], FLOOR + 0.38, FLOOR + 0.78);
    fill(
        s,
        Mat::WhiteCar,
        [u0 + 0.2, v0 + 0.04, u1, v1 - 0.04],
        FLOOR + 0.32,
        FLOOR + 0.42,
    );
    fill(
        s,
        Mat::WhiteCar,
        [u0 + 0.12, v0 + 0.12, u1 - 0.2, v1 - 0.12],
        FLOOR,
        FLOOR + 0.32,
    );
}

/// A black upright piano with its back to the street.
fn piano(s: &mut Scene) {
    let [u0, v0, u1, v1] = PIANO;
    let mut part = |mat: Mat, a: f32, b: f32, v0: f32, v1: f32, y0: f32, y1: f32| {
        fill(s, mat, [a, v0, b, v1], FLOOR + y0, FLOOR + y1)
    };
    let body = v0 + 0.34;
    part(Mat::BlackCar, u0, u1, v0, body, 0.0, 1.22);
    part(Mat::BlackCar, u0 - 0.02, u1 + 0.02, v0, body + 0.03, 1.22, 1.25);
    // The key bed between its two cheeks, on legs.
    part(Mat::BlackCar, u0, u1, body, v1, 0.6, 0.7);
    for (a, b) in [(u0, u0 + 0.09), (u1 - 0.09, u1)] {
        part(Mat::BlackCar, a, b, body, v1, 0.7, 0.82);
        part(Mat::BlackCar, a, b, v1 - 0.1, v1, 0.0, 0.6);
        part(Mat::BlackCar, a, b, body, v1, 0.0, 0.07);
    }
    // 52 white keys, and black ones in twos and threes.
    let (from, key) = (u1 - 0.1, (u1 - u0 - 0.2) / 52.0);
    part(Mat::Trim, u0 + 0.1, u1 - 0.1, v1 - 0.17, v1 - 0.02, 0.7, 0.72);
    for i in 1..52 {
        let u = from - key * i as f32;
        part(Mat::Rubber, u - 0.001, u + 0.001, v1 - 0.17, v1 - 0.02, 0.72, 0.721);
        // The lowest key is an A.
        if [1, 3, 4, 6, 0].contains(&(i % 7)) {
            part(Mat::Rubber, u - 0.006, u + 0.006, v1 - 0.17, v1 - 0.075, 0.72, 0.732);
        }
    }
    part(Mat::BlackCar, u0 + 0.09, u1 - 0.09, body, v1 - 0.17, 0.7, 0.8);
    // The rest for the music, and the pedals.
    let middle = (u0 + u1) / 2.0;
    part(Mat::Charcoal, u0 + 0.12, u1 - 0.12, body, body + 0.012, 0.86, 1.16);
    part(
        Mat::Charcoal,
        middle - 0.35,
        middle + 0.35,
        body,
        body + 0.05,
        0.86,
        0.88,
    );
    part(Mat::Charcoal, u0 + 0.12, u1 - 0.12, body, body + 0.012, 0.12, 0.54);
    for i in -1..=1 {
        let u = middle + 0.08 * i as f32;
        part(Mat::Gold, u - 0.015, u + 0.015, body, body + 0.12, 0.04, 0.055);
    }
}

/// A dark wooden bench that looks to the front door.
fn bench(s: &mut Scene) {
    let [u0, v0, u1, v1] = BENCH;
    let mut part = |plan: [f32; 4], y0: f32, y1: f32| fill(s, Mat::Bark, plan, FLOOR + y0, FLOOR + y1);
    part([u0, v0, u1, v1], 0.42, 0.46);
    for u in [u0 + 0.05, u1 - 0.05] {
        part(post(u, v0 + 0.05, 0.05), 0.0, 0.66);
        part(post(u, v1 - 0.03, 0.05), 0.0, 0.86);
        part([u - 0.03, v0, u + 0.03, v1], 0.66, 0.69);
    }
    part([u0, v1 - 0.05, u1, v1], 0.8, 0.9);
    let count = 9;
    for i in 1..count {
        let u = u0 + 0.05 + (u1 - u0 - 0.1) * i as f32 / count as f32;
        part(post(u, v1 - 0.03, 0.022), 0.46, 0.8);
    }
}

fn lamp(s: &mut Scene, at: Vec3, kind: Lamp, drop: f32) {
    let below = |y: f32| at - Vec3::Y * y;
    let ring = |i: usize, n: usize| Quat::from_rotation_y(i as f32 * 2.0 * PI / n as f32) * Vec3::X;
    match kind {
        Lamp::Plain => {
            s.mat(Mat::SignGlow)
                .block(below(drop + 0.02), Vec3::X, Vec3::new(0.26, 0.12, 0.26));
            if (0.2..0.6).contains(&drop) {
                s.mat(Mat::Metal)
                    .block(below(drop / 2.0), Vec3::X, Vec3::new(0.02, drop, 0.02));
            }
        }
        Lamp::Fan => {
            let hub = drop - 0.25;
            s.mat(Mat::Gold)
                .block(below(hub / 2.0), Vec3::X, Vec3::new(0.03, hub, 0.03));
            s.mat(Mat::Gold).tuft(below(hub), Vec3::new(0.15, 0.09, 0.15));
            for i in 0..5 {
                let out = ring(i, 5);
                s.mat(Mat::OakFloor)
                    .block(below(hub) + out * 0.42, out, Vec3::new(0.56, 0.012, 0.14));
            }
            for i in 0..4 {
                s.mat(Mat::SignGlow)
                    .tuft(below(drop) + ring(i, 4) * 0.13, Vec3::splat(0.06));
            }
        }
        Lamp::Chandelier => {
            s.mat(Mat::Bark)
                .block(below(drop / 2.0), Vec3::X, Vec3::new(0.025, drop, 0.025));
            s.mat(Mat::SignGlow).tuft(below(drop), Vec3::new(0.17, 0.09, 0.17));
            for i in 0..5 {
                let out = ring(i, 5);
                s.mat(Mat::Bark)
                    .block(below(drop) + out * 0.2, out, Vec3::new(0.3, 0.025, 0.025));
                s.mat(Mat::SignGlow)
                    .tuft(below(drop - 0.13) + out * 0.35, Vec3::new(0.055, 0.09, 0.055));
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
