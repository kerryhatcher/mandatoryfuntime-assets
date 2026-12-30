//! The walls, floors, windows and both porches. Places are `[u, v]`.

use super::{
    runs::{
        Fill::{self, Glass, Open},
        Hole, Kind, Leaf, Run, Side, member,
    },
    *,
};
use crate::city::world::house::{self, Paint};

const OUT: Side = Side {
    wall: STUCCO,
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
/// The halls had dark walls in 1971.
const HALL: Side = room(C(0x7d8a80));
const PARLOR: Side = room(C(0xb9bd9f));
const BOOKS: Side = room(C(0x7c4a3c));
const SITTING: Side = room(C(0xd9cba6));
const STUDY: Side = room(C(0x8a9aa5));
const DINING: Side = room(C(0xc58f78));
const COOK: Side = room(C(0xe0dcc6));
const BED: [Side; 2] = [room(C(0xb9c6cc)), room(C(0xd6c4bb))];
const WASH: Side = room(C(0xd3dcda));
const SUN: Side = room(C(0xdfddd2));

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
const WAY: [f32; 2] = [0.0, 2.2];
const TALL: [f32; 2] = [0.75, 2.75];
/// The arched windows: the sashes are drawn up to the top of the arch.
const ARCHED: [f32; 2] = [0.55, 3.15];
const SMALL: [f32; 2] = [1.2, 2.75];
/// The doors between lights: at the north, and the old front door like it.
const LIGHTS: [f32; 2] = [0.75, 2.12];
const OVER: [f32; 2] = [2.28, 2.68];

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
/// line. Its openings are given by where they are along `u` or `v`, and by heights over the floor.
fn wall(a: [f32; 2], b: [f32; 2], sides: [Side; 2], holes: &[([f32; 2], [f32; 2], Fill)]) -> Run {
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
    let outside = sides[0].floor.is_none();
    let (thick, [foot, high]) = if outside {
        ([0.2, 0.15], [FOOT, WALL])
    } else {
        ([THIN / 2.0; 2], [FLOOR - 0.1, CEIL])
    };
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides,
        thick,
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: outside.then_some((FLOOR - 0.15, STUCCO)),
        holes,
    }
}

fn outer() -> Vec<Run> {
    let [u0, v0, u1, v1] = HOUSE;
    vec![
        // The front: the pair of doors, and two windows on each side.
        wall(
            [u0, v0],
            [4.66, v0],
            [OUT, PARLOR],
            &[([1.8, 2.75], TALL, Glass(1)), ([3.5, 4.45], TALL, Glass(1))],
        ),
        wall(
            [4.66, v0],
            [7.39, v0],
            [OUT, HALL],
            &[(
                [5.32, 6.68],
                [0.0, 2.25],
                Fill::Pair(
                    Leaf {
                        id: "munroe_front",
                        label: "Front door",
                        mat: Mat::Teal,
                        ..LEAF
                    },
                    "munroe_front_two",
                ),
            )],
        ),
        wall(
            [7.39, v0],
            [u1, v0],
            [OUT, SITTING],
            &[([7.55, 8.5], TALL, Glass(1)), ([9.4, 10.35], TALL, Glass(1))],
        ),
        // The north side.
        wall([u0, v1], [u0, 22.46], [OUT, COOK], &[([26.4, 25.45], TALL, Glass(1))]),
        wall(
            [u0, 22.46],
            [u0, 16.76],
            [OUT, DINING],
            &[([21.2, 20.25], TALL, Glass(1)), ([18.7, 17.75], TALL, Glass(1))],
        ),
        wall(
            [u0, 16.76],
            [u0, 13.24],
            [OUT, HALL],
            &[
                ([15.98, 15.7], LIGHTS, Glass(1)),
                (
                    [15.52, 14.48],
                    [0.0, 2.12],
                    Fill::Door(Leaf {
                        id: "munroe_north",
                        label: "North door",
                        panes: 9,
                        ..LEAF
                    }),
                ),
                ([14.3, 14.02], LIGHTS, Glass(1)),
                ([15.98, 14.02], OVER, Glass(5)),
            ],
        ),
        wall(
            [u0, 13.24],
            [u0, 7.19],
            [OUT, BOOKS],
            &[([12.2, 11.25], TALL, Glass(1)), ([9.5, 8.55], TALL, Glass(1))],
        ),
        wall(
            [u0, 7.19],
            [u0, v0],
            [OUT, PARLOR],
            &[([6.75, 5.8], TALL, Glass(1)), ([3.2, 2.25], TALL, Glass(1))],
        ),
        // The south side: a wing with arched windows, what was the portico, and the other wing.
        wall([u1, v0], [u1, 7.11], [OUT, SITTING], &[([3.6, 4.8], ARCHED, Glass(1))]),
        wall([u1, 7.11], [u1, 9.76], [OUT, STUDY], &[([7.8, 9.0], ARCHED, Glass(1))]),
        wall(
            [u1, 9.76],
            [u1, 20.26],
            [OUT, SUN],
            &[
                ([10.4, 12.0], TALL, Glass(3)),
                ([12.55, 14.15], TALL, Glass(3)),
                ([14.7, 15.3], TALL, Glass(1)),
                ([15.85, 17.45], TALL, Glass(3)),
                ([18.0, 19.6], TALL, Glass(3)),
            ],
        ),
        wall(
            [u1, 20.26],
            [u1, 22.46],
            [OUT, WASH],
            &[([21.0, 21.75], SMALL, Glass(1))],
        ),
        wall(
            [u1, 22.46],
            [u1, v1],
            [OUT, BED[0]],
            &[([23.8, 24.75], TALL, Glass(1)), ([26.4, 27.35], TALL, Glass(1))],
        ),
        // The back.
        wall(
            [u1, v1],
            [6.36, v1],
            [OUT, BED[0]],
            &[([10.2, 9.3], TALL, Glass(1)), ([7.35, 6.45], TALL, Glass(1))],
        ),
        wall(
            [6.36, v1],
            [4.66, v1],
            [OUT, HALL],
            &[(
                [5.8, 4.88],
                [0.0, 2.12],
                Fill::Door(Leaf {
                    id: "munroe_back",
                    label: "Back door",
                    panes: 9,
                    ..LEAF
                }),
            )],
        ),
        wall([4.66, v1], [u0, v1], [OUT, COOK], &[([1.5, 0.55], TALL, Glass(1))]),
    ]
}

