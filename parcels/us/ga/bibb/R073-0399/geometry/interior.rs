//! Draws what is inside: the marble floor, the hall under its tiled vault, the naves between square piers, the
//! waiting rooms with their gilt coffers and long benches, the arches of the gallery, and the small rooms at the ends.

use super::*;

/// A vault seen from below: `at` places `(u, v, y)`, with `u` along it, `v` across from its middle line, and `y`
/// up from the floor. It springs at `FRIEZE`, and is a half ellipse of half width `a` and height `rise`.
struct Vault<F: Fn(f32, f32, f32) -> Vec3> {
    at: F,
    a: f32,
    rise: f32,
}

impl<F: Fn(f32, f32, f32) -> Vec3> Vault<F> {}

impl Scene {
    /// A round-enough bar from one place to another.
    pub(super) fn rod(&mut self, mat: Mat, from: Vec3, to: Vec3, thick: f32) {
        let along = (to - from).normalize_or(Vec3::Y);
        let aside = along.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        self.mat(mat).tilted_block(
            (from + to) / 2.0,
            along,
            aside.cross(along),
            Vec3::new(from.distance(to) + 0.01, thick, thick),
        );
    }
}
