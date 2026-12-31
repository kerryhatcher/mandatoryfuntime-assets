// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The east end: the wide brick walk from Magnolia Street, the little pump house sunk in the slope, the pole with its
//! cabinets in a ring of boulders, and the way on to the long stair.

use super::{
    stonework::{STONES, boulder},
    *,
};
use crate::outdoors::rect;

/// The brick walk from Magnolia Street, and the narrow one to the round floor in the garden east of it.
pub const WALK: &[Vec2] = &[
    vec2(-796.0, 364.3),
    vec2(-795.0, 369.0),
    vec2(-793.5, 374.0),
    vec2(-792.2, 378.5),
    vec2(-790.8, 383.5),
    vec2(-789.6, 388.0),
    vec2(-788.6, 393.5),
];
pub const SIDE_WALK: &[Vec2] = &[
    vec2(-793.4, 370.0),
    vec2(-788.5, 368.9),
    vec2(-785.0, 367.6),
    vec2(-782.6, 367.7),
];
/// Circular brick surround ("round floor") and three-tiered stone fountain at the end of `SIDE_WALK`.
pub const GARDEN_PATIO_CENTER: Vec2 = vec2(-781.3, 367.8);
pub const GARDEN_PATIO_RADIUS: f32 = 1.85;
/// Rough stone steps descending ESE from `east::WALK` onto the terraced garden lawn (`[head, foot]`).
pub const GARDEN_STEPS: [Vec2; 2] = [vec2(-789.42, 383.12), vec2(-787.22, 382.52)];
const GARDEN_STEPS_WIDE: f32 = 1.15;
/// Low rubble stone bench along the south edge of the terraced garden lawn.
const GARDEN_BENCH: [Vec2; 2] = [vec2(-784.6, 381.4), vec2(-782.1, 381.8)];
/// Ground-level beveled stone-and-bronze memorial markers in the terraced garden: `(position, facing)`.
const GARDEN_MARKERS: [(Vec2, Vec2); 4] = [
    (vec2(-785.6, 368.5), vec2(-0.30, -0.95)),
    (vec2(-783.2, 372.0), vec2(-0.85, -0.52)),
    (vec2(-780.4, 375.0), vec2(-0.96, -0.28)),
    (vec2(-783.8, 378.2), vec2(-0.85, 0.52)),
];
/// From its end to the long stair, and along the wall between the two flights.
pub const TO_STAIR: &[Vec2] = &[
    vec2(-788.6, 393.5),
    vec2(-787.4, 397.0),
    vec2(-786.45, 399.5),
];
const BETWEEN: &[Vec2] = &[
    vec2(-785.35, 403.1),
    vec2(-783.8, 407.8),
    vec2(-781.82, 413.45),
];
pub const TOP_LANDING: &[Vec2] = &[vec2(-779.82, 420.75), vec2(-779.21, 423.0)];
const WIDE: f32 = 2.7;
/// Smoothstep blend distance outside `WALK`'s edges for the fitted render terrain.
const WALK_SHOULDER: f32 = 1.5;
/// Top reveal of the graded brick walk above the graded shoulder (matches layer-2 connecting paths).
const WALK_TOP_OFFSET: f32 = 0.018;
/// Skirt depth beneath the graded brick walk edges so no terrain seam can show.
const WALK_SKIRT: f32 = 0.15;

/// Smoothed longitudinal heights at each vertex of `WALK`.
/// `WALK[0]` averages across the entrance width to remove the 12 cm raw-grid dip at Magnolia Street;
/// `WALK[1..]` follow the centerline directly so `WALK[6]` meets `TO_STAIR[0]` flush.
fn walk_heights() -> Vec<f32> {
    let mut heights: Vec<f32> = WALK.iter().map(|&p| map::ground(p)).collect();
    let dir0 = (WALK[1] - WALK[0]).normalize();
    let across0 = dir0.perp() * (WIDE / 2.0);
    heights[0] =
        (map::ground(WALK[0] - across0) + heights[0] + map::ground(WALK[0] + across0)) / 3.0;
    heights
}

/// Mitered quads `[r0, r1, l1, l0]` along `WALK` paired with `[h0, h1]` station heights.
fn walk_quads() -> Vec<([Vec2; 4], [f32; 2])> {
    let heights = walk_heights();
    rough::ribbon(WALK, WIDE)
        .into_iter()
        .enumerate()
        .map(|(i, (_, plan))| {
            (
                [
                    Vec2::from(plan[0]),
                    Vec2::from(plan[1]),
                    Vec2::from(plan[2]),
                    Vec2::from(plan[3]),
                ],
                [heights[i], heights[i + 1]],
            )
        })
        .collect()
}

