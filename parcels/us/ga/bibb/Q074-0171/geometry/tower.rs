//! The tower and spire: square stages to 24 m, an eight-sided belfry, and a copper spire with its finial.

use super::{draw::*, sanctuary::*, *};

/// The middle of the tower, and its lowest stage.
pub const CENTRE: [f32; 2] = [-115.8, 3.5];
pub const X0: f32 = -119.6;
pub const X1: f32 = -112.0;
pub const Z0: f32 = -0.3;
pub const Z1: f32 = 7.3;
/// The top of the finial.
pub const TOP: f32 = 55.8;

/// The four faces of a square stage `half` wide, with the middle of each along it.
fn sides(half: f32) -> [(Face, f32); 4] {
    let [x, z] = CENTRE;
    [
        (Face::North(z - half), x),
        (Face::South(z + half), x),
        (Face::West(x - half), z),
        (Face::East(x + half), z),
    ]
}

/// The corners of the belfry's plan, a square with its corners cut: `half` across, `wide` half a main face.
fn belfry(half: f32, wide: f32) -> [[f32; 2]; 8] {
    let [x, z] = CENTRE;
    [
        [-wide, -half],
        [wide, -half],
        [half, -wide],
        [half, wide],
        [wide, half],
        [-wide, half],
        [-half, wide],
        [-half, -wide],
    ]
    .map(|[a, b]| [x + a, z + b])
}

impl Scene {
    /// Upright faces round an outline between two heights, with a level top.
    fn fpc_belfry_stage(&mut self, rgb: crate::city::world::art::Rgb, half: f32, wide: f32, [y0, y1]: [f32; 2]) {
        let outline = belfry(half, wide);
        let datum = datum();
        self.tinted(rgb, |b| {
            b.walls(&outline, datum + y0, datum + y1);
            b.sheet(&outline, datum + y1, true);
            b.sheet(&outline, datum + y0, false);
        });
    }

    /// The walls of the two square stages that start below the roof, without the door and windows.
    pub(super) fn fpc_tower_shell(&mut self) {
        let [cx, _] = CENTRE;
        // The lowest stage, in front of the gable and over the roof. Its own front has the door: see `entrance`.
        for face in [Face::West(X0), Face::East(X1)] {
            self.fpc_slab(STUCCO, face, [Z0, NORTH], [-3.0, 12.5], 0.0);
        }
        // Above 12.5 m, the second stage.
        let (x0, x1, z0, z1) = (cx - 3.6, cx + 3.6, CENTRE[1] - 3.6, CENTRE[1] + 3.6);
        self.fpc_slab(STUCCO, Face::North(z0), [x0, x1], [12.5, 22.5], 0.0);
        for (face, x) in [(Face::West(x0), x0), (Face::East(x1), x1)] {
            self.fpc_slab(STUCCO, face, [z0, NORTH], [12.5, 22.5], 0.0);
            self.fpc_slab(STUCCO, face, [NORTH, z1], [roof_at(x), 22.5], 0.0);
        }
        self.fpc_poly(
            STUCCO,
            Face::South(z1),
            &[
                [x0, roof_at(x0)],
                [MIDDLE, RIDGE],
                [x1, roof_at(x1)],
                [x1, 22.5],
                [x0, 22.5],
            ],
            0.0,
        );
        // Where the lowest stage stands above the roof behind the gable.
        for (face, x) in [(Face::West(X0), X0), (Face::East(X1), X1)] {
            let low = roof_at(x);
            if low < 16.9 {
                self.fpc_slab(STUCCO, face, [NORTH, Z1], [low.min(12.5), 12.5], 0.0);
            }
        }
        // The square cornice, the plinth, the belfry, its cornice and the spire.
        let [cx, cz] = CENTRE;
        self.fpc_box(STUCCO, [cx - 4.0, cx + 4.0], [22.5, 23.55], [cz - 4.0, cz + 4.0]);
        self.fpc_box(TRIM, [cx - 4.15, cx + 4.15], [23.55, 23.8], [cz - 4.15, cz + 4.15]);
        self.fpc_box(TRIM, [cx - 4.3, cx + 4.3], [23.8, 24.1], [cz - 4.3, cz + 4.3]);
        self.fpc_belfry_stage(TRIM, 3.3, 1.85, [24.1, 24.55]);
        self.fpc_belfry_stage(STUCCO, 3.08, 1.7, [24.55, 25.85]);
        self.fpc_belfry_stage(TRIM, 3.2, 1.78, [25.85, 26.2]);
        self.fpc_belfry_stage(STUCCO, 2.9, 1.6, [26.2, 34.5]);
        self.fpc_belfry_stage(STUCCO, 3.1, 1.72, [34.5, 35.2]);
        self.fpc_belfry_stage(SHADE, 3.0, 1.66, [35.2, 36.0]);
        self.fpc_belfry_stage(TRIM, 3.3, 1.83, [36.0, 36.42]);
        self.fpc_belfry_stage(DARK, 3.45, 1.9, [36.42, 36.7]);
        self.fpc_taper(SPIRE, CENTRE, 8, [36.7, 2.85], [37.6, 2.45]);
        self.fpc_taper(SPIRE, CENTRE, 8, [37.6, 2.45], [51.5, 0.09]);
        self.fpc_taper(0x50685c, CENTRE, 6, [51.3, 0.1], [55.8, 0.05]);
        for (y, r) in [(51.7, 0.3), (52.6, 0.42), (53.55, 0.22), (55.6, 0.12)] {
            self.tinted(0x50685c, |b| b.tuft(at(cx, y, cz), Vec3::new(r, r * 0.8, r)));
        }
    }

