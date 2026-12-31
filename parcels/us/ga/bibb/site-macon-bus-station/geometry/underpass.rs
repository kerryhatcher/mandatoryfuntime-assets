//! The Poplar Street underpass: two road lanes and two footways in a cutting through the railroad's bank,
//! with the deck for the tracks over them.

use crate::city::world::masonry::Face;

use super::*;

/// The ground that is cut away, from west to east. Its middle and half-width along z follow.
const CUT: [f32; 2] = [578.0, 666.0];
/// The deck, and with it the covered part, from the west face to the east one.
const DECK: [f32; 2] = [578.8, 665.2];
pub(super) const MIDDLE: f32 = 328.0;
const HALF: f32 = 12.0;
/// The rows of the walls and piers, as distances south of the middle: outer wall, arches, middle piers, arches,
/// outer wall.
const OUTER: [[f32; 2]; 2] = [[-12.0, -10.8], [10.8, 12.0]];
const ROWS: [[f32; 2]; 3] = [[-8.2, -7.2], [-0.5, 0.5], [7.2, 8.2]];
/// From one pier of an arcade to the next, and how long each is.
const BAY: f32 = 4.5;
const PIER: f32 = 2.5;

/// The height of the road at this x, from the street west of the bank to the one east of it.
pub(super) fn road(x: f32) -> f32 {
    let [west, east] = [576.0, 668.0].map(|x| map::ground(Vec2::new(x, MIDDLE)));
    west.lerp(east, ((x - 576.0) / 92.0).clamp(0.0, 1.0))
}

/// The height of the top of the bank at this x, taken just north of the cutting.
fn top(x: f32) -> f32 {
    map::ground(Vec2::new(x.clamp(584.0, 660.0), MIDDLE - HALF - 2.0))
}

/// Splits a run along x into pieces of about `long`: the ends of each.
fn pieces([from, to]: [f32; 2], long: f32) -> impl Iterator<Item = (f32, f32)> {
    let n = ((to - from) / long).ceil().max(1.0) as usize;
    let each = (to - from) / n as f32;
    (0..n).map(move |i| (from + i as f32 * each, from + (i + 1) as f32 * each))
}

/// A rectangle from one x to another, between two distances south of the middle.
fn strip((x0, x1): (f32, f32), [a, b]: [f32; 2]) -> [f32; 4] {
    [x0, MIDDLE + a, x1, MIDDLE + b]
}

/// Where the piers of the arcades start.
fn piers() -> impl Iterator<Item = f32> {
    let bays = ((DECK[1] - DECK[0] - PIER) / BAY).floor();
    let each = (DECK[1] - DECK[0] - PIER) / bays;
    (0..=bays as usize).map(move |i| DECK[0] + i as f32 * each)
}

pub(super) fn cellars() -> impl Iterator<Item = ([f32; 4], f32)> {
    pieces(CUT, 4.0).map(|(x0, x1)| (strip((x0, x1), [-HALF, HALF]), road((x0 + x1) / 2.0)))
}

/// Wall packs along the divider. The June 2023 photos show them lit even by day.
fn lamps() -> impl Iterator<Item = (Vec3, Vec3)> {
    crate::city::devices::wall_lights()
        .filter(|(at, _, _)| (DECK[0]..=DECK[1]).contains(&at.x) && (at.y - MIDDLE).abs() <= HALF)
        .map(|(at, tall, face)| (Vec3::new(at.x, road(at.x) + tall, at.y), face))
}

