//! The walls, floors, windows and the porch. Places are `[u, v]`, and heights over the floor.

use super::{
    runs::{
        Fill::{self, Glass, Open},
        Hole, Kind, Leaf, Run, Side, member,
    },
    *,
};

const OUT: Side = Side {
    wall: STUCCO,
    trim: TRIM,
    kind: Kind::Plain,
    floor: None,
};

const fn room(wall: Ink) -> Side {
    Side {
        wall,
        trim: TRIM,
        kind: Kind::Plain,
        floor: Some(FLOOR),
    }
}
const HALL: Side = room(C(0xd9cfae));
const SITTING: Side = room(C(0xb9c4b4));
const DINING: Side = room(C(0xb7543f));
const PARLOR: Side = room(C(0xc9b88a));
const STUDY: Side = room(C(0x5d7067));
const GARDEN: Side = room(C(0xdcd7c4));
const COOK: Side = room(C(0xd8d5c6));
const BOOKS: Side = room(C(0x9a8a63));
const MORNING: Side = room(C(0xd8c98f));
const BED: [Side; 4] = [
    room(C(0xb4c2cc)),
    room(C(0xc8cdb6)),
    room(C(0xd9c3b6)),
    room(C(0xc5c0d0)),
];
const WASH: Side = room(C(0xd6dcda));

/// How thick the brick walls of the old house are, the others outside, and those between rooms.
const THICK: f32 = 0.3;
const FRAME: f32 = 0.2;
const THIN: f32 = 0.18;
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
/// The windows of the old house, six feet eight high, and those of the wings.
const OLD: [f32; 2] = [0.71, 2.74];
const NEW: [f32; 2] = [0.76, 2.4];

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
/// line. Its openings are given by where they are along `u` or `v`.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    thick: f32,
    high: f32,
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
                y: y.map(|y| FLOOR + y),
                fill,
            }
        })
        .collect();
    let outer = sides[0].floor.is_none();
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides,
        thick: [thick / 2.0; 2],
        foot: if outer { FOOT } else { FLOOR - 0.1 },
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: outer.then_some((FLOOR - 0.12, STUCCO)),
        holes,
    }
}

/// The same under a gable, whose crown is given by places along the wall.
fn under(run: Run, crown: &[[f32; 2]]) -> Run {
    let low = [crown[0][1], crown[crown.len() - 1][1]];
    Run {
        high: run.high.min(low[0]).min(low[1]),
        crown: crown.to_vec(),
        ..run
    }
}

/// The gable walls of the old house: up to the chimneys, and level between them.
const PARAPET: [[f32; 2]; 8] = [
    [0.0, 46.95],
    [1.2, 46.95],
    [2.68, 47.75],
    [2.7, 49.32],
    [8.1, 49.32],
    [8.12, 47.75],
    [9.5, 46.95],
    [10.63, 46.95],
];

