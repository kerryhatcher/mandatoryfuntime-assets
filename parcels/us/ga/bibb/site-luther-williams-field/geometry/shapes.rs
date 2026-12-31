//! What the ballpark is built with: parts whose heights are above its own ground, bars at any slope, and arches.

use glam::{Vec2, Vec3};

use crate::city::{
    Mat, Scene, letter,
    world::kit::{Model, Slab, wound},
};

/// The ground at the grandstand, above the lab's floor: 86.8 m above sea level, where the lab is at 103.0.
pub const GROUND: f32 = -16.2;
/// How far walls go down into the ground, which is not quite level.
const FOOT: f32 = -0.5;

/// A straight piece of steel, or anything as thin, from one place to another.
struct Bar {
    mat: Mat,
    a: Vec3,
    b: Vec3,
    size: Vec2,
}

/// A letter that leans, such as those round the iron arch.
struct Glyph {
    mat: Mat,
    letter: char,
    at: Vec3,
    right: Vec3,
    up: Vec3,
    pixel: f32,
}

#[derive(Default)]
pub struct Site {
    pub model: Model,
    bars: Vec<Bar>,
    glyphs: Vec<Glyph>,
    bushes: Vec<Vec3>,
    /// What stops a player and is drawn as something finer, such as a rail: its outline, foot and top.
    pub felt: Vec<(Vec<[f32; 2]>, f32, f32)>,
}

/// A place on the map and a height above the ballpark's ground.
pub fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, GROUND + y, p.y)
}

impl Site {
    /// Something that is in the way. From the ground it goes on down a little.
    pub fn solid(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.model
            .solid(mat, plan, GROUND + if low == 0.0 { FOOT } else { low }, GROUND + high);
    }

    /// Something that is only seen.
    pub fn show(&mut self, mat: Mat, plan: Vec<[f32; 2]>, low: f32, high: f32) {
        self.model
            .show(mat, plan, GROUND + if low == 0.0 { FOOT } else { low }, GROUND + high);
    }

    /// A wall with openings, as `Model::wall` has it.
    pub fn wall(&mut self, mat: Mat, a: Vec2, b: Vec2, thick: f32, high: f32, openings: &[[f32; 4]]) {
        let openings: Vec<[f32; 4]> = openings
            .iter()
            .map(|&[from, to, foot, top]| [from, to, GROUND + if foot <= 0.0 { FOOT } else { foot }, GROUND + top])
            .collect();
        self.model
            .wall(mat, a, b, thick, GROUND + FOOT, GROUND + high, &openings);
    }

    pub fn floor(&mut self, plan: Vec<[f32; 2]>, y: f32, thick: f32, top: Mat, under: Mat) {
        self.model.floor(plan, GROUND + y, thick, top, under);
    }

    pub fn ramp(&mut self, a: (Vec2, f32), b: (Vec2, f32), wide: f32, mat: Mat) {
        self.model
            .ramp(a.0, b.0, wide, GROUND + a.1, GROUND + b.1, 0.25, mat, Mat::Concrete);
    }

    /// A sloping sheet, `high` at the place `at`, which rises by `slope` for each metre.
    pub fn sheet(&mut self, plan: Vec<[f32; 2]>, at: Vec2, high: f32, slope: Vec2, top: Mat, under: Mat) {
        self.model.slabs.push(Slab {
            plan: wound(plan),
            at: up(at, high),
            slope,
            thick: 0.12,
            top,
            under,
        });
    }

    pub fn bar(&mut self, mat: Mat, a: Vec3, b: Vec3, size: f32) {
        self.bars.push(Bar {
            mat,
            a,
            b,
            size: Vec2::splat(size),
        });
    }

    /// A bar that is higher than it is wide, or wider than it is high.
    pub fn beam(&mut self, mat: Mat, a: Vec3, b: Vec3, high: f32, wide: f32) {
        self.bars.push(Bar {
            mat,
            a,
            b,
            size: Vec2::new(high, wide),
        });
    }

    /// A square post, which is in the way.
    pub fn post(&mut self, mat: Mat, p: Vec2, size: f32, low: f32, high: f32) {
        self.solid(mat, square(p, size), low, high);
    }

