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
        // White wooden picket fence along the Briarcliff Rd frontage (IMG_6709, IMG_6697).
        let across = flat(BACK.perp());
        for (b0, b1) in [(-28.0_f32, -13.5), (-7.8, 7.2), (13.2, 28.0)] {
            let mid = on_ground(place(-23.2, (b0 + b1) * 0.5).into());
            let span = b1 - b0;
            for ry in [0.32_f32, 0.92] {
                self.mat(Mat::Trim)
                    .block(mid + Vec3::Y * ry, across, Vec3::new(span, 0.07, 0.05));
            }
            let pickets = (span / 0.19).round() as usize;
            for i in 0..=pickets {
                let b = b0 + span * i as f32 / pickets as f32;
                let p = on_ground(place(-23.2, b).into());
                let is_post = i == 0 || i == pickets || i % 12 == 0;
                let (h, w) = if is_post { (1.28, 0.11) } else { (1.10, 0.075) };
                self.mat(Mat::Trim)
                    .block(p + Vec3::Y * (h * 0.5 - 0.08), across, Vec3::new(w, h, 0.04));
            }
        }
        // Red-brick entrance piers and low wing walls with stone caps framing the front drive (IMG_6678).
        for side in [-1.0_f32, 1.0] {
            let pier = on_ground(place(-14.6, side * 10.6).into());
            self.mat(Mat::OrangeBrick)
                .block(pier + Vec3::Y * 0.65, flat(BACK), Vec3::new(0.72, 1.5, 0.72));
            self.mat(Mat::Stone)
                .block(pier + Vec3::Y * 1.44, flat(BACK), Vec3::new(0.82, 0.10, 0.82));
            let wing = on_ground(place(-14.6, side * 12.8).into());
            self.mat(Mat::OrangeBrick)
                .block(wing + Vec3::Y * 0.42, across, Vec3::new(3.8, 1.05, 0.36));
            self.mat(Mat::Stone)
                .block(wing + Vec3::Y * 0.96, across, Vec3::new(3.9, 0.08, 0.44));
        }
        // Fenced church playground beside the east education wing (IMG_6645): dark-green slide climber.
        let pg = on_ground(place(76.5, -20.5).into());
        for (da, db) in [(-1.0_f32, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            let p = on_ground(place(76.5 + da, -20.5 + db).into());
            self.mat(Mat::DarkLeaf)
                .block(p + Vec3::Y * 1.4, flat(BACK), Vec3::new(0.10, 3.0, 0.10));
        }
        self.mat(Mat::DarkLeaf)
            .block(pg + Vec3::Y * 1.35, flat(BACK), Vec3::new(2.1, 0.14, 2.1));
        self.mat(Mat::Putty)
            .block(pg + Vec3::Y * 2.85, flat(BACK), Vec3::new(2.3, 0.45, 2.3));
        // Straight dark-green slide chute descending from the platform.
        let top = pg + Vec3::Y * 1.35 + across * 1.0;
        let bot = pg + Vec3::Y * 0.20 + across * 3.1;
        let along = (bot - top).normalize();
        self.mat(Mat::DarkLeaf).tilted_block(
            (top + bot) * 0.5,
            along,
            flat(BACK).cross(along).normalize(),
            Vec3::new(top.distance(bot), 0.12, 0.62),
        );
    }
}