fn inner() -> Vec<Run> {
    vec![
        // The hall from the front, with the parlor and the library at its left, and two rooms at its right.
        wall(
            [4.72, 1.87],
            [4.72, 7.19],
            [HALL, PARLOR],
            &[([3.3, 5.7], [0.0, 2.75], Open)],
        ),
        wall(
            [4.72, 7.19],
            [4.72, 13.24],
            [HALL, BOOKS],
            &[([9.0, 9.95], WAY, door("munroe_library", "Library", true))],
        ),
        wall(
            [7.33, 13.24],
            [7.33, 9.76],
            [HALL, WASH],
            &[([11.9, 10.95], WAY, other("munroe_bath", "Bath", true))],
        ),
        wall(
            [7.33, 9.76],
            [7.33, 7.11],
            [HALL, STUDY],
            &[([9.0, 8.05], WAY, door("munroe_study", "Study", true))],
        ),
        wall(
            [7.33, 7.11],
            [7.33, 1.87],
            [HALL, SITTING],
            &[([5.0, 4.05], WAY, door("munroe_sitting", "Sitting room", true))],
        ),
        wall([-0.53, 7.25], [4.66, 7.25], [PARLOR, BOOKS], &[]),
        wall([7.39, 7.05], [12.12, 7.05], [SITTING, STUDY], &[]),
        wall([7.39, 9.7], [9.56, 9.7], [STUDY, WASH], &[]),
        wall([9.56, 9.7], [12.12, 9.7], [STUDY, SUN], &[]),
        // The hall across the house: the arch, and the doors to the rooms beside it.
        wall([9.56, 13.3], [7.39, 13.3], [HALL, WASH], &[]),
        wall([7.39, 13.3], [4.66, 13.3], [HALL, HALL], &[(ARCH, [0.0, 3.2], Open)]),
        wall(
            [4.66, 13.3],
            [-0.53, 13.3],
            [HALL, BOOKS],
            &[([1.05, 0.1], WAY, other("munroe_library_two", "Library", true))],
        ),
        wall(
            [-0.53, 16.7],
            [4.66, 16.7],
            [HALL, DINING],
            &[([0.15, 1.1], WAY, door("munroe_dining", "Dining room", true))],
        ),
        wall(
            [4.66, 16.7],
            [6.36, 16.7],
            [HALL, HALL],
            &[([5.0, 6.0], [0.0, 2.4], Open)],
        ),
        wall(
            [6.36, 16.7],
            [9.56, 16.7],
            [HALL, BED[1]],
            &[([7.0, 7.95], WAY, door("munroe_bed_two", "Bedroom", true))],
        ),
        // The old front door, and the old portico behind it.
        wall(
            [9.5, 16.7],
            [9.5, 13.3],
            [HALL, SUN],
            &[
                ([15.98, 15.7], LIGHTS, Glass(1)),
                (
                    [15.52, 14.48],
                    [0.0, 2.12],
                    Fill::Door(Leaf {
                        id: "munroe_old",
                        label: "Old front door",
                        open: true,
                        panes: 0,
                        ..LEAF
                    }),
                ),
                ([14.3, 14.02], LIGHTS, Glass(1)),
                ([15.98, 14.02], OVER, Glass(5)),
            ],
        ),
        wall([9.5, 13.18], [9.5, 9.76], [WASH, SUN], &[]),
        wall(
            [9.5, 20.26],
            [9.5, 16.82],
            [BED[1], SUN],
            &[([19.0, 18.05], TALL, Glass(1))],
        ),
        wall([9.56, 20.2], [12.12, 20.2], [SUN, WASH], &[]),
        wall(
            [9.5, 22.46],
            [9.5, 20.26],
            [BED[1], WASH],
            &[([21.95, 21.0], WAY, other("munroe_bath_two", "Bath", true))],
        ),
        // The passage to the back door.
        wall([4.72, 16.76], [4.72, 22.46], [HALL, DINING], &[]),
        wall(
            [4.72, 22.46],
            [4.72, 28.27],
            [HALL, COOK],
            &[([24.0, 24.95], WAY, door("munroe_kitchen", "Kitchen", true))],
        ),
        wall(
            [6.3, 28.27],
            [6.3, 22.46],
            [HALL, BED[0]],
            &[([24.0, 23.05], WAY, door("munroe_bed", "Bedroom", true))],
        ),
        wall([6.3, 22.46], [6.3, 16.76], [HALL, BED[1]], &[]),
        wall(
            [-0.53, 22.4],
            [4.66, 22.4],
            [DINING, COOK],
            &[([0.35, 1.3], WAY, other("munroe_pantry", "Kitchen", true))],
        ),
        wall([6.36, 22.4], [9.5, 22.4], [BED[1], BED[0]], &[]),
        wall([9.5, 22.4], [12.12, 22.4], [WASH, BED[0]], &[]),
    ]
}