    pub fn sign(&mut self, text: &str, mat: Mat, at: Vec2, y: f32, out: Vec2, pixel: f32) {
        self.model.sign(text, mat, at, GROUND + y, out, pixel);
    }

    pub fn glyph(&mut self, mat: Mat, letter: char, at: Vec3, right: Vec3, up: Vec3, pixel: f32) {
        self.glyphs.push(Glyph {
            mat,
            letter,
            at,
            right,
            up,
            pixel,
        });
    }

    pub fn bush(&mut self, at: Vec3) {
        self.bushes.push(at);
    }

    pub fn light(&mut self, at: Vec2, y: f32, lumens: f32, reach: f32) {
        self.model.light(at, GROUND + y, lumens, reach);
    }

    /// A guard rail: thin bars that stop a player, on posts.
    pub fn rail(&mut self, mat: Mat, a: (Vec2, f32), b: (Vec2, f32), high: f32) {
        let steps = (a.0.distance(b.0) / 2.0).ceil().max(1.0) as usize;
        let at = |i: usize| {
            (
                a.0.lerp(b.0, i as f32 / steps as f32),
                a.1 + (b.1 - a.1) * i as f32 / steps as f32,
            )
        };
        for i in 0..=steps {
            let (p, y) = at(i);
            self.show(mat, square(p, 0.06), y.max(0.01), y + high);
            if i < steps {
                let (q, z) = at(i + 1);
                // What stops a player is level, so it goes in steps along a slope.
                let (low, top) = (y.min(z) + high - 0.12, y.max(z) + high - 0.12);
                for share in [0.35, 0.68, 1.0] {
                    self.bar(mat, up(p, y + high * share), up(q, z + high * share), 0.05);
                }
                self.felt
                    .push((Model::band(p, q, 0.06), GROUND + low - 0.5, GROUND + top));
            }
        }
    }

    pub fn draw(&self, s: &mut Scene) {
        self.model.draw(s);
        for bar in &self.bars {
            let along = (bar.b - bar.a).normalize_or(Vec3::X);
            let side = along.cross(Vec3::Y).normalize_or(Vec3::X);
            let above = side.cross(along).normalize();
            s.mat(bar.mat).tilted_block(
                (bar.a + bar.b) / 2.0,
                along,
                above,
                Vec3::new(bar.a.distance(bar.b), bar.size.x, bar.size.y),
            );
        }
        for &at in &self.bushes {
            s.mat(Mat::RedLeaf).tuft(at, Vec3::new(0.75, 0.6, 0.75));
        }
        s.signage(|s| {
            for glyph in &self.glyphs {
                for (row, bits) in letter(glyph.letter).into_iter().enumerate() {
                    for column in (0..5).filter(|column| bits >> (4 - column) & 1 == 1) {
                        let centre = glyph.at
                            + (glyph.right * (column as f32 - 2.0) + glyph.up * (3.0 - row as f32)) * glyph.pixel;
                        s.mat(glyph.mat).tilted_block(
                            centre,
                            glyph.right,
                            glyph.up,
                            Vec3::new(glyph.pixel, glyph.pixel, glyph.pixel * 0.6),
                        );
                    }
                }
            }
        });
    }
}

pub fn square(p: Vec2, size: f32) -> Vec<[f32; 2]> {
    let h = size / 2.0;
    vec![
        [p.x - h, p.y - h],
        [p.x + h, p.y - h],
        [p.x + h, p.y + h],
        [p.x - h, p.y + h],
    ]
}

/// A disc, as an outline of eight sides or more.
pub fn disc(p: Vec2, radius: f32, sides: usize) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|i| (p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / sides as f32) * radius).into())
        .collect()
}

/// The openings that make a round-headed arch in a wall: its middle along the wall, half its width, and how high the
/// round part starts.
pub fn arch(middle: f32, half: f32, spring: f32) -> Vec<[f32; 4]> {
    const SLICES: usize = 14;
    (0..SLICES)
        .map(|i| {
            let at = |i: usize| -half + 2.0 * half * i as f32 / SLICES as f32;
            let x = (at(i) + at(i + 1)) / 2.0;
            [
                middle + at(i),
                middle + at(i + 1),
                0.0,
                spring + (half * half - x * x).sqrt(),
            ]
        })
        .collect()
}