fn outer() -> Vec<Run> {
    let e = 45.86;
    vec![
        // The front, with the entrance in the middle: a door between side lights under a fan of glass.
        wall(
            [0.0, 0.0],
            [14.95, 0.0],
            [OUT, HALL],
            THICK,
            46.4,
            &[
                ([0.91, 1.98], OLD, Glass(1)),
                ([3.22, 4.29], OLD, Glass(1)),
                ([6.56, 6.92], [0.72, 2.05], Glass(1)),
                ([6.99, 7.96], [0.0, 2.07], other("cowles_front", "Front door", false)),
                ([8.03, 8.39], [0.72, 2.05], Glass(1)),
                ([6.56, 8.39], [2.2, 2.86], Glass(1)),
                ([10.66, 11.73], OLD, Glass(1)),
                ([12.97, 14.04], OLD, Glass(1)),
            ],
        ),
        under(
            wall(
                [0.0, 10.63],
                [0.0, 0.0],
                [OUT, SITTING],
                THICK,
                46.4,
                &[
                    ([9.95, 9.0], WAY, door("cowles_library", "Library", true)),
                    ([5.3, 4.33], OLD, Glass(1)),
                    ([1.85, 0.79], OLD, Glass(1)),
                ],
            ),
            &PARAPET,
        ),
        under(
            wall(
                [14.95, 0.0],
                [14.95, 10.63],
                [OUT, PARLOR],
                THICK,
                46.4,
                &[
                    ([0.79, 1.85], OLD, Glass(1)),
                    ([4.33, 5.3], OLD, Glass(1)),
                    ([9.0, 9.95], WAY, other("cowles_morning", "Morning room", true)),
                ],
            ),
            &PARAPET,
        ),
        // The large room and the kitchen behind.
        wall(
            [0.0, 20.4],
            [0.0, 10.63],
            [OUT, COOK],
            FRAME,
            46.4,
            &[
                ([17.9, 16.9], [1.05, 2.5], Glass(1)),
                ([15.0, 14.0], [1.05, 2.5], Glass(1)),
            ],
        ),
        wall(
            [14.95, 10.63],
            [14.95, 20.4],
            [OUT, GARDEN],
            FRAME,
            46.4,
            &[([13.6, 14.66], OLD, Glass(1)), ([16.8, 17.86], OLD, Glass(1))],
        ),
        under(
            wall(
                [14.95, 20.4],
                [0.0, 20.4],
                [OUT, GARDEN],
                THICK,
                46.4,
                &[
                    (
                        [13.7, 12.1],
                        [0.0, 2.3],
                        Fill::Pair(
                            Leaf {
                                id: "cowles_terrace",
                                label: "Terrace",
                                panes: 4,
                                left: true,
                                ..LEAF
                            },
                            "cowles_terrace_two",
                        ),
                    ),
                    ([7.9, 7.0], OLD, Glass(1)),
                    ([4.7, 3.7], [1.05, 2.5], Glass(1)),
                    (
                        [2.4, 1.45],
                        WAY,
                        Fill::Door(Leaf {
                            id: "cowles_kitchen",
                            label: "Kitchen door",
                            panes: 4,
                            ..LEAF
                        }),
                    ),
                ],
            ),
            &[
                [0.0, 46.7],
                [4.6, 48.4],
                [4.62, 49.7],
                [9.98, 49.7],
                [10.0, 48.4],
                [14.95, 46.7],
            ],
        ),
        // The link to the west wing, and that wing.
        wall(
            [-5.6, 5.5],
            [0.0, 5.5],
            [OUT, BOOKS],
            FRAME,
            e,
            &[([-4.4, -3.4], NEW, Glass(1)), ([-2.2, -1.2], NEW, Glass(1))],
        ),
        wall(
            [0.0, 12.3],
            [-5.6, 12.3],
            [OUT, BOOKS],
            FRAME,
            e,
            &[
                (
                    [-1.3, -2.25],
                    WAY,
                    Fill::Door(Leaf {
                        id: "cowles_court",
                        label: "Side garden",
                        panes: 4,
                        ..LEAF
                    }),
                ),
                ([-3.4, -4.4], NEW, Glass(1)),
            ],
        ),
        under(
            wall(
                [-12.0, 4.3],
                [-5.6, 4.3],
                [OUT, BED[0]],
                FRAME,
                e,
                &[([-10.9, -9.9], NEW, Glass(1)), ([-7.7, -6.7], NEW, Glass(1))],
            ),
            &[[0.0, 45.95], [3.2, 47.85], [6.4, 45.95]],
        ),
        wall([-5.6, 4.3], [-5.6, 5.6], [OUT, BED[0]], FRAME, e, &[]),
        wall(
            [-5.6, 12.2],
            [-5.6, 19.9],
            [OUT, BED[1]],
            FRAME,
            e,
            &[([14.6, 15.6], NEW, Glass(1)), ([17.4, 18.4], NEW, Glass(1))],
        ),
        under(
            wall(
                [-5.6, 19.9],
                [-12.0, 19.9],
                [OUT, BED[1]],
                FRAME,
                e,
                &[([-6.9, -7.9], NEW, Glass(1)), ([-9.7, -10.7], NEW, Glass(1))],
            ),
            &[[0.0, 45.95], [3.2, 47.85], [6.4, 45.95]],
        ),
        wall([-12.0, 19.9], [-12.0, 16.4], [OUT, BED[1]], FRAME, e, &[]),
        wall([-11.9, 16.5], [-14.8, 16.5], [OUT, BED[1]], FRAME, e, &[]),
        under(
            wall(
                [-14.8, 16.5],
                [-14.8, 8.0],
                [OUT, BED[1]],
                FRAME,
                e,
                &[([15.3, 14.3], NEW, Glass(1)), ([11.7, 11.1], [1.3, 2.3], Glass(1))],
            ),
            &[[0.0, 45.98], [4.4, 48.85], [8.5, 46.15]],
        ),
        wall([-14.8, 8.0], [-11.9, 8.0], [OUT, WASH], FRAME, e, &[]),
        wall(
            [-12.0, 8.1],
            [-12.0, 4.3],
            [OUT, BED[0]],
            FRAME,
            e,
            &[([6.6, 5.6], NEW, Glass(1))],
        ),
        // The link to the east wing, and that wing.
        wall(
            [14.95, 5.5],
            [20.7, 5.5],
            [OUT, MORNING],
            FRAME,
            e,
            &[([16.2, 17.2], NEW, Glass(1)), ([18.5, 19.5], NEW, Glass(1))],
        ),
        wall(
            [20.7, 12.3],
            [14.95, 12.3],
            [OUT, MORNING],
            FRAME,
            e,
            &[([19.4, 18.4], NEW, Glass(1)), ([17.2, 16.2], NEW, Glass(1))],
        ),
        wall([20.7, 5.6], [20.7, 4.3], [OUT, BED[2]], FRAME, e, &[]),
        under(
            wall(
                [20.7, 4.3],
                [27.1, 4.3],
                [OUT, BED[2]],
                FRAME,
                e,
                &[([21.8, 22.8], NEW, Glass(1)), ([25.0, 26.0], NEW, Glass(1))],
            ),
            &[[0.0, 45.98], [3.2, 47.95], [6.4, 45.98]],
        ),
        wall(
            [27.1, 4.3],
            [27.1, 7.9],
            [OUT, BED[2]],
            FRAME,
            e,
            &[([5.6, 6.6], NEW, Glass(1))],
        ),
        wall([27.0, 7.8], [27.9, 7.8], [OUT, WASH], FRAME, e, &[]),
        under(
            wall(
                [27.9, 7.8],
                [27.9, 12.4],
                [OUT, WASH],
                FRAME,
                e,
                &[([10.9, 11.5], [1.3, 2.3], Glass(1))],
            ),
            &[[0.0, 46.2], [2.35, 47.6], [4.6, 46.3]],
        ),
        wall([27.9, 12.4], [27.0, 12.4], [OUT, WASH], FRAME, e, &[]),
        wall([27.1, 12.3], [27.1, 13.1], [OUT, WASH], FRAME, e, &[]),
        wall(
            [27.1, 13.1],
            [27.1, 17.7],
            [OUT, BED[3]],
            FRAME,
            e,
            &[([14.2, 15.2], NEW, Glass(1))],
        ),
        under(
            wall(
                [27.1, 17.7],
                [20.7, 17.7],
                [OUT, BED[3]],
                FRAME,
                e,
                &[([26.0, 25.0], NEW, Glass(1)), ([22.8, 21.8], NEW, Glass(1))],
            ),
            &[[0.0, 45.98], [3.2, 47.95], [6.4, 45.98]],
        ),
        wall(
            [20.7, 17.7],
            [20.7, 12.2],
            [OUT, BED[3]],
            FRAME,
            e,
            &[([15.6, 14.6], NEW, Glass(1))],
        ),
    ]
}

