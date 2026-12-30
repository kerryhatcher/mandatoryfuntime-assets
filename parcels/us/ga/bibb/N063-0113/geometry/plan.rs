//! The walls, floors, windows, both stairs and both porches. Places are `[u, v]`.

use super::{
    runs::{
        Fill::{self, Glass, Open},
        Hole, Kind, Leaf, Run, Side, member, spans,
    },
    *,
};

const OUT: Side = Side {
    wall: SIDING,
    trim: WHITE,
    kind: Kind::Plain,
    floor: None,
};

const fn room(wall: Ink) -> Side {
    Side {
        wall,
        trim: WHITE,
        kind: Kind::Plain,
        floor: Some(FLOOR),
    }
}
const fn above(wall: Ink) -> Side {
    Side {
        floor: Some(UPPER),
        ..room(wall)
    }
}
/// The walls of the hall over its white boards.
const GREEN: Ink = C(0x5f6b58);
pub const HALL: Side = room(GREEN);
pub const FRONT: Side = room(C(0x76463c));
pub const PARLOR: Side = room(C(0x4b5a68));
pub const DINING: Side = room(C(0x5b4148));
/// Walls of level boards, painted white.
const BOARDS: Ink = C(0xd9d7ca);
pub const REST: Side = room(BOARDS);
const COOK: Side = room(C(0xd8cfae));
const WASH: Side = room(C(0xcfd8d6));
const STORE: Side = room(C(0xd6d2c4));
const LANDING: Side = above(C(0xcfc8b2));
pub const BED: [Side; 5] = [
    above(C(0x3d4a5c)),
    above(C(0xb7bfa6)),
    above(C(0x5a6650)),
    above(C(0xc9b9a4)),
    above(C(0xb4c1c8)),
];
const BATH: Side = above(C(0xd3dad8));

const T: f32 = 0.16;
const THIN: f32 = 0.12;
const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: false,
    open: false,
};
const WAY: [f32; 2] = [0.0, 2.1];
/// The windows: those down to the floor of the porch, the pair of the front parlor, and the others below and above.
const LONG: [f32; 2] = [0.1, 2.65];
const PAIR: [f32; 2] = [0.35, 2.65];
const TALL: [f32; 2] = [0.65, 2.65];
const TOP: [f32; 2] = [0.55, 2.4];
const REAR: [f32; 2] = [0.85, 2.4];

const fn door(id: &'static str, label: &'static str, open: bool) -> Fill {
    Fill::Door(Leaf {
        id,
        label,
        open,
        ..LEAF
    })
}

const fn other(id: &'static str, label: &'static str, open: bool) -> Fill {
    Fill::Door(Leaf {
        id,
        label,
        open,
        left: true,
        ..LEAF
    })
}

/// A wall whose front goes from `a` to `b`, from left to right as seen from in front of it, with its thickness behind that
/// line. Its openings are given by where they are along `u` or `v`, or in metres from `a` in a slanting wall, and by heights
/// over the floor of the room behind it.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    [foot, high]: [f32; 2],
    holes: &[([f32; 2], [f32; 2], Fill)],
) -> Run {
    let slant = a[0] != b[0] && a[1] != b[1];
    let axis = usize::from(a[0] == b[0]);
    let along = |x: f32| if slant { x } else { (x - a[axis]).abs() };
    let floor = sides[1].floor.unwrap_or(FLOOR);
    let holes = holes
        .iter()
        .map(|&(ends, y, fill)| {
            let [p, q] = ends.map(along);
            Hole {
                at: [p.min(q), p.max(q)],
                y: y.map(|y| floor + y),
                fill,
            }
        })
        .collect();
    let thick = if sides[0].floor.is_none() { T } else { THIN };
    let base = (sides[0].floor.is_none() && foot < FLOOR).then_some((FLOOR - 0.3, BRICK));
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides,
        thick: if thick == THIN {
            [0.052, 0.068]
        } else {
            [thick / 2.0; 2]
        },
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base,
        holes,
    }
}

fn under(run: Run, crown: &[[f32; 2]]) -> Run {
    let low = [crown[0][1], crown[crown.len() - 1][1]];
    Run {
        high: run.high.min(low[0]).min(low[1]),
        crown: crown.to_vec(),
        ..run
    }
}

