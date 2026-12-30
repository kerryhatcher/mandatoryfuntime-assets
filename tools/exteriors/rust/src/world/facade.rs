//! Parts of the brick shop buildings of downtown: a wall with arched openings, sash windows, the caps over them,
//! cornices with brackets, and shop fronts. All are drawn on a `Face`: `u` to its right, `y` up, and `d` out of it.

use super::parcels::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::*;

/// An opening in a wall: its middle, half its width, its foot, where its arch springs, and how far that rises.
#[derive(Clone, Copy)]
pub struct Gap {
    pub u: f32,
    pub half: f32,
    pub foot: f32,
    pub spring: f32,
    pub rise: f32,
}

impl Gap {
    pub fn new(u: f32, half: f32, [foot, top]: [f32; 2], rise: f32) -> Gap {
        Gap {
            u,
            half,
            foot,
            spring: top - rise,
            rise,
        }
    }

    /// The same opening with its sides, head and foot `by` metres further in.
    pub fn inset(&self, by: f32) -> Gap {
        Gap {
            half: self.half - by,
            foot: self.foot + by,
            spring: self.spring - if self.rise < 0.02 { by } else { 0.0 },
            rise: (self.rise - by).max(0.0),
            ..*self
        }
    }

    pub fn top(&self) -> f32 {
        self.spring + self.rise
    }

    /// The line of its head from left to right, `out` metres outside it.
    pub fn head(&self, out: f32) -> Vec<[f32; 2]> {
        let (u, half) = (self.u, self.half + out);
        if self.rise < 0.02 {
            return vec![[u - half, self.spring + out], [u + half, self.spring + out]];
        }
        let rise = self.rise + out;
        if rise >= half {
            return arch(u, half, self.spring, rise, 8);
        }
        // A low arch is part of a wide circle.
        let r = (half * half + rise * rise) / (2.0 * rise);
        let end = (half / r).asin();
        (0..=12)
            .map(|i| {
                let turn = end * (i as f32 / 6.0 - 1.0);
                [u + r * turn.sin(), self.spring + rise - r + r * turn.cos()]
            })
            .collect()
    }

    /// How high it is at a place across it.
    pub fn height(&self, u: f32) -> f32 {
        let line = self.head(0.0);
        let at = line.windows(2).find(|w| u >= w[0][0] && u <= w[1][0]);
        at.map_or(self.spring, |w| {
            w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0]).max(0.001)
        })
    }
}

/// A wall from its left corner to its right as seen from outside, both on the map, and its length. Its `u` starts at the left.
pub fn side(a: Vec2, b: Vec2) -> (Face, f32) {
    let d = (b - a).normalize();
    (
        Face::new(Vec3::new(a.x, 0.0, a.y), Vec3::new(-d.y, 0.0, d.x)),
        a.distance(b),
    )
}

/// An awning of cloth between two places on a wall: the heights of its top, of its front edge and of the foot of its fringe.
pub fn cloth(s: &mut Scene, paint: Ink, f: Face, [a, b]: [f32; 2], [top, edge, foot]: [f32; 3], out: f32) {
    let (up, down) = (Vec3::Y * 50.0, Vec3::Y * -50.0);
    for (d, toward) in [(0.0, f.out * 50.0 + up), (-0.02, f.out * -50.0 + down)] {
        let slope = [
            f.p(a, top + d, 0.01),
            f.p(b, top + d, 0.01),
            f.p(b, edge + d, out),
            f.p(a, edge + d, out),
        ];
        sheet3(s, paint, &slope, slope[0] + toward);
    }
    slab(s, paint, f, [a, b], [foot, edge], [out - 0.02, out]);
    for (u, way) in [(a, -1.0), (b, 1.0)] {
        for turn in [way, -way] {
            let inset = u - way * if turn == way { 0.0 } else { 0.015 };
            sheet3(
                s,
                paint,
                &[
                    f.p(inset, top, 0.01),
                    f.p(inset, edge, out),
                    f.p(inset, foot, out),
                    f.p(inset, foot, 0.01),
                ],
                f.p(inset, top, 0.01) + f.right * turn * 50.0,
            );
        }
    }
}