/// The arch from one hall to the other.
const ARCH: [f32; 2] = [6.95, 5.05];

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// The front porch, the part of it that stands forward, and the back porch.
const DECKS: [[f32; 4]; 2] = [[-0.7, -2.6, 12.25, 1.55], [3.75, -3.5, 8.25, -2.6]];
const REAR: [f32; 4] = [-0.1, 28.55, 5.9, 30.9];
/// The round columns, and the square ones at the ends.
const ROUND: [[f32; 2]; 4] = [[4.2, -3.72], [7.8, -3.72], [4.2, -2.2], [7.8, -2.2]];
const SQUARE: [[f32; 2]; 2] = [[-0.36, -2.2], [11.91, -2.2]];
/// The steps, between the pedestals: their sides along `u`, and their head and foot along `v`.
const FLIGHT: [f32; 2] = [4.68, 7.32];
const DOWN: [f32; 2] = [-3.5, -5.6];
/// The same behind.
const BACK: [f32; 2] = [2.2, 3.5];
const LOW: [f32; 2] = [30.88, 33.1];
/// The posts of the back porch.
const POSTS: [[f32; 2]; 5] = [
    [0.02, 30.78],
    [2.05, 30.78],
    [3.65, 30.78],
    [5.78, 30.78],
    [5.78, 28.75],
];

fn rails() -> [[[f32; 2]; 2]; 6] {
    [
        [[-0.36, -2.2], [4.0, -2.2]],
        [[8.0, -2.2], [11.91, -2.2]],
        [[-0.36, -2.0], [-0.36, 1.45]],
        [[11.91, -2.0], [11.91, 1.45]],
        [[4.2, -3.5], [4.2, -2.4]],
        [[7.8, -3.5], [7.8, -2.4]],
    ]
}
fn behind() -> [[[f32; 2]; 2]; 4] {
    [
        [[0.02, 28.7], [0.02, 30.78]],
        [[0.02, 30.78], [2.05, 30.78]],
        [[3.65, 30.78], [5.78, 30.78]],
        [[5.78, 30.78], [5.78, 28.7]],
    ]
}

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(r), y, 0.28, mat, Mat::Trim);
    let [u0, v0, u1, v1] = [HOUSE[0] + 0.05, HOUSE[1] + 0.05, HOUSE[2] - 0.05, HOUSE[3] - 0.05];
    floor(m, [u0, v0, 9.44, 9.76], FLOOR, Mat::OakFloor);
    floor(m, [9.44, v0, u1, 9.76], FLOOR, Mat::OakFloor);
    floor(m, [u0, 9.76, 7.39, 16.76], FLOOR, Mat::OakFloor);
    floor(m, [7.39, 13.24, 9.44, 16.76], FLOOR, Mat::OakFloor);
    floor(m, [7.39, 9.76, 9.44, 13.24], FLOOR, Mat::Cream);
    floor(m, [9.44, 9.76, u1, 20.26], FLOOR, Mat::RedPaver);
    floor(m, [u0, 16.76, 9.44, 22.46], FLOOR, Mat::OakFloor);
    floor(m, [9.44, 20.26, u1, 22.46], FLOOR, Mat::Cream);
    floor(m, [u0, 22.46, 4.66, v1], FLOOR, Mat::Terracotta);
    floor(m, [4.66, 22.46, u1, v1], FLOOR, Mat::OakFloor);
    for r in DECKS {
        m.floor(area(r), PORCH, 0.16, Mat::PaintGrey, Mat::Trim);
    }
    m.floor(area(REAR), PORCH, 0.16, Mat::PaintGrey, Mat::Trim);
    for ([a, b], [head, foot]) in [(FLIGHT, DOWN), (BACK, LOW)] {
        let middle = (a + b) / 2.0;
        let p = at(middle, foot);
        outdoors::steps(
            m,
            p,
            at(middle, head),
            b - a,
            [map::ground(p) + 0.03, PORCH - 0.008],
            Mat::PaintGrey,
        );
    }
    for run in runs() {
        run.build(m);
    }
    m.sign(
        "159",
        Mat::Charcoal,
        at(6.0, 1.36),
        FLOOR + 2.53,
        at(0.0, -1.0) - at(0.0, 0.0),
        0.017,
    );
}