/// The outer walls, and whether their windows have shutters.
fn outer() -> Vec<(Run, bool)> {
    let (low, up) = ([FOOT, UPPER - 0.02], [UPPER - 0.02, 71.65]);
    let back = |high: f32| [UPPER - 0.02, high];
    let glass = |id, label, mat| {
        Fill::Door(Leaf {
            id,
            label,
            mat,
            panes: 4,
            ..LEAF
        })
    };
    vec![
        // Below: the room with the cut corner, and the wing at its right.
        (
            wall(
                [4.02, 0.0],
                [8.3, 0.0],
                [OUT, FRONT],
                low,
                &[([5.65, 6.5], PAIR, Glass(1)), ([6.68, 7.53], PAIR, Glass(1))],
            ),
            true,
        ),
        (
            wall(
                [8.3, 0.0],
                [9.5, 1.12],
                [OUT, FRONT],
                low,
                &[([0.42, 1.22], LONG, Glass(1))],
            ),
            false,
        ),
        (wall([9.5, 1.12], [9.5, 4.85], [OUT, FRONT], low, &[]), false),
        (
            wall(
                [9.5, 4.85],
                [11.76, 4.85],
                [OUT, PARLOR],
                low,
                &[([10.2, 11.1], LONG, Glass(1))],
            ),
            false,
        ),
        (
            wall(
                [11.76, 4.85],
                [11.76, 9.63],
                [OUT, PARLOR],
                low,
                &[([6.3, 7.15], TALL, Glass(1)), ([7.33, 8.18], TALL, Glass(1))],
            ),
            true,
        ),
        (wall([11.76, 9.63], [11.2, 9.63], [OUT, PARLOR], low, &[]), false),
        (
            wall(
                [11.2, 9.63],
                [11.2, 14.83],
                [OUT, REST],
                low,
                &[([11.2, 12.05], TALL, Glass(1)), ([13.35, 14.2], TALL, Glass(1))],
            ),
            false,
        ),
        // The front door and the entry, then the hall's end and the dining room with its bay.
        (
            wall(
                [0.93, 2.42],
                [4.02, 2.42],
                [OUT, HALL],
                low,
                &[
                    (
                        [2.08, 3.02],
                        [0.0, 2.15],
                        Fill::Door(Leaf {
                            id: "holt_front",
                            label: "Front door",
                            mat: Mat::Bark,
                            panes: 2,
                            left: true,
                            ..LEAF
                        }),
                    ),
                    ([2.08, 3.02], [2.29, 2.68], Glass(5)),
                ],
            ),
            false,
        ),
        (wall([4.02, 2.42], [4.02, 0.0], [OUT, FRONT], low, &[]), false),
        (wall([0.93, 4.85], [0.93, 2.42], [OUT, HALL], low, &[]), false),
        (wall([0.0, 4.85], [0.93, 4.85], [OUT, HALL], low, &[]), false),
        (
            wall(
                [0.0, 9.63],
                [0.0, 4.85],
                [OUT, HALL],
                low,
                &[([8.95, 8.1], TALL, Glass(1)), ([6.35, 5.5], TALL, Glass(1))],
            ),
            true,
        ),
        (wall([0.93, 9.63], [0.0, 9.63], [OUT, HALL], low, &[]), false),
        (
            wall(
                [0.93, 12.0],
                [0.93, 9.63],
                [OUT, DINING],
                [FOOT, UPPER - 0.03],
                &[([BAY[3], BAY[1]], [0.0, 2.72], Open)],
            ),
            false,
        ),
        (
            wall(
                [BAY[0], BAY[1]],
                [0.93, BAY[1]],
                [OUT, DINING],
                [FLOOR - 0.35, 67.6],
                &[([0.4, 0.72], [0.5, 2.5], Glass(1))],
            ),
            false,
        ),
        (
            wall(
                [BAY[0], BAY[3]],
                [BAY[0], BAY[1]],
                [OUT, DINING],
                [FLOOR - 0.35, 67.6],
                &[
                    ([11.58, 10.94], [0.5, 2.5], Glass(1)),
                    ([10.76, 10.12], [0.5, 2.5], Glass(1)),
                ],
            ),
            false,
        ),
        (
            wall(
                [0.93, BAY[3]],
                [BAY[0], BAY[3]],
                [OUT, DINING],
                [FLOOR - 0.35, 67.6],
                &[([0.72, 0.4], [0.5, 2.5], Glass(1))],
            ),
            false,
        ),
        // The wing behind, once a kitchen of its own, with the porch cut out of its corner.
        (wall([0.45, 12.0], [0.93, 12.0], [OUT, COOK], [FOOT, 68.2], &[]), false),
        (
            wall(
                [0.45, 22.1],
                [0.45, 12.0],
                [OUT, COOK],
                [FOOT, 68.2],
                &[
                    ([18.9, 18.15], [0.95, 2.1], Glass(1)),
                    ([18.0, 17.25], [0.95, 2.1], Glass(1)),
                ],
            ),
            false,
        ),
        (
            under(
                wall(
                    [5.2, 22.1],
                    [0.45, 22.1],
                    [OUT, COOK],
                    [FOOT, 68.2],
                    &[([3.4, 2.5], [0.65, 2.15], Glass(1))],
                ),
                &[[0.0, 68.3], [2.1, 69.18], [4.75, 68.2]],
            ),
            false,
        ),
        (
            wall(
                [5.2, 17.9],
                [5.2, 22.1],
                [OUT, COOK],
                [FOOT, 68.28],
                &[
                    ([18.15, 18.5], [1.2, 2.05], Glass(1)),
                    ([18.95, 19.9], WAY, glass("holt_kitchen_out", "Kitchen door", Mat::Trim)),
                    ([20.55, 21.3], [0.95, 2.05], Glass(1)),
                ],
            ),
            false,
        ),
        (
            wall(
                [7.2, 17.9],
                [5.2, 17.9],
                [OUT, STORE],
                [FOOT, 67.4],
                &[([6.55, 5.6], WAY, glass("holt_back", "Back door", Mat::Bark))],
            ),
            false,
        ),
        (wall([7.2, 17.4], [7.2, 17.9], [OUT, STORE], [FOOT, 67.25], &[]), false),
        (wall([11.6, 17.4], [7.2, 17.4], [OUT, STORE], [FOOT, 67.25], &[]), false),
        (
            under(
                wall(
                    [11.6, 14.83],
                    [11.6, 17.4],
                    [OUT, STORE],
                    [FOOT, 67.25],
                    &[([15.6, 16.4], [0.95, 2.15], Glass(1))],
                ),
                &[[0.0, 68.12], [2.57, 67.27]],
            ),
            false,
        ),
        (
            wall([11.2, 14.83], [11.6, 14.83], [OUT, STORE], [FOOT, 68.1], &[]),
            false,
        ),
        // Above. The corner is cut off here too, under the corner of the gable.
        (
            wall(
                [4.02, 0.0],
                [8.3, 0.0],
                [OUT, BED[0]],
                up,
                &[([5.65, 6.5], TOP, Glass(1)), ([6.68, 7.53], TOP, Glass(1))],
            ),
            true,
        ),
        (wall([8.3, 0.0], [9.5, 1.12], [OUT, BED[0]], up, &[]), false),
        (wall([9.5, 1.12], [9.5, 4.85], [OUT, BED[0]], up, &[]), false),
        (
            wall(
                [4.02, 2.42],
                [4.02, 0.0],
                [OUT, BED[0]],
                up,
                &[
                    (
                        [2.2, 1.3],
                        [0.0, 2.05],
                        Fill::Door(Leaf {
                            id: "holt_porch_above",
                            label: "Sleeping porch",
                            panes: 8,
                            back: true,
                            ..LEAF
                        }),
                    ),
                    ([2.2, 1.3], [2.19, 2.55], Glass(3)),
                ],
            ),
            false,
        ),
        (
            wall(
                [9.5, 4.85],
                [11.76, 4.85],
                [OUT, BED[2]],
                up,
                &[([10.2, 11.1], TOP, Glass(1))],
            ),
            true,
        ),
        (
            under(
                wall(
                    [11.76, 4.85],
                    [11.76, 9.63],
                    [OUT, BED[2]],
                    up,
                    &[([6.3, 7.15], TOP, Glass(1)), ([7.33, 8.18], TOP, Glass(1))],
                ),
                &[[0.0, 71.85], [2.5, 73.6], [4.05, 72.5], [4.78, 72.3]],
            ),
            true,
        ),
        (
            wall([11.76, 9.63], [11.2, 9.63], [OUT, BED[2]], back(72.25), &[]),
            false,
        ),
        (
            under(
                wall(
                    [11.2, 9.63],
                    [11.2, 14.83],
                    [OUT, BED[3]],
                    back(71.1),
                    &[([11.2, 12.05], REAR, Glass(1)), ([13.35, 14.2], REAR, Glass(1))],
                ),
                &[[0.0, 72.3], [5.2, 71.1]],
            ),
            false,
        ),
        (
            wall(
                [11.2, 14.83],
                [6.72, 14.83],
                [OUT, BED[3]],
                back(71.1),
                &[([10.7, 9.85], REAR, Glass(1)), ([8.4, 7.55], REAR, Glass(1))],
            ),
            false,
        ),
        (
            wall(
                [6.72, 14.83],
                [5.15, 14.83],
                [OUT, BATH],
                back(71.1),
                &[([6.4, 5.65], [1.1, 2.4], Glass(1))],
            ),
            false,
        ),
        (
            wall(
                [5.15, 14.83],
                [0.93, 14.83],
                [OUT, BED[4]],
                back(71.1),
                &[([4.45, 3.6], REAR, Glass(1)), ([2.5, 1.65], REAR, Glass(1))],
            ),
            false,
        ),
        (
            under(
                wall(
                    [0.93, 14.83],
                    [0.93, 9.63],
                    [OUT, BED[4]],
                    back(71.1),
                    &[
                        ([13.85, 13.0], REAR, Glass(1)),
                        (
                            [11.55, 10.6],
                            WAY,
                            Fill::Door(Leaf {
                                id: "holt_fire",
                                label: "Fire stair",
                                panes: 4,
                                ..LEAF
                            }),
                        ),
                    ],
                ),
                &[[0.0, 71.1], [5.2, 72.3]],
            ),
            false,
        ),
        (wall([0.93, 9.63], [0.0, 9.63], [OUT, BED[1]], back(72.25), &[]), false),
        (
            under(
                wall(
                    [0.0, 9.63],
                    [0.0, 4.85],
                    [OUT, BED[1]],
                    up,
                    &[([8.95, 8.1], TOP, Glass(1)), ([6.35, 5.5], TOP, Glass(1))],
                ),
                &[[0.0, 72.3], [0.73, 72.5], [2.28, 73.6], [4.78, 71.85]],
            ),
            true,
        ),
        (wall([0.0, 4.85], [0.93, 4.85], [OUT, BED[1]], up, &[]), false),
        (wall([0.93, 4.85], [0.93, 2.42], [OUT, BATH], back(70.95), &[]), false),
        (
            wall(
                [0.93, 2.42],
                [4.02, 2.42],
                [OUT, BATH],
                back(71.25),
                &[([1.4, 2.25], [0.95, 2.3], Glass(1))],
            ),
            false,
        ),
    ]
}

/// The bay of the dining room.
pub const BAY: [f32; 4] = [0.2, 10.0, 0.93, 11.7];

