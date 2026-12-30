//! All round the buildings: the courtyard and its colonnade, the walls and gates on both streets, lamps,
//! planting, benches, the historic marker and the paths.

use super::{draw::*, entrance, *};
use crate::city::world::art::Shape;

/// The front wall on Mulberry Street, along this z, and the wall on 1st Street, along this x.
pub const FENCE_Z: f32 = 2.6;
pub const FENCE_X: f32 = -144.5;
/// The wall on each street, in stretches that leave the gates open: from and to along its line.
pub const MULBERRY: [[f32; 2]; 3] = [[-106.0, -105.7], [-104.3, -95.5], [-92.5, -80.6]];
pub const FIRST: [[f32; 2]; 2] = [[-8.5, 36.2], [38.6, 59.5]];
/// The low brick wall of the areaway on the sanctuary's west side.
pub const AREAWAY: f32 = -128.6;
/// The colonnade on the courtyard's east side: its face, and the wall that it leans on.
pub const COLONNADE: f32 = -87.0;
pub const LIBRARY: f32 = -84.6;
/// The arches of the colonnade: the middle and width of each, along z.
pub const ARCHES: [[f32; 2]; 5] = [[7.6, 3.5], [11.5, 1.8], [15.3, 1.8], [19.1, 1.8], [23.0, 3.5]];
/// Where the lamps stand.
pub const LAMPS: [[f32; 2]; 8] = [
    [-104.3, 6.0],
    [-104.3, 14.0],
    [-104.3, 22.0],
    [-104.3, 27.0],
    [-101.0, 3.7],
    [-82.3, 3.7],
    [-88.2, 9.6],
    [-88.2, 21.0],
];
/// The one great tree that the map's survey of trees lacks: where, how tall, how wide, and how thick the trunk. The
/// map has the others: the willow oak by the marker, the evergreen on the west lawn and the other street tree.
pub const TREES: [([f32; 2], f32, f32, f32); 1] = [([-88.0, -5.0], 9.0, 7.0, 0.4)];
/// The historic marker's post.
pub const MARKER: [f32; 2] = [-127.6, -7.0];

/// The pieces of walk: outlines on the ground.
fn walks() -> Vec<Vec<[f32; 2]>> {
    let mut walks = vec![
        // Round the courtyard's turf, and in from the gates.
        plan([-106.3, -103.6, FENCE_Z, 33.0]),
        plan([-103.6, COLONNADE, FENCE_Z, 6.0]),
        plan([-103.6, -99.6, 6.0, 7.6]),
        plan([-103.6, -100.0, 18.8, 27.6]),
        plan([-100.0, COLONNADE, 23.2, 27.6]),
        // From the porch on 1st Street to its gate.
        plan([FENCE_X, -136.5, 36.2, 38.6]),
        plan([-136.5, -135.0, 36.2, 36.8]),
    ];
    // Curving in from the sidewalk to the foot of each flight of steps.
    for (foot, side) in [(entrance::WEST_FOOT, -1.0), (entrance::EAST_FOOT, 1.0)] {
        walks.push(vec![
            [foot - 1.0, -1.5],
            [foot - 1.0, -4.0],
            [foot + side * 0.4 - 1.0, -8.6],
            [foot + side * 0.4 + 1.0, -8.6],
            [foot + 1.0, -4.0],
            [foot + 1.0, -1.5],
        ]);
    }
    walks
}