/// The outer face of a wall, `thick` metres deep, with openings through it.
pub fn brickwork(
    s: &mut Scene,
    paint: Ink,
    f: Face,
    [u0, u1]: [f32; 2],
    [low, high]: [f32; 2],
    thick: f32,
    openings: &[Gap],
) {
    let mut cuts: Vec<f32> = openings
        .iter()
        .flat_map(|o| [o.u - o.half, o.u + o.half])
        .chain([u0, u1])
        .map(|u| u.clamp(u0, u1))
        .collect();
    cuts.sort_by(f32::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() < 0.005);
    for pair in cuts.windows(2) {
        let middle = (pair[0] + pair[1]) / 2.0;
        let mut gaps: Vec<[f32; 2]> = openings
            .iter()
            .filter(|o| (middle - o.u).abs() < o.half)
            .map(|o| [o.foot, o.top()])
            .collect();
        gaps.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut from = low;
        for [foot, top] in gaps.into_iter().chain([[high, high]]) {
            if foot.min(high) - from > 0.01 {
                slab(s, paint, f, [pair[0], pair[1]], [from, foot.min(high)], [-thick, 0.0]);
            }
            from = from.max(top);
        }
    }
    for o in openings.iter().filter(|o| o.rise > 0.02) {
        for w in o.head(0.0).windows(2).filter(|w| w[1][0] - w[0][0] > 0.002) {
            prism(
                s,
                paint,
                f,
                &[w[0], w[1], [w[1][0], o.top()], [w[0][0], o.top()]],
                [-thick, 0.0],
            );
        }
    }
}

/// How a sash window is made: its frame, its glass, the panes across it, and the rows of panes in each of its halves.
#[derive(Clone, Copy)]
pub struct Sash {
    pub frame: Ink,
    pub glass: Ink,
    pub panes: [usize; 2],
    /// A blind, and how much of the window it covers from the top.
    pub blind: Option<(Ink, f32)>,
}

/// A window that slides up and down, set `deep` metres into the wall.
pub fn glazed(s: &mut Scene, f: Face, o: &Gap, deep: f32, how: Sash) {
    let (a, b) = (o.u - o.half, o.u + o.half);
    let shape: Vec<_> = o.head(0.0).into_iter().chain([[b, o.foot], [a, o.foot]]).collect();
    poly(s, how.glass, f, &shape, -deep);
    let split = (o.foot + o.top()) / 2.0;
    if let Some((paint, part)) = how.blind {
        let foot = o.top() - (o.top() - o.foot) * part;
        let shape: Vec<_> = o.head(0.0).into_iter().chain([[b, foot], [a, foot]]).collect();
        poly(s, paint, f, &shape, -deep + 0.014);
    }
    let wide = 0.075;
    let d = [-deep, -deep + 0.09];
    for u in [[a, a + wide], [b - wide, b]] {
        slab(s, how.frame, f, u, [o.foot, o.spring], d);
    }
    slab(s, how.frame, f, [a + wide, b - wide], [o.foot, o.foot + wide], d);
    let inner = Gap {
        half: o.half - wide,
        rise: (o.rise - wide * 0.3).max(0.0),
        spring: o.spring - if o.rise < 0.02 { wide } else { 0.0 },
        ..*o
    };
    if o.rise < 0.02 {
        slab(s, how.frame, f, [a + wide, b - wide], [o.spring - wide, o.spring], d);
    } else {
        band(s, how.frame, f, &inner.head(0.0), &o.head(0.0), d);
    }
    slab(
        s,
        how.frame,
        f,
        [a + wide, b - wide],
        [split - 0.04, split + 0.04],
        [-deep, -deep + 0.07],
    );
    let bar = |s: &mut Scene, u: [f32; 2], y: [f32; 2]| slab(s, how.frame, f, u, y, [-deep, -deep + 0.045]);
    let [across, rows] = how.panes;
    for i in 1..across {
        let u = a + (b - a) * i as f32 / across as f32;
        bar(s, [u - 0.014, u + 0.014], [o.foot + wide, inner.height(u)]);
    }
    for (low, high) in [(o.foot, split), (split, o.spring.max(split + 0.1))] {
        for i in 1..rows {
            let y = low + (high - low) * i as f32 / rows as f32;
            bar(s, [a + wide, b - wide], [y - 0.014, y + 0.014]);
        }
    }
}

