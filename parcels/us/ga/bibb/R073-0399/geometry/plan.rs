//! The plan inside: one list of walls, with their openings, gives what is drawn, what is solid and where the doors
//! hang. Heights here are above the floor. `x` runs back from 5th Street and `z` along it, as on the map.

use super::{colored, concourse, north, platform, *};

/// The middle of the nave of the main waiting room, along x, and how far each side of it the piers stand.
pub(super) const NAVE: f32 = 584.4;

/// Half the width of the lobby, how far from the middle the small rooms at its sides reach, and where the waiting room ends.
pub(super) const HALL: f32 = 4.85;
pub(super) const SIDE: f32 = 8.4;
pub(super) const END: f32 = 27.55;

pub(super) const FRIEZE: f32 = 8.7;

/// The front doors, as distances from the middle of the front, with their width and height.
pub(super) const DOORWAYS: [f32; 3] = [-1.8, 0.0, 1.8];
pub(super) const DOORWAY: (f32, f32) = (1.45, 3.0);
/// The great arched window: half its width, its sill and where its arch springs.
pub(super) const ARCH: f32 = 3.2;
pub(super) const SILL: f32 = 3.9;
pub(super) const SPRING: f32 = 8.0;
/// The tall windows each side of the entrance: distances from the middle, width, sill and head.
pub(super) const WINDOWS: [f32; 4] = [12.4, 19.0, 25.6, 32.2];
pub(super) const WINDOW: (f32, f32, f32) = (3.6, 1.1, 5.9);
/// The stone pavilion that stands forward, round the doors.
pub(super) const FRONT: f32 = 571.2;

/// A box with a plan and two heights.
pub(super) type Block = ([f32; 4], f32, f32);

/// The pieces of a wall round its openings: from and to along it, and their foot and top. The openings, given as
/// their middle, width, foot and top, must not overlap along the wall.
pub(super) fn pierced(
    (mut from, to): (f32, f32),
    (low, high): (f32, f32),
    holes: &[(f32, f32, f32, f32)],
) -> Vec<(f32, f32, f32, f32)> {
    let mut holes: Vec<_> = holes
        .iter()
        .copied()
        .filter(|&(at, wide, ..)| at + wide / 2.0 > from && at - wide / 2.0 < to)
        .collect();
    holes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut pieces = Vec::new();
    for (at, wide, foot, top) in holes {
        let (a, b) = ((at - wide / 2.0).max(from), (at + wide / 2.0).min(to));
        pieces.extend([
            (from, a, low, high),
            (a, b, low, foot.min(high)),
            (a, b, top.max(low), high),
        ]);
        from = b;
    }
    pieces.push((from, to, low, high));
    pieces.retain(|(a, b, low, high)| b - a > 0.01 && high - low > 0.01);
    pieces
}

/// The openings in the front wall, as `pierced` takes them, along z.
pub(super) fn front_holes() -> Vec<(f32, f32, f32, f32)> {
    let mut holes: Vec<_> = DOORWAYS
        .iter()
        .map(|a| (MIDDLE + a, DOORWAY.0, -3.0, DOORWAY.1))
        .collect();
    // The great window is over the doors, so the three are one opening to `pierced` above them.
    holes.extend(
        [-1.0, 1.0]
            .into_iter()
            .flat_map(|side| WINDOWS.map(|a| (MIDDLE + side * a, WINDOW.0, WINDOW.1, WINDOW.2))),
    );
    holes
}

/// The front wall between `x0` and `x1`, over this stretch of z, with its doors and windows.
pub(super) fn front_wall([x0, x1]: [f32; 2], span: (f32, f32), (low, high): (f32, f32)) -> Vec<Block> {
    let (a, b) = (MIDDLE - ARCH, MIDDLE + ARCH);
    let holes = front_holes();
    let mut pieces = Vec::new();
    // Beside the great window, and then below and above it.
    for (from, to) in [(span.0, a.min(span.1)), (b.max(span.0), span.1)] {
        if to > from {
            pieces.extend(pierced((from, to), (low, high), &holes));
        }
    }
    let (from, to) = (a.max(span.0), b.min(span.1));
    if to > from {
        pieces.extend(pierced((from, to), (low, SILL.min(high)), &holes));
        pieces.extend(
            [(from, to, (SPRING + ARCH).max(low), high)]
                .into_iter()
                .filter(|p| p.3 > p.2),
        );
    }
    pieces
        .into_iter()
        .map(|(a, b, low, high)| ([x0, a, x1, b], low, high))
        .collect()
}

/// A wall inside, along x or z, with its openings.
struct Run {
    plan: [f32; 4],
    high: f32,
    holes: Vec<(f32, f32, f32, f32)>,
}

/// The doors in that wall: their id, what the player sees, and the x of each. The women's room is at the front.
pub(super) const DOORS: [(&str, &str, f32); 2] = [
    ("station-women", "Door to the women's room", 575.6),
    ("station-men", "Door to the men's room", 593.3),
];
/// The door from the lobby to the stair to the gallery: the x of its middle and its width.
pub(super) const STAIR_DOOR: (f32, f32) = (573.15, 1.1);

pub(super) const DOOR: (f32, f32) = (1.3, 2.5);
/// How thick the walls inside are.
pub(super) const THICK: f32 = 0.3;

fn outline([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

/// The ground that is cut away, since it rises behind the front: under the main block, and under the doorways of
/// the pavilion before it. These are floors too.
pub(super) fn cut() -> [[f32; 4]; 2] {
    [BLOCK, [FRONT, MIDDLE - PAVILION, BLOCK[0], MIDDLE + PAVILION]]
}

pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut cellars = cut().map(|plan| (outline(plan), floor())).to_vec();
    cellars.extend(colored::cellars());
    cellars.extend(platform::cellars());
    cellars.extend(concourse::cellars());
    cellars
}

pub(super) fn doors() -> Vec<Door> {
    let f = floor();
    let front = ["station-front-north", "station-front-middle", "station-front-south"];
    let mut doors: Vec<Door> = front
        .into_iter()
        .zip(DOORWAYS)
        .map(|(id, a)| Door {
            id,
            label: "Front door of Terminal Station",
            hinge: Vec3::new(FRONT + 0.15, f + 0.01, MIDDLE + a - DOORWAY.0 / 2.0),
            along: Vec2::Y,
            into: Vec2::X,
            width: DOORWAY.0,
            height: DOORWAY.1 - 0.03,
            mat: Mat::OakFloor,
            panes: 2,
            open: false,
        })
        .collect();
    doors.extend(DOORS.map(|(id, label, x)| Door {
        id,
        label,
        hinge: Vec3::new(x - DOOR.0 / 2.0, f + 0.01, MIDDLE + END + THICK / 2.0),
        along: Vec2::X,
        into: Vec2::Y,
        width: DOOR.0,
        height: DOOR.1 - 0.03,
        mat: Mat::Pine,
        panes: 1,
        open: false,
    }));
    doors.push(Door {
        id: "station-stair-hall",
        label: "Door to the stair to the gallery",
        hinge: Vec3::new(STAIR_DOOR.0 + STAIR_DOOR.1 / 2.0, f + 0.01, MIDDLE + HALL),
        along: Vec2::NEG_X,
        into: Vec2::NEG_Y,
        width: STAIR_DOOR.1,
        height: DOOR.1 - 0.03,
        mat: Mat::Pine,
        panes: 1,
        open: false,
    });
    doors.extend(north::doors());
    doors.extend(colored::doors());
    doors.extend(platform::doors());
    doors.extend(concourse::doors());
    doors
}