fn inner() -> Vec<Run> {
    let (low, up, wing) = ([FLOOR - 0.1, CEIL], [UPPER - 0.1, HIGH], [FLOOR - 0.1, LOW]);
    let rear = [UPPER - 0.1, BACK];
    vec![
        // The arch from the entry to the hall, and the front parlor's walls.
        wall(
            [1.0, 4.85],
            [4.02, 4.85],
            [HALL, HALL],
            low,
            &[(ARCH, [0.0, 2.8], Open)],
        ),
        wall(
            [4.02, 4.85],
            [6.72, 4.85],
            [FRONT, HALL],
            low,
            &[(
                [4.14, 5.0],
                [0.0, 2.03],
                other("holt_front_parlor", "Front parlor", true),
            )],
        ),
        wall([6.72, 4.85], [9.495, 4.85], [FRONT, PARLOR], low, &[]),
        wall([4.02, 4.79], [4.02, 2.5], [HALL, FRONT], low, &[]),
        wall(
            [6.72, 9.63],
            [6.72, 4.91],
            [HALL, PARLOR],
            low,
            &[([9.5, 8.6], WAY, door("holt_parlor", "Parlor", true))],
        ),
        // The back of the hall: a corridor to the kitchen, and the dining room.
        wall([11.12, 9.63], [6.72, 9.63], [REST, PARLOR], low, &[]),
        wall(
            [6.72, 9.63],
            [5.2, 9.63],
            [HALL, HALL],
            low,
            &[([6.45, 5.5], WAY, Open)],
        ),
        wall(
            [5.2, 9.63],
            [0.925, 9.63],
            [DINING, HALL],
            low,
            &[([4.65, 3.7], WAY, door("holt_dining", "Dining room", true))],
        ),
        wall([5.2, 9.69], [5.2, 14.77], [HALL, DINING], low, &[]),
        wall(
            [6.72, 14.77],
            [6.72, 9.69],
            [HALL, REST],
            low,
            &[([11.6, 10.65], WAY, door("holt_rest", "Bedroom", true))],
        ),
        wall([0.93, 12.08], [0.93, 14.83], [DINING, COOK], [FLOOR - 0.1, 68.0], &[]),
        wall(
            [11.52, 14.83],
            [6.72, 14.83],
            [STORE, REST],
            low,
            &[([10.7, 9.75], WAY, door("holt_store", "Store", true))],
        ),
        wall(
            [6.72, 14.83],
            [5.2, 14.83],
            [STORE, HALL],
            low,
            &[([6.45, 5.5], WAY, Open)],
        ),
        wall([5.2, 14.83], [0.93, 14.83], [COOK, DINING], low, &[]),
        // The wing behind.
        wall(
            [5.2, 14.9],
            [5.2, 17.9],
            [STORE, COOK],
            wing,
            &[([15.5, 16.7], WAY, Open)],
        ),
        wall(
            [7.2, 17.4],
            [7.2, 14.9],
            [STORE, WASH],
            wing,
            &[([16.7, 15.75], WAY, door("holt_bath", "Bath", true))],
        ),
        wall([9.3, 14.9], [9.3, 17.32], [STORE, WASH], wing, &[]),
        // Above: the front room with a cupboard across its corner, and the bath beside it.
        wall(
            [3.6, 4.85],
            [6.72, 4.85],
            [BED[0], LANDING],
            up,
            &[([3.78, 4.7], WAY, other("holt_bed_front", "Front bedroom", true))],
        ),
        wall([6.72, 4.85], [9.495, 4.85], [BED[0], BED[2]], up, &[]),
        wall(
            [5.15, 0.08],
            [4.1, 1.12],
            [BED[0], BED[0]],
            up,
            &[(
                [0.3, 1.15],
                WAY,
                Fill::Door(Leaf {
                    id: "holt_cupboard",
                    label: "Cupboard",
                    back: false,
                    ..LEAF
                }),
            )],
        ),
        wall(
            [4.02, 3.85],
            [4.02, 2.5],
            [BATH, BED[0]],
            up,
            &[(
                [3.72, 2.8],
                WAY,
                Fill::Door(Leaf {
                    id: "holt_bath_front",
                    label: "Bath",
                    open: true,
                    back: false,
                    ..LEAF
                }),
            )],
        ),
        wall([4.12, 3.85], [3.6, 3.85], [BED[0], BATH], up, &[]),
        wall([3.6, 3.91], [3.6, 4.79], [BED[0], BATH], up, &[]),
        wall([1.0, 4.85], [3.6, 4.85], [BATH, BED[1]], up, &[]),
        // The upper hall beside the well of the stair.
        wall(
            [3.6, 4.91],
            [3.6, 9.57],
            [LANDING, BED[1]],
            up,
            &[([7.45, 8.4], WAY, door("holt_bed_east", "East bedroom", true))],
        ),
        wall(
            [4.87, 4.91],
            [4.87, 9.57],
            [LANDING, LANDING],
            up,
            &[([7.5, 8.45], WAY, Open)],
        ),
        wall(
            [6.72, 9.57],
            [6.72, 4.91],
            [LANDING, BED[2]],
            up,
            &[([8.45, 7.5], WAY, door("holt_bed_west", "West bedroom", true))],
        ),
        wall(
            [11.12, 9.63],
            [6.72, 9.63],
            [BED[3], BED[2]],
            up,
            &[
                ([8.4, 7.5], WAY, door("holt_press_one", "Cupboard", false)),
                ([10.7, 9.9], WAY, door("holt_press_two", "Cupboard", false)),
            ],
        ),
        wall(
            [6.72, 9.63],
            [4.87, 9.63],
            [LANDING, LANDING],
            up,
            &[([6.4, 5.45], WAY, door("holt_rear_hall", "Rear hall", true))],
        ),
        wall(
            [4.87, 9.63],
            [0.925, 9.63],
            [BED[4], BED[1]],
            up,
            &[([2.12, 1.15], WAY, Open)],
        ),
        // Behind: two rooms, a bath between them, and the way out to the fire stair.
        wall([11.12, 10.35], [6.72, 10.35], [BED[3], BED[3]], rear, &[]),
        wall(
            [6.72, 14.77],
            [6.72, 9.69],
            [LANDING, BED[3]],
            rear,
            &[([11.6, 10.65], WAY, door("holt_bed_five", "Back bedroom", true))],
        ),
        wall(
            [5.15, 9.69],
            [5.15, 14.77],
            [LANDING, BED[4]],
            rear,
            &[([10.65, 11.6], WAY, door("holt_bed_four", "Back bedroom", true))],
        ),
        wall(
            [6.66, 12.1],
            [5.21, 12.1],
            [BATH, LANDING],
            rear,
            &[(
                [6.4, 5.45],
                WAY,
                Fill::Door(Leaf {
                    id: "holt_bath_back",
                    label: "Bath",
                    open: true,
                    back: false,
                    ..LEAF
                }),
            )],
        ),
        wall([5.09, 10.35], [2.25, 10.35], [BED[4], BED[4]], rear, &[]),
        wall(
            [2.25, 11.9],
            [2.25, 9.69],
            [BED[4], BED[4]],
            rear,
            &[([11.5, 10.55], WAY, Open)],
        ),
        wall([2.25, 11.9], [1.0, 11.9], [BED[4], BED[4]], rear, &[]),
    ]
}

/// The arch between the entry and the hall.
const ARCH: [f32; 2] = [1.5, 3.4];

pub fn runs() -> Vec<Run> {
    outer().into_iter().map(|o| o.0).chain(inner()).collect()
}

/// The stair goes up along the parlor's wall toward the front, turns on a landing, and comes back beside it.
pub const TURN: f32 = 66.82;
const FIRST: [f32; 2] = [5.83, 6.715];
const SECOND: [f32; 2] = [4.875, 5.77];
const CLIMB: [f32; 2] = [8.42, 5.8];
pub const AGAIN: [f32; 2] = [5.8, 7.42];

fn climb(v: f32) -> f32 {
    FLOOR + (TURN - FLOOR) * ((CLIMB[0] - v) / (CLIMB[0] - CLIMB[1])).clamp(0.0, 1.0)
}

fn climb_again(v: f32) -> f32 {
    TURN + (UPPER - TURN) * ((v - AGAIN[0]) / (AGAIN[1] - AGAIN[0])).clamp(0.0, 1.0)
}

/// The edge of the porch's floor, from the left side of the entry round to the wing at the right.
const DECK: [[f32; 2]; 5] = [[0.6, 2.42], [0.6, -2.65], [9.2, -2.65], [11.35, -0.5], [11.35, 4.85]];
/// The line of the posts.
const LINE_OF_POSTS: [[f32; 2]; 5] = [[0.73, 2.4], [0.73, -2.52], [9.14, -2.52], [11.22, -0.44], [11.22, 4.83]];
/// A post: where it is, and the ways of the beam from there.
type Post = ([f32; 2], [Option<[f32; 2]>; 2]);
const POSTS: [Post; 9] = [
    ([0.73, 2.34], [Some([0.0, -1.0]), None]),
    ([0.73, -0.1], [Some([0.0, -1.0]), Some([0.0, 1.0])]),
    ([0.73, -2.52], [Some([1.0, 0.0]), Some([0.0, 1.0])]),
    ([3.53, -2.52], [Some([1.0, 0.0]), Some([-1.0, 0.0])]),
    ([6.33, -2.52], [Some([1.0, 0.0]), Some([-1.0, 0.0])]),
    ([9.14, -2.52], [Some([0.7, 0.7]), Some([-1.0, 0.0])]),
    ([11.22, -0.44], [Some([0.0, 1.0]), Some([-0.7, -0.7])]),
    ([11.22, 2.2], [Some([0.0, 1.0]), Some([0.0, -1.0])]),
    ([11.22, 4.76], [Some([0.0, -1.0]), None]),
];
/// The steps are between the newel and the second post of the front.
const WAY_IN: [f32; 2] = [1.32, 3.36];
const STEPS: [f32; 2] = [-4.05, -2.65];

fn rails() -> [[[f32; 2]; 2]; 9] {
    [
        [[0.73, 2.28], [0.73, -0.03]],
        [[0.73, -0.17], [0.73, -2.45]],
        [[0.8, -2.52], [1.18, -2.52]],
        [[3.6, -2.52], [6.26, -2.52]],
        [[6.4, -2.52], [9.07, -2.52]],
        [[9.19, -2.47], [11.17, -0.49]],
        [[11.22, -0.37], [11.22, 2.13]],
        [[11.22, 2.27], [11.22, 4.7]],
        [[1.18, -2.52], [1.3, -2.52]],
    ]
}

/// The fire stair: its landing, and its foot and head along `v`.
const LANDS: [f32; 4] = [-0.72, 10.25, 0.95, 11.95];
const FIRE: [f32; 2] = [16.85, 11.9];
const FIRE_U: [f32; 2] = [-0.72, 0.1];