/// The arch across the hall.
const ARCH: [f32; 2] = [6.42, 8.93];

fn inner() -> Vec<Run> {
    let thin = |a, b, sides, high, holes: &[([f32; 2], [f32; 2], Fill)]| wall(a, b, sides, THIN, high, holes);
    vec![
        // The hall, with two rooms on each side.
        thin(
            [6.05, 0.25],
            [6.05, 10.4],
            [HALL, SITTING],
            CEIL,
            &[
                ([9.95, 9.0], WAY, door("cowles_dining", "Dining room", true)),
                ([3.55, 2.58], WAY, door("cowles_sitting", "Sitting room", true)),
            ],
        ),
        thin(
            [9.33, 10.4],
            [9.33, 0.25],
            [HALL, PARLOR],
            CEIL,
            &[
                ([2.58, 3.55], WAY, other("cowles_parlor", "Parlor", true)),
                ([7.0, 7.78], WAY, door("cowles_closet", "Closet", false)),
                ([9.32, 10.28], [0.0, 2.3], Open),
            ],
        ),
        thin(
            [0.25, 5.84],
            [5.9, 5.84],
            [SITTING, DINING],
            CEIL,
            &[([1.86, 4.2], [0.0, 2.39], Open)],
        ),
        thin(
            [9.48, 5.84],
            [14.7, 5.84],
            [PARLOR, STUDY],
            CEIL,
            &[([11.7, 12.66], WAY, other("cowles_study", "Study", true))],
        ),
        thin(
            [10.36, 10.4],
            [10.36, 5.98],
            [HALL, STUDY],
            CEIL,
            &[([9.36, 10.26], WAY, other("cowles_study_two", "Study", false))],
        ),
        thin([9.48, 9.08], [10.4, 9.08], [STUDY, HALL], CEIL, &[]),
        thin(
            [6.02, 6.12],
            [9.36, 6.12],
            [HALL, HALL],
            CEIL,
            &[(ARCH, [0.0, 3.05], Open)],
        ),
        // The back wall of the old house, now between rooms.
        Run {
            foot: FLOOR - 0.1,
            ..wall(
                [14.75, 10.63],
                [0.15, 10.63],
                [GARDEN, HALL],
                THICK,
                CEIL,
                &[
                    ([8.17, 7.2], WAY, door("cowles_garden", "Garden room", true)),
                    ([3.6, 2.65], WAY, other("cowles_pantry", "Kitchen", true)),
                ],
            )
        },
        thin(
            [6.32, 20.25],
            [6.32, 10.6],
            [COOK, GARDEN],
            CEIL,
            &[([14.2, 13.0], [0.0, 2.3], Open)],
        ),
        // The west wing.
        thin(
            [-5.6, 5.62],
            [-5.6, 12.18],
            [BOOKS, BED[0]],
            LOW,
            &[([10.7, 11.65], WAY, door("cowles_west", "West wing", true))],
        ),
        thin(
            [-11.9, 9.4],
            [-5.7, 9.4],
            [BED[0], WASH],
            LOW,
            &[([-7.4, -6.45], WAY, other("cowles_bed_one", "Bedroom", true))],
        ),
        thin(
            [-5.7, 13.18],
            [-11.9, 13.18],
            [BED[1], WASH],
            LOW,
            &[([-6.45, -7.4], WAY, other("cowles_bed_two", "Bedroom", true))],
        ),
        thin(
            [-9.3, 9.5],
            [-9.3, 13.05],
            [WASH, WASH],
            LOW,
            &[([10.6, 11.5], WAY, door("cowles_bath_one", "Bath", true))],
        ),
        thin(
            [-12.0, 13.05],
            [-12.0, 8.05],
            [WASH, BED[0]],
            LOW,
            &[
                ([12.7, 9.7], [0.0, 2.4], Open),
                (
                    [9.2, 8.3],
                    WAY,
                    Fill::Door(Leaf {
                        id: "cowles_wardrobe",
                        label: "Wardrobe",
                        back: false,
                        ..LEAF
                    }),
                ),
            ],
        ),
        thin([-14.7, 9.4], [-11.95, 9.4], [BED[0], WASH], LOW, &[]),
        thin([-11.95, 13.18], [-14.7, 13.18], [BED[1], WASH], LOW, &[]),
        thin(
            [-12.0, 16.46],
            [-12.0, 13.1],
            [BED[1], BED[1]],
            LOW,
            &[([16.0, 13.6], [0.0, 2.4], Open)],
        ),
        // The east wing.
        thin(
            [20.7, 12.18],
            [20.7, 5.62],
            [MORNING, BED[2]],
            LOW,
            &[([11.65, 10.7], WAY, other("cowles_east", "East wing", true))],
        ),
        thin(
            [20.8, 9.4],
            [27.0, 9.4],
            [BED[2], WASH],
            LOW,
            &[([21.6, 22.55], WAY, door("cowles_bed_three", "Bedroom", true))],
        ),
        thin(
            [27.0, 13.18],
            [20.8, 13.18],
            [BED[3], WASH],
            LOW,
            &[([22.55, 21.6], WAY, door("cowles_bed_four", "Bedroom", true))],
        ),
        thin(
            [23.6, 13.05],
            [23.6, 9.5],
            [WASH, WASH],
            LOW,
            &[([11.5, 10.6], WAY, other("cowles_bath_two", "Bath", true))],
        ),
        thin([27.1, 7.85], [27.1, 9.49], [WASH, BED[2]], LOW, &[]),
        thin(
            [27.1, 9.49],
            [27.1, 12.35],
            [WASH, WASH],
            LOW,
            &[([9.65, 12.2], [0.0, 2.4], Open)],
        ),
    ]
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// The porch, and its columns along the front: fourteen and a half feet from the first to the last.
pub const STOOP: [f32; 4] = [4.95, -1.62, 10.0, 0.06];
const COLUMNS: [f32; 4] = [5.34, 6.7, 8.25, 9.61];
const ROW: f32 = -1.32;

/// The steps from the doors behind: middle, the wall they start from, how wide, and which way they go.
const DOWN: [([f32; 2], [f32; 2], f32); 3] = [
    ([12.9, 20.4], [12.9, 21.75], 2.6),
    ([1.92, 20.4], [1.92, 21.75], 1.4),
    ([-1.78, 12.3], [-1.78, 13.65], 1.4),
];

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], mat: Mat| m.floor(area(r), FLOOR, 0.3, mat, Mat::Bark);
    floor(m, [0.2, 0.04, 14.75, 10.5], Mat::OakFloor);
    floor(m, [0.1, 10.5, 6.45, 20.3], Mat::Terracotta);
    floor(m, [6.45, 10.5, 14.85, 20.3], Mat::OakFloor);
    floor(m, [-5.7, 5.6, 0.2, 12.2], Mat::OakFloor);
    floor(m, [-11.9, 4.4, -5.7, 9.42], Mat::OakFloor);
    floor(m, [-9.4, 9.42, -5.7, 13.16], Mat::OakFloor);
    floor(m, [-14.7, 9.42, -9.4, 13.16], Mat::Cream);
    floor(m, [-14.7, 8.1, -11.9, 9.42], Mat::OakFloor);
    floor(m, [-11.9, 13.16, -5.7, 19.8], Mat::OakFloor);
    floor(m, [-14.7, 13.16, -11.9, 16.4], Mat::OakFloor);
    floor(m, [14.75, 5.6, 20.8, 12.2], Mat::OakFloor);
    floor(m, [20.8, 4.4, 27.0, 9.42], Mat::OakFloor);
    floor(m, [20.8, 9.42, 23.7, 13.16], Mat::OakFloor);
    floor(m, [23.7, 9.42, 27.8, 12.3], Mat::Cream);
    floor(m, [23.7, 12.3, 27.0, 13.16], Mat::Cream);
    floor(m, [20.8, 13.16, 27.0, 17.6], Mat::OakFloor);
    m.floor(area(STOOP), PORCH, 0.12, Mat::RedPaver, Mat::Trim);
    let middle = (STOOP[0] + STOOP[2]) / 2.0;
    outdoors::steps(
        m,
        at(middle, STOOP[1] - 0.95),
        at(middle, STOOP[1]),
        STOOP[2] - STOOP[0] - 0.3,
        [41.93, PORCH],
        Mat::Concrete,
    );
    for ([u, v], [a, b], wide) in DOWN {
        // A landing before the door, and the steps from it.
        m.floor(
            area([u - wide / 2.0, v - 0.16, u + wide / 2.0, v + 0.62]),
            FLOOR - 0.17,
            0.9,
            Mat::RedBrick,
            Mat::RedBrick,
        );
        outdoors::steps(
            m,
            at(a, b + 0.1),
            at(u, v + 0.62),
            wide,
            [map::ground(at(a, b + 0.1)) + 0.03, FLOOR - 0.17],
            Mat::RedBrick,
        );
    }
    for run in runs() {
        run.build(m);
    }
}