/// Outer boundary edges `(a, b, ha, hb)` of the `WALK` ribbon for exact shoulder distance queries.
fn walk_edges(quads: &[([Vec2; 4], [f32; 2])]) -> Vec<(Vec2, Vec2, f32, f32)> {
    let mut edges = Vec::with_capacity(quads.len() * 2 + 2);
    for (i, &([r0, r1, l1, l0], [h0, h1])) in quads.iter().enumerate() {
        edges.push((r0, r1, h0, h1));
        edges.push((l0, l1, h0, h1));
        if i == 0 {
            edges.push((r0, l0, h0, h0));
        }
        if i + 1 == quads.len() {
            edges.push((r1, l1, h1, h1));
        }
    }
    edges
}

fn smoothstep(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

type WalkGradeData = (
    Vec<([Vec2; 4], [f32; 2])>,
    Vec<(Vec2, Vec2, f32, f32)>,
    [f32; 4],
);

static WALK_GRADE: LazyLock<WalkGradeData> = LazyLock::new(|| {
    let quads = walk_quads();
    let edges = walk_edges(&quads);
    let mut bounds = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (a, b, _, _) in &edges {
        for p in [a, b] {
            bounds[0] = bounds[0].min(p.x - WALK_SHOULDER);
            bounds[1] = bounds[1].min(p.y - WALK_SHOULDER);
            bounds[2] = bounds[2].max(p.x + WALK_SHOULDER);
            bounds[3] = bounds[3].max(p.y + WALK_SHOULDER);
        }
    }
    (quads, edges, bounds)
});

/// Fitted ground height after leveling `WALK` crosswise and blending its `WALK_SHOULDER` shoulder.
/// Outside the shoulder this returns raw `map::ground(p)` unchanged.
pub fn graded_ground(p: Vec2) -> f32 {
    let raw = map::ground(p);
    let (quads, edges, bounds) = &*WALK_GRADE;
    if p.x < bounds[0] || p.y < bounds[1] || p.x > bounds[2] || p.y > bounds[3] {
        return raw;
    }
    for &([r0, r1, l1, l0], [h0, h1]) in quads {
        let poly = [r0.into(), r1.into(), l1.into(), l0.into()];
        if contains(&poly, p) {
            let n0 = (l0 - r0).normalize().perp();
            let n0 = if n0.dot(r1 - r0) >= 0.0 { n0 } else { -n0 };
            let n1 = (l1 - r1).normalize().perp();
            let n1 = if n1.dot(r0 - r1) >= 0.0 { n1 } else { -n1 };
            let d0 = (p - r0).dot(n0).max(0.0);
            let d1 = (p - r1).dot(n1).max(0.0);
            let t = if d0 + d1 > 1e-6 { d0 / (d0 + d1) } else { 0.0 };
            return h0 + (h1 - h0) * t;
        }
    }
    let mut best_d2 = f32::MAX;
    let mut best_y = raw;
    for &(a, b, ha, hb) in edges {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0);
        let q = a + ab * t;
        let d2 = p.distance_squared(q);
        if d2 < best_d2 {
            best_d2 = d2;
            best_y = ha + (hb - ha) * t;
        }
    }
    let dist = best_d2.sqrt();
    if dist >= WALK_SHOULDER {
        return raw;
    }
    let w = smoothstep(dist / WALK_SHOULDER);
    best_y + (raw - best_y) * w
}

/// Declarative grading specification exported to `geometry.json` so `tools/park.py` applies
/// the exact same shoulder blend to `terrain-surface.glb` and connecting draped paths.
pub fn grades() -> Vec<serde_json::Value> {
    let quads = walk_quads();
    let edges = walk_edges(&quads);
    let quad_json: Vec<serde_json::Value> = quads
        .iter()
        .map(|([r0, r1, l1, l0], [h0, h1])| {
            json!({
                "outline": [
                    [r0.x, r0.y],
                    [r1.x, r1.y],
                    [l1.x, l1.y],
                    [l0.x, l0.y]
                ],
                "heights": [h0, h1]
            })
        })
        .collect();
    let edge_json: Vec<[f32; 6]> = edges
        .into_iter()
        .map(|(a, b, ha, hb)| [a.x, a.y, b.x, b.y, ha, hb])
        .collect();
    vec![json!({
        "name": "east-walk",
        "shoulder": WALK_SHOULDER,
        "quads": quad_json,
        "edges": edge_json,
    })]
}

/// The pump house: its walls, the height of its roof, and of the ground before its door.
pub const HOUSE: [f32; 4] = [-796.4, 390.1, -793.0, 392.2];
const ROOF: f32 = 24.5;
const SILL: f32 = 22.75;
/// The bricks before its door, which are sunk a step.
const APRON: [f32; 4] = [-793.0, 390.45, -791.4, 391.85];

