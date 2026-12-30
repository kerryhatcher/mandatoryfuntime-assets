//! The great door in the foot of the tower, the steps that split in front of it, and the church's sign.

use super::{draw::*, tower::*, *};
use crate::city::world::art::Shape;

/// The door's middle, how wide it is, and where it stands, set back in the tower.
pub const DOOR_X: f32 = -115.8;
pub const DOOR_WIDE: f32 = 2.4;
pub const DOOR_Z: f32 = 0.3;
/// The height of the door and the arch's springing.
pub const DOOR_TOP: f32 = 6.8;
const SPRING: f32 = 7.6;
/// Half the width of the outermost order.
pub const OUTER: f32 = 2.25;

/// The landing, where the steps split.
pub const LANDING: [f32; 4] = [-117.5, -114.1, -3.4, -1.5];
pub const LANDING_Y: f32 = 1.74;
/// The two flights: the x of their feet.
pub const WEST_FOOT: f32 = -120.7;
pub const EAST_FOOT: f32 = -110.9;

/// The top of the wall in front of the steps, over `x`.
fn parapet(x: f32) -> f32 {
    let t = ((x - DOOR_X).abs() - 1.3) / 2.6;
    let t = t.clamp(0.0, 1.0);
    2.05 - (2.05 - 0.75) * t * t * (3.0 - 2.0 * t)
}

impl Scene {
    /// The tower's front, round the doorway.
    pub(super) fn fpc_entrance_shell(&mut self) {
        let face = Face::North(Z0);
        self.fpc_slab(STUCCO, face, [X0, DOOR_X - OUTER], [-3.0, 12.5], 0.0);
        self.fpc_slab(STUCCO, face, [DOOR_X + OUTER, X1], [-3.0, 12.5], 0.0);
        self.fpc_slab(STUCCO, face, [DOOR_X - OUTER, DOOR_X + OUTER], [-3.0, FLOOR], 0.0);
        let steps = 24;
        for i in 0..steps {
            let x = |i: usize| DOOR_X - OUTER * (PI * i as f32 / steps as f32).cos();
            let y = |i: usize| SPRING + OUTER * (PI * i as f32 / steps as f32).sin();
            self.fpc_poly(
                STUCCO,
                face,
                &[[x(i), y(i)], [x(i + 1), y(i + 1)], [x(i + 1), 12.5], [x(i), 12.5]],
                0.0,
            );
        }
    }