impl Scene {
    pub(in crate::city) fn fpc_paving(&mut self, tile: IVec2) {
        let area = [-148.5, -11.0, -80.0, 62.0];
        let (low, high) = (tile.as_vec2() * map::TILE, (tile + 1).as_vec2() * map::TILE);
        if area[0] > high.x || area[2] < low.x || area[1] > high.y || area[3] < low.y {
            return;
        }
        let lay = |scene: &mut Scene, rgb, outline: &[[f32; 2]], layer| {
            scene.paint_in(tile, Mat::Paint, outline, layer);
            scene.tinted(rgb, |_| {});
        };
        self.chunk = tile;
        lay(self, GRASS, &plan([FENCE_X, -106.3, -8.6, 59.5]), 1);
        lay(self, WALK, &plan([-106.3, -80.6, -8.6, FENCE_Z]), 1);
        lay(self, BRICK, &plan([-147.6, FENCE_X, -8.6, 61.0]), 5);
        lay(self, GRASS, &plan([-103.0, -96.5, -7.8, 0.6]), 2);
        lay(self, GRASS, &plan([-91.5, -82.0, -7.8, 0.6]), 2);
        lay(self, BRICK, &plan([-95.5, -92.5, 1.2, 3.8]), 3);
        lay(
            self,
            MULCH,
            &[
                [-126.3, 2.0],
                [-126.3, -1.0],
                [-124.0, -3.6],
                [-120.8, -4.6],
                [-119.6, -1.0],
                [-119.6, 2.0],
            ],
            2,
        );
        lay(
            self,
            MULCH,
            &[
                [-112.0, 2.0],
                [-112.0, -1.0],
                [-110.8, -4.6],
                [-108.0, -3.6],
                [-106.3, -1.0],
                [-106.3, 2.0],
            ],
            2,
        );
        lay(self, MULCH, &plan([-120.0, -111.6, -5.0, -3.8]), 2);
        for walk in walks() {
            lay(self, WALK, &walk, 3);
        }
        // The courtyard's turf, pulled back from the colonnade.
        let turf = [
            [-87.4, 23.0],
            [-87.4, 5.7],
            [-98.1, 5.8],
            [-99.7, 7.1],
            [-103.6, 7.4],
            [-103.6, 19.0],
            [-99.9, 19.2],
            [-97.8, 20.3],
            [-95.4, 23.5],
        ];
        lay(self, TURF, &turf, 4);
        // Blue-grey paving under the awning and in the western areaway.
        lay(self, 0x6c7478, &plan([-136.0, -128.5, 27.0, 35.7]), 3);
        lay(self, 0x6c7478, &plan([AREAWAY, -126.3, 3.5, 30.0]), 3);
    }

    pub(super) fn fpc_grounds(&mut self) {
        // The streets' walls.
        for [a, b] in MULBERRY {
            self.fpc_iron_wall([a, FENCE_Z], [b, FENCE_Z]);
        }
        for [a, b] in FIRST {
            self.fpc_iron_wall([FENCE_X, a], [FENCE_X, b]);
        }
        for z in [-8.0, 12.0, 20.5, 23.0, 35.8, 38.8, 57.5] {
            self.fpc_pier([FENCE_X, z]);
        }
        for x in [-105.9, -104.1, -101.0, -97.8, -95.8, -92.2, -88.8, -85.3, -81.0] {
            self.fpc_pier([x, FENCE_Z]);
        }
        self.fpc_gates();
        // The brick wall of the areaway, with a bench and shrubs.
        let low = ground_at(AREAWAY, 16.0);
        self.fpc_box(
            BRICK,
            [AREAWAY - 0.15, AREAWAY + 0.15],
            [low - 0.6, low + 0.6],
            [3.5, 26.5],
        );
        self.fpc_box(
            TRIM,
            [AREAWAY - 0.2, AREAWAY + 0.2],
            [low + 0.6, low + 0.68],
            [3.5, 26.5],
        );
        for i in 0..11 {
            self.fpc_shrub([AREAWAY - 0.8, 4.5 + i as f32 * 2.1], 1.2, 0.8, Mat::DarkLeaf);
        }
        self.fpc_bench([-127.3, 14.0], Vec3::Z, 0xa8a49c);
        self.fpc_colonnade();
        for place in LAMPS {
            self.fpc_lamp_post(place);
        }
        // The speaker box on two posts.
        for z in [17.0, 17.5] {
            self.fpc_box(
                IRON,
                [-104.5, -104.44],
                [ground_at(-104.5, z), 2.6],
                [z - 0.03, z + 0.03],
            );
        }
        self.fpc_box(IRON, [-104.65, -104.3], [2.6, 3.05], [16.9, 17.6]);
        self.fpc_planting();
        self.fpc_marker();
    }

