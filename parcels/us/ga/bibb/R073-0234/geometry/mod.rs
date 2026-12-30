//! The Vault, a bank of 1898.

use crate::city::{world::parcel::*, *};

pub static PARCEL: Parcel = Parcel {
    numbers: &["R073-0234"],
    address: "353 2nd St",
    buildings: &[&BUILDING],
    ..Parcel::EMPTY
};

/// Five floors, by the county's records. `vault_front` dresses its street sides.
static BUILDING: Building<'static> = Building {
    outline: VAULT,
    height: 21.5,
    storeys: 5,
    start: 0.0,
    wall: Mat::Maroon,
    front: None,
};

impl Scene {
    /// A street side of The Vault, a bank of 1898: banded buff stone with arched doors at the
    /// ends, three floors of red brick between buff quoins, an attic, and a deep cornice.
    pub(in crate::city) fn vault_front(&mut self, middle: Vec3, right: Vec3, out: Vec3, length: f32) {
        const STREET: f32 = 4.6;
        const FLOOR: f32 = 3.5;
        const ATTIC: f32 = STREET + 3.0 * FLOOR;
        const EAVES: f32 = 18.0;
        const END: f32 = 2.7;
        let floor = self.floor;
        let at = |x: f32, y: f32| middle + right * x + Vec3::Y * (floor + y);
        let inner = length - 2.0 * END;
        let count = (inner / 3.4).round().max(1.0);
        let bays: Vec<f32> = (0..count as usize)
            .map(|i| ((i as f32 + 0.5) / count - 0.5) * inner)
            .collect();
        let ends = [-(length - END) / 2.0, (length - END) / 2.0];
        let edges = [-length / 2.0 + 0.35, -inner / 2.0, inner / 2.0, length / 2.0 - 0.35];

        // Street level: buff stone cut by grooves, under a white band.
        self.mat(Mat::Buff).block(
            at(0.0, STREET / 2.0 - 0.75) + out * 0.05,
            right,
            Vec3::new(length + 0.1, STREET + 1.5, 0.14),
        );
        for groove in 1..9 {
            self.mat(Mat::TanBrick).block(
                at(0.0, groove as f32 * 0.46) + out * 0.06,
                right,
                Vec3::new(length + 0.1, 0.05, 0.14),
            );
        }
        self.mat(Mat::Trim)
            .block(at(0.0, 3.9) + out * 0.12, right, Vec3::new(inner, 0.32, 0.16));
        self.mat(Mat::Stone)
            .block(at(0.0, STREET) + out * 0.12, right, Vec3::new(length + 0.2, 0.16, 0.24));
        for &x in &bays {
            self.window(at(x, 2.1) + out * 0.13, right, out, 1.2, 2.7, Mat::Trim);
        }
        for x in ends {
            // An arched door in a stone surround, under a pediment on brackets.
            self.mat(Mat::Stone)
                .block(at(x, 1.15) + out * 0.13, right, Vec3::new(1.6, 2.3, 0.08));
            self.half_round(Mat::Stone, at(x, 2.3) + out * 0.17, right, out, 0.8);
            self.mat(Mat::Metal)
                .block(at(x, 1.15) + out * 0.17, right, Vec3::new(1.1, 2.3, 0.06));
            self.mat(Mat::LitWindow)
                .block(at(x, 1.35) + out * 0.2, right, Vec3::new(0.75, 1.5, 0.04));
            self.half_round(Mat::LitWindow, at(x, 2.36) + out * 0.2, right, out, 0.55);
            for side in [-1.05, 1.05] {
                self.mat(Mat::Trim)
                    .block(at(x + side, 3.35) + out * 0.25, right, Vec3::new(0.3, 0.9, 0.4));
            }
            self.mat(Mat::Trim)
                .block(at(x, 3.9) + out * 0.35, right, Vec3::new(2.7, 0.2, 0.7));
            self.gable(Mat::Trim, at(x, 4.0) + out * 0.33, right, out, 2.7, 0.85, 0.6);
        }

        // Three floors of brick, with striped quoins at the edges of the bays.
        for x in edges {
            for course in 0..((ATTIC - STREET) / 0.34) as usize {
                let wide = if course % 2 == 0 { 0.75 } else { 0.5 };
                self.mat(Mat::Buff).block(
                    at(x, STREET + 0.25 + course as f32 * 0.34) + out * 0.03,
                    right,
                    Vec3::new(wide, 0.17, 0.1),
                );
            }
        }
        for floor in 0..3 {
            let y = STREET + FLOOR * (floor as f32 + 0.48);
            for &x in &bays {
                self.window(at(x, y) + out * 0.03, right, out, 1.8, 1.8, Mat::Buff);
                self.mat(Mat::Trim)
                    .block(at(x, y) + out * 0.11, right, Vec3::new(0.16, 1.8, 0.08));
            }
            for x in ends {
                self.window(at(x, y) + out * 0.03, right, out, 0.95, 1.8, Mat::Buff);
                self.mat(Mat::Trim)
                    .block(at(x, y + 1.15) + out * 0.2, right, Vec3::new(1.6, 0.16, 0.4));
                if floor == 2 {
                    self.gable(Mat::Trim, at(x, y + 1.23) + out * 0.2, right, out, 1.6, 0.4, 0.36);
                }
            }
        }

        // The attic: a buff band of small windows between white brackets.
        self.mat(Mat::Buff).block(
            at(0.0, (ATTIC + EAVES) / 2.0) + out * 0.04,
            right,
            Vec3::new(length + 0.1, EAVES - ATTIC, 0.12),
        );
        self.mat(Mat::Trim).block(
            at(0.0, ATTIC + 0.05) + out * 0.12,
            right,
            Vec3::new(length + 0.2, 0.2, 0.26),
        );
        for (x, gap) in bays.iter().map(|&x| (x, 0.7)).chain(ends.map(|x| (x, 0.45))) {
            for side in [-gap, gap] {
                self.window(at(x + side, 16.45) + out * 0.08, right, out, 0.55, 1.2, Mat::Buff);
            }
        }
        for x in edges {
            self.mat(Mat::Trim)
                .block(at(x, 16.95) + out * 0.2, right, Vec3::new(0.4, 1.7, 0.3));
            self.mat(Mat::Trim)
                .block(at(x, 17.5) + out * 0.3, right, Vec3::new(0.5, 0.6, 0.4));
        }

        // The cornice, on rows of dentils and brackets.
        self.mat(Mat::Trim)
            .block(at(0.0, EAVES) + out * 0.15, right, Vec3::new(length + 0.3, 0.2, 0.34));
        let brackets = (length / 0.75).round();
        for i in 0..brackets as usize {
            let x = ((i as f32 + 0.5) / brackets - 0.5) * length;
            self.mat(Mat::Trim)
                .block(at(x, EAVES + 0.28) + out * 0.4, right, Vec3::new(0.26, 0.34, 0.8));
        }
        self.mat(Mat::Trim).block(
            at(0.0, EAVES + 0.7) + out * 0.45,
            right,
            Vec3::new(length + 1.6, 0.5, 1.1),
        );
        self.mat(Mat::Stone).block(
            at(0.0, EAVES + 1.02) + out * 0.45,
            right,
            Vec3::new(length + 1.8, 0.16, 1.2),
        );
    }
}
