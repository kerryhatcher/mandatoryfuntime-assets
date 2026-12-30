//! The walls, floors, windows, the stair and the porch. Places are `[u, v]`.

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
const PAPER: Ink = C(0xd6cfb8);
const HALL: Side = room(PAPER);
const PARLOR: Side = room(C(0xdedacb));
const DINING: Side = room(C(0xa9b6a2));
const LIBRARY: Side = room(C(0x8a9a94));
const REST: Side = room(C(0xc3cdd3));
const COOK: Side = room(C(0xdcd3b2));
const WASH: Side = room(C(0xd3dad8));
const SUN: Side = room(C(0xdcdccf));
/// The outside of a dormer.
const EAVES: Side = Side {
    floor: Some(UPPER),
    ..OUT
};
const LANDING: Side = above(PAPER);
const BED: [Side; 3] = [above(C(0xc9d0bb)), above(C(0xd6c4b8)), above(C(0xd9d3c0))];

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
/// The windows of the lower floor and those of the upper one, over their floors.
const TALL: [f32; 2] = [0.72, 2.55];
const TOP: [f32; 2] = [0.95, 2.65];
const SMALL: [f32; 2] = [1.05, 2.3];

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
/// line. Its openings are given by where they are along `u` or `v`, and by heights over the floor of the room behind it.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    [foot, high]: [f32; 2],
    holes: &[([f32; 2], [f32; 2], Fill)],
) -> Run {
    let axis = usize::from(a[0] == b[0]);
    let along = |x: f32| (x - a[axis]).abs();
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
    let base = (sides[0].floor.is_none() && foot < FLOOR).then_some((FLOOR - 0.25, SHADE));
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides,
        thick: [thick / 2.0; 2],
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

fn outer() -> Vec<Run> {
    let (low, up) = ([FOOT, UPPER], [UPPER, 61.5]);
    let wing = [FOOT, 58.25];
    vec![
        // The front, one part for each room behind it: a door with lights beside and over it, and five windows above.
        wall(
            [0.7, 2.6],
            [5.84, 2.6],
            [OUT, PARLOR],
            low,
            &[([1.65, 2.65], TALL, Glass(1)), ([4.35, 5.35], TALL, Glass(1))],
        ),
        wall(
            [5.84, 2.6],
            [9.16, 2.6],
            [OUT, HALL],
            low,
            &[
                ([6.62, 6.92], [0.75, 2.02], Glass(1)),
                (
                    [7.01, 7.99],
                    [0.0, 2.05],
                    Fill::Door(Leaf {
                        id: "solomon_front",
                        label: "Front door",
                        mat: Mat::RedCloth,
                        left: true,
                        ..LEAF
                    }),
                ),
                ([8.08, 8.38], [0.75, 2.02], Glass(1)),
                ([6.64, 8.36], [2.17, 2.47], Glass(6)),
            ],
        ),
        wall(
            [9.16, 2.6],
            [14.3, 2.6],
            [OUT, LIBRARY],
            low,
            &[([9.65, 10.65], TALL, Glass(1)), ([12.35, 13.35], TALL, Glass(1))],
        ),
        wall(
            [0.7, 2.6],
            [5.84, 2.6],
            [OUT, BED[0]],
            up,
            &[([1.65, 2.6], TOP, Glass(1)), ([4.35, 5.3], TOP, Glass(1))],
        ),
        wall(
            [5.84, 2.6],
            [9.16, 2.6],
            [OUT, LANDING],
            up,
            &[([7.02, 7.97], TOP, Glass(1))],
        ),
        wall(
            [9.16, 2.6],
            [14.3, 2.6],
            [OUT, BED[1]],
            up,
            &[([9.7, 10.65], TOP, Glass(1)), ([12.4, 13.35], TOP, Glass(1))],
        ),
        // The ends, with a window on each side of the chimney.
        wall(
            [0.7, 8.3],
            [0.7, 2.6],
            [OUT, PARLOR],
            low,
            &[([7.75, 6.95], TALL, Glass(1)), ([4.05, 3.25], TALL, Glass(1))],
        ),
        wall(
            [14.3, 2.6],
            [14.3, 8.3],
            [OUT, LIBRARY],
            low,
            &[([3.25, 4.05], TALL, Glass(1)), ([6.95, 7.75], TALL, Glass(1))],
        ),
        under(
            wall(
                [0.7, 8.3],
                [0.7, 2.6],
                [OUT, BED[0]],
                up,
                &[([7.75, 6.95], TOP, Glass(1)), ([4.05, 3.25], TOP, Glass(1))],
            ),
            &[[0.0, 61.5], [2.85, 62.98], [5.7, 61.5]],
        ),
        under(
            wall(
                [14.3, 2.6],
                [14.3, 8.3],
                [OUT, BED[1]],
                up,
                &[([3.25, 4.05], TOP, Glass(1)), ([6.95, 7.75], TOP, Glass(1))],
            ),
            &[[0.0, 61.5], [2.85, 62.98], [5.7, 61.5]],
        ),
        // The back of the high part. Over the wing it opens to the head of the stair.
        wall([14.3, 8.3], [14.1, 8.3], [OUT, LIBRARY], low, &[]),
        wall([1.9, 8.3], [0.7, 8.3], [OUT, PARLOR], low, &[]),
        wall([14.3, 8.3], [9.04, 8.3], [OUT, BED[1]], up, &[]),
        wall(
            [9.04, 8.3],
            [5.96, 8.3],
            [LANDING, LANDING],
            up,
            &[([8.98, 6.06], [0.0, 2.4], Open)],
        ),
        wall([5.96, 8.3], [0.7, 8.3], [OUT, BED[0]], up, &[]),
        // The wing.
        wall(
            [1.9, 16.9],
            [1.9, 12.84],
            [OUT, COOK],
            wing,
            &[([15.3, 14.3], SMALL, Glass(1))],
        ),
        wall(
            [1.9, 12.84],
            [1.9, 8.3],
            [OUT, DINING],
            wing,
            &[([12.75, 11.95], TALL, Glass(1)), ([9.9, 9.1], TALL, Glass(1))],
        ),
        wall(
            [14.1, 8.3],
            [14.1, 12.84],
            [OUT, REST],
            wing,
            &[([9.1, 9.9], TALL, Glass(1)), ([11.95, 12.75], TALL, Glass(1))],
        ),
        wall(
            [14.1, 12.84],
            [14.1, 16.9],
            [OUT, WASH],
            wing,
            &[([14.6, 15.3], SMALL, Glass(1))],
        ),
        wall([2.9, 16.9], [1.9, 16.9], [OUT, COOK], [FOOT, CEIL], &[]),
        // The gable over the low part, in pieces, as only what is straight can have windows.
        under(
            wall([14.1, 16.9], [11.3, 16.9], [OUT, BED[2]], [CEIL, 58.25], &[]),
            &[[0.0, 58.27], [2.8, 60.37]],
        ),
        wall(
            [11.3, 16.9],
            [4.7, 16.9],
            [OUT, BED[2]],
            [CEIL, 60.32],
            &[
                ([11.15, 10.25], [0.95, 2.0], Glass(1)),
                ([7.0, 6.1], [0.95, 2.0], Glass(1)),
            ],
        ),
        under(
            wall([4.7, 16.9], [1.9, 16.9], [OUT, BED[2]], [CEIL, 58.25], &[]),
            &[[0.0, 60.37], [2.8, 58.27]],
        ),
        under(
            wall([11.3, 16.9], [4.7, 16.9], [OUT, BED[2]], [60.32, 60.36], &[]),
            &[[0.0, 60.37], [3.3, 62.84], [6.6, 60.37]],
        ),
        // The low part behind, and the small gable beside it.
        wall(
            [14.3, 16.9],
            [14.3, 21.4],
            [OUT, SUN],
            [FOOT, 57.55],
            &[
                ([17.6, 18.6], [0.8, 2.3], Glass(1)),
                ([19.6, 20.6], [0.8, 2.3], Glass(1)),
            ],
        ),
        wall(
            [14.3, 21.4],
            [5.6, 21.4],
            [OUT, SUN],
            [FOOT, 57.55],
            &[
                ([13.4, 11.2], [0.8, 2.3], Glass(4)),
                (
                    [9.85, 8.9],
                    WAY,
                    Fill::Door(Leaf {
                        id: "solomon_back",
                        label: "Back door",
                        panes: 4,
                        ..LEAF
                    }),
                ),
                ([7.6, 6.6], [0.8, 2.3], Glass(1)),
            ],
        ),
        under(
            wall(
                [5.6, 21.4],
                [2.9, 21.4],
                [OUT, COOK],
                [FOOT, 58.55],
                &[([4.75, 3.75], SMALL, Glass(1))],
            ),
            &[[0.0, 58.62], [1.35, 59.72], [2.7, 58.62]],
        ),
        wall(
            [2.9, 21.4],
            [2.9, 16.9],
            [OUT, COOK],
            [FOOT, 58.55],
            &[([19.7, 18.8], SMALL, Glass(1))],
        ),
        // Its wall over the flat roof.
        wall([5.6, 16.9], [5.6, 21.4], [OUT, OUT], [57.6, 58.55], &[]),
    ]
}

fn inner() -> Vec<Run> {
    let (low, up) = ([FLOOR - 0.1, CEIL], [UPPER - 0.1, HIGH]);
    vec![
        // The lower hall, the parlor at its left and the library at its right.
        wall(
            [5.9, 2.75],
            [5.9, 8.18],
            [HALL, PARLOR],
            low,
            &[([2.95, 3.9], WAY, door("solomon_parlor", "Parlor", true))],
        ),
        wall(
            [9.1, 8.18],
            [9.1, 2.75],
            [HALL, LIBRARY],
            low,
            &[([5.55, 4.6], WAY, door("solomon_library", "Library", true))],
        ),
        // Between the high part and the wing: a wide door from the parlor, and the arch at the end of the hall.
        wall(
            [14.08, 8.3],
            [9.0, 8.3],
            [REST, LIBRARY],
            low,
            &[([11.9, 10.95], WAY, other("solomon_rest", "Bedroom", true))],
        ),
        wall([9.0, 8.3], [6.0, 8.3], [HALL, HALL], low, &[(ARCH, [0.0, 2.5], Open)]),
        wall(
            [6.0, 8.3],
            [1.92, 8.3],
            [DINING, PARLOR],
            low,
            &[([5.0, 3.4], [0.0, 2.25], Open)],
        ),
        // The wing: dining room, rear hall and bedroom, then the kitchen, the passage and the bath.
        wall(
            [5.9, 8.42],
            [5.9, 12.9],
            [HALL, DINING],
            low,
            &[([9.7, 10.65], WAY, door("solomon_dining", "Dining room", true))],
        ),
        wall(
            [9.1, 12.9],
            [9.1, 8.42],
            [HALL, REST],
            low,
            &[([12.5, 11.55], WAY, door("solomon_rest_two", "Bedroom", true))],
        ),
        wall([13.98, 12.9], [9.1, 12.9], [WASH, REST], low, &[]),
        wall(
            [9.1, 12.9],
            [6.9, 12.9],
            [HALL, HALL],
            low,
            &[([8.8, 7.3], [0.0, 2.3], Open)],
        ),
        wall([6.9, 12.9], [5.9, 12.9], [COOK, HALL], low, &[]),
        wall(
            [5.9, 12.9],
            [2.02, 12.9],
            [COOK, DINING],
            low,
            &[(
                [4.1, 3.15],
                WAY,
                Fill::Door(Leaf {
                    id: "solomon_kitchen",
                    label: "Kitchen",
                    open: true,
                    back: false,
                    ..LEAF
                }),
            )],
        ),
        wall(
            [6.98, 12.98],
            [6.98, 16.82],
            [HALL, COOK],
            low,
            &[([15.0, 15.95], WAY, other("solomon_kitchen_two", "Kitchen", true))],
        ),
        wall(
            [9.1, 16.82],
            [9.1, 12.98],
            [HALL, WASH],
            low,
            &[([14.5, 13.55], WAY, other("solomon_bath", "Bath", true))],
        ),
        wall([13.98, 16.9], [9.1, 16.9], [SUN, WASH], low, &[]),
        wall(
            [9.1, 16.9],
            [6.9, 16.9],
            [SUN, HALL],
            low,
            &[([8.8, 7.3], [0.0, 2.3], Open)],
        ),
        wall(
            [6.9, 16.9],
            [2.92, 16.9],
            [SUN, COOK],
            low,
            &[([4.9, 3.95], WAY, door("solomon_pantry", "Pantry", true))],
        ),
        wall(
            [5.6, 17.0],
            [5.6, 21.28],
            [SUN, COOK],
            [FLOOR - 0.1, 57.5],
            &[([19.2, 20.15], WAY, other("solomon_pantry_two", "Pantry", true))],
        ),
        // The upper hall and its bedrooms.
        wall(
            [5.9, 2.75],
            [5.9, 8.18],
            [LANDING, BED[0]],
            up,
            &[([2.95, 3.9], WAY, door("solomon_bed_one", "Bedroom", true))],
        ),
        wall(
            [9.1, 8.18],
            [9.1, 2.75],
            [LANDING, BED[1]],
            up,
            &[([5.55, 4.6], WAY, door("solomon_bed_two", "Bedroom", true))],
        ),
        // The head of the stair, under the roof of the wing, and the room there with its two dormers.
        wall([5.98, 8.3], [5.98, 9.5], [LANDING, BED[2]], [UPPER - 0.1, 60.6], &[]),
        wall([9.06, 9.5], [9.06, 8.3], [LANDING, BED[2]], [UPPER - 0.1, 60.6], &[]),
        Run {
            thick: [0.05, 0.07],
            ..wall(
                [5.0, 9.52],
                [11.0, 9.52],
                [LANDING, BED[2]],
                [UPPER - 0.1, 60.5],
                &[([6.42, 7.38], WAY, door("solomon_attic", "Room under the roof", true))],
            )
        },
        under(
            wall([4.0, 9.5], [5.0, 9.5], [LANDING, BED[2]], [UPPER - 0.1, 59.7], &[]),
            &[[0.0, 59.7], [1.0, 60.5]],
        ),
        under(
            wall([11.0, 9.5], [12.0, 9.5], [LANDING, BED[2]], [UPPER - 0.1, 59.7], &[]),
            &[[0.0, 60.5], [1.0, 59.7]],
        ),
        wall(
            [KNEE[0], 9.6],
            [KNEE[0], DORMER[0]],
            [BED[2], BED[2]],
            [UPPER - 0.1, 59.7],
            &[],
        ),
        wall(
            [KNEE[0], DORMER[1]],
            [KNEE[0], 16.8],
            [BED[2], BED[2]],
            [UPPER - 0.1, 59.7],
            &[],
        ),
        wall(
            [KNEE[1], DORMER[0]],
            [KNEE[1], 9.6],
            [BED[2], BED[2]],
            [UPPER - 0.1, 59.7],
            &[],
        ),
        wall(
            [KNEE[1], 16.8],
            [KNEE[1], DORMER[1]],
            [BED[2], BED[2]],
            [UPPER - 0.1, 59.7],
            &[],
        ),
        // The dormers: cheeks, and a window each. The cheeks end at the low walls; `roofs` draws the rest of them.
        wall(
            [4.0, DORMER[1]],
            [3.05, DORMER[1]],
            [EAVES, BED[2]],
            [UPPER - 0.1, 60.75],
            &[],
        ),
        wall(
            [3.05, DORMER[0]],
            [4.0, DORMER[0]],
            [EAVES, BED[2]],
            [UPPER - 0.1, 60.75],
            &[],
        ),
        wall(
            [12.95, DORMER[1]],
            [12.0, DORMER[1]],
            [EAVES, BED[2]],
            [UPPER - 0.1, 60.75],
            &[],
        ),
        wall(
            [12.0, DORMER[0]],
            [12.95, DORMER[0]],
            [EAVES, BED[2]],
            [UPPER - 0.1, 60.75],
            &[],
        ),
        wall(
            [3.05, DORMER[1] + 0.06],
            [3.05, DORMER[0] - 0.06],
            [EAVES, BED[2]],
            [UPPER - 0.1, 60.75],
            &[([DORMER[1] - 0.3, DORMER[0] + 0.3], [0.95, 2.2], Glass(1))],
        ),
        wall(
            [12.95, DORMER[0] - 0.06],
            [12.95, DORMER[1] + 0.06],
            [EAVES, BED[2]],
            [UPPER - 0.1, 60.75],
            &[([DORMER[0] + 0.3, DORMER[1] - 0.3], [0.95, 2.2], Glass(1))],
        ),
    ]
}

/// The steps behind go from here to there along `u`.
const REAR: [f32; 2] = [10.7, 12.9];
/// The low walls of the room under the roof, and where the dormers are in them.
pub const KNEE: [f32; 2] = [4.0, 12.0];
pub const DORMER: [f32; 2] = [11.6, 13.3];
/// The arch at the end of the hall.
const ARCH: [f32; 2] = [8.75, 7.3];

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// The stair: its sides, and its foot and head along `v`.
const STAIR: [f32; 2] = [5.9, 7.02];
const CLIMB: [f32; 2] = [4.2, 8.2];

fn climb(v: f32) -> f32 {
    FLOOR + (UPPER - FLOOR) * ((v - CLIMB[0]) / (CLIMB[1] - CLIMB[0])).clamp(0.0, 1.0)
}

/// The porch, its columns, and where they stand.
const DECK: [f32; 4] = [0.55, -1.15, 14.45, 2.62];
const COLUMNS: [f32; 6] = [0.8, 3.48, 6.16, 8.84, 11.52, 14.2];
const ROW: f32 = -0.9;
/// The way from the walk is between the third column and the fourth.
fn rails() -> Vec<[[f32; 2]; 2]> {
    let mut all: Vec<_> = COLUMNS
        .windows(2)
        .enumerate()
        .filter(|(i, _)| *i != 2)
        .map(|(_, w)| [[w[0] + 0.12, ROW], [w[1] - 0.12, ROW]])
        .collect();
    all.extend([COLUMNS[0], COLUMNS[5]].map(|u| [[u, ROW + 0.12], [u, 2.5]]));
    all
}

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(r), y, 0.28, mat, Mat::Trim);
    floor(m, [0.75, 2.62, 14.25, 8.24], FLOOR, Mat::OakFloor);
    floor(m, [1.95, 8.24, 14.05, 12.84], FLOOR, Mat::OakFloor);
    floor(m, [1.95, 12.84, 6.92, 16.84], FLOOR, Mat::Terracotta);
    floor(m, [6.92, 12.84, 9.16, 16.84], FLOOR, Mat::OakFloor);
    floor(m, [9.16, 12.84, 14.05, 16.84], FLOOR, Mat::Cream);
    floor(m, [2.95, 16.84, 14.25, 21.35], FLOOR, Mat::RedPaver);
    m.floor(area(DECK), PORCH, 0.14, Mat::PaintGrey, Mat::Trim);
    // The upper floor round the well of the stair, and that under the roof.
    for r in [
        [0.75, 2.65, 5.96, 8.25],
        [5.96, 2.65, 7.06, 4.1],
        [7.06, 2.65, 14.25, 8.25],
        [6.0, 8.25, 9.0, 9.56],
        [3.95, 9.56, 12.05, 16.85],
        [3.12, DORMER[0], 3.95, DORMER[1]],
        [12.05, DORMER[0], 12.88, DORMER[1]],
    ] {
        floor(m, r, UPPER, Mat::OakFloor);
    }
    let middle = (STAIR[0] + STAIR[1]) / 2.0;
    outdoors::steps(
        m,
        at(middle, CLIMB[0]),
        at(middle, CLIMB[1] + 0.06),
        STAIR[1] - STAIR[0] - 0.06,
        [FLOOR, UPPER],
        Mat::Trim,
    );
    // The landing behind with its steps, as today.
    m.floor(area([8.0, 21.3, 10.7, 24.2]), FLOOR - 0.12, 0.14, Mat::Sage, Mat::Trim);
    let low = map::ground(at(REAR[1], 23.4)) + 0.02;
    outdoors::steps(
        m,
        at(REAR[1], 23.4),
        at(REAR[0], 23.4),
        1.3,
        [low, FLOOR - 0.12],
        Mat::Trim,
    );
    for v in [22.71, 24.09] {
        outdoors::handrail(
            m,
            at(REAR[1] - 0.1, v),
            at(REAR[0] + 0.02, v),
            [low + 0.07, FLOOR - 0.12],
            Mat::Trim,
        );
    }
    for run in runs() {
        run.build(m);
    }
    m.sign(
        "2619",
        Mat::Charcoal,
        at(7.5, 2.53),
        FLOOR + 2.68,
        at(0.0, -1.0) - at(0.0, 0.0),
        0.02,
    );
}

