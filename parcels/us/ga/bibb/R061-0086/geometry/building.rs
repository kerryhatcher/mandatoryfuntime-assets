//! Draws the church itself: walls, roofs, steeple, windows and doors.

use super::{layout::*, *};

/// A wall seen from outside: a point on the ground line of it, and the directions along and out.
#[derive(Clone, Copy)]
enum Side {
    /// Facing the street, at this `a`.
    Front(f32),
    Back(f32),
    West(f32),
    East(f32),
}

impl Side {
    /// The point `along` the wall, in `a` or `b`, with the directions to its right and out of it.
    fn at(self, along: f32, height: f32) -> (Vec3, Vec3, Vec3) {
        let (back, west) = (flat(BACK), flat(BACK.perp()));
        let (at, out) = match self {
            Side::Front(a) => (spot(a, along, height), -back),
            Side::Back(a) => (spot(a, along, height), back),
            Side::West(b) => (spot(along, b, height), west),
            Side::East(b) => (spot(along, b, height), -west),
        };
        (at, Vec3::Y.cross(out), out)
    }
}

impl Scene {
    pub(in crate::city) fn church(&mut self) {
        self.church_parts(false);
        self.church_front();
        self.church_steeple_details();
        self.church_windows();
        self.church_courtyard();
        self.church_garden();
    }

    /// The walls, roofs and steeple. From near, `sanctuary` and `rooms` draw the walls that have rooms behind them.
    fn church_parts(&mut self, far: bool) {
        for (i, mass) in MASSES.into_iter().enumerate() {
            if far || SHUT.contains(&i) {
                self.church_walls(&mass.walls(), mass.eaves);
            }
            self.church_mass(mass);
        }
        for (i, ([a0, a1, b0, b1], top)) in FLATS.into_iter().enumerate() {
            let plan = outline([a0, a1, b0, b1]);
            if far || i > 1 {
                self.church_walls(&plan, top);
            }
            self.mat(Mat::Shingle).sheet(&plan, floor() + top, true);
        }
        for (plan, top) in CANOPIES {
            let [a0, a1, b0, b1] = plan;
            let middle = spot((a0 + a1) / 2.0, (b0 + b1) / 2.0, top - 0.25);
            self.mat(Mat::Putty)
                .block(middle, flat(BACK), Vec3::new(a1 - a0, 0.5, b1 - b0));
            for (a, b) in canopy_posts(plan) {
                let (head, foot) = (floor() + top - 0.5, map::ground(place(a, b)) - 0.3);
                let at = place(a, b);
                self.mat(Mat::Putty).block(
                    Vec3::new(at.x, (head + foot) / 2.0, at.y),
                    flat(BACK),
                    Vec3::new(0.35, head - foot, 0.35),
                );
            }
        }

        let back = flat(BACK);
        // The portico: a deep entablature on four square columns.
        self.mat(Mat::Putty)
            .block(spot(2.25, AXIS, 7.25), back, Vec3::new(4.3, 1.1, 10.9));
        self.mat(Mat::Putty)
            .block(spot(2.15, AXIS, 7.87), back, Vec3::new(4.5, 0.14, 11.3));
        self.mat(Mat::Putty)
            .block(spot(2.05, AXIS, 8.07), back, Vec3::new(4.7, 0.26, 11.8));
        for b in COLUMNS {
            for (height, tall, wide) in [
                (3.35, 6.7, 0.72),
                (0.15, 0.3, 0.95),
                (6.3, 0.1, 0.84),
                (6.58, 0.24, 0.95),
            ] {
                self.mat(Mat::Putty)
                    .block(spot(0.5, b, height), back, Vec3::new(wide, tall, wide));
            }
        }

        // The steeple: two stages of brick, a balustrade, a belfry and a spire.
        let (a, b) = STEEPLE;
        let mut stage = |mat: Mat, wide: f32, low: f32, high: f32| {
            self.mat(mat)
                .block(spot(a, b, (low + high) / 2.0), back, Vec3::new(wide, high - low, wide));
        };
        stage(Mat::OrangeBrick, 4.4, 8.0, 13.2);
        stage(Mat::Putty, 5.25, 13.2, 13.6);
        stage(Mat::Putty, 5.4, 13.6, 13.8);
        stage(Mat::Putty, 5.6, 13.8, 14.0);
        stage(Mat::OrangeBrick, 3.8, 14.0, 17.1);
        stage(Mat::Putty, 3.95, 17.1, 17.45);
        stage(Mat::Putty, 4.25, 17.45, 17.6);
        stage(Mat::Putty, 4.6, 17.6, 17.8);
        // The tower's face stands in front of the gable and hides the middle of it.
        self.mat(Mat::OrangeBrick)
            .block(spot(TOWER_FACE + 0.6, b, 10.6), back, Vec3::new(1.2, 5.2, 4.4));
        for (low, r0, high, r1) in [
            (17.8, 1.62, 18.9, 1.62),
            (18.9, 1.5, 21.3, 1.5),
            (21.3, 1.62, 21.6, 1.72),
            (21.6, 1.72, 21.75, 1.72),
            (21.75, 1.72, 22.7, 1.22),
            (22.7, 1.22, 28.1, 0.07),
            (28.1, 0.07, 28.25, 0.18),
            (28.25, 0.18, 28.4, 0.06),
            (28.4, 0.06, 28.9, 0.01),
        ] {
            self.church_octagon(low, r0, high, r1);
        }
        self.mat(Mat::OrangeBrick)
            .block(spot(37.1, 5.7, 10.2), back, Vec3::new(1.5, 4.8, 1.2));
        self.mat(Mat::OrangeBrick)
            .block(spot(37.1, 5.7, 12.45), back, Vec3::new(1.7, 0.3, 1.4));
    }

