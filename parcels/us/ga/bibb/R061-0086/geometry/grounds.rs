//! Draws the church's walks, hedges, shrubs and low walls.

use super::{layout::*, *};

impl Scene {
    /// The walks in `tile`, which may be only some of them.
    pub(in crate::city) fn church_ground(&mut self, tile: IVec2) {
        let area = bounds(&outline([-24.0, 112.0, -42.0, 36.0]));
        let (low, high) = (tile.as_vec2() * map::TILE, (tile + 1).as_vec2() * map::TILE);
        if area[0] > high.x || area[2] < low.x || area[1] > high.y || area[3] < low.y {
            return;
        }
        for (mat, width, line) in PAVING {
            let layer = if mat == Mat::RedPaver { 1 } else { 2 };
            for ends in line.windows(2) {
                let (from, to) = (place(ends[0][0], ends[0][1]), place(ends[1][0], ends[1][1]));
                // Bends overlap a little, so that no corner is left open.
                let longer = if line.len() > 2 { width * 0.3 } else { 0.0 };
                let slab = turned(
                    ((from + to) / 2.0).into(),
                    heading(from, to),
                    width,
                    from.distance(to) + longer,
                );
                self.paint_in(tile, mat, &slab, layer);
            }
        }
    }

    pub(in crate::city) fn church_garden(&mut self) {
        for [a0, a1, b0, b1] in HEDGES {
            let at = on_ground(place((a0 + a1) / 2.0, (b0 + b1) / 2.0).into());
            self.mat(Mat::DarkLeaf)
                .block(at + Vec3::Y * 0.4, flat(BACK), Vec3::new(a1 - a0, 1.2, b1 - b0));
        }
        let row = (0..12).map(|i| ([5.5 + 2.6 * i as f32, -10.2], 1.0, if i % 2 == 0 { 2.2 } else { 1.3 }));
        for ([a, b], wide, tall) in SHRUBS.into_iter().chain(row) {
            let at = on_ground(place(a, b).into());
            self.mat(Mat::DarkLeaf)
                .tuft(at + Vec3::Y * tall * 0.4, Vec3::new(wide, tall * 0.6, wide));
        }
        // The low brick walls at the ends of the forecourt, with iron railings on them.
        for b in [-9.7, 10.2] {
            let at = on_ground(place(-3.6, b).into());
            self.mat(Mat::OrangeBrick)
                .block(at + Vec3::Y * 0.2, flat(BACK), Vec3::new(5.2, 1.0, 0.4));
            self.mat(Mat::Metal)
                .block(at + Vec3::Y * 1.2, flat(BACK), Vec3::new(5.2, 0.04, 0.04));
            for i in 0..14 {
                self.mat(Mat::Metal).block(
                    at + flat(BACK) * (i as f32 - 6.5) * 0.39 + Vec3::Y * 0.97,
                    flat(BACK),
                    Vec3::new(0.03, 0.55, 0.03),
                );
            }
        }
    }
}