/// The street lamps along the pavement of the avenue: a globe like an acorn on a fluted post.
const LAMPS: [Vec2; 2] = [vec2(-796.5, 422.3), vec2(-822.8, 426.6)];
const POLE: Vec2 = vec2(-794.6, 395.4);
/// The clipped shrubs in a row along the walk, and how large.
const ROW: [(Vec2, f32); 7] = [
    (vec2(-793.4, 366.1), 0.5),
    (vec2(-792.8, 367.2), 0.5),
    (vec2(-792.7, 368.3), 0.42),
    (vec2(-792.6, 369.3), 0.42),
    (vec2(-792.2, 371.1), 0.45),
    (vec2(-792.5, 372.2), 0.6),
    (vec2(-790.0, 377.6), 1.1),
];
/// The black fence by the garden, down from the walk.
const FENCE: &[Vec2] = &[
    vec2(-788.2, 385.0),
    vec2(-787.4, 389.0),
    vec2(-784.4, 392.6),
    vec2(-782.6, 397.4),
];

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let [a0, b0, a1, b1] = APRON;
    let mut cuts = vec![(wound(rect([a0 - 0.15, b0, a1, b1])), SILL)];
    for ([r0, r1, l1, l0], [h0, h1]) in walk_quads() {
        cuts.push((
            wound(vec![r0.into(), r1.into(), l1.into(), l0.into()]),
            h0.min(h1) - 0.4,
        ));
    }
    // Cut terrain under the garden stone steps while staying clear of `WALK`'s brick ribbon.
    let [head, foot] = GARDEN_STEPS;
    let step_dir = (foot - head).normalize();
    cuts.push((
        wound(Model::band(
            head + step_dir * 0.06,
            foot,
            GARDEN_STEPS_WIDE + 0.16,
        )),
        graded_ground(foot) - 0.35,
    ));
    cuts
}

/// Whether `p` falls inside the pump house or its sunken entry well and surrounding walls.
pub fn on_house(p: Vec2) -> bool {
    let [hx0, hz0, hx1, hz1] = HOUSE;
    let [a0, b0, a1, b1] = APRON;
    (p.x >= hx0 - 0.08 && p.x <= hx1 && p.y >= hz0 - 0.08 && p.y <= hz1 + 0.08)
        || (p.x >= a0 && p.x <= a1 + 0.14 && p.y >= b0 - 0.14 && p.y <= b1 + 0.14)
}

/// Whether `p` falls on the east terraced garden patio, fountain, stone steps, bench, or memorial markers.
pub fn on_garden_feature(p: Vec2) -> bool {
    p.distance(GARDEN_PATIO_CENTER) < GARDEN_PATIO_RADIUS + 0.2
        || map::distance_to_line(p, GARDEN_STEPS[0], GARDEN_STEPS[1])
            < GARDEN_STEPS_WIDE / 2.0 + 0.45
        || map::distance_to_line(p, GARDEN_BENCH[0], GARDEN_BENCH[1]) < 0.55
        || GARDEN_MARKERS.iter().any(|(at, _)| p.distance(*at) < 0.55)
}

pub fn build(m: &mut Model) {
    let [x0, z0, x1, z1] = HOUSE;
    m.show(Mat::RealRubble, rect(HOUSE), SILL - 0.6, ROOF - 0.2);
    // The thick slab of the roof stands out all round, with earth on it.
    m.show(
        Mat::RealConcrete,
        rect([x0 - 0.22, z0 - 0.22, x1 + 0.28, z1 + 0.22]),
        ROOF - 0.2,
        ROOF,
    );
    m.show(
        Mat::RealLitter,
        rect([x0, z0, x1 - 0.2, z1]),
        ROOF,
        ROOF + 0.05,
    );
    // The door of boards, in a frame.
    let middle = (z0 + z1) / 2.0;
    m.show(
        Mat::BrownShingle,
        rect([x1, middle - 0.55, x1 + 0.05, middle + 0.55]),
        SILL,
        ROOF - 0.26,
    );
    m.show(
        Mat::OakFloor,
        rect([x1 + 0.05, middle - 0.46, x1 + 0.08, middle + 0.46]),
        SILL + 0.03,
        ROOF - 0.34,
    );
    m.floor(rect(APRON), SILL, 0.1, Mat::RealPaving, Mat::RealPaving);
    let [a0, b0, a1, b1] = APRON;
    for b in [b0, b1] {
        m.show(
            Mat::RealRubble,
            rect([a0, b - 0.12, a1, b + 0.12]),
            SILL - 0.4,
            graded_ground(vec2(a0, b)).max(graded_ground(vec2(a1, b))) + 0.1,
        );
    }
    m.show(
        Mat::RedBrick,
        rect([a1 - 0.02, b0, a1 + 0.12, b1]),
        SILL - 0.3,
        graded_ground(vec2(a1, middle)) + 0.03,
    );

    m.group("east-paths");
    build_walk(m);
    m.group("east-garden-steps");
    build_garden_steps(m);
    m.group("east-garden-bench");
    build_garden_bench(m);
    m.group("garden-fountain");
    build_garden_fountain(m);
}

