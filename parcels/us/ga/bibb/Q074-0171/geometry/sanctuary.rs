//! The sanctuary of 1858 from outside: walls, gables, roof, dormers, corner turrets, chimney and windows.

use super::{draw::*, *};

/// The middles of the five side windows, along z.
pub const BAYS: [f32; 5] = [5.7, 11.1, 16.5, 21.9, 27.3];
/// The dormers, and the pilaster strips below them, between the windows.
pub const DORMERS: [f32; 4] = [8.4, 13.8, 19.2, 24.6];
/// The corner turrets.
pub const TURRETS: [[f32; 2]; 4] = [[-126.0, 2.3], [-106.6, 2.3], [-126.0, 30.7], [-106.6, 30.7]];

pub const WEST: f32 = -126.3;
pub const EAST: f32 = -106.3;
pub const NORTH: f32 = 2.0;
pub const SOUTH: f32 = 31.0;
/// The lidar's heights are above the ground beside each wall, which is about this far below the datum. Heights
/// of things on the sanctuary's walls are taken from photos the same way, so this comes off them.
pub const DROP: f32 = 1.0;
pub const EAVE: f32 = 13.9 - DROP;
pub const RIDGE: f32 = 18.3 - DROP;
pub const MIDDLE: f32 = -116.3;

/// The height of the roof over `x`.
pub fn roof_at(x: f32) -> f32 {
    RIDGE - (x - MIDDLE).abs() * (RIDGE - EAVE) / (EAST - MIDDLE)
}

impl Scene {
    /// The walls, gables, roof, turrets and chimney: what is seen from any distance.
    pub(super) fn fpc_sanctuary_shell(&mut self) {
        // The side walls.
        for face in [Face::West(WEST), Face::East(EAST)] {
            self.fpc_slab(STUCCO, face, [NORTH, SOUTH], [-3.0, EAVE], 0.0);
        }
        // The front, on either side of the tower, and the back gable.
        let north = Face::North(NORTH);
        for (a, b) in [(WEST, tower::X0), (tower::X1, EAST)] {
            self.fpc_poly(
                STUCCO,
                north,
                &[[a, -3.0], [b, -3.0], [b, roof_at(b)], [a, roof_at(a)]],
                0.0,
            );
        }
        self.fpc_poly(
            STUCCO,
            Face::South(SOUTH),
            &[[WEST, -3.0], [EAST, -3.0], [EAST, EAVE], [MIDDLE, RIDGE], [WEST, EAVE]],
            0.0,
        );
        for (eave, side) in [(WEST - 0.3, -1.0), (EAST + 0.3, 1.0)] {
            let y = roof_at(MIDDLE + side * (EAST - MIDDLE + 0.3)) + 0.06;
            self.fpc_slope(METAL, SEAM, [eave, y], [MIDDLE, RIDGE + 0.06], [NORTH, SOUTH]);
        }
        self.fpc_box(
            SEAM,
            [MIDDLE - 0.12, MIDDLE + 0.12],
            [RIDGE, RIDGE + 0.16],
            [7.3, SOUTH],
        );
        // The dark coping up each gable.
        for (z, a, b) in [
            (NORTH, WEST, tower::X0),
            (NORTH, tower::X1, EAST),
            (SOUTH, WEST, MIDDLE),
            (SOUTH, MIDDLE, EAST),
        ] {
            self.fpc_beam(DARK, at(a, roof_at(a) + 0.1, z), at(b, roof_at(b) + 0.1, z), 0.28);
        }
        for centre in TURRETS {
            self.fpc_taper(STUCCO, centre, 8, [-3.0, 0.92], [3.4, 0.92]);
            self.fpc_taper(STUCCO, centre, 8, [3.4, 0.8], [14.6 - DROP, 0.8]);
            self.fpc_taper(DARK, centre, 8, [14.6 - DROP, 0.86], [14.95 - DROP, 1.05]);
            self.fpc_taper(DARK, centre, 8, [14.95 - DROP, 1.05], [15.3 - DROP, 0.92]);
        }
        self.fpc_box(STUCCO, [-114.0, -112.2], [12.0, 19.9], [30.05, 31.0]);
        self.fpc_box(TRIM, [-114.1, -112.1], [19.9, 20.2], [29.95, 31.1]);
        for z in DORMERS {
            for side in [-1.0, 1.0] {
                self.fpc_dormer(side, z);
            }
        }
    }