/// The front room, with its corner cut off.
pub const CUT: [[f32; 2]; 5] = [[4.05, 0.05], [8.28, 0.05], [9.45, 1.14], [9.45, 4.88], [4.05, 4.88]];

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(r), y, 0.28, mat, Mat::Trim);
    for y in [FLOOR, UPPER] {
        m.floor(on_map(&CUT), y, 0.28, Mat::OakFloor, Mat::Trim);
        floor(
            m,
            [if y == FLOOR { 6.72 } else { 6.75 }, 4.88, 11.71, 9.6],
            y,
            Mat::OakFloor,
        );
    }
    floor(m, [0.98, 2.45, 4.05, 4.88], FLOOR, Mat::OakFloor);
    floor(m, [0.05, 4.88, 6.72, 9.6], FLOOR, Mat::OakFloor);
    floor(m, [0.98, 9.6, 11.15, 14.83], FLOOR, Mat::OakFloor);
    floor(
        m,
        [BAY[0] + 0.05, BAY[1] + 0.05, 0.98, BAY[3] - 0.05],
        FLOOR,
        Mat::OakFloor,
    );
    floor(m, [0.5, 14.83, 5.16, 22.05], FLOOR, Mat::Terracotta);
    floor(m, [5.16, 14.83, 7.2, 17.87], FLOOR, Mat::OakFloor);
    floor(m, [7.2, 14.83, 9.3, 17.35], FLOOR, Mat::Cream);
    floor(m, [9.3, 14.83, 11.55, 17.35], FLOOR, Mat::OakFloor);
    floor(m, [0.98, 2.45, 4.05, 4.88], UPPER, Mat::Cream);
    floor(m, [0.05, 4.88, 4.84, 9.6], UPPER, Mat::OakFloor);
    floor(m, [4.84, AGAIN[1], 6.75, 9.6], UPPER, Mat::OakFloor);
    floor(m, [0.98, 9.6, 11.15, 14.78], UPPER, Mat::OakFloor);
    m.floor(area([0.955, 0.05, 4.05, 2.45]), UPPER, 0.2, Mat::PaintGrey, Mat::Trim);
    // The porches.
    for part in [
        &[[0.6, -2.65], [4.02, -2.65], [4.02, 2.45], [0.6, 2.45]][..],
        &[[4.02, -2.65], [9.2, -2.65], [9.2, 0.05], [4.02, 0.05]],
        &[[8.3, 0.05], [9.2, -2.65], [11.35, -0.5], [9.5, 1.15]],
        &[[9.45, 1.1], [11.35, -0.5], [11.35, 4.9], [9.45, 4.9]],
    ] {
        m.floor(on_map(part), PORCH, 0.12, Mat::PaintGrey, Mat::Trim);
    }
    let ground = map::ground(at(2.3, STEPS[0]));
    outdoors::steps(
        m,
        at((WAY_IN[0] + WAY_IN[1]) / 2.0, STEPS[0]),
        at((WAY_IN[0] + WAY_IN[1]) / 2.0, STEPS[1] + 0.02),
        WAY_IN[1] - WAY_IN[0],
        [ground + 0.02, PORCH - 0.005],
        Mat::Concrete,
    );
    m.floor(area([5.2, 17.87, 7.5, 22.3]), PORCH, 0.3, Mat::Concrete, Mat::Concrete);
    // The stair.
    let (one, two) = ((FIRST[0] + FIRST[1]) / 2.0, (SECOND[0] + SECOND[1]) / 2.0);
    outdoors::steps(
        m,
        at(one, CLIMB[0]),
        at(one, CLIMB[1] - 0.02),
        FIRST[1] - FIRST[0],
        [FLOOR, TURN],
        Mat::Trim,
    );
    m.floor(
        area([SECOND[0], 4.91, FIRST[1], CLIMB[1]]),
        TURN,
        0.13,
        Mat::Bark,
        Mat::Trim,
    );
    outdoors::steps_open(
        m,
        at(two, AGAIN[0] - 0.02),
        at(two, AGAIN[1] + 0.02),
        SECOND[1] - SECOND[0],
        [TURN, UPPER],
        Mat::Trim,
    );
    // The fire stair.
    m.floor(area(LANDS), UPPER - 0.05, 0.08, Mat::Charcoal, Mat::Charcoal);
    let middle = (FIRE_U[0] + FIRE_U[1]) / 2.0;
    let (foot, head) = (at(middle, FIRE[0]), at(middle, FIRE[1]));
    let low = map::ground(foot) + 0.02;
    outdoors::steps_open(m, foot, head, FIRE_U[1] - FIRE_U[0], [low, UPPER - 0.05], Mat::Charcoal);
    for u in FIRE_U {
        outdoors::handrail(m, at(u, FIRE[0]), at(u, FIRE[1]), [low, UPPER - 0.05], Mat::Charcoal);
    }
    for run in runs() {
        run.build(m);
    }
    m.sign(
        "3776",
        Mat::Lemon,
        at(2.55, 2.4),
        FLOOR + 2.42,
        at(0.0, -1.0) - at(0.0, 0.0),
        0.022,
    );
}

pub fn draw(s: &mut Scene) {
    for (run, shut) in outer() {
        run.draw(s);
        siding(s, &run);
        windows(s, &run, shut);
    }
    for run in inner() {
        run.draw(s);
    }
    seams(s);
    for run in runs() {
        trims(s, &run);
    }
    corners(s);
    entrance(s);
    porch(s);
    gable(s);
    brackets(s);
    sleeping_porch(s);
    arch(s);
    stair(s);
    fire_stair(s);
    back(s);
}

/// Covers the thin gap where one wall goes on in the line of another.
fn seams(s: &mut Scene) {
    let all = runs();
    for run in &all {
        let way = (run.b - run.a).normalize();
        if all.iter().any(|next| {
            run.b.distance(next.a) < 0.01
                && way.dot((next.b - next.a).normalize()) > 0.99
                && (run.foot - next.foot).abs() < 0.5
        }) {
            let long = run.length();
            let low = run.sides[0].floor.unwrap_or(run.foot);
            slab(
                s,
                run.sides[0].wall,
                run.front(),
                [long - 0.02, long + 0.02],
                [low, run.high],
                [-0.05, 0.004],
            );
        }
    }
}

fn top(run: &Run, u: f32) -> f32 {
    run.crown.windows(2).find(|w| u <= w[1][0]).map_or(run.high, |w| {
        w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
    })
}

/// The lines between the boards, the white board over the brick, and the one under the eaves.
fn siding(s: &mut Scene, run: &Run) {
    let (f, long) = (run.front(), run.length());
    let edge = |h: &Hole| if matches!(h.fill, Glass(_)) { 0.13 } else { 0.1 };
    let crest = run.crown.iter().map(|p| p[1]).fold(run.high, f32::max);
    let mut y = run.foot.max(FLOOR) + 0.05;
    while y < crest - 0.05 {
        let places: Vec<f32> = (0..=80)
            .map(|k| long * k as f32 / 80.0)
            .filter(|&u| y + 0.03 < if run.crown.is_empty() { run.high } else { top(run, u) })
            .collect();
        if let (Some(a), Some(b)) = (places.first(), places.last()) {
            for [a, b] in spans(
                [a.max(0.002), b.min(long - 0.002)],
                run.holes
                    .iter()
                    .filter(|h| h.y[0] - 0.16 < y && h.y[1] + 0.2 > y)
                    .map(|h| [h.at[0] - edge(h), h.at[1] + edge(h)]),
            ) {
                slab(s, LINE, f, [a, b], [y, y + 0.014], [-0.01, 0.006]);
            }
        }
        y += 0.12;
    }
    if run.foot < FLOOR {
        for [a, b] in spans(
            [0.0, long],
            run.holes
                .iter()
                .filter(|h| h.y[0] < FLOOR + 0.05)
                .map(|h| [h.at[0], h.at[1]]),
        ) {
            slab(s, WHITE, f, [a, b], [FLOOR - 0.3, FLOOR - 0.05], [-0.01, 0.035]);
        }
    }
    if run.crown.is_empty() {
        slab(
            s,
            WHITE,
            f,
            [0.0, long],
            [run.high - 0.24, run.high - 0.004],
            [-0.01, 0.03],
        );
    } else {
        for w in run.crown.windows(2) {
            let low = |p: [f32; 2]| [p[0], p[1] - 0.24];
            prism(s, WHITE, f, &[low(w[0]), low(w[1]), w[1], w[0]], [-0.01, 0.03]);
        }
    }
}

/// The dark red sashes, two panes over two, with shutters where there is room for them.
fn windows(s: &mut Scene, run: &Run, shut: bool) {
    let f = run.front();
    let d = -(run.thick[0] + run.thick[1]) / 2.0;
    let inks = [SASH, WHITE];
    for h in run
        .holes
        .iter()
        .filter(|h| matches!(h.fill, Glass(1)) && h.y[1] - h.y[0] > 0.7)
    {
        let ([a, b], [low, high]) = (h.at, h.y);
        slab(
            s,
            WHITE,
            f,
            [a - 0.11, b + 0.11],
            [high + 0.07, high + 0.15],
            [-0.01, 0.05],
        );
        for u in [[a + 0.001, a + 0.06], [b - 0.06, b - 0.001]] {
            member(s, f, u, [low + 0.001, high - 0.001], d, 0.058, inks);
        }
        for y in [[low + 0.001, low + 0.07], [high - 0.06, high - 0.001]] {
            member(s, f, [a + 0.06, b - 0.06], y, d, 0.058, inks);
        }
        let (meet, mid) = ((low + high) / 2.0, (a + b) / 2.0);
        member(s, f, [a + 0.06, b - 0.06], [meet - 0.025, meet + 0.025], d, 0.05, inks);
        if b - a > 0.6 {
            for y in [[low + 0.07, meet - 0.025], [meet + 0.025, high - 0.06]] {
                member(s, f, [mid - 0.013, mid + 0.013], y, d, 0.03, inks);
            }
        }
        if shut {
            let wide = (b - a) / 2.0;
            for [p, q] in [[a - 0.1 - wide, a - 0.1], [b + 0.1, b + 0.1 + wide]] {
                if p > 0.05 && q < run.length() - 0.05 && !run.holes.iter().any(|o| o.at[0] < q && o.at[1] > p) {
                    shutter(s, f, [p, q], [low - 0.03, high + 0.03]);
                }
            }
        }
    }
}

fn shutter(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(
        s,
        C(0x1a202c),
        f,
        [a + 0.02, b - 0.02],
        [low + 0.02, high - 0.02],
        [0.0, 0.02],
    );
    for u in [[a, a + 0.05], [b - 0.05, b]] {
        slab(s, SHUTTER, f, u, [low, high], [0.0, 0.045]);
    }
    let meet = low + (high - low) * 0.48;
    for y in [[low, low + 0.09], [meet - 0.04, meet + 0.04], [high - 0.07, high]] {
        slab(s, SHUTTER, f, [a + 0.05, b - 0.05], y, [0.0, 0.042]);
    }
    let mut y = low + 0.13;
    while y < high - 0.1 {
        if (y - meet).abs() > 0.06 {
            slab(s, SHUTTER, f, [a + 0.05, b - 0.05], [y, y + 0.028], [0.01, 0.034]);
        }
        y += 0.055;
    }
}