pub fn draw(s: &mut Scene) {
    for (i, run) in runs().iter().enumerate() {
        run.draw(s);
        if matches!(run.sides[0].wall, C(0xe4e4df)) {
            siding(s, run, i < 3);
            windows(s, run, i < 10);
        }
    }
    entrance(s);
    porch(s);
    arch(s);
    stair(s);
    back(s);
    for (u, v, y) in [
        (0.7, 2.6, 61.5),
        (14.3, 2.6, 61.5),
        (0.7, 8.3, 61.4),
        (14.3, 8.3, 61.4),
        (1.9, 16.9, 57.8),
        (14.1, 16.9, 57.6),
        (14.3, 21.4, 57.5),
        (2.9, 21.4, 58.5),
        (5.6, 21.4, 58.5),
    ] {
        let foot = if v < 9.0 && v > 8.0 { 57.0 } else { FLOOR - 0.24 };
        cube_on(s, WHITE, [u - 0.07, v - 0.07, u + 0.07, v + 0.07], [foot, y]);
    }
}

fn top(run: &Run, u: f32) -> f32 {
    run.crown.windows(2).find(|w| u <= w[1][0]).map_or(run.high, |w| {
        w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
    })
}

/// The lines between the boards, and the board over the foundation. Under the porch the boards are flush.
fn siding(s: &mut Scene, run: &Run, flush: bool) {
    let (f, long) = (run.front(), run.length());
    let edge = |h: &Hole| if matches!(h.fill, Glass(_)) { 0.13 } else { 0.1 };
    let crest = run.crown.iter().map(|p| p[1]).fold(run.high, f32::max);
    let every = if flush { 0.3 } else { 0.14 };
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
                slab(
                    s,
                    LINE,
                    f,
                    [a, b],
                    [y, y + if flush { 0.007 } else { 0.014 }],
                    [-0.01, 0.006],
                );
            }
        }
        y += every;
    }
    if run.foot < FLOOR {
        for [a, b] in spans(
            [0.0, long],
            run.holes
                .iter()
                .filter(|h| h.y[0] < FLOOR + 0.05)
                .map(|h| [h.at[0], h.at[1]]),
        ) {
            slab(s, WHITE, f, [a, b], [FLOOR - 0.25, FLOOR - 0.05], [-0.01, 0.03]);
        }
    }
}

