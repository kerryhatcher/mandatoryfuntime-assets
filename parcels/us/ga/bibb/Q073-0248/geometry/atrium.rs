// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The hall under the skylight, in the middle of the block of 1979: round brick planters below, and over them a curved
//! bridge for the staff behind walls of glass. The owner's photos of December 2026 show all of it. The skylight was measured
//! on the roof; the rest was scaled from the photos.

use super::{rooms::*, *};

/// The middle of the round floor between the planters.
const MIDDLE: [f32; 2] = [-945.65, 253.0];
/// The planters' inner and outer edge, their rim, and the angles that each of them runs between, in degrees.
const PLANTER: [f32; 2] = [2.15, 3.2];
const RIM: f32 = 0.55;
const PLANTERS: [[f32; 2]; 4] = [[22.0, 72.0], [108.0, 158.0], [202.0, 252.0], [288.0, 338.0]];
/// The cream band round the opening in the third floor, under the glass.
const BAND: [f32; 2] = [THIRD - 0.95, THIRD + 0.15];
/// The height of the skylight's glass at the core and at its lower edge.
const GLASS: [f32; 2] = [49.0, 47.2];
/// The bridge's middle line, from the story corner's door to the one in the west, and its branch to the offices.
const BRIDGE: [[f32; 2]; 4] = [
    [-940.9, 251.3],
    [-944.6, 250.7],
    [-946.6, 255.3],
    [-950.4, 254.6],
];
const BRANCH: [[f32; 2]; 4] = [
    [-945.5, 253.2],
    [-944.9, 254.6],
    [-944.2, 255.4],
    [-944.2, 256.6],
];
const BRIDGE_WIDE: f32 = 1.5;

fn round([u, v]: [f32; 2], radius: f32, degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [u + radius * cos, v + radius * sin]
}

/// A part of a ring, in pieces of about ten degrees.
pub(super) fn ring(
    m: &mut Model,
    mat: Mat,
    middle: [f32; 2],
    [inner, outer]: [f32; 2],
    [from, to]: [f32; 2],
    [low, high]: [f32; 2],
    solid: bool,
) {
    let count = ((to - from) / 10.0).round().max(1.0) as usize;
    for i in 0..count {
        let [a, b] = [i, i + 1].map(|k| from + (to - from) * k as f32 / count as f32);
        let plan = FRAME.outline(&[
            round(middle, inner, a),
            round(middle, outer, a),
            round(middle, outer, b),
            round(middle, inner, b),
        ]);
        if solid {
            m.solid(mat, plan, low, high)
        } else {
            m.show(mat, plan, low, high)
        }
    }
}

/// Points along a curve that starts and ends at the first and last of four, and is drawn towards the others.
fn curve(p: [[f32; 2]; 4], count: usize) -> Vec<Vec2> {
    let p = p.map(|[u, v]| FRAME.at(u, v));
    (0..=count)
        .map(|i| {
            let t = i as f32 / count as f32;
            let s = 1.0 - t;
            p[0] * (s * s * s)
                + p[1] * (3.0 * s * s * t)
                + p[2] * (3.0 * s * t * t)
                + p[3] * (t * t * t)
        })
        .collect()
}

/// The two edges of a strip along a line of points.
fn edges(line: &[Vec2], wide: f32) -> [Vec<Vec2>; 2] {
    [-0.5, 0.5].map(|side| {
        (0..line.len())
            .map(|i| {
                let way =
                    (line[(i + 1).min(line.len() - 1)] - line[i.saturating_sub(1)]).normalize();
                line[i] + way.perp() * wide * side
            })
            .collect()
    })
}

pub(super) fn build(m: &mut Model) {
    m.indoors(inside);
    let [u0, v0, u1, v1] = ATRIUM;
    // The ceiling round the skylight, its shaft up to the roof, and the beams across it.
    let [a, b, c, d] = SKYLIGHT;
    let y = CEILINGS[2];
    for plan in [[u0, v0, a, v1], [c, v0, u1, v1], [a, d, c, v1]] {
        m.show(Mat::Trim, FRAME.rect(plan), y, y + 0.03);
    }
    m.show(
        Mat::Trim,
        FRAME.rect([a - 0.12, b, a, d + 0.12]),
        y + 0.03,
        BLOCK_ROOF + 0.1,
    );
    m.show(
        Mat::Trim,
        FRAME.rect([c, b, c + 0.12, d + 0.12]),
        y + 0.03,
        BLOCK_ROOF + 0.1,
    );
    m.show(
        Mat::Trim,
        FRAME.rect([a, d, c, d + 0.12]),
        y + 0.03,
        GLASS[1],
    );
    for i in 0..5 {
        let u = a + 0.6 + (c - a - 1.2) * i as f32 / 4.0;
        m.show(
            Mat::Pine,
            FRAME.rect([u - 0.08, b, u + 0.08, d]),
            y - 0.02,
            y + 0.5,
        );
    }
    for plan in [
        [a - 0.1, b, a, d + 0.1],
        [c, b, c + 0.1, d + 0.1],
        [a, d, c, d + 0.1],
    ] {
        m.show(Mat::Pine, FRAME.rect(plan), y - 0.05, y);
    }
}