pub fn draw(s: &mut Scene) {
    for run in outer() {
        run.draw(s);
        bars(s, &run);
    }
    for run in inner() {
        run.draw(s);
    }
    front(s);
    entrance(s);
    porch(s);
    arch(s);
}

/// The bars of the sashes: six panes over nine in the old house, and six over six elsewhere. The windows of the old house
/// have a lintel with a keystone, a sill and shutters.
fn bars(s: &mut Scene, run: &Run) {
    let f = run.front();
    let old = run.thick[0] > 0.14;
    let d = -(run.thick[0] + run.thick[1]) / 2.0;
    let inks = [TRIM, TRIM];
    for h in run
        .holes
        .iter()
        .filter(|h| matches!(h.fill, Glass(_)) && h.y[1] - h.y[0] > 1.1 && h.at[1] - h.at[0] > 0.5)
    {
        let ([a, b], [low, high]) = (h.at, h.y);
        let tall = high - low;
        let below = if tall > 1.9 { 3 } else { 2 };
        let meet = low + tall * below as f32 / (below + 2) as f32;
        member(s, f, [a + 0.05, b - 0.05], [meet - 0.025, meet + 0.025], d, 0.05, inks);
        let p = |k: usize| a + 0.055 + (b - a - 0.11) * k as f32 / 3.0;
        for ([from, to], rows) in [([low + 0.055, meet - 0.025], below), ([meet + 0.025, high - 0.055], 2)] {
            for i in 1..3 {
                member(s, f, [p(i) - 0.011, p(i) + 0.011], [from, to], d, 0.03, inks);
            }
            for i in 1..rows {
                let y = from + (to - from) * i as f32 / rows as f32;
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
        }
        if old {
            let mid = (a + b) / 2.0;
            slab(
                s,
                TRIM,
                f,
                [a - 0.2, mid - 0.13],
                [high + 0.075, high + 0.33],
                [-0.01, 0.03],
            );
            slab(
                s,
                TRIM,
                f,
                [mid + 0.13, b + 0.2],
                [high + 0.075, high + 0.33],
                [-0.01, 0.03],
            );
            prism(
                s,
                TRIM,
                f,
                &[
                    [mid - 0.08, high + 0.07],
                    [mid + 0.08, high + 0.07],
                    [mid + 0.14, high + 0.4],
                    [mid - 0.14, high + 0.4],
                ],
                [-0.01, 0.055],
            );
            slab(
                s,
                TRIM,
                f,
                [a - 0.12, b + 0.12],
                [low - 0.17, low - 0.08],
                [-0.01, 0.055],
            );
        }
        if old || tall < 1.7 {
            let wide = (b - a) / 2.0 - if old { 0.1 } else { 0.06 };
            for from in [a - 0.09 - wide, b + 0.09] {
                blind(s, f, [from, from + wide], [low - 0.04, high + 0.03]);
            }
        }
    }
}

/// A louvred shutter, open against the wall.
fn blind(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    slab(
        s,
        C(0x14211c),
        f,
        [a + 0.03, b - 0.03],
        [low + 0.03, high - 0.03],
        [0.0, 0.053],
    );
    for u in [[a, a + 0.055], [b - 0.055, b]] {
        slab(s, SHUTTER, f, u, [low, high], [0.0, 0.068]);
    }
    let mid = (low + high) / 2.0;
    for y in [[low, low + 0.09], [mid - 0.04, mid + 0.04], [high - 0.07, high]] {
        slab(s, SHUTTER, f, [a + 0.055, b - 0.055], y, [0.0, 0.066]);
    }
    let mut y = low + 0.12;
    while y < high - 0.1 {
        if (y - mid).abs() > 0.07 {
            slab(s, SHUTTER, f, [a + 0.055, b - 0.055], [y, y + 0.022], [0.0, 0.061]);
        }
        y += 0.055;
    }
}

/// The pilasters between the windows, the plinth, and the cornice with its balustrade.
fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for u in [0.13, 2.44, 5.21, 9.41, 12.18, 14.49] {
        slab(s, STUCCO, f, [u, u + 0.33], [FLOOR - 0.12, 45.72], [0.0, 0.05]);
        slab(
            s,
            STUCCO,
            f,
            [u - 0.03, u + 0.36],
            [FLOOR - 0.12, FLOOR + 0.1],
            [0.0, 0.075],
        );
        slab(s, STUCCO, f, [u - 0.02, u + 0.35], [45.62, 45.72], [0.0, 0.07]);
    }
    slab(s, STUCCO, f, [0.0, STOOP[0]], [FOOT, FLOOR - 0.12], [0.0, 0.06]);
    slab(s, STUCCO, f, [STOOP[2], 14.95], [FOOT, FLOOR - 0.12], [0.0, 0.06]);
    cornice(s, f, [0.0, 4.72]);
    cornice(s, f, [10.23, 14.95]);
    for [a, b] in [[0.12, 4.6], [10.35, 14.83]] {
        rail(s, [[a, 0.05], [b, 0.05]], 46.62, 2);
    }
}

