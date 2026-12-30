//! The walls, floors, windows and the veranda. Places are `[u, v]`, and heights over the floor.

use super::{
    runs::{
        Fill::{self, Glass, Open},
        Hole, Kind, Leaf, Run, Side, member, spans,
    },
    *,
};

const OUT: Side = Side {
    wall: SIDING,
    trim: CREAM,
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
const HALL: Side = room(C(0xd6cdb4));
const NORTH: Side = room(C(0xd8d3bf));
const BAY: Side = room(C(0xb9b48e));
const SOUTH: Side = room(C(0xc9cfc6));
const WEST: Side = room(C(0xd2c3a4));
const PLAIN: Side = room(C(0xcfd2c8));
const COOK: Side = room(C(0xd9cf9f));

const T: f32 = 0.15;
const HIGH: f32 = 39.55;
const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: false,
    open: false,
};
const WAY: [f32; 2] = [0.0, 2.2];
/// The tall windows of the rooms, those that go down to the veranda's floor, and those of the bay and the low rooms.
const TALL: [f32; 2] = [0.62, 2.95];
const LONG: [f32; 2] = [0.08, 2.86];
const LARGE: [f32; 2] = [0.72, 2.86];
const SMALL: [f32; 2] = [0.85, 2.2];

fn door(id: &'static str, label: &'static str, leaf: Leaf) -> Fill {
    Fill::Door(Leaf { id, label, ..leaf })
}

/// A wall whose front goes from `a` to `b`, from left to right as seen from in front of it, with its thickness behind that
/// line. Its openings are given by where they are along `u` or `v`.
fn wall(a: [f32; 2], b: [f32; 2], sides: [Side; 2], high: f32, holes: &[([f32; 2], [f32; 2], Fill)]) -> Run {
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
        thick: [T / 2.0; 2],
        foot: if outer { FOOT } else { FLOOR - 0.1 },
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: outer.then_some((FLOOR - 0.22, GREEN)),
        holes,
    }
}

/// The same under a gable: how high its ridge is, where that is along the wall, and how steep.
fn gabled(run: Run, [peak, steep]: [f32; 2], ridge: f32) -> Run {
    let long = run.length();
    let ends = [ridge, long - ridge].map(|far| peak - steep * far);
    Run {
        high: run.high.min(ends[0]).min(ends[1]),
        crown: vec![[0.0, ends[0]], [ridge, peak], [long, ends[1]]],
        ..run
    }
}

/// The bay: its corners, from the porch to the north.
const NOOK: [[f32; 2]; 4] = [[6.3, 10.55], [7.4, 11.15], [7.4, 12.95], [6.3, 13.55]];

