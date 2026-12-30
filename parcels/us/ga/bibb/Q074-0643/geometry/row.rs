//! The townhouses at 801 to 821 Poplar Street, which all have the same parts.

use glam::Vec3;

use super::super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
pub use crate::city::world::{house::Site, kit::Model};
use crate::city::{world::outdoors, *};

pub enum Kind {
    Gable,
    Dormer,
}

pub struct Unit {
    pub site: Site,
    pub wide: f32,
    pub floor: f32,
    /// The ground at the front and at the back.
    pub ground: [f32; 2],
    pub kind: Kind,
    pub door: Ink,
    /// Whether the western and the eastern wall are to be seen.
    pub ends: [bool; 2],
    /// Boards over the yard below, before the front.
    pub deck: bool,
    /// A wall of concrete beside the steps.
    pub wall: bool,
    pub side_bay: bool,
    pub number: &'static str,
}

pub const GREEN: Ink = C(0x10493b);
pub const GREY: Ink = C(0xa3a3ad);
const WHITE: Ink = C(0xe4e6e6);
const LINE: Ink = C(0xbfc4c8);
const TRIM: Ink = C(0xf4f5f5);
const TAN: Ink = C(0xae9566);
const PANE: Ink = C(0x4c5a66);
const DARK: Ink = C(0x39414b);
const SHINGLE: [Ink; 2] = [C(0x2c3038), C(0xb9b6ac)];
const METAL: [Ink; 2] = [C(0x4b4544), C(0x3a3534)];
const BASE: Ink = C(0xc9b5a8);

/// How deep the house is, where its ridge is, and the height of eaves and ridge above the floor.
const DEEP: f32 = 10.1;
const RIDGE: f32 = DEEP / 2.0;
const EAVE: f32 = 5.45;
const PEAK: f32 = 10.4;
const PITCH: f32 = (PEAK - EAVE) / RIDGE;
/// The ridge of the gable and of the dormer.
const SMALL: f32 = 8.0;
/// How far the bay stands out.
const BAY: f32 = 0.65;
/// The door's middle, from the eastern edge, and the steps: half their width, the landing and all.
const DOOR: f32 = 0.85;
const STEPS: [f32; 3] = [0.56, 1.0, 2.4];

/// The model of one house: `UNIT` is a static with its sizes, and `MODEL` one with what is walked on.
macro_rules! detail {
    ($unit:ident, $model:ident, $at:expr) => {
        Detail {
            at: $at,
            open_ground: false,
            cellars: Vec::new,
            doors: Vec::new,
            tops: || $unit.tops(),
            contents: |s| {
                $model.draw(s);
                $unit.draw(s);
            },
            ground: |_, _| {},
        }
    };
}
pub(crate) use detail;

/// A window with two sashes, flat on a wall.
fn sash(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.07, u + half + 0.07],
        [low - 0.14, high + 0.07],
        [0.0, 0.035],
    );
    slab(s, TAN, f, [u - half, u + half], [low, high], [0.0, 0.05]);
    let middle = (low + high) / 2.0;
    for y in [[low + 0.05, middle - 0.03], [middle + 0.03, high - 0.05]] {
        slab(s, PANE, f, [u - half + 0.05, u + half - 0.05], y, [0.0, 0.056]);
    }
}

/// White boards between `a` and `b`; `narrow` gives the ends of the wall at a height.
fn boards(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], narrow: impl Fn(f32) -> [f32; 2]) {
    let mut y = low + 0.18;
    while y < high - 0.05 {
        let [c, d] = narrow(y);
        let (c, d) = (c.max(a), d.min(b));
        if d - c > 0.1 {
            panel(s, LINE, f, [c, d], [y - 0.014, y + 0.014], 0.004);
        }
        y += 0.19;
    }
}

impl Unit {
    pub fn tops(&self) -> Vec<(Vec<[f32; 2]>, f32)> {
        vec![(self.site.plan([0.0, -0.3, self.wide, DEEP + 0.3]), self.floor + PEAK)]
    }

    /// The bay at the front, as `[near, far]` halves of its width round its middle.
    fn bay(&self) -> (f32, [f32; 2]) {
        match self.kind {
            Kind::Gable => (2.75, [1.15, 0.6]),
            Kind::Dormer => (2.6, [1.5, 1.5]),
        }
    }