    /// Eight white sides round the middle of the steeple. The first faces the street.
    fn church_octagon(&mut self, low: f32, r0: f32, high: f32, r1: f32) {
        let (a, b) = STEEPLE;
        let corner = |i: usize, radius: f32, height: f32| {
            let way = Vec2::from_angle((i as f32 + 0.5) * PI / 4.0) * radius;
            spot(a + way.x, b + way.y, height)
        };
        for i in 0..8 {
            let [p, q, r, s] = [
                corner(i, r0, low),
                corner(i + 1, r0, low),
                corner(i + 1, r1, high),
                corner(i, r1, high),
            ];
            let out = ((p + q) / 2.0 - spot(a, b, low)).normalize();
            let normal = (out * (high - low) + Vec3::Y * (r0 - r1) * 0.924).normalize();
            self.mat(Mat::Trim).quad([p, q, r, s], normal);
            self.mat(Mat::Trim).triangle([r, s, spot(a, b, high)], Vec3::Y);
        }
    }

    /// Brick walls from below the ground, however it slopes, up to `top`.
    fn church_walls(&mut self, plan: &[[f32; 2]], top: f32) {
        let foot = plan.iter().map(|&p| map::ground(p.into())).fold(floor(), f32::min) - 1.0;
        self.mat(Mat::OrangeBrick).walls(plan, foot, floor() + top);
    }