/// The walls of the hall with their white boards, and the rail for pictures round the good rooms.
fn trims(s: &mut Scene, run: &Run) {
    let long = run.length();
    for (i, f) in [run.front(), run.back()].into_iter().enumerate() {
        let side = run.sides[i];
        let Some(floor) = side.floor else { continue };
        let clear = |[low, high]: [f32; 2]| {
            let mut taken: Vec<_> = run
                .holes
                .iter()
                .filter(|h| h.y[0] - 0.06 < high && h.y[1] + 0.08 > low)
                .map(|h| {
                    if i == 0 {
                        [h.at[0] - 0.1, h.at[1] + 0.1]
                    } else {
                        [long - h.at[1] - 0.1, long - h.at[0] + 0.1]
                    }
                })
                .collect();
            taken.sort_by(|a, b| a[0].total_cmp(&b[0]));
            spans([0.014, long - 0.014], taken.into_iter())
        };
        if matches!(side.wall, C(0x5f6b58)) {
            for [a, b] in clear([floor + 0.11, floor + 1.02]) {
                slab(s, WHITE, f, [a, b], [floor + 0.11, floor + 0.96], [-0.01, 0.014]);
                slab(s, WHITE, f, [a, b], [floor + 0.96, floor + 1.02], [-0.01, 0.04]);
                for k in 1..((b - a) / 0.13) as usize {
                    let u = a + 0.13 * k as f32;
                    slab(
                        s,
                        SHADE,
                        f,
                        [u - 0.005, u + 0.005],
                        [floor + 0.12, floor + 0.95],
                        [0.0, 0.0195],
                    );
                }
            }
        }
        if matches!(side.wall, C(0xd9d7ca)) {
            let mut y = floor + 0.2;
            while y < run.high - 0.03 {
                for [a, b] in clear([y, y + 0.006]) {
                    slab(s, C(0xaeac9f), f, [a, b], [y, y + 0.006], [-0.01, 0.005]);
                }
                y += 0.14;
            }
        } else if run.high > LOW + 0.5 && !matches!(side.wall, C(0xd6d2c4) | C(0xd8cfae) | C(0xd3dad8) | C(0xcfd8d6)) {
            let y = if floor < UPPER { floor + 2.86 } else { floor + 2.52 };
            for [a, b] in clear([y, y + 0.05]) {
                slab(s, WHITE, f, [a, b], [y, y + 0.05], [-0.01, 0.028]);
            }
        }
    }
}

/// White boards up the corners.
fn corners(s: &mut Scene) {
    for ([u, v], y) in [
        ([4.02, 0.0], [FLOOR, 71.6]),
        ([9.5, 4.76], [PORCH, 71.6]),
        ([11.76, 4.85], [FLOOR, 71.7]),
        ([11.76, 9.63], [FLOOR, 72.1]),
        ([11.2, 14.83], [FLOOR, 71.0]),
        ([0.93, 14.83], [68.6, 71.0]),
        ([0.0, 4.85], [FLOOR, 71.7]),
        ([0.0, 9.63], [FLOOR, 72.1]),
        ([0.45, 22.1], [FLOOR, 68.1]),
        ([5.2, 22.1], [FLOOR, 68.1]),
        ([11.6, 17.4], [FLOOR, 67.2]),
        ([7.2, 17.9], [FLOOR, 67.2]),
        ([0.93, 2.42], [FLOOR, UPPER]),
        ([BAY[0], BAY[1]], [FLOOR - 0.3, 67.5]),
        ([BAY[0], BAY[3]], [FLOOR - 0.3, 67.5]),
    ] {
        cube_on(s, WHITE, [u - 0.05, v - 0.05, u + 0.05, v + 0.05], [y[0] - 0.04, y[1]]);
    }
    // Where the corner is cut off.
    for [u, v] in [[8.3, 0.0], [9.5, 1.12]] {
        drum(
            s,
            WHITE,
            at(u, v).to_array(),
            (FLOOR - 0.04, 0.07),
            (71.6, 0.07),
            8,
            0.0,
        );
    }
    // The bay stands on brackets, over lattice.
    for v in [10.15, 10.85, 11.55] {
        cube_on(s, WHITE, [0.24, v - 0.05, 0.9, v + 0.05], [FLOOR - 0.6, FLOOR - 0.35]);
    }
    for i in 0..9 {
        let v = BAY[1] + 0.1 + 0.187 * i as f32;
        cube_on(s, SHADE, [0.5, v - 0.02, 0.53, v + 0.02], [FOOT, FLOOR - 0.35]);
    }
    cube_on(
        s,
        WHITE,
        [BAY[0] - 0.12, BAY[1] - 0.12, 0.93, BAY[3] + 0.12],
        [67.6, 67.7],
    );
    cube_on(
        s,
        C(0x3f3b3b),
        [BAY[0] - 0.09, BAY[1] - 0.09, 0.93, BAY[3] + 0.09],
        [67.7, 67.76],
    );
    // A belt between the storeys of the wings.
    for (f, u) in [
        (SITE.right(11.76), [4.9, 9.58]),
        (SITE.left(0.0), [-9.58, -4.9]),
        (SITE.right(11.2), [9.7, 14.78]),
        (SITE.facing(4.85), [9.56, 11.7]),
    ] {
        slab(s, WHITE, f, u, [UPPER - 0.06, UPPER + 0.12], [-0.01, 0.034]);
        slab(s, WHITE, f, u, [UPPER + 0.12, UPPER + 0.16], [-0.01, 0.08]);
    }
}

/// The wide casing of the front door with its cornice, a lamp and a plate.
fn entrance(s: &mut Scene) {
    let f = SITE.facing(2.42);
    let y = |h: f32| FLOOR + h;
    for u in [1.96, 3.15] {
        slab(s, WHITE, f, [u - 0.1, u + 0.1], [y(0.0), y(2.8)], [0.0, 0.05]);
        for d in [-0.045, 0.0, 0.045] {
            slab(
                s,
                SHADE,
                f,
                [u + d - 0.008, u + d + 0.008],
                [y(0.25), y(2.35)],
                [0.04, 0.056],
            );
        }
        slab(s, WHITE, f, [u - 0.11, u + 0.11], [y(0.0), y(0.2)], [0.0, 0.065]);
        slab(s, WHITE, f, [u - 0.07, u + 0.07], [y(2.45), y(2.78)], [0.0, 0.1]);
    }
    slab(s, WHITE, f, [2.02, 3.08], [y(2.17), y(2.27)], [-0.02, 0.045]);
    slab(s, WHITE, f, [1.86, 3.24], [y(2.76), y(2.86)], [0.0, 0.08]);
    slab(s, WHITE, f, [1.8, 3.3], [y(2.86), y(2.92)], [0.0, 0.15]);
    // The light over the door is of small coloured panes, seen from both sides.
    let inks = [C(0xc9a24a), C(0x8f3b35), C(0x4c6b8a), C(0xd8d2bd), C(0x6d8a5a)];
    for (f, turn) in [(SITE.facing(2.5), 1.0f32), (SITE.behind(2.5), -1.0)] {
        for i in 0..5 {
            for (k, h) in [[2.36, 2.44], [2.52, 2.6]].into_iter().enumerate() {
                let u = 2.17 + 0.19 * i as f32;
                let (a, b) = (turn * (u - 0.07), turn * (u + 0.05));
                if i % 4 == 0 || k == 1 {
                    slab(s, inks[(i * 2 + k) % 5], f, [a.min(b), a.max(b)], h.map(y), [0.0, 0.03]);
                }
            }
        }
    }
    slab(s, GILT, f, [3.5, 3.85], [y(1.5), y(1.66)], [0.0, 0.02]);
    slab(s, BLACK, f, [3.52, 3.83], [y(1.52), y(1.64)], [0.0, 0.026]);
    // The lamp on the cut corner.
    let (f, _) = SITE.between([8.3, 0.0], [9.5, 1.12]);
    let p = f.p(0.66, 0.0, 0.1);
    beam(s, BLACK, f.p(0.66, y(2.0), 0.0), f.p(0.66, y(2.0), 0.1), [0.02, 0.02]);
    drum(
        s,
        M(Mat::LitGlass),
        [p.x, p.z],
        (y(1.72), 0.05),
        (y(1.96), 0.07),
        6,
        0.0,
    );
    lathe(s, BLACK, [p.x, p.z], &[(y(1.96), 0.08), (y(2.03), 0.02)], 6, 0.0);
}