    /// The top of the concrete wall beside the steps.
    fn coping(&self, v: f32) -> f32 {
        self.floor - 0.05 + (v + 1.0).min(0.0) * 0.16
    }

    pub fn model(&self) -> Model {
        let mut m = Model::default();
        let (a, b) = (self.wide - DOOR - STEPS[0], self.wide - DOOR + STEPS[0]);
        let mat = if self.wall { Mat::Concrete } else { Mat::Slate };
        let head = self.floor - 0.03;
        let count = 6;
        let rise = (head - self.ground[0]) / count as f32;
        m.floor(self.site.plan([a, -STEPS[1], b, 0.0]), head, 1.6, mat, mat);
        let tread = (STEPS[2] - STEPS[1]) / (count - 1) as f32;
        for i in 1..count {
            let v = -STEPS[1] - tread * i as f32;
            m.floor(
                self.site.plan([a, v, b, v + tread]),
                head - rise * i as f32,
                1.4,
                mat,
                mat,
            );
        }
        let iron = if self.wall { Mat::Metal } else { Mat::Green };
        for u in [a, b] {
            outdoors::handrail(
                &mut m,
                self.site.at(u, -STEPS[2] + 0.1),
                self.site.at(u, -STEPS[1]),
                [self.ground[0] + rise, head],
                iron,
            );
        }
        if self.deck {
            m.floor(
                self.site.plan([0.0, -2.05, a, 0.0]),
                self.ground[0],
                0.12,
                Mat::Slate,
                Mat::Slate,
            );
            m.floor(
                self.site.plan([b, -2.05, self.wide, 0.0]),
                self.ground[0],
                0.12,
                Mat::Slate,
                Mat::Slate,
            );
        }
        m
    }

    pub fn draw(&self, s: &mut Scene) {
        self.front(s);
        self.sides(s);
        self.back(s);
        self.roof(s);
    }

    fn front(&self, s: &mut Scene) {
        let (site, y, wide) = (&self.site, self.floor, self.wide);
        let f = site.facing(0.0);
        let low = y - 0.3;
        slab(s, BASE, f, [0.0, wide], [self.ground[1] - 0.5, low], [-0.3, -0.03]);
        slab(s, WHITE, f, [0.0, wide], [low, y + EAVE], [-0.3, 0.0]);
        let edge = wide - DOOR;
        boards(s, f, [0.0, edge - 0.6], [low, y + EAVE], |_| [0.0, wide]);
        boards(s, f, [edge - 0.6, wide], [y + 3.5, y + EAVE], |_| [0.0, wide]);
        for u in [0.07, wide - 0.07] {
            slab(s, TRIM, f, [u - 0.07, u + 0.07], [low, y + EAVE], [0.0, 0.03]);
        }
        self.entrance(s, f, edge);
        // The bay.
        let (u, [near, far]) = self.bay();
        let top = y + if matches!(self.kind, Kind::Gable) {
            4.95
        } else {
            EAVE - 0.55
        };
        let corners = [[u - near, 0.0], [u - far, -BAY], [u + far, -BAY], [u + near, 0.0]].map(|[u, v]| site.at(u, v));
        let rows = [[y + 0.55, y + 1.95], [y + 3.1, y + 4.45]];
        for i in 0..3 {
            let (a, b) = (corners[i], corners[i + 1]);
            let long = a.distance(b);
            let along = (b - a) / long;
            let g = Face::new(
                Vec3::new((a.x + b.x) / 2.0, 0.0, (a.y + b.y) / 2.0),
                Vec3::new(-along.y, 0.0, along.x),
            );
            slab(s, WHITE, g, [-long / 2.0, long / 2.0], [low, top], [-0.05, 0.0]);
            boards(s, g, [-long / 2.0, long / 2.0], [low, top], |_| [-9.0, 9.0]);
            for u in [-long / 2.0 + 0.05, long / 2.0 - 0.05] {
                slab(s, TRIM, g, [u - 0.05, u + 0.05], [low, top], [0.0, 0.02]);
            }
            for row in rows {
                if long > 2.0 {
                    for u in [-0.62, 0.0, 0.62] {
                        sash(s, g, u, 0.25, row);
                    }
                } else if long > 0.7 {
                    sash(s, g, 0.0, 0.26, row);
                }
            }
        }
        let under: Vec<_> = corners.iter().map(|p| Vec3::new(p.x, low, p.y)).collect();
        sheet3(s, TRIM, &under, under[0] - Vec3::Y * 50.0);
        if matches!(self.kind, Kind::Gable) {
            // Its roof of metal, up to the wall.
            let foot = [
                [u - near - 0.12, 0.0],
                [u - far - 0.08, -BAY - 0.12],
                [u + far + 0.08, -BAY - 0.12],
                [u + near + 0.12, 0.0],
            ];
            let ridge = [[u - 0.55, 0.0], [u - 0.45, -0.12], [u + 0.45, -0.12], [u + 0.55, 0.0]];
            for i in 0..3 {
                site.slope(
                    s,
                    METAL,
                    &[
                        [foot[i][0], top, foot[i][1]],
                        [foot[i + 1][0], top, foot[i + 1][1]],
                        [ridge[i + 1][0], top + 0.62, ridge[i + 1][1]],
                        [ridge[i][0], top + 0.62, ridge[i][1]],
                    ],
                );
            }
            slab(
                s,
                TRIM,
                f,
                [u - far - 0.08, u + far + 0.08],
                [top - 0.12, top],
                [BAY, BAY + 0.1],
            );
        }
    }

