//! Shops in a row, each between its neighbours: what they have in common behind their fronts.

use super::facade::{Gap, Sash, brickwork, glazed, sill};
use super::house::Site;
use super::shapes::{Ink, slab};
use crate::city::Scene;

/// A doorway that stands back from the pavement: from and to along the street, the same at its doors, and how deep.
pub type Doorway = ([f32; 2], [f32; 2], f32);

/// One of the row. `u` runs along the street from nought to `wide`, and `v` in from it to `rear`.
pub struct Row {
    pub wide: f32,
    pub rear: f32,
    /// The foot of the walls, in the ground, and the level of the doorways.
    pub foot: f32,
    pub stoop: f32,
    /// The heights of the roof at the front and at the back.
    pub roof: [f32; 2],
    /// How far the walls at the sides stand over the roof.
    pub over: f32,
    pub doorways: &'static [Doorway],
}

/// The paints of the brick, of its coping, of the roof, and of the frames and glass of the windows behind.
pub struct Paints {
    pub brick: Ink,
    pub cap: Ink,
    pub roof: Ink,
    pub frame: Ink,
    pub glass: Ink,
}

impl Row {
    fn paving(&self, site: &Site, d: &Doorway) -> Vec<[f32; 2]> {
        let far = d.2 + 0.14;
        site.outline(&[[d.0[0], -0.02], [d.0[1], -0.02], [d.1[1], far], [d.1[0], far]])
    }

    pub fn cellars(&self, site: &Site) -> Vec<(Vec<[f32; 2]>, f32)> {
        self.doorways
            .iter()
            .map(|d| (self.paving(site, d), self.stoop))
            .collect()
    }

    /// The height of the roof so far in from the street.
    pub fn at(&self, v: f32) -> f32 {
        self.roof[0] + (self.roof[1] - self.roof[0]) * v / self.rear
    }
    /// The floors of the doorways, the walls at the sides and the back, and the roof. `front` is the top of the front wall,
    /// and `windows` are those of the back, whose faces run from `-wide` to nought.
    pub fn draw(&self, s: &mut Scene, site: &Site, paints: &Paints, front: f32, windows: &[Gap]) {
        let (cap, roof) = (paints.cap, paints.roof);
        for d in self.doorways {
            let far = d.2 + 0.14;
            site.slope(
                s,
                [cap; 2],
                &[
                    [d.0[0], self.stoop, -0.02],
                    [d.0[1], self.stoop, -0.02],
                    [d.1[1], self.stoop, far],
                    [d.1[0], self.stoop, far],
                ],
            );
        }
        let (wide, rear) = (self.wide, self.rear);
        site.slope(
            s,
            [roof; 2],
            &[
                [0.3, self.at(0.3), 0.3],
                [wide - 0.3, self.at(0.3), 0.3],
                [wide - 0.3, self.at(rear), rear - 0.25],
                [0.3, self.at(rear), rear - 0.25],
            ],
        );
        self.sides(s, site, paints, front, windows);
    }
    /// The walls at the sides and the back alone, for one with another roof.
    pub fn sides(&self, s: &mut Scene, site: &Site, paints: &Paints, front: f32, windows: &[Gap]) {
        let Paints {
            brick,
            cap,
            frame,
            glass,
            ..
        } = *paints;
        let (wide, rear) = (self.wide, self.rear);
        for (f, way) in [(site.left(0.02), -1.0), (site.right(wide), 1.0)] {
            // The top steps down with the roof.
            let parts = 5;
            for i in 0..parts {
                let place = |i: usize| 0.31 + (rear - 0.31) * i as f32 / parts as f32;
                let (a, b) = (place(i), place(i + 1));
                let u: [f32; 2] = if way > 0.0 { [a, b] } else { [-b, -a] };
                let top = (self.at(a) + self.over).min(front - 0.1);
                let dz = (i % 2) as f32 * 0.0004;
                slab(s, brick, f, u, [self.foot, top], [-0.3 - dz, -dz]);
                slab(s, cap, f, u, [top - 0.002, top + 0.07], [-0.32 - dz, 0.03 - dz]);
            }
        }
        // The back of the front wall, over the roof.
        slab(
            s,
            brick,
            site.behind(0.31),
            [0.31 - wide, -0.33],
            [self.roof[0] - 0.1, front - 0.02],
            [-0.02, 0.0],
        );
        let f = site.behind(rear);
        let top = self.roof[1] + 0.12;
        brickwork(s, brick, f, [0.31 - wide, -0.33], [self.foot, top], 0.3, windows);
        slab(
            s,
            cap,
            f,
            [0.33 - wide, -0.36],
            [top - 0.002, top + 0.06],
            [-0.32, 0.05],
        );
        for w in windows {
            glazed(
                s,
                f,
                w,
                0.12,
                Sash {
                    frame,
                    glass,
                    panes: [2, 1],
                    blind: None,
                },
            );
            sill(s, cap, f, w);
        }
    }
}