    /// A stucco base wall with a cap, and iron pickets above it.
    fn fpc_iron_wall(&mut self, a: [f32; 2], b: [f32; 2]) {
        let (from, to) = (Vec2::from(a), Vec2::from(b));
        let length = from.distance(to);
        let pieces = (length / 3.0).ceil() as usize;
        let way = (to - from) / length;
        let along = Vec3::new(way.x, 0.0, way.y);
        for i in 0..pieces {
            let p = from.lerp(to, i as f32 / pieces as f32);
            let q = from.lerp(to, (i + 1) as f32 / pieces as f32);
            let middle = (p + q) / 2.0;
            let base = ground_at(middle.x, middle.y);
            let long = p.distance(q);
            self.fpc_block(
                STUCCO,
                at(middle.x, base + 0.15, middle.y),
                along,
                Vec3::new(long, 0.9, 0.34),
            );
            self.fpc_block(
                TRIM,
                at(middle.x, base + 0.64, middle.y),
                along,
                Vec3::new(long, 0.08, 0.44),
            );
            for y in [0.82, 1.72] {
                self.fpc_block(
                    IRON,
                    at(middle.x, base + y, middle.y),
                    along,
                    Vec3::new(long, 0.05, 0.05),
                );
            }
            let pickets = (long / 0.13).floor() as usize;
            for k in 0..pickets {
                let s = p.lerp(q, (k as f32 + 0.5) / pickets as f32);
                self.fpc_block(IRON, at(s.x, base + 1.29, s.y), along, Vec3::new(0.025, 1.22, 0.025));
            }
            // A low buttress on the inner side.
            let inward = if a[0] == b[0] {
                Vec2::new(0.3, 0.0)
            } else {
                Vec2::new(0.0, 0.3)
            };
            let s = p + inward;
            self.fpc_block(STUCCO, at(s.x, base + 0.1, s.y), along, Vec3::new(0.4, 0.8, 0.3));
        }
    }

    fn fpc_pier(&mut self, [x, z]: [f32; 2]) {
        let base = ground_at(x, z);
        self.fpc_box(STUCCO, [x - 0.3, x + 0.3], [base - 0.5, base + 2.2], [z - 0.3, z + 0.3]);
        self.fpc_box(
            TRIM,
            [x - 0.38, x + 0.38],
            [base + 2.2, base + 2.32],
            [z - 0.38, z + 0.38],
        );
        self.fpc_box(
            TRIM,
            [x - 0.28, x + 0.28],
            [base + 2.32, base + 2.4],
            [z - 0.28, z + 0.28],
        );
    }

    /// An iron gate leaf, `wide` from its hinge along `way`.
    fn fpc_leaf(&mut self, hinge: [f32; 2], way: Vec2, wide: f32) {
        let base = ground_at(hinge[0], hinge[1]);
        let p = |s: f32, y: f32| at(hinge[0] + way.x * s, base + y, hinge[1] + way.y * s);
        for y in [0.15, 1.1, 2.0] {
            self.fpc_beam(IRON, p(0.0, y), p(wide, y), 0.05);
        }
        let count = (wide / 0.14) as usize;
        for i in 0..=count {
            let s = wide * i as f32 / count as f32;
            self.fpc_beam(IRON, p(s, 0.1), p(s, 2.15), 0.028);
        }
    }