    fn entrance(&self, s: &mut Scene, f: Face, u: f32) {
        let y = self.floor;
        slab(s, TRIM, f, [u - 0.58, u + 0.58], [y - 0.02, y + 2.75], [0.0, 0.04]);
        slab(s, self.door, f, [u - 0.45, u + 0.45], [y, y + 2.05], [0.0, 0.055]);
        slab(
            s,
            if self.wall { DARK } else { self.door },
            f,
            [u - 0.45, u + 0.45],
            [y + 2.22, y + 2.65],
            [0.0, 0.055],
        );
        slab(
            s,
            C(0xb9a25c),
            f,
            [u - 0.39, u - 0.33],
            [y + 0.95, y + 1.05],
            [0.055, 0.1],
        );
        if !self.number.is_empty() {
            s.letters(
                Mat::Charcoal,
                self.number,
                f.p(u, y + 2.135, 0.045),
                f.right,
                f.out,
                0.016,
            );
        }
        // A small roof of metal on two brackets.
        let (low, high) = (y + 2.85, y + 3.55);
        self.site.slope(
            s,
            METAL,
            &[
                [u - 0.7, high, -0.02],
                [u + 0.7, high, -0.02],
                [u + 0.7, low, -0.85],
                [u - 0.7, low, -0.85],
            ],
        );
        slab(s, TRIM, f, [u - 0.7, u + 0.7], [low - 0.14, low - 0.03], [0.76, 0.84]);
        for k in 0..=4 {
            let x = u - 0.68 + 0.34 * k as f32;
            self.site.slope(
                s,
                METAL,
                &[
                    [x - 0.015, high + 0.03, -0.02],
                    [x + 0.015, high + 0.03, -0.02],
                    [x + 0.015, low + 0.03, -0.85],
                    [x - 0.015, low + 0.03, -0.85],
                ],
            );
        }
        for x in [u - 0.6, u + 0.6] {
            let side = self.site.right(x);
            bar(s, TRIM, side, [0.0, low - 0.4], [-0.72, low - 0.1], 0.08, [-0.04, 0.04]);
            for (own, way) in [(self.site.right(u + 0.69), -1.0), (self.site.left(u - 0.69), 1.0)] {
                poly(
                    s,
                    TRIM,
                    own,
                    &[
                        [0.0, low - 0.1],
                        [0.84 * way, low - 0.1],
                        [0.84 * way, low - 0.02],
                        [0.0, high - 0.06],
                    ],
                    0.0,
                );
            }
        }
        // The lamp beside the door.
        let x = u - 0.95;
        slab(
            s,
            C(0x22231f),
            f,
            [x - 0.05, x + 0.05],
            [y + 1.55, y + 1.8],
            [0.0, 0.05],
        );
        slab(
            s,
            M(Mat::SignGlow),
            f,
            [x - 0.06, x + 0.06],
            [y + 1.62, y + 1.82],
            [0.06, 0.17],
        );
        slab(
            s,
            C(0x22231f),
            f,
            [x - 0.08, x + 0.08],
            [y + 1.82, y + 1.88],
            [0.04, 0.19],
        );
    }