/// A painted frame inside an opening, `wide` metres across, for a window set further in.
pub fn casing(s: &mut Scene, paint: Ink, f: Face, o: &Gap, wide: f32) {
    let (inner, d) = (o.inset(wide), [-0.16, -0.03]);
    for u in [
        [o.u - o.half, inner.u - inner.half],
        [inner.u + inner.half, o.u + o.half],
    ] {
        slab(s, paint, f, u, [o.foot, inner.spring], d);
    }
    if inner.rise < 0.02 {
        slab(s, paint, f, [o.u - o.half, o.u + o.half], [inner.spring, o.top()], d);
    } else {
        band(s, paint, f, &inner.head(0.0), &o.head(0.0), d);
    }
    slab(
        s,
        paint,
        f,
        [inner.u - inner.half, inner.u + inner.half],
        [o.foot, inner.foot],
        d,
    );
}

/// A flat stone under an opening.
pub fn sill(s: &mut Scene, paint: Ink, f: Face, o: &Gap) {
    slab(
        s,
        paint,
        f,
        [o.u - o.half - 0.08, o.u + o.half + 0.08],
        [o.foot - 0.13, o.foot],
        [0.0, 0.07],
    );
}

/// A band over an opening that follows its head and hangs down `ears` metres beside it.
pub fn hood(s: &mut Scene, paint: Ink, f: Face, o: &Gap, wide: f32, ears: f32, proud: f32) {
    let d = [0.0, proud];
    if o.rise < 0.02 {
        slab(
            s,
            paint,
            f,
            [o.u - o.half - wide, o.u + o.half + wide],
            [o.spring, o.spring + wide],
            d,
        );
    } else {
        band(s, paint, f, &o.head(0.0), &o.head(wide), d);
    }
    if ears > 0.0 {
        for u in [o.u - o.half - wide, o.u + o.half] {
            slab(s, paint, f, [u, u + wide], [o.spring - ears, o.spring], d);
        }
    }
}

/// A small gable over an opening, on two brackets: its edge, and the field inside.
pub fn gable(s: &mut Scene, [edge, field]: [Ink; 2], f: Face, o: &Gap, rise: f32) {
    let (half, y) = (o.half + 0.24, o.top() + 0.1);
    slab(s, edge, f, [o.u - half, o.u + half], [y, y + 0.1], [0.0, 0.17]);
    prism(
        s,
        field,
        f,
        &[
            [o.u - half + 0.03, y + 0.1],
            [o.u + half - 0.03, y + 0.1],
            [o.u, y + rise],
        ],
        [0.0, 0.07],
    );
    for side in [-1.0, 1.0] {
        bar(
            s,
            edge,
            f,
            [o.u + side * half, y + 0.12],
            [o.u, y + rise + 0.03],
            0.09,
            [0.0, 0.2],
        );
        let u = o.u + side * (o.half + 0.1);
        slab(s, edge, f, [u - 0.07, u + 0.07], [y - 0.16, y], [0.0, 0.14]);
        slab(s, edge, f, [u - 0.055, u + 0.055], [y - 0.34, y - 0.16], [0.0, 0.08]);
    }
}

/// A cornice: a board, a moulded shelf over it, and brackets under that.
#[derive(Clone, Copy)]
pub struct Cornice {
    pub y: [f32; 2],
    pub out: f32,
    pub board: Ink,
    pub shelf: Ink,
    /// The paint of the brackets, the space between them, and how wide each is.
    pub brackets: Option<(Ink, f32, f32)>,
    pub teeth: Option<Ink>,
}

