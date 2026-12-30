//! The two L-shaped stairs up to the porch, and the wheelchair ramp on the western wing. What is drawn,
//! walked on and walked into all come from the numbers here.

use super::{hall::*, shapes::rectangle, *};

const RISE: f32 = 1.7;
/// The lower flight climbs from here towards the corner of the block, to the landing.
const STEPS_FROM: f32 = -179.1;
const STEPS_TO: f32 = -176.2;
const OUTER: f32 = -173.65;
const NEAR: f32 = 350.2;
const INNER: f32 = 352.0;
const UPPER_END: f32 = 353.75;
const TOP_END: f32 = 355.7;

/// The newel pedestal by the foot of each stair, east side.
pub const NEWEL: Vec2 = Vec2::new(-178.7, 349.8);

/// An x of the eastern stair, as it is on the east (`side` 1) or in the mirror on the west (-1).
pub fn mirrored(x: f32, side: f32) -> f32 {
    if side > 0.0 { x } else { -371.5 - x }
}

fn span(x0: f32, x1: f32, side: f32) -> [f32; 2] {
    let [a, b] = [mirrored(x0, side), mirrored(x1, side)];
    [a.min(b), a.max(b)]
}

/// The wheelchair ramp: a deck at the height of the porch, and a slope running west to the ground.
const DECK: [f32; 4] = [-200.15, 353.5, -197.55, 356.3];
const RAMP_Z: [f32; 2] = [353.5, 355.1];
const RAMP_FOOT: f32 = -209.0;

fn ramp_foot_height() -> f32 {
    ground_at(RAMP_FOOT, 354.3).min(PORCH)
}

/// Something upright and thin along a line, from below the ground to heights at its ends.
struct Balustrade {
    from: Vec2,
    to: Vec2,
    tops: [f32; 2],
}

/// The solid sides of the stairs.
fn balustrades() -> Vec<Balustrade> {
    let mut all = Vec::new();
    for side in [-1.0, 1.0] {
        let p = |x: f32, z: f32| Vec2::new(mirrored(x, side), z);
        let mut add = |from: Vec2, to: Vec2, h0: f32, h1: f32| {
            all.push(Balustrade {
                from,
                to,
                tops: [h0, h1],
            })
        };
        add(p(STEPS_FROM, NEAR), p(STEPS_TO, NEAR), 0.55, RISE + 0.6);
        add(p(STEPS_TO, NEAR), p(OUTER, NEAR), RISE + 0.6, RISE + 0.6);
        add(p(OUTER, NEAR), p(OUTER, INNER), RISE + 0.6, RISE + 0.6);
        add(p(OUTER, INNER), p(OUTER, UPPER_END), RISE + 0.6, PORCH + 0.6);
        add(p(OUTER, UPPER_END), p(OUTER, TOP_END), PORCH + 0.6, PORCH + 0.6);
    }
    all
}

