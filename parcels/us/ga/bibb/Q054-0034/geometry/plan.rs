//! The walls and floors. Places are `[u, v]`, and heights over the floor.

use super::{
    runs::{
        Fill::{self, Glass, Open, Shut},
        Hole, Kind, Leaf, Run, Side, member, spans,
    },
    *,
};

const OUT: Side = Side {
    wall: BOARD,
    trim: TRIM,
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
const LIVING: Side = room(PLASTER);
const DINING: Side = room(C(0xcfc39d));
const COOK: Side = room(C(0xcdc7b2));
const HALL: Side = room(C(0xd6cfba));
const BATH: Side = room(TILE);
const OLD_BATH: Side = room(C(0xd0bfa4));
const BEDS: [Side; 4] = [
    room(C(0xbfc7b2)),
    room(C(0xc9c1a2)),
    room(C(0xb7c2c6)),
    room(C(0xd3c6b2)),
];

/// A wall whose front goes from `a` to `b`, from left to right as seen from in front of it, with its thickness behind that
/// line. Its openings are given by where they are along `u` or `v`.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    thick: f32,
    sides: [Side; 2],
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
    let foot = if sides[0].floor.is_some() && sides[1].floor.is_some() {
        FLOOR - 0.1
    } else {
        FLOOR - 0.45
    };
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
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

/// The same with a line for its top: places along `v`, under a roof.
fn under(run: Run, from: f32, places: &[f32], roof: fn(f32) -> f32) -> Run {
    Run {
        crown: places.iter().map(|&v| [(v - from).abs(), roof(v) - 0.17]).collect(),
        ..run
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
fn door(id: &'static str, label: &'static str, leaf: Leaf) -> Fill {
    Fill::Door(Leaf { id, label, ..leaf })
}

const WAY: [f32; 2] = [0.0, 2.05];
const PANE: [f32; 2] = [0.05, 2.16];
const T: f32 = 0.15;
const CLOSET: [f32; 2] = [0.02, 2.1];
const GLAZED: Leaf = Leaf {
    mat: Mat::Bark,
    panes: 1,
    ..LEAF
};

fn outer() -> Vec<Run> {
    let (living, porch, back) = (front_roof(-6.0) - 0.19, front_roof(-4.4) - 0.19, back_roof(8.1) - 0.17);
    vec![
        // The living room. Its front windows are a band under the eaves.
        wall(
            [3.42, -6.0],
            [9.6, -6.0],
            T,
            [OUT, LIVING],
            living,
            &std::array::from_fn::<_, 5, _>(|i| {
                ([3.62 + 1.17 * i as f32, 4.7 + 1.17 * i as f32], [1.5, 2.1], Glass(1))
            }),
        ),
        under(
            wall(
                [9.6, -6.0],
                [9.6, -1.65],
                T,
                [OUT, LIVING],
                living,
                &[([-3.62, -2.72], PANE, Glass(1)), ([-2.68, -1.82], PANE, Glass(1))],
            ),
            -6.0,
            &[-6.0, -3.1, -1.65],
            front_roof,
        ),
        wall(
            [9.6, -1.65],
            [4.3, -1.65],
            T,
            [OUT, LIVING],
            front_roof(-1.65) - 0.19,
            &[
                ([9.42, 8.0], PANE, Glass(1)),
                (
                    [7.9, 6.14],
                    WAY,
                    Fill::Pair(
                        Leaf {
                            id: "joe_terrace",
                            label: "Terrace doors",
                            ..GLAZED
                        },
                        "joe_terrace_two",
                    ),
                ),
                ([6.04, 4.5], PANE, Glass(1)),
            ],
        ),
        // The dining room's glass, and the door at its end.
        wall(
            [4.3, -1.65],
            [4.3, 2.0],
            T,
            [OUT, DINING],
            42.0,
            &[
                ([-1.45, -0.28], PANE, Glass(1)),
                ([-0.2, 0.95], PANE, Glass(1)),
                ([1.03, 1.93], WAY, door("joe_dining", "Terrace door", GLAZED)),
            ],
        ),
        // The porch: the kitchen's wall, the front door and the light beside it.
        wall(
            [-5.8, -4.4],
            [2.6, -4.4],
            T,
            [OUT, COOK],
            porch,
            &[
                ([-3.4, -2.3], [1.5, 2.0], Glass(1)),
                ([-1.9, -0.8], [1.5, 2.0], Glass(1)),
                ([-0.4, 0.7], [1.5, 2.0], Glass(1)),
                (
                    [1.42, 2.36],
                    WAY,
                    door(
                        "joe_front",
                        "Front door",
                        Leaf {
                            mat: Mat::Pine,
                            left: true,
                            ..LEAF
                        },
                    ),
                ),
                ([2.37, 2.59], [0.1, 2.05], Glass(1)),
            ],
        ),
        // The lockers by the carport, the back of the kitchen, and its door to the covered walk.
        wall(
            [-5.8, -1.65],
            [-5.8, -4.4],
            T,
            [OUT, COOK],
            front_roof(-4.4) - 0.19,
            &[([-1.95, -2.95], CLOSET, Shut(2)), ([-3.1, -4.1], CLOSET, Shut(2))],
        ),
        wall(
            [-1.0, -1.65],
            [-5.8, -1.65],
            T,
            [OUT, COOK],
            front_roof(-1.65) - 0.19,
            &[],
        ),
        wall(
            [-1.0, 2.0],
            [-1.0, -1.65],
            T,
            [OUT, COOK],
            42.0,
            &[(
                [-0.5, -1.4],
                WAY,
                door(
                    "joe_kitchen",
                    "Kitchen door",
                    Leaf {
                        panes: 4,
                        left: true,
                        ..LEAF
                    },
                ),
            )],
        ),
        // The bedrooms' wing.
        wall(
            [-9.1, 2.0],
            [-1.0, 2.0],
            T,
            [OUT, HALL],
            back_roof(2.0) - 0.19,
            &[
                ([-8.4, -7.7], [1.4, 2.0], Glass(1)),
                ([-6.6, -5.9], [1.4, 2.0], Glass(1)),
            ],
        ),
        wall(
            [4.3, 2.0],
            [7.2, 2.0],
            T,
            [OUT, OLD_BATH],
            back_roof(2.0) - 0.19,
            &[([5.45, 6.35], [0.95, 2.05], Glass(1))],
        ),
        under(
            wall(
                [7.2, 2.0],
                [7.2, 8.1],
                T,
                [OUT, BEDS[0]],
                back,
                &[([2.7, 3.7], [1.4, 2.0], Glass(1)), ([5.0, 6.4], [0.9, 2.1], Glass(2))],
            ),
            2.0,
            &[2.0, 5.2, 8.1],
            back_roof,
        ),
        wall(
            [7.2, 8.1],
            [-9.1, 8.1],
            T,
            [OUT, BEDS[1]],
            back,
            &[
                ([6.9, 5.3], [0.9, 2.1], Glass(2)),
                ([4.85, 3.92], WAY, door("joe_bed_one", "Garden door", GLAZED)),
                ([3.35, 2.42], WAY, door("joe_bed_two", "Garden door", GLAZED)),
                ([2.3, -0.35], [0.7, 2.1], Glass(3)),
                ([-0.95, -2.1], [0.7, 2.1], Glass(2)),
                ([-3.05, -3.98], WAY, door("joe_bed_three", "Garden door", GLAZED)),
                ([-5.8, -7.1], PANE, Glass(1)),
                ([-7.32, -8.25], WAY, door("joe_bed_four", "Garden door", GLAZED)),
            ],
        ),
        under(
            wall([-9.1, 8.1], [-9.1, 2.0], T, [OUT, BEDS[3]], back, &[]),
            8.1,
            &[8.1, 5.2, 2.0],
            back_roof,
        ),
    ]
}

fn inner() -> Vec<Run> {
    let thin = 0.1;
    let shut = |ends: [f32; 2], n: usize| (ends, CLOSET, Shut(n));
    let bed = back_roof(4.65) - 0.17;
    let rise = |r: Run, from: f32| {
        under(
            r,
            from,
            if from > 6.0 {
                &[7.95, 5.2, 4.75]
            } else {
                &[4.75, 5.2, 7.95]
            },
            back_roof,
        )
    };
    vec![
        // Between the kitchen and the dining room, with the swinging door.
        wall(
            [1.3, 1.95],
            [1.3, -4.25],
            thin,
            [COOK, DINING],
            42.0,
            &[(
                [-0.45, -1.4],
                WAY,
                door(
                    "joe_swing",
                    "Kitchen",
                    Leaf {
                        open: true,
                        back: false,
                        ..LEAF
                    },
                ),
            )],
        ),
        // The old locker room, now a pantry, and the space behind the lockers.
        wall([-4.95, -1.8], [-4.95, -4.25], thin, [COOK, COOK], 42.0, &[]),
        // The front wall of the hall, behind the kitchen and the dining room.
        wall(
            [-1.0, 2.0],
            [4.3, 2.0],
            T,
            [DINING, HALL],
            42.15,
            &[([-0.4, 0.55], WAY, Open), ([1.5, 2.42], WAY, Open)],
        ),
        // The hall and the bedrooms.
        wall(
            [-9.0, 4.65],
            [-7.15, 4.65],
            thin,
            [BATH, BEDS[3]],
            bed,
            &[([-8.86, -7.94], WAY, Open)],
        ),
        wall(
            [-7.15, 4.65],
            [4.66, 4.65],
            thin,
            [HALL, BEDS[1]],
            bed,
            &[
                ([-5.97, -5.03], WAY, Open),
                ([-3.92, -3.0], WAY, Open),
                ([-0.42, 0.5], WAY, Open),
                ([3.74, 4.62], WAY, Open),
            ],
        ),
        wall(
            [4.66, 4.65],
            [7.1, 4.65],
            thin,
            [OLD_BATH, BEDS[0]],
            bed,
            &[([6.1, 7.0], WAY, Open)],
        ),
        wall([4.56, 2.1], [4.56, 4.7], thin, [OLD_BATH, HALL], 42.3, &[]),
        wall([-7.2, 2.1], [-7.2, 4.7], thin, [BATH, BATH], 42.3, &[]),
        wall(
            [-7.1, 3.62],
            [-4.35, 3.62],
            thin,
            [BATH, HALL],
            42.3,
            &[([-5.75, -4.85], WAY, Open)],
        ),
        wall(
            [-6.15, 4.65],
            [-6.15, 3.7],
            thin,
            [HALL, HALL],
            42.3,
            &[([4.58, 3.8], CLOSET, Shut(1))],
        ),
        wall([-4.35, 2.1], [-4.35, 3.72], thin, [HALL, BATH], 42.3, &[]),
        // Between the bedrooms, and the fronts of their cupboards.
        rise(
            wall(
                [-4.35, 7.99],
                [-4.35, 4.7],
                thin,
                [BEDS[3], BEDS[2]],
                back_roof(8.1) - 0.17,
                &[],
            ),
            7.99,
        ),
        rise(
            wall(
                [-0.55, 7.99],
                [-0.55, 4.7],
                thin,
                [BEDS[2], BEDS[1]],
                back_roof(8.1) - 0.17,
                &[],
            ),
            7.99,
        ),
        rise(
            wall(
                [3.6, 7.99],
                [3.6, 4.7],
                thin,
                [BEDS[1], BEDS[0]],
                back_roof(8.1) - 0.17,
                &[],
            ),
            7.99,
        ),
        // The cupboards are as high as a door.
        low(wall(
            [-4.86, 7.94],
            [-4.86, 4.76],
            0.06,
            [BEDS[3], BEDS[3]],
            0.0,
            &[shut([5.8, 6.82], 2), shut([6.86, 7.88], 2)],
        )),
        low(wall(
            [-1.17, 7.94],
            [-1.17, 4.76],
            0.06,
            [BEDS[2], BEDS[2]],
            0.0,
            &[shut([4.8, 5.8], 2), shut([6.86, 7.88], 2)],
        )),
        low(wall(
            [3.0, 7.1],
            [3.0, 4.76],
            0.06,
            [BEDS[1], BEDS[1]],
            0.0,
            &[shut([4.8, 5.92], 2), shut([5.96, 7.06], 2)],
        )),
        // The long cupboard in the hall.
        low(wall(
            [-1.35, 2.62],
            [-4.3, 2.62],
            0.06,
            [HALL, HALL],
            0.0,
            &[shut([-1.4, -2.34], 2), shut([-2.38, -3.3], 2), shut([-3.34, -4.26], 2)],
        )),
    ]
}

/// The front of a cupboard.
fn low(run: Run) -> Run {
    Run {
        high: FLOOR + 2.16,
        ..run
    }
}

/// The top of each cupboard, over its front.
const LIDS: [[f32; 4]; 4] = [
    [-4.8, 4.76, -4.36, 7.94],
    [-1.11, 4.76, -0.56, 7.94],
    [3.06, 4.76, 3.59, 7.1],
    [-4.35, 2.16, -1.35, 2.62],
];

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// The slab of painted brick with the hearth and the box for wood.
pub const CHIMNEY: [f32; 4] = [2.6, -6.02, 3.42, -3.95];

/// The posts under the eaves of the porch, the carport and the covered walk.
pub const POSTS: [[f32; 2]; 9] = [
    [-9.6, -6.0],
    [-9.6, -4.4],
    [-9.6, -1.65],
    [-9.6, 0.0],
    [-5.8, -6.0],
    [-2.6, -6.0],
    [0.2, -6.0],
    [-5.8, 0.0],
    [-2.5, 0.0],
];

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(r), y, 0.4, mat, Mat::Concrete);
    // Brick in the foyer and the dining room, carpet in the living room and the bedrooms, boards in the kitchen.
    floor(m, [1.25, -4.38, 4.28, 2.05], FLOOR, Mat::RedPaver);
    floor(m, [2.62, -5.98, 4.28, -4.38], FLOOR, Mat::RedPaver);
    floor(m, [4.28, -5.98, 9.58, -1.67], FLOOR, Mat::Buff);
    floor(m, [-5.78, -4.38, 1.25, -1.67], FLOOR, Mat::OakFloor);
    floor(m, [-0.98, -1.67, 1.25, 2.05], FLOOR, Mat::OakFloor);
    floor(m, [-9.08, 2.05, 7.18, 8.08], FLOOR, Mat::Buff);
    // The porch, the carport and the covered walk.
    floor(m, [-5.8, -6.1, 2.6, -4.38], PORCH, Mat::RedPaver);
    floor(m, [0.2, -6.55, 2.58, -6.1], 39.3, Mat::RedPaver);
    floor(m, [-9.7, -6.1, -5.8, 0.1], PORCH, Mat::Concrete);
    floor(m, [-5.8, -1.67, -0.98, 0.1], PORCH, Mat::Concrete);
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
    for r in LIDS {
        cube_on(s, WHITE, r, [FLOOR + 2.125, FLOOR + 2.18]);
    }
    cube_on(s, WHITE, [3.006, 7.105, 3.595, 7.16], [FLOOR, FLOOR + 2.16]);
    cube_on(s, WHITE, [-1.345, 2.155, -1.28, 2.61], [FLOOR, FLOOR + 2.16]);
    for [u, v] in POSTS {
        cube_on(
            s,
            TRIM,
            [u - 0.05, v - 0.05, u + 0.05, v + 0.05],
            [
                PORCH - 0.35,
                if v < -1.0 && v > -5.0 {
                    front_roof(v) - 0.2
                } else {
                    front_roof(v) - 0.24
                },
            ],
        );
    }
    chimney(s);
    slats(s);
    porch(s);
}

/// How high a wall reaches along its front.
fn top(run: &Run, u: f32) -> f32 {
    run.crown.windows(2).find(|w| u <= w[1][0]).map_or(run.high, |w| {
        w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
    })
}

/// The lower edges of the redwood boards.
fn siding(s: &mut Scene, run: &Run) {
    let (f, long) = (run.front(), run.length());
    let crest = run.crown.iter().map(|p| p[1]).fold(run.high, f32::max);
    let mut y = FLOOR - 0.3;
    while y < crest - 0.04 {
        let places: Vec<f32> = (0..=60)
            .map(|k| long * k as f32 / 60.0)
            .filter(|&u| y + 0.03 < top(run, u).max(run.high))
            .collect();
        if let (Some(a), Some(b)) = (places.first(), places.last()) {
            for [a, b] in spans(
                [a.max(0.01), b.min(long - 0.01)],
                run.holes
                    .iter()
                    .filter(|h| h.y[0] - 0.08 < y && h.y[1] + 0.1 > y)
                    .map(|h| [h.at[0] - 0.1, h.at[1] + 0.1]),
            ) {
                slab(s, C(0x33261f), f, [a, b], [y, y + 0.022], [-0.01, 0.014]);
            }
        }
        y += 0.19;
    }
    // Glass from the floor has a rail across it at the height of a sill in the bedrooms' doors only; the large panes have none.
    for h in run
        .holes
        .iter()
        .filter(|h| matches!(h.fill, Glass(1)) && h.y[1] - h.y[0] > 2.0)
    {
        member(
            s,
            f,
            [h.at[0] + 0.056, h.at[1] - 0.056],
            [h.y[0] + 0.056, h.y[0] + 0.13],
            -run.thick[0],
            0.03,
            [TRIM, TRIM],
        );
    }
}

fn chimney(s: &mut Scene) {
    let [u0, v0, u1, v1] = CHIMNEY;
    // The low part before the hearth, with the box for wood, and the shaft over it.
    let (stack, shaft) = ([-4.62, -3.4], [u0 + 0.02, u1 - 0.02]);
    let hearth = [-5.3, -4.1];
    let inner = 42.7;
    // Solid but for the fire's place, which is open to the living room.
    cube_on(s, BRICK, [u0, v0, u1, hearth[0]], [39.2, front_roof(-5.3) - 0.2]);
    cube_on(s, BRICK, [u0, hearth[1], u1, v1], [39.2, inner]);
    cube_on(s, BRICK, [u0, hearth[0], u0 + 0.2, hearth[1]], [39.2, inner - 0.2]);
    cube_on(s, BRICK, [u0 + 0.2, hearth[0], u1, hearth[1]], [39.2, FLOOR + 0.42]);
    cube_on(
        s,
        BRICK,
        [u0 + 0.2, hearth[0], u1, hearth[1]],
        [FLOOR + 1.12, inner - 0.2],
    );
    cube_on(s, WHITE, [shaft[0], stack[0], shaft[1], stack[1]], [42.72, 43.82]);
    cube_on(
        s,
        C(0x8b8a86),
        [shaft[0] + 0.12, stack[0] + 0.12, shaft[1] - 0.12, stack[1] - 0.12],
        [43.8, 43.86],
    );
    // The joints of the bricks.
    let line = C(0xa7966f);
    for (f, a, b, low, high, gap) in [
        (SITE.right(u1), v0 + 0.1, v1 - 0.01, FLOOR, 42.2, true),
        (SITE.behind(v1), -u1 + 0.01, -u0 - 0.01, FLOOR, FLAT, false),
        (SITE.left(u0), 4.42, 6.0, PORCH, 41.9, false),
        (SITE.facing(v0), u0 + 0.01, u1 - 0.01, 39.4, 41.9, false),
        (SITE.left(u0), 3.96, 4.24, FLOOR, FLAT, false),
    ] {
        let mut y = low + 0.075;
        while y < high - 0.03 {
            let open = gap && y > FLOOR + 0.4 && y < FLOOR + 1.14;
            for [p, q] in spans([a, b], open.then_some([hearth[0] - 0.01, hearth[1] + 0.01]).into_iter()) {
                slab(s, line, f, [p, q], [y, y + 0.009], [-0.01, 0.004]);
            }
            y += 0.075;
        }
    }
    // The metal shelf, the soot, the grate with logs, and the two doors of the box for wood.
    let f = SITE.right(u1);
    slab(
        s,
        BLACK,
        f,
        [hearth[0] - 0.15, hearth[1] + 0.1],
        [FLOOR + 1.2, FLOOR + 1.225],
        [0.0, 0.2],
    );
    let back = SITE.right(u0 + 0.2);
    slab(
        s,
        C(0x1b1816),
        back,
        [hearth[0], hearth[1]],
        [FLOOR + 0.42, FLOOR + 1.12],
        [0.0, 0.012],
    );
    for (d, y) in [(0.16, 0.5), (0.3, 0.5), (0.23, 0.6)] {
        slab(
            s,
            C(0x5d4430),
            back,
            [hearth[0] + 0.25, hearth[1] - 0.25],
            [FLOOR + y - 0.045, FLOOR + y + 0.045],
            [d - 0.045, d + 0.045],
        );
    }
    slab(s, WOOD, f, [-5.88, -5.42], [FLOOR + 0.35, FLOOR + 1.05], [0.0, 0.03]);
    slab(
        s,
        M(Mat::Gold),
        f,
        [-5.5, -5.47],
        [FLOOR + 0.68, FLOOR + 0.74],
        [0.02, 0.055],
    );
    let porch = SITE.left(u0);
    slab(s, WOOD, porch, [5.3, 5.8], [FLOOR + 0.3, FLOOR + 1.0], [0.0, 0.03]);
    slab(
        s,
        M(Mat::Gold),
        porch,
        [5.36, 5.39],
        [FLOOR + 0.62, FLOOR + 0.68],
        [0.02, 0.055],
    );
}

/// The upright slats that close the carport's end.
fn slats(s: &mut Scene) {
    let count = 56;
    for i in 0..=count {
        let v = -5.94 + 5.88 * i as f32 / count as f32;
        cube_on(
            s,
            C(0x5a4537),
            [-9.63, v - 0.02, -9.57, v + 0.02],
            [PORCH + 0.12, front_roof(v) - 0.24],
        );
    }
    for y in [PORCH + 0.08, PORCH + 1.1, 41.95] {
        cube_on(s, TRIM, [-9.57, -5.95, -9.52, -0.05], [y, y + 0.09]);
    }
}

/// The lamp by the front door and the bell.
fn porch(s: &mut Scene) {
    let f = SITE.facing(-4.4);
    slab(s, BLACK, f, [1.16, 1.24], [FLOOR + 1.62, FLOOR + 1.84], [0.0, 0.05]);
    slab(
        s,
        M(Mat::LitGlass),
        f,
        [1.13, 1.27],
        [FLOOR + 1.66, FLOOR + 1.8],
        [0.05, 0.16],
    );
    slab(
        s,
        M(Mat::Gold),
        f,
        [1.19, 1.22],
        [FLOOR + 1.1, FLOOR + 1.14],
        [0.0, 0.02],
    );
}
