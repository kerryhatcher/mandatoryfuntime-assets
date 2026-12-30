//! The rooms of the wings, on both floors: walls, floors, stairs, windows, doors and lamps.
//!
//! Places are `a` and `b` as in `layout`, and heights are above the upper floor, which is that of the sanctuary. The outer walls are
//! those of the masses, which were measured. Where the walls between the rooms are is guessed: each room holds the places where the
//! owner's photos of it were taken. What no photo shows stays shut.

use super::{sanctuary::level, *};
use crate::city::world::parcel::{Door, Wall};

/// The lower floor, which is level with the ground in the west.
pub const LOWER: f32 = -3.58;

pub(super) struct Room {
    #[cfg_attr(not(test), allow(dead_code))]
    name: &'static str,
    /// From and to along `a` and `b`, between the middles of its walls.
    plan: [f32; 4],
    floor: f32,
    /// The underside of its ceiling. Without one, the roof is seen.
    ceiling: Option<f32>,
    top: Mat,
}

/// The lower floor of the north-west wing, behind one wall with one door. What is in it is in `preschool`, which the public world does not
/// have (#742).
pub(super) const PRESCHOOL: [f32; 4] = [86.4, 108.35, 15.05, 32.15];

/// A straight wall from one place to another: `[a, b, a, b]`.
pub(super) type Line = [f32; 4];
/// An opening: its middle along `a` or `b`, half its width, its foot and its top.
pub(super) type Gap = [f32; 4];

/// A wall between rooms: from where to where, the heights of the foot and the top, what is seen of it, and its openings.
pub(super) type Partition = (Line, [f32; 2], Mat, &'static [Gap]);

/// An outer wall: its face from where to where, the way out of it along `a` and `b`, its top, and its openings for doors.
struct Outer {
    face: Line,
    out: [f32; 2],
    top: f32,
    doors: &'static [Gap],
    /// The middles of the windows on the upper floor, and on the lower.
    windows: &'static [f32],
    low: &'static [f32],
}

const SOUTH: [f32; 2] = [1.0, 0.0];
const WEST: [f32; 2] = [0.0, 1.0];
const EAST: [f32; 2] = [0.0, -1.0];

const PANES: f32 = 51.95;

pub(super) fn lift(y: f32) -> f32 {
    level() + y
}

fn vector(way: [f32; 2]) -> Vec2 {
    BACK * way[0] + BACK.perp() * way[1]
}

/// The ground is cut away in the rooms: it is up to the upper floor in the east, and slopes through the lower one. That is so under the
/// Great Room too, whether `preschool` is there or not.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let low = [
        [42.0, 55.5, 17.1, 29.6],
        [55.5, 79.1, 17.1, 29.0],
        [79.1, 86.4, 15.0, 32.3],
        [86.4, 108.4, 15.0, 32.1],
    ];
    let high = [
        [48.6, 51.9, -15.4, 14.6],
        [41.5, 48.6, -9.1, -7.1],
        [41.5, 48.6, 6.6, 8.6],
        [42.0, 79.1, 14.6, 17.0],
        [79.1, 86.3, 12.6, 14.9],
        [40.6, 72.0, -29.3, -15.4],
    ];
    low.map(|plan| (outline(plan), lift(LOWER)))
        .into_iter()
        .chain(high.map(|plan| (outline(plan), lift(0.0))))
        .collect()
}

/// A door of two leaves: their names, its middle, the way out, the height of its foot, and the panes.
type Pair = ([&'static str; 2], [f32; 2], [f32; 2], f32, usize);
/// The doors to the outside that have two leaves.
const DOORS: [Pair; 5] = [
    (["hhbc_courtyard_a", "hhbc_courtyard_b"], [81.1, 12.62], EAST, 0.0, 0),
    (["hhbc_corridor_a", "hhbc_corridor_b"], [PANES, 4.0], SOUTH, 0.0, 101),
    (["hhbc_east_a", "hhbc_east_b"], [50.2, -29.28], EAST, 0.0, 2),
    (
        ["hhbc_west_porch_a", "hhbc_west_porch_b"],
        [51.7, 29.68],
        WEST,
        LOWER,
        2,
    ),
    (
        ["hhbc_north_west_a", "hhbc_north_west_b"],
        [81.05, 32.38],
        WEST,
        LOWER,
        2,
    ),
];

pub fn doors() -> Vec<Door> {
    let mut all = Vec::new();
    for (ids, [a, b], out, foot, panes) in DOORS {
        let (out, at) = (vector(out), place(a, b));
        let (half, high) = if ids[0] == "hhbc_courtyard_a" {
            (0.8, 2.13)
        } else if ids[0] == "hhbc_corridor_a" {
            (0.95, 2.18)
        } else {
            (0.95, 2.28)
        };
        for (id, side) in ids.into_iter().zip([-1.0, 1.0]) {
            let hinge = at + out.perp() * side * (half - 0.07);
            all.push(Door {
                id,
                label: "Door",
                hinge: Vec3::new(hinge.x, lift(foot), hinge.y),
                along: -out.perp() * side,
                into: -out,
                width: half - 0.085,
                height: high,
                mat: Mat::Putty,
                panes,
                open: false,
            });
        }
    }
    // The door to the playground has one leaf.
    let (out, at) = (vector(WEST), place(98.5, 32.18));
    let hinge = at - out.perp() * 0.43;
    all.push(Door {
        id: "hhbc_playground",
        label: "Door",
        hinge: Vec3::new(hinge.x, lift(LOWER), hinge.y),
        along: out.perp(),
        into: -out,
        width: 0.88,
        height: 2.13,
        mat: Mat::Putty,
        panes: 3,
        open: false,
    });
    all
}

/// What is in the way for as long as `preschool` is not there: all its space, and the doorway to it.
#[cfg_attr(not(test), expect(dead_code, reason = "the public world will use it (#744)"))]
pub fn shut() -> Vec<Wall> {
    let [a0, a1, b0, b1] = PRESCHOOL;
    vec![Wall {
        plan: outline([a0, a1, b0, b1]),
        low: lift(LOWER),
        high: lift(-0.3),
    }]
}

/// The leaf in that doorway, and a dark sheet behind the windows, for as long as `preschool` is not there.
#[cfg_attr(not(test), expect(dead_code, reason = "the public world will draw it (#744)"))]
pub fn boards(s: &mut Scene) {
    let [a0, a1, _, b1] = PRESCHOOL;
    s.mat(Mat::Pine).block(
        spot(a0, 23.7, level() - floor() + LOWER + 1.075),
        flat(BACK),
        Vec3::new(0.05, 2.15, 1.6),
    );
    s.mat(Mat::Charcoal).block(
        spot((a0 + a1) / 2.0, b1 - 0.2, level() - floor() + LOWER + 1.35),
        flat(BACK),
        Vec3::new(a1 - a0, 2.7, 0.02),
    );
}
