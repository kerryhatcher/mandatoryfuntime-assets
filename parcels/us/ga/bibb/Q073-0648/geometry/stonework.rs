// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! Walls of rubble stone, steps of brick, the bridge and the benches.

use super::*;

/// The shades of the stones, as shares of the colour in the photo: brown, tan, dark, sand and grey.
pub const STONES: [[f32; 3]; 5] = [
    [1.08, 0.94, 0.78],
    [1.22, 1.06, 0.86],
    [0.72, 0.68, 0.62],
    [1.32, 1.14, 0.90],
    [0.98, 0.94, 0.88],
];
/// The shades of single bricks, as shares of the colour of the rock's picture.
const BRICKS: [[f32; 3]; 5] = [
    [1.5, 0.55, 0.26],
    [1.9, 0.72, 0.36],
    [0.85, 0.42, 0.26],
    [1.7, 0.78, 0.42],
    [1.25, 0.62, 0.38],
];

/// A wall of rubble that keeps its own heights: places along it with the height of its top there, and the height of its foot.
pub struct Rubble(pub &'static [[f32; 3]], pub f32);

/// The walls of the bridge, on either side of the walk.
pub(super) const BRIDGE: [Vec2; 2] = [vec2(-845.4, 400.8), vec2(-849.3, 405.9)];
/// Each bench of slats: where it is, the way it faces, and what it is made of.
const BENCHES: [(Vec2, Vec2, Mat); 7] = [
    (vec2(-802.0, 388.6), vec2(-0.96, 0.28), Mat::RedCloth),
    (vec2(-831.0, 412.2), vec2(0.1, -1.0), Mat::Metal),
    (vec2(-856.8, 405.6), vec2(0.8, -0.6), Mat::Metal),
    (vec2(-858.2, 404.2), vec2(0.8, -0.6), Mat::Metal),
    (vec2(-841.6, 402.5), vec2(-0.7, -0.6), Mat::Metal),
    (vec2(-798.0, 381.8), vec2(-0.8, 0.6), Mat::Metal),
    (vec2(-811.4, 408.0), vec2(0.35, -0.94), Mat::Ivy),
];
/// The bricks under the old green bench.
pub const PAD: [Vec2; 2] = [vec2(-812.5, 407.4), vec2(-810.5, 408.1)];

/// A line `aside` metres to one side of another.
fn beside(line: &[Vec2], aside: f32) -> Vec<Vec2> {
    (0..line.len())
        .map(|i| {
            line[i]
                + (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)])
                    .normalize()
                    .perp()
                    * aside
        })
        .collect()
}

/// The walls that follow the ground: a line and the height above it.
fn low_walls() -> Vec<(Vec<Vec2>, f32)> {
    let mut all = Vec::new();
    for side in [-1.0, 1.0] {
        all.push((beside(&BRIDGE, side * 1.4), 0.75));
        all.push((beside(&crossings::FOOTBRIDGE, side * 0.92), 0.4));
        all.push((beside(&EAST_WALK[4..6], side * 1.35), 0.4));
        all.push((beside(&WEST_STAIRS[..3], side * 1.3), 0.45));
        all.extend(
            BANK_STEPS
                .iter()
                .map(|flight| (beside(flight, side * 1.3), 0.35)),
        );
    }
    all
}

fn rubble() -> impl Iterator<Item = &'static Rubble> {
    stairs::WALLS
        .iter()
        .chain(water::WALLS)
        .chain(crossings::WALLS)
}

/// A wall in pieces short enough to follow the ground.
fn pieces(line: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    line.windows(2)
        .flat_map(|w| {
            let count = (w[0].distance(w[1]) / 0.8).ceil() as usize;
            (0..count).map(move |i| {
                (
                    w[0].lerp(w[1], i as f32 / count as f32),
                    w[0].lerp(w[1], (i + 1) as f32 / count as f32),
                )
            })
        })
        .collect()
}