/// Five rough stone steps descending from `east::WALK` to the terraced garden, between low rubble cheek walls.
fn build_garden_steps(m: &mut Model) {
    let [head, foot] = GARDEN_STEPS;
    let along = (foot - head).normalize();
    let side = along.perp();
    let top_y = graded_ground(head) + WALK_TOP_OFFSET;
    let foot_y = graded_ground(foot);
    const TREADS: usize = 5;
    for i in 0..TREADS {
        let t0 = i as f32 / TREADS as f32;
        let t1 = (i + 1) as f32 / TREADS as f32;
        // Tuck the top tread slightly back under `WALK`'s east edge skirt so no seam can show.
        let back = if i == 0 {
            head - along * 0.08
        } else {
            head.lerp(foot, t0) - along * 0.02
        };
        let front = head.lerp(foot, t1);
        let tread_y = top_y - (top_y - foot_y) * ((i as f32 + 0.65) / TREADS as f32);
        let low = foot_y - 0.55;
        m.show(
            Mat::RealGranite,
            Model::band(back, front, GARDEN_STEPS_WIDE),
            low,
            tread_y,
        );
    }
    // Two low rubble stone cheek walls flanking the flight.
    for sign in [-1.0_f32, 1.0] {
        let offset = side * sign * (GARDEN_STEPS_WIDE / 2.0 + 0.14);
        let wall_head = head - along * 0.06 + offset;
        let wall_foot = foot + along * 0.06 + offset;
        for i in 0..TREADS {
            let t0 = i as f32 / TREADS as f32;
            let t1 = (i + 1) as f32 / TREADS as f32;
            let a = wall_head.lerp(wall_foot, t0);
            let b = wall_head.lerp(wall_foot, t1);
            let wall_top =
                top_y + 0.28 - (top_y - foot_y + 0.06) * ((i as f32 + 0.5) / TREADS as f32);
            let wall_low = graded_ground(a).min(graded_ground(b)).min(foot_y) - 0.55;
            m.show(Mat::RealRubble, Model::band(a, b, 0.24), wall_low, wall_top);
        }
    }
}

/// Solid rubble masonry base of the low stone bench on the south edge of the terraced garden.
fn build_garden_bench(m: &mut Model) {
    let [a, b] = GARDEN_BENCH;
    let y_seat = graded_ground(a).max(graded_ground(b)) + 0.42;
    let y_low = graded_ground(a).min(graded_ground(b)) - 0.30;
    m.solid(
        Mat::RealRubble,
        Model::band(a, b, 0.50),
        y_low,
        y_seat - 0.08,
    );
}

/// Circular rubble curb and basin floor of the three-tiered garden fountain on the round brick patio.
fn build_garden_fountain(m: &mut Model) {
    let c = GARDEN_PATIO_CENTER;
    let base = graded_ground(c) + WALK_TOP_OFFSET;
    let mut low = base;
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        low = low.min(graded_ground(c + Vec2::from_angle(a) * 0.96));
    }
    low -= 0.16;
    const SEGS: usize = 16;
    let ring_pt = |i: usize, r: f32| -> [f32; 2] {
        let a = i as f32 * std::f32::consts::TAU / SEGS as f32;
        (c + Vec2::from_angle(a) * r).into()
    };
    let floor_plan: Vec<[f32; 2]> = (0..SEGS).map(|i| ring_pt(i, 0.80)).collect();
    m.show(Mat::RealConcrete, floor_plan, low, base + 0.05);
    for i in 0..SEGS {
        let j = (i + 1) % SEGS;
        let seg_plan = vec![
            ring_pt(i, 0.76),
            ring_pt(i, 0.94),
            ring_pt(j, 0.94),
            ring_pt(j, 0.76),
        ];
        m.show(Mat::RealRubble, seg_plan, low, base + 0.26);
    }
}

