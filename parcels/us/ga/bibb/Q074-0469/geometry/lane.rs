//! The utility poles along Poplar Street Lane, the power and fiber lines on them, and the two signs at its corner.

use super::{hall::IRON, shapes::Face, *};

const WOOD: u32 = 0x6a5a4a;
const STEEL: u32 = 0x9da2a3;
const TANK: u32 = 0xa9b0b4;

/// A pole: where it stands, its height above the ground, and its radius at the foot.
struct Pole {
    at: Vec2,
    tall: f32,
    foot: f32,
}

/// By the back of the fire station, at both sides of 1st Street, and the two further west.
const CORNER: Pole = Pole {
    at: Vec2::new(-214.4, 423.3),
    tall: 11.0,
    foot: 0.17,
};
const TRANSFORMERS: Pole = Pole {
    at: Vec2::new(-166.0, 425.8),
    tall: 12.9,
    foot: 0.17,
};
const EAST: Pole = Pole {
    at: Vec2::new(-137.7, 424.5),
    tall: 13.3,
    foot: 0.17,
};
/// The parking deck of 552 D.T. Walton Sr. Way took the place of the pole at -245.3 425.1. Its lines go to the pole across the lane, which is in
/// `data/street-devices.txt`.
const WEST: Pole = Pole {
    at: Vec2::new(-246.9, 409.8),
    tall: 11.7,
    foot: 0.15,
};
const STREET: Pole = Pole {
    at: Vec2::new(-244.0, 395.0),
    tall: 8.9,
    foot: 0.15,
};
const POLES: [Pole; 4] = [CORNER, TRANSFORMERS, EAST, STREET];
/// The street light on 1st Street that the fiber lines cross at.
const LIGHT: Pole = Pole {
    at: Vec2::new(-160.4, 430.6),
    tall: 8.6,
    foot: 0.1,
};

const NO_ENTRY: Vec2 = Vec2::new(-212.9, 423.5);
/// The post of the stop sign, on the corner of the retaining wall.
const STOP: Vec2 = Vec2::new(-213.45, 418.2);

impl Pole {
    /// The point so high above its foot.
    fn up(&self, height: f32) -> Vec3 {
        at(self.at.x, self.at.y, ground_at(self.at.x, self.at.y) + height)
    }
}

/// Where a line hangs after a part `t` of its way, when its middle sags so much of its length.
fn hang(from: Vec3, to: Vec3, sag: f32, t: f32) -> Vec3 {
    from.lerp(to, t) - Vec3::Y * 4.0 * t * (1.0 - t) * from.distance(to) * sag
}

impl Scene {
    pub(super) fn ch_lane(&mut self) {
        for pole in &POLES {
            let low = ground_at(pole.at.x, pole.at.y);
            self.ch_round(
                WOOD,
                pole.at.x,
                pole.at.y,
                [low - 0.3, low + pole.tall],
                [pole.foot, pole.foot * 0.7],
                8,
            );
        }
        self.ch_pole_fittings();
        self.ch_power_lines();
        self.ch_fiber_lines();
        self.ch_street_light();
        self.ch_lane_signs();
    }

    fn ch_line(&mut self, from: Vec3, to: Vec3, sag: f32, thick: f32) {
        let pieces = ((from.distance(to) / 2.5) as usize).clamp(6, 20);
        for i in 0..pieces {
            let [a, b] = [i, i + 1].map(|i| hang(from, to, sag, i as f32 / pieces as f32));
            self.ch_bar(IRON, a, b, thick);
        }
    }

    /// A loop of spare cable on a line, `along` it and hanging below it, so wide and so high.
    fn ch_coil(&mut self, top: Vec3, along: Vec3, wide: f32, high: f32) {
        let along = Vec3::new(along.x, 0.0, along.z).normalize();
        let rim = |i: usize| {
            let turn = i as f32 / 14.0 * std::f32::consts::TAU;
            top + along * turn.sin() * wide / 2.0 + Vec3::Y * (turn.cos() - 1.0) * high / 2.0
        };
        for i in 0..14 {
            self.ch_bar(IRON, rim(i), rim(i + 1), 0.045);
        }
    }