pub fn cornice(s: &mut Scene, f: Face, [a, b]: [f32; 2], c: &Cornice) {
    let ([low, high], out) = (c.y, c.out);
    let deep = high - low;
    let shelf = (deep * 0.22).clamp(0.1, 0.3);
    slab(s, c.board, f, [a, b], [low, high - shelf], [0.0, 0.05]);
    slab(s, c.shelf, f, [a, b], [low - 0.09, low + 0.03], [0.0, 0.11]);
    slab(
        s,
        c.shelf,
        f,
        [a - 0.02, b + 0.02],
        [high - shelf, high - shelf * 0.45],
        [-0.1, out * 0.85],
    );
    slab(
        s,
        c.shelf,
        f,
        [a - 0.05, b + 0.05],
        [high - shelf * 0.45, high],
        [-0.14, out],
    );
    if let Some((paint, every, wide)) = c.brackets {
        let count = ((b - a - wide) / every).round().max(1.0) as usize;
        for i in 0..=count {
            // The outer ones stand a hair within the ends of the board.
            let u = a + wide / 2.0 + 0.004 + (b - a - wide - 0.008) * i as f32 / count as f32;
            let (top, tall) = (high - shelf, deep - shelf);
            for (y0, y1, d) in [(0.62, 1.0, 0.78), (0.3, 0.62, 0.52), (0.08, 0.3, 0.28)] {
                slab(
                    s,
                    paint,
                    f,
                    [u - wide / 2.0, u + wide / 2.0],
                    [top - tall * (1.0 - y0), top - tall * (1.0 - y1)],
                    [0.0, (out * d).max(0.08)],
                );
            }
        }
    }
    if let Some(paint) = c.teeth {
        let count = ((b - a) / 0.2) as usize;
        for i in 0..count {
            let u = a + 0.1 + (b - a - 0.2) * (i as f32 + 0.5) / count as f32;
            slab(
                s,
                paint,
                f,
                [u - 0.05, u + 0.05],
                [high - shelf - 0.13, high - shelf],
                [0.05, 0.05 + out * 0.3],
            );
        }
    }
}

/// The paints of a shop front: the posts between its bays, its frame, the fields of its panels and the line round
/// those, and the rim of the glass over the bar.
#[derive(Clone, Copy)]
pub struct Coat {
    pub post: Ink,
    pub frame: Ink,
    pub field: Ink,
    pub line: Ink,
    pub rim: Ink,
    pub glass: Ink,
}

/// The heights of a shop front: its foot, the top of the panels under its glass, the bar over that, and its head.
#[derive(Clone, Copy)]
pub struct Levels {
    pub foot: f32,
    pub sill: f32,
    pub bar: f32,
    pub head: f32,
}

/// What stands between two posts of a shop front.
#[derive(Clone, Copy, PartialEq)]
pub enum Bay {
    /// Glass over a panel.
    Glass,
    /// Glass that goes down to the ground.
    Tall,
    Door,
    Pair,
    /// Panels all the way up.
    Blind,
    /// Nothing under the bar: the way into a building.
    Open,
}