pub fn draw(s: &mut Scene) {
    let count = outer().len();
    for (i, run) in runs().iter().enumerate() {
        run.draw(s);
        sashes(s, run);
        if i < count {
            casings(s, run.front(), run, 0.0);
            corners(s, run.back(), run, true);
        } else {
            corners(s, run.front(), run, false);
            corners(s, run.back(), run, true);
        }
    }
    seams(s);
    body(s);
    entrances(s);
    front(s);
    rear(s);
    arches(s);
}

/// Where a wall goes on in the next one, a strip hides the thin gap that is between them.
fn seams(s: &mut Scene) {
    let all = runs();
    for run in &all {
        let way = (run.b - run.a).normalize();
        if all
            .iter()
            .any(|next| run.b.distance(next.a) < 0.01 && way.dot((next.b - next.a).normalize()) > 0.99)
        {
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
            if let Some(y) = run.sides[0].floor {
                slab(
                    s,
                    WHITE,
                    run.front(),
                    [long - 0.02, long + 0.02],
                    [y, y + 0.11],
                    [-0.01, 0.02],
                );
            }
        }
    }
}

/// The sashes: six panes over six, and in the arched windows a fan at the top.
fn sashes(s: &mut Scene, run: &Run) {
    let f = run.front();
    let d = -(run.thick[0] + run.thick[1]) / 2.0;
    for h in run
        .holes
        .iter()
        .filter(|h| matches!(h.fill, Glass(1 | 3)) && h.y[0] - FLOOR < 1.3 && h.at[1] - h.at[0] > 0.5)
    {
        let ([a, b], [low, mut high]) = (h.at, h.y);
        let arched = high - FLOOR > 3.0;
        if arched {
            high -= (b - a) / 2.0;
            member(
                s,
                f,
                [a + 0.05, b - 0.05],
                [high - 0.03, high + 0.03],
                d,
                0.05,
                [WHITE; 2],
            );
        }
        let meet = (low + high) / 2.0;
        let parts = if matches!(h.fill, Glass(3)) { 3 } else { 1 };
        for part in 0..parts {
            let wide = (b - a - 0.11) / parts as f32;
            let from = a + 0.055 + wide * part as f32;
            let [p0, p1] = [
                from + if part > 0 { 0.03 } else { 0.0 },
                from + wide - if part + 1 < parts { 0.03 } else { 0.0 },
            ];
            member(s, f, [p0, p1], [meet - 0.025, meet + 0.025], d, 0.048, [WHITE; 2]);
            let across = if parts == 1 { 3 } else { 2 };
            let p = |k: usize| p0 + (p1 - p0) * k as f32 / across as f32;
            for [y0, y1] in [
                [low + 0.055, meet - 0.025],
                [meet + 0.025, high - if arched { 0.03 } else { 0.055 }],
            ] {
                for i in 1..across {
                    member(s, f, [p(i) - 0.011, p(i) + 0.011], [y0, y1], d, 0.03, [WHITE; 2]);
                }
                let y = (y0 + y1) / 2.0;
                for k in 0..across {
                    member(
                        s,
                        f,
                        [
                            p(k) + if k > 0 { 0.011 } else { 0.0 },
                            p(k + 1) - if k + 1 < across { 0.011 } else { 0.0 },
                        ],
                        [y - 0.011, y + 0.011],
                        d,
                        0.03,
                        [WHITE; 2],
                    );
                }
            }
        }
        if arched {
            let (mid, r) = ((a + b) / 2.0, (b - a) / 2.0 - 0.05);
            for t in [0.52f32, 1.05, 1.57, 2.09, 2.62] {
                for out in [0.034, -0.034] {
                    bar(
                        s,
                        WHITE,
                        f,
                        [mid + 0.1 * t.cos(), high + 0.03 + 0.1 * t.sin()],
                        [mid + r * t.cos(), high + r * t.sin()],
                        0.022,
                        [
                            d + if out > 0.0 { 0.0 } else { out },
                            d + if out > 0.0 { out } else { 0.0 },
                        ],
                    );
                }
            }
        }
    }
}

/// The casings outside: fluted, with a block at each upper corner.
fn casings(s: &mut Scene, f: Face, run: &Run, out: f32) {
    for h in run
        .holes
        .iter()
        .filter(|h| matches!(h.fill, Glass(1 | 3)) && h.at[1] - h.at[0] > 0.5 && h.y[1] - FLOOR < 3.0)
    {
        let ([a, b], [low, high]) = (h.at, h.y);
        for u in [a - 0.09, b + 0.09] {
            slab(
                s,
                WHITE,
                f,
                [u - 0.085, u + 0.085],
                [low, high + 0.03],
                [-0.01, out + 0.04],
            );
            for k in [-0.04, 0.0, 0.04] {
                slab(
                    s,
                    SHADE,
                    f,
                    [u + k - 0.008, u + k + 0.008],
                    [low + 0.06, high],
                    [0.0, out + 0.046],
                );
            }
            slab(
                s,
                WHITE,
                f,
                [u - 0.1, u + 0.1],
                [high + 0.03, high + 0.23],
                [-0.01, out + 0.055],
            );
            slab(
                s,
                SHADE,
                f,
                [u - 0.06, u + 0.06],
                [high + 0.07, high + 0.19],
                [0.0, out + 0.062],
            );
        }
        slab(
            s,
            WHITE,
            f,
            [a - 0.01, b + 0.01],
            [high + 0.04, high + 0.21],
            [-0.01, out + 0.04],
        );
        slab(s, WHITE, f, [a - 0.2, b + 0.2], [low - 0.13, low + 0.01], [-0.01, 0.09]);
    }
}

