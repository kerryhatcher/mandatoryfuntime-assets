//! Draws the station: the main block and its roofs, the entrance, the wings and the chimney.

use crate::city::world::masonry::foot;

use super::{colored, concourse, mezzanine, north, plan::*, platform, *};

impl Scene {
    pub(in crate::city) fn terminal_station(&mut self) {
        self.station_shell(true);
        self.station_sides();
        self.station_entrance();
        self.station_ends_and_back();
        self.station_forecourt();
        self.station_dark();
        self.station_colored();
        self.station_passage();
        self.station_yard();
        self.station_concourse();
    }

    /// Dark sheets within the outer walls, for the windows and doors to show while the rooms are not there. The wing behind is lower.
    fn station_dark(&mut self) {
        let f = floor();
        let low = foot(&outline(BLOCK)) - 1.0;
        let plans = [BLOCK, [BLOCK[2], 112.0, 612.7, 186.0]];
        self.dark(
            &[[colored::X, 104.7, colored::EAST, 112.0]],
            0.6,
            [low, colored::base() + colored::CEILING],
            Vec2::new,
        );
        self.dark(&plans, 0.6, [low, f + 7.1], Vec2::new);
        self.dark(&plans[..1], 0.6, [f + 7.1, f + 15.1], Vec2::new);
    }

