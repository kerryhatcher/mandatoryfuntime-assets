//! The pattern of 1004 and 1012 Washington Avenue, two houses that were built alike: boards, a roof with a slope on every
//! side and a small gable at the front, a porch with cut-out woodwork, and a lower wing behind. What differs is in `House`.
//!
//! Along the axes of each house's `Site`: `u` to the right along the front as seen from the avenue, `v` in from it.

use glam::Vec2;

use super::super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, iron_rail, leaf, siding, window},
            kit::Model,
            outdoors::steps,
        },
        *,
    },
    map,
};

pub struct House {
    /// The boards and the line under each.
    pub boards: [Ink; 2],
    pub door: Ink,
    /// Middles of the lower windows, of the door, and of the upper windows.
    pub lower: &'static [f32],
    pub entry: f32,
    pub upper: [f32; 3],
    /// Middle of the steps to the porch, and whether they lie between low walls of brick.
    pub steps: f32,
    pub cheeks: bool,
    /// Middle of a small gable on the roof of the porch.
    pub pediment: Option<f32>,
    /// `[u, v, top]` of each chimney.
    pub chimneys: [[f32; 3]; 2],
    /// Where the lean-to at the east begins, `[u, v]`, and how far in the wing ends.
    pub lean: [f32; 2],
    pub back: f32,
}

pub const TRIM: Ink = C(0xeceae2);
const SHADE: Ink = C(0xc4c1b6);
const ROOF: Ink = C(0x5d5d5f);
const SHINGLE: Ink = C(0x6c7274);
const BRICK: Ink = M(Mat::RedBrick);
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const PANES: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};

pub const MAIN: [f32; 4] = [0.0, 2.1, 7.7, 13.0];
const WING: [f32; 2] = [1.6, 7.5];
pub const PORCH: [f32; 4] = [0.0, 0.2, 7.7, 2.1];
/// Below the lowest ground at the house.
const FOOT: f32 = 31.0;
pub const FLOOR: f32 = 32.55;
const EAVES: f32 = 40.2;
const TOP: f32 = 43.35;
/// The small gable at the front: its two sides and its tip.
const GABLE: ([f32; 2], f32) = ([0.6, 4.6], 42.1);
const POSTS: [f32; 4] = [0.1, 2.6, 5.1, 7.6];
/// How far the steps of the porch run out.
const RUN: f32 = 1.3;

impl House {
    pub fn model(&self, site: &Site) -> Model {
        let mut m = Model::default();
        m.solid(Mat::Trim, site.plan(MAIN), FOOT, EAVES - 0.05);
        m.solid(
            Mat::Trim,
            site.plan([WING[0], MAIN[3], WING[1], self.back]),
            FOOT,
            36.35,
        );
        m.solid(
            Mat::Trim,
            site.plan([self.lean[0], self.lean[1], WING[0], self.back]),
            FOOT,
            35.45,
        );
        m.floor(site.plan(PORCH), FLOOR, 0.15, Mat::Slate, Mat::Pine);
        m.solid(
            Mat::RedBrick,
            site.plan([PORCH[0] + 0.1, PORCH[1] + 0.1, PORCH[2] - 0.1, PORCH[3]]),
            FOOT,
            FLOOR - 0.14,
        );
        let (foot, head) = (site.at(self.steps, PORCH[1] - RUN), site.at(self.steps, PORCH[1]));
        steps(
            &mut m,
            foot,
            head,
            1.35,
            [map::ground(foot), FLOOR],
            if self.cheeks { Mat::RedBrick } else { Mat::Concrete },
        );
        if self.cheeks {
            for u in [self.steps - 0.87, self.steps + 0.87] {
                m.solid(
                    Mat::RedBrick,
                    site.plan([u - 0.19, PORCH[1] - 0.65, u + 0.19, PORCH[1] - 0.001]),
                    FOOT,
                    FLOOR + 0.1,
                );
                m.solid(
                    Mat::RedBrick,
                    site.plan([u - 0.19, PORCH[1] - RUN, u + 0.19, PORCH[1] - 0.651]),
                    FOOT,
                    FLOOR - 0.3,
                );
            }
        }
        m
    }

    /// The bays of the porch that have a rail: those without steps.
    fn railed(&self) -> impl Iterator<Item = [f32; 2]> {
        let at = self.steps;
        POSTS
            .windows(2)
            .map(|w| [w[0], w[1]])
            .filter(move |[a, b]| at < *a || at > *b)
    }

