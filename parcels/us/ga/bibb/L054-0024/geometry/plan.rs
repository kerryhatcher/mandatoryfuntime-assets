//! The walls of the house with their doors and windows, the floors, the stair, and the round hall. Places are `[u, v]`.

use super::{
    runs::{
        Fill::{self, Glass, Open, Shut},
        Hole, Kind, Leaf, Run, Side, member,
    },
    *,
};

const OUT: Side = Side {
    wall: ROSE,
    trim: CREAM,
    kind: Kind::Plain,
    floor: None,
};
const BACK: Side = Side {
    wall: STUCCO,
    trim: CREAM,
    kind: Kind::Plain,
    floor: None,
};

pub const BLUE: Ink = C(0x2b4a66);
const HALL: Ink = C(0xe4dfd4);
const AQUA: Ink = C(0xbcd9d3);
const MOIRE: Ink = C(0x8799a6);
const PEACH: Ink = C(0xd9bba6);
const PINK: Ink = C(0xb5798a);
const TILE: Ink = C(0xa9c3b4);
const SAND: Ink = C(0xcfc3b3);
pub const PLUM: Ink = C(0x4b3b38);
const PAPER: Ink = C(0xc2a878);

fn room(wall: Ink, floor: f32) -> Side {
    Side {
        wall,
        trim: WHITE,
        kind: Kind::Plain,
        floor: Some(floor),
    }
}

/// A wall whose front runs from its left end to its right one, between two heights. Its openings are given by where they
/// are along `u` or `v`.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    thick: f32,
    [foot, high]: [f32; 2],
    sides: [Side; 2],
    holes: &[([f32; 2], [f32; 2], Fill)],
) -> Run {
    let axis = usize::from(a[0] == b[0]);
    let along = |x: f32| (x - a[axis]).abs();
    let holes = holes
        .iter()
        .map(|&(ends, y, fill)| {
            let [p, q] = ends.map(along);
            Hole {
                at: [p.min(q), p.max(q)],
                y,
                fill,
            }
        })
        .collect();
    Run {
        a: SITE.at(a[0], a[1]),
        b: SITE.at(b[0], b[1]),
        sides,
        thick: [thick / 2.0; 2],
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes,
    }
}

const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: false,
    open: false,
};
const DOOR: [f32; 2] = [FLOOR, FLOOR + 2.3];
/// The openings of the halls and front rooms are taller.
const TALL: [f32; 2] = [FLOOR, FLOOR + 2.6];
/// The windows of the front, those of the wings, and those of the upper storey.
pub const FRONT: [f32; 2] = [46.2, 48.28];
const WING: [f32; 2] = [46.0, 47.85];
const SMALL: [f32; 2] = [46.35, 47.8];
const UPPER: [f32; 2] = [49.45, 51.15];
/// The middles of the front's windows.
pub const WINDOWS: [f32; 4] = [-5.3, -2.67, 2.67, 5.3];
/// The arches of the sun parlor: their middles, half their width, and where they spring.
pub const ARCHES: [f32; 3] = [-2.05, 0.0, 2.05];
pub const ARCH: f32 = 0.78;
pub const SPRING: f32 = 47.0;

fn sash(u: f32, wide: f32) -> [f32; 2] {
    [u - wide / 2.0, u + wide / 2.0]
}

/// The front, which is drawn with its own frames.
pub fn fronts() -> Vec<Run> {
    let y = [FOOT, HIGH];
    let blue = room(BLUE, FLOOR);
    let pane = |u: f32| (sash(u, 0.92), FRONT, Glass(2));
    let bare = Side { trim: ROSE, ..OUT };
    vec![
        wall(
            [-7.0, 0.0],
            [-1.8, 0.0],
            0.3,
            y,
            [bare, blue],
            &[pane(WINDOWS[0]), pane(WINDOWS[1])],
        ),
        wall(
            [-1.8, 0.0],
            [1.8, 0.0],
            0.3,
            y,
            [bare, room(HALL, FLOOR)],
            &[(
                [-0.7, 0.7],
                [FLOOR, FLOOR + 3.0],
                Fill::Pair(
                    Leaf {
                        id: "albicini_front_left",
                        label: "Front door",
                        mat: Mat::Green,
                        ..LEAF
                    },
                    "albicini_front_right",
                ),
            )],
        ),
        wall(
            [1.8, 0.0],
            [7.0, 0.0],
            0.3,
            y,
            [bare, blue],
            &[pane(WINDOWS[2]), pane(WINDOWS[3])],
        ),
    ]
}

