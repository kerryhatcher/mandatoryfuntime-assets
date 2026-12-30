//! What the three parks in the median of Poplar Street, from 1st Street to Martin Luther King Jr. Boulevard, have in
//! common: the open market pavilions at the mid-block crossings, the bollards, lamps, trees and furniture. Each park
//! is a parcel of its own, `poplar_park_*_st`. Sources are in `docs/research/poplar-street-parks.md`.

use crate::types::*;

use super::{
    outdoors::{self, rect, round, up},
    parcel::vec2,
};
use crate::{
    city::{Mat, Scene},
    map,
};

const CONCRETE: u32 = 0xC9C6BC;
const ROOF_TOP: u32 = 0xA9ADAE;
const RUST: u32 = 0x5A4034;
const BIN: u32 = 0x8A6F57;

/// An open shelter: a metal roof that slopes one way, on black posts that stand on brick piers.
pub struct Pavilion {
    /// The roof: lowest x and z, highest x and z.
    pub roof: [f32; 4],
    /// Whether it slopes along x, and so has its long rows of piers along z. If not, it slopes along z.
    pub along_x: bool,
    /// The height of the roof above the ground under its middle, at the lowest and the highest x or z.
    pub heights: [f32; 2],
    /// Where the two rows of piers stand, across the slope or along it: their x.
    pub rows: [f32; 2],
    /// How many piers in each row.
    pub piers: usize,
}

impl Pavilion {
    fn middle(&self) -> Vec2 {
        let [x0, z0, x1, z1] = self.roof;
        vec2((x0 + x1) / 2.0, (z0 + z1) / 2.0)
    }

    /// The height of the roof over `p`, in the world.
    fn over(&self, p: Vec2) -> f32 {
        let [x0, z0, x1, z1] = self.roof;
        let t = if self.along_x {
            (p.x - x0) / (x1 - x0)
        } else {
            (p.y - z0) / (z1 - z0)
        };
        map::ground(self.middle()) + self.heights[0] + (self.heights[1] - self.heights[0]) * t
    }

    pub fn piers(&self) -> impl Iterator<Item = Vec2> + '_ {
        let [_, z0, _, z1] = self.roof;
        let step = (z1 - z0 - 1.4) / (self.piers - 1) as f32;
        self.rows
            .into_iter()
            .flat_map(move |x| (0..self.piers).map(move |i| vec2(x, z0 + 0.7 + step * i as f32)))
    }

    pub fn top(&self) -> (Vec<[f32; 2]>, f32) {
        let [x0, z0, ..] = self.roof;
        let far = vec2(self.roof[2], self.roof[3]);
        (rect(self.roof), self.over(vec2(x0, z0)).max(self.over(far)) + 0.1)
    }

    fn corners(&self, drop: f32) -> [Vec3; 4] {
        let [x0, z0, x1, z1] = self.roof;
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[x, z]| Vec3::new(x, self.over(vec2(x, z)) - drop, z))
    }

    pub(in crate::city) fn draw(&self, s: &mut Scene) {
        let [x0, z0, x1, z1] = self.roof;
        let top = self.corners(0.0);
        let normal = (top[2] - top[0]).cross(top[1] - top[0]).normalize();
        s.tinted(ROOF_TOP, |b| b.quad(top, normal));
        s.mat(Mat::Slate).quad(self.corners(0.1), -normal);
        // The black frame: the edges of the roof, and a beam over each pair of piers.
        for i in 0..4 {
            beam(
                s,
                Mat::Metal,
                top[i] - Vec3::Y * 0.09,
                top[(i + 1) % 4] - Vec3::Y * 0.09,
                0.16,
            );
        }
        let under = |p: Vec2| Vec3::new(p.x, self.over(p) - 0.2, p.y);
        for i in 0..self.piers {
            let z = z0 + 0.7 + (z1 - z0 - 1.4) / (self.piers - 1) as f32 * i as f32;
            beam(s, Mat::Metal, under(vec2(x0, z)), under(vec2(x1, z)), 0.12);
        }
        for x in self.rows {
            beam(s, Mat::Metal, under(vec2(x, z0)), under(vec2(x, z1)), 0.1);
        }
        for p in self.piers() {
            let base = map::ground(p);
            s.mat(Mat::RedBrick)
                .block(Vec3::new(p.x, base + 0.33, p.y), Vec3::X, Vec3::new(0.62, 0.7, 0.62));
            s.tinted(CONCRETE, |b| {
                b.block(Vec3::new(p.x, base + 0.72, p.y), Vec3::X, Vec3::new(0.7, 0.09, 0.7))
            });
            let head = under(p);
            beam(s, Mat::Metal, Vec3::new(p.x, base + 0.75, p.y), head, 0.11);
            // A brace from the post out to the higher side of the roof.
            let high = if self.heights[0] > self.heights[1] { -1.0 } else { 1.0 };
            let out = if self.along_x {
                vec2(high * 1.1, 0.0)
            } else {
                vec2(0.0, high * 1.1)
            };
            let tip = (p + out).clamp(vec2(x0 + 0.1, z0 + 0.1), vec2(x1 - 0.1, z1 - 0.1));
            beam(s, Mat::Metal, Vec3::new(p.x, head.y - 1.2, p.y), under(tip), 0.07);
        }
    }
}

