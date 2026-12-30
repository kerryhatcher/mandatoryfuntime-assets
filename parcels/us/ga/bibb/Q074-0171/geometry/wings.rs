//! The wings behind and beside the sanctuary: the addition of 1963, the Sunday School wing of 1926 with its
//! porch, and the awning over the way in from 1st Street.

use super::{draw::*, *};

/// The addition of 1963.
pub const REAR: [f32; 4] = [-125.3, -106.3, 31.0, 61.3];
/// The Sunday School wing, its flat south part and its porch.
pub const SCHOOL: [f32; 4] = [-137.0, -127.5, 37.5, 57.5];
pub const SCHOOL_SOUTH: [f32; 4] = [-136.8, -125.3, 57.5, 61.3];
pub const PORCH: [f32; 4] = [-136.5, -127.5, 35.7, 37.5];
/// The posts of the awning.
pub const AWNING_POSTS: [[f32; 2]; 6] = [
    [-135.7, 27.4],
    [-135.7, 30.9],
    [-135.7, 34.4],
    [-128.8, 27.4],
    [-128.8, 30.9],
    [-128.8, 34.4],
];

impl Scene {
    pub(super) fn fpc_wings_shell(&mut self) {
        let [x0, x1, z0, z1] = REAR;
        let (ridge_x, ridge) = (-116.0, 12.5);
        let (west, east) = (7.5, 8.0);
        self.fpc_slab(STUCCO, Face::West(x0), [z0, z1], [-3.0, west], 0.0);
        self.fpc_slab(STUCCO, Face::East(x1), [z0, z1], [-3.0, east], 0.0);
        self.fpc_poly(
            STUCCO,
            Face::South(z1),
            &[[x0, -3.0], [x1, -3.0], [x1, east], [ridge_x, ridge], [x0, west]],
            0.0,
        );
        self.fpc_slope(
            METAL,
            SEAM,
            [x0 - 0.25, west - 0.1],
            [ridge_x, ridge + 0.05],
            [z0, z1 + 0.25],
        );
        self.fpc_slope(
            METAL,
            SEAM,
            [x1 + 0.25, east - 0.1],
            [ridge_x, ridge + 0.05],
            [z0, z1 + 0.25],
        );
        self.fpc_box(SEAM, [ridge_x - 0.1, ridge_x + 0.1], [ridge, ridge + 0.15], [z0, z1]);
        for (a, b) in [([x0, west], [ridge_x, ridge]), ([ridge_x, ridge], [x1, east])] {
            self.fpc_beam(DARK, at(a[0], a[1] + 0.08, z1), at(b[0], b[1] + 0.08, z1), 0.22);
        }

        // The Sunday School wing.
        let [x0, x1, z0, z1] = SCHOOL;
        let (middle, eave, ridge) = (-132.3, 6.4, 8.6);
        self.fpc_slab(STUCCO, Face::West(x0), [z0, z1], [-3.0, eave], 0.0);
        self.fpc_slab(STUCCO, Face::East(x1), [z0, z1], [-3.0, eave], 0.0);
        for face in [Face::North(z0), Face::South(z1)] {
            self.fpc_poly(
                STUCCO,
                face,
                &[[x0, -3.0], [x1, -3.0], [x1, eave], [middle, ridge], [x0, eave]],
                0.0,
            );
        }
        self.fpc_slope(METAL, SEAM, [x0 - 0.2, eave - 0.05], [middle, ridge + 0.05], [z0, z1]);
        self.fpc_slope(METAL, SEAM, [x1 + 0.2, eave - 0.05], [middle, ridge + 0.05], [z0, z1]);
        for (a, b) in [([x0, eave], [middle, ridge]), ([middle, ridge], [x1, eave])] {
            self.fpc_beam(DARK, at(a[0], a[1] + 0.1, z0), at(b[0], b[1] + 0.1, z0), 0.24);
        }
        // The square pilasters at its corners rise above the eaves.
        for x in [x0 + 0.5, x1 - 0.5] {
            self.fpc_box(STUCCO, [x - 0.6, x + 0.6], [-3.0, eave + 0.9], [z0 - 0.12, z0 + 0.8]);
            self.fpc_box(
                DARK,
                [x - 0.66, x + 0.66],
                [eave + 0.9, eave + 1.02],
                [z0 - 0.18, z0 + 0.86],
            );
        }
        // The flat parts: to the south, and the porch.
        for (rect, top) in [(SCHOOL_SOUTH, 4.5), (PORCH, 4.7)] {
            self.fpc_shell_box(STUCCO, &plan(rect), top);
            self.fpc_box(
                DARK,
                [rect[0] - 0.12, rect[1] + 0.12],
                [top - 0.1, top + 0.12],
                [rect[2] - 0.12, rect[3] + 0.12],
            );
        }
        // The dark awning, higher at its south end.
        let [a, b, c, d] = [
            at(-136.0, 3.5, 27.0),
            at(-128.5, 3.5, 27.0),
            at(-128.5, 4.7, 35.7),
            at(-136.0, 4.7, 35.7),
        ];
        let up = Vec3::new(0.0, 8.7, -1.2).normalize();
        self.fpc_quad(AWNING, [a, b, c, d], up);
        self.fpc_quad(AWNING, [a, b, c, d].map(|p| p - Vec3::Y * 0.05), -up);
        for (from, to) in [(a, b), (b, c), (d, a)] {
            self.fpc_beam(AWNING, from - Vec3::Y * 0.14, to - Vec3::Y * 0.14, 0.28);
        }
    }