/// Build `WALK` as a flat-across subdivided 3D brick ribbon with solid edge skirts so it has zero
/// cross-slope or 1 m grid lumpiness and seals cleanly into the graded terrain shoulder.
fn build_walk(m: &mut Model) {
    let quads = walk_quads();
    let last_seg = quads.len().saturating_sub(1);
    for (seg, ([r0, r1, l1, l0], [h0, h1])) in quads.into_iter().enumerate() {
        let along = (WALK[seg + 1] - WALK[seg]).normalize();
        let len = WALK[seg].distance(WALK[seg + 1]);
        let strips = (len / 0.5).ceil().max(1.0) as usize;
        let top0 = h0 + WALK_TOP_OFFSET;
        let top1 = h1 + WALK_TOP_OFFSET;
        m.real(Mat::RealPaving, PLAIN, along, |batch| {
            let p3 = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
            let skirt = |batch: &mut Batch, a: Vec2, b: Vec2, ya: f32, yb: f32, outward: Vec2| {
                let n = Vec3::new(outward.x, 0.0, outward.y).normalize_or(Vec3::X);
                batch.quad(
                    [
                        p3(a, ya),
                        p3(b, yb),
                        p3(b, yb - WALK_SKIRT),
                        p3(a, ya - WALK_SKIRT),
                    ],
                    n,
                );
            };
            for k in 0..strips {
                let t0 = k as f32 / strips as f32;
                let t1 = (k + 1) as f32 / strips as f32;
                let (ra, rb) = (r0.lerp(r1, t0), r0.lerp(r1, t1));
                let (la, lb) = (l0.lerp(l1, t0), l0.lerp(l1, t1));
                let (ya, yb) = (top0 + (top1 - top0) * t0, top0 + (top1 - top0) * t1);
                let (va, vb, vc, vd) = (p3(ra, ya), p3(rb, yb), p3(lb, yb), p3(la, ya));
                let mut n_top = (vb - va).cross(vd - va).normalize_or(Vec3::Y);
                if n_top.y < 0.0 {
                    n_top = -n_top;
                }
                batch.triangle([va, vb, vc], n_top);
                batch.triangle([va, vc, vd], n_top);
                let right_dir = (rb - ra).normalize_or(along);
                let right_out = {
                    let p = right_dir.perp();
                    if p.dot(ra - la) >= 0.0 { p } else { -p }
                };
                skirt(batch, ra, rb, ya, yb, right_out);
                let left_dir = (lb - la).normalize_or(along);
                let left_out = {
                    let p = left_dir.perp();
                    if p.dot(la - ra) >= 0.0 { p } else { -p }
                };
                skirt(batch, lb, la, yb, ya, left_out);
                if seg == 0 && k == 0 {
                    let start_out = -along;
                    skirt(batch, la, ra, ya, ya, start_out);
                }
                if seg == last_seg && k + 1 == strips {
                    let end_out = along;
                    skirt(batch, rb, lb, yb, yb, end_out);
                }
            }
        });
    }
}

