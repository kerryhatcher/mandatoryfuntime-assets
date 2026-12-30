//! Draws the bus station and its paintings.

use crate::city::world::masonry::Face;

use super::*;

impl Scene {
    pub(in crate::city) fn bus_station(&mut self) {
        self.bus_station_shell();
        self.artwork(Scene::bus_station_paintings);
        self.bus_station_furniture();
        self.underpass_details();
    }

    /// The canopy, waiting room, walls and lawn, which are also all that is seen from afar.
    pub(in crate::city) fn bus_station_shell(&mut self) {
        let [x0, _, x1, _] = CANOPY;
        for (plan, y) in platform() {
            self.fill(Mat::Concrete, plan, y - 1.0, y - 0.02);
        }
        // The street rises and falls between the level slabs. Close the
        // exposed side of its cut all the way to each metre of the terrain
        // grid. The slabs themselves already face out towards the street.
        let side = |z: f32| {
            let p = Vec2::new(PLATFORM_EDGE, z);
            [Vec3::new(p.x, map::ground(p), z), Vec3::new(p.x, street(z) - 1.0, z)]
        };
        let mut last = side(CANOPY[1]);
        for z in CANOPY[1] as i32 + 1..=WALL[3] as i32 {
            let next = side(z as f32);
            self.mat(Mat::Concrete)
                .quad([last[0], next[0], next[1], last[1]], Vec3::X);
            last = next;
        }
        for i in 0..STEPS {
            let (z0, z1) = step(i);
            let y = street((z0 + z1) / 2.0);
            self.fill(Mat::Putty, [x0, z0, x1 + 0.3, z1 + 0.1], y + 4.2, y + 4.6);
            self.fill(Mat::Roof, [x0 + 0.15, z0 + 0.1, x1, z1], y + 4.6, y + 4.65);
            // The ribs of the metal roof.
            let ribs = ((z1 - z0) / 1.2) as usize;
            for rib in 0..ribs {
                let z = z0 + 0.6 + rib as f32 * 1.2;
                self.fill(Mat::Trim, [x0 + 0.15, z, x1, z + 0.12], y + 4.65, y + 4.72);
            }
            let (z0, z1) = (z0.max(WALL[1]), z1);
            if z1 > z0 {
                let (high, foot) = (lawn((z0 + z1) / 2.0), street(z1) - 1.0);
                self.fill(Mat::PaintGrey, [WALL[0], z0, WALL[2], z1], foot, high + 0.2);
                self.fill(
                    Mat::Trim,
                    [WALL[0] - 0.1, z0, WALL[2] + 0.1, z1],
                    high + 0.2,
                    high + 0.4,
                );
                self.fill(Mat::Lawn, [LAWN[0], z0, LAWN[2], z1], foot, high);
            }
        }

        let y = street(208.0);
        let room = outline(ROOM);
        self.mat(Mat::Putty).walls(&room, street(ROOM[3]) - 1.0, y + 4.2);
        self.mat(Mat::Roof).sheet(&room, y + 4.2, true);
        self.mat(Mat::Trim).walls(&room, y + 3.8, y + 4.4);

        // The walls each side of the underpass, and the deck over its openings.
        for end in [NORTH_END, SOUTH_END] {
            let plan = behind(end);
            let y = map::ground(end.0);
            self.mat(Mat::PaintGrey).walls(&plan, y - 2.0, y + 6.0);
            self.mat(Mat::Trim).sheet(&plan, y + 6.0, true);
        }
        self.underpass_shell();
    }

    /// A patchwork of bright triangles over a wall, `wide` by `tall` from `low`.
    fn river_hills(&mut self, face: Face, (left, wide): (f32, f32), (low, tall): (f32, f32)) {
        let steps = (wide * 2.0).ceil() as usize;
        let edge = |i: usize| {
            let t = i as f32 / steps as f32;
            let point = |height: f32| face.at(left + wide * t, low + tall * height, 0.03);
            [
                point(0.0),
                point(0.23 + 0.05 * (t * 11.0).sin()),
                point(0.40 + 0.10 * (t * 9.0).cos()),
                point(0.58 + 0.09 * (t * 14.0).sin()),
                point(1.0),
            ]
        };
        for i in 0..steps {
            let (a, b) = (edge(i), edge(i + 1));
            for (j, mat) in [Mat::PaleBlue, Mat::Teal, Mat::Plum, Mat::Coral]
                .into_iter()
                .enumerate()
            {
                self.mat(mat).quad([a[j], b[j], b[j + 1], a[j + 1]], face.out);
            }
        }
        if wide > tall {
            self.dot(
                Mat::Lemon,
                face,
                left + wide * 0.27,
                low + tall * 0.82,
                tall * 0.12,
                0.035,
            );
        }
    }