    fn sides(&self, s: &mut Scene) {
        let y = self.floor;
        for (own, west, seen) in [
            (self.site.left(0.0), true, self.ends[0]),
            (self.site.right(self.wide), false, self.ends[1]),
        ] {
            if !seen {
                continue;
            }
            let at = |v: f32| if west { -v } else { v };
            let span = if west { [-DEEP, 0.0] } else { [0.0, DEEP] };
            slab(
                s,
                BASE,
                own,
                [span[0] + 0.004, span[1] - 0.004],
                [self.ground[1] - 0.5, y - 0.3],
                [-0.3, -0.03],
            );
            slab(s, WHITE, own, span, [y - 0.3, y + EAVE], [-0.3, 0.0]);
            prism(
                s,
                WHITE,
                own,
                &[[at(0.0), y + EAVE], [at(DEEP), y + EAVE], [at(RIDGE), y + PEAK]],
                [-0.3, 0.0],
            );
            boards(s, own, span, [y - 0.3, y + PEAK], |h| {
                let cut = ((h - y - EAVE) / PITCH).max(0.0);
                if west { [-DEEP + cut, -cut] } else { [cut, DEEP - cut] }
            });
            // Barge boards.
            for v in [0.0, DEEP] {
                bar(
                    s,
                    TRIM,
                    own,
                    [at(v), y + EAVE - 0.05],
                    [at(RIDGE), y + PEAK - 0.07],
                    0.16,
                    [0.0, 0.05],
                );
            }
            for v in [0.07, DEEP - 0.07] {
                slab(
                    s,
                    TRIM,
                    own,
                    [at(v) - 0.07, at(v) + 0.07],
                    [y - 0.3, y + EAVE - 0.1],
                    [0.0, 0.03],
                );
            }
        }
        if self.side_bay {
            let u = self.wide;
            let plan = [[u, 3.7], [u + 0.6, 4.15], [u + 0.6, 5.05], [u, 5.5]];
            let top = y + 4.95;
            for i in 0..3 {
                let (a, b) = (
                    self.site.at(plan[i][0], plan[i][1]),
                    self.site.at(plan[i + 1][0], plan[i + 1][1]),
                );
                let long = a.distance(b);
                let along = (b - a) / long;
                let g = Face::new(
                    Vec3::new((a.x + b.x) / 2.0, 0.0, (a.y + b.y) / 2.0),
                    Vec3::new(-along.y, 0.0, along.x),
                );
                slab(s, WHITE, g, [-long / 2.0, long / 2.0], [y - 0.3, top], [-0.05, 0.0]);
                boards(s, g, [-long / 2.0, long / 2.0], [y - 0.3, top], |_| [-9.0, 9.0]);
                for row in [[y + 0.55, y + 1.95], [y + 3.1, y + 4.45]] {
                    sash(s, g, 0.0, 0.22, row);
                }
                let (c, d) = (plan[i], plan[i + 1]);
                self.site
                    .slope(s, METAL, &[[c[0], top, c[1]], [d[0], top, d[1]], [u, top + 0.55, 4.6]]);
            }
            let under: Vec<_> = plan.iter().map(|&[u, v]| self.site.p3(u, y - 0.3, v)).collect();
            sheet3(s, TRIM, &under, under[0] - Vec3::Y * 50.0);
        }
        if self.wall {
            // The wall that holds the lawn, and its rail.
            let own = self.site.right(self.wide);
            let line = [
                [-0.02, self.coping(0.0)],
                [-1.0, self.coping(-1.0)],
                [-8.3, self.coping(-8.3)],
            ];
            let mut points = line.to_vec();
            points.extend([[-8.3, 15.5], [-0.02, 15.5]]);
            prism(s, C(0xa7a59c), own, &points, [-0.2, 0.0]);
            prism(
                s,
                C(0xa7a59c),
                self.site.left(self.wide - 0.2),
                &points.iter().map(|[v, y]| [-v, *y]).collect::<Vec<_>>(),
                [-0.001, 0.0],
            );
            for w in line.windows(2) {
                bar(
                    s,
                    C(0x8d8066),
                    own,
                    [w[0][0], w[0][1] + 0.86],
                    [w[1][0], w[1][1] + 0.86],
                    0.05,
                    [-0.13, -0.08],
                );
                bar(
                    s,
                    C(0x8d8066),
                    own,
                    [w[0][0], w[0][1] + 0.1],
                    [w[1][0], w[1][1] + 0.1],
                    0.04,
                    [-0.125, -0.085],
                );
            }
            for i in 0..56 {
                let v = -0.1 - 0.147 * i as f32;
                slab(
                    s,
                    C(0x8d8066),
                    own,
                    [v - 0.01, v + 0.01],
                    [self.coping(v), self.coping(v) + 0.86],
                    [-0.115, -0.095],
                );
            }
        }
    }