/// The outer walls of the wings and the upper storey.
fn outer() -> Vec<Run> {
    let door = |id, label, leaf: Leaf| Fill::Door(Leaf { id, label, ..leaf });
    let (wing, tall, up) = ([FOOT, LOW], [FOOT, HIGH], [LOW, ATTIC]);
    let (aqua, moire, peach, pink, tile, sand, bed) = (
        room(AQUA, FLOOR),
        room(MOIRE, FLOOR),
        room(PEACH, FLOOR),
        room(PINK, FLOOR),
        room(TILE, FLOOR),
        room(SAND, FLOOR),
        room(C(0xd8cfae), TOP),
    );
    let stair = room(HALL, TOP);
    vec![
        wall(
            [11.2, 2.3],
            [11.2, 7.2],
            0.3,
            tall,
            [BACK, moire],
            &[(sash(4.4, 0.85), WING, Glass(2)), (sash(6.4, 0.85), WING, Glass(2))],
        ),
        wall([11.2, 7.2], [11.2, 7.8], 0.3, wing, [BACK, moire], &[]),
        wall(
            [11.2, 7.8],
            [11.2, 9.8],
            0.3,
            wing,
            [BACK, pink],
            &[(sash(8.8, 0.55), SMALL, Glass(1))],
        ),
        wall(
            [11.2, 9.8],
            [11.2, 14.35],
            0.3,
            wing,
            [BACK, peach],
            &[(sash(11.0, 0.85), WING, Glass(2)), (sash(13.0, 0.85), WING, Glass(2))],
        ),
        wall(
            [11.2, 14.35],
            [6.85, 14.35],
            0.3,
            wing,
            [BACK, peach],
            &[(sash(9.9, 0.9), WING, Glass(2))],
        ),
        wall(
            [6.85, 14.35],
            [3.55, 14.35],
            0.3,
            wing,
            [BACK, tile],
            &[(sash(5.55, 0.5), SMALL, Glass(1)), (sash(4.25, 0.5), SMALL, Glass(1))],
        ),
        wall(
            [-3.55, 14.35],
            [-6.8, 14.35],
            0.3,
            wing,
            [BACK, sand],
            &[([-6.4, -4.2], [46.3, 47.85], Glass(4))],
        ),
        wall(
            [-6.8, 14.35],
            [-9.5, 14.35],
            0.3,
            wing,
            [BACK, sand],
            &[(sash(-8.2, 0.9), WING, Glass(2))],
        ),
        wall(
            [-9.5, 14.35],
            [-9.5, 7.2],
            0.3,
            wing,
            [BACK, sand],
            &[
                (
                    [12.65, 13.6],
                    DOOR,
                    door(
                        "albicini_back",
                        "Back door",
                        Leaf {
                            mat: Mat::Green,
                            panes: 3,
                            ..LEAF
                        },
                    ),
                ),
                (sash(11.3, 0.5), SMALL, Glass(1)),
                (sash(9.0, 0.85), WING, Glass(2)),
            ],
        ),
        wall([-9.5, 7.2], [-11.2, 7.2], 0.3, tall, [BACK, aqua], &[]),
        wall(
            [-11.2, 7.2],
            [-11.2, 2.3],
            0.3,
            tall,
            [BACK, aqua],
            &[(sash(4.9, 0.85), WING, Glass(2))],
        ),
        // The sun parlor's sides, where they stand out from the wings.
        wall(
            [-3.55, 16.05],
            [-3.55, 14.35],
            0.35,
            wing,
            [BACK, room(PAPER, PARLOR)],
            &[],
        ),
        wall(
            [3.55, 14.35],
            [3.55, 16.05],
            0.35,
            wing,
            [BACK, room(PAPER, PARLOR)],
            &[],
        ),
        // The upper storey.
        wall([-3.55, 10.85], [1.95, 10.85], 0.3, up, [BACK, bed], &[]),
        wall(
            [3.55, 16.05],
            [-3.55, 16.05],
            0.35,
            up,
            [BACK, bed],
            &[
                (sash(-2.1, 0.92), UPPER, Glass(2)),
                (sash(0.0, 0.92), UPPER, Glass(2)),
                (sash(2.1, 0.92), UPPER, Glass(2)),
            ],
        ),
        wall([-3.55, 16.05], [-3.55, 10.85], 0.35, up, [BACK, bed], &[]),
        wall([3.55, 13.15], [3.55, 16.05], 0.35, up, [BACK, bed], &[]),
        wall([1.95, 10.85], [1.95, 7.6], 0.2, up, [BACK, stair], &[]),
        wall([1.95, 7.6], [5.05, 7.6], 0.2, up, [BACK, room(TILE, TOP)], &[]),
        wall(
            [5.05, 7.6],
            [5.05, 13.15],
            0.3,
            up,
            [BACK, stair],
            &[(sash(8.7, 0.6), [50.6, 51.4], Glass(1))],
        ),
        wall([5.05, 13.15], [3.55, 13.15], 0.3, up, [BACK, stair], &[]),
    ]
}