impl Scene {
    /// The road, walls, piers, deck and faces, which are also seen from afar.
    pub(super) fn underpass_shell(&mut self) {
        for (x0, x1) in pieces(CUT, 4.0) {
            let y = road((x0 + x1) / 2.0);
            self.fill(Mat::Asphalt, strip((x0, x1), [-HALF, HALF]), y - 1.0, y - 0.01);
            for side in [-9.5, 9.5] {
                self.fill(
                    Mat::Concrete,
                    strip((x0, x1), [side - 1.3, side + 1.3]),
                    y - 0.5,
                    y + 0.05,
                );
            }
        }
        for (x0, x1) in pieces(DECK, 4.0) {
            let (x, y) = ((x0 + x1) / 2.0, top((x0 + x1) / 2.0));
            for row in OUTER {
                self.fill(Mat::PaintGrey, strip((x0, x1), row), road(x) - 1.0, y - 1.0);
            }
            // The three surveyed ballast beds start east of the last slot.
            // Recess the roof below their lowest point (-2.607 m) so the
            // original flat gravel cannot cover the ties on tracks 7 and 8.
            let grade = if x1 > 634.0 { y.min(-2.65) } else { y };
            self.fill(Mat::PaintGrey, strip((x0, x1), [-HALF, HALF]), y - 1.1, grade - 0.1);
            let surface = if x < 622.0 { Mat::Concrete } else { Mat::Dirt };
            self.fill(surface, strip((x0, x1), [-HALF, HALF]), grade - 0.1, grade - 0.01);
            // The beams over the arcades.
            for row in ROWS {
                self.fill(Mat::PaintGrey, strip((x0, x1), row), road(x) + 4.3, y - 1.1);
            }
        }
        // The slots in the deck.
        for x in [606.0, 630.5] {
            for (a, b) in [(-6.5, -0.8), (0.8, 6.5)] {
                self.fill(Mat::Charcoal, strip((x, x + 2.4), [a, b]), top(x) - 0.01, top(x) + 0.01);
            }
        }
        for x in piers() {
            for row in ROWS {
                self.fill(Mat::PaintGrey, strip((x, x + PIER), row), road(x) - 0.5, road(x) + 4.3);
            }
        }
        // The lintel and parapet of each face.
        for (x0, x1) in [(DECK[0], DECK[0] + 1.2), (DECK[1] - 1.2, DECK[1])] {
            let (y, up) = (road(x0), top(x0));
            self.fill(Mat::PaintGrey, strip((x0, x1), [-HALF, HALF]), y + 4.5, up + 0.9);
            self.fill(
                Mat::Trim,
                strip((x0 - 0.15, x1 + 0.15), [-HALF - 0.2, HALF + 0.2]),
                up + 0.9,
                up + 1.15,
            );
        }
    }

    /// What is only seen from close by: the arches between the piers, and the lamps.
    pub(super) fn underpass_details(&mut self) {
        let starts: Vec<f32> = piers().collect();
        for pair in starts.windows(2) {
            let (from, to) = (pair[0] + PIER, pair[1]);
            let (middle, radius) = ((from + to) / 2.0, (to - from) / 2.0);
            let y = road(middle);
            for [a, b] in [ROWS[0], ROWS[2]] {
                for face in [
                    Face::north(middle, MIDDLE + a + 0.1, y),
                    Face::south(middle, MIDDLE + b - 0.1, y),
                ] {
                    for i in 0..8 {
                        // Fill the wall above a round arch.
                        let edge = |i: usize| {
                            let x = -radius + i as f32 * radius / 4.0;
                            (x, 2.2 + radius * (1.0 - (x / radius).powi(2)).max(0.0).sqrt())
                        };
                        let ((x0, y0), (x1, y1)) = (edge(i), edge(i + 1));
                        let [p, q, r, s] = [
                            face.at(x0, y0, 0.0),
                            face.at(x1, y1, 0.0),
                            face.at(x1, 4.35, 0.0),
                            face.at(x0, 4.35, 0.0),
                        ];
                        self.mat(Mat::PaintGrey).triangle([p, q, r], face.out);
                        self.mat(Mat::PaintGrey).triangle([p, r, s], face.out);
                        self.bar(Mat::Trim, face, (x0, y0), (x1, y1), 0.02, 0.14);
                    }
                }
            }
        }
        for (at, face) in lamps() {
            self.mat(Mat::Metal)
                .block(at + face * 0.07, Vec3::X, Vec3::new(0.46, 0.32, 0.16));
            self.mat(Mat::SignGlow)
                .block(at + face * 0.19 - Vec3::Y * 0.04, Vec3::X, Vec3::new(0.38, 0.20, 0.10));
        }
    }
}

#[test]
fn the_divider_lights_face_the_lanes_above_the_road() {
    let mut counts = [0, 0];
    for (at, face) in lamps() {
        let side = usize::from(face.z > 0.0);
        counts[side] += 1;
        assert!(face.z.abs() > 0.999);
        assert_eq!(at.z, MIDDLE + ROWS[1][side]);
        assert!((at.y - road(at.x) - 4.572).abs() < 0.001);
    }
    assert_eq!(counts, [9, 10]);
}