/// From the last tread to the avenue, flush with the side of the sign wall (7102 and 7103).
pub const LANDING: &[[f32; 2]] = &[
    [-782.55, 420.65],
    [-780.84, 420.48],
    [-780.84, 422.6],
    [-780.5, 422.6],
    [-780.5, 423.45],
    [-783.0, 423.6],
];
pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RealLanding, LANDING, 3);
    s.real(Mat::RealLanding, [0.94, 1.0, 1.06], Vec2::Y, |_| {});
    for z in [421.36, 422.18] {
        s.lay_path(
            tile,
            Mat::Charcoal,
            &[
                vec2(-782.54 - (z - 420.65) * 0.15, z + 0.04),
                vec2(-780.87, z),
            ],
            0.012,
            4,
        );
    }

    s.lay_real(tile, Mat::RealPaving, PLAIN, SIDE_WALK, 0.95, 2);
    let patio_way = (SIDE_WALK[SIDE_WALK.len() - 1] - SIDE_WALK[SIDE_WALK.len() - 2]).normalize();
    let patio: Vec<[f32; 2]> = (0..24)
        .map(|i| {
            let a = i as f32 * std::f32::consts::TAU / 24.0;
            (GARDEN_PATIO_CENTER + Vec2::from_angle(a) * GARDEN_PATIO_RADIUS).into()
        })
        .collect();
    s.lay(tile, Mat::RealPaving, &patio, 2);
    s.real(Mat::RealPaving, PLAIN, patio_way, |_| {});
    s.lay_real(
        tile,
        Mat::RealPaving,
        PLAIN,
        &[vec2(-789.2, 391.1), vec2(-791.3, 391.15)],
        1.3,
        2,
    );
    s.lay_real(tile, Mat::RealConcrete, PLAIN, TO_STAIR, 1.5, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, BETWEEN, 1.5, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, TOP_LANDING, 1.72, 2);
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = HOUSE;
    // Stones in the front and in the sides, as far as the slope leaves them free.
    for (a, b, out) in [
        (vec2(x1, z0), vec2(x1, z1), Vec2::X),
        (vec2(x0, z0), vec2(x1, z0), Vec2::NEG_Y),
        (vec2(x1, z1), vec2(x0, z1), Vec2::Y),
    ] {
        let count = (a.distance(b) / 0.38) as usize;
        for (i, row) in (0..count).flat_map(|i| (0..6).map(move |row| (i, row))) {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            let y = SILL + 0.12 + row as f32 * 0.27;
            let door = out == Vec2::X && (p.y - (z0 + z1) / 2.0).abs() < 0.72;
            if door || y < map::ground(p + out * 0.3) - 0.1 && out != Vec2::X {
                continue;
            }
            let rgb = STONES[(s.random() * 5.0) as usize % 5];
            let size = Vec3::new(0.3 + 0.08 * s.random(), 0.2 + 0.06 * s.random(), 0.12);
            s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
                batch.block(Vec3::new(p.x, y, p.y), Vec3::new(-out.y, 0.0, out.x), size)
            });
        }
    }
    for i in 0..9 {
        let p = vec2(
            x0 + 0.4 + (i % 3) as f32 * 1.05,
            z0 + 0.35 + (i / 3) as f32 * 0.7,
        );
        let size = 0.36 + 0.16 * s.random();
        s.mat(if i % 4 == 0 {
            Mat::FreshLeaf
        } else {
            Mat::DarkLeaf
        })
        .tuft(
            Vec3::new(p.x, ROOF + 0.05 + size * 0.6, p.y),
            Vec3::new(size * 1.25, size * 0.8, size * 1.25),
        );
    }
    s.group("east-hedge");
    // The shrub that the photo from above shows behind it, plus the clipped shrub at the head of the garden steps.
    for (at, size) in [
        (vec2(-798.4, 390.3), 1.35),
        (vec2(-797.8, 392.4), 1.1),
        (vec2(-789.3, 381.9), 0.42),
    ]
    .into_iter()
    .chain(ROW)
    {
        outdoors::shrub(s, at, size, Mat::DarkLeaf);
    }

    s.group("east-garden-steps");
    draw_garden_steps(s);
    s.group("east-garden-bench");
    draw_garden_bench(s);
    s.group("garden-fountain");
    draw_garden_fountain(s);
    s.group("east-garden-markers");
    draw_garden_markers(s);

    s.group("utility-pole");
    shared::utilities::boxes::paired(s, POLE);
    for i in 0..11 {
        let turn = Vec2::from_angle(i as f32 * 0.571 + 0.2) * (1.25 + 0.35 * s.random());
        let size = 0.3 + 0.18 * s.random();
        boulder(s, up(POLE + turn, size * 0.3), size);
    }
    s.group("east-fence");
    outdoors::fence(s, FENCE, 1.1, (0.13, 0.02), Mat::Metal);

    for (index, at) in LAMPS.into_iter().enumerate() {
        s.group(format!("lamp-{:02}", index + 1));
        shared::lighting::posts::acorn(s, at);
    }

    s.group("marker");
    // An old marker post by the pavement, with a red plate.
    let post = vec2(-788.3, 421.8);
    s.mat(Mat::Stone)
        .block(up(post, 0.45), Vec3::X, Vec3::new(0.15, 0.95, 0.15));
    s.mat(Mat::RedCloth).block(
        up(post + vec2(0.0, 0.08), 0.62),
        Vec3::X,
        Vec3::new(0.1, 0.4, 0.012),
    );
}

/// Rough capstones along the low rubble cheek walls of the east garden steps.
fn draw_garden_steps(s: &mut Scene) {
    let [head, foot] = GARDEN_STEPS;
    let along = (foot - head).normalize();
    let side = along.perp();
    let top_y = graded_ground(head) + WALK_TOP_OFFSET;
    let foot_y = graded_ground(foot);
    const TREADS: usize = 5;
    for sign in [-1.0_f32, 1.0] {
        let offset = side * sign * (GARDEN_STEPS_WIDE / 2.0 + 0.14);
        let wall_head = head - along * 0.06 + offset;
        let wall_foot = foot + along * 0.06 + offset;
        for i in 0..TREADS {
            let t0 = i as f32 / TREADS as f32;
            let t1 = (i + 1) as f32 / TREADS as f32;
            let mid = wall_head.lerp(wall_foot, (t0 + t1) * 0.5);
            let len = wall_head.distance(wall_foot) / TREADS as f32;
            let wall_top =
                top_y + 0.28 - (top_y - foot_y + 0.06) * ((i as f32 + 0.5) / TREADS as f32);
            let rgb = STONES[(s.random() * 5.0) as usize % 5];
            let seed = seed(s);
            s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
                let mut one = crate::batch::Batch::default();
                rough::stone(
                    &mut one,
                    Vec3::ZERO,
                    Vec3::new(len * 0.56, 0.08, 0.16),
                    seed,
                );
                batch.append_at(
                    one,
                    Transform::from_translation(Vec3::new(mid.x, wall_top + 0.02, mid.y))
                        .with_rotation(Quat::from_rotation_y(-along.to_angle())),
                );
            });
        }
    }
}