fn inner() -> Vec<Run> {
    let door = |id, label, leaf: Leaf| Fill::Door(Leaf { id, label, ..leaf });
    let glass = |id, label, left| {
        Fill::Door(Leaf {
            id,
            label,
            panes: ALL_GLASS + 2,
            left,
            ..LEAF
        })
    };
    let [hall, blue, aqua, moire, peach, pink, tile, sand] =
        [HALL, BLUE, AQUA, MOIRE, PEACH, PINK, TILE, SAND].map(|ink| room(ink, FLOOR));
    let (cook, white) = (sand, room(C(0xd9d3c6), FLOOR));
    let porch = Side {
        wall: RUST,
        trim: CREAM,
        kind: Kind::Plain,
        floor: Some(PORTICO),
    };
    let (plum, paper) = (room(PLUM, PARLOR), room(PAPER, PARLOR));
    let (front, low, up) = ([FLOOR - 0.1, CORNICE], [FLOOR - 0.1, CEILING], [LOW, ATTIC]);
    let (bed, stair) = (room(C(0xd8cfae), TOP), room(HALL, TOP));
    vec![
        // The entrance hall, between the dining room and the living room.
        wall(
            [-1.7, 0.3],
            [-1.7, 6.75],
            0.2,
            front,
            [hall, blue],
            &[([2.8, 4.2], TALL, Open)],
        ),
        wall(
            [1.7, 6.75],
            [1.7, 0.3],
            0.2,
            front,
            [hall, blue],
            &[([2.8, 4.2], TALL, Open)],
        ),
        wall(
            [-1.7, 6.75],
            [1.7, 6.75],
            0.2,
            [FLOOR - 0.1, 50.2],
            [hall, hall],
            &[([-0.68, 0.68], TALL, Open)],
        ),
        wall(
            [-6.7, 6.7],
            [-1.9, 6.7],
            0.2,
            front,
            [blue, white],
            &[([-6.5, -5.5], DOOR, door("albicini_dining", "Pantry door", LEAF))],
        ),
        wall([1.9, 6.7], [6.7, 6.7], 0.2, front, [blue, hall], &[]),
        // The walls to the porticoes, and to the rooms behind them.
        wall(
            [7.0, 0.3],
            [7.0, 2.9],
            0.3,
            [FLOOR - 0.2, HIGH],
            [porch, blue],
            &[([1.05, 2.0], DOOR, glass("albicini_portico_south", "Glass door", false))],
        ),
        wall([7.0, 2.9], [7.0, 6.9], 0.3, front, [moire, blue], &[]),
        wall(
            [-7.0, 2.9],
            [-7.0, 0.3],
            0.3,
            [FLOOR - 0.2, HIGH],
            [porch, blue],
            &[([1.05, 2.0], DOOR, glass("albicini_portico_north", "Glass door", true))],
        ),
        wall(
            [-7.0, 6.9],
            [-7.0, 2.9],
            0.3,
            front,
            [aqua, blue],
            &[([4.7, 5.65], DOOR, glass("albicini_breakfast", "Breakfast room", true))],
        ),
        wall(
            [7.0, 2.75],
            [11.2, 2.75],
            0.3,
            [FLOOR - 0.2, HIGH],
            [porch, moire],
            &[(sash(9.3, 0.85), WING, Glass(2))],
        ),
        wall(
            [-11.2, 2.75],
            [-7.0, 2.75],
            0.3,
            [FLOOR - 0.2, HIGH],
            [porch, aqua],
            &[(sash(-9.3, 0.85), WING, Glass(2))],
        ),
        // The round hall's doors to both sides.
        wall(
            [2.2, 7.9],
            [2.2, 9.7],
            0.12,
            low,
            [hall, hall],
            &[([8.22, 9.58], TALL, Open)],
        ),
        wall(
            [-2.2, 9.7],
            [-2.2, 7.9],
            0.12,
            low,
            [white, hall],
            &[(
                [8.35, 9.35],
                DOOR,
                door(
                    "albicini_pantry",
                    "Pantry",
                    Leaf {
                        panes: 2,
                        back: false,
                        ..LEAF
                    },
                ),
            )],
        ),
        // The rooms on the right: the hall, two bedrooms and two baths.
        wall(
            [8.2, 7.9],
            [2.2, 7.9],
            0.2,
            low,
            [hall, moire],
            &[
                ([7.02, 7.95], DOOR, door("albicini_bedroom_front", "Bedroom", LEAF)),
                ([5.0, 6.0], DOOR, Shut(2)),
                ([3.0, 4.2], DOOR, Shut(2)),
            ],
        ),
        wall([10.9, 7.9], [8.2, 7.9], 0.2, low, [pink, moire], &[]),
        wall(
            [8.0, 9.7],
            [8.0, 7.9],
            0.2,
            low,
            [hall, pink],
            &[([8.35, 9.3], DOOR, door("albicini_bath_pink", "Bath", LEAF))],
        ),
        wall([3.1, 9.7], [4.75, 9.7], 0.1, low, [hall, hall], &[]),
        wall(
            [4.75, 9.7],
            [6.95, 9.7],
            0.2,
            low,
            [hall, tile],
            &[([5.35, 6.3], DOOR, door("albicini_bath_green", "Bath", LEAF))],
        ),
        wall(
            [6.95, 9.7],
            [8.2, 9.7],
            0.2,
            low,
            [hall, peach],
            &[(
                [7.05, 7.98],
                DOOR,
                door("albicini_bedroom_back", "Bedroom", Leaf { left: true, ..LEAF }),
            )],
        ),
        wall([8.2, 9.7], [10.9, 9.7], 0.2, low, [pink, peach], &[]),
        wall([6.95, 9.9], [6.95, 14.05], 0.2, low, [peach, tile], &[]),
        wall([5.05, 9.9], [5.05, 13.15], 0.3, [FLOOR - 0.1, LOW], [tile, hall], &[]),
        wall([5.05, 13.15], [3.55, 13.15], 0.3, [FLOOR - 0.1, LOW], [tile, hall], &[]),
        // The rooms on the left: the pantry, the kitchen, the service room and the breakfast room.
        wall(
            [-9.5, 6.9],
            [-7.0, 6.9],
            0.3,
            low,
            [aqua, sand],
            &[([-8.95, -8.0], DOOR, door("albicini_service", "Service room", LEAF))],
        ),
        wall(
            [-6.7, 6.9],
            [-6.7, 9.8],
            0.2,
            low,
            [white, sand],
            &[([8.3, 9.25], DOOR, door("albicini_pantry_back", "Service room", LEAF))],
        ),
        wall(
            [-6.7, 9.8],
            [-6.7, 14.05],
            0.2,
            low,
            [cook, sand],
            &[([12.6, 13.55], DOOR, Open)],
        ),
        wall(
            [-6.7, 9.7],
            [-2.2, 9.7],
            0.2,
            low,
            [white, cook],
            &[([-6.55, -5.6], DOOR, Open)],
        ),
        wall([-2.2, 7.9], [-5.4, 7.9], 0.2, low, [white, white], &[]),
        wall([-5.4, 7.9], [-5.4, 6.9], 0.1, low, [white, white], &[]),
        // Round the sun parlor.
        wall(
            [3.2, 11.15],
            [-3.2, 11.15],
            0.3,
            [PARLOR - 0.1, LOW],
            [plum, hall],
            &[([-0.68, 0.68], TALL, Open)],
        ),
        wall(
            [-3.85, 14.35],
            [-3.85, 9.9],
            0.65,
            [PARLOR - 0.1, LOW],
            [
                Side {
                    floor: Some(FLOOR),
                    ..cook
                },
                paper,
            ],
            &[],
        ),
        wall(
            [3.85, 10.85],
            [3.85, 12.85],
            0.65,
            [PARLOR - 0.1, LOW],
            [hall, paper],
            &[],
        ),
        wall(
            [3.55, 12.85],
            [3.55, 14.35],
            0.35,
            [PARLOR - 0.1, LOW],
            [tile, paper],
            &[],
        ),
        // The upper floor.
        wall(
            [1.95, 10.85],
            [3.85, 10.85],
            0.3,
            up,
            [stair, bed],
            &[(
                [2.2, 3.05],
                [TOP, TOP + 2.1],
                door("albicini_upper_bath", "Upper bedroom", Leaf { left: true, ..LEAF }),
            )],
        ),
        wall([3.85, 11.15], [3.85, 11.95], 0.65, up, [stair, bed], &[]),
        wall(
            [3.55, 11.95],
            [3.55, 13.15],
            0.35,
            up,
            [stair, bed],
            &[(
                [11.98, 12.82],
                [TOP, TOP + 2.1],
                door("albicini_upper", "Upper bedroom", LEAF),
            )],
        ),
        wall(
            [4.75, 9.5],
            [2.15, 9.5],
            0.14,
            up,
            [stair, room(TILE, TOP)],
            &[([2.2, 3.05], [TOP, TOP + 2.1], door("albicini_upper_tub", "Bath", LEAF))],
        ),
    ]
}

/// The wall of the sun parlor with its three arches. Only the doors in the middle one open.
fn arched() -> Run {
    let glass = Leaf {
        id: "albicini_terrace_left",
        label: "Terrace door",
        panes: ALL_GLASS + 2,
        back: false,
        ..LEAF
    };
    wall(
        [3.55, 16.05],
        [-3.55, 16.05],
        0.35,
        [FOOT, LOW],
        [BACK, room(PLUM, PARLOR)],
        &[(
            [-ARCH, ARCH],
            [PARLOR, SPRING],
            Fill::Pair(glass, "albicini_terrace_right"),
        )],
    )
}

pub fn runs() -> Vec<Run> {
    fronts()
        .into_iter()
        .chain(outer())
        .chain(inner())
        .chain([arched()])
        .collect()
}

/// The pieces of the round hall's wall as angles from its middle: they leave out the four ways through.
fn arcs() -> impl Iterator<Item = [f32; 2]> {
    let half = (0.68 / RADIUS).asin();
    (0..4).map(move |i| [i as f32 * PI / 2.0 + half, (i + 1) as f32 * PI / 2.0 - half])
}

fn on_round(turn: f32, r: f32) -> [f32; 2] {
    [ROUND[0] + turn.cos() * r, ROUND[1] + turn.sin() * r]
}

/// The stair: a flight to the right, three winders, and a flight to the back. How far along it each part ends.
const FIRST: [f32; 2] = [2.9, 3.85];
const SECOND: [f32; 2] = [10.75, 12.2];
const STAIR: [f32; 2] = [9.82, 10.75];

/// The height of the stair after so many metres along its middle.
fn climb(far: f32) -> f32 {
    let all = FIRST[1] - FIRST[0] + 0.9 + SECOND[1] - SECOND[0];
    // The first step is already up where it starts, and the last one is down where it ends.
    let (low, high) = (FLOOR + 0.17, TOP - 0.1);
    low + (high - low) * far / all
}

