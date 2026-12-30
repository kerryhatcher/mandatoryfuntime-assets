// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The cornerstone of 1919, at the corner of the library of 1923, with its words on both faces. They were read from the
//! photo in the Macon Melody. The trustees are on College Street, where three arched windows follow the stone in the photo.

use super::*;

/// How low and how high the stone reaches.
pub(super) const HEIGHTS: (f32, f32) = (35.5, 37.05);
/// How far it stands out from the wall, and its letters.
const OUT: f32 = 0.05;
const LETTERS: f32 = 0.056;

#[derive(Clone, Copy, Debug)]
pub(super) enum Row {
    /// In the middle, or from the left edge.
    Middle(&'static str),
    Left(&'static str),
    /// One at each edge.
    Ends(&'static str, &'static str),
}

/// One face of the stone: its middle along the wall and its width, and each row with the height of its middle and of its letters.
pub(super) struct Side {
    pub along: f32,
    pub wide: f32,
    pub rows: &'static [(f32, f32, Row)],
}

use Row::{Ends, Left, Middle};

pub(super) const TRUSTEES: Side = Side {
    along: 226.45,
    wide: 1.0,
    rows: &[
        (36.94, 0.085, Middle("WASHINGTON")),
        (36.82, 0.085, Middle("MEMORIAL LIBRARY")),
        (36.69, 0.062, Middle("TRUSTEES")),
        (36.58, 0.062, Left("BRIDGES SMITH PRESIDENT.")),
        (36.48, 0.062, Left("CHARLES R. JENKINS V. PRESIDENT")),
        (36.38, 0.062, Left("EUGENE ANDERSON SECRETARY")),
        (36.28, 0.062, Left("LLEWELLYN P. HILLYER TREASURER")),
        (36.18, 0.062, Left("DUDLEY M. HUGHES")),
        (36.08, 0.062, Left("HARRY STILLWELL EDWARDS")),
        (35.98, 0.062, Left("MRS. ELLEN WASHINGTON BELLAMY")),
        (35.88, 0.062, Left("MRS. W. MCEWEN JOHNSTON")),
        (35.78, 0.062, Left("MRS. W. P. COLEMAN")),
        (35.68, 0.062, Left("G. GLEN TOOLE MAYOR")),
    ],
};

/// The face to Washington Avenue. A strip of wall is left between it and the first window.
pub(super) const LODGE: Side = Side {
    along: -976.24,
    wide: 0.88,
    rows: &[
        (36.97, 0.05, Ends("A.D. 1919", "A.L. 5919")),
        (36.86, 0.085, Middle("WASHINGTON")),
        (36.74, 0.085, Middle("MEMORIAL LIBRARY")),
        (36.62, 0.062, Middle("CORNERSTONE LAID BY")),
        (36.51, 0.062, Middle("THE GRAND LODGE OF MASONS")),
        (36.40, 0.062, Middle("OF GEORGIA")),
        (36.29, 0.062, Middle("APRIL 26 1919")),
        (36.18, 0.062, Middle("R. J. TRAVIS GRAND MASTER")),
        (36.03, 0.062, Middle("BUILDING COMMITTEE")),
        (35.92, 0.062, Middle("CHARLES R. JENKINS")),
        (35.81, 0.062, Middle("MRS. ELLEN WASHINGTON BELLAMY")),
        (35.70, 0.062, Middle("G. GLEN TOOLE MAYOR")),
    ],
};

pub(super) fn sides() -> [(Front, &'static Side); 2] {
    [
        (Front::at_u(&FRAME, -976.7, false), &TRUSTEES),
        (Front::at_v(&FRAME, 225.9, false), &LODGE),
    ]
}

impl Side {
    /// How wide one of the five dots across a letter is. The letters are narrow, as on the stone, and all of one size are alike.
    pub fn dot(&self, high: f32) -> f32 {
        let longest = self
            .rows
            .iter()
            .filter(|row| row.1 == high)
            .map(|row| match row.2 {
                Middle(words) | Left(words) => words.len(),
                // Two on a row, with a gap between them.
                Ends(a, b) => a.len() + b.len() + 8,
            });
        let fits = (self.wide - 0.08) / (longest.max().unwrap_or(1) as f32 * 6.0 - 1.0);
        fits.min(high / 7.0)
    }
}

/// Words with their left end `from` metres to the viewer's right of the face's middle. Dots side by side are one piece.
fn words(s: &mut Scene, front: Front, text: &str, from: f32, y: f32, (dot, high): (f32, f32)) {
    for (i, c) in text.chars().enumerate() {
        for (row, bits) in crate::sign::letter(c).into_iter().enumerate() {
            let on = |column: usize| column < 5 && bits >> (4 - column) & 1 == 1;
            let mut column = 0;
            while column < 5 {
                let start = column;
                while on(column) {
                    column += 1;
                }
                if column > start {
                    let left = from + (i * 6 + start) as f32 * dot;
                    let right = from + (i * 6 + column) as f32 * dot;
                    let top = y + high * (0.5 - row as f32 / 7.0);
                    let low = top - high / 7.0;
                    let face = front.face;
                    s.mat(Mat::Charcoal).quad(
                        [
                            face.at(left, low, LETTERS),
                            face.at(right, low, LETTERS),
                            face.at(right, top, LETTERS),
                            face.at(left, top, LETTERS),
                        ],
                        face.out,
                    );
                }
                column += 1;
            }
        }
    }
}

pub(super) fn draw(s: &mut Scene) {
    for (front, side) in sides() {
        s.on_front(Mat::Cream, front, side.along, HEIGHTS, side.wide, 0.0, OUT);
        let middle = front.aside(side.along);
        for &(y, high, row) in side.rows {
            let dot = side.dot(high);
            let long = |text: &str| (text.len() as f32 * 6.0 - 1.0) * dot;
            let edge = side.wide / 2.0 - 0.04;
            let mut put =
                |text: &str, from: f32| words(s, front, text, middle + from, y, (dot, high));
            match row {
                Middle(text) => put(text, -long(text) / 2.0),
                Left(text) => put(text, -edge),
                Ends(a, b) => {
                    put(a, -edge);
                    put(b, edge - long(b));
                }
            }
        }
    }
}