fn inside(m: &mut Model) {
    let [u0, v0, u1, v1] = ATRIUM;
    // Below: the round floor, and the planters with bark in them.
    m.show(
        Mat::Charcoal,
        FRAME.outline(
            &(0..36)
                .map(|i| round(MIDDLE, PLANTER[0], i as f32 * 10.0))
                .collect::<Vec<_>>(),
        ),
        SECOND,
        SECOND + 0.008,
    );
    for angles in PLANTERS {
        let [inner, outer] = PLANTER;
        ring(
            m,
            Mat::RedBrick,
            MIDDLE,
            [inner, inner + 0.2],
            angles,
            [SECOND, SECOND + RIM],
            true,
        );
        ring(
            m,
            Mat::RedBrick,
            MIDDLE,
            [outer - 0.2, outer],
            angles,
            [SECOND, SECOND + RIM],
            true,
        );
        ring(
            m,
            Mat::Mulch,
            MIDDLE,
            [inner + 0.2, outer - 0.2],
            angles,
            [SECOND, SECOND + RIM - 0.08],
            true,
        );
        for (end, way) in [(angles[0], 1.0), (angles[1], -1.0)] {
            ring(
                m,
                Mat::RedBrick,
                MIDDLE,
                [inner + 0.2, outer - 0.2],
                [end.min(end + way * 4.0), end.max(end + way * 4.0)],
                [SECOND + RIM - 0.08, SECOND + RIM],
                false,
            );
        }
    }

    // Round the opening of the third floor: the cream band, and glass in black frames on it.
    let glass = [BAND[1], CEILINGS[2]];
    for u in [u0, u1] {
        m.solid(
            Mat::Cream,
            FRAME.rect([u - 0.1, v0, u + 0.1, v1 + 0.1]),
            BAND[0],
            BAND[1],
        );
        glazed(m, false, u, [v0, v1], glass, 1.2);
    }
    m.solid(
        Mat::Cream,
        FRAME.rect([u0 + 0.1, v1 - 0.1, u1 - 0.1, v1 + 0.1]),
        BAND[0],
        BAND[1],
    );
    glazed(m, true, v1, [u0, u1], glass, 1.2);
    // The bridge: carpet over a white slab. It is locked, and nobody can get at it.
    for line in [curve(BRIDGE, 24), curve(BRANCH, 10)] {
        let [left, right] = edges(&line, BRIDGE_WIDE);
        // The branch lies a little lower, so that the two do not flicker where they meet.
        let drop = if line.len() < 20 { 0.006 } else { 0.0 };
        for i in 0..line.len() - 1 {
            let plan: Vec<[f32; 2]> = [left[i], left[i + 1], right[i + 1], right[i]]
                .map(Into::into)
                .to_vec();
            m.show(
                Mat::Trim,
                plan.clone(),
                THIRD - 0.28 + drop,
                THIRD - 0.02 - drop,
            );
            m.show(Mat::Shingle, plan, THIRD - 0.02 - drop, THIRD - drop);
        }
    }
    for [u, v] in [[-948.6, 251.4], [-945.6, 255.6], [-942.4, 253.4]] {
        m.light(FRAME.at(u, v), THIRD - 0.6, 45_000.0, 9.0);
    }
    m.light(FRAME.at(-945.6, 252.0), 45.0, 80_000.0, 12.0);
}