/// One straight run of brick steps: its centerline ends, mitered ground cutout, wider mitered step plan `[r0, r1, l1, l0]`,
/// whether it climbs (`true`) or descends (`false`), and any uncut surface layer offset (`y`) meeting its `a` or `b` end.
struct FlightSeg {
    a: Vec2,
    b: Vec2,
    cut: Vec<[f32; 2]>,
    step: [Vec2; 4],
    climbs: bool,
    foot_walk_y: f32,
    head_walk_y: f32,
    seal_a: Option<f32>,
    seal_b: Option<f32>,
}

fn quad_vec2(plan: &[[f32; 2]]) -> [Vec2; 4] {
    [
        Vec2::from(plan[0]),
        Vec2::from(plan[1]),
        Vec2::from(plan[2]),
        Vec2::from(plan[3]),
    ]
}

/// All eight straight step segments across the seven park flights (`EAST_WALK[4..=5]`, `WEST_STAIRS[0..=2]`,
/// `MAIN_WALK[2..=3]`, `MAIN_WALK[6..=7]`, and `BANK_STEPS[0..=2]`), in deterministic draw order.
fn flight_segments() -> Vec<FlightSeg> {
    let mut combined = vec![MAIN_WALK[5], MAIN_WALK[6], MAIN_WALK[7]];
    combined.extend_from_slice(&WEST_STAIRS[1..]);

    let east_cut = &rough::ribbon(EAST_WALK, 2.34)[4].1;
    let east_step = quad_vec2(&rough::ribbon(EAST_WALK, 2.38)[4].1);

    let ws_cut = rough::ribbon(&combined, 2.24);
    let ws_step = rough::ribbon(&combined, 2.28);

    let mw2_cut = &rough::ribbon(MAIN_WALK, 2.34)[2].1;
    let mw2_step = quad_vec2(&rough::ribbon(MAIN_WALK, 2.38)[2].1);

    let mw6_cut = &rough::ribbon(&combined, 2.34)[1].1;
    let mw6_step = quad_vec2(&rough::ribbon(&combined, 2.38)[1].1);

    let mut segs = vec![
        FlightSeg {
            a: EAST_WALK[4],
            b: EAST_WALK[5],
            cut: wound(east_cut.clone()),
            step: east_step,
            climbs: true,
            foot_walk_y: 0.027,
            head_walk_y: 0.027,
            seal_a: Some(0.027),
            seal_b: Some(0.027),
        },
        FlightSeg {
            a: WEST_STAIRS[0],
            b: WEST_STAIRS[1],
            cut: wound(ws_cut[2].1.clone()),
            step: quad_vec2(&ws_step[2].1),
            climbs: true,
            foot_walk_y: 0.018,
            head_walk_y: 0.018,
            seal_a: None,
            seal_b: None,
        },
        FlightSeg {
            a: WEST_STAIRS[1],
            b: WEST_STAIRS[2],
            cut: wound(ws_cut[3].1.clone()),
            step: quad_vec2(&ws_step[3].1),
            climbs: true,
            foot_walk_y: 0.018,
            head_walk_y: 0.018,
            seal_a: None,
            seal_b: Some(0.018),
        },
        FlightSeg {
            a: MAIN_WALK[2],
            b: MAIN_WALK[3],
            cut: wound(mw2_cut.clone()),
            step: mw2_step,
            climbs: true,
            foot_walk_y: 0.027,
            head_walk_y: 0.027,
            seal_a: Some(0.027),
            seal_b: Some(0.027),
        },
        FlightSeg {
            a: MAIN_WALK[6],
            b: MAIN_WALK[7],
            cut: wound(mw6_cut.clone()),
            step: mw6_step,
            climbs: true,
            foot_walk_y: 0.027,
            head_walk_y: 0.018,
            seal_a: Some(0.027),
            seal_b: None,
        },
    ];
    for flight in BANK_STEPS {
        let cut = rough::ribbon(&flight, 2.24).swap_remove(0).1;
        let step = quad_vec2(&rough::ribbon(&flight, 2.28).swap_remove(0).1);
        segs.push(FlightSeg {
            a: flight[0],
            b: flight[1],
            cut: wound(cut),
            step,
            climbs: false,
            foot_walk_y: 0.018,
            head_walk_y: 0.0,
            seal_a: Some(0.018),
            seal_b: Some(0.0),
        });
    }
    segs
}