/// The carved blocks at the upper corners of the doors and windows inside.
fn corners(s: &mut Scene, f: Face, run: &Run, turned: bool) {
    let long = run.length();
    for h in run
        .holes
        .iter()
        .filter(|h| h.y[1] - FLOOR < 3.0 && h.at[1] - h.at[0] > 0.8 && h.y[0] - FLOOR < 1.3)
    {
        let [a, b] = if turned { [long - h.at[1], long - h.at[0]] } else { h.at };
        let y = h.y[1] + 0.05;
        for u in [a - 0.05, b + 0.05] {
            slab(s, WHITE, f, [u - 0.085, u + 0.085], [y - 0.085, y + 0.085], [0.0, 0.05]);
            slab(
                s,
                SHADE,
                f,
                [u - 0.055, u + 0.055],
                [y - 0.055, y + 0.055],
                [0.0, 0.057],
            );
            slab(
                s,
                WHITE,
                f,
                [u - 0.025, u + 0.025],
                [y - 0.025, y + 0.025],
                [0.0, 0.066],
            );
        }
    }
}

/// Every side of the house as seen from outside: its face, and from where to where it goes there.
fn sides() -> [(Face, [f32; 2]); 4] {
    let [u0, v0, u1, v1] = HOUSE;
    [
        (SITE.facing(v0), [u0, u1]),
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, v1]),
        (SITE.behind(v1), [-u1, -u0]),
    ]
}

/// The fret with its mouldings, the pilasters, the line over the foundation, and the arches in that.
fn body(s: &mut Scene) {
    for (f, [a, b]) in sides() {
        slab(s, WHITE, f, [a - 0.05, b + 0.05], [57.98, 58.07], [-0.01, 0.055]);
        slab(s, WHITE, f, [a - 0.12, b + 0.12], [58.72, 58.9], [-0.01, 0.12]);
        slab(s, WHITE, f, [a - 0.24, b + 0.24], [58.8, 58.93], [-0.01, 0.24]);
        fret(s, WHITE, f, [a + 0.1, b - 0.1], [58.17, 58.6], 0.035);
        slab(
            s,
            STUCCO,
            f,
            [a - 0.04, b + 0.04],
            [FLOOR - 0.32, FLOOR - 0.12],
            [-0.01, 0.045],
        );
    }
    let pilaster = |s: &mut Scene, f: Face, u: f32| {
        slab(s, STUCCO, f, [u - 0.24, u + 0.24], [FLOOR - 0.12, 57.98], [-0.01, 0.07]);
        slab(s, WHITE, f, [u - 0.29, u + 0.29], [57.68, 57.76], [-0.01, 0.1]);
        slab(s, WHITE, f, [u - 0.31, u + 0.31], [57.86, 57.98], [-0.01, 0.12]);
    };
    let [north, south, east] = [sides()[1].0, sides()[2].0, sides()[3].0];
    for v in [-28.3, -7.5, -1.8] {
        pilaster(s, north, v);
    }
    // The columns of the old portico stood between the wings, whose corners are the first and the last of these.
    for v in [1.8, 9.76, 12.27, 14.43, 15.57, 17.73, 20.26, 28.3] {
        pilaster(s, south, v);
    }
    for u in [-10.85, -12.1] {
        pilaster(s, east, u);
    }
    for (f, middle) in [
        (north, -26.0),
        (north, -20.7),
        (north, -18.2),
        (north, -11.7),
        (north, -9.0),
        (north, -6.3),
        (north, -2.7),
        (south, 4.2),
        (south, 8.4),
        (south, 24.3),
        (south, 26.9),
        (east, -9.75),
        (east, -6.9),
    ] {
        cellar(s, f, middle);
    }
}

/// An arched window of the cellar, which is filled with brick and stucco.
fn cellar(s: &mut Scene, f: Face, middle: f32) {
    let spring = FLOOR - 0.95;
    let point = |r: f32, i: usize| {
        let t = std::f32::consts::PI * i as f32 / 10.0;
        [middle - r * t.cos(), spring + 0.8 * r * t.sin()]
    };
    let mut pane: Vec<[f32; 2]> = (0..=10).map(|i| point(0.46, i)).collect();
    pane.extend([[middle + 0.46, spring - 0.6], [middle - 0.46, spring - 0.6]]);
    pane.reverse();
    poly(s, C(0xcbc7bb), f, &pane, 0.035);
    for i in 0..10 {
        poly(
            s,
            WHITE,
            f,
            &[point(0.44, i), point(0.44, i + 1), point(0.55, i + 1), point(0.55, i)],
            0.05,
        );
    }
}