/// A round pot of concrete, and what grows in it.
fn plant(s: &mut Scene, [u, v]: [f32; 2], foot: f32, high: f32, wide: f32) {
    let p = FRAME.at(u, v);
    let count = (wide * 14.0) as usize;
    for i in 0..count {
        let way = Vec2::from_angle(i as f32 * 2.4) * wide * (0.25 + 0.5 * s.random());
        let up = high * (0.45 + 0.4 * s.random());
        let mat = if i % 3 == 0 {
            Mat::FreshLeaf
        } else {
            Mat::DarkLeaf
        };
        s.mat(mat).tuft(
            Vec3::new(p.x + way.x, foot + up, p.y + way.y),
            Vec3::new(wide * 0.3, high * 0.32, wide * 0.3),
        );
    }
}

/// A steel bar between two points.
fn bar(s: &mut Scene, mat: Mat, a: Vec3, b: Vec3, size: f32) {
    let along = (b - a).normalize();
    let up = if along.y.abs() > 0.99 {
        Vec3::X
    } else {
        (Vec3::Y - along * along.y).normalize()
    };
    s.mat(mat).tilted_block(
        (a + b) / 2.0,
        along,
        up,
        Vec3::new(a.distance(b), size, size),
    );
}

pub(super) fn draw(s: &mut Scene) {
    s.indoors(draw_inside);
    // The skylight: glass that leans on the core, in dark bars, with a pane at each end.
    let [a, b, c, d] = SKYLIGHT;
    let at = |u: f32, t: f32, up: f32| {
        let p = FRAME.at(u, b + (d - b) * t);
        Vec3::new(p.x, GLASS[0] + (GLASS[1] - GLASS[0]) * t + up, p.y)
    };
    let slope = (at(a, 1.0, 0.0) - at(a, 0.0, 0.0)).normalize();
    let out = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y)
        .cross(slope)
        .normalize();
    let out = if out.y < 0.0 { -out } else { out };
    let pane = [
        at(a, 0.0, 0.0),
        at(c, 0.0, 0.0),
        at(c, 1.0, 0.0),
        at(a, 1.0, 0.0),
    ];
    let low = |u: f32, t: f32| at(u, t, 0.0).with_y(BLOCK_ROOF + 0.1);
    for way in [out, -out] {
        s.mat(Mat::ClearGlass).quad(pane, way);
    }
    for (u, way) in [(a, -1.0), (c, 1.0)] {
        let side = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y) * way;
        for face in [side, -side] {
            s.mat(Mat::ClearGlass).quad(
                [at(u, 0.0, 0.0), at(u, 1.0, 0.0), low(u, 1.0), low(u, 0.0)],
                face,
            );
        }
    }
    for i in 0..=6 {
        let u = a + (c - a) * i as f32 / 6.0;
        bar(s, Mat::Metal, at(u, 0.0, 0.02), at(u, 1.0, 0.02), 0.06);
    }
    bar(s, Mat::Metal, at(a, 1.0, 0.0), at(c, 1.0, 0.0), 0.08);
}