    pub fn tops(&self, site: &Site) -> Vec<(Vec<[f32; 2]>, f32)> {
        vec![
            (site.plan(MAIN), TOP),
            (site.plan([self.lean[0], MAIN[3], WING[1], self.back]), 38.5),
            (site.plan(PORCH), 36.5),
        ]
    }

    pub fn draw(&self, s: &mut Scene, site: &Site) {
        self.front(s, site);
        self.sides(s, site);
        self.porch(s, site);
        self.roofs(s, site);
    }

    fn walls(&self) -> [Ink; 4] {
        [self.boards[0], self.boards[1], TRIM, BRICK]
    }

    fn front(&self, s: &mut Scene, site: &Site) {
        let f = site.facing(MAIN[1]);
        siding(
            s,
            self.walls(),
            f,
            [MAIN[0], MAIN[2]],
            [FLOOR - 0.1, FLOOR, EAVES - 0.35],
        );
        for u in self.upper {
            window(s, &PAINT, f, [u, 0.45], [37.15, 39.2], PANES);
        }
        for &u in self.lower {
            window(s, &PAINT, f, [u, 0.45], [FLOOR + 0.3, 35.0], PANES);
        }
        let u = self.entry;
        slab(s, TRIM, f, [u - 0.62, u + 0.62], [FLOOR, FLOOR + 2.72], [0.0, 0.05]);
        leaf(s, f, [u, 0.46], [FLOOR, FLOOR + 2.05], [self.door, SHADE]);
        panel(
            s,
            M(Mat::Glass),
            f,
            [u - 0.46, u + 0.46],
            [FLOOR + 2.15, FLOOR + 2.58],
            0.056,
        );
    }

    fn sides(&self, s: &mut Scene, site: &Site) {
        let y = [FOOT, FLOOR, EAVES - 0.35];
        let (west, east, back) = (site.right(MAIN[2]), site.left(MAIN[0]), site.behind(MAIN[3]));
        siding(s, self.walls(), east, [-MAIN[3], -MAIN[1]], y);
        siding(s, self.walls(), west, [MAIN[1], MAIN[3]], y);
        siding(s, self.walls(), back, [-MAIN[2], -MAIN[0]], [36.2, 36.3, EAVES - 0.35]);
        for v in [5.0, 9.6] {
            window(s, &PAINT, east, [-v, 0.42], [37.15, 39.2], PANES);
            window(s, &PAINT, west, [v, 0.42], [37.15, 39.2], PANES);
        }
        window(s, &PAINT, east, [-3.8, 0.42], [33.1, 35.1], PANES);
        window(s, &PAINT, east, [-6.9, 0.34], [33.6, 34.9], PANES);
        window(s, &PAINT, west, [4.4, 0.42], [33.1, 35.1], PANES);
        window(s, &PAINT, west, [9.6, 0.42], [33.1, 35.1], PANES);
        // The wing and its lean-to.
        let y = [FOOT, FLOOR + 0.1, 36.3];
        let [lean, from] = self.lean;
        siding(s, self.walls(), site.right(WING[1]), [MAIN[3], self.back], y);
        window(s, &PAINT, site.right(WING[1]), [15.6, 0.4], [33.5, 35.1], PANES);
        let back = site.behind(self.back);
        siding(s, self.walls(), back, [-WING[1], -WING[0]], y);
        window(s, &PAINT, back, [-6.2, 0.4], [33.5, 35.1], PANES);
        let y = [FOOT, FLOOR + 0.1, 35.4];
        siding(s, self.walls(), site.left(lean), [-self.back, -from], y);
        siding(s, self.walls(), back, [-WING[0], -lean], y);
        if lean < -0.5 {
            siding(s, self.walls(), site.facing(from), [lean, MAIN[0]], y);
        }
        window(
            s,
            &PAINT,
            site.left(lean),
            [-(from + self.back) / 2.0, 0.4],
            [33.6, 34.9],
            PANES,
        );
        let ground = map::ground(site.at(3.6, self.back + 0.4));
        slab(
            s,
            TRIM,
            back,
            [-4.15, -3.05],
            [ground - 0.1, ground + 2.15],
            [0.0, 0.055],
        );
        leaf(s, back, [-3.6, 0.45], [ground, ground + 2.05], [self.door, SHADE]);
    }