    /// The walls, roofs and chimney, which are also all that is seen from afar. When `open`, the front has its
    /// doorways and windows cut through it, for the rooms behind.
    pub(in crate::city) fn station_shell(&mut self, open: bool) {
        let f = floor();
        let [x0, z0, x1, z1] = BLOCK;
        let low = foot(&outline(BLOCK));
        if open {
            self.fill(Mat::Putty, [x0, z1 - 0.05, x1, z1], low, f + 15.3);
            // The north end has the way in to the Colored waiting room.
            for (a, b, c, d) in pierced(
                (x0, x1),
                (low, f + 15.3),
                &[(north::ENTRANCE, 2.26, low - 1.0, f + DOOR.1)],
            ) {
                self.fill(Mat::Putty, [a, z0, b, z0 + 0.05], c, d);
            }
            // The back, in three heights: the way to the trains, the opening of the concourse, and above them the
            // half-round window and the doorways of the room behind it.
            let up = f + concourse::level();
            let (aside, wide) = concourse::REAR_DOORS;
            let level = f + mezzanine::LEVEL;
            let mut above = vec![(MIDDLE, 6.0, f + FRIEZE, f + FRIEZE + 3.3)];
            above.extend([-1.0, 1.0].map(|side| (MIDDLE + side * aside, wide, level - 0.1, level + 2.4)));
            let bands = [
                ((low, up), {
                    let mut ways = vec![(MIDDLE, platform::DOORWAY.0, low - 1.0, f + platform::DOORWAY.1)];
                    ways.extend(
                        concourse::TRAIN_DOORS
                            .map(|z| (z, concourse::TRAIN_DOOR.0, low - 1.0, f + concourse::TRAIN_DOOR.1)),
                    );
                    ways
                }),
                (
                    (up, f + concourse::OPENING_TOP),
                    vec![(MIDDLE, 2.0 * concourse::OPENING, up - 1.0, f + 8.0)],
                ),
                ((f + concourse::OPENING_TOP, f + 15.3), above),
            ];
            for (span, holes) in bands {
                for (a, b, c, d) in pierced((z0, z1), span, &holes) {
                    self.fill(Mat::Putty, [x1 - 0.05, a, x1, b], c, d);
                }
            }
            // The walls of the front, and of the pavilion that stands forward with its doors.
            let pavilion = (MIDDLE - PAVILION, MIDDLE + PAVILION);
            for (xs, span, top) in [
                ([x0, x0 + 0.25], (z0, pavilion.0), 15.3),
                ([x0, x0 + 0.25], (pavilion.1, z1), 15.3),
                ([FRONT, x0 + 0.25], pavilion, 17.2),
            ] {
                for (plan, a, b) in front_wall(xs, span, (low - f, top)) {
                    self.fill(Mat::Putty, plan, f + a, f + b);
                }
            }
        } else {
            self.mat(Mat::Putty).walls(&outline(BLOCK), low, f + 15.3);
        }
        self.mat(Mat::Roof).sheet(&outline(BLOCK), f + 15.2, true);
        // The parapet's coping.
        for x in [x0, x1] {
            self.fill(
                Mat::Trim,
                [x - 0.26, z0 - 0.25, x + 0.26, z1 + 0.25],
                f + 15.2,
                f + 15.5,
            );
        }
        for z in [z0, z1] {
            self.fill(Mat::Trim, [x0, z - 0.25, x1, z + 0.25], f + 15.2, f + 15.5);
        }

        // Red tile roofs, each a ring round a flat white well, one either side of the middle.
        for (outer, inner) in [
            ([575.0, 114.0, 597.0, 141.0], [583.0, 122.0, 589.0, 141.0]),
            ([575.0, 157.5, 597.0, 183.5], [583.0, 157.5, 589.0, 175.5]),
        ] {
            let corners = |[x0, z0, x1, z1]: [f32; 4], y: f32| {
                [
                    Vec3::new(x0, y, z0),
                    Vec3::new(x1, y, z0),
                    Vec3::new(x1, y, z1),
                    Vec3::new(x0, y, z1),
                ]
            };
            let (low, high) = (corners(outer, f + 15.4), corners(inner, f + 18.2));
            for i in 0..4 {
                let j = (i + 1) % 4;
                self.slope(Mat::Terracotta, &[low[i], low[j], high[j], high[i]]);
            }
            self.mat(Mat::Roof).sheet(&outline(inner), f + 18.2, true);
        }

        // The middle: a higher block whose two ridges cross.
        let middle = [572.6, MIDDLE - PAVILION + 0.4, 597.8, MIDDLE + PAVILION - 0.4];
        self.mat(Mat::Putty).walls(&outline(middle), f + 15.2, f + 17.6);
        let [x0, z0, x1, z1] = middle;
        let centre = Vec3::new((x0 + x1) / 2.0, f + 20.8, (z0 + z1) / 2.0);
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let corners = [
            p(x0, f + 17.6, z0),
            p(x1, f + 17.6, z0),
            p(x1, f + 17.6, z1),
            p(x0, f + 17.6, z1),
        ];
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let peak = ((a + b) / 2.0).with_y(f + 20.8);
            self.slope(Mat::Terracotta, &[a, peak, centre]);
            self.slope(Mat::Terracotta, &[peak, b, centre]);
            // The gable under each end of a ridge.
            let out = (b - a).normalize().cross(Vec3::Y);
            let out = if out.dot((a + b) / 2.0 - centre) < 0.0 {
                -out
            } else {
                out
            };
            self.mat(Mat::Putty).triangle([a, b, peak], out);
            self.bar_between(Mat::Trim, a + Vec3::Y * 0.1, peak + Vec3::Y * 0.1, 0.4);
            self.bar_between(Mat::Trim, peak + Vec3::Y * 0.1, b + Vec3::Y * 0.1, 0.4);
        }