    fn ch_pole_fittings(&mut self) {
        // The corner pole: a bracket arm over the lane, a lamp, a pipe up its side and a plate.
        self.ch_bar(IRON, CORNER.up(9.4), CORNER.up(10.3) + Vec3::new(1.3, 0.0, 0.9), 0.07);
        self.ch_bar(STEEL, CORNER.up(5.5), CORNER.up(5.5) + Vec3::new(-0.4, 0.0, 0.1), 0.06);
        let lamp = CORNER.up(5.5) - Vec3::Y * base();
        self.ch_round(
            0xc6cbcc,
            CORNER.at.x - 0.42,
            CORNER.at.y + 0.1,
            [lamp.y - 0.12, lamp.y + 0.12],
            [0.17, 0.09],
            10,
        );
        self.ch_round(
            0xe8e6da,
            CORNER.at.x - 0.42,
            CORNER.at.y + 0.1,
            [lamp.y - 0.24, lamp.y - 0.12],
            [0.07, 0.14],
            10,
        );
        self.ch_bar(
            STEEL,
            CORNER.up(0.0) + Vec3::new(-0.19, 0.0, -0.08),
            CORNER.up(5.0) + Vec3::new(-0.17, 0.0, -0.07),
            0.06,
        );
        self.ch_bar(
            0xc9ccca,
            CORNER.up(1.6) + Vec3::X * -0.2,
            CORNER.up(1.95) + Vec3::X * -0.2,
            0.09,
        );
        // Crossarms with their insulators.
        for (pole, heights) in [(&TRANSFORMERS, [10.6, 9.7]), (&EAST, [12.6, 11.6])] {
            for h in heights {
                self.ch_bar(WOOD, pole.up(h) - Vec3::Z * 0.75, pole.up(h) + Vec3::Z * 0.75, 0.1);
                for z in [-0.68, -0.3, 0.68] {
                    self.ch_bar(
                        0x8a8f92,
                        pole.up(h) + Vec3::Z * z,
                        pole.up(h + 0.22) + Vec3::Z * z,
                        0.07,
                    );
                }
            }
        }
        // Two transformers.
        let low = ground_at(TRANSFORMERS.at.x, TRANSFORMERS.at.y);
        for z in [-0.5, 0.5] {
            let (x, z) = (TRANSFORMERS.at.x, TRANSFORMERS.at.y + z);
            self.ch_round(TANK, x, z, [low + 8.5, low + 9.35], [0.27, 0.27], 10);
            self.ch_round(TANK, x, z, [low + 9.35, low + 9.42], [0.27, 0.12], 10);
            self.ch_round(TANK, x, z, [low + 8.44, low + 8.5], [0.2, 0.27], 10);
        }
    }

    fn ch_power_lines(&mut self) {
        // Three wires along the lane, and the twisted one under them.
        for z in [-0.68, -0.3, 0.68] {
            self.ch_line(
                TRANSFORMERS.up(10.85) + Vec3::Z * z,
                EAST.up(12.85) + Vec3::Z * z,
                0.012,
                0.025,
            );
        }
        for h in [9.4, 10.1] {
            self.ch_line(CORNER.up(h), TRANSFORMERS.up(h + 0.2), 0.015, 0.025);
        }
        self.ch_line(CORNER.up(7.7), TRANSFORMERS.up(8.2), 0.03, 0.045);
        self.ch_line(TRANSFORMERS.up(8.2), EAST.up(9.5), 0.02, 0.045);
        self.ch_line(CORNER.up(7.8), WEST.up(8.7), 0.015, 0.035);
    }

    /// The fiber lines: to City Hall and the station's wing, west and east along the lane, and over the
    /// car park to D. T. Walton Sr. Way.
    fn ch_fiber_lines(&mut self) {
        let wall = |x: f32, h: f32| at(x, 396.56, h);
        let hall = [
            (6.85, wall(-198.6, 9.98), 0.035, 0.035),
            (6.4, wall(-198.5, 9.95), 0.04, 0.06),
            (6.2, wall(-198.35, 9.92), 0.05, 0.03),
            (6.0, wall(-198.3, 9.88), 0.08, 0.025),
        ];
        for (h, to, sag, thick) in hall {
            self.ch_line(CORNER.up(h), to, sag, thick);
        }
        self.ch_line(CORNER.up(5.9), at(-210.86, 410.9, 2.8), 0.015, 0.03);
        self.ch_bar(IRON, at(-210.8, 410.9, 2.8), at(-210.95, 410.9, 2.8), 0.08);
        // Spare cable: hung in loops on the wall of City Hall, and on the lines beside the pole.
        self.ch_ring(IRON, Face::South(396.5), -198.45, 9.8, 0.26, 0.03, 0.06);
        let (from, to) = (CORNER.up(6.4), wall(-198.5, 9.95));
        self.ch_coil(hang(from, to, 0.04, 0.06), to - from, 1.0, 1.0);
        self.ch_coil(hang(from, to, 0.04, 0.1), to - from, 0.6, 0.18);
        // East: over the lane to the light on 1st Street, and across to the next pole.
        for (h, thick) in [(6.3, 0.06), (6.0, 0.035)] {
            self.ch_line(CORNER.up(h), LIGHT.up(h + 0.2), 0.02, thick);
            self.ch_line(LIGHT.up(h + 0.2), EAST.up(h + 0.3), 0.012, thick);
        }
        let (from, to) = (CORNER.up(6.3), LIGHT.up(6.5));
        self.ch_coil(hang(from, to, 0.02, 0.03), to - from, 0.6, 0.18);
        // West along the lane, and the thick one over the car park.
        for (h, thick) in [(6.4, 0.06), (6.1, 0.03)] {
            self.ch_line(CORNER.up(h), WEST.up(h + 1.0), 0.015, thick);
        }
        self.ch_line(CORNER.up(6.9), STREET.up(6.2), 0.012, 0.075);
    }