/// Weathered rough stone seat slabs topping the low garden bench.
fn draw_garden_bench(s: &mut Scene) {
    let [a, b] = GARDEN_BENCH;
    let along = (b - a).normalize();
    let y_seat = graded_ground(a).max(graded_ground(b)) + 0.42;
    const SLABS: usize = 6;
    let seg_len = a.distance(b) / SLABS as f32;
    for i in 0..SLABS {
        let mid = a.lerp(b, (i as f32 + 0.5) / SLABS as f32);
        let rgb = STONES[(s.random() * 5.0) as usize % 5];
        let seed = seed(s);
        s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
            let mut one = crate::batch::Batch::default();
            rough::stone(
                &mut one,
                Vec3::ZERO,
                Vec3::new(seg_len * 0.56, 0.075, 0.30),
                seed,
            );
            batch.append_at(
                one,
                Transform::from_translation(Vec3::new(mid.x, y_seat - 0.02, mid.y))
                    .with_rotation(Quat::from_rotation_y(-along.to_angle())),
            );
        });
    }
}

/// Add a regular `sides`-gon tapered frustum centered at `(c.x, y0..y1, c.y)`.
fn frustum(batch: &mut Batch, c: Vec2, y0: f32, y1: f32, r0: f32, r1: f32, sides: usize) {
    let pt = |i: usize, y: f32, r: f32| {
        let a = i as f32 * std::f32::consts::TAU / sides as f32;
        Vec3::new(c.x + a.cos() * r, y, c.y + a.sin() * r)
    };
    let top_center = Vec3::new(c.x, y1, c.y);
    let bot_center = Vec3::new(c.x, y0, c.y);
    for i in 0..sides {
        let j = (i + 1) % sides;
        let (p0, p1) = (pt(i, y0, r0), pt(j, y0, r0));
        let (q0, q1) = (pt(i, y1, r1), pt(j, y1, r1));
        let side_n = (p1 - p0).cross(q0 - p0).normalize_or(Vec3::X);
        let mid_out = Vec3::new((p0.x + p1.x) * 0.5 - c.x, 0.0, (p0.z + p1.z) * 0.5 - c.y);
        let side_n = if side_n.dot(mid_out) >= 0.0 {
            side_n
        } else {
            -side_n
        };
        batch.quad([p0, p1, q1, q0], side_n);
        if r1 > 1e-4 {
            batch.triangle([top_center, q1, q0], Vec3::Y);
        }
        if r0 > 1e-4 {
            batch.triangle([bot_center, p0, p1], Vec3::NEG_Y);
        }
    }
}

/// Add a horizontal circular water disc at height `y` with calm flow tint.
fn water_disc(s: &mut Scene, c: Vec2, y: f32, radius: f32, sides: usize) {
    let batch = s.mat(Mat::RealWater);
    batch.tint(LinearRgba::WHITE);
    let center = Vec3::new(c.x, y, c.y);
    for i in 0..sides {
        let a0 = i as f32 * std::f32::consts::TAU / sides as f32;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / sides as f32;
        let p0 = Vec3::new(c.x + a0.cos() * radius, y, c.y + a0.sin() * radius);
        let p1 = Vec3::new(c.x + a1.cos() * radius, y, c.y + a1.sin() * radius);
        batch.triangle([center, p1, p0], Vec3::Y);
    }
    batch.tint(LinearRgba::new(0.0, 0.0, 0.25, 1.0));
}