fn porch(s: &mut Scene) {
    // The brick under the edge, and the white board over that.
    for w in DECK.windows(2) {
        let (a, b) = (w[1], w[0]);
        let (f, half) = SITE.between(b, a);
        slab(
            s,
            BRICK,
            f,
            [-half + 0.03, half - 0.03],
            [FOOT, PORCH - 0.24],
            [-0.2, -0.05],
        );
        slab(
            s,
            WHITE,
            f,
            [-half + 0.01, half - 0.01],
            [PORCH - 0.24, PORCH - 0.12],
            [-0.15, -0.015],
        );
        for i in 0..((PORCH - 0.24 - 63.3) / 0.075) as usize {
            let y = 63.3 + 0.075 * i as f32;
            slab(
                s,
                C(0xa99a8c),
                f,
                [-half + 0.03, half - 0.03],
                [y, y + 0.008],
                [-0.06, -0.046],
            );
        }
    }
    for i in 1..100 {
        let u = 0.6 + 0.105 * i as f32;
        let (from, to) = (
            if u > 9.2 { u - 11.85 } else { -2.65 },
            if u < 0.93 {
                2.35
            } else if u < 4.02 {
                2.4
            } else if u < 8.3 {
                -0.02
            } else if u < 9.5 {
                (u - 8.3) * 0.933 - 0.03
            } else {
                4.82
            },
        );
        if u < 11.3 && to - from > 0.1 {
            SITE.level(
                s,
                C(0x50555a),
                &[[u, from], [u + 0.007, from], [u + 0.007, to], [u, to]],
                PORCH + 0.012,
                true,
            );
        }
    }
    let head = 67.08;
    for ([u, v], ways) in POSTS {
        let c = at(u, v).to_array();
        cube_on(
            s,
            WHITE,
            [u - 0.065, v - 0.065, u + 0.065, v + 0.065],
            [PORCH, PORCH + 0.95],
        );
        lathe(
            s,
            WHITE,
            c,
            &[
                (PORCH + 0.95, 0.062),
                (PORCH + 1.0, 0.045),
                (PORCH + 1.05, 0.06),
                (PORCH + 1.12, 0.05),
                (PORCH + 1.5, 0.056),
                (PORCH + 1.56, 0.066),
            ],
            10,
            0.0,
        );
        cube_on(s, WHITE, [u - 0.06, v - 0.06, u + 0.06, v + 0.06], [PORCH + 1.56, head]);
        for way in ways.into_iter().flatten() {
            let (f, _) = SITE.between([u, v], [u + way[0], v + way[1]]);
            let f = f.moved(-0.5 * (way[0] * way[0] + way[1] * way[1]).sqrt(), 0.0, 0.0);
            fretwork(s, f, head);
        }
    }
    // The boards over the posts, taupe, under a white cornice.
    for w in LINE_OF_POSTS.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        slab(s, SIDING, f, [-half - 0.03, half + 0.03], [head, 67.4], [-0.07, 0.07]);
        slab(
            s,
            WHITE,
            f,
            [-half - 0.05, half + 0.05],
            [head - 0.02, head + 0.05],
            [-0.085, 0.085],
        );
        slab(s, WHITE, f, [-half - 0.12, half + 0.12], [67.36, 67.5], [-0.09, 0.2]);
        let count = (half * 2.0 / 0.09) as usize;
        for i in 1..count {
            let u = -half + 0.09 * i as f32;
            slab(s, LINE, f, [u - 0.003, u + 0.003], [head + 0.05, 67.36], [0.06, 0.0735]);
        }
    }
    for part in [
        &[[0.66, -2.5], [4.0, -2.5], [4.0, 2.42], [0.66, 2.42]][..],
        &[[4.0, -2.5], [9.1, -2.5], [9.1, 0.0], [4.0, 0.0]],
        &[[8.3, 0.0], [9.1, -2.5], [11.2, -0.42], [9.5, 1.12]],
        &[[9.5, 1.12], [11.2, -0.42], [11.2, 4.85], [9.5, 4.85]],
    ] {
        SITE.level(s, C(0xc6cbc6), part, 67.38, false);
    }
    // Square balusters between two rails, and a newel at the steps.
    for [a, b] in rails() {
        let (f, half) = SITE.between(a, b);
        slab(s, WHITE, f, [-half, half], [PORCH + 0.08, PORCH + 0.14], [-0.03, 0.03]);
        slab(
            s,
            WHITE,
            f,
            [-half, half],
            [PORCH + 0.74, PORCH + 0.81],
            [-0.045, 0.045],
        );
        for i in 0..(half * 2.0 / 0.13) as usize {
            let u = -half + 0.065 + 0.13 * i as f32;
            slab(
                s,
                WHITE,
                f,
                [u - 0.018, u + 0.018],
                [PORCH + 0.14, PORCH + 0.74],
                [-0.018, 0.018],
            );
        }
    }
    cube_on(s, WHITE, [1.17, -2.6, 1.31, -2.46], [PORCH, PORCH + 0.95]);
    cube_on(s, WHITE, [1.14, -2.63, 1.34, -2.43], [PORCH + 0.95, PORCH + 0.99]);
    lathe(
        s,
        WHITE,
        at(1.24, -2.53).to_array(),
        &[(PORCH + 0.99, 0.08), (PORCH + 1.07, 0.02), (PORCH + 1.08, 0.0)],
        4,
        0.0,
    );
    // The steps' brick cheeks, in two stages with grey caps.
    for [u0, u1] in [[WAY_IN[0] - 0.42, WAY_IN[0]], [WAY_IN[1], WAY_IN[1] + 0.42]] {
        for (v0, v1, y) in [(-3.3, -2.63, PORCH - 0.07), (-4.1, -3.3, 64.03)] {
            cube_on(s, BRICK, [u0 + 0.03, v0 + 0.03, u1 - 0.03, v1], [FOOT, y]);
            cube_on(s, CAP, [u0, v0, u1, v1], [y, y + 0.07]);
            for i in 0..14 {
                let h = 63.35 + 0.075 * i as f32;
                if h < y - 0.02 {
                    slab(
                        s,
                        C(0xa99a8c),
                        SITE.facing(v0 + 0.03),
                        [u0 + 0.03, u1 - 0.03],
                        [h, h + 0.008],
                        [-0.01, 0.004],
                    );
                }
            }
        }
    }
}

/// One side of a post's bracket: a fan with a flower cut in it, and a scroll under that. `f` has its `u` from the post.
fn fretwork(s: &mut Scene, f: Face, head: f32) {
    let rim: Vec<[f32; 2]> = (0..=8)
        .map(|i| {
            let t = std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
            [0.055 + 0.34 * t.cos(), head - 0.05 - 0.36 * t.sin()]
        })
        .collect();
    let mut fan = vec![[0.055, head], [0.41, head], [0.41, head - 0.05]];
    fan.extend(rim);
    prism(s, WHITE, f, &fan, [-0.022, 0.022]);
    prism(
        s,
        WHITE,
        f,
        &[
            [0.055, head - 0.4],
            [0.11, head - 0.44],
            [0.1, head - 0.6],
            [0.15, head - 0.68],
            [0.14, head - 0.76],
            [0.055, head - 0.8],
        ],
        [-0.022, 0.022],
    );
    for (d, g) in [(0.0230, 1.0f32), (-0.0230, -1.0)] {
        let g = if g > 0.0 { f } else { Face::new(f.at, -f.out) };
        let turn = if d > 0.0 { 1.0f32 } else { -1.0 };
        for t in [0.35f32, 0.8, 1.25] {
            let p = [0.12, head - 0.07];
            let q = [0.12 + 0.19 * t.cos(), head - 0.07 - 0.2 * t.sin()];
            bar(
                s,
                C(0x4b4a45),
                g,
                [p[0] * turn, p[1]],
                [q[0] * turn, q[1]],
                0.014,
                [0.0, 0.026],
            );
        }
        disc(s, C(0x4b4a45), g, [0.13 * turn, head - 0.08], 0.026, 0.027);
    }
}