/// The sashes, six panes over six, with shutters of boards on the high part.
fn windows(s: &mut Scene, run: &Run, shut: bool) {
    let f = run.front();
    let d = -(run.thick[0] + run.thick[1]) / 2.0;
    let inks = [WHITE, WHITE];
    for h in run
        .holes
        .iter()
        .filter(|h| matches!(h.fill, Glass(1)) && h.y[1] - h.y[0] > 1.1 && h.at[1] - h.at[0] > 0.5)
    {
        let ([a, b], [low, high]) = (h.at, h.y);
        slab(
            s,
            WHITE,
            f,
            [a - 0.13, b + 0.13],
            [high + 0.07, high + 0.16],
            [-0.01, 0.05],
        );
        let meet = (low + high) / 2.0;
        member(s, f, [a + 0.05, b - 0.05], [meet - 0.025, meet + 0.025], d, 0.05, inks);
        let p = |k: usize| a + 0.055 + (b - a - 0.11) * k as f32 / 3.0;
        for [from, to] in [[low + 0.055, meet - 0.025], [meet + 0.025, high - 0.055]] {
            for i in 1..3 {
                member(s, f, [p(i) - 0.011, p(i) + 0.011], [from, to], d, 0.03, inks);
            }
            let y = (from + to) / 2.0;
            for k in 0..3 {
                member(
                    s,
                    f,
                    [
                        p(k) + if k > 0 { 0.011 } else { 0.0 },
                        p(k + 1) - if k < 2 { 0.011 } else { 0.0 },
                    ],
                    [y - 0.011, y + 0.011],
                    d,
                    0.03,
                    inks,
                );
            }
        }
        if shut {
            let wide = (b - a) / 2.0 - 0.07;
            for from in [a - 0.1 - wide, b + 0.1] {
                shutter(s, f, [from, from + wide], [low - 0.05, high + 0.03]);
            }
        }
    }
}