fn outer() -> Vec<Run> {
    let mut all = vec![
        // The gable to the side street, and the wall under the veranda's southern part.
        gabled(
            wall(
                [-5.7, 0.35],
                [-0.35, 0.35],
                [OUT, WEST],
                HIGH,
                &[([-4.75, -3.7], TALL, Glass(1)), ([-2.4, -1.35], TALL, Glass(1))],
            ),
            [41.95, 0.87],
            2.7,
        ),
        wall([-0.35, 0.35], [-0.35, 2.1], [OUT, WEST], HIGH, &[]),
        gabled(
            wall(
                [-0.35, 2.1],
                [4.7, 2.1],
                [OUT, SOUTH],
                HIGH,
                &[([0.35, 1.45], LONG, Glass(1)), ([2.7, 3.8], LONG, Glass(1))],
            ),
            [41.95, 0.875],
            2.35,
        ),
        // To Second Street: a tall window, the jog, and the front door under its gable.
        wall(
            [4.7, 2.1],
            [4.7, 6.7],
            [OUT, SOUTH],
            HIGH,
            &[([3.6, 4.7], LONG, Glass(1))],
        ),
        wall([4.7, 6.55], [6.3, 6.55], [OUT, HALL], HIGH, &[]),
        gabled(
            wall(
                [6.3, 6.55],
                [6.3, 9.6],
                [OUT, HALL],
                HIGH,
                &[
                    (
                        [7.25, 8.75],
                        [0.0, 2.35],
                        Fill::Pair(
                            Leaf {
                                id: "collins_front",
                                label: "Front door",
                                panes: 2,
                                left: true,
                                ..LEAF
                            },
                            "collins_front_two",
                        ),
                    ),
                    ([7.25, 8.75], [2.45, 2.82], Glass(1)),
                ],
            ),
            [41.9, 1.7],
            1.45,
        ),
        gabled(
            wall(
                [6.3, 9.6],
                [6.3, 15.1],
                [OUT, BAY],
                HIGH,
                &[([10.75, 13.35], [0.0, 3.2], Open)],
            ),
            [41.95, 0.8],
            2.4,
        ),
        // The north side.
        wall(
            [6.3, 15.1],
            [-4.1, 15.1],
            [OUT, NORTH],
            HIGH,
            &[
                ([4.6, 3.55], TALL, Glass(1)),
                ([2.2, 1.15], TALL, Glass(1)),
                ([-1.2, -2.25], TALL, Glass(1)),
            ],
        ),
        wall(
            [-4.1, 15.1],
            [-5.7, 15.1],
            [OUT, PLAIN],
            37.75,
            &[([-4.6, -5.2], [1.5, 2.1], Glass(1))],
        ),
        // The west side, behind the porch, and the small rooms at both ends of that.
        // It has a large gable and a small one.
        Run {
            high: 39.4,
            crown: vec![[0.0, 39.47], [3.1, 41.95], [5.87, 39.73], [7.6, 41.05], [8.4, 40.2]],
            ..wall(
                [-4.1, 15.1],
                [-4.1, 6.7],
                [OUT, NORTH],
                HIGH,
                &[
                    (
                        [13.5, 12.65],
                        [0.0, 2.1],
                        door(
                            "collins_closet",
                            "Washroom",
                            Leaf {
                                mat: Mat::Maroon,
                                ..LEAF
                            },
                        ),
                    ),
                    ([11.1, 10.15], TALL, Glass(1)),
                    (
                        [9.3, 8.35],
                        WAY,
                        door(
                            "collins_back",
                            "Back door",
                            Leaf {
                                panes: 4,
                                mat: Mat::Maroon,
                                ..LEAF
                            },
                        ),
                    ),
                    (
                        [7.8, 6.98],
                        [0.0, 2.1],
                        door(
                            "collins_bath",
                            "Bath",
                            Leaf {
                                mat: Mat::Maroon,
                                back: false,
                                left: true,
                                ..LEAF
                            },
                        ),
                    ),
                ],
            )
        },
        wall([-5.7, 15.1], [-5.7, 11.6], [OUT, PLAIN], 37.75, &[]),
        wall([-5.7, 11.6], [-4.1, 11.6], [OUT, PLAIN], 37.75, &[]),
        wall([-4.1, 8.0], [-5.7, 8.0], [OUT, PLAIN], 37.75, &[]),
        wall(
            [-5.7, 8.0],
            [-5.7, 6.7],
            [OUT, PLAIN],
            37.75,
            &[([7.65, 7.05], [1.5, 2.1], Glass(1))],
        ),
        wall(
            [-5.7, 6.7],
            [-5.7, 0.35],
            [OUT, WEST],
            HIGH,
            &[
                ([5.3, 4.3], TALL, Glass(1)),
                ([2.35, 1.45], [0.0, 2.1], door("collins_kitchen", "Kitchen", LEAF)),
            ],
        ),
        // The kitchen.
        wall(
            [-9.75, 0.65],
            [-5.7, 0.65],
            [OUT, COOK],
            37.55,
            &[([-8.2, -7.3], SMALL, Glass(1))],
        ),
        gabled(
            wall(
                [-9.75, 3.5],
                [-9.75, 0.65],
                [OUT, COOK],
                37.5,
                &[([2.5, 1.6], SMALL, Glass(1))],
            ),
            [38.38, 0.61],
            1.43,
        ),
        wall(
            [-5.7, 3.5],
            [-9.75, 3.5],
            [OUT, COOK],
            37.55,
            &[([-6.7, -7.45], SMALL, Glass(1))],
        ),
    ];
    // The bay.
    for w in NOOK.windows(2) {
        let (a, b) = (at(w[0][0], w[0][1]), at(w[1][0], w[1][1]));
        let long = a.distance(b);
        let panes: &[[f32; 2]] = if long > 1.5 {
            &[[0.12, 0.86], [0.94, 1.68]]
        } else {
            &[[0.2, 1.05]]
        };
        let holes = panes
            .iter()
            .map(|&at| Hole {
                at,
                y: LARGE.map(|y| FLOOR + y),
                fill: Glass(1),
            })
            .collect();
        all.push(Run {
            a,
            b,
            sides: [Side { wall: CREAM, ..OUT }, BAY],
            thick: [0.06; 2],
            foot: FOOT,
            high: 37.95,
            crown: Vec::new(),
            lights: Vec::new(),
            base: Some((FLOOR - 0.22, GREEN)),
            holes,
        });
    }
    all
}