/// The steps of the cornice, out to the gutter, and the plain band under them.
fn cornice(s: &mut Scene, f: Face, u: [f32; 2]) {
    slab(s, TRIM, f, u, [45.72, 46.06], [0.0, 0.055]);
    for (y, out) in [
        ([46.06, 46.13], 0.1),
        ([46.13, 46.2], 0.17),
        ([46.2, 46.31], 0.34),
        ([46.31, 46.39], 0.4),
        ([46.39, 46.45], 0.47),
    ] {
        slab(s, TRIM, f, u, y, [0.0, out]);
    }
}

/// A balustrade of turned wood between square posts, with `bays` between them.
fn rail(s: &mut Scene, [a, b]: [[f32; 2]; 2], foot: f32, bays: usize) {
    let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
    let long = p.distance(q);
    let place = |t: f32, y: f32| {
        let c = p.lerp(q, t);
        Vec3::new(c.x, foot + y, c.y)
    };
    beam(s, TRIM, place(0.0, 0.13), place(1.0, 0.13), [0.13, 0.11]);
    beam(s, TRIM, place(0.0, 0.63), place(1.0, 0.63), [0.17, 0.1]);
    beam(s, TRIM, place(0.0, 0.7), place(1.0, 0.7), [0.22, 0.05]);
    let along = (place(1.0, 0.0) - place(0.0, 0.0)).normalize();
    for i in 0..=bays {
        let c = place(i as f32 / bays as f32, 0.3);
        block(s, TRIM, c, along, Vec3::new(0.25, 1.0, 0.25));
        block(s, TRIM, c + Vec3::Y * 0.53, along, Vec3::new(0.34, 0.07, 0.34));
    }
    let count = (long / 0.15).round() as usize;
    for i in 0..count {
        let t = (i as f32 + 0.5) / count as f32;
        if (0..=bays).any(|k| (t - k as f32 / bays as f32).abs() * long < 0.18) {
            continue;
        }
        let c = p.lerp(q, t).to_array();
        lathe(
            s,
            TRIM,
            c,
            &[
                (foot + 0.18, 0.035),
                (foot + 0.24, 0.035),
                (foot + 0.27, 0.02),
                (foot + 0.34, 0.042),
                (foot + 0.42, 0.02),
                (foot + 0.5, 0.036),
                (foot + 0.58, 0.028),
            ],
            6,
            0.0,
        );
    }
}