/// Ground and draped-walk cutouts under the brick step flights.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    flight_segments()
        .into_iter()
        .map(|seg| {
            let low = map::ground(seg.a).min(map::ground(seg.b)) - 0.45;
            (seg.cut, low)
        })
        .collect()
}

pub fn build(m: &mut Model) {
    for (i, wall) in rubble().enumerate() {
        m.group(format!("retaining-wall-{:02}", i + 1));
        for (a, b, top) in cut(wall) {
            m.show(
                Mat::RealRubble,
                Model::band(a, b, 0.4),
                wall.1,
                top[0].min(top[1]) - 0.06,
            );
        }
    }
    for (i, (line, high)) in low_walls().into_iter().enumerate() {
        m.group(match i {
            1 | 8 => "bridge-01".into(),
            0 | 7 => "brick-bridge".into(),
            _ => format!("low-wall-{:02}", i + 1),
        });
        for (a, b) in pieces(&line) {
            let (low, top) = (
                map::ground(a).min(map::ground(b)),
                map::ground((a + b) / 2.0),
            );
            m.show(
                Mat::RealRubble,
                Model::band(a, b, 0.4),
                low - 0.5,
                top + high - 0.08,
            );
        }
    }
    for (at, facing, _) in BENCHES {
        let ground = map::ground(at);
        m.felt.push((
            shared::furniture::benches::plan(at, facing),
            ground - 0.2,
            ground + 0.95,
        ));
    }
    m.group("granite-edging");
    // Foundation cheeks beneath the granite edging along the two MAIN_WALK step flights.
    for (first, last) in [(2usize, 3usize), (6usize, 7usize)] {
        for side in [-1.0, 1.0] {
            let full = beside(MAIN_WALK, side * (WIDE / 2.0 + 0.12));
            let along = (full[last] - full[first]).normalize();
            let line = [full[first] - along * 0.18, full[last] + along * 0.18];
            for (a, b) in pieces(&line) {
                let low = map::ground(a).min(map::ground(b)) - 0.5;
                let high = map::ground(a).min(map::ground(b)) + 0.03;
                m.show(Mat::RealGranite, Model::band(a, b, 0.22), low, high);
            }
        }
    }
    m.group("brick-steps");
    // Subdivided threshold risers flush with each exposed mitered cut edge so cross-sloped or concave walks never show a gap or protrusion.
    for seg in flight_segments() {
        let along = (seg.b - seg.a).normalize();
        let [r0, r1, l1, l0] = seg.step;
        for (seal, er, el, sign) in [(seg.seal_a, r0, l0, -1.0), (seg.seal_b, r1, l1, 1.0)] {
            let Some(layer_y) = seal else { continue };
            let perp = (el - er).normalize_or_zero().perp();
            let out_n = if perp.dot(along * sign) >= 0.0 {
                perp
            } else {
                -perp
            };
            let (sr, sl) = (er + out_n * 0.015, el + out_n * 0.015);
            let surface = |p: Vec2| {
                map::ground(p)
                    .min(map::ground(p + out_n * 0.015))
                    .min(map::ground(p - out_n * 0.015))
                    + layer_y
            };
            let n = 24usize;
            for k in 0..n {
                let q0 = sr.lerp(sl, k as f32 / n as f32);
                let q1 = sr.lerp(sl, (k + 1) as f32 / n as f32);
                let y0 = surface(q0);
                let y1 = surface(q1);
                let mut dip = 0.0_f32;
                for u in [0.25_f32, 0.5, 0.75] {
                    let yu = y0 + (y1 - y0) * u;
                    dip = dip.max(yu - surface(q0.lerp(q1, u)));
                }
                let tuck = dip + 0.003;
                m.ramp(
                    q0,
                    q1,
                    0.03,
                    y0 - tuck,
                    y1 - tuck,
                    0.55,
                    Mat::RealWalk,
                    Mat::RealWalk,
                );
            }
        }
    }
}

/// A stone lying in the ground.
pub fn rock(s: &mut Scene, p: Vec2, size: f32) {
    boulder(s, up(p, size * 0.25), size);
}