fn inner() -> Vec<Run> {
    let thin = |r: Run| Run { thick: [0.06; 2], ..r };
    vec![
        // The hall, and the walls with the fireplaces between the rooms on either side of it.
        thin(wall(
            [-3.95, 9.5],
            [6.15, 9.5],
            [HALL, NORTH],
            CEIL,
            &[
                (
                    [-2.7, -1.75],
                    WAY,
                    door(
                        "collins_north_two",
                        "North room",
                        Leaf {
                            open: true,
                            left: true,
                            ..LEAF
                        },
                    ),
                ),
                (
                    [3.0, 3.95],
                    WAY,
                    door("collins_north", "Front room", Leaf { open: true, ..LEAF }),
                ),
            ],
        )),
        thin(wall(
            [4.7, 6.7],
            [-5.55, 6.7],
            [HALL, SOUTH],
            CEIL,
            &[
                (
                    [2.4, 1.45],
                    WAY,
                    door("collins_south", "South room", Leaf { open: true, ..LEAF }),
                ),
                (
                    [-2.0, -2.95],
                    WAY,
                    door("collins_south_two", "Back room", Leaf { open: true, ..LEAF }),
                ),
            ],
        )),
        thin(wall(
            [0.54, 14.95],
            [0.54, 9.62],
            [NORTH, BAY],
            CEIL,
            &[
                ([14.6, 13.68], WAY, door("collins_between", "Between the rooms", LEAF)),
                (
                    [11.2, 10.28],
                    WAY,
                    door("collins_between_two", "Between the rooms", Leaf { left: true, ..LEAF }),
                ),
            ],
        )),
        thin(wall(
            [-0.35, 2.25],
            [-0.35, 6.58],
            [SOUTH, WEST],
            CEIL,
            &[([2.75, 3.7], WAY, Open)],
        )),
    ]
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// The veranda's edge, from the wing at the side street round to the bay, and the way between its steps.
const EDGE: [[f32; 2]; 8] = [
    [-0.35, -0.1],
    [1.75, -0.1],
    [5.55, -0.1],
    [7.0, 1.4],
    [7.0, 5.8],
    [8.65, 5.8],
    [8.65, 10.1],
    [6.35, 10.1],
];
const STEPS: [f32; 2] = [-0.2, 1.65];
/// The porch behind, and its steps.
const BACK: [f32; 4] = [-5.7, 7.95, -4.05, 11.62];
const DOWN: [f32; 2] = [8.2, 9.4];

/// The posts of the veranda, in pairs, and those behind.
fn posts() -> Vec<[f32; 2]> {
    let mut all = vec![
        [-0.22, 0.02],
        [1.78, 0.02],
        [1.98, 0.02],
        [5.4, 0.02],
        [5.62, 0.14],
        [6.76, 1.32],
        [6.88, 1.56],
        [6.88, 3.6],
        [6.88, 5.66],
        [6.88, 5.92],
        [8.3, 5.92],
        [8.52, 5.92],
        [8.52, 7.0],
        [8.52, 9.0],
        [8.52, 9.98],
        [8.3, 9.98],
    ];
    all.extend([[-5.58, 11.5], [-5.58, 9.52], [-5.58, 8.1]]);
    all
}

/// The railings: from and to.
fn rails() -> Vec<[[f32; 2]; 2]> {
    let mut all: Vec<_> = EDGE[1..].windows(2).map(|w| [w[0], w[1]]).collect();
    all.push([[-5.64, 9.5], [-5.64, 11.58]]);
    all
}

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(r), y, 0.3, mat, Mat::Bark);
    // Dark boards in the rooms, and carpet in the hall.
    floor(m, [-4.12, 6.62, 6.32, 9.56], FLOOR, Mat::Olive);
    floor(m, [-4.12, 9.56, 6.32, 15.08], FLOOR, Mat::Bark);
    floor(m, [-0.42, 2.08, 4.68, 6.62], FLOOR, Mat::Bark);
    floor(m, [-5.72, 0.37, -0.42, 6.62], FLOOR, Mat::Bark);
    floor(m, [-9.73, 0.67, -5.72, 3.48], FLOOR, Mat::Butter);
    floor(m, [-5.68, 6.62, -4.12, 7.96], FLOOR, Mat::Butter);
    floor(m, [-5.68, 11.62, -4.12, 15.08], FLOOR, Mat::Butter);
    m.floor(
        on_map(&[[6.3, 10.6], [7.36, 11.18], [7.36, 12.92], [6.3, 13.5]]),
        FLOOR,
        0.3,
        Mat::Bark,
        Mat::Bark,
    );
    // The veranda in convex parts, and the porch behind.
    for part in [
        &[[-0.36, -0.1], [5.55, -0.1], [7.0, 1.4], [7.0, 2.12], [-0.36, 2.12]][..],
        &[[4.68, 2.12], [7.0, 2.12], [7.0, 6.56], [4.68, 6.56]],
        &[[7.0, 5.8], [8.65, 5.8], [8.65, 10.1], [7.0, 10.1]],
        &[[6.27, 6.56], [7.0, 6.56], [7.0, 10.1], [6.27, 10.1]],
    ] {
        m.floor(on_map(part), PORCH, 0.16, Mat::PaintGrey, Mat::Trim);
    }
    floor(m, BACK, PORCH, Mat::PaintGrey);
    // Brick steps to the walk, and wooden ones behind.
    let middle = (STEPS[0] + STEPS[1]) / 2.0;
    outdoors::steps(
        m,
        at(middle, -1.9),
        at(middle, -0.1),
        STEPS[1] - STEPS[0] - 0.1,
        [33.62, PORCH],
        Mat::RedBrick,
    );
    let middle = (DOWN[0] + DOWN[1]) / 2.0;
    outdoors::steps(
        m,
        at(-7.6, middle),
        at(-5.7, middle),
        DOWN[1] - DOWN[0] - 0.08,
        [33.35, PORCH],
        Mat::Trim,
    );
    for run in runs() {
        run.build(m);
    }
}