    /// A triangular dormer on the slope to one side, its face upright over the roof.
    fn fpc_dormer(&mut self, side: f32, z: f32) {
        let x = MIDDLE + side * 5.3;
        let (low, high) = (roof_at(x) + 0.08, roof_at(x) + 1.48);
        // Where its ridge runs into the roof.
        let back = MIDDLE + side * (5.3 - 1.4 * (EAST - MIDDLE) / (RIDGE - EAVE));
        let tip = at(x, high, z);
        for half in [-1.0, 1.0] {
            let corner = at(x + side * 0.12, low - 0.08, z + half * 1.12);
            let normal = Vec3::new(0.0, 1.12, half * 1.4).normalize();
            self.fpc_quad(
                METAL,
                [
                    corner,
                    tip + Vec3::X * side * 0.12,
                    at(back, high, z),
                    at(back, high - 0.02, z + half * 0.02),
                ],
                normal,
            );
            self.fpc_beam(
                TRIM,
                at(x + side * 0.1, low, z + half * 1.02),
                at(x + side * 0.1, high, z),
                0.14,
            );
        }
        let face = if side > 0.0 { Face::East(x) } else { Face::West(x) };
        self.fpc_poly(TRIM, face, &[[z - 1.0, low], [z + 1.0, low], [z, high]], 0.0);
        self.fpc_poly(
            GLASS,
            face,
            &[[z - 0.72, low + 0.17], [z + 0.72, low + 0.17], [z, high - 0.22]],
            0.01,
        );
        self.fpc_slab(TRIM, face, [z - 0.03, z + 0.03], [low + 0.15, high - 0.2], 0.03);
        self.fpc_slab(TRIM, face, [z - 0.4, z + 0.4], [low + 0.55, low + 0.61], 0.03);
    }

    /// Windows, doors, mouldings and pipes.
    pub(super) fn fpc_sanctuary_details(&mut self) {
        for (face, areaway) in [(Face::West(WEST), true), (Face::East(EAST), false)] {
            // The belt over the basement, and the strips between the windows.
            self.fpc_slab(TRIM, face, [NORTH, SOUTH], [2.18, 2.42], 0.22);
            self.fpc_slab(STUCCO, face, [NORTH, SOUTH], [1.8, 2.18], 0.1);
            for z in DORMERS {
                self.fpc_slab(STUCCO, face, [z - 0.65, z + 0.65], [2.4, EAVE - 0.2], 0.15);
            }
            let mut from = NORTH + 0.8;
            for z in DORMERS.into_iter().chain([SOUTH - 0.15]) {
                self.fpc_corbels(SHADE, face, [from, EAVE - 0.8], [z - 0.65, EAVE - 0.8]);
                from = z + 0.65;
            }
            for z in BAYS {
                self.fpc_lancet_window(face, z);
            }
            // The basement: doors with three small panes, and sashes of twelve.
            let doors: &[f32] = if areaway { &[] } else { &[26.6, 15.5, 5.5] };
            let windows: &[f32] = if areaway { &BAYS } else { &[20.8, 13.8, 11.8, 10.3, 8.8] };
            // The basement stands on the ground beside it, which falls away to the east.
            let outside = |z: f32| ground_at(face.p(z, 0.0, 0.5).x, z);
            for &z in doors {
                let low = outside(z);
                self.fpc_slab(TRIM, face, [z - 0.6, z + 0.6], [low, low + 2.6], 0.04);
                self.fpc_slab(SHADE, face, [z - 0.5, z + 0.5], [low, low + 2.5], 0.06);
                for i in 0..3 {
                    let y = low + 1.0 + i as f32 * 0.46;
                    self.fpc_slab(GLASS, face, [z - 0.16, z + 0.16], [y, y + 0.36], 0.07);
                }
            }
            for &z in windows {
                let low = outside(z);
                self.fpc_sash(face, z, [low + 0.6, (low + 2.6).min(1.95)], 1.05, [3, 4]);
            }
            // Downpipes.
            for z in [3.3, 13.5, 30.0] {
                self.fpc_slab(DARK, face, [z - 0.07, z + 0.07], [outside(z), EAVE - 0.1], 0.3);
                self.fpc_slab(DARK, face, [z - 0.18, z + 0.18], [EAVE - 0.5, EAVE - 0.15], 0.34);
            }
        }
        self.fpc_sanctuary_front();
        // The little crosses cut near the top of each turret.
        for [x, z] in TURRETS {
            for face in [
                Face::North(z - 0.8),
                Face::South(z + 0.8),
                Face::West(x - 0.8),
                Face::East(x + 0.8),
            ] {
                let s = if matches!(face, Face::North(_) | Face::South(_)) {
                    x
                } else {
                    z
                };
                self.fpc_slab(SHADE, face, [s - 0.24, s + 0.24], [13.75 - DROP, 14.25 - DROP], 0.015);
                self.fpc_slab(TRIM, face, [s - 0.05, s + 0.05], [13.8 - DROP, 14.2 - DROP], 0.04);
                self.fpc_slab(TRIM, face, [s - 0.18, s + 0.18], [13.95 - DROP, 14.05 - DROP], 0.04);
            }
        }
    }