    /// A bird with its wings up.
    fn bird(&mut self, face: Face, x: f32, y: f32, forward: f32, size: f32) {
        let at = |a: f32, b: f32| face.at(x + a * size, y + b * size, forward);
        self.mat(Mat::Charcoal)
            .triangle([at(-0.7, 0.0), at(0.7, 0.1), at(0.0, -0.25)], face.out);
        self.mat(Mat::Charcoal)
            .triangle([at(-0.2, 0.0), at(0.25, 0.0), at(-0.55, 0.9)], face.out);
        self.mat(Mat::PaintGrey)
            .triangle([at(-0.05, 0.0), at(0.3, 0.0), at(0.45, 0.75)], face.out);
        self.mat(Mat::Orange)
            .triangle([at(0.7, 0.14), at(0.7, 0.02), at(1.0, 0.08)], face.out);
    }

    /// A flat disc on a wall.
    fn dot(&mut self, mat: Mat, face: Face, x: f32, y: f32, radius: f32, forward: f32) {
        let centre = face.at(x, y, forward);
        let rim = |i: usize| {
            let (s, c) = (i as f32 * PI / 8.0).sin_cos();
            centre + (face.right * c + Vec3::Y * s) * radius
        };
        for i in 0..16 {
            self.mat(mat).triangle([centre, rim(i), rim(i + 1)], face.out);
        }
    }

    /// A tall flower: a stem, petals round a middle, and two leaves.
    fn flower(&mut self, face: Face, x: f32, low: f32, tall: f32, petals: Mat) {
        self.on_face(Mat::Green, face, x, (low, low + tall), 0.09, 0.02, 0.02);
        for side in [-1.0, 1.0] {
            self.bar(
                Mat::Green,
                face,
                (x, low + tall * 0.35),
                (x + side * 0.4, low + tall * 0.55),
                0.04,
                0.1,
            );
        }
        for i in 0..8 {
            let (s, c) = (i as f32 * PI / 4.0).sin_cos();
            self.dot(
                petals,
                face,
                x + c * 0.24,
                low + tall + s * 0.24,
                0.17,
                0.05 + i as f32 * 0.001,
            );
        }
        self.dot(Mat::Bark, face, x, low + tall, 0.18, 0.07);
    }

    fn bus_station_paintings(&mut self) {
        // Behind the canopy: a painting for each stretch of the wall.
        let length = WALL[3] - WALL[1];
        let face = Face::west(WALL[0], (WALL[1] + WALL[3]) / 2.0, street(270.0));
        let parts = [(Mat::PaleBlue, 0), (Mat::Plum, 1), (Mat::Sage, 2), (Mat::Sage, 2)];
        let wide = length / parts.len() as f32;
        for (i, (ground, kind)) in parts.into_iter().enumerate() {
            let middle = (i as f32 + 0.5) * wide - length / 2.0;
            // The street falls along the wall, and so does the painting.
            let drop = street(WALL[1] + (i as f32 + 0.5) * wide) - street(270.0);
            self.on_face(ground, face, middle, (drop - 0.3, drop + 3.6), wide, 0.0, 0.02);
            let n = (wide / 2.1) as usize;
            for k in 0..n {
                let x = middle - wide / 2.0 + (k as f32 + 0.5) * wide / n as f32;
                let tall = 1.1 + 1.5 * chance(IVec2::new(k as i32, i as i32), 5);
                match kind {
                    0 => self.on_face(
                        [Mat::Teal, Mat::BlueCloth][k % 2],
                        face,
                        x,
                        (drop, drop + tall),
                        1.4,
                        0.0,
                        0.035,
                    ),
                    1 => self.bird(face, x, drop + tall, 0.04, 0.8),
                    _ => {
                        self.flower(
                            face,
                            x,
                            drop,
                            tall,
                            [Mat::Yellow, Mat::Rose, Mat::Trim, Mat::Yellow][k % 4],
                        );
                    }
                }
            }
        }

        for (from, to) in [NORTH_END, SOUTH_END] {
            let wide = from.distance(to);
            self.river_hills(
                Face::between(from, to, map::ground(from)),
                (-wide / 2.0, wide),
                (-0.5, 6.4),
            );
        }

        let (x, middle) = PORTAL;
        let face = Face::west(x, middle, underpass::road(x));
        self.river_hills(face, (-12.0, 24.0), (4.5, 2.1));
        for [a, b] in PIERS.into_iter().chain([LAST_PIER]) {
            self.river_hills(face, (a, b - a), (-0.5, 5.0));
        }
        // Round heads in the two footways' openings.
        for way in [-9.5_f32, 9.5] {
            self.arch_band(Mat::PaintGrey, face, way, 3.2, 1.3, 0.35, 0.06);
            for side in [-1.0_f32, 1.0] {
                let at = |a: f32, b: f32| face.at(way + side * a, b, 0.04);
                self.mat(Mat::PaintGrey)
                    .triangle([at(1.3, 3.2), at(1.3, 4.5), at(0.0, 4.5)], face.out);
            }
        }
        // The pier in the middle of the road has a warning on it.
        for i in 0..10 {
            let y = 0.3 + i as f32 * 0.34;
            self.on_face(
                [Mat::Yellow, Mat::Charcoal][i % 2],
                face,
                0.0,
                (y, y + 0.34),
                0.7,
                0.04,
                0.03,
            );
        }
        self.on_face(Mat::Trim, face, 3.8, (4.65, 5.05), 3.2, 0.04, 0.04);
        self.letters(
            Mat::Charcoal,
            "HEAD ROOM 14' 9\"",
            face.at(3.8, 4.85, 0.09),
            face.right,
            face.out,
            0.032,
        );
    }