const COUNT: usize = 18;

/// Where an edge of a step crosses the stair, at its outer and its inner side, for a part of its whole length.
fn across(part: f32) -> [[f32; 2]; 2] {
    let [v0, v1] = [STAIR[0] + 0.004, STAIR[1] + 0.03];
    let long = FIRST[1] - FIRST[0];
    let far = part * (long + 0.9 + SECOND[1] - SECOND[0]);
    if far <= long {
        return [[FIRST[0] + far, v0], [FIRST[0] + far, v1]];
    }
    if far >= long + 0.9 {
        let v = SECOND[0] + far - long - 0.9;
        return [[4.744, v], [FIRST[1] + 0.004, v]];
    }
    let t = (far - long) / 0.9;
    [
        if t < 0.5 {
            [FIRST[1] + 1.8 * t * 0.9, v0]
        } else {
            [4.744, v0 + (t - 0.5) * 2.0 * 0.93]
        },
        [FIRST[1] + 0.004, v1],
    ]
}

/// The steps: the plan of each, from the inner end of its front edge, and its height.
fn treads() -> Vec<(Vec<[f32; 2]>, f32)> {
    let v0 = STAIR[0] + 0.004;
    (0..COUNT)
        .map(|i| {
            let (a, b) = (across(i as f32 / COUNT as f32), across((i + 1) as f32 / COUNT as f32));
            let mut plan = vec![a[1], a[0]];
            // The outer corner belongs to the winder that goes round it.
            if a[0][1] == v0 && b[0][1] > v0 {
                plan.push([4.744, v0]);
            }
            plan.push(b[0]);
            if b[1] != a[1] {
                plan.push(b[1]);
            }
            (plan, FLOOR + (TOP - FLOOR) * (i + 1) as f32 / COUNT as f32)
        })
        .collect()
}

pub fn build(m: &mut Model) {
    let (oak, dark) = (Mat::OakFloor, Mat::Concrete);
    for r in [
        [-6.97, 0.03, 6.97, 6.97],
        [-11.17, 2.78, -6.97, 7.17],
        [6.97, 2.78, 11.17, 6.97],
        [-9.47, 7.17, -3.4, 14.32],
        [-9.47, 6.97, -3.4, 7.17],
        [-3.4, 6.97, 3.4, 11.14],
        [3.4, 6.97, 11.17, 14.32],
    ] {
        m.floor(area(r), FLOOR, 0.2, oak, dark);
    }
    m.floor(area([-3.52, 10.9, 3.52, 16.02]), PARLOR, 0.2, Mat::Concrete, dark);
    // Three curved steps down to the sun parlor.
    for (i, r) in [1.55, 1.2].into_iter().enumerate() {
        let half: Vec<_> = (0..=14)
            .map(|k| {
                let t = PI * k as f32 / 14.0;
                [r * t.cos(), 11.15 + r * 0.72 * t.sin()]
            })
            .chain([[-r, 11.03], [r, 11.03]])
            .collect();
        m.floor(
            wound(SITE.outline(&half)),
            PARLOR + 0.173 * (i + 1) as f32,
            0.17,
            Mat::Trim,
            Mat::Trim,
        );
    }
    // The upper floor, open over the stair.
    for r in [
        [-3.52, 10.88, 3.52, 16.02],
        [1.98, 7.63, 5.02, 9.47],
        [1.98, 9.47, 3.1, 10.88],
        [3.52, 12.18, 5.02, 13.12],
    ] {
        m.floor(area(r), TOP, 0.2, oak, Mat::Trim);
    }
    let middle = (STAIR[0] + STAIR[1]) / 2.0;
    let first = climb(FIRST[1] - FIRST[0]);
    let turn = climb(FIRST[1] - FIRST[0] + 0.9);
    m.ramp(
        SITE.at(FIRST[0] + 0.02, middle),
        SITE.at(FIRST[1], middle),
        0.93,
        climb(0.0),
        first,
        0.05,
        Mat::Maroon,
        Mat::Maroon,
    );
    // Each winder is a floor of its own.
    for (plan, y) in treads() {
        let corner = plan.iter().any(|p| p[0] > FIRST[1] + 0.02) && plan.iter().any(|p| p[1] < SECOND[0] - 0.02);
        if corner {
            m.floor(wound(SITE.outline(&plan)), y - 0.012, 0.008, Mat::Maroon, Mat::Maroon);
        }
    }
    m.ramp(
        SITE.at(4.3, SECOND[0]),
        SITE.at(4.3, SECOND[1]),
        0.9,
        turn,
        TOP - 0.1,
        0.05,
        Mat::Maroon,
        Mat::Maroon,
    );
    for run in runs() {
        run.build(m);
    }
}

pub fn draw(s: &mut Scene) {
    for run in fronts().iter().chain(&outer()).chain(&inner()) {
        run.draw(s);
        for h in run.holes.iter().filter(|h| matches!(h.fill, Glass(_))) {
            bars(s, run, h);
        }
    }
    // Over the seams of the front.
    for u in [-1.8, 1.8] {
        slab(
            s,
            ROSE,
            SITE.facing(0.0),
            [u - 0.05, u + 0.05],
            [FOOT, HIGH],
            [-0.02, 0.003],
        );
    }
    arches(s);
    round_hall(s);
    stairs(s);
    floors(s);
    ceilings(s);
    belt(s);
}

/// The bars that divide the panes of a window.
fn bars(s: &mut Scene, run: &Run, h: &Hole) {
    let Glass(cols) = h.fill else { return };
    let (f, d) = (run.front(), -run.thick[0]);
    let ([a, b], [low, high]) = (h.at, h.y);
    let rows = ((high - low) / 0.48).round() as usize;
    let inks = run.sides.map(|l| l.trim);
    let inks = [if matches!(inks[0], C(0xc79b86)) { CREAM } else { inks[0] }, inks[1]];
    let wide = (b - a) / cols as f32;
    for c in 0..cols {
        let (p, q) = (a + wide * c as f32 + 0.03, a + wide * (c + 1) as f32 - 0.03);
        for i in 1..rows {
            let y = low + (high - low) * i as f32 / rows as f32;
            member(s, f, [p, q], [y - 0.012, y + 0.012], d, 0.026, inks);
        }
    }
}

/// A band of cream along the foot of the walls behind, at the floor.
fn belt(s: &mut Scene) {
    for run in outer().iter().filter(|r| r.foot < FLOOR) {
        let (f, long) = (run.front(), run.length());
        for [a, b] in runs::spans(
            [0.0, long],
            run.holes
                .iter()
                .filter(|h| h.y[0] < 45.3)
                .map(|h| [h.at[0] - 0.08, h.at[1] + 0.08]),
        ) {
            slab(s, CREAM, f, [a, b], [44.92, 45.16], [-0.01, 0.028]);
        }
    }
}