    pub(super) fn fpc_tower_details(&mut self) {
        let [cx, cz] = CENTRE;
        // The string course over the lowest stage.
        for (face, s) in sides(3.8) {
            self.fpc_slab(TRIM, face, [s - 3.95, s + 3.95], [12.3, 12.62], 0.18);
        }
        // The wheel window on the north face.
        let north = Face::North(cz - 3.6);
        self.fpc_ring(TRIM, north, [cx, 17.3], [1.1, 0.24], [0.0, 2.0 * PI], 0.12);
        self.fpc_ring(GLASS, north, [cx, 17.3], [0.0, 1.1], [0.0, 2.0 * PI], 0.03);
        for i in 0..8 {
            let angle = i as f32 * PI / 4.0;
            let tip = north.p(cx + 1.08 * angle.cos(), 17.3 + 1.08 * angle.sin(), 0.07);
            self.fpc_beam(TRIM, north.p(cx, 17.3, 0.07), tip, 0.08);
            let between = angle + PI / 8.0;
            self.fpc_ring(
                TRIM,
                north,
                [cx + 0.82 * between.cos(), 17.3 + 0.82 * between.sin()],
                [0.2, 0.07],
                [0.0, 2.0 * PI],
                0.06,
            );
        }
        self.fpc_ring(TRIM, north, [cx, 17.3], [0.0, 0.24], [0.0, 2.0 * PI], 0.11);
        // Corbelled bands round the second stage, and the lattice round the square cornice.
        for (face, s) in sides(3.6) {
            self.fpc_corbels(SHADE, face, [s - 2.6, 20.9], [s + 2.6, 20.9]);
            self.fpc_corbels(SHADE, face, [s - 2.6, 20.2], [s + 2.6, 20.2]);
            for aside in [-3.25, 3.25] {
                self.fpc_slab(STUCCO, face, [s + aside - 0.35, s + aside + 0.35], [12.6, 22.5], 0.1);
            }
        }
        for (face, s) in sides(4.0) {
            self.fpc_slab(SHADE, face, [s - 3.6, s + 3.6], [22.75, 23.35], 0.02);
            for i in 0..16 {
                let x = s - 3.4 + i as f32 * 0.453;
                for lean in [-1.0, 1.0] {
                    self.fpc_beam(
                        TRIM,
                        face.p(x - 0.22 * lean, 22.75, 0.05),
                        face.p(x + 0.22 * lean, 23.35, 0.05),
                        0.07,
                    );
                }
            }
        }
        // The belfry's four main faces: a louvred opening and a ring over it.
        for (face, s) in sides(2.9) {
            self.fpc_arch(TRIM, face, s, 2.3, [26.45, 31.25], 0.12);
            self.fpc_arch(0x4a463e, face, s, 1.9, [26.55, 31.0], 0.13);
            let mut y = 26.7_f32;
            while y < 30.7 {
                let half = if y > 30.05 {
                    (0.95f32.powi(2) - (y - 30.05).powi(2)).max(0.05).sqrt()
                } else {
                    0.95
                };
                self.fpc_slab(SHADE, face, [s - half, s + half], [y, y + 0.09], 0.17);
                y += 0.23;
            }
            self.fpc_slab(TRIM, face, [s - 0.05, s + 0.05], [26.55, 30.9], 0.19);
            self.fpc_slab(TRIM, face, [s - 1.35, s + 1.35], [26.25, 26.5], 0.2);
            self.fpc_ring(TRIM, face, [s, 33.0], [0.82, 0.24], [0.0, 2.0 * PI], 0.14);
            self.fpc_ring(SHADE, face, [s, 33.0], [0.0, 0.82], [0.0, 2.0 * PI], 0.03);
            self.fpc_slab(TRIM, face, [s - 0.8, s + 0.8], [32.96, 33.04], 0.06);
            self.fpc_slab(TRIM, face, [s - 0.04, s + 0.04], [32.2, 33.8], 0.06);
            self.fpc_slab(TRIM, face, [s - 0.55, s + 0.55], [32.62, 32.68], 0.06);
            self.fpc_slab(TRIM, face, [s - 0.55, s + 0.55], [33.32, 33.38], 0.06);
            self.fpc_corbels(SHADE, face, [s - 1.55, 35.9], [s + 1.55, 35.9]);
        }
        // The narrow faces: a blind arch and a small cross near its top.
        let corners = belfry(2.9, 1.6);
        for i in [1, 3, 5, 7] {
            let (a, b) = (corners[i], corners[(i + 1) % 8]);
            let middle = at((a[0] + b[0]) / 2.0, 0.0, (a[1] + b[1]) / 2.0);
            let out = Vec3::new(middle.x - cx, 0.0, middle.z - cz).normalize();
            let along = Vec3::Y.cross(out);
            let p = |s: f32, y: f32| middle + along * s + Vec3::Y * y + out * 0.05;
            for s in [-0.55, 0.55] {
                self.fpc_beam(TRIM, p(s, 26.6), p(s, 30.5), 0.12);
            }
            for k in 0..8 {
                let angle = |k: usize| k as f32 * PI / 8.0;
                let q = |k: usize| p(0.55 * angle(k).cos(), 30.5 + 0.55 * angle(k).sin());
                self.fpc_beam(TRIM, q(k), q(k + 1), 0.12);
            }
            self.fpc_beam(SHADE, p(0.0, 32.6), p(0.0, 33.7), 0.16);
            self.fpc_beam(SHADE, p(-0.38, 33.3), p(0.38, 33.3), 0.16);
        }
    }
}
