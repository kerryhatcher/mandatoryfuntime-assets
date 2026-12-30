//! The flats. Those at the front are long and narrow: a passage beside a bedroom and a bathroom, then a kitchen open to a
//! room with two tall windows, with old brick along one side. The two behind are wider.

use super::{halls::HALL, *};

/// A flat that can be gone into: its number, its floor, the wall its door is in, where the hinge side of the door is, and
/// which way along the wall the door goes from there.
pub struct Flat {
    pub number: &'static str,
    id: &'static str,
    label: &'static str,
    pub floor: f32,
    pub line: f32,
    hinge: f32,
    way: f32,
}

/// Along a flat, from its brick wall: the wall of the passage.
const PASSAGE: f32 = 2.8;

const fn front(number: &'static str, id: &'static str, label: &'static str, floor: f32, hinge: f32, way: f32) -> Flat {
    Flat {
        number,
        id,
        label,
        floor,
        line: HALL[0],
        hinge,
        way,
    }
}

const fn behind(number: &'static str, id: &'static str, label: &'static str, floor: f32, hinge: f32) -> Flat {
    Flat {
        number,
        id,
        label,
        floor,
        line: HALL[1],
        hinge,
        way: 1.0,
    }
}

const BRICKS: [f32; 2] = [SPINE + STOUT / 2.0, EAST];

pub static OPEN: [Flat; 5] = [
    front(
        "203",
        "johnson_loft_203",
        "Flat 203",
        UP,
        BRICKS[0] + PASSAGE + 0.07,
        1.0,
    ),
    front(
        "204",
        "johnson_loft_204",
        "Flat 204",
        UP,
        BRICKS[1] - PASSAGE - 0.07,
        -1.0,
    ),
    behind("205", "johnson_loft_205", "Flat 205", UP, 10.3),
    behind("206", "johnson_loft_206", "Flat 206", UP, 5.05),
    front(
        "303",
        "johnson_loft_303",
        "Flat 303",
        TOP,
        BRICKS[0] + PASSAGE + 0.07,
        1.0,
    ),
];

impl Flat {
    fn door(&self) -> Door {
        let into = if self.line < 13.0 { -SITE.0.v } else { SITE.0.v };
        Door {
            id: self.id,
            label: self.label,
            hinge: SITE.p3(self.hinge + 0.05 * self.way, self.floor, self.line),
            along: SITE.0.u * self.way,
            into,
            width: 0.93,
            height: 2.05,
            mat: Mat::Trim,
            panes: 0,
            open: false,
        }
    }
}

pub fn doors() -> Vec<Door> {
    OPEN.iter().map(Flat::door).collect()
}

/// Windows at the back of one floor, on a face whose own `u` is `-u`.
pub fn back_windows(floor: f32) -> Vec<Gap> {
    vec![
        Gap::new(-12.65, 0.8, [floor + 1.0, floor + 2.75], 0.0),
        Gap::new(-8.6, 0.32, [floor + 0.9, floor + 2.7], 0.0),
    ]
}