/// The wall of the sun parlor: round arches with fans of glass over doors and tall windows.
fn arches(s: &mut Scene) {
    let run = arched();
    let (front, back) = (run.front(), run.back());
    let gaps: Vec<_> = ARCHES
        .iter()
        .map(|u| Gap::new(3.55 - u, ARCH, [PARLOR - 0.03, SPRING + ARCH], ARCH))
        .collect();
    let sides: Vec<_> = gaps
        .iter()
        .map(|g| Gap {
            foot: if (g.u - 3.55).abs() > 0.1 {
                PARLOR + 0.02
            } else {
                g.foot
            },
            ..*g
        })
        .collect();
    brickwork(s, STUCCO, front, [0.0, 7.1], [FOOT, LOW], 0.175, &sides);
    brickwork(s, PLUM, back, [0.012, 7.088], [PARLOR - 0.05, LOW], 0.175, &sides);
    for g in &gaps {
        for (f, ink, d) in [(front, CREAM, 0.012), (back, WHITE, 0.03)] {
            band(s, ink, f, &g.head(0.004), &g.head(0.13), [-0.01, d]);
            for u in [
                [g.u - ARCH - 0.13, g.u - ARCH - 0.004],
                [g.u + ARCH + 0.004, g.u + ARCH + 0.13],
            ] {
                slab(s, ink, f, u, [PARLOR + 0.01, SPRING], [-0.01, d]);
            }
        }
        let d = -0.175;
        let fan: Vec<_> = g
            .head(0.0)
            .into_iter()
            .chain([[g.u + ARCH, SPRING + 0.05], [g.u - ARCH, SPRING + 0.05]])
            .collect();
        prism(s, M(Mat::ClearGlass), front, &fan, [d - 0.004, d + 0.004]);
        band(
            s,
            CREAM,
            front,
            &g.inset(0.07).head(0.0),
            &g.head(0.0),
            [d - 0.035, d + 0.035],
        );
        slab(
            s,
            CREAM,
            front,
            [g.u - ARCH, g.u + ARCH],
            [SPRING, SPRING + 0.08],
            [d - 0.04, d + 0.04],
        );
        for i in 1..6 {
            let t = PI * i as f32 / 6.0;
            let wide = if i == 3 { 0.06 } else { 0.025 };
            bar(
                s,
                CREAM,
                front,
                [g.u, SPRING + 0.06],
                [g.u + 0.74 * t.cos(), SPRING + 0.74 * t.sin()],
                wide,
                [d - 0.02, d + 0.02],
            );
        }
        band(
            s,
            CREAM,
            front,
            &circle(g.u, SPRING, 0.36, 0.0, PI, 12),
            &circle(g.u, SPRING, 0.385, 0.0, PI, 12),
            [d - 0.018, d + 0.018],
        );
        if (g.u - 3.55).abs() > 0.1 {
            let y = [PARLOR + 0.02, SPRING];
            slab(
                s,
                M(Mat::ClearGlass),
                front,
                [g.u - ARCH + 0.03, g.u + ARCH - 0.03],
                y,
                [d - 0.004, d + 0.004],
            );
            for u in [-ARCH + 0.05, 0.0, ARCH - 0.05] {
                slab(
                    s,
                    CREAM,
                    front,
                    [g.u + u - 0.05, g.u + u + 0.05],
                    y,
                    [d - 0.035, d + 0.035],
                );
            }
            for y in [
                [PARLOR + 0.02, PARLOR + 0.24],
                [PARLOR + 0.85, PARLOR + 0.88],
                [PARLOR + 1.38, PARLOR + 1.41],
                [PARLOR + 1.91, PARLOR + 1.94],
            ] {
                slab(
                    s,
                    CREAM,
                    front,
                    [g.u - ARCH + 0.1, g.u + ARCH - 0.1],
                    y,
                    [d - 0.024, d + 0.024],
                );
            }
            for u in [-0.39, 0.39] {
                slab(
                    s,
                    CREAM,
                    front,
                    [g.u + u - 0.013, g.u + u + 0.013],
                    y,
                    [d - 0.022, d + 0.022],
                );
            }
            slab(
                s,
                CREAM,
                front,
                [g.u - ARCH - 0.16, g.u + ARCH + 0.16],
                [PARLOR - 0.1, PARLOR + 0.018],
                [-0.01, 0.07],
            );
        }
    }
    // Lanterns between the arches.
    for u in [2.52, 4.58] {
        slab(s, BLACK, front, [u - 0.03, u + 0.03], [47.0, 47.2], [0.0, 0.1]);
        slab(
            s,
            C(0xd8c890),
            front,
            [u - 0.05, u + 0.05],
            [46.82, 47.04],
            [0.05, 0.15],
        );
        slab(s, BLACK, front, [u - 0.065, u + 0.065], [47.04, 47.07], [0.035, 0.165]);
    }
}

