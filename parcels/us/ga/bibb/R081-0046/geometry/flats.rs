//! The apartments, by type. Each is laid out as in the drawings of its plan, with small closets shown shut.

use super::{inner, *};
use crate::city::world::furniture::{chair, table};

#[derive(Clone, Copy, PartialEq)]
pub enum Plan {
    /// One bedroom.
    A1,
    /// Two bedrooms, one at each end.
    B1,
    /// Two bedrooms, the second one short because of the lift beside it.
    B2,
}

pub struct Flat {
    /// `u` runs along the windows from the first bedroom, and `v` in from the windows to the corridor.
    pub frame: Frame,
    pub plan: Plan,
    pub wide: f32,
    /// Where the walls of the first and the second bedroom start: how far the inside is from the front of `frame`.
    pub near: [f32; 2],
    pub floor: f32,
    pub ceiling: f32,
    pub id: &'static str,
    pub label: &'static str,
}

/// How far the corridor's wall is from the windows, and where the front door is along it.
pub const DEPTH: f32 = 8.5;
const DOOR: [f32; 2] = [4.75, 5.8];
const THIN: f32 = 0.1;
/// Where the living room ends in the plans with two bedrooms.
const SPLIT: f32 = 8.75;
const WHITE: Mat = Mat::Trim;
const WOOD: Mat = Mat::Pine;
const CABINET: Mat = Mat::Navy;
const STONE: Mat = Mat::Stone;

impl Flat {
    pub fn door(&self) -> Door {
        let hinge = self.frame.at(DOOR[1] - 0.05, DEPTH - 0.02);
        Door {
            id: self.id,
            label: self.label,
            hinge: Vec3::new(hinge.x, self.floor, hinge.y),
            along: -self.frame.u,
            into: -self.frame.v,
            width: DOOR[1] - DOOR[0] - 0.1,
            height: 2.05,
            mat: Mat::PaintGrey,
            panes: 0,
            open: false,
        }
    }

    fn wall(&self, m: &mut Model, a: [f32; 2], b: [f32; 2], ways: &[[f32; 2]]) {
        let ways: Vec<_> = ways.iter().map(|w| [w[0], w[1], self.floor + 2.1]).collect();
        inner(
            m,
            &self.frame,
            Mat::Cream,
            [a, b],
            THIN,
            [self.floor, self.ceiling],
            &ways,
        );
    }

    /// Something solid between two heights above the floor.
    fn firm(&self, m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
        m.solid(mat, self.frame.rect(plan), self.floor + low, self.floor + high);
    }

    fn show(&self, m: &mut Model, mat: Mat, plan: [f32; 4], [low, high]: [f32; 2]) {
        m.show(mat, self.frame.rect(plan), self.floor + low, self.floor + high);
    }

    fn lamp(&self, m: &mut Model, at: [f32; 2]) {
        let p = self.frame.at(at[0], at[1]);
        self.show(
            m,
            Mat::SignGlow,
            [at[0] - 0.14, at[1] - 0.14, at[0] + 0.14, at[1] + 0.14],
            [self.ceiling - self.floor - 0.07, self.ceiling - self.floor - 0.015],
        );
        m.light(p, self.ceiling - 0.35, 38_000.0, 7.0);
    }

    pub fn build(&self, m: &mut Model) {
        m.stops(&self.door(), true);
        self.first_suite(m);
        let end = if self.plan == Plan::A1 {
            self.wide - 0.1
        } else {
            SPLIT - THIN / 2.0
        };
        self.living(m, end);
        match self.plan {
            Plan::A1 => {}
            Plan::B1 => self.second_suite(m),
            Plan::B2 => self.short_suite(m),
        }
    }

    fn bed(&self, m: &mut Model, head: f32, way: f32, middle: f32, cover: Mat) {
        let along = |a: f32, b: f32| {
            if way > 0.0 {
                [head + a, head + b]
            } else {
                [head - b, head - a]
            }
        };
        let mut part = |a: f32, b: f32, half: f32, y: [f32; 2], mat: Mat| {
            let [p, q] = along(a, b);
            self.firm(m, mat, [p, middle - half, q, middle + half], y);
        };
        part(0.02, 0.1, 0.85, [0.0, 1.15], Mat::DarkCloth);
        part(0.1, 2.1, 0.78, [0.0, 0.32], Mat::Charcoal);
        part(0.1, 2.12, 0.8, [0.32, 0.55], cover);
        part(0.14, 0.5, 0.7, [0.55, 0.68], WHITE);
        for side in [-1.0, 1.0] {
            let v = middle + side * 1.1;
            let [p, q] = along(0.03, 0.43);
            self.firm(m, WOOD, [p, v - 0.2, q, v + 0.2], [0.0, 0.5]);
            let c = (p + q) / 2.0;
            self.show(m, Mat::Steel, [c - 0.03, v - 0.03, c + 0.03, v + 0.03], [0.5, 0.72]);
            self.show(m, Mat::SignGlow, [c - 0.1, v - 0.1, c + 0.1, v + 0.1], [0.72, 0.95]);
        }
    }