pub fn boulder(s: &mut Scene, at: Vec3, size: f32) {
    let (rgb, seed) = (shade(s, &STONES), seed(s));
    let radii = Vec3::new(
        size * (0.95 + 0.4 * s.random()),
        size * (0.7 + 0.2 * s.random()),
        size * (0.95 + 0.4 * s.random()),
    );
    s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
        rough::stone(batch, at, radii, seed)
    });
}

/// One of some colours, a little lighter or darker.
fn shade(s: &mut Scene, of: &[[f32; 3]]) -> [f32; 3] {
    let (which, light) = (s.random(), 0.85 + 0.3 * s.random());
    of[(which * of.len() as f32) as usize % of.len()].map(|c| c * light)
}

/// A flat weathered flagstone cap on the top of a wall, from one place to the next (IMG_7063, IMG_7089).
fn capstone(s: &mut Scene, from: Vec3, to: Vec3) {
    // Two overlapping split flagstones, flatter and wider than boulders.
    let split = 0.35 + 0.3 * s.random();
    for (a, b) in [(from, from.lerp(to, split)), (from.lerp(to, split), to)] {
        let (rgb, seed, tall) = (shade(s, &STONES), seed(s), 0.068 + 0.036 * s.random());
        let long = Vec2::new(b.x - a.x, b.z - a.z);
        s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
            let mut one = crate::batch::Batch::default();
            rough::stone(
                &mut one,
                Vec3::ZERO,
                Vec3::new(long.length() * 0.60, tall, 0.36),
                seed,
            );
            batch.append_at(
                one,
                Transform::from_translation((a + b) / 2.0 + Vec3::Y * 0.01)
                    .with_rotation(Quat::from_rotation_y(-long.to_angle())),
            );
        });
    }
}

/// The stones in the face of a wall between two places: from `foot` up, `high` metres.
fn face(s: &mut Scene, a: Vec2, b: Vec2, side: f32, foot: f32, high: f32) {
    let (along, long) = ((b - a).normalize(), a.distance(b));
    let (level, out) = (Vec3::new(along.x, 0.0, along.y), along.perp() * side);
    let rows = (high / 0.27).round().max(0.0) as usize;
    for row in 0..rows {
        // Of two stones side by side one is longer, and the joints of a row are not over those of the one below.
        let split = 0.32 + 0.36 * s.random();
        for (from, to) in [(0.0, split), (split, 1.0)] {
            let p = a + along * long * (from + to) / 2.0 + out * 0.17;
            let (rgb, seed) = (shade(s, &STONES), seed(s));
            let size = Vec3::new(
                long * (to - from) * 1.02,
                high / rows as f32 * (0.95 + 0.2 * s.random()),
                0.06 + 0.09 * s.random(),
            );
            let at = Vec3::new(
                p.x,
                foot + (row as f32 + 0.5) * high / rows as f32 + (s.random() - 0.5) * 0.04,
                p.y,
            );
            s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
                rough::set_stone(batch, at, level, Vec3::new(out.x, 0.0, out.y), size, seed)
            });
        }
    }
}

/// A row of bricks on edge at the front of a step whose top is at `y`: some are worn down, some stand out, some are gone from their line.
pub fn nose(s: &mut Scene, middle: Vec2, y: f32, along: Vec2, side: Vec2, wide: f32) {
    let count = (wide / 0.105) as usize;
    for k in 0..count {
        let p = middle + side * ((k as f32 + 0.5) / count as f32 - 0.5) * wide
            - along * 0.02 * s.random();
        let (rgb, drop, lean) = (
            shade(s, &BRICKS),
            0.012 * s.random(),
            (s.random() - 0.5) * 0.09,
        );
        let ahead = Vec2::from_angle(lean).rotate(along);
        s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
            batch.block(
                Vec3::new(p.x, y - 0.041 - drop, p.y),
                Vec3::new(ahead.x, 0.0, ahead.y),
                Vec3::new(0.2, 0.1, wide / count as f32 - 0.012),
            )
        });
    }
}