        // The wings and the concourse, all flat-roofed.
        for (i, (plan, height)) in WINGS.into_iter().enumerate() {
            // The third is the pavilion, and behind it only a low part. Two others have ways cut into their sides.
            if i == 2 {
                self.fill(Mat::Putty, [colored::EAST, 104.7, 596.5, 112.0], foot(plan), f + height);
                self.station_colored_front(open);
                continue;
            }
            if open && matches!(i, 0 | 3 | 4) {
                // The concourse, the ramps and the trucking platform are under these roofs: see `concourse.rs`. Of the two
                // wings only the part beside the ramps is a building.
                if i != 3 {
                    let side = outline(concourse::wing_solids()[i / 4]);
                    self.mat(Mat::Putty).walls(&side, foot(&side), f + height);
                }
                let edge: Vec<_> = plan.iter().copied().collect();
                for k in 0..edge.len() {
                    // A band round the edge of the roof, where it stands open.
                    let (a, b) = (edge[k], edge[(k + 1) % edge.len()]);
                    if a[0].min(b[0]) > 604.0 || a[0].max(b[0]) > 607.0 && (a[1] < 60.0 || a[1] > 232.0) {
                        self.mat(Mat::Trim).walls(&[a, b], f + height - 0.35, f + height);
                    }
                }
            } else {
                self.mat(Mat::Putty).walls(plan, foot(plan), f + height);
            }
            self.mat(Mat::Roof).sheet(plan, f + height, true);
        }
        // A low barrel vault along the concourse's roof.
        let ring = |i: usize| {
            let turn = i as f32 * PI / 8.0;
            (604.2 - 4.4 * turn.cos(), f + 7.2 + 1.5 * turn.sin())
        };
        for i in 0..8 {
            let ((a, ya), (b, yb)) = (ring(i), ring(i + 1));
            self.slope(
                Mat::Trim,
                &[p(a, ya, 112.5), p(b, yb, 112.5), p(b, yb, 185.5), p(a, ya, 185.5)],
            );
        }
        for (z, out) in [(112.5, Vec3::NEG_Z), (185.5, Vec3::Z)] {
            for i in 0..8 {
                let ((a, ya), (b, yb)) = (ring(i), ring(i + 1));
                self.mat(Mat::Glass)
                    .triangle([p(604.2, f + 7.2, z), p(a, ya, z), p(b, yb, z)], out);
            }
        }

        self.station_rear_roof();

