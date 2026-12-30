//! Adapted from mandatoryfuntime 4efa165, Kerry Hatcher (MIT).
//! Planting outlines © OpenStreetMap contributors (ODbL). Exclude the bed across the street.
use crate::city::{
    world::{parcel::Parcel, poplar_parks::column_tree},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "Cotton Avenue at Second and Mulberry Streets",
    extras: Some(Scene::plaza),
    ..Parcel::EMPTY
};

/// Flowerbeds on and around the plaza.
pub const BEDS: [Outline; 10] = [
    &[[5.5, 39.7], [7.6, 39.8], [7.6, 41.9], [5.4, 41.8]],
    &[
        [-8.3, 33.2],
        [-7.1, 33.9],
        [-8.0, 35.2],
        [-6.7, 36.0],
        [-8.3, 38.4],
        [-9.6, 37.6],
        [-10.4, 38.8],
        [-11.6, 38.0],
    ],
    &[
        [-13.5, 40.7],
        [-12.3, 41.5],
        [-13.2, 42.7],
        [-11.9, 43.6],
        [-13.5, 46.0],
        [-14.8, 45.1],
        [-15.7, 46.3],
        [-16.9, 45.6],
    ],
    &[
        [-18.8, 48.3],
        [-17.5, 49.1],
        [-18.4, 50.3],
        [-17.0, 51.2],
        [-17.3, 51.7],
        [-18.5, 51.8],
        [-19.6, 52.0],
        [-20.5, 52.4],
        [-21.3, 52.8],
        [-22.3, 53.3],
    ],
    &[
        [-11.7, 51.7],
        [-11.7, 48.8],
        [-8.0, 48.8],
        [-8.0, 50.1],
        [-3.7, 50.1],
        [-3.7, 49.0],
        [0.9, 49.0],
        [0.9, 50.0],
        [5.0, 50.0],
        [5.0, 49.0],
        [8.2, 49.0],
        [8.2, 51.8],
    ],
    &[[5.4, 30.3], [7.5, 30.4], [7.5, 32.5], [5.3, 32.4]],
    &[[-1.7, 39.4], [0.4, 39.5], [0.3, 41.5], [-1.8, 41.5]],
    &[
        [7.3, 10.7],
        [8.5, 11.5],
        [7.6, 12.7],
        [8.9, 13.6],
        [7.2, 15.9],
        [5.9, 15.1],
        [5.1, 16.2],
        [3.9, 15.5],
    ],
    &[
        [-3.2, 25.8],
        [-2.1, 26.5],
        [-2.9, 27.8],
        [-1.6, 28.6],
        [-3.2, 31.0],
        [-4.5, 30.2],
        [-5.3, 31.4],
        [-6.5, 30.6],
    ],
    &[
        [1.9, 18.3],
        [3.0, 19.0],
        [2.2, 20.2],
        [3.5, 21.1],
        [1.9, 23.4],
        [0.5, 22.5],
        [-0.3, 23.8],
        [-1.4, 23.1],
    ],
];

/// The mapped plaza trees.
pub const PLAZA_TREES: [[f32; 2]; 9] = [
    [-0.7, 40.4],
    [-8.8, 36.4],
    [-3.7, 29.0],
    [6.8, 13.9],
    [6.4, 31.4],
    [-19.3, 50.9],
    [6.5, 40.7],
    [-14.0, 43.9],
    [1.3, 21.4],
];
/// Small trees along the 2nd Street side of the plaza, not in the map data.
pub(in crate::city) const PLAZA_EDGE_TREES: [[f32; 2]; 7] = [
    [9.6, 13.0],
    [8.8, 20.5],
    [9.2, 29.6],
    [9.2, 38.0],
    [2.8, 43.2],
    [3.2, 34.0],
    [-5.0, 44.0],
];

/// White benches along the planting: centre, and heading in degrees.
pub(in crate::city) const BENCHES: [([f32; 2], f32); 7] = [
    ([11.6, 12.3], 0.0),
    ([11.6, 21.4], 0.0),
    ([11.6, 26.0], 0.0),
    ([11.6, 35.2], 0.0),
    ([11.6, 39.8], 0.0),
    ([-5.8, 47.8], 90.0),
    ([3.0, 47.8], 90.0),
];