    pub(super) fn fpc_entrance_details(&mut self) {
        // Three round orders, each stepping further back, on slim columns.
        for i in 0..3 {
            let radius = OUTER - 0.35 * i as f32;
            let (front, back) = (Z0 + 0.2 * i as f32, Z0 + 0.2 * (i + 1) as f32);
            let inner = radius - 0.35;
            let rgb = [TRIM, STUCCO, TRIM][i];
            let face = Face::North(back);
            self.fpc_ring(rgb, face, [DOOR_X, SPRING], [inner, 0.35], [0.0, PI], 0.0);
            for side in [-1.0, 1.0] {
                let (a, b) = (DOOR_X + side * inner, DOOR_X + side * radius);
                self.fpc_slab(rgb, face, [a.min(b), a.max(b)], [FLOOR, SPRING], 0.0);
                // The reveal, the slim column in front of it, its base and its cap.
                let x = DOOR_X + side * radius;
                self.fpc_slab(
                    SHADE,
                    if side < 0.0 { Face::East(x) } else { Face::West(x) },
                    [front, back],
                    [FLOOR, SPRING],
                    0.0,
                );
                let post = [DOOR_X + side * (radius - 0.09), front + 0.09];
                self.fpc_taper(TRIM, post, 8, [FLOOR, 0.085], [SPRING - 0.3, 0.085]);
                self.fpc_taper(TRIM, post, 8, [FLOOR, 0.14], [FLOOR + 0.35, 0.11]);
                self.fpc_taper(TRIM, post, 8, [SPRING - 0.3, 0.1], [SPRING, 0.17]);
            }
            // The soffit of the arch.
            for k in 0..16 {
                let p = |k: usize, z: f32| {
                    let (sin, cos) = (PI * k as f32 / 16.0).sin_cos();
                    at(DOOR_X + radius * cos, SPRING + radius * sin, z)
                };
                let (sin, cos) = (PI * (k as f32 + 0.5) / 16.0).sin_cos();
                self.fpc_quad(
                    SHADE,
                    [p(k, front), p(k, back), p(k + 1, back), p(k + 1, front)],
                    Vec3::new(-cos, -sin, 0.0),
                );
            }
        }
        let face = Face::North(Z0);
        self.fpc_ring(TRIM, face, [DOOR_X, SPRING], [OUTER + 0.2, 0.28], [0.0, PI], 0.18);
        for side in [-1.0, 1.0] {
            let x = DOOR_X + side * (OUTER + 0.34);
            self.fpc_slab(TRIM, face, [x - 0.2, x + 0.2], [SPRING - 0.25, SPRING], 0.22);
            self.fpc_slab(STUCCO, face, [x - 0.1, x + 0.1], [2.4, SPRING], 0.1);
            self.fpc_slab(TRIM, face, [x - 0.3, x + 0.3], [2.4, 3.3], 0.2);
        }
        // Over the two leaves, the round fanlight: a ring of petals.
        let inner = Face::North(DOOR_Z);
        let half = DOOR_WIDE / 2.0;
        self.fpc_slab(DOOR, inner, [DOOR_X - half, DOOR_X + half], [DOOR_TOP, SPRING], 0.0);
        self.fpc_ring(DOOR, inner, [DOOR_X, SPRING], [0.0, half], [0.0, PI], 0.0);
        self.fpc_ring(TRIM, inner, [DOOR_X, 7.8], [0.78, 0.09], [0.0, 2.0 * PI], 0.04);
        self.fpc_ring(GLASS, inner, [DOOR_X, 7.8], [0.0, 0.78], [0.0, 2.0 * PI], 0.02);
        for i in 0..6 {
            let angle = i as f32 * PI / 3.0 + PI / 6.0;
            self.fpc_ring(
                TRIM,
                inner,
                [DOOR_X + 0.44 * angle.cos(), 7.8 + 0.44 * angle.sin()],
                [0.2, 0.045],
                [0.0, 2.0 * PI],
                0.05,
            );
        }
        self.fpc_ring(TRIM, inner, [DOOR_X, 7.8], [0.1, 0.07], [0.0, 2.0 * PI], 0.05);
        // The doorway's own step, back to the doors.
        self.fpc_box(
            GRANITE,
            [DOOR_X - OUTER, DOOR_X + OUTER],
            [FLOOR - 0.2, FLOOR],
            [Z0, DOOR_Z],
        );
        // The black lantern that hangs in the arch.
        let lantern = at(DOOR_X, 6.2, Z0 - 0.15);
        self.fpc_beam(
            IRON,
            lantern + Vec3::Y * 0.4,
            at(DOOR_X, SPRING + OUTER - 1.0, Z0 - 0.15),
            0.025,
        );
        self.fpc_lantern(lantern, 0.75);
        // The National Register's plaque, beside the door.
        self.fpc_slab(0x5c5448, face, [-119.0, -118.45], [3.9, 4.35], 0.03);
        self.fpc_stair();
    }

    /// A black lantern with glowing sides, a cap and a knob.
    pub(super) fn fpc_lantern(&mut self, middle: Vec3, tall: f32) {
        self.mat(Mat::SignGlow)
            .block(middle, Vec3::X, Vec3::new(tall * 0.34, tall * 0.55, tall * 0.34));
        for x in [-0.19, 0.19] {
            for z in [-0.19, 0.19] {
                self.fpc_block(
                    IRON,
                    middle + Vec3::new(x, 0.0, z) * tall,
                    Vec3::X,
                    Vec3::new(tall * 0.05, tall * 0.62, tall * 0.05),
                );
            }
        }
        for (y, wide, high) in [
            (-0.33, 0.34, 0.07),
            (0.33, 0.52, 0.08),
            (0.42, 0.3, 0.1),
            (0.53, 0.08, 0.12),
        ] {
            self.fpc_block(
                IRON,
                middle + Vec3::Y * y * tall,
                Vec3::X,
                Vec3::new(wide * tall, high * tall, wide * tall),
            );
        }
    }