    fn ch_street_light(&mut self) {
        let low = ground_at(LIGHT.at.x, LIGHT.at.y);
        self.ch_round(
            STEEL,
            LIGHT.at.x,
            LIGHT.at.y,
            [low - 0.2, low + LIGHT.tall],
            [LIGHT.foot, 0.05],
            8,
        );
        self.ch_bar(
            STEEL,
            LIGHT.up(LIGHT.tall - 0.1),
            LIGHT.up(LIGHT.tall + 0.15) + Vec3::X * 1.7,
            0.06,
        );
        let head = LIGHT.up(LIGHT.tall + 0.15) + Vec3::X * 1.9;
        self.tinted(STEEL, |b| b.block(head, Vec3::X, Vec3::new(0.6, 0.12, 0.26)));
        self.ch_bar(IRON, LIGHT.up(6.4) - Vec3::Z * 0.4, LIGHT.up(6.4) + Vec3::Z * 0.4, 0.07);
    }

    /// The lane is one way, to the west.
    fn ch_lane_signs(&mut self) {
        let low = ground_at(NO_ENTRY.x, NO_ENTRY.y);
        self.ch_round(
            0x6d6250,
            NO_ENTRY.x,
            NO_ENTRY.y,
            [low - 0.2, low + 2.7],
            [0.035, 0.035],
            6,
        );
        let face = Face::West(NO_ENTRY.x - 0.04);
        self.ch_slab(
            0xe9e9e6,
            face,
            [NO_ENTRY.y - 0.38, NO_ENTRY.y + 0.38],
            [low + 1.95, low + 2.71],
            [0.0, 0.02],
        );
        let sign = [
            Shape::Ellipse(0xb3222a, [38.0, 38.0], [35.0, 35.0], 0.0),
            Shape::rect(0xf2f2ee, [9.0, 33.0, 67.0, 43.0]),
            Shape::Text(0xf2f2ee, "DO NOT", [38.0, 22.0], 1.3),
            Shape::Text(0xf2f2ee, "ENTER", [38.0, 54.0], 1.3),
        ];
        self.ch_sign(face, NO_ENTRY.y, low + 2.71, &sign);
        // The stop sign, for those who come out of the lane.
        self.ch_bar(IRON, at(STOP.x, STOP.y, 1.3), at(STOP.x, STOP.y, 3.5), 0.06);
        let face = Face::East(STOP.x + 0.04);
        let octagon = |by: f32| -> Vec<[f32; 2]> {
            (0..8)
                .map(|i| {
                    (Vec2::splat(38.0) + Vec2::from_angle((i as f32 + 0.5) * std::f32::consts::FRAC_PI_4) * by).into()
                })
                .collect()
        };
        let stop = [
            Shape::Poly(0xf2f2ee, octagon(41.0)),
            Shape::Poly(0xb3222a, octagon(38.0)),
            Shape::Text(0xf2f2ee, "STOP", [38.0, 38.0], 2.3),
        ];
        self.ch_sign(face, STOP.y, 3.5, &stop);
        self.ch_sign(
            Face::West(STOP.x - 0.04),
            STOP.y,
            3.5,
            &[Shape::Poly(0xa9adab, octagon(41.0))],
        );
    }

    /// A sign 0.76 m wide, with its top at a height.
    fn ch_sign(&mut self, face: Face, along: f32, top: f32, shapes: &[Shape]) {
        let corner = face.point(face.aside(along, -0.38), top, 0.025);
        self.picture(
            Place {
                corner,
                right: face.right(),
                down: Vec3::NEG_Y,
                out: face.out(),
            },
            [76.0, 76.0],
            0.01,
            0.7,
            shapes,
        );
    }
}