/// The round hall: its wall with eight niches of marbled paper, a rail at the height of a chair, and the dome with its skylight.
fn round_hall(s: &mut Scene) {
    let place = |turn: f32, r: f32, y: f32| {
        let [u, v] = on_round(turn, r);
        SITE.p3(u, y, v)
    };
    let middle = SITE.p3(ROUND[0], 47.0, ROUND[1]);
    let sheet = |s: &mut Scene, ink: Ink, [a, b]: [f32; 2], r: f32, [low, high]: [f32; 2]| {
        sheet3(
            s,
            ink,
            &[place(a, r, low), place(b, r, low), place(b, r, high), place(a, r, high)],
            middle,
        );
    };
    let (niche, foot, spring) = (0.36_f32, FLOOR + 0.98, FLOOR + 2.05);
    let steps = 16;
    for [a, b] in arcs() {
        let centre = (a + b) / 2.0;
        let half = (niche / RADIUS).asin();
        // The plain wall, and what is over and under the niche.
        for [p, q] in [[a, centre - half], [centre + half, b]] {
            for i in 0..6 {
                let at = |k: usize| p + (q - p) * k as f32 / 6.0;
                sheet(s, HALL, [at(i), at(i + 1)], RADIUS, [FLOOR, CORNICE]);
            }
        }
        for i in 0..steps {
            let t = |k: usize| -1.0 + 2.0 * k as f32 / steps as f32;
            let turn = |k: usize| centre + half * t(k);
            let head = |k: usize| spring + niche * (1.0 - t(k) * t(k)).max(0.0).sqrt();
            let (p, q) = (turn(i), turn(i + 1));
            sheet(s, HALL, [p, q], RADIUS, [FLOOR, foot]);
            sheet3(
                s,
                HALL,
                &[
                    place(p, RADIUS, head(i)),
                    place(q, RADIUS, head(i + 1)),
                    place(q, RADIUS, CORNICE),
                    place(p, RADIUS, CORNICE),
                ],
                middle,
            );
            // The hollow of the niche goes in as half a circle does.
            let deep = |k: usize| RADIUS + 0.27 * (1.0 - t(k) * t(k)).max(0.0).sqrt();
            let ink = [C(0x8a6034), C(0x9d7443), C(0x7a5531)][(i * 5 + (a * 3.0) as usize) % 3];
            sheet3(
                s,
                ink,
                &[
                    place(p, deep(i), foot),
                    place(q, deep(i + 1), foot),
                    place(q, deep(i + 1), head(i + 1)),
                    place(p, deep(i), head(i)),
                ],
                middle,
            );
            for k in 0..5 {
                // The swirls of the marbling.
                let y = foot + 0.12 + 0.24 * k as f32 + 0.05 * ((i * 2 + k * 3) % 5) as f32;
                sheet3(
                    s,
                    C(0xb08a55),
                    &[
                        place(p, deep(i) - 0.004, y),
                        place(q, deep(i + 1) - 0.004, y + 0.05),
                        place(q, deep(i + 1) - 0.004, y + 0.075),
                        place(p, deep(i) - 0.004, y + 0.02),
                    ],
                    middle,
                );
            }
            sheet3(
                s,
                WHITE,
                &[
                    place(p, RADIUS, foot),
                    place(q, RADIUS, foot),
                    place(q, deep(i + 1), foot),
                    place(p, deep(i), foot),
                ],
                middle + Vec3::Y * 50.0,
            );
            sheet3(
                s,
                C(0x6f4c2b),
                &[
                    place(p, RADIUS, head(i)),
                    place(q, RADIUS, head(i + 1)),
                    place(q, deep(i + 1), head(i + 1)),
                    place(p, deep(i), head(i)),
                ],
                middle - Vec3::Y * 3.0,
            );
        }
        // The skirting and the rail.
        for i in 0..12 {
            let at = |k: usize| a + (b - a) * k as f32 / 12.0;
            for (r, y) in [
                (RADIUS - 0.018, [FLOOR, FLOOR + 0.17]),
                (RADIUS - 0.03, [FLOOR + 0.86, FLOOR + 0.93]),
            ] {
                sheet(s, WHITE, [at(i), at(i + 1)], r, y);
                sheet3(
                    s,
                    WHITE,
                    &[
                        place(at(i), r, y[1]),
                        place(at(i + 1), r, y[1]),
                        place(at(i + 1), RADIUS, y[1]),
                        place(at(i), RADIUS, y[1]),
                    ],
                    middle + Vec3::Y * 500.0,
                );
            }
        }
        // The frames of the ways through, and the depth of the wall there.
        for (turn, way) in [(a, 1.0), (b, -1.0)] {
            let edge = 0.07;
            sheet(
                s,
                WHITE,
                [turn, turn + way * edge],
                RADIUS - 0.02,
                [FLOOR, TALL[1] + 0.12],
            );
            let across = [
                place(turn, RADIUS - 0.02, FLOOR),
                place(turn, RADIUS + 0.3, FLOOR),
                place(turn, RADIUS + 0.3, TALL[1]),
                place(turn, RADIUS - 0.02, TALL[1]),
            ];
            sheet3(
                s,
                WHITE,
                &across,
                across[0] + (place(turn - way * 0.3, RADIUS, FLOOR) - place(turn, RADIUS, FLOOR)) * 500.0,
            );
        }
    }
    let half = (0.68 / RADIUS).asin();
    for i in 0..4 {
        let turn = i as f32 * PI / 2.0;
        let head = TALL[1] - 0.012;
        for k in 0..6 {
            let at = |k: usize| turn - half + 2.0 * half * k as f32 / 6.0;
            sheet(s, HALL, [at(k), at(k + 1)], RADIUS, [head, CORNICE]);
            sheet(s, WHITE, [at(k), at(k + 1)], RADIUS - 0.02, [head, TALL[1] + 0.12]);
            sheet3(
                s,
                WHITE,
                &[
                    place(at(k), RADIUS - 0.02, head),
                    place(at(k + 1), RADIUS - 0.02, head),
                    place(at(k + 1), RADIUS + 0.3, head),
                    place(at(k), RADIUS + 0.3, head),
                ],
                middle - Vec3::Y * 50.0,
            );
        }
    }
    // The mouldings step in to the dome, which is painted like the sky.
    let sky = C(0xa9c6c9);
    let rings = [
        (CORNICE - 0.12, RADIUS, WHITE),
        (CORNICE - 0.1, RADIUS - 0.06, WHITE),
        (CORNICE + 0.05, RADIUS - 0.08, WHITE),
        (CORNICE + 0.08, RADIUS - 0.18, WHITE),
        (CORNICE + 0.26, RADIUS - 0.2, WHITE),
        (CORNICE + 0.3, RADIUS - 0.36, WHITE),
        (CORNICE + 0.42, RADIUS - 0.38, WHITE),
        (CORNICE + 0.45, RADIUS - 0.45, sky),
        (49.35, 1.38, sky),
        (49.75, 1.1, sky),
        (50.0, 0.8, sky),
        (50.12, 0.5, WHITE),
        (50.1, 0.42, WHITE),
        (50.62, 0.4, WHITE),
    ];
    for w in rings.windows(2) {
        for i in 0..32 {
            let at = |k: usize| k as f32 * TAU / 32.0;
            let corners = [
                place(at(i), w[0].1, w[0].0),
                place(at(i + 1), w[0].1, w[0].0),
                place(at(i + 1), w[1].1, w[1].0),
                place(at(i), w[1].1, w[1].0),
            ];
            sheet3(s, w[0].2, &corners, middle + Vec3::Y * (w[0].0 - 47.5));
        }
    }
    // The glass and its web of iron.
    let web = |k: usize, r: f32| place(k as f32 * TAU / 12.0, r, 50.55);
    for k in 0..12 {
        sheet3(s, C(0xbcd4ea), &[web(k, 0.0), web(k, 0.4), web(k + 1, 0.4)], middle);
        beam(
            s,
            BLACK,
            web(k, 0.0) - Vec3::Y * 0.02,
            web(k, 0.4) - Vec3::Y * 0.02,
            [0.012, 0.012],
        );
        for r in [0.13, 0.26] {
            beam(
                s,
                BLACK,
                web(k, r) - Vec3::Y * 0.02,
                web(k + 1, r) - Vec3::Y * 0.02,
                [0.01, 0.01],
            );
        }
    }
}