    fn church_mass(&mut self, m: &Mass) {
        const OVER: f32 = 0.3;
        // Along the ridge (`l`) and across it (`w`), whichever way it runs.
        let (l, w) = if m.ridge == Ridge::Back { (m.a, m.b) } else { (m.b, m.a) };
        let at = |l: f32, w: f32, height: f32| {
            if m.ridge == Ridge::Back {
                spot(l, w, height)
            } else {
                spot(w, l, height)
            }
        };
        let along = (at(1.0, 0.0, 0.0) - at(0.0, 0.0, 0.0)).normalize();
        let across = (at(0.0, 1.0, 0.0) - at(0.0, 0.0, 0.0)).normalize();
        let (middle, half) = ((w.0 + w.1) / 2.0, (w.1 - w.0) / 2.0);
        let pitch = (m.top - m.eaves) / half;
        let (l0, l1) = (l.0 - OVER, l.1 + OVER);
        for (edge, side) in [(w.0, -1.0), (w.1, 1.0)] {
            let normal = (across * side * pitch + Vec3::Y).normalize();
            let (rim, low) = (edge + side * OVER, m.eaves - OVER * pitch + 0.12);
            let slope = [
                at(l0, rim, low),
                at(l1, rim, low),
                at(l1, middle, m.top + 0.12),
                at(l0, middle, m.top + 0.12),
            ];
            self.mat(m.roof).quad(slope, normal);
            self.mat(Mat::Putty).quad(slope.map(|p| p - Vec3::Y * 0.1), -normal);
            // The cornice below the roof's edge.
            // That of the link ends at the wings, whose rooms its roof runs into.
            let (from, to) = if m.porch > 0.0 {
                (EAST_WING.b.1, WEST_WING.b.0)
            } else {
                (l.0 - 0.2, l.1 + 0.2)
            };
            self.mat(Mat::Putty).block(
                at((from + to) / 2.0, edge + side * 0.12, m.eaves - 0.2),
                along,
                Vec3::new(to - from, 0.4, 0.34),
            );
        }
        for (end, side) in [(l.0, -1.0), (l.1, 1.0)] {
            let out = along * side;
            self.mat(Mat::OrangeBrick).triangle(
                [at(end, w.0, m.eaves), at(end, w.1, m.eaves), at(end, middle, m.top)],
                out,
            );
            for (edge, way) in [(w.0, 1.0), (w.1, -1.0)] {
                let (foot, tip) = (
                    at(end, edge - way * OVER, m.eaves - OVER * pitch),
                    at(end, middle, m.top),
                );
                let up = (Vec3::Y - across * way * pitch).normalize();
                let deep = if m.eaves > 6.0 { 0.5 } else { 0.32 };
                self.mat(Mat::Putty).tilted_block(
                    (foot + tip) / 2.0 + out * 0.14 + up * (0.08 - deep / 2.0),
                    (tip - foot).normalize(),
                    up,
                    Vec3::new(foot.distance(tip), deep, 0.32),
                );
            }
        }
        if m.porch > 0.0 {
            let ceiling = outline([m.a.1 - m.porch, m.a.1, m.b.0, m.b.1]);
            self.mat(Mat::Trim).sheet(&ceiling, floor() + m.eaves - 0.1, false);
        }
    }

    /// A window of many small panes, `across` by `up`.
    fn church_panes(&mut self, (at, right, out): (Vec3, Vec3, Vec3), wide: f32, tall: f32, across: usize, up: usize) {
        let glass = if self.random() < 0.3 {
            Mat::LitWindow
        } else {
            Mat::Glass
        };
        self.mat(Mat::Putty)
            .block(at + out * 0.03, right, Vec3::new(wide + 0.36, tall + 0.36, 0.1));
        self.mat(glass)
            .block(at + out * 0.06, right, Vec3::new(wide, tall, 0.08));
        for i in 1..across {
            let aside = wide * (i as f32 / across as f32 - 0.5);
            self.mat(Mat::Putty)
                .block(at + right * aside + out * 0.1, right, Vec3::new(0.06, tall, 0.04));
        }
        for i in 1..up {
            let rise = tall * (i as f32 / up as f32 - 0.5);
            self.mat(Mat::Putty)
                .block(at + Vec3::Y * rise + out * 0.1, right, Vec3::new(wide, 0.06, 0.04));
        }
        self.mat(Mat::Putty).block(
            at + out * 0.12 - Vec3::Y * (tall / 2.0 + 0.22),
            right,
            Vec3::new(wide + 0.6, 0.14, 0.26),
        );
    }