/// Four boards behind two battens, on hooks.
fn shutter(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(s, SHUTTER, f, [a, b], [low, high], [0.0, 0.035]);
    for i in 1..3 {
        let u = a + (b - a) * i as f32 / 3.0;
        slab(s, C(0x161924), f, [u - 0.006, u + 0.006], [low, high], [0.03, 0.041]);
    }
    let tall = high - low;
    for y in [low + tall * 0.13, low + tall * 0.83] {
        slab(
            s,
            SHUTTER,
            f,
            [a + 0.02, b - 0.02],
            [y - 0.045, y + 0.045],
            [0.03, 0.06],
        );
    }
    slab(
        s,
        BLACK,
        f,
        [(a + b) / 2.0 - 0.012, (a + b) / 2.0 + 0.012],
        [low - 0.07, low + 0.02],
        [0.0, 0.055],
    );
}

/// The casing of the front door with its barely pointed head and the number, two lanterns, and panels under the side lights.
fn entrance(s: &mut Scene) {
    let f = SITE.facing(2.6);
    let y = |h: f32| FLOOR + h;
    for u in [6.965, 8.035] {
        slab(s, WHITE, f, [u - 0.022, u + 0.022], [y(0.0), y(2.1)], [-0.02, 0.045]);
    }
    for u in [6.79, 8.21] {
        slab(s, WHITE, f, [u - 0.16, u + 0.16], [y(0.0), y(0.68)], [-0.02, 0.02]);
        slab(s, SHADE, f, [u - 0.1, u + 0.1], [y(0.12), y(0.58)], [0.0, 0.028]);
        slab(s, WHITE, f, [u - 0.08, u + 0.08], [y(0.15), y(0.55)], [0.0, 0.038]);
        for h in [1.17, 1.6] {
            slab(s, WHITE, f, [u - 0.15, u + 0.15], [y(h), y(h + 0.02)], [-0.11, -0.05]);
        }
    }
    for u in [6.52, 8.48] {
        slab(s, WHITE, f, [u - 0.09, u + 0.09], [y(0.0), y(2.56)], [0.0, 0.055]);
    }
    prism(
        s,
        WHITE,
        f,
        &[
            [6.4, y(2.56)],
            [8.6, y(2.56)],
            [8.6, y(2.76)],
            [7.5, y(2.84)],
            [6.4, y(2.76)],
        ],
        [-0.01, 0.06],
    );
    prism(
        s,
        WHITE,
        f,
        &[
            [6.36, y(2.76)],
            [8.64, y(2.76)],
            [8.64, y(2.8)],
            [7.5, y(2.885)],
            [6.36, y(2.8)],
        ],
        [-0.01, 0.1],
    );
    for u in [6.02, 8.98] {
        slab(s, BLACK, f, [u - 0.04, u + 0.04], [y(1.5), y(1.9)], [0.0, 0.03]);
        let p = f.p(u, 0.0, 0.17);
        beam(s, BLACK, f.p(u, y(1.75), 0.02), f.p(u, y(1.98), 0.17), [0.02, 0.02]);
        drum(
            s,
            M(Mat::LitGlass),
            [p.x, p.z],
            (y(1.6), 0.045),
            (y(1.86), 0.075),
            6,
            0.0,
        );
        lathe(
            s,
            BLACK,
            [p.x, p.z],
            &[(y(1.86), 0.09), (y(1.94), 0.03), (y(2.0), 0.012)],
            6,
            0.0,
        );
        lathe(
            s,
            BLACK,
            [p.x, p.z],
            &[(y(1.45), 0.01), (y(1.57), 0.02), (y(1.6), 0.05)],
            6,
            0.0,
        );
    }
}