/// How low the face of a wall can be seen at a place beside it.
fn seen_from(p: Vec2) -> f32 {
    let dug = water::all()
        .find(|basin| basin.holds(p))
        .map(|basin| basin.bed);
    let dug = dug.or_else(|| {
        stairs::cellars()
            .into_iter()
            .chain(crossings::cellars())
            .find(|(plan, _)| contains(plan, p))
            .map(|(_, bed)| bed + 0.2)
    });
    dug.unwrap_or_else(|| map::ground(p))
}

pub fn draw(s: &mut Scene) {
    // Stones of all sizes set in the faces of the high walls, wherever those can be seen, and a row along the top.
    for (i, wall) in rubble().enumerate() {
        s.group(format!("retaining-wall-{:02}", i + 1));
        for (a, b, top) in cut(wall) {
            let (along, middle) = ((b - a).normalize(), (a + b) / 2.0);
            for side in [-1.0, 1.0] {
                let foot = seen_from(middle + along.perp() * side * 0.45).max(wall.1);
                face(s, a, b, side, foot, top[0].min(top[1]) - 0.06 - foot);
            }
            capstone(s, Vec3::new(a.x, top[0], a.y), Vec3::new(b.x, top[1], b.y));
        }
    }
    for (i, (line, high)) in low_walls().into_iter().enumerate() {
        s.group(match i {
            1 | 8 => "bridge-01".into(),
            0 | 7 => "brick-bridge".into(),
            _ => format!("low-wall-{:02}", i + 1),
        });
        for (a, b) in pieces(&line) {
            let low = map::ground(a).min(map::ground(b)) - 0.05;
            for side in [-1.0, 1.0] {
                face(
                    s,
                    a,
                    b,
                    side,
                    low,
                    map::ground((a + b) / 2.0) + high - 0.08 - low,
                );
            }
            capstone(s, up(a, high), up(b, high));
        }
    }
    for (index, (at, facing, mat)) in BENCHES.into_iter().enumerate() {
        s.group(format!("bench-{:02}", index + 1));
        shared::furniture::benches::slatted(s, at, facing, mat);
    }
    s.group("granite-edging");
    // Granite along the edges of the brick walks.
    let west_pool = rough::ribbon(water::WEST_POOL_WALK, water::WEST_POOL_WIDE)
        .swap_remove(0)
        .1;
    for (trim_joint, line, side) in [
        (true, MAIN_WALK),
        (false, &EAST_WALK[..5]),
        (false, &EAST_WALK[5..]),
    ]
    .into_iter()
    .flat_map(|(trim_joint, line)| [(trim_joint, line, -1.0), (trim_joint, line, 1.0)])
    {
        for (a, b) in pieces(&beside(line, side * (WIDE / 2.0 + 0.12))) {
            // The bridge has walls of its own, and the stream runs there.
            let middle = (a + b) / 2.0;
            if middle.distance((BRIDGE[0] + BRIDGE[1]) / 2.0) > 3.4 {
                // Rough blocks as long as a hand or two, each a little out of line.
                for k in 0..4 {
                    let (rx, rz, r_light, r_tall, r_wide) =
                        (s.random(), s.random(), s.random(), s.random(), s.random());
                    let (mut p_from, mut p_to) =
                        (a.lerp(b, k as f32 / 4.0), a.lerp(b, (k + 1) as f32 / 4.0));
                    let wide = 0.22 + 0.05 * r_wide;
                    if trim_joint && middle.distance(MAIN_WALK[0]) < 4.5 {
                        let Some(clipped) = clip_curb(
                            p_from,
                            p_to,
                            wide * 0.5 + 0.01,
                            &[crossings::COURTS[0], &west_pool],
                        ) else {
                            continue;
                        };
                        (p_from, p_to) = clipped;
                    }
                    let (from, to) = (up(p_from, 0.06), up(p_to, 0.06));
                    let slope = (to - from).normalize();
                    let above = (Vec3::Y - slope * slope.y
                        + Vec3::new(rx - 0.5, 0.0, rz - 0.5) * 0.12)
                        .normalize();
                    let slope = above.cross(slope).cross(above).normalize();
                    let light = 0.85 + 0.3 * r_light;
                    let size = Vec3::new(from.distance(to) * 0.95, 0.22 + 0.03 * r_tall, wide);
                    s.real(
                        Mat::RealGranite,
                        [light, light, light * 0.97],
                        Vec2::X,
                        |batch| batch.tilted_block((from + to) / 2.0, slope, above, size),
                    );
                }
            }
        }
    }
    s.group("grate");
    grate(s);
    s.group("field-stones");
    // Field stones that lie on the steep banks among the leaves.
    for _ in 0..900 {
        let p = vec2(-899.0 + 115.0 * s.random(), 364.0 + 76.0 * s.random());
        if map::ground_normal(p).y < 0.93
            && contains(PLANTED, p)
            && !paved(p)
            && !water::near(p, 0.5)
            && s.random() < 0.4
        {
            let size = 0.08 + 0.2 * s.random() * s.random();
            rock(s, p, size);
        }
    }
    s.group("brick-steps");
    for seg in flight_segments() {
        let rise = (map::ground(seg.b) - map::ground(seg.a)).abs();
        let count = (rise / 0.16).round().max(2.0) as usize;
        let along = (seg.b - seg.a).normalize();
        let [r0, r1, l1, l0] = seg.step;
        let y_a = map::ground(seg.a) + seg.foot_walk_y;
        let y_b = map::ground(seg.b) + seg.head_walk_y;
        let denom = if seg.climbs && seg.seal_b.is_none() {
            count as f32
        } else {
            (count + 1) as f32
        };
        for i in 0..count {
            let (t0, t1) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            // Each step has sunk a little in its own way.
            let sunk = 0.015 * s.random();
            let light = 0.85 + 0.25 * s.random();
            let tread_top = y_a + (y_b - y_a) * ((i + 1) as f32 / denom) - sunk;
            let step_plan = wound(vec![
                r0.lerp(r1, t0).into(),
                r0.lerp(r1, t1).into(),
                l0.lerp(l1, t1).into(),
                l0.lerp(l1, t0).into(),
            ]);
            s.real(Mat::RealWalk, WARM.map(|c| c * light), along, |batch| {
                batch.walls(&step_plan, tread_top - 0.55, tread_top);
                batch.sheet(&step_plan, tread_top, true);
                batch.sheet(&step_plan, tread_top - 0.55, false);
            });
            let (climbs, t_front) = if seg.climbs { (1.0, t0) } else { (-1.0, t1) };
            let (rf, lf) = (r0.lerp(r1, t_front), l0.lerp(l1, t_front));
            let front_mid = (rf + lf) / 2.0;
            let miter_side = (lf - rf).normalize();
            nose(
                s,
                front_mid + along * climbs * 0.09,
                tread_top + 0.01,
                along * climbs,
                miter_side,
                2.18,
            );
        }
    }
}