/// The steps of the stair with their red carpet, the rail, and the balusters of the gallery.
fn stairs(s: &mut Scene) {
    let (red, side) = (C(0x9c1f2c), C(0x7d1822));
    let all = FIRST[1] - FIRST[0] + 0.9 + SECOND[1] - SECOND[0];
    let rise = (TOP - FLOOR) / COUNT as f32;
    for (i, (plan, y)) in treads().into_iter().enumerate() {
        SITE.level(s, red, &plan, y - 0.004, true);
        let (p, q) = (plan[1], plan[0]);
        let next = across((i + 1) as f32 / COUNT as f32);
        let back = (SITE.at(p[0], p[1]) + SITE.at(q[0], q[1])) / 2.0
            - (SITE.at(next[0][0], next[0][1]) + SITE.at(next[1][0], next[1][1])) / 2.0;
        let riser = [
            SITE.p3(p[0], y - rise - 0.01, p[1]),
            SITE.p3(q[0], y - rise - 0.01, q[1]),
            SITE.p3(q[0], y - 0.004, q[1]),
            SITE.p3(p[0], y - 0.004, p[1]),
        ];
        sheet3(
            s,
            side,
            &riser,
            riser[0] + Vec3::new(back.x, 0.0, back.y).normalize() * 500.0,
        );
    }
    SITE.cuboid(s, WHITE, [3.8, 3.92], [FLOOR, 48.0], [10.73, 10.846]);
    // The rail along the outer wall.
    let hold = |u: f32, v: f32, far: f32| SITE.p3(u, climb(far) + 0.85, v);
    beam(
        s,
        WHITE,
        hold(3.1, STAIR[0] + 0.06, 0.3),
        hold(4.68, STAIR[0] + 0.06, 1.4),
        [0.05, 0.05],
    );
    beam(
        s,
        WHITE,
        hold(4.69, STAIR[0] + 0.06, 1.42),
        hold(4.69, SECOND[1], all),
        [0.05, 0.05],
    );
    // The gallery's edge.
    SITE.cuboid(s, WHITE, [3.09, 3.17], [TOP + 0.9, TOP + 0.96], [9.52, 10.83]);
    SITE.cuboid(s, WHITE, [3.102, 3.16], [LOW - 0.1, TOP + 0.08], [9.52, 10.83]);
    for i in 0..10 {
        let v = 9.6 + 0.13 * i as f32;
        SITE.cuboid(
            s,
            WHITE,
            [3.115, 3.145],
            [TOP + 0.08, TOP + 0.9],
            [v - 0.015, v + 0.015],
        );
    }
}

/// Marble with small black diamonds in the halls and the sun parlor, carpet, tiles, and the vinyl of the pantry.
fn floors(s: &mut Scene) {
    let y = FLOOR + 0.012;
    let sheet = |s: &mut Scene, ink: Ink, [u0, v0, u1, v1]: [f32; 4], y: f32| {
        SITE.level(s, ink, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y, true)
    };
    marble(s, [-1.69, 0.31, 1.69, 6.76], y, |_| true);
    marble(s, [-1.95, 6.95, 1.95, 11.13], y, |p| {
        p.distance(Vec2::from(ROUND)) < RADIUS + 0.03 || p.x.abs() < 0.67
    });
    sheet(s, C(0xe2ddd0), [-0.68, 6.7, 0.68, 7.2], y - 0.003);
    let disc: Vec<_> = (0..40).map(|i| on_round(i as f32 * TAU / 40.0, RADIUS)).collect();
    SITE.level(s, C(0xe2ddd0), &disc, y - 0.002, true);
    sheet(s, C(0xe2ddd0), [-0.68, 10.7, 0.68, 11.14], y - 0.003);
    marble(s, [-3.2, 11.16, 3.2, 15.7], PARLOR + 0.012, |p| {
        p.distance(Vec2::new(0.0, 11.15)) > 1.6 || p.y > 12.3
    });
    let red = C(0x9c1f2c);
    sheet(s, red, [1.99, 8.23, 2.2, 9.57], y);
    sheet(s, red, [2.2, 7.91, 7.99, 9.69], y);
    sheet(s, red, [2.2, 9.69, 3.1, 9.83], y);
    checks(s, [8.21, 7.91, 10.89, 9.69], y, 0.12, [C(0xc48c9a), C(0xb77f8e)]);
    checks(s, [5.06, 9.91, 6.74, 14.04], y, 0.15, [C(0x9fbcae), C(0x94b0a3)]);
    checks(s, [3.56, 13.16, 5.06, 14.04], y, 0.15, [C(0x9fbcae), C(0x94b0a3)]);
    checks(s, [-6.69, 6.91, -5.41, 7.91], y, 0.3, [C(0xd3ccba), C(0xc3bfae)]);
    checks(s, [-6.69, 7.91, -2.21, 9.69], y, 0.3, [C(0xd3ccba), C(0xc3bfae)]);
    checks(s, [-6.69, 9.91, -3.86, 14.04], y, 0.1, [C(0xc9ccca), C(0x6f7f92)]);
    checks(s, [-9.19, 7.21, -6.91, 14.04], y, 0.3, [C(0xb1a690), C(0xa89c86)]);
    checks(
        s,
        [2.16, 7.81, 4.74, 9.39],
        TOP + 0.012,
        0.15,
        [C(0xc9cbc2), C(0xb7bcb2)],
    );
    sheet(s, C(0xb3a78c), [-3.19, 11.16, 3.19, 15.69], TOP + 0.012);
    // The porticoes are paved with broken tiles.
    for [u0, u1] in [[-10.88, -7.01], [7.01, 10.88]] {
        checks(
            s,
            [u0, 0.32, u1, 2.74],
            PORTICO + 0.012,
            0.22,
            [C(0x8a4c3a), C(0x9a5b46)],
        );
    }
}

/// Squares of white marble with a small black diamond at each corner, where `within` says so.
fn marble(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], y: f32, within: impl Fn(Vec2) -> bool) {
    let step = 0.5;
    let (across, along) = (((u1 - u0) / step).ceil() as i32, ((v1 - v0) / step).ceil() as i32);
    let whites = [C(0xe5e0d4), C(0xdfd9cb), C(0xe9e5da)];
    for i in 0..across {
        for j in 0..along {
            let (a, b) = (u0 + step * i as f32, v0 + step * j as f32);
            let (c, d) = ((a + step).min(u1), (b + step).min(v1));
            if [[a, b], [c, b], [c, d], [a, d]].iter().all(|p| within(Vec2::from(*p))) {
                SITE.level(
                    s,
                    whites[(i * 7 + j * 5) as usize % 3],
                    &[
                        [a + 0.002, b + 0.002],
                        [c - 0.002, b + 0.002],
                        [c - 0.002, d - 0.002],
                        [a + 0.002, d - 0.002],
                    ],
                    y,
                    true,
                );
            }
            if i > 0 && j > 0 && within(Vec2::new(a, b)) {
                SITE.level(
                    s,
                    BLACK,
                    &[[a - 0.055, b], [a, b - 0.055], [a + 0.055, b], [a, b + 0.055]],
                    y + 0.003,
                    true,
                );
            }
        }
    }
}