fn porch(s: &mut Scene) {
    let [u0, v0, u1, v1] = DECK;
    let brick = M(Mat::RedBrick);
    slab(
        s,
        brick,
        SITE.facing(v0 + 0.04),
        [u0 + 0.04, u1 - 0.04],
        [FOOT, PORCH - 0.14],
        [-0.2, 0.0],
    );
    slab(
        s,
        brick,
        SITE.left(u0 + 0.04),
        [-v1, -v0 - 0.04],
        [FOOT, PORCH - 0.14],
        [-0.2, 0.0],
    );
    slab(
        s,
        brick,
        SITE.right(u1 - 0.04),
        [v0 + 0.04, v1],
        [FOOT, PORCH - 0.14],
        [-0.2, 0.0],
    );
    // Boards of the floor.
    let mut u = u0 + 0.1;
    while u < u1 - 0.05 {
        SITE.level(
            s,
            C(0x4b5054),
            &[[u, v0], [u + 0.007, v0], [u + 0.007, v1 - 0.05], [u, v1 - 0.05]],
            PORCH + 0.012,
            true,
        );
        u += 0.1;
    }
    let spring = 57.3;
    for u in COLUMNS {
        cube_on(
            s,
            WHITE,
            [u - 0.125, ROW - 0.125, u + 0.125, ROW + 0.125],
            [PORCH, spring],
        );
        cube_on(
            s,
            WHITE,
            [u - 0.15, ROW - 0.15, u + 0.15, ROW + 0.15],
            [PORCH, PORCH + 0.16],
        );
        for (y, out) in [(spring - 0.2, 0.145), (spring - 0.1, 0.165), (spring - 0.05, 0.185)] {
            cube_on(s, WHITE, [u - out, ROW - out, u + out, ROW + out], [y, y + 0.05]);
        }
    }
    // The boards of the arches, each up to a blunt point, along the front and at the ends.
    let head = 57.72;
    let bay = |s: &mut Scene, f: Face, a: f32, b: f32| {
        let mid = (a + b) / 2.0;
        let rise = [
            [a, spring],
            [a + 0.22, spring + 0.09],
            [mid, spring + 0.26],
            [b - 0.22, spring + 0.09],
            [b, spring],
        ];
        for w in rise.windows(2) {
            prism(
                s,
                WHITE,
                f,
                &[w[0], w[1], [w[1][0], head], [w[0][0], head]],
                [-0.1, 0.0],
            );
            bar(s, WHITE, f, w[0], w[1], 0.05, [-0.12, 0.025]);
        }
    };
    let front = SITE.facing(ROW - 0.05);
    for w in COLUMNS.windows(2) {
        bay(s, front, w[0], w[1]);
    }
    bay(s, SITE.left(COLUMNS[0] - 0.05), -2.6, -ROW);
    bay(s, SITE.right(COLUMNS[5] + 0.05), ROW, 2.6);
    for (y, out) in [([head, 57.82], 0.06), ([57.82, 57.92], 0.16)] {
        slab(
            s,
            WHITE,
            front,
            [COLUMNS[0] - 0.05 - out, COLUMNS[5] + 0.05 + out],
            y,
            [-0.2, out],
        );
        slab(
            s,
            WHITE,
            SITE.left(COLUMNS[0] - 0.05),
            [-2.6, -ROW + 0.05],
            y,
            [-0.2, out],
        );
        slab(
            s,
            WHITE,
            SITE.right(COLUMNS[5] + 0.05),
            [ROW - 0.05, 2.6],
            y,
            [-0.2, out],
        );
    }
    SITE.level(
        s,
        C(0xc9d3d1),
        &[[0.7, ROW], [14.3, ROW], [14.3, 2.6], [0.7, 2.6]],
        57.75,
        false,
    );
    for [a, b] in rails() {
        iron(s, a, b);
    }
    // The rails turn in at the way from the walk.
    for u in [COLUMNS[2] - 0.1, COLUMNS[3] + 0.1] {
        beam(
            s,
            BLACK,
            SITE.p3(u, PORCH + 0.82, ROW - 0.1),
            SITE.p3(u, PORCH + 0.72, ROW - 0.2),
            [0.03, 0.03],
        );
        beam(
            s,
            BLACK,
            SITE.p3(u, PORCH + 0.72, ROW - 0.2),
            SITE.p3(u, PORCH, ROW - 0.21),
            [0.03, 0.03],
        );
    }
    for u in [6.55, 8.45] {
        cube_on(s, WHITE, [u - 0.18, -1.12, u + 0.18, -0.78], [PORCH, PORCH + 0.05]);
        cube_on(
            s,
            WHITE,
            [u - 0.15, -1.09, u + 0.15, -0.81],
            [PORCH + 0.05, PORCH + 0.24],
        );
        cube_on(
            s,
            WHITE,
            [u - 0.19, -1.13, u + 0.19, -0.77],
            [PORCH + 0.24, PORCH + 0.3],
        );
    }
}