    pub(super) fn fpc_wings_details(&mut self) {
        for [x, z] in AWNING_POSTS {
            let top = 3.5 + (z - 27.0) / 8.7 * 1.2;
            self.fpc_box(
                IRON,
                [x - 0.05, x + 0.05],
                [ground_at(x, z) - 0.2, top],
                [z - 0.05, z + 0.05],
            );
        }

        // The addition's west side: a tall round-headed window by the turret, then small ones of six panes.
        let west = Face::West(REAR[0]);
        self.fpc_round_window(west, 33.5, [3.2, 7.0], 1.6);
        for z in [36.6, 39.2, 41.8, 44.4, 47.0, 49.6, 52.2, 54.8] {
            self.fpc_sash(west, z, [4.8, 6.2], 1.0, [3, 2]);
        }
        for face in [west, Face::East(REAR[1])] {
            self.fpc_slab(TRIM, face, [REAR[2], REAR[3]], [3.3, 3.5], 0.12);
        }
        for x in [-121.0, -116.0, -111.0] {
            self.fpc_sash(Face::South(REAR[3]), x, [4.8, 6.2], 1.0, [3, 2]);
        }
        // Vents on both slopes, a flue, and a brown patch of membrane at the south-east.
        for z in [39.0, 48.0, 56.0] {
            for x in [-120.5, -111.5] {
                let y = if x < -116.0 {
                    7.5 + (x + 125.3) * 5.0 / 9.3
                } else {
                    12.5 - (x + 116.0) * 4.5 / 9.7
                };
                self.fpc_box(DARK, [x - 0.45, x + 0.45], [y - 0.1, y + 0.45], [z - 0.5, z + 0.5]);
            }
        }
        self.fpc_taper(DARK, [-111.5, 43.0], 8, [10.0, 0.18], [11.2, 0.18]);
        let (a, b) = (12.5 - 2.0 * 4.5 / 9.7 + 0.1, 12.5 - 9.0 * 4.5 / 9.7 + 0.1);
        self.fpc_quad(
            0x4a3a30,
            [
                at(-114.0, a, 55.0),
                at(-107.0, b, 55.0),
                at(-107.0, b, 60.0),
                at(-114.0, a, 60.0),
            ],
            Vec3::Y,
        );

        // The carved rosette of eight petals on the school's gable, and a raised cross on each pilaster.
        let north = Face::North(SCHOOL[2]);
        let (x, y) = (-132.3, 6.7);
        self.fpc_ring(TRIM, north, [x, y], [0.62, 0.14], [0.0, 2.0 * PI], 0.1);
        self.fpc_ring(SHADE, north, [x, y], [0.0, 0.62], [0.0, 2.0 * PI], 0.02);
        for i in 0..8 {
            let angle = i as f32 * PI / 4.0;
            self.fpc_ring(
                TRIM,
                north,
                [x + 0.34 * angle.cos(), y + 0.34 * angle.sin()],
                [0.0, 0.17],
                [0.0, 2.0 * PI],
                0.07,
            );
        }
        self.fpc_ring(SHADE, north, [x, y], [0.0, 0.14], [0.0, 2.0 * PI], 0.09);
        for x in [SCHOOL[0] + 0.5, SCHOOL[1] - 0.5] {
            let face = Face::North(SCHOOL[2] - 0.12);
            self.fpc_slab(TRIM, face, [x - 0.07, x + 0.07], [5.7, 6.5], 0.07);
            self.fpc_slab(TRIM, face, [x - 0.27, x + 0.27], [6.1, 6.24], 0.07);
        }
        // Tall shallow arches down its 1st Street side, between strips, with a plaque near the north end.
        let face = Face::West(SCHOOL[0]);
        for i in 0..5 {
            let z = 40.3 + i as f32 * 3.7;
            self.fpc_arch(TRIM, face, z, 1.34, [1.28, 5.12], 0.04);
            self.fpc_arch(SHADE, face, z, 1.1, [1.4, 5.0], 0.05);
            self.fpc_arch(GLASS, face, z, 0.7, [1.7, 4.6], 0.06);
        }
        for i in 0..6 {
            let z = 38.45 + i as f32 * 3.7;
            self.fpc_slab(STUCCO, face, [z - 0.25, z + 0.25], [-1.0, 6.2], 0.12);
        }
        self.fpc_slab(DARK, face, [51.4, 51.55], [0.0, 6.3], 0.22);
        self.fpc_slab(0x34302c, face, [38.3, 38.9], [1.6, 2.4], 0.18);
        // The porch's arches, open into the dark.
        let north = Face::North(PORCH[2]);
        for x in [-134.4, -132.0, -129.6] {
            self.fpc_arch(TRIM, north, x, 1.86, [0.0, 3.75], 0.04);
            self.fpc_arch(0x2a2622, north, x, 1.6, [0.0, 3.6], 0.05);
        }
        let west = Face::West(PORCH[0]);
        self.fpc_arch(TRIM, west, 36.6, 1.5, [0.0, 3.7], 0.04);
        self.fpc_arch(0x2a2622, west, 36.6, 1.3, [0.0, 3.6], 0.05);
        // A few windows in the flat south part.
        for z in [58.6, 60.2] {
            self.fpc_sash(Face::West(SCHOOL_SOUTH[0]), z, [1.2, 2.8], 0.9, [2, 3]);
        }
        for x in [-134.0, -131.0, -128.0] {
            self.fpc_sash(Face::South(SCHOOL_SOUTH[3]), x, [1.2, 2.8], 1.0, [3, 3]);
        }
    }
}