/// Café tables with umbrellas on the plaza. True is a red umbrella.
pub(in crate::city) const UMBRELLAS: [([f32; 2], bool); 6] = [
    ([4.6, 18.2], true),
    ([2.8, 16.5], false),
    ([4.8, 26.2], true),
    ([-4.0, 37.5], true),
    ([-1.8, 44.6], false),
    ([0.6, 43.4], true),
];

/// Garden chairs on the plaza: centre, and the way they face in degrees. Two in three are red.
pub(in crate::city) const CHAIRS: [([f32; 2], f32); 9] = [
    ([-2.4, 33.2], 60.0),
    ([-1.2, 32.2], 20.0),
    ([0.2, 32.8], -40.0),
    ([5.4, 21.4], 100.0),
    ([5.6, 22.6], 90.0),
    ([5.4, 24.0], 60.0),
    ([-7.4, 42.4], 70.0),
    ([-6.6, 41.4], 20.0),
    ([7.0, 45.4], -120.0),
];

pub(in crate::city) const PICNIC_TABLES: [[f32; 2]; 3] = [[-6.0, 40.0], [7.6, 25.8], [3.6, 38.4]];

pub(in crate::city) const BINS: [[f32; 2]; 3] = [[10.6, 31.0], [10.4, 17.0], [-9.6, 45.8]];

/// The white sculpture in the middle of the plaza.
pub(in crate::city) const SCULPTURE: [f32; 2] = [5.2, 34.6];

