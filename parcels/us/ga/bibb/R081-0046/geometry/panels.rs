//! The outer walls of the Lofts' buildings. One list of runs, with their windows, gives the walls, the panels on them
//! and the glass. Any `site` will do, for each building has its own.

use super::*;

const BROWN: Ink = C(0x7d4a2e);
const WHITE: Ink = C(0xdedcd4);
const FRAME: Ink = C(0xe6e6e2);

#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    West,
    East,
    North,
    South,
}

/// What covers a wall.
#[derive(Clone, Copy, PartialEq)]
pub enum Skin {
    Brick,
    Wood,
    Blue,
    White,
    /// Old red brick.
    Red,
    /// Painted brick, in any colour.
    Paint(u32),
}

impl Skin {
    fn ink(self) -> Ink {
        match self {
            Skin::Brick => M(Mat::TanBrick),
            Skin::Wood => BROWN,
            Skin::Blue => C(0x46536a),
            Skin::White => WHITE,
            Skin::Red => M(Mat::RedBrick),
            Skin::Paint(rgb) => C(rgb),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Pane {
    /// A wide pane beside a narrow one that opens.
    Pair,
    /// One narrow sash.
    Slim,
    /// Glass to the floor behind a balcony's rail.
    Balcony,
    /// A shop window: how many panes across.
    Shop(usize),
    /// Nothing but a frame, for doors are hung in it.
    Doors,
}

pub struct Hole {
    pub at: [f32; 2],
    pub y: [f32; 2],
    pub pane: Pane,
}

pub struct Run {
    pub way: Way,
    /// Where its outer face is, and from and to along it.
    pub face: f32,
    pub span: [f32; 2],
    pub y: [f32; 2],
    pub skin: Skin,
    pub holes: Vec<Hole>,
}

/// A window over a floor, by its middle and half its width.
pub fn window(middle: f32, half: f32, floor: f32, pane: Pane) -> Hole {
    let y = if pane == Pane::Balcony {
        [0.04, 2.15]
    } else {
        [0.8, 2.5]
    };
    Hole {
        at: [middle - half, middle + half],
        y: y.map(|h| floor + h),
        pane,
    }
}

impl Run {
    /// Which way is out: along `u` or `v`, and its sign.
    fn out(&self) -> f32 {
        if matches!(self.way, Way::West | Way::North) {
            -1.0
        } else {
            1.0
        }
    }

    /// A box on it: from and to along it, and between two distances out from its face.
    pub fn plan(&self, [a, b]: [f32; 2], [d0, d1]: [f32; 2]) -> [f32; 4] {
        let (p, q) = (self.face + self.out() * d0, self.face + self.out() * d1);
        let (p, q) = (p.min(q), p.max(q));
        if matches!(self.way, Way::West | Way::East) {
            [a, p, b, q]
        } else {
            [p, a, q, b]
        }
    }

    pub fn cuboid(&self, site: &Site, s: &mut Scene, paint: Ink, along: [f32; 2], y: [f32; 2], d: [f32; 2]) {
        let [u0, v0, u1, v1] = self.plan(along, d);
        site.cuboid(s, paint, [u0, u1], y, [v0, v1]);
    }

    /// What is left of it round its holes: from and to along it, and in height.
    fn pieces(&self, [low, high]: [f32; 2]) -> Vec<([f32; 2], [f32; 2])> {
        let mut cuts: Vec<f32> = self.holes.iter().flat_map(|h| h.at).chain(self.span).collect();
        cuts.sort_by(f32::total_cmp);
        let mut all = Vec::new();
        for pair in cuts.windows(2).filter(|p| p[1] - p[0] > 0.005) {
            let middle = (pair[0] + pair[1]) / 2.0;
            let mut gaps: Vec<[f32; 2]> = self
                .holes
                .iter()
                .filter(|h| middle > h.at[0] && middle < h.at[1])
                .map(|h| h.y)
                .collect();
            gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let mut from = low;
            for [foot, top] in gaps.into_iter().chain([[high, high]]) {
                if foot.min(high) - from > 0.01 {
                    all.push(([pair[0], pair[1]], [from, foot.min(high)]));
                }
                from = from.max(top);
            }
        }
        all
    }
}

/// The walls themselves, and what stops people at the glass. `shy` is where the walls between the bays are, in front
/// and at the back.
pub fn build(site: &Site, m: &mut Model, runs: &[Run], shy: [f32; 2]) {
    for run in runs {
        let long = matches!(run.way, Way::West | Way::East);
        let middle = run.face - run.out() * THICK / 2.0;
        // The walls across stop at the inner faces of those along the building.
        let [a, b] = if long {
            run.span
        } else {
            [
                run.span[0] + THICK,
                run.span[1] + if run.span[1] == shy[0] { THICK } else { -THICK },
            ]
        };
        // At the back a side of a bay goes in to meet the wall beside it.
        let a = if !long && run.span[0] == shy[1] {
            shy[1] - THICK
        } else {
            a
        };
        let holes: Vec<_> = run
            .holes
            .iter()
            .map(|h| [h.at[0] - a, h.at[1] - a, h.y[0], h.y[1]])
            .collect();
        let [p, q] = if long {
            [site.at(a, middle), site.at(b, middle)]
        } else {
            [site.at(middle, a), site.at(middle, b)]
        };
        m.wall(Mat::Trim, p, q, THICK, run.y[0], run.y[1], &holes);
        for h in run.holes.iter().filter(|h| h.pane != Pane::Doors) {
            m.solid(
                Mat::ClearGlass,
                site.plan(run.plan([h.at[0] + 0.03, h.at[1] - 0.03], [-0.11, -0.09])),
                h.y[0] + 0.03,
                h.y[1] - 0.03,
            );
        }
    }
}

/// The panels and the windows. `base` is the top of the brick.
pub fn draw(site: &Site, s: &mut Scene, runs: &[Run], base: f32) {
    for run in runs {
        skin(site, s, run);
        for h in &run.holes {
            glazing(site, s, run, h);
        }
    }
    white_strips(site, s, runs, base);
}

/// The panels, boards or bricks on a run, with their joints.
fn skin(site: &Site, s: &mut Scene, run: &Run) {
    let y = [run.y[0], run.y[1]];
    let end = 0.05;
    for ([a, b], [p, q]) in run.pieces(y) {
        run.cuboid(site, s, run.skin.ink(), [a, b], [p, q], [0.0, end]);
    }
    if run.skin == Skin::Wood {
        let count = ((y[1] - y[0]) / 0.2) as usize;
        for i in 1..count {
            let h = y[0] + 0.2 * i as f32;
            for [a, b] in clear(run, h) {
                run.cuboid(site, s, C(0x5f3721), [a, b], [h - 0.008, h + 0.008], [end, end + 0.004]);
            }
        }
    } else if run.skin == Skin::Blue {
        let line = C(0x8e98a8);
        for h in [y[0] + 0.02, y[0] + 1.0, y[1] - 0.7] {
            for [a, b] in clear(run, h) {
                run.cuboid(site, s, line, [a, b], [h - 0.01, h + 0.01], [end, end + 0.005]);
            }
        }
        let count = ((run.span[1] - run.span[0]) / 1.15).round().max(1.0) as usize;
        for i in 1..count {
            let u = run.span[0] + (run.span[1] - run.span[0]) * i as f32 / count as f32;
            if run.holes.iter().all(|h| u < h.at[0] - 0.1 || u > h.at[1] + 0.1) {
                run.cuboid(site, s, line, [u - 0.01, u + 0.01], y, [end, end + 0.006]);
            }
        }
    }
}

/// The parts of a run that no hole takes at one height.
fn clear(run: &Run, y: f32) -> Vec<[f32; 2]> {
    let mut all = Vec::new();
    let mut from = run.span[0];
    for h in run.holes.iter().filter(|h| y > h.y[0] - 0.09 && y < h.y[1] + 0.09) {
        all.push([from, h.at[0] - 0.08]);
        from = h.at[1] + 0.08;
    }
    all.push([from, run.span[1]]);
    all
}

fn glazing(site: &Site, s: &mut Scene, run: &Run, h: &Hole) {
    let ([a, b], [low, high]) = (h.at, h.y);
    let shop = matches!(h.pane, Pane::Shop(_) | Pane::Doors);
    let (paint, w) = if shop { (C(0xb9bdc0), 0.05) } else { (FRAME, 0.07) };
    let d = [-0.16, if shop { -0.04 } else { 0.075 }];
    for u in [[a, a + w], [b - w, b]] {
        run.cuboid(site, s, paint, u, [low, high], d);
    }
    let inside = [a + w, b - w];
    if h.pane != Pane::Doors {
        run.cuboid(site, s, paint, inside, [low, low + w], d);
    }
    run.cuboid(site, s, paint, inside, [high - w, high], d);
    let bar = [-0.14, -0.06];
    match h.pane {
        Pane::Pair => {
            let u = a + (b - a) * 0.58;
            run.cuboid(site, s, paint, [u - 0.045, u + 0.045], [low + w, high - w], bar);
            let y = low + (high - low) * 0.45;
            run.cuboid(site, s, paint, [u + 0.045, b - w], [y - 0.035, y + 0.035], bar);
        }
        Pane::Slim => {
            let y = low + (high - low) * 0.45;
            run.cuboid(site, s, paint, inside, [y - 0.035, y + 0.035], bar);
        }
        Pane::Balcony => {
            let u = (a + b) / 2.0;
            run.cuboid(site, s, paint, [u - 0.05, u + 0.05], [low + w, high - w], bar);
            run.cuboid(site, s, paint, [a + w, u - 0.05], [low + 1.75, low + 1.81], bar);
            run.cuboid(site, s, paint, [u + 0.05, b - w], [low + 1.75, low + 1.81], bar);
        }
        Pane::Shop(count) => {
            for i in 1..count {
                let u = a + (b - a) * i as f32 / count as f32;
                run.cuboid(site, s, paint, [u - 0.03, u + 0.03], [low + w, high - w], bar);
            }
        }
        Pane::Doors => {}
    }
}

/// White boards between a window and the one over it.
fn white_strips(site: &Site, s: &mut Scene, all: &[Run], base: f32) {
    for (i, run) in all.iter().enumerate() {
        for h in run.holes.iter().filter(|h| {
            !matches!(run.skin, Skin::Brick | Skin::Red | Skin::Paint(_)) && matches!(h.pane, Pane::Pair | Pane::Slim)
        }) {
            let over = all[i + 1..]
                .iter()
                .filter(|r| r.way == run.way && r.face == run.face)
                .flat_map(|r| &r.holes)
                .find(|o| o.at == h.at && o.pane == h.pane);
            if let Some(over) = over {
                run.cuboid(site, s, WHITE, h.at, [h.y[1], over.y[0]], [0.05, 0.07]);
            }
        }
        // Small lamps on the boards.
        if run.skin == Skin::Wood && run.y[0] == base && matches!(run.way, Way::West | Way::East) {
            for u in [run.span[0] + 0.75, run.span[1] - 0.75] {
                run.cuboid(
                    site,
                    s,
                    M(Mat::Metal),
                    [u - 0.05, u + 0.05],
                    [base + 1.9, base + 2.25],
                    [0.054, 0.17],
                );
            }
        }
    }
}

/// The top of a wooden bay: a parapet round the balcony, cut down to a rail before its doors. `shy` is where the
/// wall behind it is, and `face` its own outer face.
pub fn balcony(
    site: &Site,
    s: &mut Scene,
    bay: [f32; 2],
    doors: &[f32],
    [shy, face]: [f32; 2],
    [low, floor]: [f32; 2],
) {
    let top = floor + 1.12;
    let out = if face < shy { -1.0 } else { 1.0 };
    let v = |a: f32, b: f32| {
        [
            (face + out * a).min(face + out * b),
            (face + out * a).max(face + out * b),
        ]
    };
    // The deck, and the wall on its edge.
    let across = if out < 0.0 {
        [face + 0.12, shy - 0.05]
    } else {
        [shy + 0.05, face - 0.12]
    };
    site.cuboid(
        s,
        M(Mat::Concrete),
        [bay[0] + 0.12, bay[1] - 0.12],
        [low, floor],
        across,
    );
    let mut from = bay[0];
    for &door in doors {
        site.cuboid(s, BROWN, [from, door - 1.1], [low, top], v(-0.12, 0.05));
        site.cuboid(s, BROWN, [door - 1.1, door + 1.1], [low, floor + 0.12], v(-0.12, 0.05));
        for y in [floor + 0.2, floor + 1.02] {
            site.cuboid(
                s,
                M(Mat::Metal),
                [door - 1.1, door + 1.1],
                [y, y + 0.04],
                v(-0.06, -0.02),
            );
        }
        for i in 1..18 {
            let u = door - 1.1 + 2.2 * i as f32 / 18.0;
            site.cuboid(
                s,
                M(Mat::Metal),
                [u - 0.008, u + 0.008],
                [floor + 0.24, floor + 1.02],
                v(-0.048, -0.032),
            );
        }
        from = door + 1.1;
    }
    site.cuboid(s, BROWN, [from, bay[1]], [low, top], v(-0.12, 0.05));
    for u in [[bay[0], bay[0] + 0.12], [bay[1] - 0.12, bay[1]]] {
        site.cuboid(s, BROWN, u, [low, top], across);
    }
    site.cuboid(
        s,
        M(Mat::Metal),
        [bay[0] - 0.02, doors[0] - 1.1],
        [top, top + 0.04],
        v(-0.14, 0.07),
    );
    site.cuboid(
        s,
        M(Mat::Metal),
        [from, bay[1] + 0.02],
        [top, top + 0.04],
        v(-0.14, 0.07),
    );
}