    /// An arch of iron over a gate.
    fn fpc_overthrow(&mut self, x: f32, z: f32, half: f32, spring: f32, crown: f32) {
        let base = ground_at(x, z);
        for i in 0..16 {
            let p = |i: usize| {
                let (sin, cos) = (PI * i as f32 / 16.0).sin_cos();
                at(x + half * cos, base + spring + (crown - spring) * sin, z)
            };
            self.fpc_beam(IRON, p(i), p(i + 1), 0.07);
            self.fpc_beam(IRON, p(i) - Vec3::Y * 0.25, p(i + 1) - Vec3::Y * 0.25, 0.04);
        }
        for side in [-1.0, 1.0] {
            self.fpc_beam(
                IRON,
                at(x + side * half, base, z),
                at(x + side * half, base + spring, z),
                0.09,
            );
        }
    }

    fn fpc_gates(&mut self) {
        // The main gate, both leaves swung in, under its arch and lantern.
        self.fpc_leaf([-95.45, FENCE_Z], Vec2::new(0.0, 1.0), 1.45);
        self.fpc_leaf([-92.55, FENCE_Z], Vec2::new(0.0, 1.0), 1.45);
        self.fpc_overthrow(-94.0, FENCE_Z, 1.5, 2.5, 3.8);
        let lantern = at(-94.0, ground_at(-94.0, FENCE_Z) + 3.0, FENCE_Z);
        self.fpc_beam(IRON, lantern, lantern + Vec3::Y * 0.75, 0.025);
        self.fpc_lantern(lantern, 0.6);
        // The small gate by the sanctuary's turret.
        self.fpc_leaf([-105.7, FENCE_Z], Vec2::new(0.0, 1.0), 1.35);
        self.fpc_overthrow(-105.0, FENCE_Z, 0.7, 2.1, 2.9);
        // The gate to the porch on 1st Street, open, and a second leaf that stays shut.
        self.fpc_leaf([FENCE_X, 36.2], Vec2::new(1.0, 0.0), 1.15);
        self.fpc_leaf([FENCE_X, 38.6], Vec2::new(1.0, 0.0), 1.15);
        self.fpc_leaf([FENCE_X + 0.08, 21.2], Vec2::new(0.0, 1.0), 1.6);
    }