    /// The first bedroom with its bathroom, walk-in closet and the laundry by the front door.
    fn first_suite(&self, m: &mut Model) {
        let top = DEPTH - 0.08;
        self.wall(m, [3.5, self.near[0]], [3.5, 6.45], &[[3.5, 4.55]]);
        self.wall(m, [0.08, 4.7], [3.45, 4.7], &[[0.7, 1.75], [2.2, 3.25]]);
        self.wall(m, [1.9, 4.75], [1.9, top], &[]);
        self.wall(m, [1.95, 6.5], [4.5, 6.5], &[]);
        self.wall(m, [4.5, 6.55], [4.5, top], &[[6.85, 7.95]]);
        // The closets by the bedroom door: the linen, and the water heater behind.
        self.firm(
            m,
            Mat::Cream,
            [3.56, 4.95, 4.55, 6.44],
            [0.0, self.ceiling - self.floor],
        );
        for v in [[5.02, 5.65], [5.75, 6.38]] {
            self.show(m, WHITE, [4.55, v[0], 4.58, v[1]], [0.01, 2.05]);
            self.show(m, Mat::Steel, [4.58, v[0] + 0.05, 4.63, v[0] + 0.09], [0.95, 1.05]);
        }
        self.bed(
            m,
            0.08,
            1.0,
            2.6,
            if self.id.ends_with('1') || self.id.ends_with('4') {
                Mat::PaleBlue
            } else {
                Mat::Stucco
            },
        );
        self.firm(m, WOOD, [3.0, 1.6, 3.43, 3.0], [0.0, 0.85]);
        self.show(m, Mat::Glass, [3.41, 1.8, 3.44, 2.8], [1.0, 1.7]);
        // Bathroom.
        self.show(m, Mat::PaintGrey, [0.1, 4.76, 1.84, top], [0.0, 0.012]);
        self.firm(m, WHITE, [0.12, 7.65, 1.82, top], [0.0, 0.5]);
        self.show(m, Mat::PaleBlue, [0.22, 7.75, 1.72, top - 0.08], [0.5, 0.505]);
        self.firm(m, WHITE, [0.12, 6.75, 0.72, 7.1], [0.0, 0.42]);
        self.firm(m, WHITE, [0.1, 6.7, 0.27, 7.15], [0.42, 0.8]);
        self.firm(m, CABINET, [0.12, 4.85, 0.62, 6.35], [0.0, 0.8]);
        self.firm(m, STONE, [0.1, 4.82, 0.66, 6.38], [0.8, 0.86]);
        self.show(m, Mat::Glass, [0.09, 4.9, 0.12, 6.3], [1.05, 1.95]);
        // Hanging clothes, and the washer and dryer.
        self.show(m, WHITE, [2.0, 6.05, 3.4, 6.4], [1.95, 1.98]);
        for (i, mat) in [Mat::BlueCloth, Mat::DarkCloth, Mat::RedCloth, Mat::PaleBlue, Mat::Olive]
            .into_iter()
            .enumerate()
        {
            let u = 2.1 + 0.22 * i as f32;
            self.firm(m, mat, [u, 6.1, u + 0.09, 6.4], [0.75, 1.9]);
        }
        for u in [2.05, 2.8] {
            self.firm(m, WHITE, [u, 7.72, u + 0.68, top - 0.04], [0.0, 0.95]);
            self.show(
                m,
                Mat::Charcoal,
                [u + 0.05, top - 0.14, u + 0.63, top - 0.045],
                [0.95, 1.1],
            );
        }
        self.show(m, WHITE, [2.0, top - 0.35, 4.4, top - 0.02], [1.95, 1.98]);
        for at in [[1.9, 3.2], [1.0, 6.2], [3.4, 7.2]] {
            self.lamp(m, at);
        }
    }