    /// One of the tall side windows: two round-headed lights with small rings in the head between them.
    fn fpc_lancet_window(&mut self, face: Face, z: f32) {
        let (sill, crown, half) = (4.7 - DROP, 11.4 - DROP, 0.925);
        let spring = crown - half;
        self.fpc_arch(TRIM, face, z, 2.2, [sill - 0.1, crown + 0.18], 0.08);
        self.fpc_arch(TRIM, face, z, 1.85, [sill, crown], 0.09);
        for aside in [-0.43, 0.43] {
            self.fpc_arch(GLASS, face, z + aside, 0.7, [sill + 0.1, spring + 0.25], 0.1);
            // The leading, faintly.
            self.fpc_slab(
                0x3a4458,
                face,
                [z + aside - 0.012, z + aside + 0.012],
                [sill + 0.1, spring],
                0.11,
            );
            let mut y = sill + 0.55;
            while y < spring {
                self.fpc_slab(
                    0x3a4458,
                    face,
                    [z + aside - 0.35, z + aside + 0.35],
                    [y - 0.012, y + 0.012],
                    0.11,
                );
                y += 0.55;
            }
        }
        for y in [5.7 - DROP, 8.0 - DROP] {
            self.fpc_slab(TRIM, face, [z - half, z + half], [y - 0.035, y + 0.035], 0.12);
        }
        for (s, y, r) in [
            (0.0, spring + 0.52, 0.23),
            (-0.37, spring + 0.33, 0.1),
            (0.37, spring + 0.33, 0.1),
        ] {
            self.fpc_ring(GLASS, face, [z + s, y], [0.0, r], [0.0, 2.0 * PI], 0.11);
        }
        self.fpc_slab(TRIM, face, [z - 1.15, z + 1.15], [sill - 0.28, sill - 0.1], 0.24);
    }

    /// The front on either side of the tower: a stepped plinth, a blind niche, and corbels up the rake.
    fn fpc_sanctuary_front(&mut self) {
        let face = Face::North(NORTH);
        for (a, b) in [(WEST, tower::X0), (tower::X1, EAST)] {
            self.fpc_slab(STUCCO, face, [a, b], [0.0, 1.7], 0.3);
            self.fpc_slab(TRIM, face, [a, b], [1.7, 1.9], 0.36);
            self.fpc_slab(STUCCO, face, [a, b], [1.9, 2.4], 0.16);
            self.fpc_slab(TRIM, face, [a, b], [2.4, 2.56], 0.22);
            let (near, far) = if a < MIDDLE {
                (a + 0.9, b - 0.05)
            } else {
                (b - 0.9, a + 0.05)
            };
            self.fpc_corbels(SHADE, face, [near, roof_at(near) - 0.75], [far, roof_at(far) - 0.75]);
        }
        for x in [-122.6, -109.4] {
            let spring = 10.5 - 0.95;
            self.fpc_arch(SHADE, face, x, 1.9, [4.2, 10.5], 0.01);
            for aside in [-0.95, 0.95] {
                self.fpc_slab(TRIM, face, [x + aside - 0.07, x + aside + 0.07], [4.2, spring], 0.09);
            }
            self.fpc_ring(TRIM, face, [x, spring], [0.9, 0.14], [0.0, PI], 0.09);
            self.fpc_ring(TRIM, face, [x, spring - 0.15], [1.2, 0.15], [0.03, PI - 0.03], 0.16);
            self.fpc_slab(TRIM, face, [x - 1.1, x + 1.1], [4.04, 4.2], 0.14);
        }
    }
}