/// The gable over the front room: white arcs on taupe boards, a lattice and louvres between them, and blocks under the eaves.
fn gable(s: &mut Scene) {
    let f = SITE.facing(-0.28);
    let (low, mid) = (71.86, 6.8f32);
    let slope = 0.7213f32;
    let half = 2.62f32;
    let rake = |u: f32| low + (half - (u - mid).abs()) * slope;
    prism(
        s,
        SIDING,
        f,
        &[[mid - half, low], [mid + half, low], [mid, low + half * slope]],
        [-0.3, 0.0],
    );
    let mut u = mid - half + 0.12;
    while u < mid + half - 0.1 {
        slab(
            s,
            LINE,
            f,
            [u - 0.003, u + 0.003],
            [low, rake(u) - 0.02],
            [-0.01, 0.004],
        );
        u += 0.09;
    }
    // The cornice across, which carries the corner over the cut wall, and its return along the side.
    for (y, out) in [([71.6, 71.72], 0.06), ([71.72, 71.8], 0.16), ([71.8, 71.86], 0.24)] {
        slab(s, WHITE, f, [3.98, 9.62], y, [-0.3, out]);
    }
    SITE.level(
        s,
        WHITE,
        &[[4.0, -0.3], [9.6, -0.3], [9.6, 1.2], [4.0, 1.2]],
        71.6,
        false,
    );
    for side in [-1.0f32, 1.0] {
        let x = |d: f32| mid + side * d;
        // The boards of the eaves, with small blocks under them.
        for (inner, outer, out) in [(0.0, 0.2, 0.05), (0.2, 0.3, 0.1)] {
            let up = |d: f32, by: f32| [x(d), low + (half - d) * slope + by];
            prism(
                s,
                WHITE,
                f,
                &[
                    up(half, inner - 0.22),
                    up(0.0, inner - 0.22),
                    up(0.0, outer - 0.22),
                    up(half + 0.1, outer - 0.22),
                ],
                [0.0, out],
            );
        }
        for i in 1..19 {
            let d = half * i as f32 / 19.0;
            let y = low + (half - d) * slope - 0.03;
            slab(
                s,
                WHITE,
                f,
                [x(d) - 0.022, x(d) + 0.022],
                [y - 0.045, y + 0.03],
                [0.04, 0.082],
            );
        }
        // Three arcs from the base to the eaves, about a point near the corner.
        let c = [x(1.72), low + 0.02];
        for r in [0.5f32, 0.82, 1.14] {
            let steps = 16;
            let place = |r: f32, i: usize| {
                let t = std::f32::consts::PI * 0.78 * i as f32 / steps as f32;
                [c[0] - side * r * t.cos(), c[1] + r * 1.02 * t.sin()]
            };
            for i in 0..steps {
                let (p, q) = (place(r, i), place(r, i + 1));
                let clear = |p: [f32; 2]| p[1] < rake(p[0]) - 0.2;
                if clear(p) && clear(q) {
                    bar(s, WHITE, f, p, q, 0.085, [0.0, 0.035]);
                }
            }
        }
    }
    // The lattice, wide at the top, on a white wedge, and the louvres over it.
    let at_half = |y: f32| 0.05 + 0.5 * (y - low) / 1.02;
    prism(
        s,
        WHITE,
        f,
        &[
            [mid - 0.05, low],
            [mid + 0.05, low],
            [mid + 0.55, low + 1.02],
            [mid - 0.55, low + 1.02],
        ],
        [0.0, 0.03],
    );
    for i in 0..5 {
        for k in -3i32..=3 {
            let (y, u) = (low + 0.42 + 0.115 * i as f32, mid + 0.13 * k as f32);
            if (u - mid).abs() + 0.05 < at_half(y) - 0.04 {
                slab(s, LINE, f, [u - 0.045, u + 0.045], [y, y + 0.085], [0.02, 0.036]);
            }
        }
    }
    slab(
        s,
        WHITE,
        f,
        [mid - 0.62, mid + 0.62],
        [low + 1.02, low + 1.09],
        [0.0, 0.05],
    );
    prism(
        s,
        SHADE,
        f,
        &[[mid - 0.55, low + 1.09], [mid + 0.55, low + 1.09], [mid, low + 1.49]],
        [0.0, 0.02],
    );
    for i in 0..6 {
        let y = low + 1.11 + 0.055 * i as f32;
        let w = 0.55 - (y + 0.03 - low - 1.09) / 0.7213;
        slab(s, C(0x7b7165), f, [mid - w, mid + w], [y, y + 0.03], [0.01, 0.034]);
    }
}

/// The scalloped boards that carry the corner of the gable, one in the line of the front and one in that of the side.
fn brackets(s: &mut Scene) {
    let edge = [
        [1.2f32, 71.6f32],
        [1.2, 71.5],
        [1.02, 71.46],
        [0.96, 71.33],
        [0.8, 71.3],
        [0.73, 71.14],
        [0.57, 71.1],
        [0.5, 70.93],
        [0.36, 70.87],
        [0.31, 70.68],
        [0.19, 70.6],
        [0.2, 70.36],
        [0.12, 70.28],
        [0.13, 70.1],
        [0.0, 70.0],
    ];
    for (f, base, turn) in [(SITE.facing(0.0), 8.3f32, 1.0f32), (SITE.right(9.5), 1.12, -1.0)] {
        for w in edge.windows(2) {
            let p = |[d, _]: [f32; 2]| base + turn * d;
            // Each piece goes from the edge up to the board over it.
            if (w[0][0] - w[1][0]).abs() > 0.02 {
                prism(
                    s,
                    WHITE,
                    f,
                    &[
                        [p(w[0]), 71.62],
                        [p(w[1]), 71.62],
                        [p(w[1]), w[1][1]],
                        [p(w[0]), w[0][1]],
                    ],
                    [-0.05, 0.0],
                );
            }
        }
    }
    let c = at(9.47, 0.03).to_array();
    lathe(
        s,
        WHITE,
        c,
        &[(71.2, 0.0), (71.26, 0.05), (71.34, 0.03), (71.42, 0.06), (71.6, 0.05)],
        8,
        0.0,
    );
}

/// Posts and thin bars between them, for the screens of the porch over the front door.
fn sleeping_porch(s: &mut Scene) {
    let sill = UPPER + 0.42;
    for (f, [a, b]) in [
        (SITE.facing(0.04), [0.93f32, 3.98f32]),
        (SITE.left(0.93), [-2.4, -0.04]),
    ] {
        slab(s, SIDING, f, [a, b], [UPPER - 0.21, sill], [-0.06, 0.0]);
        slab(s, WHITE, f, [a, b], [sill, sill + 0.06], [-0.08, 0.03]);
        slab(s, WHITE, f, [a, b], [70.32, 70.62], [-0.08, 0.02]);
        let count = ((b - a) / 0.76).round() as usize;
        for i in 0..=count {
            let u = (a + (b - a) * i as f32 / count as f32).clamp(a + 0.05, b - 0.05);
            let w = if i == 0 || i == count { 0.05 } else { 0.022 };
            slab(s, WHITE, f, [u - w, u + w], [sill + 0.06, 70.32], [-0.06, 0.0]);
        }
    }
    SITE.level(
        s,
        C(0xc6cbc6),
        &[[0.93, 0.0], [4.0, 0.0], [4.0, 2.42], [0.93, 2.42]],
        70.6,
        false,
    );
    for i in 1..30 {
        let u = 0.95 + 0.1 * i as f32;
        SITE.level(
            s,
            C(0x50555a),
            &[[u, 0.12], [u + 0.007, 0.12], [u + 0.007, 2.38], [u, 2.38]],
            UPPER + 0.012,
            true,
        );
    }
}

/// The arch with round shoulders between the entry and the hall.
fn arch(s: &mut Scene) {
    let [a, b] = ARCH;
    let crown = FLOOR + 2.8;
    let r = 0.62;
    let mut line = Vec::new();
    for i in 0..=8 {
        let t = std::f32::consts::FRAC_PI_2 * i as f32 / 8.0;
        line.push([a + 0.02 + r - r * t.cos(), crown - 0.02 - r + r * t.sin()]);
    }
    for i in 0..=8 {
        let t = std::f32::consts::FRAC_PI_2 * (1.0 - i as f32 / 8.0);
        line.push([b - 0.02 - r + r * t.cos(), crown - 0.02 - r + r * t.sin()]);
    }
    let mid = (a + b) / 2.0;
    for (f, turn) in [(SITE.facing(4.85), 1.0f32), (SITE.behind(4.85 + THIN), -1.0)] {
        let m = |c: &[[f32; 2]]| c.iter().map(|&[u, y]| [u * turn, y]).collect::<Vec<_>>();
        for w in line.windows(2) {
            if w[1][0] - w[0][0] > 0.001 {
                poly(
                    s,
                    GREEN,
                    f,
                    &m(&[w[0], w[1], [w[1][0], crown + 0.09], [w[0][0], crown + 0.09]]),
                    0.029,
                );
            }
            let out = |p: [f32; 2]| {
                let d = Vec2::new(p[0] - mid, (p[1] - crown + 0.9).max(0.0)).normalize_or(Vec2::Y) * 0.09;
                [p[0] + d.x, p[1] + d.y]
            };
            poly(s, WHITE, f, &m(&[w[0], w[1], out(w[1]), out(w[0])]), 0.042);
        }
        for u in [a - 0.03, b + 0.03] {
            slab(
                s,
                GREEN,
                f,
                [u * turn - 0.055, u * turn + 0.055],
                [crown - r, crown + 0.09],
                [0.0, 0.028],
            );
        }
    }
    for w in line.windows(2) {
        let c = [
            SITE.p3(w[0][0], w[0][1], 4.83),
            SITE.p3(w[1][0], w[1][1], 4.83),
            SITE.p3(w[1][0], w[1][1], 4.99),
            SITE.p3(w[0][0], w[0][1], 4.99),
        ];
        sheet3(s, WHITE, &c, SITE.p3(mid, FLOOR + 1.6, 4.91));
    }
}

const DARK: Ink = C(0x3b2115);