    /// A panelled door of one or two leaves, standing on `at`.
    fn church_door(&mut self, (at, right, out): (Vec3, Vec3, Vec3), wide: f32, tall: f32, leaves: usize) {
        self.mat(Mat::Putty).block(
            at + Vec3::Y * (tall + 0.18) / 2.0 + out * 0.04,
            right,
            Vec3::new(wide + 0.36, tall + 0.18, 0.12),
        );
        self.mat(Mat::Putty).block(
            at + Vec3::Y * tall / 2.0 + out * 0.08,
            right,
            Vec3::new(wide, tall, 0.1),
        );
        let leaf = wide / leaves as f32;
        for i in 0..leaves {
            let middle = at + right * (i as f32 + 0.5 - leaves as f32 / 2.0) * leaf;
            for side in [-0.23, 0.23] {
                for (from, to) in [(0.07, 0.3), (0.35, 0.72), (0.77, 0.94)] {
                    let panel = middle + right * side * leaf + Vec3::Y * tall * (from + to) / 2.0 + out * 0.13;
                    self.mat(Mat::Stucco)
                        .block(panel, right, Vec3::new(leaf * 0.34, tall * (to - from), 0.03));
                }
            }
            // The gap between the leaves, and a handle.
            let edge = middle + right * leaf / 2.0 * if i == 0 { 1.0 } else { -1.0 };
            self.mat(Mat::Metal).block(
                edge + Vec3::Y * tall / 2.0 + out * 0.13,
                right,
                Vec3::new(0.02, tall, 0.02),
            );
            self.mat(Mat::Metal).block(
                edge + (middle - edge).normalize() * 0.12 + Vec3::Y * 1.05 + out * 0.16,
                right,
                Vec3::new(0.05, 0.25, 0.08),
            );
        }
    }

    /// A hanging or wall lantern.
    fn church_lantern(&mut self, at: Vec3, tall: f32) {
        self.mat(Mat::SignGlow)
            .block(at, flat(BACK), Vec3::new(0.2, tall * 0.7, 0.2));
        for end in [-0.42, 0.42] {
            self.mat(Mat::Metal).block(
                at + Vec3::Y * tall * end,
                flat(BACK),
                Vec3::new(0.28, tall * 0.16, 0.28),
            );
        }
    }

    /// An eight-sided opening in a square stone surround: glass, or dark louvres.
    fn church_eight(&mut self, (at, right, out): (Vec3, Vec3, Vec3), wide: f32, tall: f32, glass: Mat) {
        self.mat(Mat::Stone)
            .block(at + out * 0.04, right, Vec3::new(wide * 1.5, tall * 1.4, 0.14));
        let rim = |i: usize| {
            let way = Vec2::from_angle((i as f32 + 0.5) * PI / 4.0) / 0.924;
            at + out * 0.13 + right * way.x * wide / 2.0 + Vec3::Y * way.y * tall / 2.0
        };
        for i in 0..8 {
            self.mat(glass).triangle([at + out * 0.13, rim(i), rim(i + 1)], out);
        }
        for i in [-1.0, 1.0] {
            self.mat(Mat::Putty).block(
                at + right * i * wide / 6.0 + out * 0.14,
                right,
                Vec3::new(0.05, tall * 0.96, 0.04),
            );
        }
        for i in [-0.25, 0.0, 0.25] {
            self.mat(Mat::Putty).block(
                at + Vec3::Y * i * tall + out * 0.14,
                right,
                Vec3::new(wide * 0.96, 0.05, 0.04),
            );
        }
    }

    fn church_front(&mut self) {
        let wall = Side::Front(NAVE.a.0);
        // The entablature runs on along the wall to the corners.
        for b in [AXIS - 6.83, AXIS + 6.83] {
            let (at, right, out) = wall.at(b, 7.45);
            self.mat(Mat::Putty)
                .block(at + out * 0.06, right, Vec3::new(2.72, 1.3, 0.2));
            self.mat(Mat::Putty)
                .block(at + out * 0.2 + Vec3::Y * 0.62, right, Vec3::new(2.9, 0.26, 0.5));
        }
        // Flat pilasters behind the columns.
        for b in COLUMNS {
            let (at, right, out) = wall.at(b, 3.35);
            self.mat(Mat::Putty)
                .block(at + out * 0.1, right, Vec3::new(0.7, 6.7, 0.24));
        }
        let (at, right, out) = wall.at(AXIS, 3.62);
        self.mat(Mat::Putty)
            .block(at + out * 0.12, right, Vec3::new(2.7, 0.5, 0.26));
        self.mat(Mat::Putty)
            .block(at + out * 0.2 + Vec3::Y * 0.32, right, Vec3::new(3.0, 0.16, 0.46));
        self.church_lantern(spot(1.8, AXIS, 5.2), 0.9);
        self.mat(Mat::Metal)
            .block(spot(1.8, AXIS, 6.2), flat(BACK), Vec3::new(0.03, 1.1, 0.03));
    }