/// The entrance: fluted pilasters beside the door, panels under the side lights, and a fan of glass above, with its corners closed.
fn entrance(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let y = |h: f32| FLOOR + h;
    for u in [6.955, 7.995] {
        slab(s, TRIM, f, [u - 0.07, u + 0.07], [y(0.0), y(2.06)], [-0.02, 0.045]);
        for i in 0..4 {
            slab(
                s,
                SHADE,
                f,
                [u - 0.052 + 0.03 * i as f32, u - 0.038 + 0.03 * i as f32],
                [y(0.14), y(1.94)],
                [0.04, 0.051],
            );
        }
        slab(s, TRIM, f, [u - 0.09, u + 0.09], [y(0.0), y(0.12)], [0.0, 0.07]);
        slab(s, TRIM, f, [u - 0.1, u + 0.1], [y(1.97), y(2.06)], [0.0, 0.085]);
    }
    for u in [6.74, 8.21] {
        slab(s, TRIM, f, [u - 0.18, u + 0.17], [y(0.0), y(0.64)], [-0.02, 0.02]);
        slab(s, SHADE, f, [u - 0.1, u + 0.1], [y(0.14), y(0.52)], [0.0, 0.03]);
        slab(s, TRIM, f, [u - 0.08, u + 0.08], [y(0.17), y(0.49)], [0.0, 0.042]);
        for h in [1.05, 1.38, 1.71] {
            slab(s, TRIM, f, [u - 0.15, u + 0.15], [y(h), y(h + 0.02)], [-0.17, -0.13]);
        }
    }
    slab(s, TRIM, f, [6.5, 8.45], [y(2.045), y(2.19)], [-0.02, 0.1]);
    // The fan, an ellipse.
    let (mid, half, low, high) = (7.475f32, 0.94f32, y(2.2), y(2.88));
    let point = |r: f32, t: f32| [mid + half * r * t.cos(), low + (high - low) * r * t.sin()];
    let count = 16;
    let angle = |i: usize| std::f32::consts::PI * i as f32 / count as f32;
    for i in 0..count {
        let (p, q) = (point(0.96, angle(i)), point(0.96, angle(i + 1)));
        for (face, d, turn, ink) in [(f, 0.012, 1.0, STUCCO), (SITE.behind(THICK), 0.012, -1.0, HALL.wall)] {
            poly(
                s,
                ink,
                face,
                &[p, q, [q[0], high + 0.1], [p[0], high + 0.1]].map(|[u, y]| [u * turn, y]),
                d,
            );
            let (a, b) = (point(1.08, angle(i)), point(1.08, angle(i + 1)));
            poly(s, TRIM, face, &[p, q, b, a].map(|[u, y]| [u * turn, y]), d + 0.02);
        }
        if i % 2 == 0 && i > 0 {
            bar(
                s,
                TRIM,
                f,
                point(0.3, angle(i)),
                point(0.97, angle(i)),
                0.022,
                [-0.17, -0.12],
            );
        }
        bar(
            s,
            TRIM,
            f,
            point(0.3, angle(i)),
            point(0.3, angle(i + 1)),
            0.022,
            [-0.17, -0.12],
        );
    }
    // Six panels in the door are the leaf's own. The plate with the bell.
    slab(s, GILT, f, [8.52, 8.58], [y(1.2), y(1.32)], [0.0, 0.02]);
}

