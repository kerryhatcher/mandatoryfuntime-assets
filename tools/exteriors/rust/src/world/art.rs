//! Pictures painted on walls and tables: murals, posters, chalkboards and checked cloths.
//!
//! A picture is a list of shapes, each painted over those before it, in pixels of its own with the
//! origin at its top left. It is turned into small flat squares, so that it needs no image file.

use crate::types::*;

use super::super::{Mat, Scene, letter};
use crate::batch::Batch;

/// Colours are written as `0xRRGGBB`.
pub type Rgb = u32;

pub enum Shape {
    Poly(Rgb, Vec<[f32; 2]>),
    /// Centre, radii and the turn in degrees.
    Ellipse(Rgb, [f32; 2], [f32; 2], f32),
    /// A line of a width through points.
    Line(Rgb, f32, Vec<[f32; 2]>),
    /// Words in capitals, centred, each dot of a letter this wide.
    Text(Rgb, &'static str, [f32; 2], f32),
}

use Shape::*;

impl Shape {
    pub fn rect(colour: Rgb, [x0, y0, x1, y1]: [f32; 4]) -> Shape {
        Poly(colour, vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]])
    }

    fn bounds(&self) -> [f32; 4] {
        let around = |points: &[[f32; 2]], by: f32| {
            points
                .iter()
                .fold([f32::MAX, f32::MAX, f32::MIN, f32::MIN], |b, &[x, y]| {
                    [b[0].min(x - by), b[1].min(y - by), b[2].max(x + by), b[3].max(y + by)]
                })
        };
        match self {
            Poly(_, points) => around(points, 0.0),
            Ellipse(_, at, [rx, ry], _) => around(&[*at], rx.max(*ry)),
            Line(_, width, points) => around(points, width / 2.0),
            Text(_, text, [x, y], dot) => {
                let half = (text.chars().count() as f32 * 6.0 - 1.0) * dot / 2.0;
                [x - half, y - 3.5 * dot, x + half, y + 3.5 * dot]
            }
        }
    }

    fn colour_at(&self, p: Vec2) -> Option<Rgb> {
        match self {
            Poly(colour, points) => {
                let mut inside = false;
                for (i, &[x0, y0]) in points.iter().enumerate() {
                    let [x1, y1] = points[(i + 1) % points.len()];
                    if (y0 > p.y) != (y1 > p.y) && p.x < x0 + (p.y - y0) / (y1 - y0) * (x1 - x0) {
                        inside = !inside;
                    }
                }
                inside.then_some(*colour)
            }
            Ellipse(colour, at, [rx, ry], turn) => {
                let q = Vec2::from_angle(-turn.to_radians()).rotate(p - Vec2::from(*at));
                ((q.x / rx).powi(2) + (q.y / ry).powi(2) <= 1.0).then_some(*colour)
            }
            Line(colour, width, points) => points
                .windows(2)
                .any(|ends| {
                    let (a, b) = (Vec2::from(ends[0]), Vec2::from(ends[1]));
                    let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
                    p.distance(a.lerp(b, t)) <= width / 2.0
                })
                .then_some(*colour),
            Text(colour, text, [x, y], dot) => {
                let column = ((p.x - x) / dot + (text.chars().count() as f32 * 6.0 - 1.0) / 2.0).floor();
                let row = ((p.y - y) / dot + 3.5).floor();
                if column < 0.0 || !(0.0..7.0).contains(&row) || column % 6.0 >= 5.0 {
                    return None;
                }
                let c = text.chars().nth(column as usize / 6)?;
                (letter(c)[row as usize] >> (4 - column as u32 % 6) & 1 == 1).then_some(*colour)
            }
        }
    }
}

/// Where a picture hangs: its top left corner, the ways that its x and y run, each a metre long, and the way it faces.
#[derive(Clone, Copy)]
pub struct Place {
    pub corner: Vec3,
    pub right: Vec3,
    pub down: Vec3,
    pub out: Vec3,
}

/// The colour of each square of a picture, row by row. None is left unpainted.
fn squares(shapes: &[Shape], columns: usize, rows: usize, cell: f32) -> Vec<Option<Rgb>> {
    let mut squares = vec![None; columns * rows];
    for shape in shapes {
        let [x0, y0, x1, y1] = shape.bounds();
        let span = |low: f32, high: f32, most: usize| {
            (low / cell).floor().max(0.0) as usize..((high / cell).ceil().max(0.0) as usize).min(most)
        };
        for row in span(y0, y1, rows) {
            for column in span(x0, x1, columns) {
                if let Some(colour) = shape.colour_at(Vec2::new(column as f32 + 0.5, row as f32 + 0.5) * cell) {
                    squares[row * columns + column] = Some(colour);
                }
            }
        }
    }
    squares
}

impl Scene {
    /// Draws whatever `draw` adds in any colour, for what no `Mat` matches.
    pub(in crate::city) fn tinted(&mut self, rgb: Rgb, draw: impl FnOnce(&mut Batch)) {
        let [_, r, g, b] = rgb.to_be_bytes();
        let batch = self.mat(Mat::Paint);
        draw(batch);
        batch.tint(Color::srgb_u8(r, g, b).to_linear());
    }

    /// Paints a picture of `size` pixels, each `scale` metres wide, in squares of `cell` pixels.
    pub(in crate::city) fn picture(&mut self, place: Place, size: [f32; 2], scale: f32, cell: f32, shapes: &[Shape]) {
        self.artwork(|s| {
            let (columns, rows) = ((size[0] / cell).round() as usize, (size[1] / cell).round() as usize);
            let squares = squares(shapes, columns, rows, cell);
            let at = |column: usize, row: usize| {
                place.corner + (place.right * column as f32 + place.down * row as f32) * cell * scale
            };
            for row in 0..rows {
                let mut start = 0;
                // One face for each run of one colour.
                for column in 1..=columns {
                    let colour = squares[row * columns + start];
                    if column < columns && squares[row * columns + column] == colour {
                        continue;
                    }
                    if let Some(rgb) = colour {
                        let corners = [at(start, row), at(column, row), at(column, row + 1), at(start, row + 1)];
                        s.tinted(rgb, |batch| batch.quad(corners, place.out));
                    }
                    start = column;
                }
            }
        });
    }
}