/// A straight bar of square section from `a` to `b`.
pub(in crate::city) fn beam(s: &mut Scene, mat: Mat, a: Vec3, b: Vec3, thick: f32) {
    let along = (b - a).normalize_or(Vec3::Y);
    let aside = along.any_orthonormal_vector();
    s.mat(mat)
        .tilted_block((a + b) / 2.0, along, aside, Vec3::new(a.distance(b), thick, thick));
}

/// A block of one colour that stands on the ground, over a rectangle of the plan.
pub(in crate::city) fn slab(s: &mut Scene, rgb: u32, [x0, z0, x1, z1]: [f32; 4], [low, high]: [f32; 2]) {
    let at = vec2((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    s.tinted(rgb, |b| {
        b.block(
            up(at, (low + high) / 2.0),
            Vec3::X,
            Vec3::new(x1 - x0, high - low, z1 - z0),
        )
    });
}

pub(in crate::city) fn concrete(s: &mut Scene, area: [f32; 4], heights: [f32; 2]) {
    slab(s, CONCRETE, area, heights);
}

/// An upright round thing of one colour.
pub(in crate::city) fn drum(s: &mut Scene, rgb: u32, at: Vec2, radius: f32, [low, high]: [f32; 2]) {
    let (outline, base) = (round(at, radius, 14), map::ground(at));
    s.tinted(rgb, |b| {
        b.walls(&outline, base + low, base + high);
        b.sheet(&outline, base + high, true);
    });
}

/// The bollards at a mid-block crossing whose middle is at x, on both sides of the park.
pub fn bollards(x: f32) -> impl Iterator<Item = Vec2> {
    let row = move |z: f32| [-2.6, 2.6].map(|aside| vec2(x + aside, z));
    let across = move |z: f32| [-0.9, 0.9].map(|aside| vec2(x + aside, z));
    [315.75, 317.6, 334.6, 336.5]
        .into_iter()
        .flat_map(row)
        .chain([313.9, 338.3].into_iter().flat_map(across))
}

/// A black bollard with three rings.
pub(in crate::city) fn bollard(s: &mut Scene, at: Vec2) {
    s.place("bollard", "furniture/bollards/ringed", |s| {
        let batch = s.mat(Mat::Metal);
        batch.block(up(at, 0.5), Vec3::X, Vec3::new(0.16, 1.0, 0.16));
        batch.block(up(at, 1.04), Vec3::X, Vec3::new(0.2, 0.1, 0.2));
        for y in [0.62, 0.74, 0.86] {
            batch.block(up(at, y), Vec3::X, Vec3::new(0.27, 0.05, 0.27));
        }
    });
}

/// A tall black street lamp with an arm to each side of the kerb that it stands on.
pub(in crate::city) fn mast(s: &mut Scene, at: Vec2) {
    s.place("twin-mast", "lighting/masts/twin", |s| {
        beam(s, Mat::Metal, up(at, 0.0), up(at, 8.2), 0.18);
        for way in [-1.0, 1.0] {
            let head = up(at + vec2(0.0, way * 1.7), 8.6);
            beam(s, Mat::Metal, up(at, 7.9), head, 0.09);
            s.mat(Mat::Metal).block(head, Vec3::X, Vec3::new(0.3, 0.14, 0.62));
            s.mat(Mat::LampWhite)
                .block(head - Vec3::Y * 0.09, Vec3::X, Vec3::new(0.2, 0.05, 0.4));
        }
    });
}

/// A brown litter bin with a domed lid.
pub(in crate::city) fn bin(s: &mut Scene, at: Vec2) {
    s.place("litter-bin", "utilities/bins/domed", |s| {
        drum(s, BIN, at, 0.34, [0.0, 0.95]);
        drum(s, BIN, at, 0.38, [0.95, 1.05]);
        drum(s, BIN, at, 0.24, [1.05, 1.2]);
    });
}

/// A narrow upright tree in an iron grate, as stand round the pavilions.
pub(in crate::city) fn column_tree(s: &mut Scene, at: Vec2, tall: f32) {
    s.place("column-tree", "vegetation/trees/column", |s| {
        let outline = round(at, 0.9, 14);
        let grate = map::ground(at) + 0.12;
        s.tinted(RUST, |b| b.sheet(&outline, grate, true));
        s.mat(Mat::Bark).block(up(at, 1.3), Vec3::X, Vec3::new(0.18, 2.6, 0.18));
        for (i, wide) in [0.75, 0.95, 1.0, 0.85, 0.62, 0.38].into_iter().enumerate() {
            let y = 2.2 + (tall - 2.6) * i as f32 / 5.0;
            s.mat(Mat::DarkLeaf)
                .tuft(up(at, y), Vec3::new(wide, (tall - 2.6) / 5.0, wide));
        }
    });
}

pub(in crate::city) fn benches(s: &mut Scene, benches: &[([f32; 2], [f32; 2])]) {
    for &(at, out) in benches {
        outdoors::bench(s, at.into(), out.into(), Mat::Metal);
    }
}

/// A small round cafe table with two folding chairs.
pub(in crate::city) fn cafe_table(s: &mut Scene, at: Vec2) {
    s.place("cafe-table", "furniture/tables/cafe", |s| {
        s.mat(Mat::Metal)
            .block(up(at, 0.36), Vec3::X, Vec3::new(0.06, 0.72, 0.06));
        drum(s, 0x2B2D2E, at, 0.33, [0.72, 0.75]);
        for way in [-0.62, 0.62] {
            let seat = at + vec2(0.0, way);
            s.mat(Mat::Metal)
                .block(up(seat, 0.22), Vec3::X, Vec3::new(0.36, 0.44, 0.04));
            s.mat(Mat::Pine)
                .block(up(seat, 0.46), Vec3::X, Vec3::new(0.4, 0.04, 0.4));
            s.mat(Mat::Pine).block(
                up(seat + vec2(0.0, way.signum() * 0.2), 0.8),
                Vec3::X,
                Vec3::new(0.4, 0.14, 0.04),
            );
        }
    });
}

/// Strokes of a few capital letters on a grid 2 wide and 4 high, from the top left.
fn strokes(letter: char) -> &'static [[f32; 4]] {
    match letter {
        'A' => &[
            [0.0, 4.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 0.0],
            [2.0, 0.0, 2.0, 4.0],
            [0.0, 2.0, 2.0, 2.0],
        ],
        'C' => &[[2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 4.0], [0.0, 4.0, 2.0, 4.0]],
        'E' => &[
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 4.0],
            [0.0, 4.0, 2.0, 4.0],
            [0.0, 2.0, 1.4, 2.0],
        ],
        'F' => &[[2.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 4.0], [0.0, 2.0, 1.4, 2.0]],
        'G' => &[
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 4.0],
            [0.0, 4.0, 2.0, 4.0],
            [2.0, 4.0, 2.0, 2.0],
            [2.0, 2.0, 1.1, 2.0],
        ],
        'H' => &[[0.0, 0.0, 0.0, 4.0], [2.0, 0.0, 2.0, 4.0], [0.0, 2.0, 2.0, 2.0]],
        'I' => &[[1.0, 0.0, 1.0, 4.0]],
        'L' => &[[0.0, 0.0, 0.0, 4.0], [0.0, 4.0, 2.0, 4.0]],
        'M' => &[
            [0.0, 4.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 2.0],
            [1.0, 2.0, 2.0, 0.0],
            [2.0, 0.0, 2.0, 4.0],
        ],
        'N' => &[[0.0, 4.0, 0.0, 0.0], [0.0, 0.0, 2.0, 4.0], [2.0, 4.0, 2.0, 0.0]],
        'O' => &[
            [0.0, 0.0, 2.0, 0.0],
            [2.0, 0.0, 2.0, 4.0],
            [2.0, 4.0, 0.0, 4.0],
            [0.0, 4.0, 0.0, 0.0],
        ],
        'R' => &[
            [0.0, 4.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 0.0],
            [2.0, 0.0, 2.0, 2.0],
            [2.0, 2.0, 0.0, 2.0],
            [0.7, 2.0, 2.0, 4.0],
        ],
        'S' => &[
            [2.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 2.0],
            [0.0, 2.0, 2.0, 2.0],
            [2.0, 2.0, 2.0, 4.0],
            [2.0, 4.0, 0.0, 4.0],
        ],
        'T' => &[[0.0, 0.0, 2.0, 0.0], [1.0, 0.0, 1.0, 4.0]],
        '0' => &[
            [0.0, 0.0, 2.0, 0.0],
            [2.0, 0.0, 2.0, 4.0],
            [2.0, 4.0, 0.0, 4.0],
            [0.0, 4.0, 0.0, 0.0],
        ],
        '1' => &[[1.0, 0.0, 1.0, 4.0]],
        '4' => &[[0.0, 0.0, 0.0, 2.0], [0.0, 2.0, 2.0, 2.0], [2.0, 0.0, 2.0, 4.0]],
        '9' => &[
            [2.0, 2.0, 0.0, 2.0],
            [0.0, 2.0, 0.0, 0.0],
            [0.0, 0.0, 2.0, 0.0],
            [2.0, 0.0, 2.0, 4.0],
        ],
        _ => &[],
    }
}

/// Writes `words`, each letter `high` metres. `place` puts a point of the writing, along it and down, in the world.
pub(in crate::city) fn lettering(
    s: &mut Scene,
    rgb: u32,
    words: &str,
    high: f32,
    thick: f32,
    place: impl Fn(f32, f32) -> Vec3,
) {
    let unit = high / 4.0;
    for (i, letter) in words.chars().enumerate() {
        for &[a, b, c, d] in strokes(letter) {
            let left = i as f32 * 3.2 * unit;
            let (from, to) = (place(left + a * unit, b * unit), place(left + c * unit, d * unit));
            let along = (to - from).normalize();
            let aside = along.any_orthonormal_vector();
            s.tinted(rgb, |batch| {
                batch.tilted_block(
                    (from + to) / 2.0,
                    along,
                    aside,
                    Vec3::new(from.distance(to) + thick, thick, thick),
                )
            });
        }
    }
}
