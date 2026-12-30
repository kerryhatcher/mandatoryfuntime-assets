use super::*;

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