/// Where the iron grate crosses the walk, and the way that the walk goes there.
const GRATE: (Vec2, Vec2) = (vec2(-850.7, 407.75), vec2(-0.608, 0.794));

/// A gutter under a row of square iron grates.
fn grate(s: &mut Scene) {
    const PLATES: usize = 6;
    let (middle, along) = GRATE;
    let (side, wide) = (along.perp(), WIDE / PLATES as f32);
    let ahead = Vec3::new(along.x, 0.0, along.y);
    s.mat(Mat::Rubber)
        .block(up(middle, 0.022), ahead, Vec3::new(0.3, 0.03, WIDE));
    let iron = s.mat(Mat::Metal);
    for plate in 0..PLATES {
        let at = middle + side * (plate as f32 + 0.5 - PLATES as f32 / 2.0) * wide;
        // The frame, a bar down its middle, and the bars between the slots.
        for by in [-0.5, 0.0, 0.5] {
            iron.block(
                up(at + side * by * (wide - 0.03), 0.034),
                ahead,
                Vec3::new(0.3, 0.02, 0.026),
            );
        }
        for k in 0..7 {
            iron.block(
                up(at + along * (k as f32 - 3.0) * 0.046, 0.033),
                ahead,
                Vec3::new(0.02, 0.02, wide - 0.02),
            );
        }
    }
}