    fn back(&self, s: &mut Scene) {
        let (site, y, wide) = (&self.site, self.floor, self.wide);
        let f = site.behind(DEEP);
        let at = |u: f32| -u;
        slab(s, WHITE, f, [-wide, 0.0], [self.ground[1] - 0.5, y + EAVE], [-0.3, 0.0]);
        boards(s, f, [-wide, 0.0], [self.ground[1] + 0.2, y + EAVE], |_| [-9.0, 9.0]);
        for u in [0.07, wide - 0.07] {
            slab(
                s,
                TRIM,
                f,
                [at(u) - 0.07, at(u) + 0.07],
                [self.ground[1] - 0.5, y + EAVE],
                [0.0, 0.03],
            );
        }
        for u in [1.3, 4.2] {
            for x in [-0.32, 0.32] {
                sash(s, f, at(u) + x, 0.27, [y + 3.1, y + 4.45]);
            }
        }
        sash(s, f, at(1.2), 0.4, [y + 0.6, y + 1.95]);
        slab(s, TRIM, f, [at(4.1) - 0.98, at(4.1) + 0.98], [y, y + 2.15], [0.0, 0.03]);
        for x in [-0.45, 0.45] {
            slab(
                s,
                DARK,
                f,
                [at(4.1) + x - 0.4, at(4.1) + x + 0.4],
                [y + 0.08, y + 2.05],
                [0.0, 0.045],
            );
        }
        slab(
            s,
            TRIM,
            f,
            [at(4.1) - 0.52, at(4.1) + 0.52],
            [self.ground[1], self.ground[1] + 2.15],
            [0.0, 0.03],
        );
        slab(
            s,
            self.door,
            f,
            [at(4.1) - 0.43, at(4.1) + 0.43],
            [self.ground[1], self.ground[1] + 2.05],
            [0.0, 0.045],
        );
        // The porch of wood on posts.
        let wood = C(0x8b7a63);
        let (a, b, out) = (wide - 3.7, wide - 0.1, DEEP + 1.5);
        site.cuboid(s, wood, [a, b], [y - 0.3, y - 0.08], [DEEP + 0.002, out]);
        for u in [a + 0.07, b - 0.07] {
            site.cuboid(
                s,
                wood,
                [u - 0.06, u + 0.06],
                [self.ground[1] - 0.6, y + 0.95],
                [out - 0.13, out - 0.01],
            );
        }
        for h in [0.1, 0.86] {
            site.cuboid(s, wood, [a, b], [y + h, y + h + 0.07], [out - 0.1, out - 0.04]);
            for u in [a + 0.03, b - 0.03] {
                site.cuboid(
                    s,
                    wood,
                    [u - 0.03, u + 0.03],
                    [y + h, y + h + 0.07],
                    [DEEP + 0.01, out - 0.1],
                );
            }
        }
        let count = 26;
        for i in 1..count {
            let u = a + (b - a) * i as f32 / count as f32;
            site.cuboid(
                s,
                wood,
                [u - 0.018, u + 0.018],
                [y - 0.08, y + 0.86],
                [out - 0.09, out - 0.055],
            );
        }
    }