/// The stair with its boards, the panels under the flight that comes back, balusters, rails and newel.
fn stair(s: &mut Scene) {
    // Dark treads.
    let count = ((TURN - FLOOR) / 0.16f32).round() as usize;
    let deep = (CLIMB[0] - CLIMB[1] + 0.02) / count as f32;
    let rise = (TURN - FLOOR) / count as f32;
    for i in 0..count {
        let (v, y) = (CLIMB[0] - deep * i as f32, FLOOR + rise * (i + 1) as f32);
        cube_on(
            s,
            DARK,
            [FIRST[0] + 0.01, v - deep, FIRST[1] - 0.005, v + 0.02],
            [y - 0.03, y + 0.012],
        );
        if v - deep / 2.0 > 7.15 {
            let v = v - deep / 2.0;
            lathe(
                s,
                DARK,
                at(5.8, v).to_array(),
                &[
                    (y, 0.02),
                    (y + 0.15, 0.022),
                    (y + 0.3, 0.03),
                    (y + 0.55, 0.014),
                    (climb(v) + 0.88, 0.018),
                ],
                6,
                0.0,
            );
        }
    }
    let count = ((UPPER - TURN) / 0.18f32).round() as usize;
    let deep = (AGAIN[1] - AGAIN[0] + 0.04) / count as f32;
    for i in 0..count {
        let (v, y) = (
            AGAIN[0] - 0.02 + deep * i as f32,
            TURN + (UPPER - TURN) * (i + 1) as f32 / count as f32,
        );
        cube_on(
            s,
            DARK,
            [SECOND[0] + 0.03, v - 0.02, SECOND[1] - 0.03, v + deep],
            [y - 0.035, y + 0.012],
        );
        let v = v + deep / 2.0;
        lathe(
            s,
            DARK,
            at(5.72, v).to_array(),
            &[(y, 0.018), (y + 0.3, 0.028), (climb_again(v) + 0.88, 0.016)],
            6,
            0.0,
        );
    }
    // The wall of upright boards from the floor to the ceiling, and the ends of the steps before it.
    cube_on(s, WHITE, [5.77, AGAIN[0] - 0.02, 5.83, 7.15], [FLOOR, CEIL]);
    cube_on(
        s,
        WHITE,
        [5.83, CLIMB[1] - 0.07, 6.71, CLIMB[1] - 0.03],
        [FLOOR, TURN - 0.13],
    );
    let f = SITE.left(5.77);
    for i in 1..11 {
        let v = -7.15 + 0.13 * i as f32;
        slab(
            s,
            SHADE,
            f,
            [v - 0.005, v + 0.005],
            [FLOOR + 0.02, climb_again(-v) - 0.4],
            [0.0, 0.005],
        );
    }
    prism(
        s,
        WHITE,
        f,
        &[
            [-8.4, FLOOR],
            [-7.15, FLOOR],
            [-7.15, climb(7.15) - 0.04],
            [-8.4, FLOOR + 0.1],
        ],
        [-0.05, 0.0],
    );
    // The sloping panels under the second flight.
    let y = |v: f32| climb_again(v) - 0.31;
    let c = [
        SITE.p3(SECOND[0], y(AGAIN[0]), AGAIN[0]),
        SITE.p3(SECOND[1], y(AGAIN[0]), AGAIN[0]),
        SITE.p3(SECOND[1], y(AGAIN[1]), AGAIN[1]),
        SITE.p3(SECOND[0], y(AGAIN[1]), AGAIN[1]),
    ];
    sheet3(s, WHITE, &c, c[0] - Vec3::Y * 500.0);
    for i in 0..4 {
        let (a, b) = (AGAIN[0] + 0.1 + 0.41 * i as f32, AGAIN[0] + 0.43 + 0.41 * i as f32);
        let c = [
            SITE.p3(5.05, y(a) - 0.012, a),
            SITE.p3(5.65, y(a) - 0.012, a),
            SITE.p3(5.65, y(b) - 0.012, b),
            SITE.p3(5.05, y(b) - 0.012, b),
        ];
        sheet3(s, SHADE, &c, c[0] - Vec3::Y * 500.0);
    }
    cube_on(
        s,
        WHITE,
        [SECOND[0], AGAIN[0] - 0.03, SECOND[1], AGAIN[0] + 0.01],
        [y(AGAIN[0]) - 0.02, TURN - 0.02],
    );
    let edge = SITE.left(SECOND[0]);
    prism(
        s,
        WHITE,
        edge,
        &[
            [-AGAIN[1], y(AGAIN[1])],
            [-AGAIN[0], y(AGAIN[0])],
            [-AGAIN[0], TURN],
            [-AGAIN[1], UPPER],
        ],
        [-0.02, 0.012],
    );
    // The edges of the upper floor round the well.
    cube_on(s, WHITE, [4.76, 4.91, 4.872, AGAIN[1]], [CEIL - 0.01, UPPER - 0.07]);
    cube_on(
        s,
        WHITE,
        [4.88, AGAIN[1] + 0.02, 6.715, AGAIN[1] + 0.08],
        [CEIL - 0.01, UPPER - 0.03],
    );
    // The newel with its carved head, and the rails.
    let newel = [5.72, CLIMB[0] - 0.02, 5.86, CLIMB[0] + 0.12];
    cube_on(s, DARK, newel, [FLOOR, FLOOR + 1.08]);
    for (y, by) in [([0.0, 0.2], 0.02), ([0.62, 0.66], 0.015), ([1.02, 1.08], 0.025)] {
        cube_on(
            s,
            DARK,
            [newel[0] - by, newel[1] - by, newel[2] + by, newel[3] + by],
            y.map(|y| FLOOR + y),
        );
    }
    lathe(
        s,
        DARK,
        at(5.79, CLIMB[0] + 0.05).to_array(),
        &[
            (FLOOR + 1.08, 0.05),
            (FLOOR + 1.11, 0.03),
            (FLOOR + 1.17, 0.065),
            (FLOOR + 1.24, 0.04),
            (FLOOR + 1.27, 0.0),
        ],
        10,
        0.0,
    );
    beam(
        s,
        DARK,
        SITE.p3(5.8, FLOOR + 0.92, CLIMB[0]),
        SITE.p3(5.8, climb(7.12) + 0.9, 7.12),
        [0.06, 0.06],
    );
    beam(
        s,
        DARK,
        SITE.p3(5.72, TURN + 0.9, AGAIN[0]),
        SITE.p3(5.72, UPPER + 0.92, AGAIN[1]),
        [0.06, 0.06],
    );
    for v in [AGAIN[0], AGAIN[1] + 0.02] {
        let y = if v < 6.0 { TURN } else { UPPER };
        cube_on(s, DARK, [5.725, v - 0.05, 5.836, v + 0.05], [y, y + 1.05]);
    }
    beam(
        s,
        DARK,
        SITE.p3(5.8, UPPER + 0.92, AGAIN[1] + 0.02),
        SITE.p3(6.66, UPPER + 0.92, AGAIN[1] + 0.02),
        [0.06, 0.06],
    );
    for i in 1..7 {
        lathe(
            s,
            DARK,
            at(5.82 + 0.12 * i as f32, AGAIN[1] + 0.02).to_array(),
            &[(UPPER, 0.018), (UPPER + 0.3, 0.028), (UPPER + 0.9, 0.016)],
            6,
            0.0,
        );
    }
}

/// The black steel stair on the east side.
fn fire_stair(s: &mut Scene) {
    let [a, b, c, d] = LANDS;
    let y = UPPER - 0.05;
    let ground = map::ground(at(a, 11.0));
    for v in [b + 0.05, d - 0.05] {
        cube_on(
            s,
            BLACK,
            [a + 0.01, v - 0.04, a + 0.09, v + 0.04],
            [ground - 0.3, y - 0.08],
        );
    }
    for (p, q) in [
        ([a + 0.03, b + 0.03], [a + 0.03, d]),
        ([a + 0.03, b + 0.03], [c - 0.08, b + 0.03]),
        ([FIRE_U[1] + 0.04, FIRE[1] + 0.03], [c - 0.08, FIRE[1] + 0.03]),
    ] {
        for h in [0.5, 1.0] {
            beam(
                s,
                BLACK,
                SITE.p3(p[0], y + h, p[1]),
                SITE.p3(q[0], y + h, q[1]),
                [0.035, 0.035],
            );
        }
        for e in [p, q] {
            cube_on(
                s,
                BLACK,
                [e[0] - 0.02, e[1] - 0.02, e[0] + 0.02, e[1] + 0.02],
                [y, y + 1.0],
            );
        }
    }
}

/// The porch at the back: its posts, one of them with a bracket, the boards over them, a hood over the window and a lantern.
fn back(s: &mut Scene) {
    let head = 66.95;
    for [u, v] in [[7.3, 22.02], [7.3, 18.0]] {
        cube_on(s, WHITE, [u - 0.065, v - 0.065, u + 0.065, v + 0.065], [PORCH, head]);
    }
    let (f, _) = SITE.between([7.3, 22.02], [6.3, 22.02]);
    fretwork(s, f.moved(-0.5, 0.0, 0.0), head);
    cube_on(s, WHITE, [7.22, 17.9, 7.38, 22.1], [head, 67.25]);
    cube_on(s, WHITE, [5.28, 21.94, 7.38, 22.1], [head, 67.25]);
    poly(
        s,
        SIDING,
        SITE.behind(22.1),
        &[[-7.38, 67.25], [-5.2, 67.25], [-5.2, 68.3], [-7.38, 67.42]],
        0.0,
    );
    SITE.level(
        s,
        C(0xc6cbc6),
        &[[5.28, 17.98], [7.3, 17.98], [7.3, 22.0], [5.28, 22.0]],
        67.0,
        false,
    );
    let f = SITE.behind(22.1);
    prism(
        s,
        C(0x4a4a48),
        SITE.left(2.35),
        &[
            [-22.1, FLOOR + 2.85],
            [-22.1, FLOOR + 2.32],
            [-22.72, FLOOR + 2.32],
            [-22.7, FLOOR + 2.42],
        ]
        .map(|[v, y]| [v, y]),
        [-1.2, 0.0],
    );
    slab(s, WHITE, f, [-3.55, -2.35], [FLOOR + 2.24, FLOOR + 2.32], [0.58, 0.62]);
    let p = at(6.2, 20.0);
    drum(s, BLACK, p.to_array(), (66.75, 0.01), (67.0, 0.02), 6, 0.0);
    drum(s, M(Mat::LitGlass), p.to_array(), (66.5, 0.07), (66.75, 0.08), 6, 0.0);
    // The chimney on the west side, which stops at the eaves.
    cube_on(s, SIDING, [11.2, 12.35, 11.68, 13.05], [FOOT, 71.35]);
    cube_on(s, CAP, [11.18, 12.31, 11.72, 13.09], [71.35, 71.45]);
}
