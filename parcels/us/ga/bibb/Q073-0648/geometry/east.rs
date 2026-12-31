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
/// Ground-level beveled stone-and-bronze memorial markers in the terraced garden and by the utility pole: `(position, facing)`.
const GARDEN_MARKERS: [(Vec2, Vec2); 5] = [
    (vec2(-785.6, 368.5), vec2(-0.30, -0.95)),
    (vec2(-783.2, 372.0), vec2(-0.85, -0.52)),
    (vec2(-780.4, 375.0), vec2(-0.96, -0.28)),
    (vec2(-783.8, 378.2), vec2(-0.85, 0.52)),
    // Plaque nestled in the boulder ring beside the utility pole (IMG_7017, IMG_7018).
    (vec2(-794.0, 395.95), vec2(0.88, -0.47)),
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
/// The black iron fence by the garden and along the north retaining wall of the east terraced playground.
const FENCE: &[Vec2] = &[
    vec2(-788.2, 385.0),
    vec2(-787.4, 389.0),
    vec2(-785.6, 390.8),
    vec2(-781.5, 389.3),
    vec2(-776.5, 387.5),
    vec2(-772.5, 386.0),
];
/// Retaining wall separating the lower east garden from the upper playground terrace (`[west, east]`).
const PLAYGROUND_WALL: [Vec2; 2] = [vec2(-785.4, 390.4), vec2(-772.5, 385.7)];
/// Ivy-draped east back bank along the playground's east edge (strictly inside `site-boundary.geojson`).
const PLAYGROUND_BACK_HEDGE: [Vec2; 2] = [vec2(-772.5, 386.4), vec2(-769.6, 394.0)];
/// Narrow mossy red-brick walk off `east::WALK` up into the east terraced playground.
pub const PLAYGROUND_PATH: &[Vec2] = &[vec2(-787.4, 392.4), vec2(-781.4, 390.4)];
/// Worn earth/leaf-litter clearing inside the east terraced playground (disjoint from `PLAYGROUND_PATH`).
const PLAYGROUND_CLEARING: &[[f32; 2]] = &[
    [-780.6, 389.7],
    [-772.8, 386.9],
    [-770.2, 393.8],
    [-779.2, 394.6],
];
/// Center of the twin decorative black-iron sunburst gate panels flanking the playground entrance.
const PLAYGROUND_GATE_CENTER: Vec2 = vec2(-781.2, 390.3);
/// Playground park bench tucked just inside the north/left sunburst gate, and the direction it faces.
const PLAYGROUND_BENCH: (Vec2, Vec2) = (vec2(-779.6, 389.6), vec2(0.32, 0.95));
/// Centerpiece spinning teeter-totter / seesaw carousel on the playground terrace.
const PLAYGROUND_SEESAW: Vec2 = vec2(-776.6, 391.2);
/// Small upright spring rider behind the left arm of the seesaw.
const PLAYGROUND_RIDER: Vec2 = vec2(-775.4, 388.8);
/// Vertical yellow diamond-arch metal climber on arched base rails.
const PLAYGROUND_CLIMBER: Vec2 = vec2(-773.4, 391.2);
/// Compact rear dark tubular metal play frame on the south-east side of the clearing.
const PLAYGROUND_FRAME: Vec2 = vec2(-772.2, 393.0);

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

/// Whether `p` falls on the east terraced playground approach, retaining wall, or play clearing.
pub fn on_playground(p: Vec2) -> bool {
    contains(PLAYGROUND_CLEARING, p)
        || map::distance_to_line(p, PLAYGROUND_PATH[0], PLAYGROUND_PATH[1]) < 0.85
        || map::distance_to_line(p, PLAYGROUND_WALL[0], PLAYGROUND_WALL[1]) < 0.65
        || map::distance_to_line(p, PLAYGROUND_BACK_HEDGE[0], PLAYGROUND_BACK_HEDGE[1]) < 0.65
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
    m.group("east-playground-wall");
    build_playground_wall(m);
}

/// Rubble masonry retaining wall along the north drop-off of the east terraced playground.
fn build_playground_wall(m: &mut Model) {
    let [west, east] = PLAYGROUND_WALL;
    let along = (east - west).normalize();
    let north = {
        let p = along.perp();
        if p.y < 0.0 { p } else { -p }
    };
    const SEGS: usize = 8;
    for i in 0..SEGS {
        let t0 = i as f32 / SEGS as f32;
        let t1 = (i + 1) as f32 / SEGS as f32;
        let a = west.lerp(east, t0);
        let b = west.lerp(east, t1);
        let mid = a.lerp(b, 0.5);
        let top_y = graded_ground(mid - north * 0.6) + 0.05;
        let foot_y = graded_ground(mid + north * 1.4).min(graded_ground(mid)) - 0.35;
        m.show(Mat::RealRubble, Model::band(a, b, 0.42), foot_y, top_y);
    }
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

/// Solid rubble masonry base and raised stone end blocks of the low stone bench on the south edge of the terraced garden (IMG_6993).
fn build_garden_bench(m: &mut Model) {
    let [a, b] = GARDEN_BENCH;
    let along = (b - a).normalize();
    let y_seat = graded_ground(a).max(graded_ground(b)) + 0.42;
    let y_low = graded_ground(a).min(graded_ground(b)) - 0.30;
    m.solid(
        Mat::RealRubble,
        Model::band(a, b, 0.52),
        y_low,
        y_seat - 0.08,
    );
    // Two raised stone end-armrest blocks matching the field photos.
    for (p0, p1) in [
        (a - along * 0.04, a + along * 0.30),
        (b - along * 0.30, b + along * 0.04),
    ] {
        m.solid(
            Mat::RealRubble,
            Model::band(p0, p1, 0.56),
            y_low,
            y_seat + 0.20,
        );
    }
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
    s.lay_real(tile, Mat::RealPaving, PLAIN, PLAYGROUND_PATH, 1.0, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, TO_STAIR, 1.5, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, BETWEEN, 1.5, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, TOP_LANDING, 1.72, 2);
    s.group("east-playground-ground");
    s.lay(tile, Mat::RealLitter, PLAYGROUND_CLEARING, 2);
    s.real(Mat::RealLitter, PLAIN, Vec2::X, |_| {});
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
    s.group("east-playground-wall");
    draw_playground_wall_ivy(s);
    s.group("playground-gates");
    draw_playground_gates(s);
    s.group("playground-bench");
    shared::furniture::benches::slatted(s, PLAYGROUND_BENCH.0, PLAYGROUND_BENCH.1, Mat::Metal);
    s.group("playground-steps");
    draw_playground_steps(s);
    s.group("playground-seesaw");
    draw_playground_seesaw(s);
    s.group("playground-rider");
    draw_playground_rider(s);
    s.group("playground-climber");
    draw_playground_climber(s);
    s.group("playground-frame");
    draw_playground_frame(s);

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

/// Thick sheared English ivy blanketing the north playground retaining wall, the ivy-draped east back bank,
/// and weathered fieldstones bordering the grassy playground approach ramp.
fn draw_playground_wall_ivy(s: &mut Scene) {
    let [west, east] = PLAYGROUND_WALL;
    let along = (east - west).normalize();
    let north = {
        let p = along.perp();
        if p.y < 0.0 { p } else { -p }
    };
    let len = west.distance(east);
    let level = Vec3::new(along.x, 0.0, along.y);
    let steps = (len / 0.55).ceil() as usize;
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let p = west.lerp(east, t);
        let top_y = graded_ground(p - north * 0.6) + 0.08;
        let foot_y = graded_ground(p + north * 1.4).min(graded_ground(p));
        let h = (top_y - foot_y).max(0.6);
        let mid_y = foot_y + h * 0.5;
        // Leave subtle weathered stone showing near the far-east end as seen in IMG_7013.HEIC.
        if i + 1 < steps {
            let face_pos = p + north * 0.24;
            s.mat(if i % 3 == 0 { Mat::DarkLeaf } else { Mat::Ivy })
                .block(
                    Vec3::new(face_pos.x, mid_y, face_pos.y),
                    level,
                    Vec3::new(len / steps as f32 + 0.08, h + 0.12, 0.22),
                );
            // Soft rounded ivy crest overhanging the top edge of the wall.
            let crest = p + north * 0.10;
            s.mat(Mat::Ivy).tuft(
                Vec3::new(crest.x, top_y - 0.04, crest.y),
                Vec3::new(0.42, 0.24, 0.34),
            );
        }
    }
    // Ivy-draped east back retaining bank along the east edge of the playground.
    let [bn, bs] = PLAYGROUND_BACK_HEDGE;
    let back_len = bn.distance(bs);
    let back_steps = (back_len / 0.75).ceil() as usize;
    for i in 0..back_steps {
        let t = (i as f32 + 0.5) / back_steps as f32;
        let p = bn.lerp(bs, t);
        let y = graded_ground(p);
        let r = 0.58 + 0.18 * s.random();
        let dy = 0.65 + 0.15 * s.random();
        let ry = 0.85 + 0.25 * s.random();
        s.mat(if i % 2 == 0 { Mat::Ivy } else { Mat::DarkLeaf })
            .tuft(
                Vec3::new(p.x, y + dy, p.y),
                Vec3::new(r * 0.85, ry, r * 1.05),
            );
    }
    // Weathered fieldstones lining both edges of the grassy approach ramp and upper bank (IMG_0080).
    for (p, size) in [
        (vec2(-786.8, 391.4), 0.24),
        (vec2(-785.6, 391.0), 0.22),
        (vec2(-784.4, 390.6), 0.20),
        (vec2(-783.2, 390.2), 0.21),
        (vec2(-786.2, 393.8), 0.28),
        (vec2(-785.0, 393.4), 0.24),
        (vec2(-783.6, 392.9), 0.22),
        (vec2(-782.4, 392.5), 0.25),
        // Upper slope cobble border inside the playground beside the bench & stepping beam.
        (vec2(-779.8, 392.4), 0.20),
        (vec2(-779.1, 393.1), 0.23),
        (vec2(-778.2, 393.6), 0.19),
        (vec2(-777.3, 393.9), 0.24),
        (vec2(-776.1, 394.1), 0.21),
    ] {
        boulder(s, up(p, size * 0.28), size);
    }
}

/// Twin decorative black-iron rectangular gate panels with concentric semicircular sunburst/fan-wheel bars
/// framing the brick path into the east terraced playground.
fn draw_playground_gates(s: &mut Scene) {
    let along = (PLAYGROUND_PATH[1] - PLAYGROUND_PATH[0]).normalize();
    let side = along.perp();
    let panel_dir = Vec3::new(side.x, 0.0, side.y);
    let forward = Vec3::new(along.x, 0.0, along.y);
    let panel_w = 1.05_f32;
    let panel_h = 1.05_f32;
    let half_gap = 0.575_f32;
    let batch = s.mat(Mat::Metal);
    for sign in [-1.0_f32, 1.0] {
        let center2 = PLAYGROUND_GATE_CENTER + side * sign * (half_gap + panel_w * 0.5);
        let y_base = graded_ground(center2);
        let min_y = graded_ground(center2 - side * (panel_w * 0.5))
            .min(graded_ground(center2 + side * (panel_w * 0.5)))
            .min(y_base);
        let foot = min_y - 0.16;
        let top = y_base + panel_h;
        let c = |u: f32, y: f32| {
            let p = center2 + side * u;
            Vec3::new(p.x, y, p.y)
        };
        // Side posts anchored below grade and top/bottom frame rails.
        for u in [-panel_w * 0.5, panel_w * 0.5] {
            batch.block(
                c(u, (foot + top) * 0.5),
                panel_dir,
                Vec3::new(0.045, top - foot, 0.045),
            );
        }
        for y in [y_base + 0.03, top - 0.02] {
            batch.block(c(0.0, y), panel_dir, Vec3::new(panel_w, 0.04, 0.035));
        }
        // Concentric semicircular rings centered at the bottom middle of each panel.
        let hub_y = y_base + 0.03;
        let segs = 16usize;
        for r in [0.14_f32, 0.28, 0.42, 0.52] {
            for k in 0..segs {
                let a0 = k as f32 * std::f32::consts::PI / segs as f32;
                let a1 = (k + 1) as f32 * std::f32::consts::PI / segs as f32;
                let p0 = c(a0.cos() * r, hub_y + a0.sin() * r);
                let p1 = c(a1.cos() * r, hub_y + a1.sin() * r);
                let way = (p1 - p0).normalize();
                batch.tilted_block(
                    (p0 + p1) * 0.5,
                    way,
                    forward.cross(way).normalize(),
                    Vec3::new(p0.distance(p1) + 0.008, 0.022, 0.024),
                );
            }
        }
        // 15 radial spokes fanning from the bottom-center hub to the outer frame.
        let spokes = 15usize;
        for k in 0..spokes {
            let a = (k as f32 + 0.5) * std::f32::consts::PI / spokes as f32;
            let (ca, sa) = (a.cos(), a.sin());
            let max_r_u = if ca.abs() > 1e-4 {
                (panel_w * 0.49) / ca.abs()
            } else {
                f32::MAX
            };
            let max_r_v = if sa > 1e-4 {
                (panel_h - 0.05) / sa
            } else {
                f32::MAX
            };
            let r_end = max_r_u.min(max_r_v);
            let p0 = c(ca * 0.12, hub_y + sa * 0.12);
            let p1 = c(ca * r_end, hub_y + sa * r_end);
            let way = (p1 - p0).normalize();
            batch.tilted_block(
                (p0 + p1) * 0.5,
                way,
                forward.cross(way).normalize(),
                Vec3::new(p0.distance(p1), 0.020, 0.022),
            );
        }
    }
}

/// 5-rung diagonal stepping beam: single dark-green tubular steel spine carrying 5 staggered
/// horizontal tan perforated rectangular stepping pads (IMG_0085, IMG_0092).
fn draw_playground_steps(s: &mut Scene) {
    let start = vec2(-779.05, 391.50);
    let end = vec2(-776.65, 390.05);
    let along2 = (end - start).normalize();
    let side2 = along2.perp();
    let side3 = Vec3::new(side2.x, 0.0, side2.y);
    let p_start = Vec3::new(start.x, graded_ground(start) + 0.14, start.y);
    let p_end = Vec3::new(end.x, graded_ground(end) + 0.34, end.y);
    let spine_dir = (p_end - p_start).normalize();
    let spine_up = side3.cross(spine_dir).normalize();
    // Anchored end legs and continuous green tubular steel spine.
    s.tinted(0x1E5A32, |batch| {
        frustum(batch, start, graded_ground(start) - 0.18, p_start.y, 0.042, 0.042, 8);
        frustum(batch, end, graded_ground(end) - 0.18, p_end.y, 0.042, 0.042, 8);
        batch.tilted_block(
            (p_start + p_end) * 0.5,
            spine_dir,
            spine_up,
            Vec3::new(p_start.distance(p_end) + 0.08, 0.075, 0.075),
        );
    });
    // 5 horizontal tan rectangular stepping pads mounted on green gusset saddles.
    for i in 0..5 {
        let t = (i as f32 + 0.5) / 5.0;
        let q = p_start.lerp(p_end, t);
        let stagger = if i % 2 == 0 { -0.045 } else { 0.045 };
        let pad_pos = q + side3 * stagger + Vec3::Y * 0.055;
        s.tinted(0x1E5A32, |batch| {
            batch.block(q + Vec3::Y * 0.025, side3, Vec3::new(0.24, 0.05, 0.09));
        });
        s.tinted(0xB8AC7E, |batch| {
            batch.block(pad_pos, side3, Vec3::new(0.46, 0.055, 0.16));
        });
    }
}

/// Centerpiece 4-seat quad spring teeter-totter: 4 coil springs under a faded crimson/blue domed
/// bullseye shield, black steel cross-beams, and 4 yellow saddle seats with grab loops (IMG_0085).
fn draw_playground_seesaw(s: &mut Scene) {
    let c = PLAYGROUND_SEESAW;
    let g = graded_ground(c);
    let hub_y = g + 0.58;
    let base_angle = 0.22_f32;
    let arm_r = 1.44_f32;
    // Central steel pivot post + 4 heavy coil springs beneath the 4 cross-beam arms.
    let metal = s.mat(Mat::Metal);
    frustum(metal, c, g - 0.22, hub_y, 0.09, 0.08, 10);
    for i in 0..4 {
        let a = base_angle + i as f32 * std::f32::consts::FRAC_PI_2;
        let sp = c + Vec2::from_angle(a) * 0.28;
        let sg = graded_ground(sp);
        frustum(metal, sp, sg - 0.14, sg + 0.04, 0.095, 0.095, 8);
        for k in 0..6 {
            let y = sg + 0.07 + k as f32 * 0.072;
            frustum(metal, sp, y, y + 0.028, 0.082, 0.082, 8);
        }
    }
    // Domed faded crimson shield with cerulean-blue central bullseye disc capping the springs.
    s.tinted(0x9E4352, |batch| {
        frustum(batch, c, hub_y + 0.02, hub_y + 0.09, 0.44, 0.34, 16);
        frustum(batch, c, hub_y + 0.09, hub_y + 0.14, 0.34, 0.18, 16);
    });
    s.tinted(0x4F7B9E, |batch| {
        frustum(batch, c, hub_y + 0.135, hub_y + 0.165, 0.19, 0.02, 16);
    });
    // Two perpendicular black tubular steel cross arms tipped with yellow seats & U-handles.
    for arm_idx in 0..2 {
        let a = base_angle + arm_idx as f32 * std::f32::consts::FRAC_PI_2;
        let dir2 = Vec2::from_angle(a);
        let dir3 = Vec3::new(dir2.x, 0.0, dir2.y);
        let side3 = Vec3::new(-dir2.y, 0.0, dir2.x);
        s.mat(Mat::Metal).block(
            Vec3::new(c.x, hub_y + 0.01, c.y),
            dir3,
            Vec3::new(arm_r * 2.0, 0.072, 0.072),
        );
        for end in [-1.0_f32, 1.0] {
            let tip = c + dir2 * (end * arm_r);
            let out3 = dir3 * end;
            s.tinted(0xD9B93B, |batch| {
                // Molded yellow saddle pan & upturned back lip.
                batch.block(
                    Vec3::new(tip.x, hub_y + 0.08, tip.y),
                    out3,
                    Vec3::new(0.32, 0.045, 0.28),
                );
                let back = tip + dir2 * (end * 0.14);
                batch.tilted_block(
                    Vec3::new(back.x, hub_y + 0.21, back.y),
                    (Vec3::Y - out3 * 0.25).normalize(),
                    (out3 + Vec3::Y * 0.25).normalize(),
                    Vec3::new(0.24, 0.04, 0.26),
                );
                // Yellow U-shaped grip bar in front of the rider.
                let bar_p = tip - dir2 * (end * 0.24);
                for s_sign in [-1.0_f32, 1.0] {
                    batch.block(
                        Vec3::new(bar_p.x, hub_y + 0.21, bar_p.y) + side3 * (s_sign * 0.11),
                        out3,
                        Vec3::new(0.030, 0.29, 0.030),
                    );
                }
                batch.block(
                    Vec3::new(bar_p.x, hub_y + 0.35, bar_p.y),
                    side3,
                    Vec3::new(0.25, 0.030, 0.030),
                );
            });
            // Curved faded-red tubular bumper hoop under each seat end (IMG_0085).
            s.tinted(0x8C3838, |batch| {
                batch.block(
                    Vec3::new(tip.x, hub_y - 0.045, tip.y),
                    side3,
                    Vec3::new(0.30, 0.032, 0.09),
                );
            });
        }
    }
}

/// Compact blue-grey upright spring rider behind the seesaw.
fn draw_playground_rider(s: &mut Scene) {
    let c = PLAYGROUND_RIDER;
    let g = graded_ground(c);
    let fwd = Vec3::new(-0.3, 0.0, 0.95).normalize();
    let side = Vec3::Y.cross(fwd);
    // Coiled dark-metal spring base anchored below grade.
    let metal = s.mat(Mat::Metal);
    frustum(metal, c, g - 0.18, g + 0.06, 0.14, 0.14, 10);
    for k in 0..5 {
        let y = g + 0.09 + k as f32 * 0.065;
        frustum(metal, c, y, y + 0.032, 0.10, 0.10, 10);
    }
    // Contoured blue-grey upright rider body and seat.
    s.tinted(0x5F7080, |batch| {
        batch.block(
            Vec3::new(c.x, g + 0.48, c.y),
            fwd,
            Vec3::new(0.56, 0.24, 0.18),
        );
        batch.block(
            Vec3::new(c.x, g + 0.68, c.y) + fwd * 0.18,
            fwd,
            Vec3::new(0.20, 0.30, 0.16),
        );
    });
    // Small black side handgrips and footrests.
    let grips = s.mat(Mat::Metal);
    grips.block(
        Vec3::new(c.x, g + 0.72, c.y) + fwd * 0.18,
        side,
        Vec3::new(0.36, 0.028, 0.028),
    );
    grips.block(
        Vec3::new(c.x, g + 0.36, c.y) + fwd * 0.12,
        side,
        Vec3::new(0.34, 0.028, 0.028),
    );
}

/// Vintage playground tractor climber — front open tubular steel engine hood, blue front wheels,
/// and tall yellow steering column with red T-handlebar (IMG_0082).
fn draw_playground_climber(s: &mut Scene) {
    let c = PLAYGROUND_CLIMBER;
    let g = graded_ground(c);
    let along2 = vec2(0.34, 0.94).normalize();
    let side2 = along2.perp();
    let along3 = Vec3::new(along2.x, 0.0, along2.y);
    let side3 = Vec3::new(side2.x, 0.0, side2.y);
    let p3 = |u: f32, v: f32, y: f32| {
        let p = c + along2 * u + side2 * v;
        Vec3::new(p.x, g + y, p.y)
    };
    let bar = |batch: &mut Batch, a: Vec3, b: Vec3, thick: f32| {
        let way = (b - a).normalize();
        let up_v = if way.cross(side3).length_squared() > 1e-4 {
            way.cross(side3).normalize()
        } else {
            way.cross(along3).normalize()
        };
        batch.tilted_block(
            (a + b) * 0.5,
            way,
            up_v,
            Vec3::new(a.distance(b) + thick * 0.4, thick, thick),
        );
    };
    // Open tubular steel tractor hood cage anchored into the ground.
    s.tinted(0x6D7276, |batch| {
        for v in [-0.36_f32, 0.36] {
            bar(batch, p3(-0.62, v, -0.18), p3(-0.62, v, 0.72), 0.036);
            bar(batch, p3(0.62, v, -0.18), p3(0.62, v, 0.76), 0.036);
            for y in [0.22_f32, 0.48, 0.74] {
                bar(batch, p3(-0.62, v, y), p3(0.62, v, y), 0.032);
            }
            for u in [-0.30_f32, 0.0, 0.30] {
                bar(batch, p3(u, v, 0.12), p3(u, v, 0.74), 0.028);
            }
        }
        // Rounded front radiator grille hoops and top crossbars.
        for u in [-0.62_f32, -0.20, 0.20, 0.62] {
            bar(batch, p3(u, -0.36, 0.74), p3(u, 0.36, 0.74), 0.032);
            bar(batch, p3(u, -0.36, 0.22), p3(u, 0.36, 0.22), 0.030);
        }
    });
    // Twin bright-blue solid disc front tractor wheels on outer hub axles (IMG_0082).
    for v_sign in [-1.0_f32, 1.0] {
        let wc = p3(-0.32, v_sign * 0.46, 0.29);
        let n = side3 * v_sign;
        s.tinted(0x2867A8, |batch| {
            let r = 0.28_f32;
            let segs = 14usize;
            for k in 0..segs {
                let a0 = k as f32 * std::f32::consts::TAU / segs as f32;
                let a1 = (k + 1) as f32 * std::f32::consts::TAU / segs as f32;
                let o0 = along3 * (a0.cos() * r) + Vec3::Y * (a0.sin() * r);
                let o1 = along3 * (a1.cos() * r) + Vec3::Y * (a1.sin() * r);
                let front = wc + n * 0.045;
                let back = wc - n * 0.045;
                batch.triangle([front, front + o0, front + o1], n);
                batch.triangle([back, back + o1, back + o0], -n);
                let rim_n = (o0 + o1).normalize();
                batch.quad([front + o0, back + o0, back + o1, front + o1], rim_n);
            }
        });
    }
    // Tall yellow vertical steering column arch with crimson top T-handlebar.
    s.tinted(0xE0C244, |batch| {
        for sign in [-1.0_f32, 1.0] {
            bar(
                batch,
                p3(sign * 0.06, 0.0, 0.72),
                p3(sign * 0.14, 0.0, 1.24),
                0.038,
            );
            bar(
                batch,
                p3(sign * 0.14, 0.0, 1.24),
                p3(sign * 0.07, 0.0, 1.56),
                0.038,
            );
        }
    });
    s.tinted(0xB83238, |batch| {
        batch.block(p3(0.0, 0.0, 1.58), along3, Vec3::new(0.28, 0.052, 0.07));
    });
}

/// Vintage playground tractor climber — rear open tubular steel cab with bench seat and large
/// crimson-red rear wheels with pale-yellow center hubs (IMG_0082; omitting temporary sheet).
fn draw_playground_frame(s: &mut Scene) {
    let c = PLAYGROUND_FRAME;
    let along2 = vec2(0.34, 0.94).normalize();
    let side2 = along2.perp();
    let along3 = Vec3::new(along2.x, 0.0, along2.y);
    let side3 = Vec3::new(side2.x, 0.0, side2.y);
    let half_u = 0.76_f32;
    let half_v = 0.56_f32;
    let mut min_g = graded_ground(c);
    let mut max_g = min_g;
    for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let g = graded_ground(c + along2 * (su * half_u) + side2 * (sv * half_v));
        min_g = min_g.min(g);
        max_g = max_g.max(g);
    }
    let foot = min_g - 0.20;
    let top = max_g + 1.58;
    let mid_y = (foot + top) * 0.5;
    let p3 = |u: f32, v: f32, y: f32| {
        let p = c + along2 * u + side2 * v;
        Vec3::new(p.x, y, p.y)
    };
    s.tinted(0x6D7276, |batch| {
        // Four corner tubular cab posts anchored below grade.
        for (su, sv) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            batch.block(
                p3(su * half_u, sv * half_v, mid_y),
                along3,
                Vec3::new(0.050, top - foot, 0.050),
            );
        }
        // Top roof canopy perimeter rails and center crossbars.
        for sv in [-1.0_f32, 1.0] {
            batch.block(
                p3(0.0, sv * half_v, top),
                along3,
                Vec3::new(half_u * 2.0 + 0.05, 0.050, 0.050),
            );
        }
        for su in [-1.0_f32, 0.0, 1.0] {
            batch.block(
                p3(su * half_u, 0.0, top),
                side3,
                Vec3::new(half_v * 2.0 + 0.05, 0.050, 0.050),
            );
        }
        // Horizontal climbing rungs on both ends + slatted bench seat inside the cab.
        for su in [-1.0_f32, 1.0] {
            for frac in [0.30_f32, 0.54, 0.76] {
                let y = max_g + frac * 1.58;
                batch.block(
                    p3(su * half_u, 0.0, y),
                    side3,
                    Vec3::new(half_v * 2.0, 0.036, 0.036),
                );
            }
        }
        batch.block(
            p3(0.05, 0.0, max_g + 0.54),
            side3,
            Vec3::new(half_v * 1.8, 0.045, 0.34),
        );
    });
    // Twin large crimson-red rear tractor wheels with pale-yellow hubcaps on both flanks (IMG_0082).
    for v_sign in [-1.0_f32, 1.0] {
        let wc = p3(-0.08, v_sign * (half_v + 0.08), max_g + 0.44);
        let n = side3 * v_sign;
        for &(rgb, r, thick, off_n) in &[
            (0xA83244_u32, 0.44_f32, 0.055_f32, 0.0_f32),
            (0xD6C884_u32, 0.14_f32, 0.025_f32, 0.05_f32),
        ] {
            s.tinted(rgb, |batch| {
                let segs = 16usize;
                for k in 0..segs {
                    let a0 = k as f32 * std::f32::consts::TAU / segs as f32;
                    let a1 = (k + 1) as f32 * std::f32::consts::TAU / segs as f32;
                    let o0 = along3 * (a0.cos() * r) + Vec3::Y * (a0.sin() * r);
                    let o1 = along3 * (a1.cos() * r) + Vec3::Y * (a1.sin() * r);
                    let front = wc + n * (off_n + thick);
                    let back = wc + n * (off_n - thick);
                    batch.triangle([front, front + o0, front + o1], n);
                    batch.triangle([back, back + o1, back + o0], -n);
                    let rim_n = (o0 + o1).normalize();
                    batch.quad([front + o0, back + o0, back + o1, front + o1], rim_n);
                }
            });
        }
    }
}

// Public collision recipe from mandatoryfuntime decc4d67 (MIT).
pub fn solids() -> Vec<Vec<[f32; 2]>> {
    [rect(HOUSE)]
        .into_iter()
        .chain(LAMPS.map(|at| outdoors::post_plan(at, 0.12)))
        .collect()
}

pub fn felt() -> Vec<(Plan, f32, f32)> {
    let shrubs = ROW.iter().map(|&(at, size)| outdoors::bush(at, size));
    outdoors::felt(FENCE, 0.1)
        .into_iter()
        .chain(shrubs)
        .chain([(wound(rect(HOUSE)), SILL - 0.5, ROOF + 1.2)])
        .collect()
}