/// Both doors between lights, and the pair at the front with its cornice.
fn entrances(s: &mut Scene) {
    let y = |h: f32| FLOOR + h;
    // Two leaves of twelve sunk squares, each with a wreath of brass.
    let f = SITE.facing(HOUSE[1]);
    for u in [5.17, 6.83] {
        slab(s, WHITE, f, [u - 0.13, u + 0.13], [y(0.0), y(2.42)], [-0.01, 0.07]);
        slab(s, SHADE, f, [u - 0.075, u + 0.075], [y(0.12), y(2.3)], [0.0, 0.078]);
        slab(s, WHITE, f, [u - 0.045, u + 0.045], [y(0.16), y(2.26)], [0.0, 0.088]);
    }
    slab(s, WHITE, f, [5.04, 6.96], [y(2.42), y(2.7)], [-0.01, 0.075]);
    let mut u = 5.1;
    while u < 6.88 {
        slab(s, WHITE, f, [u, u + 0.05], [y(2.35), y(2.41)], [0.0, 0.07]);
        u += 0.1;
    }
    slab(s, WHITE, f, [4.86, 7.14], [y(2.7), y(2.79)], [-0.01, 0.2]);
    slab(s, WHITE, f, [4.92, 7.08], [y(2.64), y(2.7)], [-0.01, 0.13]);
    {
        let u = 7.22;
        let p = f.p(u, 0.0, 0.15);
        slab(s, BLACK, f, [u - 0.05, u + 0.05], [y(1.5), y(1.95)], [0.0, 0.03]);
        beam(s, BLACK, f.p(u, y(1.55), 0.02), f.p(u, y(1.58), 0.15), [0.02, 0.02]);
        drum(
            s,
            M(Mat::LitGlass),
            [p.x, p.z],
            (y(1.62), 0.05),
            (y(1.88), 0.075),
            6,
            0.0,
        );
        lathe(
            s,
            BLACK,
            [p.x, p.z],
            &[(y(1.88), 0.09), (y(1.97), 0.03), (y(2.05), 0.012)],
            6,
            0.0,
        );
        lathe(
            s,
            BLACK,
            [p.x, p.z],
            &[(y(1.45), 0.01), (y(1.58), 0.03), (y(1.62), 0.06)],
            6,
            0.0,
        );
    }
    // The north door outside: pilasters and a flat cornice. The old front door is like it.
    for (f, middle, deep) in [(SITE.left(HOUSE[0]), -15.0f32, 0.35), (SITE.right(9.62), 15.0, THIN)] {
        for side in [-1.0f32, 1.0] {
            let c = middle + side * 0.61;
            slab(s, WHITE, f, [c - 0.08, c + 0.08], [y(0.0), y(2.2)], [0.05 - deep, 0.03]);
            slab(
                s,
                WHITE,
                f,
                [middle + side * 0.84 - 0.15, middle + side * 0.84 + 0.15],
                [y(0.0), y(0.7)],
                [-0.02, 0.02],
            );
            slab(
                s,
                SHADE,
                f,
                [middle + side * 0.84 - 0.09, middle + side * 0.84 + 0.09],
                [y(0.15), y(0.6)],
                [0.0, 0.027],
            );
            let c = middle + side * 1.14;
            slab(s, WHITE, f, [c - 0.14, c + 0.14], [y(0.0), y(2.78)], [-0.01, 0.07]);
            slab(s, WHITE, f, [c - 0.17, c + 0.17], [y(2.66), y(2.78)], [-0.01, 0.1]);
        }
        slab(
            s,
            WHITE,
            f,
            [middle - 0.98, middle + 0.98],
            [y(2.14), y(2.26)],
            [-0.02, 0.04],
        );
        slab(
            s,
            WHITE,
            f,
            [middle - 1.3, middle + 1.3],
            [y(2.78), y(3.02)],
            [-0.01, 0.09],
        );
        slab(
            s,
            WHITE,
            f,
            [middle - 1.42, middle + 1.42],
            [y(3.02), y(3.12)],
            [-0.01, 0.2],
        );
    }
}

const PAINT: Paint = Paint {
    trim: WHITE,
    shade: SHADE,
    shutter: WHITE,
};