impl Scene {
    /// The triangular plaza: cobbles, a brick band along the shopfronts, flowerbeds,
    /// the planting strip along 2nd Street, benches, tables and chairs, and the sculpture.
    pub(in crate::city) fn plaza(&mut self) {
        for tree in PLAZA_TREES.into_iter().chain(PLAZA_EDGE_TREES) {
            column_tree(self, Vec2::from(tree), 4.5);
        }
        // Cobbles in the middle; the paths round the edge are the plain concrete.
        self.paint(Mat::Cobble, &[[9.4, 11.5], [9.4, 48.6], [-14.6, 48.6]], 2);
        self.paint(
            Mat::RedPaver,
            &[[8.3, 6.2], [9.0, 6.7], [-25.4, 56.2], [-26.1, 55.7]],
            2,
        );
        self.paint(
            Mat::Mulch,
            &[[12.6, -1.0], [15.0, 6.0], [15.0, 49.9], [12.7, 49.9]],
            2,
        );
        for bed in BEDS {
            self.paint(Mat::Mulch, bed, 3);
        }
        for (at, heading) in BENCHES {
            let along = Quat::from_rotation_y(heading.to_radians()) * Vec3::Z;
            let at = on_ground(at);
            self.mat(Mat::Trim)
                .block(at + Vec3::Y * 0.27, along, Vec3::new(2.0, 0.54, 0.7));
        }
        for (i, ([x, z], heading)) in CHAIRS.into_iter().enumerate() {
            self.lounge_chair(
                [Mat::RedCloth, Mat::RedCloth, Mat::Green][i % 3],
                on_ground([x, z]),
                heading,
            );
        }
        for [x, z] in PICNIC_TABLES {
            let base = on_ground([x, z]);
            self.mat(Mat::Copper)
                .block(base + Vec3::Y * 0.74, Vec3::X, Vec3::new(1.2, 0.05, 1.2));
            self.mat(Mat::Copper).block(
                base + Vec3::Y * 0.36,
                Vec3::X,
                Vec3::new(0.12, 0.72, 0.12),
            );
            for side in [Vec3::Z, Vec3::NEG_Z] {
                self.mat(Mat::Copper).block(
                    base + side * 1.0 + Vec3::Y * 0.44,
                    Vec3::X,
                    Vec3::new(1.3, 0.05, 0.3),
                );
                self.mat(Mat::Copper).block(
                    base + side * 1.0 + Vec3::Y * 0.21,
                    Vec3::X,
                    Vec3::new(0.1, 0.42, 0.1),
                );
            }
        }
        for at in BINS {
            self.mat(Mat::Metal).block(
                on_ground(at) + Vec3::Y * 0.5,
                Vec3::X,
                Vec3::new(0.6, 1.0, 0.6),
            );
        }
        for ([x, z], red) in UMBRELLAS {
            let cloth = if red { Mat::RedCloth } else { Mat::DarkCloth };
            let base = on_ground([x, z]);
            self.mat(Mat::Metal)
                .block(base + Vec3::Y * 1.2, Vec3::X, Vec3::new(0.05, 2.4, 0.05));
            self.mat(Mat::Metal)
                .block(base + Vec3::Y * 0.72, Vec3::X, Vec3::new(0.9, 0.04, 0.9));
            let peak = base + Vec3::Y * 2.65;
            for i in 0..8 {
                let rim = |i: usize| {
                    base + Quat::from_rotation_y(i as f32 * PI / 4.0) * Vec3::new(1.4, 2.15, 0.0)
                };
                let (a, b) = (rim(i), rim(i + 1));
                let normal = (b - a).cross(peak - a).normalize();
                let up = if normal.y < 0.0 { -normal } else { normal };
                self.mat(cloth).triangle([a, b, peak], up);
                self.mat(cloth).triangle([a, b, peak], -up);
            }
            for (i, side) in [Vec3::X, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Z]
                .into_iter()
                .enumerate()
            {
                let paint = [Mat::Orange, Mat::BlueCar][i % 2];
                self.mat(paint).block(
                    base + side * 0.85 + Vec3::Y * 0.44,
                    side,
                    Vec3::new(0.36, 0.04, 0.38),
                );
                self.mat(paint).block(
                    base + side * 1.03 + Vec3::Y * 0.66,
                    side,
                    Vec3::new(0.03, 0.4, 0.38),
                );
                for leg in [0.7, 1.0] {
                    self.mat(paint).block(
                        base + side * leg + Vec3::Y * 0.21,
                        side,
                        Vec3::new(0.03, 0.42, 0.34),
                    );
                }
            }
        }
        let [x, z] = SCULPTURE;
        let base = on_ground([x, z]);
        self.mat(Mat::Concrete)
            .block(base + Vec3::Y * 0.2, Vec3::X, Vec3::new(1.4, 0.4, 1.4));
        for i in 0..5 {
            let turn = Quat::from_rotation_y(i as f32 * 0.5) * Vec3::X;
            let size = 1.0 - i as f32 * 0.17;
            self.mat(Mat::Trim).block(
                base + Vec3::Y * (0.6 + i as f32 * 0.4),
                turn,
                Vec3::new(size, 0.38, size * 0.35),
            );
        }
    }

    /// A low, sloping wooden garden chair.
    pub(in crate::city) fn lounge_chair(&mut self, mat: Mat, base: Vec3, heading: f32) {
        let ahead = Quat::from_rotation_y(heading.to_radians()) * Vec3::Z;
        let side = ahead.cross(Vec3::Y);
        self.mat(mat).block(
            base + ahead * 0.1 + Vec3::Y * 0.34,
            ahead,
            Vec3::new(0.6, 0.05, 0.55),
        );
        for z in [-0.34, 0.34] {
            self.mat(mat).block(
                base + side * z + Vec3::Y * 0.56,
                ahead,
                Vec3::new(0.75, 0.04, 0.13),
            );
            self.mat(mat).block(
                base + side * z + ahead * 0.33 + Vec3::Y * 0.28,
                ahead,
                Vec3::new(0.08, 0.56, 0.05),
            );
        }
        // The back leans away from the sitter.
        let foot = base - ahead * 0.2 + Vec3::Y * 0.32;
        let head = base - ahead * 0.5 + Vec3::Y * 1.0;
        let normal = side.cross(head - foot).normalize();
        for n in [normal, -normal] {
            self.mat(mat).quad(
                [
                    foot - side * 0.27,
                    foot + side * 0.27,
                    head + side * 0.32,
                    head - side * 0.32,
                ],
                n,
            );
        }
    }
}