    fn church_steeple_details(&mut self) {
        let (a, b) = STEEPLE;
        let faces = |half: f32| {
            [
                Side::Front(a - half),
                Side::Back(a + half),
                Side::West(b + half),
                Side::East(b - half),
            ]
        };
        let along = |side: Side| {
            if matches!(side, Side::Front(_) | Side::Back(_)) {
                b
            } else {
                a
            }
        };
        self.church_eight(Side::Front(TOWER_FACE).at(b, 11.3), 1.05, 1.5, Mat::Glass);
        for side in faces(1.9) {
            // An arched window with a keystone.
            let (at, right, out) = side.at(along(side), 15.4);
            self.mat(Mat::Putty)
                .block(at + out * 0.03, right, Vec3::new(1.3, 1.5, 0.1));
            self.half_round(Mat::Putty, at + Vec3::Y * 0.7 + out * 0.08, right, out, 0.66);
            self.mat(Mat::Glass)
                .block(at + out * 0.06, right, Vec3::new(0.98, 1.4, 0.08));
            self.half_round(Mat::Glass, at + Vec3::Y * 0.7 + out * 0.11, right, out, 0.49);
            for (x, tall) in [(-0.17, 1.9), (0.17, 1.9)] {
                self.mat(Mat::Putty).block(
                    at + right * x + Vec3::Y * 0.22 + out * 0.12,
                    right,
                    Vec3::new(0.04, tall, 0.03),
                );
            }
            for y in [-0.35, 0.0, 0.35, 0.7] {
                self.mat(Mat::Putty)
                    .block(at + Vec3::Y * y + out * 0.12, right, Vec3::new(0.96, 0.04, 0.03));
            }
            self.mat(Mat::Putty)
                .block(at + Vec3::Y * 1.38 + out * 0.1, right, Vec3::new(0.22, 0.34, 0.18));
            self.mat(Mat::Putty)
                .block(at - Vec3::Y * 0.78 + out * 0.1, right, Vec3::new(1.5, 0.12, 0.24));
        }
        for side in faces(1.85) {
            // The balustrade, with crossed bars between its posts.
            let (at, right, out) = side.at(along(side), 18.3);
            for (y, tall) in [(0.4, 0.12), (-0.42, 0.14)] {
                self.mat(Mat::Trim)
                    .block(at + Vec3::Y * y, right, Vec3::new(3.7, tall, 0.14));
            }
            for x in [-1.78, -0.6, 0.6, 1.78] {
                self.mat(Mat::Trim)
                    .block(at + right * x, right, Vec3::new(0.2, 0.96, 0.2));
            }
            for i in 0..8 {
                let x = (i as f32 - 3.5) * 0.44;
                for lean in [-1.0, 1.0] {
                    let way = (right * 0.44 + Vec3::Y * 0.7 * lean).normalize();
                    self.mat(Mat::Trim).tilted_block(
                        at + right * x,
                        way,
                        way.cross(out).normalize() * -lean,
                        Vec3::new(0.82, 0.05, 0.05),
                    );
                }
            }
        }
        for side in faces(1.386) {
            // The louvres of the belfry.
            let (at, right, out) = side.at(along(side), 20.1);
            self.mat(Mat::PaintGrey)
                .block(at + out * 0.01, right, Vec3::new(0.76, 1.8, 0.04));
            for i in 0..11 {
                self.mat(Mat::Trim).block(
                    at + Vec3::Y * (i as f32 - 5.0) * 0.16 + out * 0.04,
                    right,
                    Vec3::new(0.76, 0.07, 0.06),
                );
            }
        }
    }