    fn roof(&self, s: &mut Scene) {
        let (site, y, wide) = (&self.site, self.floor, self.wide);
        let height = |v: f32| y + EAVE + PITCH * v;
        let over = 0.35;
        let (u0, u1) = (
            if self.ends[0] { -0.12 } else { 0.0 },
            if self.ends[1] { wide + 0.12 } else { wide },
        );
        // The side to the back.
        site.slope(
            s,
            SHINGLE,
            &[
                [u0, y + PEAK, RIDGE],
                [u1, y + PEAK, RIDGE],
                [u1, y + EAVE - over * PITCH, DEEP + over],
                [u0, y + EAVE - over * PITCH, DEEP + over],
            ],
        );
        let back = site.behind(DEEP + over);
        slab(
            s,
            TRIM,
            back,
            [-u1, -u0],
            [y + EAVE - over * PITCH - 0.16, y + EAVE - over * PITCH - 0.01],
            [-0.05, 0.04],
        );
        let f = site.facing(0.0);
        let front = |s: &mut Scene, [a, b]: [f32; 2], out: f32| {
            site.slope(
                s,
                SHINGLE,
                &[
                    [a, height(-out), -out],
                    [b, height(-out), -out],
                    [b, y + PEAK, RIDGE],
                    [a, y + PEAK, RIDGE],
                ],
            );
        };
        match self.kind {
            Kind::Gable => {
                front(s, [u0, u1], 0.0);
                let c = wide / 2.0;
                let deep = (SMALL - EAVE) / PITCH;
                let out = 0.45;
                let drop = 0.3;
                for (edge, way) in [(u0, -1.0), (u1, 1.0)] {
                    let slope = (SMALL - EAVE) / (wide / 2.0);
                    let low = y + EAVE - slope * ((edge - c).abs() - wide / 2.0);
                    site.slope(
                        s,
                        SHINGLE,
                        &[
                            [c, y + SMALL, -out],
                            [c, y + SMALL, deep],
                            [edge, low, 0.0],
                            [edge, low, -out],
                        ],
                    );
                    // The wide white board along its edge, and the foot of it.
                    bar(
                        s,
                        TRIM,
                        f,
                        [c, y + SMALL - drop / 2.0],
                        [edge, low - drop / 2.0],
                        drop,
                        [out - 0.05, out - 0.005],
                    );
                    let foot = [edge.min(edge - way * 0.75), edge.max(edge - way * 0.75)];
                    slab(s, TRIM, f, foot, [low - 0.32, low - 0.1], [0.0, out - 0.05]);
                }
                let slope = (SMALL - EAVE) / (wide / 2.0);
                prism(
                    s,
                    WHITE,
                    f,
                    &[[0.0, y + EAVE], [wide, y + EAVE], [c, y + SMALL]],
                    [-0.3, 0.0],
                );
                boards(s, f, [0.0, wide], [y + EAVE, y + SMALL], |h| {
                    let half = (y + SMALL - h) / slope;
                    [c - half, c + half]
                });
                // The windows in it: two sashes, a dark corner at each side and a point over them.
                let low = y + EAVE + 0.35;
                for x in [-0.4, 0.4] {
                    sash(s, f, c + x, 0.32, [low, low + 0.95]);
                }
                for way in [-1.0, 1.0] {
                    let far = (y + SMALL - low) / slope - 0.55;
                    poly(
                        s,
                        DARK,
                        f,
                        &[
                            [c + way * 0.86, low],
                            [c + way * far, low],
                            [c + way * 0.86, low + (far - 0.86) * slope],
                        ],
                        0.03,
                    );
                    poly(
                        s,
                        DARK,
                        f,
                        &[
                            [c + way * 0.04, low + 1.12],
                            [c + way * 0.5, low + 1.12],
                            [c + way * 0.04, low + 1.12 + 0.46 * slope],
                        ],
                        0.03,
                    );
                }
            }
            Kind::Dormer => {
                let (u, [half, _]) = self.bay();
                let (a, b) = (u - half - 0.12, u + half + 0.12);
                front(s, [u0, a], over);
                front(s, [b, u1], over);
                front(s, [a, b], BAY + 0.2);
                for ([p, q], out) in [([u0, a], over), ([a, b], BAY + 0.2), ([b, u1], over)] {
                    slab(
                        s,
                        TRIM,
                        f,
                        [p, q],
                        [height(-out) - 0.16, height(-out) - 0.01],
                        [out - 0.04, out + 0.05],
                    );
                }
                self.dormer(s, f, u, 0.15, false);
            }
        }
        self.dormer(s, site.behind(DEEP), wide / 2.0 + 0.4, 0.4, true);
        // The chimney.
        let (u, v) = (0.8, 2.1);
        site.cuboid(
            s,
            WHITE,
            [u - 0.42, u + 0.42],
            [height(v) - 0.7, y + PEAK + 0.25],
            [v - 0.42, v + 0.42],
        );
        let mut h = height(v) + 0.5;
        while h < y + PEAK + 0.2 {
            site.cuboid(
                s,
                LINE,
                [u - 0.425, u + 0.425],
                [h - 0.012, h + 0.012],
                [v - 0.425, v + 0.425],
            );
            h += 0.19;
        }
        site.cuboid(
            s,
            C(0x2a2a2b),
            [u - 0.34, u + 0.34],
            [y + PEAK + 0.25, y + PEAK + 0.4],
            [v - 0.34, v + 0.34],
        );
        site.cuboid(
            s,
            C(0x2a2a2b),
            [u - 0.25, u + 0.25],
            [y + PEAK + 0.46, y + PEAK + 0.54],
            [v - 0.25, v + 0.25],
        );
        site.cuboid(
            s,
            C(0x2a2a2b),
            [u - 0.1, u + 0.1],
            [y + PEAK + 0.4, y + PEAK + 0.46],
            [v - 0.1, v + 0.1],
        );
    }