    fn bus_station_furniture(&mut self) {
        // The waiting room's windows, its door, and the curved metal hood over it.
        let y = street(208.0);
        let face = Face::west(ROOM[0], (ROOM[1] + ROOM[3]) / 2.0, y);
        for i in 0..12 {
            let x = (i as f32 - 5.5) * 3.2;
            self.glazing(face, x, (0.6, 3.4), 2.6, (3, 2), Mat::Metal);
        }
        let door = Face::west(ROOM[0] - 0.1, 190.8, street(190.8));
        self.glazing(door, 0.0, (0.0, 2.9), 2.4, (2, 1), Mat::Steel);
        let ring = |i: usize| {
            let (s, c) = (i as f32 * PI / 10.0).sin_cos();
            (-c * 3.0, 3.0 + s * 0.9)
        };
        for i in 0..10 {
            let ((a, ya), (b, yb)) = (ring(i), ring(i + 1));
            self.slope(
                Mat::Steel,
                &[
                    door.at(a, ya, 0.0),
                    door.at(b, yb, 0.0),
                    door.at(b, yb, 3.4),
                    door.at(a, ya, 3.4),
                ],
            );
        }
        self.letters(Mat::Trim, "MTA", door.at(0.0, 3.35, 3.45), door.right, door.out, 0.09);

        // Under the canopy: hanging signs, benches and bins.
        for i in 0..STEPS {
            let (z0, z1) = step(i);
            let z = (z0 + z1) / 2.0;
            let y = street(z);
            self.fill(Mat::Metal, [562.2, z - 0.9, 562.35, z + 0.9], y + 3.05, y + 3.45);
            for hang in [-0.7, 0.7] {
                self.fill(
                    Mat::Metal,
                    [562.25, z + hang, 562.3, z + hang + 0.05],
                    y + 3.45,
                    y + 4.2,
                );
            }
            self.fill(Mat::Metal, [563.7, z - 4.0, 564.4, z - 2.2], y + 0.42, y + 0.5);
            self.fill(Mat::Metal, [564.3, z - 4.0, 564.4, z - 2.2], y + 0.5, y + 0.95);
            for leg in [-3.9, -2.4] {
                self.fill(Mat::Metal, [563.8, z + leg, 564.3, z + leg + 0.08], y - 0.1, y + 0.42);
            }
            self.fill(Mat::Ivy, [563.8, z + 3.0, 564.4, z + 3.6], y - 0.1, y + 1.0);
        }
        // The fence along the lawn's edge, and a row of young trees behind it.
        let mut z = WALL[1] + 0.2;
        while z < WALL[3] {
            let y = lawn(z);
            self.fill(Mat::Metal, [565.05, z, 565.12, z + 0.07], y + 0.4, y + 1.5);
            self.fill(
                Mat::Metal,
                [565.05, z, 565.12, (z + 1.0).min(WALL[3])],
                y + 1.45,
                y + 1.52,
            );
            z += 1.0;
        }
        for i in 0..9 {
            let z = WALL[1] + 6.0 + i as f32 * 9.0;
            let base = Vec3::new(572.0, lawn(z), z);
            self.mat(Mat::Bark)
                .block(base + Vec3::Y * 1.6, Vec3::X, Vec3::new(0.25, 3.2, 0.25));
            let leaf = [Mat::OrangeLeaf, Mat::RedLeaf, Mat::DarkLeaf][i % 3];
            self.mat(leaf).tuft(base + Vec3::Y * 4.2, Vec3::new(2.3, 2.0, 2.3));
        }
    }
}

/// A number that differs from one wall to the next, for the shapes of their pieces.
#[test]
fn platform_cut_follows_every_grid_point() {
    let mut scene = Scene::default();
    scene.bus_station_shell();
    for z in CANOPY[1] as i32 + 1..=WALL[3] as i32 {
        let p = Vec2::new(PLATFORM_EDGE, z as f32);
        assert!(scene.mat(Mat::Concrete).positions.contains(&[p.x, map::ground(p), p.y]));
    }
}