fn checks(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], y: f32, size: f32, inks: [Ink; 2]) {
    let (across, along) = (
        ((u1 - u0) / size).round().max(1.0) as usize,
        ((v1 - v0) / size).round().max(1.0) as usize,
    );
    let (a, b) = ((u1 - u0) / across as f32, (v1 - v0) / along as f32);
    for i in 0..across {
        for j in 0..along {
            let (u, v) = (u0 + a * i as f32, v0 + b * j as f32);
            SITE.level(
                s,
                inks[(i + j) % 2],
                &[[u, v], [u + a, v], [u + a, v + b], [u, v + b]],
                y,
                true,
            );
        }
    }
}

/// A ceiling that curves in from a cornice on all sides to a flat middle with a moulding round it.
fn cove(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2], deep: f32) {
    let ink = C(0xe3dfd6);
    let at = |t: f32| {
        let a = t * PI / 2.0;
        (deep * (1.0 - a.cos()), low + (high - low) * a.sin())
    };
    let ring = |inset: f32, y: f32| {
        [
            [u0 + inset, v0 + inset],
            [u1 - inset, v0 + inset],
            [u1 - inset, v1 - inset],
            [u0 + inset, v1 - inset],
        ]
        .map(|[u, v]| SITE.p3(u, y, v))
    };
    let middle = SITE.p3((u0 + u1) / 2.0, low - 2.0, (v0 + v1) / 2.0);
    let steps = 5;
    for k in 0..steps {
        let ((d0, y0), (d1, y1)) = (at(k as f32 / steps as f32), at((k + 1) as f32 / steps as f32));
        let (a, b) = (ring(d0, y0), ring(d1, y1));
        for i in 0..4 {
            let j = (i + 1) % 4;
            sheet3(s, ink, &[a[i], a[j], b[j], b[i]], middle);
        }
    }
    let flat = ring(deep, high);
    sheet3(s, ink, &flat, middle);
    let line = [
        [u0 + deep, v0 + deep],
        [u1 - deep, v0 + deep],
        [u1 - deep, v1 - deep],
        [u0 + deep, v1 - deep],
        [u0 + deep, v0 + deep],
    ];
    for w in line.windows(2) {
        let (a, b) = (
            SITE.p3(w[0][0], high - 0.02, w[0][1]),
            SITE.p3(w[1][0], high - 0.02, w[1][1]),
        );
        beam(s, WHITE, a, b, [0.1, 0.05]);
    }
    cornice(s, [u0, v0, u1, v1], low);
}

/// A moulding round a room, under its ceiling.
fn cornice(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], y: f32) {
    for (deep, low, high) in [(0.05, y - 0.16, y - 0.07), (0.1, y - 0.07, y - 0.004)] {
        SITE.cuboid(s, WHITE, [u0, u1], [low, high], [v0, v0 + deep]);
        SITE.cuboid(s, WHITE, [u0, u1], [low, high], [v1 - deep, v1]);
        SITE.cuboid(s, WHITE, [u0, u0 + deep], [low, high], [v0 + deep, v1 - deep]);
        SITE.cuboid(s, WHITE, [u1 - deep, u1], [low, high], [v0 + deep, v1 - deep]);
    }
}

fn ceilings(s: &mut Scene) {
    cove(s, [-6.7, 0.3, -1.9, 6.7], [CORNICE, 49.75], 1.25);
    cove(s, [1.9, 0.3, 6.7, 6.7], [CORNICE, 49.75], 1.25);
    // The entrance hall is vaulted, with the oval window in its end.
    let (low, rise) = (CORNICE + 0.35, 1.3);
    let line: Vec<_> = (0..=12)
        .map(|i| {
            let t = PI * i as f32 / 12.0;
            [-1.7 * t.cos(), low + rise * t.sin()]
        })
        .collect();
    for w in line.windows(2) {
        let sheet = [
            SITE.p3(w[0][0], w[0][1], 0.29),
            SITE.p3(w[1][0], w[1][1], 0.29),
            SITE.p3(w[1][0], w[1][1], 6.76),
            SITE.p3(w[0][0], w[0][1], 6.76),
        ];
        sheet3(s, C(0xe3dfd6), &sheet, SITE.p3(0.0, 46.0, 3.5));
    }
    for (u, way) in [(-1.7, 1.0), (1.7, -1.0)] {
        let sheet = [
            SITE.p3(u, CORNICE, 0.3),
            SITE.p3(u, low, 0.3),
            SITE.p3(u, low, 6.75),
            SITE.p3(u, CORNICE, 6.75),
        ];
        sheet3(s, HALL, &sheet, sheet[0] + SITE.turned(Vec2::X) * way * 500.0);
        for (deep, y) in [
            (0.05, [CORNICE + 0.1, CORNICE + 0.2]),
            (0.1, [CORNICE + 0.2, CORNICE + 0.28]),
        ] {
            let u = [u, u + way * deep];
            SITE.cuboid(s, WHITE, [u[0].min(u[1]), u[0].max(u[1])], y, [0.31, 6.74]);
        }
    }
    let ink = C(0xe0dbd0);
    let flat = |s: &mut Scene, ink: Ink, r: [f32; 4], y: f32, edge: bool| {
        let [u0, v0, u1, v1] = r;
        SITE.level(s, ink, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y - 0.002, false);
        if edge {
            cornice(s, r, y);
        }
    };
    for r in [
        [2.2, 7.9, 8.0, 9.7],
        [8.2, 7.9, 10.9, 9.7],
        [6.95, 9.9, 10.9, 14.05],
        [5.05, 9.9, 6.75, 14.05],
        [-9.2, 7.2, -6.9, 14.05],
        [-6.7, 9.9, -3.85, 14.05],
    ] {
        flat(s, ink, r, CEILING, r[0] > 2.0 && r[2] < 8.1 || r[2] > 10.0);
    }
    flat(s, ink, [3.55, 13.15, 5.05, 14.05], CEILING, false);
    flat(s, C(0xcdbf94), [-6.7, 6.9, -5.4, 7.9], CEILING, false);
    flat(s, C(0xcdbf94), [-6.7, 7.9, -2.2, 9.7], CEILING, false);
    flat(s, ink, [7.0, 3.05, 10.9, 7.7], CEILING, true);
    flat(s, ink, [-10.9, 3.05, -7.0, 6.9], CEILING, true);
    flat(s, ink, [-3.2, 11.15, 3.2, 15.7], LOW - 0.02, true);
    flat(s, ink, [-3.2, 11.15, 3.2, 15.7], ATTIC - 0.3, true);
    flat(s, ink, [2.15, 7.8, 4.75, 12.85], ATTIC - 0.3, false);
    for [u0, u1] in [[-10.9, -7.0], [7.0, 10.9]] {
        flat(s, RUST, [u0, 0.3, u1, 2.75], HIGH - 0.25, false);
    }
}