    /// The living room and kitchen, up to a wall at `end`.
    fn living(&self, m: &mut Model, end: f32) {
        let (f, y) = (&self.frame, self.floor);
        // The kitchen: tall fridge, range, cabinets under and over the worktop.
        let near = end - 0.62;
        self.firm(m, Mat::Steel, [end - 0.72, 3.75, end - 0.02, 4.5], [0.0, 1.75]);
        self.firm(m, CABINET, [near, 1.3, end - 0.02, 3.7], [0.0, 0.88]);
        self.firm(m, STONE, [near - 0.03, 1.28, end - 0.02, 3.72], [0.88, 0.92]);
        self.show(m, Mat::Charcoal, [near - 0.025, 2.4, near, 3.1], [0.12, 0.8]);
        self.show(m, Mat::Charcoal, [near, 2.4, end - 0.1, 3.1], [0.92, 0.935]);
        self.firm(m, CABINET, [end - 0.36, 1.3, end - 0.02, 2.36], [1.45, 2.25]);
        self.firm(m, CABINET, [end - 0.36, 3.13, end - 0.02, 3.7], [1.45, 2.25]);
        self.firm(m, Mat::Steel, [end - 0.4, 2.4, end - 0.02, 3.1], [1.5, 1.9]);
        self.show(m, WHITE, [end - 0.03, 1.3, end - 0.012, 3.7], [0.93, 1.44]);
        for v in [1.65, 2.02, 3.32] {
            self.show(m, Mat::Steel, [near - 0.02, v, near, v + 0.03], [0.55, 0.78]);
        }
        // The island, with a sink and two stools.
        let (a, b) = (end - 2.75, end - 1.8);
        self.firm(m, WHITE, [a + 0.28, 2.0, b, 3.7], [0.0, 0.88]);
        self.firm(m, STONE, [a, 1.95, b + 0.03, 3.75], [0.88, 0.93]);
        self.show(m, Mat::Steel, [b - 0.4, 2.5, b - 0.06, 3.2], [0.93, 0.936]);
        self.show(m, Mat::Steel, [b - 0.46, 2.83, b - 0.43, 2.86], [0.93, 1.25]);
        for v in [2.4, 3.3] {
            self.firm(m, Mat::DarkCloth, [a - 0.2, v - 0.18, a + 0.16, v + 0.18], [0.6, 0.66]);
            for [p, q] in [[-0.17, -0.15], [0.11, -0.15], [-0.17, 0.13], [0.11, 0.13]] {
                self.show(m, Mat::Charcoal, [a + p, v + q, a + p + 0.03, v + q + 0.03], [0.0, 0.6]);
            }
            let c = (a + b) / 2.0;
            let high = self.ceiling - y;
            self.show(
                m,
                Mat::Charcoal,
                [c - 0.006, v - 0.006, c + 0.006, v + 0.006],
                [2.1, high - 0.01],
            );
            self.show(m, Mat::SignGlow, [c - 0.06, v - 0.06, c + 0.06, v + 0.06], [1.9, 2.1]);
        }
        // A small round table by the window, seen as a square one here.
        let at = f.at(4.55, 2.0);
        table(m, at, f.u, Vec2::splat(0.75), y, WOOD, Mat::Charcoal);
        chair(m, f.at(4.55, 1.42), f.v, y, Mat::Stucco, WOOD);
        chair(m, f.at(4.55, 2.58), -f.v, y, Mat::Stucco, WOOD);
        // The sofa, a low table on a rug, and a television on the corridor's wall.
        let deep = if self.plan != Plan::A1 { 6.2 } else { 5.0 };
        self.firm(
            m,
            Mat::DarkCloth,
            [end - 0.95, deep, end - 0.06, deep + 1.9],
            [0.0, 0.42],
        );
        self.firm(
            m,
            Mat::DarkCloth,
            [end - 0.28, deep, end - 0.06, deep + 1.9],
            [0.42, 0.82],
        );
        for v in [deep, deep + 1.72] {
            self.firm(m, Mat::DarkCloth, [end - 0.95, v, end - 0.28, v + 0.18], [0.42, 0.6]);
        }
        self.show(
            m,
            Mat::PaintGrey,
            [end - 2.9, deep - 0.1, end - 0.9, deep + 2.0],
            [0.0, 0.012],
        );
        self.firm(m, WOOD, [end - 2.15, deep + 0.4, end - 1.6, deep + 1.5], [0.36, 0.42]);
        for [p, q] in [[-2.13, 0.42], [-1.66, 0.42], [-2.13, 1.44], [-1.66, 1.44]] {
            self.show(
                m,
                Mat::Charcoal,
                [end + p, deep + q, end + p + 0.04, deep + q + 0.04],
                [0.0, 0.36],
            );
        }
        let (tv, top) = (6.1, DEPTH - 0.08);
        self.firm(m, WOOD, [tv, top - 0.4, tv + 1.3, top - 0.02], [0.0, 0.5]);
        self.show(
            m,
            Mat::Charcoal,
            [tv + 0.05, top - 0.09, tv + 1.25, top - 0.02],
            [0.85, 1.55],
        );
        for at in [[6.3, 5.9], [5.1, 3.6]] {
            self.lamp(m, at);
        }
    }