pub fn draw(s: &mut Scene) {
    for run in outer() {
        run.draw(s);
        siding(s, &run);
    }
    for run in inner() {
        run.draw(s);
    }
    windows(s);
    entrance(s);
    alcove(s);
    veranda(s);
    corners(s);
}

fn top(run: &Run, u: f32) -> f32 {
    run.crown.windows(2).find(|w| u <= w[1][0]).map_or(run.high, |w| {
        w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
    })
}

/// The lines between the narrow boards, and the board over the foundation.
fn siding(s: &mut Scene, run: &Run) {
    let (f, long) = (run.front(), run.length());
    let edge = |h: &Hole| if matches!(h.fill, Glass(_)) { 0.13 } else { 0.1 };
    if !matches!(run.sides[0].wall, C(0xe0d7b6)) {
        let crest = run.crown.iter().map(|p| p[1]).fold(run.high, f32::max);
        let mut y = FLOOR + 0.05;
        while y < crest - 0.05 {
            let places: Vec<f32> = (0..=80)
                .map(|k| long * k as f32 / 80.0)
                .filter(|&u| y + 0.03 < if run.crown.is_empty() { run.high } else { top(run, u) })
                .collect();
            if let (Some(a), Some(b)) = (places.first(), places.last()) {
                for [a, b] in spans(
                    [a.max(0.01), b.min(long - 0.01)],
                    run.holes
                        .iter()
                        .filter(|h| h.y[0] - 0.16 < y && h.y[1] + 0.2 > y)
                        .map(|h| [h.at[0] - edge(h), h.at[1] + edge(h)]),
                ) {
                    slab(s, LINE, f, [a, b], [y, y + 0.012], [-0.01, 0.006]);
                }
            }
            y += 0.125;
        }
    }
    for [a, b] in spans(
        [0.0, long],
        run.holes
            .iter()
            .filter(|h| h.y[0] < FLOOR + 0.05)
            .map(|h| [h.at[0], h.at[1]]),
    ) {
        slab(s, CREAM, f, [a, b], [FLOOR - 0.22, FLOOR - 0.03], [-0.01, 0.03]);
    }
}