fn porch(s: &mut Scene) {
    let [u0, v0, u1, _] = STOOP;
    slab(s, STUCCO, SITE.facing(v0), [u0, u1], [FOOT, PORCH - 0.12], [-0.2, 0.0]);
    slab(s, STUCCO, SITE.left(u0), [0.0, -v0], [FOOT, PORCH - 0.12], [-0.2, 0.0]);
    slab(s, STUCCO, SITE.right(u1), [v0, 0.0], [FOOT, PORCH - 0.12], [-0.2, 0.0]);
    let top = 45.68;
    for u in COLUMNS {
        ionic(s, [u, ROW], [PORCH, top]);
    }
    // The entablature on three sides, with teeth under its cornice, and the ceiling.
    let (a, b) = (COLUMNS[0] - 0.2, COLUMNS[3] + 0.2);
    let faces = [
        (SITE.facing(ROW - 0.2), [a, b]),
        (SITE.left(a), [0.0, -(ROW - 0.2)]),
        (SITE.right(b), [ROW - 0.2, 0.0]),
    ];
    for (f, [p, q]) in faces {
        slab(s, TRIM, f, [p, q], [top, top + 0.14], [-0.4, 0.0]);
        slab(
            s,
            TRIM,
            f,
            [p - 0.02, q + 0.02],
            [top + 0.14, top + 0.34],
            [-0.38, 0.02],
        );
        for (y, out) in [
            ([0.34, 0.42], 0.08),
            ([0.5, 0.58], 0.24),
            ([0.58, 0.68], 0.34),
            ([0.68, 0.76], 0.42),
        ] {
            slab(s, TRIM, f, [p - out, q + out], y.map(|y| top + y), [-0.3, out]);
        }
        slab(s, TRIM, f, [p - 0.1, q + 0.1], [top + 0.42, top + 0.5], [-0.3, 0.1]);
        let count = ((q - p + 0.2) / 0.1) as usize;
        for i in 0..count {
            let u = p - 0.1 + (q - p + 0.2) * (i as f32 + 0.5) / count as f32;
            slab(s, TRIM, f, [u - 0.028, u + 0.028], [top + 0.42, top + 0.5], [0.1, 0.17]);
        }
    }
    SITE.level(
        s,
        C(0xcfd8d6),
        &[[a, ROW], [b, ROW], [b, 0.0], [a, 0.0]],
        top + 0.06,
        false,
    );
    // A lantern under the ceiling.
    let q = at(7.475, -0.72);
    drum(s, BLACK, q.to_array(), (top - 0.35, 0.012), (top + 0.06, 0.012), 6, 0.0);
    lathe(
        s,
        BLACK,
        q.to_array(),
        &[(top - 0.35, 0.02), (top - 0.42, 0.14)],
        6,
        0.0,
    );
    drum(
        s,
        M(Mat::LitGlass),
        q.to_array(),
        (top - 0.72, 0.08),
        (top - 0.42, 0.12),
        6,
        0.0,
    );
    drum(s, BLACK, q.to_array(), (top - 0.75, 0.05), (top - 0.72, 0.1), 6, 0.0);
}