/// The porch at the front.
fn front(s: &mut Scene) {
    let soffit = 57.1;
    for [u, v] in ROUND {
        house::doric(s, &PAINT, &SITE, [u, v], [PORCH, soffit], 0.27);
    }
    for [u, v] in SQUARE {
        house::pillar(s, &PAINT, &SITE, [u, v], [PORCH, soffit], 0.2);
    }
    // The foundation, with grates of iron.
    let [[a0, b0, a1, _], [c0, d0, c1, _]] = DECKS;
    for (f, [a, b]) in [
        (SITE.facing(b0 + 0.06), [a0 + 0.06, c0 + 0.06]),
        (SITE.facing(b0 + 0.06), [c1 - 0.06, a1 - 0.06]),
        (SITE.left(a0 + 0.06), [-1.5, -b0 - 0.06]),
        (SITE.right(a1 - 0.06), [b0 + 0.06, 1.5]),
        (SITE.left(c0 + 0.06), [-b0, -d0 - 0.06]),
        (SITE.right(c1 - 0.06), [d0 + 0.06, b0]),
    ] {
        slab(s, STUCCO, f, [a, b], [FOOT, PORCH - 0.16], [-0.2, 0.0]);
        slab(s, DECK, f, [a, b], [PORCH - 0.24, PORCH - 0.165], [0.0, 0.03]);
        if b - a > 3.0 {
            let c = (a + b) / 2.0;
            slab(
                s,
                C(0x2a2d2e),
                f,
                [c - 0.3, c + 0.3],
                [PORCH - 0.85, PORCH - 0.6],
                [0.0, 0.012],
            );
            for i in 0..12 {
                slab(
                    s,
                    WHITE,
                    f,
                    [c - 0.3 + 0.052 * i as f32, c - 0.278 + 0.052 * i as f32],
                    [PORCH - 0.85, PORCH - 0.6],
                    [0.0, 0.022],
                );
            }
        }
    }
    // The pedestals: high ones under the columns, and low ones before them with an urn on each.
    for u in [4.2, 7.8] {
        cube_on(s, WHITE, [u - 0.4, -4.12, u + 0.4, -3.3], [FOOT, PORCH - 0.01]);
        cube_on(s, WHITE, [u - 0.36, -4.08, u + 0.36, -3.36], [PORCH, PORCH + 0.03]);
        cube_on(s, WHITE, [u - 0.36, -5.42, u + 0.36, -4.14], [FOOT, 53.66]);
        cube_on(s, DECK, [u - 0.42, -5.48, u + 0.42, -4.14], [53.66, 53.76]);
        house::urn(s, WHITE, SITE.p3(u, 53.76, -4.85), 0.52);
    }
    for u in [FLIGHT[0] - 0.02, FLIGHT[1] + 0.02] {
        outdoors_rail(s, u, DOWN);
    }
    // Two entablatures of one kind, with blocks in pairs below the cornice; that of the middle part is higher.
    let mid = [ROUND[0][0] - 0.33, ROUND[1][0] + 0.33];
    let parts: [(Face, [f32; 2], f32); 7] = [
        (SITE.facing(-2.48), [-0.62, mid[0]], 0.0),
        (SITE.facing(-2.48), [mid[1], 12.17], 0.0),
        (SITE.left(-0.62), [-1.5, 2.48], 0.0),
        (SITE.right(12.17), [-2.48, 1.5], 0.0),
        (SITE.facing(-4.04), mid, 0.12),
        (SITE.left(mid[0]), [1.93, 4.04], 0.12),
        (SITE.right(mid[1]), [-4.04, -1.93], 0.12),
    ];
    for (f, [a, b], up) in parts {
        slab(s, WHITE, f, [a, b], [soffit, soffit + 0.42 + up], [-0.52, 0.0]);
        slab(s, WHITE, f, [a, b], [soffit + 0.16, soffit + 0.2], [0.0, 0.025]);
        slab(
            s,
            WHITE,
            f,
            [a, b],
            [soffit + 0.42 + up, soffit + 0.72 + up],
            [-0.52, 0.02],
        );
        slab(
            s,
            WHITE,
            f,
            [a, b],
            [soffit + 0.72 + up, soffit + 0.8 + up],
            [-0.52, 0.3],
        );
        slab(
            s,
            WHITE,
            f,
            [a, b],
            [soffit + 0.8 + up, soffit + 0.86 + up],
            [-0.52, 0.34],
        );
        let count = ((b - a) / 0.62).round().max(1.0) as usize;
        for i in 0..=count {
            let u = a + 0.09 + (b - a - 0.18) * i as f32 / count as f32;
            slab(
                s,
                WHITE,
                f,
                [u - 0.06, u + 0.06],
                [soffit + 0.46 + up, soffit + 0.72 + up],
                [0.0, 0.09],
            );
            slab(
                s,
                WHITE,
                f,
                [u - 0.045, u + 0.045],
                [soffit + 0.36 + up, soffit + 0.46 + up],
                [0.0, 0.05],
            );
        }
    }
    for [a, b, c, d] in [[-0.5, -2.3, 12.05, 1.5], [mid[0] + 0.1, -3.9, mid[1] - 0.1, -2.3]] {
        SITE.level(s, C(0xcfd8d6), &[[a, b], [c, b], [c, d], [a, d]], soffit + 0.3, false);
    }
    for line in rails() {
        house::balusters(s, WHITE, &SITE, &line, PORCH);
    }
}

/// A black rail of iron down a flight, at `u`.
fn outdoors_rail(s: &mut Scene, u: f32, [head, foot]: [f32; 2]) {
    let low = map::ground(at(u, foot)) + 0.03;
    beam(
        s,
        BLACK,
        SITE.p3(u, PORCH + 0.88, head),
        SITE.p3(u, low + 0.95, foot + (head - foot) * 0.06),
        [0.045, 0.03],
    );
    for t in [0.03f32, 0.5, 0.94] {
        let (v, y) = (head + (foot - head) * t, PORCH + (low - PORCH) * t);
        beam(
            s,
            BLACK,
            SITE.p3(u, y - 0.1, v),
            SITE.p3(u, y + 0.9, v + 0.0001),
            [0.03, 0.03],
        );
    }
}