    fn porch(&self, s: &mut Scene, site: &Site) {
        let [u0, v0, u1, v1] = PORCH;
        let edge = v0 + 0.12;
        for u in POSTS {
            let p = site.at(u, edge);
            site.cuboid(
                s,
                TRIM,
                [u - 0.085, u + 0.085],
                [FLOOR, FLOOR + 0.95],
                [edge - 0.085, edge + 0.085],
            );
            lathe(
                s,
                TRIM,
                [p.x, p.y],
                &[
                    (FLOOR + 0.95, 0.06),
                    (FLOOR + 1.02, 0.09),
                    (FLOOR + 1.1, 0.06),
                    (FLOOR + 1.5, 0.085),
                    (FLOOR + 2.1, 0.055),
                    (FLOOR + 2.16, 0.085),
                    (FLOOR + 2.24, 0.06),
                ],
                8,
                0.0,
            );
            site.cuboid(
                s,
                TRIM,
                [u - 0.08, u + 0.08],
                [FLOOR + 2.24, 35.4],
                [edge - 0.08, edge + 0.08],
            );
        }
        let front = site.facing(edge);
        for w in POSTS.windows(2) {
            fretwork(s, front, [w[0] + 0.08, w[1] - 0.08]);
        }
        fretwork(s, site.right(POSTS[3]), [edge + 0.08, v1]);
        fretwork(s, site.left(POSTS[0]), [-v1, -edge - 0.08]);
        for [a, b] in self.railed() {
            balusters(s, TRIM, site, &[[a + 0.09, edge], [b - 0.09, edge]], FLOOR);
        }
        for u in [POSTS[0], POSTS[3]] {
            balusters(s, TRIM, site, &[[u, edge + 0.09], [u, v1]], FLOOR);
        }
        // The white edge of the floor, the beam and the roof.
        slab(
            s,
            TRIM,
            site.facing(v0),
            [u0, u1],
            [FLOOR - 0.3, FLOOR - 0.02],
            [0.0, 0.03],
        );
        site.cuboid(s, TRIM, [u0 - 0.05, u1 + 0.05], [35.4, 35.58], [v0, v0 + 0.24]);
        site.cuboid(s, TRIM, [u0 - 0.3, u1 + 0.3], [35.58, 35.68], [v0 - 0.3, v1]);
        site.slope(
            s,
            [ROOF, TRIM],
            &[
                [u0 - 0.32, 35.74, v0 - 0.32],
                [u1 + 0.32, 35.74, v0 - 0.32],
                [u1 + 0.32, 36.45, v1],
                [u0 - 0.32, 36.45, v1],
            ],
        );
        if let Some(u) = self.pediment {
            site.gable(
                s,
                [ROOF, TRIM, TRIM],
                [u - 1.35, v0 - 0.4, u + 1.35, v1 - 0.1],
                true,
                [35.75, 36.42],
                0.12,
            );
            let f = site.facing(v0 - 0.29);
            for way in [-1.0, 1.0] {
                bar(s, SHADE, f, [u + way * 0.95, 35.83], [u, 36.24], 0.05, [0.0, 0.03]);
            }
        }
        if !self.cheeks {
            for u in [self.steps - 0.75, self.steps + 0.75] {
                let foot = v0 - RUN;
                iron_rail(s, site, &[[u, map::ground(site.at(u, foot)), foot], [u, FLOOR, v0]]);
            }
        } else {
            let u = self.steps + 0.75;
            iron_rail(s, site, &[[u, FLOOR - 0.3, v0 - RUN + 0.1], [u, FLOOR + 0.1, v0]]);
        }
    }

    fn roofs(&self, s: &mut Scene, site: &Site) {
        let [u0, v0, u1, v1] = MAIN;
        let middle = (u0 + u1) / 2.0;
        site.hip(
            s,
            ROOF,
            [u0 - 0.45, v0 - 0.4, u1 + 0.45, v1 + 0.4],
            [middle - 0.05, 6.0, middle + 0.05, 9.4],
            [EAVES, TOP],
        );
        for (f, across) in [
            (site.facing(v0), [u0, u1]),
            (site.behind(v1), [-u1, -u0]),
            (site.left(u0), [-v1, -v0]),
            (site.right(u1), [v0, v1]),
        ] {
            slab(s, TRIM, f, across, [EAVES - 0.35, EAVES - 0.03], [0.05, 0.38]);
        }
        front_gable(
            s,
            site,
            [ROOF, TRIM, SHINGLE],
            GABLE.0,
            v0 - 0.4,
            4.4,
            [EAVES + 0.03, GABLE.1],
        );
        for [u, v, top] in self.chimneys {
            site.chimney(s, BRICK, [u, v], [0.42, 0.34], [EAVES, top]);
        }
        let back = self.back;
        site.gable(
            s,
            [ROOF, TRIM, self.boards[0]],
            [WING[0] - 0.1, v1, WING[1] + 0.35, back + 0.3],
            true,
            [36.3, 38.4],
            0.3,
        );
        let [lean, from] = self.lean;
        site.slope(
            s,
            [ROOF, TRIM],
            &[
                [lean - 0.25, 35.5, from - 0.2],
                [WING[0] + 0.05, 36.2, from - 0.2],
                [WING[0] + 0.05, 36.2, back + 0.25],
                [lean - 0.25, 35.5, back + 0.25],
            ],
        );
    }
}