    /// The arcade of five arches leaning on the Library's wall, and the little gabled portal at its street end.
    fn fpc_colonnade(&mut self) {
        let (x0, x1) = (COLONNADE, LIBRARY);
        let (z0, z1) = (5.6, 27.6);
        let base = ground_at(x0, 15.0);
        let top = base + 3.8;
        let face = Face::West(x0);
        // Piers between the arches, and the wall over each.
        let mut from = z0;
        for [z, wide] in ARCHES {
            let (a, b) = (z - wide / 2.0, z + wide / 2.0);
            self.fpc_box(STUCCO, [x0, x0 + 0.35], [base - 0.3, top], [from, a]);
            self.fpc_slab(TRIM, face, [from - 0.05, a + 0.05], [base + 2.0, base + 2.14], 0.06);
            let radius = wide / 2.0;
            let crown = 3.0;
            let rise = radius.min(1.0);
            for i in 0..16 {
                let p = |i: usize| {
                    let (sin, cos) = (PI * i as f32 / 16.0).sin_cos();
                    [z - radius * cos, base + crown - rise + rise * sin]
                };
                let (l, r) = (p(i), p(i + 1));
                self.fpc_poly(STUCCO, face, &[l, r, [r[0], top], [l[0], top]], 0.0);
                self.fpc_beam(TRIM, face.p(l[0], l[1], 0.03), face.p(r[0], r[1], 0.03), 0.1);
            }
            from = b;
        }
        self.fpc_box(STUCCO, [x0, x0 + 0.35], [base - 0.3, top], [from, z1]);
        // A lantern on each pier between, and the door behind the middle arch.
        for z in [9.9, 13.4, 17.2, 21.0] {
            self.fpc_lantern(at(x0 - 0.18, base + 2.4, z), 0.4);
        }
        self.fpc_slab(DOOR, Face::West(x1), [14.7, 15.9], [base, base + 2.4], 0.05);
        self.fpc_slab(STUCCO, Face::West(x1), [z0, z1], [base - 0.3, base + 5.2], 0.02);
        // Its roof.
        let [a, b, c, d] = [
            at(x0 - 0.3, top + 0.05, z0),
            at(x0 - 0.3, top + 0.05, z1),
            at(x1, base + 5.2, z1),
            at(x1, base + 5.2, z0),
        ];
        let up = Vec3::new(-1.35, 2.7, 0.0).normalize();
        self.fpc_quad(0x3c4640, [a, b, c, d], up);
        self.fpc_quad(TRIM, [a, b, c, d].map(|p| p - Vec3::Y * 0.1), -up);
        self.fpc_box(DARK, [x0 - 0.36, x0 - 0.2], [top - 0.1, top + 0.1], [z0, z1]);
        for z in [z0, z1] {
            self.fpc_poly(
                STUCCO,
                if z < 10.0 { Face::North(z) } else { Face::South(z) },
                &[[x0, top], [x1, top], [x1, base + 5.2]],
                0.0,
            );
        }
        // The portal towards Mulberry Street, 3.5 m wide.
        let (left, right) = (LIBRARY - 3.5, LIBRARY);
        let middle = (left + right) / 2.0;
        for (a, b) in [(left, left + 0.5), (right - 0.5, right)] {
            self.fpc_box(STUCCO, [a, b], [base - 0.3, base + 3.2], [FENCE_Z + 0.3, z0]);
        }
        for (face, z) in [(Face::North(FENCE_Z + 0.3), FENCE_Z + 0.3), (Face::South(z0), z0)] {
            self.fpc_poly(
                STUCCO,
                face,
                &[
                    [left, base + 3.0],
                    [right, base + 3.0],
                    [right, base + 3.9],
                    [middle, base + 5.0],
                    [left, base + 3.9],
                ],
                0.0,
            );
            self.fpc_beam(DARK, at(left - 0.15, base + 3.88, z), at(middle, base + 5.08, z), 0.16);
            self.fpc_beam(DARK, at(middle, base + 5.08, z), at(right + 0.15, base + 3.88, z), 0.16);
        }
        for (a, b, way) in [(left - 0.15, middle, -1.0), (middle, right + 0.15, 1.0)] {
            let (ya, yb) = if way < 0.0 { (3.9, 5.05) } else { (5.05, 3.9) };
            let corners = [
                at(a, base + ya, FENCE_Z + 0.3),
                at(b, base + yb, FENCE_Z + 0.3),
                at(b, base + yb, z0),
                at(a, base + ya, z0),
            ];
            self.fpc_quad(0x3c4640, corners, Vec3::new(way * 1.15, 1.75, 0.0).normalize());
            self.fpc_quad(TRIM, corners, Vec3::new(-way * 1.15, -1.75, 0.0).normalize());
        }
        self.fpc_beam(IRON, at(middle, base + 2.95, 4.2), at(middle, base + 2.5, 4.2), 0.025);
        self.fpc_lantern(at(middle, base + 2.3, 4.2), 0.45);
    }

    /// A black post with a tapered glazed lantern and a finial.
    fn fpc_lamp_post(&mut self, [x, z]: [f32; 2]) {
        let base = ground_at(x, z);
        self.fpc_taper(IRON, [x, z], 8, [base - 0.1, 0.17], [base + 0.45, 0.1]);
        self.fpc_taper(IRON, [x, z], 8, [base + 0.45, 0.065], [base + 3.3, 0.045]);
        self.fpc_taper(IRON, [x, z], 4, [base + 3.3, 0.06], [base + 3.42, 0.17]);
        self.mat(Mat::LampPale)
            .block(at(x, base + 3.68, z), Vec3::X, Vec3::new(0.25, 0.45, 0.25));
        for (dx, dz) in [(-0.15, -0.15), (0.15, -0.15), (-0.15, 0.15), (0.15, 0.15)] {
            self.fpc_beam(
                IRON,
                at(x + dx * 0.85, base + 3.4, z + dz * 0.85),
                at(x + dx * 1.15, base + 3.92, z + dz * 1.15),
                0.035,
            );
        }
        self.fpc_taper(IRON, [x, z], 4, [base + 3.9, 0.24], [base + 4.12, 0.05]);
        self.fpc_taper(IRON, [x, z], 8, [base + 4.12, 0.035], [base + 4.32, 0.015]);
    }