/// Light iron work: loops of a lattice between two rails, over a row of drops.
fn iron(s: &mut Scene, a: [f32; 2], b: [f32; 2]) {
    let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
    let long = p.distance(q);
    let place = |t: f32, y: f32| {
        let c = p.lerp(q, t);
        Vec3::new(c.x, PORCH + y, c.y)
    };
    for y in [0.1, 0.34, 0.86] {
        beam(s, BLACK, place(0.0, y), place(1.0, y), [0.025, 0.02]);
    }
    let count = (long / 0.22).round() as usize;
    for i in 0..count {
        let (t, w) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
        beam(s, BLACK, place(t, 0.35), place(w, 0.85), [0.011, 0.011]);
        beam(s, BLACK, place(w, 0.35), place(t, 0.85), [0.011, 0.011]);
        let mid = (t + w) / 2.0;
        beam(s, BLACK, place(mid, 0.1), place(mid + 0.0001, 0.34), [0.013, 0.013]);
        let c = p.lerp(q, mid).to_array();
        lathe(
            s,
            BLACK,
            c,
            &[(PORCH + 0.17, 0.01), (PORCH + 0.23, 0.03), (PORCH + 0.29, 0.01)],
            6,
            0.0,
        );
    }
    for t in [0.0, 1.0] {
        beam(s, BLACK, place(t, 0.0), place(t + 0.0001, 0.92), [0.025, 0.025]);
    }
}