/// A small gable that stands on the front slope of a roof, with a moulding along its two edges.
pub fn front_gable(
    s: &mut Scene,
    site: &Site,
    ink: [Ink; 3],
    [a, b]: [f32; 2],
    front: f32,
    back: f32,
    [low, high]: [f32; 2],
) {
    site.gable(s, ink, [a, front, b, back], true, [low, high], 0.2);
    let (f, middle) = (site.facing(front + 0.2), (a + b) / 2.0);
    for (end, way) in [(a, 1.0), (b, -1.0)] {
        bar(
            s,
            ink[1],
            f,
            [end + way * 0.02, low - 0.06],
            [middle, high - 0.1],
            0.2,
            [0.14, 0.2],
        );
        bar(
            s,
            ink[1],
            f,
            [end + way * 0.4, low + 0.06],
            [middle, high - 0.34],
            0.12,
            [0.0, 0.06],
        );
    }
}

/// The cut-out woodwork between two posts: a band of slats with a scroll at each end, and a curved bracket under it.
fn fretwork(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let (low, high) = (34.98, 35.38);
    for y in [low, high - 0.05] {
        slab(s, TRIM, f, [a, b], [y, y + 0.05], [-0.03, 0.03]);
    }
    let end = 0.42f32.min((b - a) * 0.3);
    for (from, way) in [(a, 1.0), (b, -1.0)] {
        let edge = from + way * end;
        slab(
            s,
            TRIM,
            f,
            [edge - 0.03, edge + 0.03],
            [low + 0.05, high - 0.05],
            [-0.025, 0.025],
        );
        // The scroll: two rings and a leaf between them.
        for at in [0.27, 0.73] {
            ring(
                s,
                TRIM,
                f,
                [from + way * end * at, (low + high) / 2.0],
                0.055,
                0.1,
                [-0.015, 0.015],
            );
        }
        bar(
            s,
            TRIM,
            f,
            [from + way * 0.02, low + 0.07],
            [edge, high - 0.07],
            0.03,
            [-0.012, 0.012],
        );
        let mut last = [from, low - 0.42];
        for i in 1..=5 {
            let turn = i as f32 / 5.0 * std::f32::consts::FRAC_PI_2;
            let next = [from + way * 0.46 * (1.0 - turn.cos()), low - 0.42 + 0.4 * turn.sin()];
            bar(s, TRIM, f, last, next, 0.055, [-0.02, 0.02]);
            last = next;
        }
    }
    let (from, to) = (a + end, b - end);
    let count = ((to - from) / 0.13).round().max(1.0) as usize;
    for i in 1..count {
        let u = from + (to - from) * i as f32 / count as f32;
        slab(
            s,
            TRIM,
            f,
            [u - 0.03, u + 0.03],
            [low + 0.05, high - 0.05],
            [-0.015, 0.015],
        );
    }
}

/// Where a wall at the pavement and the sides of a flight of steps up the bank stand, in the block's coordinates.
pub fn world(site: &Site, line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    line.iter().map(|&[u, v]| <[f32; 2]>::from(site.at(u, v))).collect()
}

/// A flight of concrete steps up the bank from `[v, height]` to `[v, height]`, between low side walls.
pub fn climb(m: &mut Model, site: &Site, u: f32, wide: f32, [from, to]: [[f32; 2]; 2], mat: Mat) {
    let at = |v: f32| -> Vec2 { site.at(u, v) };
    steps(m, at(from[0]), at(to[0]), wide, [from[1], to[1]], mat);
    super::super::super::house::sides(m, at(from[0]), at(to[0]), wide + 0.22, 0.22, [from[1], to[1]]);
    let pieces = 5;
    for side in [-1.0, 1.0] {
        let middle = u + side * (wide / 2.0 + 0.11);
        for i in 0..pieces {
            let part = |i: usize| i as f32 / pieces as f32;
            let v = |i: usize| from[0] + (to[0] - from[0]) * part(i);
            let top = from[1] + (to[1] - from[1]) * part(i + 1) + 0.12;
            m.solid(
                mat,
                site.plan([middle - 0.11, v(i), middle + 0.11, v(i + 1)]),
                from[1] - 0.8,
                top,
            );
        }
    }
}