/// One bay between two places on a wall, each its `u` and how far it stands out. A place set back has a negative one.
pub fn bay(s: &mut Scene, f: Face, [a, b]: [[f32; 2]; 2], y: Levels, paints: Coat, kind: Bay) {
    let (p, q) = (f.p(a[0], 0.0, a[1]), f.p(b[0], 0.0, b[1]));
    let along = (q - p).normalize();
    let own = Face {
        at: p,
        right: along,
        out: along.cross(Vec3::Y),
    };
    let wide = p.distance(q);
    let post = 0.07_f32.min(wide * 0.2);
    let Coat {
        post: upright,
        frame,
        field,
        line,
        rim,
        glass,
    } = paints;
    let d = [-0.05, 0.05];
    for u in [[0.0, post], [wide - post, wide]] {
        slab(s, upright, own, u, [y.foot, y.head], d);
    }
    let (u0, u1) = (post, wide - post);
    let pane = |s: &mut Scene, u: [f32; 2], y: [f32; 2]| slab(s, glass, own, u, y, [-0.012, 0.012]);
    let sunk = |s: &mut Scene, [u0, u1]: [f32; 2], [y0, y1]: [f32; 2]| {
        slab(s, frame, own, [u0, u1], [y0, y1], [-0.03, 0.03]);
        let m = 0.09_f32.min((u1 - u0) * 0.2);
        if y1 - y0 > 0.3 {
            slab(s, line, own, [u0 + m, u1 - m], [y0 + 0.1, y1 - 0.1], [0.0, 0.044]);
            slab(
                s,
                field,
                own,
                [u0 + m + 0.035, u1 - m - 0.035],
                [y0 + 0.135, y1 - 0.135],
                [0.0, 0.058],
            );
        }
    };
    if y.head - y.bar > 0.15 {
        slab(s, upright, own, [u0, u1], [y.bar - 0.05, y.bar + 0.05], [-0.045, 0.045]);
        slab(s, upright, own, [u0, u1], [y.head - 0.07, y.head], [-0.045, 0.045]);
        let (low, high) = (y.bar + 0.05, y.head - 0.07);
        pane(s, [u0 + 0.05, u1 - 0.05], [low + 0.05, high - 0.05]);
        for (u, y) in [
            ([u0, u0 + 0.05], [low, high]),
            ([u1 - 0.05, u1], [low, high]),
            ([u0 + 0.05, u1 - 0.05], [low, low + 0.05]),
            ([u0 + 0.05, u1 - 0.05], [high - 0.05, high]),
        ] {
            slab(s, rim, own, u, y, [-0.03, 0.03]);
        }
        if u1 - u0 > 1.3 {
            let u = (u0 + u1) / 2.0;
            slab(
                s,
                rim,
                own,
                [u - 0.02, u + 0.02],
                [low + 0.05, high - 0.05],
                [-0.025, 0.025],
            );
        }
    }
    let top = if y.head - y.bar > 0.15 { y.bar - 0.05 } else { y.head };
    match kind {
        Bay::Glass => {
            sunk(s, [u0, u1], [y.foot, y.sill]);
            slab(s, frame, own, [u0, u1], [y.sill, y.sill + 0.05], [-0.045, 0.065]);
            pane(s, [u0, u1], [y.sill + 0.05, top]);
        }
        Bay::Tall => {
            slab(s, frame, own, [u0, u1], [y.foot, y.foot + 0.12], [-0.03, 0.03]);
            pane(s, [u0, u1], [y.foot + 0.12, top]);
        }
        Bay::Blind => {
            let middle = (y.foot + top) / 2.0;
            sunk(s, [u0, u1], [y.foot, middle]);
            sunk(s, [u0, u1], [middle, top]);
        }
        Bay::Door | Bay::Pair => {
            let leaves = if kind == Bay::Pair { 2 } else { 1 };
            let each = (u1 - u0) / leaves as f32;
            for i in 0..leaves {
                let (a, b) = (u0 + each * i as f32 + 0.012, u0 + each * (i + 1) as f32 - 0.012);
                let stile = 0.11_f32.min(each * 0.2);
                for u in [[a, a + stile], [b - stile, b]] {
                    slab(s, frame, own, u, [y.foot + 0.03, top - 0.01], [-0.03, 0.03]);
                }
                sunk(s, [a + stile, b - stile], [y.foot + 0.03, y.sill.max(y.foot + 0.5)]);
                slab(
                    s,
                    frame,
                    own,
                    [a + stile, b - stile],
                    [top - 0.13, top - 0.01],
                    [-0.03, 0.03],
                );
                pane(s, [a + stile, b - stile], [y.sill.max(y.foot + 0.5), top - 0.13]);
                let u = if i == 0 { b - stile / 2.0 } else { a + stile / 2.0 };
                slab(
                    s,
                    M(Mat::Gold),
                    own,
                    [u - 0.02, u + 0.02],
                    [y.foot + 0.98, y.foot + 1.1],
                    [0.03, 0.085],
                );
            }
        }
        Bay::Open => {}
    }
}

/// A row of bays from `from`: each has a kind, how wide it is, and how far its far end stands out.
pub fn shopfront(s: &mut Scene, f: Face, from: [f32; 2], y: Levels, paints: Coat, bays: &[(Bay, f32, f32)]) {
    let mut at = from;
    for &(kind, wide, out) in bays {
        let next = [at[0] + wide, out];
        bay(s, f, [at, next], y, paints, kind);
        at = next;
    }
}

/// A square post on a wall, with a foot and a cap.
pub fn pilaster(s: &mut Scene, paint: Ink, f: Face, u: f32, half: f32, [low, high]: [f32; 2], proud: f32) {
    slab(s, paint, f, [u - half, u + half], [low, high], [0.0, proud]);
    slab(
        s,
        paint,
        f,
        [u - half - 0.05, u + half + 0.05],
        [low, low + 0.25],
        [0.0, proud + 0.05],
    );
    slab(
        s,
        paint,
        f,
        [u - half - 0.05, u + half + 0.05],
        [high - 0.22, high],
        [0.0, proud + 0.05],
    );
}