/// The round arch at the end of the hall.
fn arch(s: &mut Scene) {
    let (a, b) = (ARCH[1], ARCH[0]);
    let (mid, half) = ((a + b) / 2.0, (b - a) / 2.0);
    let (spring, crown) = (FLOOR + 1.82, FLOOR + 2.5);
    let count = 14;
    let point = |r: f32, i: usize| {
        let t = std::f32::consts::PI * i as f32 / count as f32;
        [mid - half * r * t.cos(), spring + (crown - spring) * r * t.sin()]
    };
    for i in 0..count {
        let (p, q) = (point(0.98, i), point(0.98, i + 1));
        for (f, turn) in [(SITE.facing(8.3 - THIN), 1.0f32), (SITE.behind(8.3), -1.0)] {
            poly(
                s,
                PAPER,
                f,
                &[p, q, [q[0], crown + 0.03], [p[0], crown + 0.03]].map(|[u, y]| [u * turn, y]),
                0.02,
            );
            let (c, d) = (point(1.12, i), point(1.12, i + 1));
            poly(s, WHITE, f, &[p, q, d, c].map(|[u, y]| [u * turn, y]), 0.036);
        }
        let c = [
            SITE.p3(p[0], p[1], 8.14),
            SITE.p3(q[0], q[1], 8.14),
            SITE.p3(q[0], q[1], 8.34),
            SITE.p3(p[0], p[1], 8.34),
        ];
        sheet3(s, WHITE, &c, SITE.p3(mid, spring - 1.0, 8.24));
    }
}