/// An Ionic column: a square base, a shaft that tapers from fifteen to thirteen inches, and a scroll at each side of its head.
fn ionic(s: &mut Scene, [u, v]: [f32; 2], [low, top]: [f32; 2]) {
    let q = at(u, v).to_array();
    cube_on(s, TRIM, [u - 0.23, v - 0.23, u + 0.23, v + 0.23], [low, low + 0.06]);
    lathe(
        s,
        TRIM,
        q,
        &[
            (low + 0.06, 0.215),
            (low + 0.11, 0.22),
            (low + 0.14, 0.195),
            (low + 0.18, 0.19),
            (low + 1.1, 0.186),
            (top - 0.3, 0.163),
            (top - 0.27, 0.18),
            (top - 0.2, 0.19),
        ],
        24,
        0.0,
    );
    cube_on(
        s,
        TRIM,
        [u - 0.21, v - 0.19, u + 0.21, v + 0.19],
        [top - 0.2, top - 0.07],
    );
    cube_on(s, TRIM, [u - 0.22, v - 0.21, u + 0.22, v + 0.21], [top - 0.05, top]);
    cube_on(
        s,
        SHADE,
        [u - 0.2, v - 0.19, u + 0.2, v + 0.19],
        [top - 0.07, top - 0.05],
    );
    for side in [-1.0f32, 1.0] {
        for (f, turn) in [(SITE.facing(v - 0.19), 1.0f32), (SITE.behind(v + 0.19), -1.0)] {
            let c = [(u + side * 0.2) * turn, top - 0.18];
            disc(s, TRIM, f, c, 0.11, 0.03);
            disc(s, SHADE, f, c, 0.075, 0.036);
            disc(s, TRIM, f, c, 0.055, 0.044);
            disc(s, SHADE, f, c, 0.03, 0.05);
            disc(s, TRIM, f, c, 0.018, 0.058);
        }
        // The roll between the two scrolls.
        let f = SITE.facing(v - 0.19);
        for i in 0..10 {
            let (t, w) = (
                i as f32 * std::f32::consts::TAU / 10.0,
                (i + 1) as f32 * std::f32::consts::TAU / 10.0,
            );
            let p = |t: f32, d: f32| f.p(u + side * 0.2 + 0.1 * t.cos(), top - 0.18 + 0.1 * t.sin(), d);
            sheet3(
                s,
                TRIM,
                &[p(t, 0.0), p(w, 0.0), p(w, -0.38), p(t, -0.38)],
                f.p(u + side * 0.2, top - 0.18, -0.19)
                    + (p((t + w) / 2.0, -0.19) - f.p(u + side * 0.2, top - 0.18, -0.19)) * 50.0,
            );
        }
    }
}

/// The arch across the hall, on its two pilasters.
fn arch(s: &mut Scene) {
    let (a, b) = (ARCH[0], ARCH[1]);
    let (mid, half, spring, crown) = ((a + b) / 2.0, (b - a) / 2.0, FLOOR + 2.2, FLOOR + 3.05);
    let count = 14;
    let point = |r: f32, i: usize| {
        let t = std::f32::consts::PI * i as f32 / count as f32;
        [mid - half * r * t.cos(), spring + (crown - spring) * r * t.sin()]
    };
    let (front, back) = (6.12, 6.12 + THIN);
    for i in 0..count {
        let (p, q) = (point(0.985, i), point(0.985, i + 1));
        for (f, turn) in [(SITE.facing(front), 1.0f32), (SITE.behind(back), -1.0)] {
            poly(
                s,
                HALL.wall,
                f,
                &[p, q, [q[0], crown + 0.02], [p[0], crown + 0.02]].map(|[u, y]| [u * turn, y]),
                0.012,
            );
            let (c, d) = (point(1.09, i), point(1.09, i + 1));
            poly(s, TRIM, f, &[p, q, d, c].map(|[u, y]| [u * turn, y]), 0.03);
        }
        let c = [
            SITE.p3(p[0], p[1], front - 0.03),
            SITE.p3(q[0], q[1], front - 0.03),
            SITE.p3(q[0], q[1], back + 0.03),
            SITE.p3(p[0], p[1], back + 0.03),
        ];
        sheet3(s, TRIM, &c, SITE.p3(mid, spring - 1.0, front + 0.1));
    }
    let f = SITE.facing(front);
    prism(
        s,
        TRIM,
        f,
        &[
            [mid - 0.07, crown - 0.04],
            [mid + 0.07, crown - 0.04],
            [mid + 0.11, crown + 0.22],
            [mid - 0.11, crown + 0.22],
        ],
        [0.0, 0.05],
    );
    for (f, turn) in [(f, 1.0f32), (SITE.behind(back), -1.0)] {
        for u in [a - 0.12, b + 0.12] {
            let u = u * turn;
            slab(s, TRIM, f, [u - 0.11, u + 0.11], [FLOOR, spring], [0.0, 0.035]);
            slab(s, TRIM, f, [u - 0.13, u + 0.13], [FLOOR, FLOOR + 0.2], [0.0, 0.05]);
            slab(s, TRIM, f, [u - 0.14, u + 0.14], [spring - 0.1, spring], [0.0, 0.06]);
        }
    }
}