/// A cornice of panels between brackets, with a tall bracket and a knob at each end. `inks` are the shelf, the board,
/// the line round its panels, and the brackets.
pub fn panelled_cornice(
    s: &mut Scene,
    f: Face,
    [a, b]: [f32; 2],
    [low, high]: [f32; 2],
    panels: usize,
    inks: [Ink; 4],
) {
    let [shelf, board, line, bracket] = inks;
    let step = (b - a - 0.3) / panels as f32;
    slab(s, board, f, [a, b], [low, high - 0.3], [0.0, 0.06]);
    slab(s, bracket, f, [a, b], [low - 0.1, low], [0.0, 0.1]);
    slab(s, board, f, [a, b], [high - 0.3, high - 0.16], [-0.1, 0.36]);
    slab(s, shelf, f, [a, b], [high - 0.16, high], [-0.14, 0.5]);
    for i in 0..panels {
        let u = a + 0.15 + step * (i as f32 + 0.5);
        let (half, y) = ((step * 0.22).min(0.42), [low + 0.12, high - 0.42]);
        slab(s, line, f, [u - half, u + half], y, [0.0, 0.075]);
        slab(
            s,
            board,
            f,
            [u - half + 0.05, u + half - 0.05],
            [y[0] + 0.05, y[1] - 0.05],
            [0.0, 0.09],
        );
        if i > 0 {
            let u = a + 0.15 + step * i as f32;
            slab(
                s,
                bracket,
                f,
                [u - 0.07, u + 0.07],
                [high - 0.55, high - 0.3],
                [0.0, 0.32],
            );
            slab(
                s,
                bracket,
                f,
                [u - 0.07, u + 0.07],
                [low + 0.03, high - 0.55],
                [0.0, 0.17],
            );
        }
    }
    for u in [[a + 0.01, a + 0.31], [b - 0.31, b - 0.01]] {
        slab(s, bracket, f, u, [low - 0.22, low + 0.25], [0.0, 0.2]);
        slab(s, bracket, f, u, [low + 0.25, high - 0.14], [0.0, 0.42]);
        slab(s, bracket, f, u, [high - 0.14, high + 0.1], [-0.16, 0.54]);
        slab(
            s,
            bracket,
            f,
            [u[0] + 0.08, u[1] - 0.08],
            [high + 0.1, high + 0.26],
            [0.2, 0.36],
        );
        for x in [u[0] + 0.09, u[1] - 0.09] {
            slab(
                s,
                line,
                f,
                [x - 0.015, x + 0.015],
                [low - 0.1, high - 0.25],
                [0.0, 0.435],
            );
        }
    }
}

/// Small openings in a row under a cornice, each with a grating of bars about 0.13 m apart.
pub fn vents(s: &mut Scene, [dark, line]: [Ink; 2], f: Face, at: &[f32], y: f32, half: [f32; 2]) {
    let [w, h] = half;
    for &u in at {
        slab(s, dark, f, [u - w, u + w], [y - h, y + h], [0.0, 0.02]);
        let bars = (w * 2.0 / 0.13).round().max(2.0) as usize;
        for i in 0..=bars {
            let x = u - w + 2.0 * w * i as f32 / bars as f32;
            slab(s, line, f, [x - 0.02, x + 0.02], [y - h, y + h], [0.02, 0.04]);
        }
        for i in 0..=2 {
            let x = y - h + h * i as f32;
            slab(
                s,
                line,
                f,
                [u - w - 0.02, u + w + 0.02],
                [x - 0.02, x + 0.02],
                [0.02, 0.055],
            );
        }
    }
}

/// A lantern on a bracket, its middle at `u` and `y`.
pub fn wall_lantern(s: &mut Scene, f: Face, u: f32, y: f32) {
    let black = C(0x20242a);
    slab(s, black, f, [u - 0.05, u + 0.05], [y - 0.75, y - 0.35], [0.0, 0.07]);
    slab(s, black, f, [u - 0.025, u + 0.025], [y - 0.6, y - 0.55], [0.07, 0.3]);
    slab(s, black, f, [u - 0.025, u + 0.025], [y - 0.55, y - 0.24], [0.25, 0.3]);
    slab(s, black, f, [u - 0.12, u + 0.12], [y - 0.24, y - 0.18], [0.155, 0.395]);
    slab(
        s,
        M(Mat::LitGlass),
        f,
        [u - 0.1, u + 0.1],
        [y - 0.18, y + 0.16],
        [0.175, 0.375],
    );
    slab(s, black, f, [u - 0.15, u + 0.15], [y + 0.16, y + 0.22], [0.125, 0.425]);
    slab(s, black, f, [u - 0.07, u + 0.07], [y + 0.22, y + 0.3], [0.205, 0.345]);
}