    /// Sash windows spread evenly along a wall. Downhill, the storey below has them too.
    fn church_sashes(&mut self, side: Side, from: f32, to: f32, count: usize) {
        for i in 0..count {
            let along = from + (to - from) * (i as f32 + 0.5) / count as f32;
            for height in [1.75, -1.9] {
                let (at, right, out) = side.at(along, height);
                let earth = on_ground((at + out * 0.5).xz().into()).y;
                if at.y - 1.0 > earth + 0.2 {
                    self.window(at, right, out, 1.05, 1.8, Mat::Putty);
                }
            }
        }
    }

    fn church_windows(&mut self) {
        // The first tall window on each side lights a room that nobody has seen. `sanctuary` draws the others.
        for side in [Side::West(NAVE.b.1), Side::East(NAVE.b.0)] {
            self.church_panes(side.at(WINDOWS.0, 3.44), 1.0, 4.1, 2, 6);
        }
        // The gable over the courtyard.
        let gable = Side::Back(CHOIR.a.1);
        self.church_panes(gable.at(AXIS, 6.75), 3.5, 1.4, 6, 2);
        for b in [AXIS - 5.2, AXIS + 5.2] {
            self.church_panes(gable.at(b, 6.75), 1.1, 1.4, 2, 2);
        }
        let (at, right, out) = gable.at(AXIS, 9.9);
        self.mat(Mat::Charcoal)
            .block(at + out * 0.03, right, Vec3::new(0.95, 1.4, 0.08));
        for i in 0..8 {
            self.mat(Mat::Bark).block(
                at + Vec3::Y * (i as f32 - 3.5) * 0.17 + out * 0.07,
                right,
                Vec3::new(0.95, 0.06, 0.06),
            );
        }

        // `rooms` draws the windows of the walls that have rooms behind them.
        self.church_sashes(Side::Back(111.6), 16.0, 23.0, 2);
        self.church_sashes(Side::Back(FAMILY_END.a.1), 28.4, 31.9, 1);
        self.church_sashes(Side::Back(EAST_ARM.a.1), -34.0, -14.0, 6);
        self.church_sashes(Side::East(EAST_ARM.b.0), 77.9, 84.7, 2);
        // The gables of the wings.
        for (side, middle, louvre) in [
            (Side::Front(EAST_WING.a.0), -22.4, 5.1),
            (Side::Front(WEST_WING.a.0), 21.85, 4.8),
            (Side::East(EAST_ARM.b.0), 81.3, 4.4),
            (Side::West(FAMILY_ARM.b.1), 81.05, 4.8),
        ] {
            self.church_eight(side.at(middle, louvre), 0.7, 0.7, Mat::Charcoal);
        }
    }

    fn church_courtyard(&mut self) {
        // The gables that face each other across the lawn, each with a door. That in the west opens: see `rooms`.
        for side in [Side::East(FAMILY_ARM.b.0), Side::West(EAST_ARM.b.1)] {
            if matches!(side, Side::West(_)) {
                self.church_door(side.at(81.1, 0.0), 1.6, 2.4, 2);
            }
            let (at, right, out) = side.at(81.1, 0.0);
            for x in [-1.1, 1.1] {
                self.mat(Mat::Putty).block(
                    at + right * x + Vec3::Y * 1.3 + out * 0.1,
                    right,
                    Vec3::new(0.3, 2.6, 0.22),
                );
                self.church_lantern(at + right * x * 1.6 + Vec3::Y * 2.0 + out * 0.2, 0.5);
            }
            self.mat(Mat::Putty)
                .block(at + Vec3::Y * 2.8 + out * 0.12, right, Vec3::new(2.7, 0.42, 0.28));
            self.mat(Mat::Putty)
                .block(at + Vec3::Y * 3.06 + out * 0.18, right, Vec3::new(3.0, 0.14, 0.44));
            self.church_eight(side.at(81.1, 4.5), 0.75, 0.75, Mat::Charcoal);
        }
    }
}