/// The carpet on the stair, the panel under it, its balusters, and the rail round its well above.
fn stair(s: &mut Scene) {
    let count = ((UPPER - FLOOR) / 0.16f32).round() as usize;
    let deep = (CLIMB[1] + 0.06 - CLIMB[0]) / count as f32;
    let rise = (UPPER - FLOOR) / count as f32;
    let mut dice = Dice(1823);
    for i in 0..count {
        let (v, y) = (CLIMB[0] + deep * i as f32, FLOOR + rise * (i + 1) as f32);
        cube_on(s, C(0x2c2427), [6.17, v - 0.012, 6.75, v + deep], [y - rise, y + 0.012]);
        for _ in 0..3 {
            let u = 6.24 + 0.42 * dice.roll();
            let ink = [C(0xb58f7a), C(0x7d8a63), C(0x9c4a4a)][(dice.roll() * 3.0) as usize % 3];
            SITE.level(
                s,
                ink,
                &[
                    [u, v + 0.04],
                    [u + 0.07, v + 0.03],
                    [u + 0.08, v + 0.12],
                    [u + 0.01, v + 0.13],
                ],
                y + 0.022,
                true,
            );
        }
        let (u, v) = (6.99, v + deep / 2.0);
        for dv in [-0.045, 0.05] {
            cube_on(
                s,
                WHITE,
                [u - 0.014, v + dv - 0.014, u + 0.014, v + dv + 0.014],
                [y, climb(v + dv) + 0.93],
            );
        }
    }
    // The panel under the stair.
    let f = SITE.right(7.03);
    prism(
        s,
        WHITE,
        f,
        &[
            [CLIMB[0] + 0.05, FLOOR],
            [8.18, FLOOR],
            [8.18, UPPER - 0.2],
            [CLIMB[0] + 0.05, FLOOR + 0.03],
        ],
        [-0.03, 0.0],
    );
    for i in 1..5 {
        let v = 4.6 + 0.72 * i as f32;
        slab(
            s,
            SHADE,
            f,
            [v - 0.006, v + 0.006],
            [FLOOR + 0.02, climb(v) - 0.15],
            [0.0, 0.016],
        );
    }
    let dark = C(0x2e1a12);
    beam(
        s,
        dark,
        SITE.p3(6.99, FLOOR + 0.95, CLIMB[0] - 0.05),
        SITE.p3(6.99, UPPER + 0.95, CLIMB[1]),
        [0.06, 0.06],
    );
    let q = at(6.99, CLIMB[0] - 0.12).to_array();
    for i in 0..8 {
        let p = at(6.99, CLIMB[0] - 0.12) + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 8.0) * 0.08;
        drum(s, WHITE, p.to_array(), (FLOOR, 0.013), (FLOOR + 0.93, 0.013), 6, 0.0);
    }
    drum(s, dark, q, (FLOOR + 0.93, 0.14), (FLOOR + 0.98, 0.14), 18, 0.0);
    for (a, b) in [([7.07, 4.1], [7.07, 8.2]), ([5.92, 4.07], [7.07, 4.07])] {
        let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
        let place = |t: f32, y: f32| {
            let c = p.lerp(q, t);
            Vec3::new(c.x, UPPER + y, c.y)
        };
        beam(s, dark, place(0.0, 0.93), place(1.0, 0.93), [0.06, 0.05]);
        let count = (p.distance(q) / 0.12).round() as usize;
        for i in 0..=count {
            let c = p.lerp(q, i as f32 / count as f32).to_array();
            drum(s, WHITE, c, (UPPER, 0.015), (UPPER + 0.91, 0.015), 4, 0.0);
        }
    }
}

/// The rail of the landing behind, and the roof over it on two posts.
fn back(s: &mut Scene) {
    let y = FLOOR - 0.12;
    for u in [8.05, 10.65] {
        cube_on(s, WHITE, [u - 0.06, 24.09, u + 0.06, 24.21], [y, 57.2]);
    }
    cube_on(s, WHITE, [7.9, 21.42, 10.8, 24.35], [57.2, 57.34]);
    cube_on(s, C(0x5f6d6c), [7.85, 21.42, 10.85, 24.4], [57.34, 57.38]);
    for (a, b) in [
        ([8.05, 21.5], [8.05, 24.15]),
        ([8.05, 24.15], [10.65, 24.15]),
        ([10.65, 21.5], [10.65, 22.7]),
    ] {
        let p = |c: [f32; 2], h: f32| SITE.p3(c[0], y + h, c[1]);
        for h in [0.12, 0.9] {
            beam(s, WHITE, p(a, h), p(b, h), [0.06, 0.05]);
        }
        let long = (a[0] - b[0]).hypot(a[1] - b[1]);
        let count = (long / 0.13).round() as usize;
        for i in 0..=count {
            let t = i as f32 / count as f32;
            let c = at(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t).to_array();
            let r = if i == 0 || i == count { 0.045 } else { 0.016 };
            drum(
                s,
                WHITE,
                c,
                (if r > 0.04 { y - 1.4 } else { y + 0.12 }, r),
                (y + 0.92, r),
                4,
                0.0,
            );
        }
    }
}