    fn fpc_shrub(&mut self, [x, z]: [f32; 2], wide: f32, tall: f32, leaf: Mat) {
        let middle = at(x, ground_at(x, z) + tall * 0.45, z);
        self.mat(leaf)
            .tuft(middle, Vec3::new(wide / 2.0, tall * 0.55, wide / 2.0));
    }

    fn fpc_bench(&mut self, [x, z]: [f32; 2], along: Vec3, rgb: crate::city::world::art::Rgb) {
        let base = ground_at(x, z);
        self.fpc_block(rgb, at(x, base + 0.45, z), along, Vec3::new(1.6, 0.09, 0.45));
        for s in [-0.65, 0.65] {
            self.fpc_block(
                rgb,
                at(x, base + 0.21, z) + along * s,
                along,
                Vec3::new(0.16, 0.42, 0.36),
            );
        }
    }

    fn fpc_planting(&mut self) {
        for ([x, z], tall, wide, trunk) in TREES {
            let base = ground_at(x, z);
            let middle = tall * 0.62;
            self.fpc_taper(
                0x54463a,
                [x, z],
                8,
                [base - 0.2, trunk / 2.0],
                [base + middle, trunk / 4.0],
            );
            let leaf = Mat::FreshLeaf;
            self.mat(leaf).tuft(
                at(x, base + middle + tall * 0.08, z),
                Vec3::new(wide / 2.0, tall * 0.3, wide / 2.0),
            );
            for i in 0..5 {
                let angle = i as f32 * 1.257;
                let aside = Vec3::new(angle.cos(), 0.0, angle.sin()) * wide * 0.27;
                self.fpc_beam(
                    0x54463a,
                    at(x, base + middle * 0.7, z),
                    at(x, base + middle, z) + aside,
                    trunk * 0.3,
                );
                self.mat(leaf).tuft(
                    at(x, base + middle - tall * 0.04, z) + aside,
                    Vec3::new(wide * 0.26, tall * 0.18, wide * 0.26),
                );
            }
        }
        // The red maple outside the fence, and small flowering trees near the courtyard's corners.
        for ([x, z], leaf, tall) in [
            ([-83.0, -0.6], Mat::RedLeaf, 5.0),
            ([-101.8, 9.0], Mat::Rose, 3.5),
            ([-89.0, 7.5], Mat::Rose, 3.5),
            ([-100.8, 22.0], Mat::Rose, 3.5),
            ([-89.2, 22.0], Mat::Rose, 3.5),
        ] {
            let base = ground_at(x, z);
            for aside in [-0.14, 0.14] {
                self.fpc_beam(
                    0x54463a,
                    at(x, base, z),
                    at(x + aside * 3.0, base + tall * 0.65, z + aside),
                    0.09,
                );
            }
            self.mat(leaf)
                .tuft(at(x, base + tall * 0.75, z), Vec3::new(1.2, tall * 0.24, 1.2));
        }
        // A column of evergreen against the sanctuary, and low shrubs along the front.
        self.fpc_shrub([-105.6, 8.4], 0.8, 2.8, Mat::DarkLeaf);
        for (x, z, wide) in [
            (-124.8, 0.6, 1.9),
            (-123.0, 0.3, 1.5),
            (-121.3, 0.5, 1.2),
            (-110.2, 0.5, 1.2),
            (-108.6, 0.3, 1.6),
            (-107.0, 0.7, 1.4),
        ] {
            self.fpc_shrub([x, z], wide, wide * 0.7, Mat::DarkLeaf);
        }
        for x in [-118.6, -117.0, -114.6, -113.0] {
            self.fpc_shrub([x, -4.45], 0.5, 0.7, Mat::FreshLeaf);
        }
        // Three great clipped hollies against the school's west wall.
        for z in [40.0, 42.5, 45.0] {
            self.fpc_shrub([-138.2, z], 2.0, 1.8, Mat::DarkLeaf);
        }
        // The brick edging round the bed by the awning, and benches at the courtyard's south corners.
        for (rect, y) in [
            ([-128.5, -127.6, 26.6, 26.8], 0.25),
            ([-137.2, -136.0, 26.6, 26.8], 0.25),
        ] {
            let base = ground_at(rect[0], rect[2]);
            self.fpc_box(BRICK, [rect[0], rect[1]], [base - 0.2, base + y], [rect[2], rect[3]]);
        }
        self.fpc_bench([-101.8, 24.6], Vec3::X, 0x6c4830);
        self.fpc_bench([-89.0, 24.0], Vec3::X, 0x6c4830);
    }