/// Three-tiered weathered stone garden fountain and standing water on the circular brick patio.
fn draw_garden_fountain(s: &mut Scene) {
    let c = GARDEN_PATIO_CENTER;
    let base = graded_ground(c) + WALK_TOP_OFFSET;
    // Weathered stone rim coping around the circular basin.
    const SEGS: usize = 16;
    for i in 0..SEGS {
        let a = (i as f32 + 0.5) * std::f32::consts::TAU / SEGS as f32;
        let dir = Vec2::from_angle(a);
        let tangent = dir.perp();
        let mid = c + dir * 0.85;
        let rgb = STONES[(s.random() * 5.0) as usize % 5];
        let seed = seed(s);
        s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
            let mut one = crate::batch::Batch::default();
            rough::stone(&mut one, Vec3::ZERO, Vec3::new(0.21, 0.055, 0.13), seed);
            batch.append_at(
                one,
                Transform::from_translation(Vec3::new(mid.x, base + 0.27, mid.y))
                    .with_rotation(Quat::from_rotation_y(-tangent.to_angle())),
            );
        });
    }
    // Weathered stone pedestal and two flared bowls matching IMG_7010.
    s.real(Mat::RealRock, [0.95, 0.90, 0.78], Vec2::X, |batch| {
        // Pedestal base and lower stem.
        frustum(batch, c, base + 0.04, base + 0.24, 0.28, 0.24, 12);
        frustum(batch, c, base + 0.24, base + 0.56, 0.20, 0.15, 12);
        // Lower bowl (flared underside + thick rim collar).
        frustum(batch, c, base + 0.54, base + 0.68, 0.18, 0.52, 14);
        frustum(batch, c, base + 0.66, base + 0.71, 0.52, 0.54, 14);
        // Upper stem.
        frustum(batch, c, base + 0.68, base + 0.98, 0.14, 0.11, 12);
        // Top bowl and center nozzle finial.
        frustum(batch, c, base + 0.96, base + 1.09, 0.13, 0.34, 12);
        frustum(batch, c, base + 1.08, base + 1.12, 0.34, 0.35, 12);
        frustum(batch, c, base + 1.10, base + 1.24, 0.055, 0.025, 8);
    });
    // Standing water in the main basin and both bowls (exported as `garden-fountain.water`).
    water_disc(s, c, base + 0.20, 0.77, 16);
    water_disc(s, c, base + 0.715, 0.45, 14);
    water_disc(s, c, base + 1.125, 0.27, 12);
}

/// Low beveled stone-and-bronze memorial markers matching Washington Park's ground-level plaques.
fn draw_garden_markers(s: &mut Scene) {
    let half_w = 0.24_f32;
    let half_d = 0.18_f32;
    for (at, raw_facing) in GARDEN_MARKERS {
        let fwd = raw_facing.normalize();
        let right = vec2(-fwd.y, fwd.x);
        let center_y = graded_ground(at);
        let mut min_y = center_y;
        for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            min_y = min_y.min(graded_ground(
                at + right * (su * half_w) + fwd * (sv * half_d),
            ));
        }
        let bot_y = min_y - 0.12;
        let front_y = center_y + 0.07;
        let back_y = center_y + 0.14;

        let p3 = |u: f32, v: f32, y: f32| {
            let p = at + right * u + fwd * v;
            Vec3::new(p.x, y, p.y)
        };
        // Beveled stone plinth: bottom corners (b0..b3) and sloped top corners (t0..t3).
        let b_fl = p3(-half_w, half_d, bot_y);
        let b_fr = p3(half_w, half_d, bot_y);
        let b_br = p3(half_w, -half_d, bot_y);
        let b_bl = p3(-half_w, -half_d, bot_y);
        let t_fl = p3(-half_w, half_d, front_y);
        let t_fr = p3(half_w, half_d, front_y);
        let t_br = p3(half_w, -half_d, back_y);
        let t_bl = p3(-half_w, -half_d, back_y);

        let fwd3 = Vec3::new(fwd.x, 0.0, fwd.y);
        let right3 = Vec3::new(right.x, 0.0, right.y);
        let slope_along = (t_fl - t_bl).normalize();
        let top_n = right3.cross(slope_along).normalize();
        let top_n = if top_n.y >= 0.0 { top_n } else { -top_n };

        s.real(Mat::RealGranite, [1.05, 1.04, 1.0], Vec2::X, |batch| {
            batch.quad([t_fl, t_fr, t_br, t_bl], top_n);
            batch.quad([b_bl, b_br, b_fr, b_fl], Vec3::NEG_Y);
            batch.quad([b_fl, b_fr, t_fr, t_fl], fwd3);
            batch.quad([b_br, b_bl, t_bl, t_br], -fwd3);
            batch.quad([b_fr, b_br, t_br, t_fr], right3);
            batch.quad([b_bl, b_fl, t_fl, t_bl], -right3);
        });

        let top_center = (t_fl + t_fr + t_br + t_bl) * 0.25;
        // Bronze bezel and dark bronze plaque face (no invented inscriptions).
        s.tinted(0x5C4D3B, |batch| {
            batch.tilted_block(
                top_center + top_n * 0.005,
                right3,
                top_n,
                Vec3::new(0.39, 0.010, 0.27),
            );
        });
        s.tinted(0x3B332B, |batch| {
            batch.tilted_block(
                top_center + top_n * 0.010,
                right3,
                top_n,
                Vec3::new(0.35, 0.012, 0.23),
            );
        });
    }
}