    /// The second bedroom at the far end, with a closet and a bathroom along the corridor.
    fn second_suite(&self, m: &mut Model) {
        let (end, top) = (self.wide - 0.08, DEPTH - 0.08);
        self.wall(m, [SPLIT, self.near[1]], [SPLIT, top], &[[4.85, 5.95]]);
        self.wall(m, [10.7, 4.7], [end, 4.7], &[]);
        self.wall(m, [SPLIT + 0.05, 6.1], [10.65, 6.1], &[[9.2, 10.3]]);
        self.wall(m, [10.7, 4.75], [10.7, top], &[[4.9, 5.95]]);
        self.bed(m, end, -1.0, 2.6, Mat::Rose);
        self.firm(m, WOOD, [SPLIT + 0.07, 1.6, SPLIT + 0.5, 3.0], [0.0, 0.85]);
        self.bath(m, [10.76, 4.76, end - 0.02, top], [6.75, 7.65]);
        self.show(m, WHITE, [8.9, top - 0.4, 10.6, top - 0.02], [1.95, 1.98]);
        for (i, mat) in [
            Mat::Maroon,
            Mat::PaleBlue,
            Mat::DarkCloth,
            Mat::Sage,
            Mat::BlueCloth,
            Mat::Putty,
        ]
        .into_iter()
        .enumerate()
        {
            let u = 9.0 + 0.24 * i as f32;
            self.firm(m, mat, [u, top - 0.34, u + 0.09, top - 0.04], [0.75, 1.9]);
        }
        for at in [[10.6, 3.3], [11.6, 6.4], [9.7, 7.2]] {
            self.lamp(m, at);
        }
    }

    /// The second bedroom beside the lift, with its bathroom behind.
    fn short_suite(&self, m: &mut Model) {
        let (end, top) = (self.wide - 0.08, 5.72);
        self.wall(m, [SPLIT, self.near[1]], [SPLIT, DEPTH - 0.08], &[[4.6, 5.65]]);
        self.wall(m, [SPLIT + 0.05, 3.5], [end, 3.5], &[[8.95, 10.05]]);
        self.wall(m, [10.3, 3.55], [10.3, top], &[[4.55, 5.6]]);
        self.bed(m, end, -1.0, 1.95, Mat::Rose);
        self.firm(m, WOOD, [SPLIT + 0.07, 1.5, SPLIT + 0.45, 2.6], [0.0, 0.85]);
        self.show(m, Mat::PaintGrey, [10.36, 3.56, end - 0.02, top - 0.02], [0.0, 0.012]);
        self.firm(m, WHITE, [11.3, 4.5, end - 0.02, top - 0.03], [0.0, 0.12]);
        self.firm(m, Mat::ClearGlass, [11.28, 4.5, 11.3, top - 0.03], [0.12, 1.95]);
        self.firm(m, CABINET, [10.45, 3.57, 11.4, 4.05], [0.0, 0.8]);
        self.firm(m, STONE, [10.42, 3.56, 11.43, 4.09], [0.8, 0.86]);
        self.show(m, Mat::Glass, [10.5, 3.552, 11.35, 3.575], [1.05, 1.95]);
        self.firm(m, WHITE, [11.6, 3.57, 11.95, 4.2], [0.0, 0.42]);
        self.firm(m, WHITE, [11.55, 3.56, 12.0, 3.75], [0.42, 0.8]);
        for at in [[10.4, 2.6], [10.9, 4.8]] {
            self.lamp(m, at);
        }
    }

    /// A bathroom with its tub against the corridor and the rest along the far wall. `toilet` is where that starts,
    /// and then where the tub does.
    fn bath(&self, m: &mut Model, [a, b, c, d]: [f32; 4], [toilet, tub]: [f32; 2]) {
        self.show(m, Mat::PaintGrey, [a, b, c, d], [0.0, 0.012]);
        self.firm(m, WHITE, [a + 0.01, tub, c - 0.01, d - 0.01], [0.0, 0.5]);
        self.show(m, Mat::PaleBlue, [a + 0.12, tub + 0.1, c - 0.12, d - 0.1], [0.5, 0.505]);
        self.firm(m, WHITE, [c - 0.62, toilet, c - 0.01, toilet + 0.35], [0.0, 0.42]);
        self.firm(m, WHITE, [c - 0.18, toilet - 0.05, c - 0.01, toilet + 0.4], [0.42, 0.8]);
        self.firm(m, CABINET, [c - 0.5, b + 0.1, c - 0.01, toilet - 0.35], [0.0, 0.8]);
        self.firm(m, STONE, [c - 0.54, b + 0.07, c - 0.01, toilet - 0.32], [0.8, 0.86]);
        self.show(
            m,
            Mat::Glass,
            [c - 0.03, b + 0.15, c - 0.012, toilet - 0.4],
            [1.05, 1.95],
        );
    }
}