    /// A dormer with a gable of its own, whose face stands `v` behind that wall.
    fn dormer(&self, s: &mut Scene, f: Face, u: f32, v: f32, back: bool) {
        let (site, y) = (&self.site, self.floor);
        let own = if back { -u } else { u };
        let at = |v: f32| if back { DEEP - v } else { v };
        let (half, eave, ridge) = (0.85, y + SMALL - 0.95, y + SMALL);
        let foot = y + EAVE + PITCH * v - 0.1;
        prism(
            s,
            WHITE,
            f,
            &[
                [own - half, foot],
                [own + half, foot],
                [own + half, eave],
                [own, ridge - 0.05],
                [own - half, eave],
            ],
            [-v - 0.1, -v],
        );
        for way in [-1.0, 1.0] {
            let x = u + way * half;
            let deep = (eave - y - EAVE) / PITCH;
            let side = [
                site.p3(x, foot, at(v)),
                site.p3(x, eave, at(v)),
                site.p3(x, eave, at(deep)),
            ];
            sheet3(
                s,
                WHITE,
                &side,
                side[0] + (site.p3(x, foot, at(v)) - site.p3(u, foot, at(v))) * 40.0,
            );
            let out = half + 0.32;
            let low = ridge - (ridge - eave) / half * out;
            let paint = if back { METAL } else { SHINGLE };
            let (far, near) = ((SMALL - EAVE) / PITCH, v - 0.35);
            site.slope(
                s,
                paint,
                &[
                    [u, ridge, at(near)],
                    [u, ridge, at(far)],
                    [u + way * out, low, at((low - y - EAVE) / PITCH)],
                    [u + way * out, low, at(near)],
                ],
            );
            bar(
                s,
                TRIM,
                f,
                [own, ridge - 0.1],
                [own + way * out, low - 0.1],
                0.18,
                [-near - 0.05, -near - 0.005],
            );
        }
        for x in [-0.33, 0.33] {
            let g = Face {
                at: f.at - f.out * v,
                ..f
            };
            sash(s, g, own + x, 0.27, [foot + 0.35, eave - 0.05]);
            let way = x.signum();
            poly(
                s,
                DARK,
                g,
                &[
                    [own + way * 0.03, eave + 0.1],
                    [own + way * 0.5, eave + 0.1],
                    [own + way * 0.03, eave + 0.6],
                ],
                0.03,
            );
        }
    }
}