        let (at, tall) = CHIMNEY;
        self.shaft(
            Mat::TanBrick,
            at,
            (
                foot(&outline([at.x - 2.0, at.y - 2.0, at.x + 2.0, at.y + 2.0])),
                f + tall - 1.0,
            ),
            (1.6, 1.05),
        );
        self.shaft(Mat::Buff, at, (f + tall - 1.0, f + tall - 0.5), (1.3, 1.3));
        self.shaft(Mat::TanBrick, at, (f + tall - 0.5, f + tall), (1.15, 1.15));
        self.shaft(Mat::Charcoal, at, (f + tall, f + tall + 0.02), (0.8, 0.8));
    }

    /// A bar from one point to another, for the edges of gables.
    fn bar_between(&mut self, mat: Mat, from: Vec3, to: Vec3, thick: f32) {
        let along = (to - from).normalize();
        let up = along.cross(Vec3::Y).normalize().cross(along).normalize();
        self.mat(mat)
            .tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), thick, thick));
    }

    /// The front on each side of the entrance: four bays, three storeys each.
    fn station_sides(&mut self) {
        let face = front();
        for side in [-1.0, 1.0] {
            let (near, far) = (PAVILION, (BLOCK[3] - BLOCK[1]) / 2.0);
            let (middle, length) = (side * (near + far) / 2.0, far - near);
            // The plinth, and the stone bands that run along the front.
            for (low, high, deep) in [(0.0, 1.0, 0.25), (6.3, 6.9, 0.3), (10.4, 10.8, 0.2), (13.9, 14.5, 0.55)] {
                self.on_face(Mat::Trim, face, middle, (low, high), length, 0.0, deep);
            }
            for bay in 0..4 {
                let at = side * (12.4 + 6.6 * bay as f32);
                // A stone surround, and panes that the waiting rooms see through.
                for (aside, low, high, wide) in [
                    (-1.975, 1.0, 6.3, 0.35),
                    (1.975, 1.0, 6.3, 0.35),
                    (0.0, 1.0, 1.1, 3.6),
                    (0.0, 5.9, 6.3, 3.6),
                ] {
                    self.on_face(Mat::Stone, face, at + aside, (low, high), wide, 0.0, 0.04);
                }
                self.clear_glazing(face, at, (1.1, 5.9), 3.6, (4, 5), Mat::Ivy);
                self.on_face(Mat::Ivy, face, at, (1.1, 5.9), 0.16, 0.0, 0.14);
                self.on_face(Mat::Ivy, face, at, (4.55, 4.75), 3.6, 0.0, 0.14);
                for pair in [-0.85, 0.85] {
                    self.glazing(face, at + pair, (7.4, 9.9), 1.3, (2, 4), Mat::Ivy);
                }
                self.on_face(Mat::Trim, face, at, (7.1, 7.35), 3.5, 0.0, 0.2);
                for triple in [-1.3, 0.0, 1.3] {
                    self.glazing(face, at + triple, (11.3, 13.3), 1.0, (2, 3), Mat::Ivy);
                }
                self.on_face(Mat::Trim, face, at, (11.0, 11.25), 4.0, 0.0, 0.2);
            }
            // Pilasters between the bays, each with a round stone medallion at the top storey.
            for bay in 0..5 {
                let at = side * (9.1 + 6.6 * bay as f32);
                self.on_face(Mat::Putty, face, at, (1.0, 10.4), 0.9, 0.0, 0.18);
                self.lunette(Mat::Trim, face, at, 12.3, 0.62, 0.09);
                self.station_under_lunette(face, at, 12.3, 0.62, 0.09);
                self.lunette(Mat::Stone, face, at, 12.3, 0.38, 0.11);
                self.station_under_lunette(face, at, 12.3, 0.38, 0.11);
            }
        }
    }

    /// The lower half of a disc.
    fn station_under_lunette(&mut self, face: Face, aside: f32, height: f32, radius: f32, forward: f32) {
        let rim = |i: usize| {
            let (s, c) = (i as f32 * PI / 10.0).sin_cos();
            face.at(aside - c * radius, height - s * radius, forward)
        };
        let middle = face.at(aside, height, forward);
        let mat = if radius > 0.5 { Mat::Trim } else { Mat::Stone };
        for i in 0..10 {
            self.mat(mat).triangle([middle, rim(i), rim(i + 1)], face.out);
        }
    }

    /// The entrance: a great arched window between paired columns, the eagles over them, and the gable.
    fn station_entrance(&mut self) {
        let f = floor();
        let wide = 2.0 * PAVILION;
        // The pavilion stands 0.8 m forward. `station_shell` draws it.
        let wall = Face::west(BLOCK[0] - 0.8, MIDDLE, f);

        // The doors, the green canopy over them, and the arched window.
        for door in DOORWAYS {
            // The stone surround of each door, which `indoors.rs` hangs.
            for side in [-0.8, 0.8] {
                self.on_face(Mat::Stone, wall, door + side, (0.0, 3.0), 0.15, 0.0, 0.08);
            }
            self.on_face(Mat::Stone, wall, door, (3.0, 3.3), 1.75, 0.0, 0.08);
        }
        // A small single door between each pair of columns, which stays shut.
        for side in [-6.0, 6.0] {
            self.on_face(Mat::Stone, wall, side, (0.0, 2.75), 1.05, 0.0, 0.06);
            self.on_face(Mat::Ivy, wall, side, (0.0, 2.6), 0.85, 0.0, 0.08);
            self.on_face(Mat::Glass, wall, side, (1.2, 2.4), 0.6, 0.0, 0.09);
        }
        self.on_face(Mat::Ivy, wall, 0.0, (3.5, 3.85), 6.6, 0.0, 4.2);
        for side in [-3.0, 3.0] {
            self.bar_between(Mat::Metal, wall.at(side, 6.0, 0.1), wall.at(side, 3.85, 3.9), 0.05);
        }
        self.clear_glazing(wall, 0.0, (SILL, SPRING), 2.0 * ARCH, (8, 5), Mat::Ivy);
        self.lunette(Mat::ClearGlass, wall, 0.0, SPRING, ARCH, 0.05);
        for i in 1..6 {
            let (s, c) = (i as f32 * PI / 6.0).sin_cos();
            self.bar(Mat::Ivy, wall, (0.0, SPRING), (c * ARCH, SPRING + s * ARCH), 0.08, 0.08);
        }
        self.arch_band(Mat::Trim, wall, 0.0, SPRING, ARCH, 0.55, 0.3);
        self.on_face(
            Mat::Trim,
            wall,
            0.0,
            (SPRING + ARCH + 0.1, SPRING + ARCH + 1.0),
            0.6,
            0.0,
            0.45,
        );
        for side in [-ARCH - 0.28, ARCH + 0.28] {
            self.on_face(Mat::Trim, wall, side, (0.0, SPRING), 0.55, 0.0, 0.3);
        }

        // Four Ionic columns on pedestals.
        for z in COLUMNS {
            let at = Vec2::new(BLOCK[0] - 1.55, MIDDLE + z);
            self.on_face(Mat::Stone, wall, z, (-1.0, 1.7), 1.45, 0.0, 1.5);
            self.on_face(Mat::Trim, wall, z, (1.7, 1.95), 1.3, 0.0, 1.4);
            self.shaft(Mat::Putty, at, (f + 1.95, f + 10.5), (0.6, 0.5));
            self.on_face(Mat::Trim, wall, z, (10.5, 10.75), 1.15, 0.15, 1.2);
            for volute in [-0.55, 0.55] {
                self.on_face(Mat::Putty, wall, z + volute, (10.75, 11.2), 0.35, 0.2, 1.1);
            }
            self.on_face(Mat::Trim, wall, z, (11.2, 11.4), 1.45, 0.1, 1.35);
            // Each column carries its own part of the entablature, and an eagle.
            self.on_face(Mat::Putty, wall, z, (11.4, 12.9), 1.3, 0.0, 1.4);
            self.on_face(Mat::Putty, wall, z, (13.3, 17.2), 1.15, 0.0, 0.35);
            self.station_eagle(wall, z, 13.3);
        }
        // The entablature across, the attic over it and its cornice.
        for (low, high, deep) in [
            (11.4, 11.9, 0.45),
            (12.0, 12.6, 0.3),
            (12.9, 13.3, 1.0),
            (17.2, 17.8, 0.8),
        ] {
            self.on_face(Mat::Trim, wall, 0.0, (low, high), wide + 0.4, -0.3, deep + 0.3);
        }
        // Carved cartouches between each pair of columns.
        for z in [-6.0, 6.0] {
            self.on_face(Mat::Stone, wall, z, (8.0, 10.0), 0.9, 0.0, 0.22);
            self.lunette(Mat::Stone, wall, z, 10.0, 0.45, 0.23);
        }
        // The words over the arch.
        self.letters(
            Mat::Charcoal,
            "TERMINAL STATION",
            wall.at(0.0, 14.6, 0.05),
            wall.right,
            wall.out,
            0.085,
        );

        // The gable over it all, with its half-round window.
        let base = wall.at(0.0, 17.8, -0.4);
        self.gable(Mat::Putty, base, wall.right, wall.out, wide - 1.2, 3.4, 0.7);
        for side in [-1.0, 1.0] {
            self.bar(Mat::Trim, wall, (side * (PAVILION - 0.6), 17.85), (0.0, 21.3), 0.0, 0.4);
        }
        self.lunette(Mat::Glass, wall, 0.0, 18.3, 1.3, 0.0);
        self.arch_band(Mat::Trim, wall, 0.0, 18.3, 1.3, 0.25, 0.15);
    }

    /// As `glazing`, but see-through, with no dark pane.
    fn clear_glazing(
        &mut self,
        face: Face,
        aside: f32,
        (low, high): (f32, f32),
        wide: f32,
        (across, up): (usize, usize),
        frame: Mat,
    ) {
        // Within the frames: they are seen from both sides.
        self.on_face(
            Mat::ClearGlass,
            face,
            aside,
            (low + 0.01, high - 0.01),
            wide - 0.02,
            0.02,
            0.02,
        );
        for i in 0..=across {
            let x = aside + wide * (i as f32 / across as f32 - 0.5);
            let thick = if i == 0 || i == across { 0.14 } else { 0.07 };
            self.on_face(frame, face, x, (low, high), thick, 0.0, 0.09);
        }
        for i in 0..=up {
            let half = if i == 0 || i == up { 0.07 } else { 0.03 };
            let y = (low + (high - low) * i as f32 / up as f32).clamp(low + half, high - half);
            self.on_face(frame, face, aside, (y - half, y + half), wide, 0.0, 0.09);
        }
    }

    /// A stone eagle with its wings half open, standing on a block.
    fn station_eagle(&mut self, face: Face, aside: f32, height: f32) {
        self.on_face(Mat::Trim, face, aside, (height, height + 0.45), 0.8, 0.35, 0.8);
        let at = |a: f32, y: f32| face.at(aside + a * 1.3, height + y * 1.3 - 0.1, 0.85);
        self.mat(Mat::Stone).tuft(at(0.0, 1.15), Vec3::new(0.34, 0.6, 0.34));
        self.mat(Mat::Stone).tuft(at(0.1, 1.9), Vec3::splat(0.22));
        self.mat(Mat::Stone)
            .block(at(0.34, 1.86), face.right, Vec3::new(0.25, 0.1, 0.1));
        for side in [-1.0, 1.0] {
            let along = (face.right * side * 0.55 + Vec3::Y).normalize();
            let up = face.out.cross(along).normalize();
            self.mat(Mat::Stone)
                .tilted_block(at(side * 0.55, 1.45), along, up, Vec3::new(1.15, 0.45, 0.16));
        }
    }

    /// Windows on the parts of the main block and the wings that the front does not show.
    fn station_ends_and_back(&mut self) {
        let f = floor();
        let [x0, z0, x1, z1] = BLOCK;
        // The top storey shows over the wings.
        for (face, from, to) in [
            (Face::north((x0 + x1) / 2.0, z0, f), -11.0, 11.0),
            (Face::south((x0 + x1) / 2.0, z1, f), -11.0, 11.0),
            (Face::east(x1, MIDDLE, f), -34.0, 34.0),
        ] {
            let count = ((to - from) / 3.2_f32) as usize;
            for i in 0..=count {
                let at = from + i as f32 * (to - from) / count as f32;
                // The half-round window of the hall takes the middle of the back.
                if to > 30.0 && at.abs() < 3.8 {
                    continue;
                }
                self.glazing(face, at, (11.3, 13.3), 1.2, (2, 3), Mat::Ivy);
            }
        }
        // The wings' brick walls towards 5th Street, and their windows all round.
        for (x, z0, z1) in [(581.0, 58.1, 104.7), (581.0, 192.4, 232.0)] {
            self.fill(Mat::RedBrick, [x - 0.12, z0, x, z1], f - 1.0, f + 8.4);
            let face = Face::west(x - 0.12, (z0 + z1) / 2.0, f);
            for i in 0..8 {
                let at = (i as f32 - 3.5) * (z1 - z0 - 3.0) / 8.0;
                self.glazing(face, at, (2.6, 4.8), 2.0, (3, 3), Mat::Ivy);
                self.glazing(face, at, (5.8, 7.6), 1.4, (2, 3), Mat::Ivy);
            }
        }
        // The ground is higher behind the station than before it.
        let north = Face::north(600.4, 58.1, map::ground(Vec2::new(602.0, 56.0)));
        let south = Face::south(600.4, 234.0, map::ground(Vec2::new(602.0, 236.0)));
        for (face, i) in [north, south]
            .into_iter()
            .flat_map(|face| (0..2).map(move |i| (face, i)))
        {
            self.glazing(face, (i as f32 - 0.5) * 3.4, (0.9, 3.6), 1.8, (3, 3), Mat::Ivy);
        }
        for [x, z] in SKYLIGHTS {
            self.fill(Mat::Trim, [x - 2.1, z - 2.6, x + 2.1, z + 2.6], f + 7.2, f + 7.5);
            self.hip(Mat::Shingle, [x - 1.9, z - 2.4, x + 1.9, z + 2.4], f + 7.5, f + 9.0);
        }
        // Coolers on the roofs.
        for [x, z, y] in [
            [592.0, 70.0, 9.0],
            [592.0, 84.0, 9.0],
            [592.0, 98.0, 9.0],
            [582.0, 228.5, 8.6],
            [584.5, 228.5, 8.6],
        ] {
            self.fill(Mat::Steel, [x - 0.9, z - 0.9, x + 0.9, z + 0.9], f + y, f + y + 1.1);
        }
    }

    /// Before the door: planters, flags, and the black posts with their pairs of floodlights.
    fn station_forecourt(&mut self) {
        for [x0, z0, x1, z1] in PLANTERS {
            let y = map::ground(Vec2::new(x0, (z0 + z1) / 2.0));
            self.fill(Mat::Concrete, [x0, z0, x1, z1], y - 0.4, y + 0.65);
            self.fill(
                Mat::Mulch,
                [x0 + 0.15, z0 + 0.15, x1 - 0.15, z1 - 0.15],
                y + 0.65,
                y + 0.68,
            );
            self.mat(Mat::DarkLeaf).tuft(
                Vec3::new((x0 + x1) / 2.0, y + 1.0, (z0 + z1) / 2.0),
                Vec3::new((x1 - x0) * 0.45, 0.55, (z1 - z0) * 0.4),
            );
        }
        for (i, z) in FLAGS.into_iter().enumerate() {
            let base = on_ground([560.75, z]);
            self.mat(Mat::Metal)
                .block(base + Vec3::Y * 7.0, Vec3::X, Vec3::new(0.14, 14.0, 0.14));
            self.mat(Mat::Gold).tuft(base + Vec3::Y * 14.1, Vec3::splat(0.16));
            // Georgia's flag has three broad bars, and the national flag thirteen narrow ones.
            let stripes = if i == 0 { 3 } else { 13 };
            for stripe in 0..stripes {
                let mat = if stripe % 2 == 0 {
                    Mat::RedCloth
                } else {
                    Mat::WhitePaint
                };
                let tall = 1.8 / stripes as f32;
                self.mat(mat).block(
                    base + Vec3::new(0.0, 13.8 - (stripe as f32 + 0.5) * tall, 1.45),
                    Vec3::X,
                    Vec3::new(0.04, tall, 2.7),
                );
            }
            self.mat(Mat::BlueCloth)
                .block(base + Vec3::new(0.0, 13.3, 0.65), Vec3::X, Vec3::new(0.07, 1.0, 1.1));
        }
        for z in [116.0, 127.0, 137.0, 162.0, 172.0, 182.0] {
            let base = on_ground([569.0, z]);
            self.mat(Mat::Metal)
                .block(base + Vec3::Y * 2.5, Vec3::X, Vec3::new(0.16, 5.0, 0.16));
            self.mat(Mat::Metal)
                .block(base + Vec3::Y * 5.0, Vec3::X, Vec3::new(0.12, 0.12, 1.2));
            for side in [-0.6, 0.6] {
                self.mat(Mat::Charcoal)
                    .block(base + Vec3::new(0.0, 5.2, side), Vec3::X, Vec3::new(0.35, 0.3, 0.45));
            }
        }
    }
}