fn draw_inside(s: &mut Scene) {
    // Hexagons of red-brown tile, with dark joints between them.
    const SIDE: f32 = 0.15;
    let (across, down) = (SIDE * 3f32.sqrt(), SIDE * 1.5);
    let reach = PLANTER[0] - SIDE;
    for row in -10i32..=10 {
        for k in -9i32..=9 {
            let [x, y] = [
                (k as f32 + if row % 2 == 0 { 0.0 } else { 0.5 }) * across,
                row as f32 * down,
            ];
            if x.hypot(y) < reach {
                let outline: Vec<[f32; 2]> = (0..6)
                    .map(|i| {
                        round(
                            [MIDDLE[0] + x, MIDDLE[1] + y],
                            SIDE - 0.008,
                            30.0 + i as f32 * 60.0,
                        )
                    })
                    .collect();
                s.mat(Mat::Terracotta).sheet(
                    &crate::kit::wound(FRAME.outline(&outline)),
                    SECOND + 0.012,
                    true,
                );
            }
        }
    }
    let bed = (PLANTER[0] + PLANTER[1]) / 2.0;
    for (k, [from, to]) in PLANTERS.into_iter().enumerate() {
        for i in 0..4 {
            let at = round(MIDDLE, bed, from + (to - from) * (i as f32 + 0.5) / 4.0);
            // Two of the planters have a round pot with a large plant in the middle.
            if k % 2 == 0 && i == 1 {
                s.shaft(
                    Mat::Concrete,
                    FRAME.at(at[0], at[1]),
                    (SECOND + 0.45, SECOND + 1.0),
                    (0.3, 0.36),
                );
                plant(s, at, SECOND + 1.0, 1.5, 0.5);
            } else {
                plant(s, at, SECOND + 0.42, 0.75, 0.42);
            }
        }
    }

    // White curtains behind the glass, drawn half way in most of the panes.
    let [u0, v0, u1, v1] = ATRIUM;
    let fronts = [
        (Front::at_u(&FRAME, u1 + 0.09, true), [v0, v1]),
        (Front::at_u(&FRAME, u0 - 0.09, false), [v0, v1]),
        (Front::at_v(&FRAME, v1 + 0.09, true), [u0, u1]),
    ];
    for (front, [from, to]) in fronts {
        let panes = ((to - from) / 1.2).round() as usize;
        let wide = (to - from) / panes as f32;
        for i in (0..panes).filter(|i| i % 3 != 1) {
            for fold in 0..6 {
                let along = from + wide * i as f32 + 0.12 + fold as f32 * 0.16;
                s.on_front(
                    Mat::Trim,
                    front,
                    along,
                    (BAND[1] + 0.02, CEILINGS[2] - 0.05),
                    0.12,
                    0.0,
                    if fold % 2 == 0 { 0.05 } else { 0.025 },
                );
            }
        }
    }
    // The staff's doors to the bridge are panes with a lock rail.
    for (front, along) in [
        (Front::at_u(&FRAME, u1 + 0.06, true), BRIDGE[0][1]),
        (Front::at_u(&FRAME, u0 + 0.06, true), BRIDGE[3][1]),
        (Front::at_v(&FRAME, v1 - 0.06, false), BRANCH[3][0]),
    ] {
        for (aside, y, wide, high) in [
            (-0.5, 1.2, 0.07, 2.1),
            (0.5, 1.2, 0.07, 2.1),
            (0.0, 2.2, 1.07, 0.08),
            (0.0, 1.1, 0.93, 0.1),
        ] {
            s.on_front(
                Mat::Metal,
                front,
                along + aside,
                (THIRD + y - high / 2.0, THIRD + y + high / 2.0),
                wide,
                0.0,
                0.03,
            );
        }
    }

    // The bridge's black railings, and the thin rods that it hangs on.
    let (main, branch) = (curve(BRIDGE, 24), curve(BRANCH, 10));
    let near = |p: Vec2, line: &[Vec2]| {
        line.iter()
            .any(|q| q.distance(p) < BRIDGE_WIDE / 2.0 - 0.02)
    };
    for (line, other) in [(&main, &branch), (&branch, &main)] {
        for edge in edges(line, BRIDGE_WIDE - 0.08) {
            for (i, pair) in edge.windows(2).enumerate() {
                // The way from one to the other is open.
                if near(pair[0], other) || near(pair[1], other) {
                    continue;
                }
                let at = |p: Vec2, y: f32| Vec3::new(p.x, THIRD + y, p.y);
                for (y, size) in [(1.05, 0.05), (0.1, 0.03)] {
                    bar(s, Mat::Metal, at(pair[0], y), at(pair[1], y), size);
                }
                let count = (pair[0].distance(pair[1]) / 0.13).round().max(1.0) as usize;
                for k in 0..count {
                    let p = pair[0].lerp(pair[1], k as f32 / count as f32);
                    bar(s, Mat::Metal, at(p, 0.0), at(p, 1.05), 0.016);
                }
                if i % 6 == 2 {
                    bar(
                        s,
                        Mat::Metal,
                        at(pair[0], 1.05),
                        at(pair[0], CEILINGS[2] - THIRD),
                        0.02,
                    );
                }
            }
        }
    }
    // Black lamps under it.
    for p in main.iter().skip(3).step_by(5) {
        s.shaft(Mat::Metal, *p, (THIRD - 0.62, THIRD - 0.28), (0.08, 0.08));
        s.shaft(
            Mat::SignGlow,
            *p,
            (THIRD - 0.63, THIRD - 0.62),
            (0.06, 0.06),
        );
    }

    // The dark window and the door in the brick over the bridge.
    let brick = Front::at_v(&FRAME, v0, true);
    s.on_front(
        Mat::Metal,
        brick,
        -947.6,
        (THIRD + 0.9, THIRD + 2.3),
        1.3,
        0.0,
        0.03,
    );
    s.on_front(
        Mat::Glass,
        brick,
        -947.6,
        (THIRD + 0.97, THIRD + 2.23),
        1.16,
        0.03,
        0.01,
    );
    s.on_front(
        Mat::Metal,
        brick,
        -942.3,
        (THIRD, THIRD + 2.15),
        1.0,
        0.0,
        0.04,
    );
}