impl Scene {
    pub(super) fn ch_stairs(&mut self) {
        for side in [-1.0, 1.0] {
            // Ten steps up to the landing, eight more to the top.
            for i in 0..10 {
                let run = (STEPS_TO - STEPS_FROM) / 10.0;
                let x = span(STEPS_FROM + i as f32 * run, STEPS_TO, side);
                self.ch_cuboid(0xb9b2a3, x, [NEAR, INNER], [-1.0, (i + 1) as f32 * RISE / 10.0]);
                let nose = span(
                    STEPS_FROM + i as f32 * run - 0.03,
                    STEPS_FROM + i as f32 * run + 0.05,
                    side,
                );
                let top = (i + 1) as f32 * RISE / 10.0;
                self.ch_cuboid(TRIM, nose, [NEAR, INNER], [top - 0.05, top + 0.004]);
            }
            self.ch_cuboid(0xb9b2a3, span(STEPS_TO, OUTER, side), [NEAR, INNER], [-1.0, RISE]);
            for i in 0..8 {
                let run = (UPPER_END - INNER) / 8.0;
                let top = RISE + (i + 1) as f32 * (PORCH - RISE) / 8.0;
                let z = INNER + i as f32 * run;
                // It stops at the porch and just short of the ends of the stair's sides.
                self.ch_cuboid(0xb9b2a3, span(-176.2, OUTER, side), [z, TOP_END - 0.01], [-1.0, top]);
                self.ch_cuboid(
                    TRIM,
                    span(-176.3, OUTER, side),
                    [z - 0.03, z + 0.05],
                    [top - 0.05, top + 0.004],
                );
            }
            // The handrails.
            let x = |x: f32| mirrored(x, side);
            for z in [NEAR + 0.2, INNER - 0.1] {
                self.ch_bar(IRON, at(x(STEPS_FROM), z, 1.07), at(x(STEPS_TO), z, RISE + 0.9), 0.06);
                for t in [0.0, 0.5, 1.0] {
                    let (px, h) = (STEPS_FROM + (STEPS_TO - STEPS_FROM) * t, 0.17 + (RISE - 0.17) * t);
                    self.ch_bar(IRON, at(x(px), z, h), at(x(px), z, h + 0.9), 0.045);
                }
                self.ch_bar(IRON, at(x(STEPS_FROM), z, 0.62), at(x(STEPS_TO), z, RISE + 0.45), 0.03);
            }
            let rail = -176.3;
            self.ch_bar(
                IRON,
                at(x(rail), INNER, RISE + 0.9),
                at(x(rail), UPPER_END, PORCH + 0.9),
                0.06,
            );
            self.ch_bar(
                IRON,
                at(x(rail), INNER, RISE),
                at(x(rail), UPPER_END, PORCH + 0.9),
                0.03,
            );
            self.ch_bar(
                IRON,
                at(x(rail), INNER, RISE + 0.9),
                at(x(rail), UPPER_END, PORCH),
                0.03,
            );
            for (z, h) in [(INNER, RISE), (UPPER_END, PORCH)] {
                self.ch_bar(IRON, at(x(rail), z, h), at(x(rail), z, h + 0.9), 0.05);
            }
        }
        // The cream sides, with their sunk panels and a coping.
        for side in balustrades() {
            let edge = (side.to - side.from).normalize().perp() * 0.12;
            let plan = [side.from - edge, side.from + edge, side.to + edge, side.to - edge];
            let [h0, h1] = side.tops;
            self.ch_wedge(WALL, plan, -1.0, [h0, h0, h1, h1]);
            let end = side.to + (side.to - side.from).normalize() * 0.02;
            self.ch_bar(
                TRIM,
                at(side.from.x, side.from.y, h0 + 0.04),
                at(end.x, end.y, h1 + 0.04),
                0.28,
            );
            let long = side.from.distance(side.to);
            let panels = (long / 0.95).round().max(1.0) as usize;
            for i in 0..panels {
                let [t0, t1] = [(i as f32 + 0.18) / panels as f32, (i as f32 + 0.82) / panels as f32];
                for face in [-1.04, 1.04] {
                    let corner = |t: f32, drop: f32| {
                        let p = side.from.lerp(side.to, t) + edge * face;
                        at(p.x, p.y, h0 + (h1 - h0) * t - drop)
                    };
                    for (a, b) in [
                        (corner(t0, 0.2), corner(t1, 0.2)),
                        (corner(t0, 0.58), corner(t1, 0.58)),
                        (corner(t0, 0.2), corner(t0, 0.58)),
                        (corner(t1, 0.2), corner(t1, 0.58)),
                    ] {
                        self.ch_bar(LINE, a, b, 0.025);
                    }
                }
            }
        }
        // The pedestals, with their twin lamps.
        for side in [-1.0, 1.0] {
            let (x, z) = (mirrored(NEWEL.x, side), NEWEL.y);
            self.ch_cuboid(WALL, [x - 0.3, x + 0.3], [z - 0.3, z + 0.3], [-1.0, 1.1]);
            self.ch_cuboid(TRIM, [x - 0.36, x + 0.36], [z - 0.36, z + 0.36], [1.1, 1.2]);
            self.ch_lamp_post(x, z, 1.2);
        }
        self.ch_ramp();
    }