/// Clips a curb block's centerline segment outside convex concrete polygons across its width.
fn clip_curb(
    p_from: Vec2,
    p_to: Vec2,
    half_wide: f32,
    holes: &[&[[f32; 2]]],
) -> Option<(Vec2, Vec2)> {
    let seg = p_to - p_from;
    let len = seg.length();
    if len < 0.06 {
        return None;
    }
    let perp = (seg / len).perp();
    let pad_u = 0.01 / len;
    let (mut u0, mut u1) = (0.0_f32, 1.0_f32);
    for &hole in holes {
        let middle = hole.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / hole.len() as f32;
        for s in [-half_wide, 0.0, half_wide] {
            let q0 = p_from + perp * s;
            let (mut enter, mut exit) = (f32::NEG_INFINITY, f32::INFINITY);
            let mut misses = false;
            for i in 0..hole.len() {
                let a = Vec2::from(hole[i]);
                let b = Vec2::from(hole[(i + 1) % hole.len()]);
                let mut inward = (b - a).perp();
                if inward.dot(middle - a) < 0.0 {
                    inward = -inward;
                }
                let num = inward.dot(a - q0);
                let den = inward.dot(seg);
                if den.abs() < 1e-6 {
                    if num > 0.0 {
                        misses = true;
                        break;
                    }
                } else {
                    let t = num / den;
                    if den > 0.0 {
                        enter = enter.max(t);
                    } else {
                        exit = exit.min(t);
                    }
                }
            }
            if !misses && enter <= exit {
                let (lo, hi) = (enter - pad_u, exit + pad_u);
                if hi > u0 && lo < u1 {
                    if lo <= u0 && hi >= u1 {
                        return None;
                    } else if lo <= u0 {
                        u0 = hi;
                    } else if hi >= u1 || lo - u0 >= u1 - hi {
                        u1 = lo;
                    } else {
                        u0 = hi;
                    }
                }
            }
        }
    }
    if (u1 - u0) * len < 0.06 {
        None
    } else if u0 == 0.0 && u1 == 1.0 {
        Some((p_from, p_to))
    } else {
        Some((p_from.lerp(p_to, u0), p_from.lerp(p_to, u1)))
    }
}

fn cut(wall: &Rubble) -> Vec<(Vec2, Vec2, [f32; 2])> {
    wall.0
        .windows(2)
        .flat_map(|w| {
            let (a, b) = (vec2(w[0][0], w[0][1]), vec2(w[1][0], w[1][1]));
            let count = (a.distance(b) / 0.8).ceil().max(1.0) as usize;
            let share = move |i: usize| i as f32 / count as f32;
            let top = move |i: usize| w[0][2] + (w[1][2] - w[0][2]) * share(i);
            (0..count).map(move |i| {
                (
                    a.lerp(b, share(i)),
                    a.lerp(b, share(i + 1)),
                    [top(i), top(i + 1)],
                )
            })
        })
        .collect()
}

// Public collision recipe from mandatoryfuntime decc4d67 (MIT).
pub fn felt() -> Vec<(Plan, f32, f32)> {
    let around = |a: Vec2, b: Vec2| {
        let (middle, side) = ((a + b) / 2.0, (b - a).normalize().perp());
        let heights = [
            a,
            b,
            middle + side,
            middle - side,
            a + side,
            a - side,
            b + side,
            b - side,
        ]
        .map(map::ground);
        heights
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), &y| {
                (low.min(y), high.max(y))
            })
    };
    let all = low_walls();
    let low = all.iter().flat_map(|(line, _)| pieces(line)).map(|(a, b)| {
        let (low, high) = around(a, b);
        (wound(Model::band(a, b, 0.4)), low - 1.0, high + 1.4)
    });
    let high = rubble()
        .flat_map(|wall| cut(wall).into_iter().map(|piece| (piece, wall.1)))
        .map(|((a, b, top), foot)| {
            (
                wound(Model::band(a, b, 0.42)),
                foot,
                around(a, b).1.max(top[0]).max(top[1]) + 1.2,
            )
        });
    low.chain(high).collect()
}