/// The sashes: a rail in the middle and thin bars, six panes over six, or six over nine where they reach the floor.
fn windows(s: &mut Scene) {
    for run in outer() {
        let bay = matches!(run.sides[0].wall, C(0xe0d7b6));
        let f = run.front();
        for h in run.holes.iter().filter(|h| matches!(h.fill, Glass(_))) {
            let ([a, b], [low, high]) = (h.at, h.y);
            let d = -(run.thick[0] + run.thick[1]) / 2.0;
            let inks = [SASH, WHITE];
            let tall = high - low;
            // The casing, with a small cornice.
            if tall > 0.5 {
                slab(
                    s,
                    CREAM,
                    f,
                    [a - 0.14, b + 0.14],
                    [high + 0.07, high + 0.17],
                    [-0.01, 0.05],
                );
                slab(
                    s,
                    CREAM,
                    f,
                    [a - 0.17, b + 0.17],
                    [high + 0.17, high + 0.205],
                    [-0.01, 0.09],
                );
            }
            if tall < 1.0 {
                continue;
            }
            let long = tall > 2.6;
            let meet = if bay {
                low + tall * 0.5
            } else if long {
                low + tall * 0.6
            } else {
                low + tall * 0.5
            };
            member(s, f, [a + 0.05, b - 0.05], [meet - 0.028, meet + 0.028], d, 0.05, inks);
            if bay {
                continue;
            }
            for i in 1..3 {
                let u = a + 0.055 + (b - a - 0.11) * i as f32 / 3.0;
                for y in [[low + 0.055, meet - 0.028], [meet + 0.028, high - 0.055]] {
                    member(s, f, [u - 0.011, u + 0.011], y, d, 0.03, inks);
                }
            }
            for ([from, to], rows) in [
                ([low + 0.055, meet - 0.028], if long { 3 } else { 2 }),
                ([meet + 0.028, high - 0.055], 2),
            ] {
                for i in 1..rows {
                    let y = from + (to - from) * i as f32 / rows as f32;
                    for k in 0..3 {
                        let p = |k: usize| a + 0.055 + (b - a - 0.11) * k as f32 / 3.0;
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
        }
    }
}

/// Round heads of glass in the leaves of the front door, teeth over it, and scrolls beside it.
fn entrance(s: &mut Scene) {
    let f = SITE.right(6.3);
    // The gables to the side street were painted cream from above the windows.
    for (f, [a, b], peak, steep, ridge) in [
        (SITE.facing(0.35), [-5.7, -0.35], 41.95f32, 0.87f32, -3.0f32),
        (SITE.facing(2.1), [-0.33, 4.7], 41.95, 0.875, 2.0),
    ] {
        let from = if ridge < 0.0 { 37.86f32 } else { 38.8 };
        let edge = |u: f32| peak - steep * (u - ridge).abs() - 0.02;
        poly(
            s,
            CREAM,
            f,
            &[[a, from], [b, from], [b, edge(b)], [ridge, edge(ridge)], [a, edge(a)]],
            0.009,
        );
        let mut y = from + 0.1;
        while y < peak - 0.2 {
            let half = (peak - 0.05 - y) / steep;
            slab(
                s,
                C(0xb5ad90),
                f,
                [(ridge - half).max(a), (ridge + half).min(b)],
                [y, y + 0.012],
                [0.0, 0.014],
            );
            y += 0.125;
        }
    }
    eaves(s);
    for v in [7.07, 8.93] {
        slab(s, CREAM, f, [v - 0.07, v + 0.07], [FLOOR, FLOOR + 2.9], [0.0, 0.06]);
        slab(
            s,
            CREAM,
            f,
            [v - 0.05, v + 0.05],
            [FLOOR + 2.55, FLOOR + 2.85],
            [0.06, 0.16],
        );
        disc(s, C(0xc8bf9e), f, [v, FLOOR + 2.72], 0.04, 0.172);
    }
    slab(s, CREAM, f, [6.95, 9.05], [FLOOR + 2.92, FLOOR + 3.04], [0.0, 0.14]);
    for i in 0..22 {
        let v = 7.03 + 0.09 * i as f32;
        slab(s, CREAM, f, [v, v + 0.05], [FLOOR + 2.86, FLOOR + 2.92], [0.0, 0.1]);
    }
}

/// The sawn boards under the eaves of the sides, with their teeth.
fn eaves(s: &mut Scene) {
    let sides = [
        (SITE.left(-5.7), [-6.7f32, -0.35f32]),
        (SITE.right(4.7), [2.1, 6.55]),
        (SITE.behind(15.1), [-6.3, 4.1]),
    ];
    for (f, [a, b]) in sides {
        slab(s, CREAM, f, [a, b], [39.06, 39.3], [-0.01, 0.05]);
        slab(s, WHITE, f, [a, b], [39.0, 39.06], [-0.01, 0.08]);
        let count = ((b - a) / 0.2) as usize;
        for i in 0..count {
            let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
            slab(s, WHITE, f, [u - 0.05, u + 0.05], [38.9, 39.0], [0.0, 0.04]);
        }
    }
}

/// The arch between the front room and the bay, on both faces of the wall and under it.
fn alcove(s: &mut Scene) {
    let (a, b, spring, crown) = (10.75f32, 13.35f32, FLOOR + 1.95, FLOOR + 3.2);
    let (mid, half) = ((a + b) / 2.0, (b - a) / 2.0);
    let count = 14;
    let point = |i: usize| {
        let t = std::f32::consts::PI * i as f32 / count as f32;
        [mid - half * t.cos(), spring + (crown - 0.03 - spring) * t.sin()]
    };
    let wall = BAY.wall;
    for i in 0..count {
        let (p, q) = (point(i), point(i + 1));
        let quad = [[p[0], p[1]], [q[0], q[1]], [q[0], crown + 0.01], [p[0], crown + 0.01]];
        poly(s, wall, SITE.left(6.15), &quad.map(|[v, y]| [-v, y]), 0.024);
        poly(s, wall, SITE.right(6.3), &quad, 0.012);
        let c = [
            SITE.p3(6.126, p[1], p[0]),
            SITE.p3(6.126, q[1], q[0]),
            SITE.p3(6.312, q[1], q[0]),
            SITE.p3(6.312, p[1], p[0]),
        ];
        sheet3(s, WHITE, &c, SITE.p3(6.2, spring - 1.0, mid));
        // A moulding round it.
        let out = |[v, y]: [f32; 2]| {
            let d = Vec2::new(v - mid, (y - spring) * half / (crown - spring)).normalize() * 0.09;
            [v + d.x, y + d.y]
        };
        poly(
            s,
            WHITE,
            SITE.left(6.15),
            &[p, q, out(q), out(p)].map(|[v, y]| [-v, y]),
            0.034,
        );
    }
}

fn corners(s: &mut Scene) {
    // Boards at the corners of the house.
    for ([u, v], [east, north]) in [
        ([-5.7f32, 0.35f32], [-1.0f32, -1.0f32]),
        ([-0.35, 0.35], [1.0, -1.0]),
        ([4.7, 2.1], [1.0, -1.0]),
        ([6.3, 6.55], [1.0, -1.0]),
        ([6.3, 15.1], [1.0, 1.0]),
        ([-9.75, 0.65], [-1.0, -1.0]),
        ([-9.75, 3.5], [-1.0, 1.0]),
    ] {
        let top = if u < -9.0 { 37.45 } else { 39.45 };
        let (a, b) = (u + 0.018 * east, u - 0.12 * east);
        let (c, d) = (v + 0.018 * north, v - 0.12 * north);
        cube_on(s, CREAM, [a.min(b), c.min(v), a.max(b), c.max(v)], [FLOOR - 0.03, top]);
        cube_on(
            s,
            CREAM,
            [a.min(u), c.min(d), a.max(u), c.max(d)],
            [FLOOR - 0.03, top - 0.002],
        );
    }
}

/// The line `along` a side of the veranda, a little outside it.
fn side(a: [f32; 2], b: [f32; 2]) -> (Face, f32) {
    let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
    let d = (q - p).normalize();
    (
        Face::new(Vec3::new(p.x, 0.0, p.y), Vec3::new(-d.y, 0.0, d.x)),
        p.distance(q),
    )
}

fn veranda(s: &mut Scene) {
    // Its ceiling in convex parts, as it goes round a corner.
    let parts = [
        &[[-0.4, -0.35], [5.65, -0.35], [7.25, 1.3], [7.25, 2.1], [-0.4, 2.1]][..],
        &[[4.7, 2.1], [7.25, 2.1], [7.25, 5.6], [4.7, 5.6]],
        &[[4.7, 5.6], [8.9, 5.6], [8.9, 6.55], [4.7, 6.55]],
        &[[6.3, 6.55], [8.9, 6.55], [8.9, 10.1], [6.3, 10.1]],
    ];
    for part in parts {
        SITE.level(s, C(0xd9d3bc), part, SOFFIT, false);
    }
    // The wall it stands on, with gaps between the bricks, painted green.
    for w in EDGE.windows(2) {
        let (f, long) = side(w[0], w[1]);
        slab(s, GREEN, f, [0.0, long], [32.5, PORCH - 0.2], [-0.2, -0.04]);
        slab(s, CREAM, f, [0.0, long], [PORCH - 0.2, PORCH - 0.012], [-0.2, 0.012]);
        for row in 0..5 {
            let y = 33.42 + 0.17 * row as f32;
            let mut u = 0.35 + if row % 2 == 0 { 0.0 } else { 0.13 };
            while u < long - 0.35 {
                slab(s, C(0x0d1d1b), f, [u, u + 0.12], [y, y + 0.09], [-0.05, -0.034]);
                u += 0.26;
            }
        }
        // The beam over the posts with its sawn edge: teeth, and waves below them.
        slab(s, CREAM, f, [0.0, long], [SOFFIT - 0.16, SOFFIT + 0.02], [-0.2, -0.05]);
        let count = (long / 0.3).round().max(1.0) as usize;
        let wide = long / count as f32;
        for i in 0..count {
            let u = wide * i as f32;
            let wave: Vec<[f32; 2]> = (0..=6)
                .map(|k| {
                    let t = k as f32 / 6.0;
                    [u + wide * t, SOFFIT - 0.2 - 0.09 * (std::f32::consts::PI * t).sin()]
                })
                .chain([[u + wide, SOFFIT - 0.15], [u, SOFFIT - 0.15]])
                .collect();
            poly(s, WHITE, f, &wave, -0.042);
            let back = Face::new(f.p(0.0, 0.0, -0.21), -f.out);
            poly(
                s,
                WHITE,
                back,
                &wave.iter().map(|[u, y]| [-u, *y]).collect::<Vec<_>>(),
                0.0,
            );
        }
    }
    for [u, v] in posts() {
        let q = at(u, v).to_array();
        cube_on(s, CREAM, [u - 0.06, v - 0.06, u + 0.06, v + 0.06], [PORCH, PORCH + 0.9]);
        drum(s, CREAM, q, (PORCH + 0.9, 0.05), (SOFFIT - 0.4, 0.04), 10, 0.0);
        cube_on(
            s,
            CREAM,
            [u - 0.06, v - 0.06, u + 0.06, v + 0.06],
            [SOFFIT - 0.4, SOFFIT],
        );
        // Scrolls at the head.
        for [du, dv] in [[1.0f32, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]] {
            let p = SITE.p3(u + du * 0.05, SOFFIT - 0.42, v + dv * 0.05);
            let e = SITE.p3(u + du * 0.17, SOFFIT - 0.2, v + dv * 0.17);
            beam(s, WHITE, p, e, [0.03, 0.05]);
        }
    }
    for [a, b] in rails() {
        let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
        let long = p.distance(q);
        let place = |t: f32, y: f32| {
            let c = p.lerp(q, t);
            Vec3::new(c.x, PORCH + y, c.y)
        };
        beam(s, CREAM, place(0.0, 0.82), place(1.0, 0.82), [0.11, 0.06]);
        beam(s, CREAM, place(0.0, 0.12), place(1.0, 0.12), [0.07, 0.07]);
        let count = (long / 0.17).round().max(1.0) as usize;
        for i in 0..count {
            let c = p.lerp(q, (i as f32 + 0.5) / count as f32).to_array();
            lathe(
                s,
                CREAM,
                c,
                &[
                    (PORCH + 0.15, 0.022),
                    (PORCH + 0.3, 0.04),
                    (PORCH + 0.45, 0.018),
                    (PORCH + 0.62, 0.036),
                    (PORCH + 0.8, 0.022),
                ],
                6,
                0.0,
            );
        }
    }
    // The rails beside both flights.
    let mut flight = |foot: [f32; 3], head: [f32; 3]| {
        let (p, q) = (SITE.p3(foot[0], foot[1], foot[2]), SITE.p3(head[0], head[1], head[2]));
        beam(s, CREAM, p + Vec3::Y * 0.8, q + Vec3::Y * 0.8, [0.1, 0.06]);
        beam(s, CREAM, p + Vec3::Y * 0.14, q + Vec3::Y * 0.14, [0.07, 0.07]);
        for i in 0..10 {
            let c = p.lerp(q, (i as f32 + 0.5) / 10.0);
            drum(s, SASH, [c.x, c.z], (c.y + 0.17, 0.024), (c.y + 0.78, 0.024), 6, 0.0);
        }
        drum(s, CREAM, [p.x, p.z], (p.y - 0.1, 0.065), (p.y + 0.95, 0.065), 8, 0.0);
    };
    for u in STEPS {
        flight([u, 33.65, -1.85], [u, PORCH, -0.12]);
    }
    for v in DOWN {
        flight([-7.55, 33.4, v], [-5.72, PORCH, v]);
    }
}