    /// A black post with two six-sided glass lanterns.
    fn ch_lamp_post(&mut self, x: f32, z: f32, foot: f32) {
        self.ch_round(IRON, x, z, [foot, foot + 0.12], [0.16, 0.12], 8);
        for lean in [-0.14, 0.14] {
            self.ch_bar(IRON, at(x + lean, z, foot + 0.1), at(x, z, foot + 1.0), 0.03);
        }
        self.ch_round(IRON, x, z, [foot + 0.1, foot + 1.75], [0.05, 0.035], 6);
        for side in [-0.34, 0.34] {
            self.ch_bar(IRON, at(x, z, foot + 1.45), at(x + side, z, foot + 1.68), 0.035);
            let x = x + side;
            self.ch_round(IRON, x, z, [foot + 1.66, foot + 1.74], [0.08, 0.12], 6);
            self.ch_round(0xc6d2d0, x, z, [foot + 1.74, foot + 2.12], [0.12, 0.22], 6);
            self.ch_round(IRON, x, z, [foot + 2.12, foot + 2.16], [0.25, 0.25], 6);
            self.ch_round(IRON, x, z, [foot + 2.16, foot + 2.34], [0.2, 0.05], 6);
            self.ch_round(IRON, x, z, [foot + 2.34, foot + 2.46], [0.035, 0.015], 6);
        }
    }

    fn ch_ramp(&mut self) {
        const RAIL: u32 = 0xdadcdc;
        let low = ramp_foot_height();
        // The stair's top step is in the same plane beside it.
        self.ch_cuboid(
            0xa8a8a4,
            [DECK[0], mirrored(-173.7, -1.0)],
            [DECK[1], WING_EDGE],
            [PORCH - 0.15, PORCH],
        );
        let slope = [
            Vec2::new(RAMP_FOOT, RAMP_Z[0]),
            Vec2::new(DECK[0], RAMP_Z[0]),
            Vec2::new(DECK[0], RAMP_Z[1]),
            Vec2::new(RAMP_FOOT, RAMP_Z[1]),
        ];
        self.ch_wedge(0xa8a8a4, slope, low - 1.0, [low, PORCH, PORCH, low]);
        for z in RAMP_Z {
            for h in [0.55, 1.0] {
                self.ch_bar(RAIL, at(RAMP_FOOT, z, low + h), at(DECK[0], z, PORCH + h), 0.05);
            }
            for i in 0..=7 {
                let t = i as f32 / 7.0;
                let (x, h) = (RAMP_FOOT + (DECK[0] - RAMP_FOOT) * t, low + (PORCH - low) * t);
                self.ch_bar(RAIL, at(x, z, h), at(x, z, h + 1.0), 0.05);
            }
        }
        for h in [0.55, 1.0] {
            self.ch_bar(
                RAIL,
                at(DECK[0], DECK[1], PORCH + h),
                at(DECK[2], DECK[1], PORCH + h),
                0.05,
            );
            self.ch_bar(
                RAIL,
                at(DECK[2], DECK[1], PORCH + h),
                at(DECK[2], 355.8, PORCH + h),
                0.05,
            );
        }
        for i in 0..=8 {
            let x = DECK[0] + (DECK[2] - DECK[0]) * i as f32 / 8.0;
            self.ch_bar(RAIL, at(x, DECK[1], PORCH), at(x, DECK[1], PORCH + 1.0), 0.035);
        }
        // Its light cover, on posts.
        for x in [-201.7, -198.6] {
            for z in [350.2, 353.45] {
                self.ch_bar(RAIL, at(x, z, -0.5), at(x, z, 5.3), 0.08);
            }
        }
        self.ch_prism(
            0xb4b8ba,
            &rectangle([-201.8, 350.0, -198.5, 354.7]),
            [5.3, 5.42],
            true,
            true,
        );
    }
}