/// The porch at the back, on posts, with a low roof.
fn rear(s: &mut Scene) {
    let [u0, v0, u1, v1] = REAR;
    for (f, [a, b]) in [
        (SITE.behind(v1 - 0.06), [-u1 + 0.06, -u0 - 0.06]),
        (SITE.left(u0 + 0.06), [-v1 + 0.06, -v0]),
        (SITE.right(u1 - 0.06), [v0, v1 - 0.06]),
    ] {
        slab(s, STUCCO, f, [a, b], [FOOT, PORCH - 0.16], [-0.2, 0.0]);
        slab(s, WHITE, f, [a, b], [56.95, 57.3], [-0.16, 0.0]);
        slab(s, WHITE, f, [a - 0.1, b + 0.1], [57.22, 57.32], [-0.16, 0.12]);
    }
    for [u, v] in POSTS {
        cube_on(s, WHITE, [u - 0.07, v - 0.07, u + 0.07, v + 0.07], [PORCH, 56.95]);
    }
    SITE.level(
        s,
        C(0xcfd8d6),
        &[
            [u0 + 0.1, v0],
            [u1 - 0.1, v0],
            [u1 - 0.1, v1 - 0.1],
            [u0 + 0.1, v1 - 0.1],
        ],
        57.1,
        false,
    );
    for line in behind() {
        house::balusters(s, WHITE, &SITE, &line, PORCH);
    }
    for u in [BACK[0] - 0.02, BACK[1] + 0.02] {
        outdoors_rail(s, u, LOW);
    }
}

/// The spandrels and the casings of what is arched: the way between the halls, and the windows of the south side.
fn arches(s: &mut Scene) {
    let count = 14;
    let half_round = |[a, b]: [f32; 2], crown: f32, rise: f32| {
        let (mid, half) = ((a + b) / 2.0, (b - a) / 2.0);
        move |r: f32, i: usize| {
            let t = std::f32::consts::PI * i as f32 / count as f32;
            [mid - half * r * t.cos(), crown - rise + rise * r * t.sin()]
        }
    };
    let hall = half_round([ARCH[1], ARCH[0]], FLOOR + 3.2, 0.95);
    for i in 0..count {
        let (p, q) = (hall(0.985, i), hall(0.985, i + 1));
        for (f, turn) in [(SITE.facing(13.3 - THIN), 1.0f32), (SITE.behind(13.3), -1.0)] {
            poly(
                s,
                HALL.wall,
                f,
                &[p, q, [q[0], FLOOR + 3.29], [p[0], FLOOR + 3.29]].map(|[u, y]| [u * turn, y]),
                0.028,
            );
            let (c, d) = (hall(1.09, i), hall(1.09, i + 1));
            poly(s, WHITE, f, &[p, q, d, c].map(|[u, y]| [u * turn, y]), 0.05);
            if i == 0 {
                for u in [ARCH[1] - 0.025, ARCH[0] + 0.025] {
                    slab(
                        s,
                        HALL.wall,
                        f,
                        [u * turn - 0.05, u * turn + 0.05],
                        [FLOOR + 2.25, FLOOR + 3.29],
                        [0.0, 0.028],
                    );
                }
            }
        }
        sheet3(
            s,
            WHITE,
            &[
                SITE.p3(p[0], p[1], 13.14),
                SITE.p3(q[0], q[1], 13.14),
                SITE.p3(q[0], q[1], 13.34),
                SITE.p3(p[0], p[1], 13.34),
            ],
            SITE.p3(6.0, FLOOR + 1.0, 13.24),
        );
    }
    let (out, back) = (SITE.right(HOUSE[2]), SITE.left(HOUSE[2] - 0.35));
    for (ends, inner) in [([3.6, 4.8], SITTING.wall), ([7.8, 9.0], STUDY.wall)] {
        let arch = half_round(ends, FLOOR + ARCHED[1], 0.6);
        for i in 0..count {
            let (p, q) = (arch(0.97, i), arch(0.97, i + 1));
            let (c, d) = (arch(1.22, i), arch(1.22, i + 1));
            let high = FLOOR + ARCHED[1] + 0.09;
            for (f, turn, ink, by) in [(out, 1.0f32, STUCCO, 0.028), (back, -1.0, inner, 0.028)] {
                let m = |c: [[f32; 2]; 4]| c.map(|[v, y]| [v * turn, y]);
                poly(s, ink, f, &m([p, q, [q[0], high], [p[0], high]]), by);
                poly(s, WHITE, f, &m([p, q, d, c]), by + 0.016);
                if i == 0 {
                    for v in [ends[0] - 0.025, ends[1] + 0.025] {
                        slab(
                            s,
                            ink,
                            f,
                            [v * turn - 0.05, v * turn + 0.05],
                            [FLOOR + 2.55, high],
                            [0.0, by],
                        );
                    }
                }
            }
            sheet3(
                s,
                WHITE,
                &[
                    SITE.p3(12.08, p[1], p[0]),
                    SITE.p3(12.08, q[1], q[0]),
                    SITE.p3(12.47, q[1], q[0]),
                    SITE.p3(12.47, p[1], p[0]),
                ],
                SITE.p3(12.3, FLOOR + 1.0, (ends[0] + ends[1]) / 2.0),
            );
        }
        for v in [ends[0] - 0.09, ends[1] + 0.09] {
            slab(
                s,
                WHITE,
                out,
                [v - 0.07, v + 0.07],
                [FLOOR + ARCHED[0], FLOOR + 2.55],
                [-0.01, 0.045],
            );
        }
        slab(
            s,
            WHITE,
            out,
            [ends[0] - 0.2, ends[1] + 0.2],
            [FLOOR + ARCHED[0] - 0.12, FLOOR + ARCHED[0]],
            [-0.01, 0.09],
        );
    }
}