    fn fpc_stair(&mut self) {
        let [x0, x1, z0, z1] = LANDING;
        let (dx0, dx1) = (DOOR_X - 1.6, DOOR_X + 1.6);
        // Four risers from the door down to the landing.
        for i in 0..4 {
            let top = FLOOR - (i + 1) as f32 * (FLOOR - LANDING_Y) / 4.0;
            let z = Z0 - i as f32 * 0.3;
            self.fpc_box(GRANITE, [dx0, dx1], [-0.9, top], [z - 0.3, z]);
        }
        self.fpc_box(GRANITE, [x0, x1], [-0.9, LANDING_Y], [z0, z1]);
        // Ten risers down each way, curving out a little.
        for (from, to) in [(x0, WEST_FOOT), (x1, EAST_FOOT)] {
            for i in 0..10 {
                let top = LANDING_Y - (i + 1) as f32 * LANDING_Y / 10.0;
                let (a, b) = (
                    from + (to - from) * i as f32 / 10.0,
                    from + (to - from) * (i + 1) as f32 / 10.0,
                );
                self.fpc_box(GRANITE, [a.min(b), a.max(b)], [-0.9, top.max(0.02)], [z0, z1 - 0.2]);
            }
            // Black rails on both sides.
            for z in [z0 + 0.08, z1 - 0.28] {
                self.fpc_beam(IRON, at(from, LANDING_Y + 0.95, z), at(to, 0.95, z), 0.07);
                for i in 0..=5 {
                    let t = i as f32 / 5.0;
                    let (x, y) = (from + (to - from) * t, LANDING_Y * (1.0 - t));
                    self.fpc_beam(IRON, at(x, y, z), at(x, y + 0.95, z), 0.035);
                }
            }
        }
        for x in [dx0 + 0.06, dx1 - 0.06] {
            self.fpc_beam(IRON, at(x, FLOOR + 0.95, Z0), at(x, LANDING_Y + 0.95, z1), 0.07);
            self.fpc_beam(IRON, at(x, LANDING_Y, z1), at(x, LANDING_Y + 0.95, z1), 0.05);
        }
        // The stucco wall in front, high in the middle and sweeping down to piers at its ends.
        let (left, right) = (-120.0, -111.6);
        let pieces = 28;
        for i in 0..pieces {
            let x = |i: usize| left + (right - left) * i as f32 / pieces as f32;
            let (a, b) = (x(i), x(i + 1));
            let face = Face::North(z0 - 0.4);
            self.fpc_poly(
                STUCCO,
                face,
                &[[a, -0.9], [b, -0.9], [b, parapet(b)], [a, parapet(a)]],
                0.0,
            );
            self.fpc_poly(
                STUCCO,
                Face::South(z0),
                &[[a, -0.9], [b, -0.9], [b, parapet(b)], [a, parapet(a)]],
                0.0,
            );
            self.fpc_beam(TRIM, at(a, parapet(a), z0 - 0.2), at(b, parapet(b), z0 - 0.2), 0.14);
            self.fpc_quad(
                TRIM,
                [
                    at(a, parapet(a) + 0.07, z0 - 0.48),
                    at(b, parapet(b) + 0.07, z0 - 0.48),
                    at(b, parapet(b) + 0.07, z0 + 0.06),
                    at(a, parapet(a) + 0.07, z0 + 0.06),
                ],
                Vec3::Y,
            );
        }
        for x in [left - 0.25, right + 0.25] {
            self.fpc_box(STUCCO, [x - 0.28, x + 0.28], [-0.9, 1.1], [z0 - 0.48, z0 + 0.07]);
            self.fpc_box(TRIM, [x - 0.33, x + 0.33], [1.1, 1.2], [z0 - 0.53, z0 + 0.12]);
            self.fpc_taper(TRIM, [x, z0 - 0.2], 4, [1.2, 0.3], [1.42, 0.02]);
        }
        // Its sign: white blackletter on midnight blue.
        let blue = 0x141c34;
        let white = 0xeeeae0;
        let shapes = [
            Shape::Poly(
                white,
                vec![
                    [0.0, 12.0],
                    [12.0, 12.0],
                    [12.0, 0.0],
                    [148.0, 0.0],
                    [148.0, 12.0],
                    [160.0, 12.0],
                    [160.0, 58.0],
                    [148.0, 58.0],
                    [148.0, 70.0],
                    [12.0, 70.0],
                    [12.0, 58.0],
                    [0.0, 58.0],
                ],
            ),
            Shape::Poly(
                blue,
                vec![
                    [2.0, 14.0],
                    [14.0, 14.0],
                    [14.0, 2.0],
                    [146.0, 2.0],
                    [146.0, 14.0],
                    [158.0, 14.0],
                    [158.0, 56.0],
                    [146.0, 56.0],
                    [146.0, 68.0],
                    [14.0, 68.0],
                    [14.0, 56.0],
                    [2.0, 56.0],
                ],
            ),
            Shape::Text(white, "FIRST PRESBYTERIAN CHURCH", [80.0, 27.0], 1.0),
            Shape::Text(white, "FOUNDED 1826", [80.0, 48.0], 1.0),
        ];
        let face = Face::North(z0 - 0.4);
        self.fpc_picture(face, [DOOR_X + 0.8, 1.6], 0.02, [160.0, 70.0], 1.0, &shapes);
    }
}