    fn fpc_marker(&mut self) {
        let [x, z] = MARKER;
        let base = ground_at(x, z);
        self.fpc_taper(0xb0b4b0, [x, z], 8, [base - 0.1, 0.06], [base + 1.05, 0.06]);
        let (green, gold) = (0x1e2c24, 0xc8a850);
        // 1.1 by 1.15 m, with the state's seal in the round crest.
        let mut shapes = vec![
            Shape::Ellipse(green, [55.0, 24.0], [22.0, 22.0], 0.0),
            Shape::Ellipse(gold, [55.0, 24.0], [17.0, 17.0], 0.0),
            Shape::Ellipse(green, [55.0, 24.0], [13.0, 13.0], 0.0),
            Shape::Text(gold, "GA", [55.0, 24.0], 1.6),
            Shape::rect(green, [0.0, 36.0, 110.0, 115.0]),
            Shape::Text(gold, "THE FIRST", [55.0, 44.0], 1.1),
            Shape::Text(gold, "PRESBYTERIAN CHURCH", [55.0, 54.0], 0.95),
        ];
        for i in 0..11 {
            let y = 64.0 + i as f32 * 4.4;
            let inset = 7.0 + (i * 7 % 11) as f32;
            shapes.push(Shape::rect(0x8c7c48, [7.0, y, 110.0 - inset, y + 1.6]));
        }
        for face in [Face::North(z - 0.05), Face::South(z + 0.05)] {
            let s = if matches!(face, Face::North(_)) {
                x + 0.55
            } else {
                x - 0.55
            };
            self.fpc_picture(face, [s, base + 2.15], 0.0, [110.0, 115.0], 1.0, &shapes);
        }
        // The black notice board with its glass, by the walk.
        let (x, z) = (-124.2, -7.4);
        let base = ground_at(x, z);
        for dx in [-0.45, 0.45] {
            self.fpc_box(
                IRON,
                [x + dx - 0.05, x + dx + 0.05],
                [base - 0.1, base + 2.0],
                [z - 0.05, z + 0.05],
            );
        }
        self.fpc_box(
            IRON,
            [x - 0.55, x + 0.55],
            [base + 0.7, base + 2.35],
            [z - 0.07, z + 0.07],
        );
        let face = Face::North(z - 0.07);
        self.fpc_slab(0x384850, face, [x - 0.44, x + 0.44], [base + 0.82, base + 1.95], 0.01);
        self.fpc_picture(
            face,
            [x + 0.5, base + 2.3],
            0.02,
            [100.0, 24.0],
            1.0,
            &[Shape::Text(0xeeeae0, "PRESBYTERIAN", [50.0, 12.0], 1.2)],
        );
    }
}
