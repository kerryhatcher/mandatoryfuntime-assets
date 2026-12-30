//! The walls of the house, the addition and the storage room, with their doors and windows, and the panels that cover them.
//! Places are `[u, v]`.

use super::{
    runs::{
        Fill::{self, Glass, Open, Shut},
        Hole, Kind, Leaf, Run, Side, member, spans,
    },
    *,
};

const OUT: Side = Side {
    wall: GREY,
    trim: WHITE,
    kind: Kind::Plain,
    floor: None,
};
const LAP: Side = Side {
    wall: C(0xc4c4ba),
    ..OUT
};

fn room(wall: Ink) -> Side {
    Side {
        wall,
        trim: PALE,
        kind: Kind::Plain,
        floor: Some(FLOOR),
    }
}

/// A wall between two places, the left and the right end of its front, `thick` in all. Its openings are given by where
/// they are along `u` or `v`.
fn wall(a: [f32; 2], b: [f32; 2], thick: f32, sides: [Side; 2], holes: &[([f32; 2], [f32; 2], Fill)]) -> Run {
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
    let foot = if sides[0].floor.is_some() { FLOOR - 0.1 } else { FOOT };
    Run {
        a: SITE.at(a[0], a[1]),
        b: SITE.at(b[0], b[1]),
        sides,
        thick: [thick / 2.0; 2],
        foot,
        high: SOFFIT,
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
const DOOR: [f32; 2] = [0.0, 2.05];
/// The picture windows, and the casements.
const PICTURE: [f32; 2] = [0.9, 2.24];
const CASEMENT: [f32; 2] = [1.22, 2.26];
const CLOSET: [f32; 2] = [0.02, 2.05];

/// Between the front rooms and the hall, and between the hall and the back rooms.
const NEAR: f32 = 3.40;
const FAR: f32 = 4.40;
/// The far end of the living room, and that of the kitchen.
const LIVING: f32 = 5.28;
const KITCHEN: f32 = 4.26;
const BATH: f32 = 6.06;
const GUEST: f32 = 7.25;
/// The addition's ceiling is lower.
const LOW: f32 = FLOOR + 2.26;

/// The outer walls of the house, and the windows that are drawn with panes of their own.
fn outer() -> Vec<Run> {
    let door = |id, label, leaf: Leaf| Fill::Door(Leaf { id, label, ..leaf });
    let inner = room(WALLS);
    vec![
        wall(
            [0.0, 0.0],
            [9.45, 0.0],
            0.16,
            [OUT, inner],
            &[
                ([1.04, 1.96], DOOR, door("lustron_front", "Front door", LEAF)),
                ([3.02, 5.02], PICTURE, Glass(1)),
                ([7.08, 8.05], CASEMENT, Glass(1)),
            ],
        ),
        wall(
            [9.45, 0.0],
            [9.45, 7.01],
            0.16,
            [OUT, inner],
            &[([1.22, 2.19], CASEMENT, Glass(1)), ([4.96, 5.93], CASEMENT, Glass(1))],
        ),
        wall(
            [9.45, 7.01],
            [0.0, 7.01],
            0.16,
            [OUT, inner],
            &[
                ([7.32, 8.78], CASEMENT, Glass(1)),
                ([4.95, 5.45], [1.3, 2.2], Glass(1)),
                ([1.2, 2.12], DOOR, door("lustron_kitchen", "Kitchen door", LEAF)),
            ],
        ),
        wall(
            [0.0, 7.01],
            [0.0, 0.0],
            0.16,
            [OUT, inner],
            &[([0.72, 2.72], PICTURE, Glass(1)), ([4.94, 5.91], CASEMENT, Glass(1))],
        ),
    ]
}

fn inner() -> Vec<Run> {
    let (grey, tan, cook) = (room(WALLS), room(TAN), room(C(0xc2c3bd)));
    vec![
        // The living room's back wall, with the ways to the kitchen and the hall.
        wall(
            [0.16, NEAR],
            [LIVING + 0.08, NEAR],
            0.08,
            [grey, cook],
            &[([1.35, 2.3], DOOR, Open), ([KITCHEN + 0.1, LIVING - 0.02], DOOR, Open)],
        ),
        wall([LIVING, NEAR], [LIVING, 0.16], 0.08, [grey, grey], &[]),
        // The hall and what is on either side of it.
        wall(
            [LIVING + 0.08, NEAR],
            [9.29, NEAR],
            0.08,
            [grey, grey],
            &[
                ([5.44, 5.94], CLOSET, Shut(1)),
                ([6.13, 7.09], DOOR, Open),
                ([7.95, 9.2], CLOSET, Shut(2)),
            ],
        ),
        wall(
            [KITCHEN + 0.08, FAR],
            [BATH + 0.04, FAR],
            0.08,
            [grey, tan],
            &[([4.5, 5.42], DOOR, Open)],
        ),
        wall(
            [BATH + 0.04, FAR],
            [9.29, FAR],
            0.08,
            [grey, grey],
            &[([6.2, 7.14], DOOR, Open), ([7.95, 9.2], CLOSET, Shut(2))],
        ),
        wall([KITCHEN, 6.85], [KITCHEN, FAR + 0.04], 0.08, [cook, tan], &[]),
        wall([KITCHEN, FAR + 0.04], [KITCHEN, NEAR + 0.08], 0.08, [cook, grey], &[]),
        wall([BATH, 6.85], [BATH, FAR + 0.08], 0.08, [tan, grey], &[]),
        wall(
            [GUEST, FAR],
            [GUEST, NEAR + 0.08],
            0.08,
            [grey, grey],
            &[([3.58, 4.3], CLOSET, Shut(1))],
        ),
        // The linen closet, in the corner of the bedroom.
        wall([LIVING + 0.08, 2.72], [6.03, 2.72], 0.05, [grey, grey], &[]),
        wall([6.03, 2.72], [6.03, NEAR], 0.05, [grey, grey], &[]),
    ]
}

/// The addition and the storage room, which are of wood.
fn wooden() -> Vec<Run> {
    let door = |id, label, leaf: Leaf| Fill::Door(Leaf { id, label, ..leaf });
    let boards = room(C(0xb9ab8c));
    let ([a0, b0, a1, b1], [s0, t0, s1, t1]) = (ADDITION, STORE);
    let low = |r: Run| Run { high: LOW, ..r };
    let store = |r: Run| Run { high: YARD + 2.12, ..r };
    let bare = Side {
        floor: Some(YARD),
        ..room(C(0x9b8f79))
    };
    let up = YARD - FLOOR;
    vec![
        low(wall(
            [a1, b0],
            [a1, b1],
            0.14,
            [LAP, boards],
            &[([8.3, 9.5], [1.0, 2.0], Glass(2))],
        )),
        low(wall(
            [a1, b1],
            [a0, b1],
            0.14,
            [LAP, boards],
            &[
                (
                    [3.2, 4.14],
                    DOOR,
                    door(
                        "lustron_back",
                        "Back door",
                        Leaf {
                            panes: 3,
                            left: true,
                            ..LEAF
                        },
                    ),
                ),
                ([1.0, 2.2], [1.0, 2.0], Glass(2)),
            ],
        )),
        low(wall(
            [a0, b1],
            [a0, b0],
            0.14,
            [LAP, boards],
            &[([8.3, 9.5], [1.0, 2.0], Glass(2))],
        )),
        store(wall([s0, t0], [s1, t0], 0.12, [LAP, bare], &[])),
        store(wall(
            [s1, t0],
            [s1, t1],
            0.12,
            [LAP, bare],
            &[([15.4, 16.4], [1.2, 1.9], Glass(2))],
        )),
        store(wall([s1, t1], [s0, t1], 0.12, [LAP, bare], &[])),
        store(wall(
            [s0, t1],
            [s0, t0],
            0.12,
            [LAP, bare],
            &[(
                [15.0, 15.98],
                [up, up + 2.0],
                door("lustron_store", "Storage room", LEAF),
            )],
        )),
    ]
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).chain(wooden()).collect()
}

pub fn build(m: &mut Model) {
    m.floor(area([0.03, 0.03, 9.42, 6.98]), FLOOR, 0.2, Mat::Concrete, Mat::Concrete);
    m.floor(
        area([0.03, 6.96, 4.63, 10.87]),
        FLOOR - 0.004,
        0.2,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(area([0.2, 12.05, 7.05, 19.75]), YARD, 0.2, Mat::Concrete, Mat::Concrete);
    for run in runs() {
        run.build(m);
    }
}

pub fn draw(s: &mut Scene) {
    for run in outer() {
        run.draw(s);
        joints(s, &run, 0, [PANEL, PANEL], JOINT, [FOOT, FLOOR]);
        joints(s, &run, 1, [PANEL, 9.0], LINE, [FLOOR, FLOOR]);
        for hole in run.holes.iter().filter(|h| matches!(h.fill, Glass(_))) {
            window(s, &run, hole);
        }
    }
    for run in inner() {
        run.draw(s);
        for i in 0..2 {
            // The kitchen and the bath have square panels, and the other rooms have tall ones.
            let tan = matches!(run.sides[i].wall, C(0xc9b28e));
            let square = tan || matches!(run.sides[i].wall, C(0xc2c3bd));
            joints(
                s,
                &run,
                i,
                [PANEL, if square { PANEL } else { 9.0 }],
                if tan { TAN_LINE } else { LINE },
                [FLOOR, FLOOR],
            );
        }
        for h in run.holes.iter().filter(|h| matches!(h.fill, Open)) {
            pocket(s, &run, h);
        }
    }
    for run in wooden() {
        run.draw(s);
        let (f, long) = (run.front(), run.length());
        let mut y = FLOOR - 0.6;
        while y < run.high - 0.05 {
            for [a, b] in spans(
                [0.0, long],
                run.holes
                    .iter()
                    .filter(|h| h.y[0] - 0.08 < y && h.y[1] + 0.1 > y)
                    .map(|h| [h.at[0] - 0.1, h.at[1] + 0.1]),
            ) {
                slab(s, C(0xaeaea4), f, [a, b], [y, y + 0.016], [-0.01, 0.008]);
            }
            y += 0.2;
        }
    }
    // The strips at the corners of the house.
    for [u, v] in [[0.0, 0.0], [9.45, 0.0], [9.45, 7.01], [0.0, 7.01]] {
        drum(
            s,
            GREY,
            SITE.at(
                u + if u > 1.0 { -0.03 } else { 0.03 },
                v + if v > 1.0 { -0.03 } else { 0.03 },
            )
            .to_array(),
            (FOOT, 0.045),
            (SOFFIT - 0.01, 0.045),
            12,
            0.0,
        );
    }
    floors(s);
}

/// The lines between the panels on one side of a wall: how far apart they are, up from `ground[1]`. They start at `ground[0]`.
fn joints(s: &mut Scene, run: &Run, i: usize, [wide, tall]: [f32; 2], ink: Ink, ground: [f32; 2]) {
    let (f, long) = (if i == 0 { run.front() } else { run.back() }, run.length());
    let edge = if i == 0 && run.sides[0].floor.is_none() {
        0.3
    } else {
        0.09
    };
    let taken: Vec<_> = run
        .holes
        .iter()
        .map(|h| {
            let [a, b] = if i == 0 { h.at } else { [long - h.at[1], long - h.at[0]] };
            let edge = if matches!(h.fill, Glass(_)) { edge } else { 0.09 };
            ([a - edge, b + edge], [h.y[0] - edge, h.y[1] + edge])
        })
        .collect();
    let low = ground[1]
        + if run.sides[i].floor.is_some() {
            0.12
        } else {
            ground[0] - ground[1]
        };
    let count = (long / wide).round().max(1.0);
    for k in 1..count as usize {
        let u = long * k as f32 / count;
        for [a, b] in spans(
            [low, run.high - 0.01],
            taken.iter().filter(|t| u > t.0[0] && u < t.0[1]).map(|t| t.1),
        ) {
            slab(s, ink, f, [u - 0.005, u + 0.005], [a, b], [-0.01, 0.003]);
        }
    }
    let mut y = ground[1] + tall;
    while y < run.high - 0.05 {
        for [a, b] in spans(
            [0.02, long - 0.02],
            taken.iter().filter(|t| y > t.1[0] && y < t.1[1]).map(|t| t.0),
        ) {
            slab(s, ink, f, [a, b], [y - 0.005, y + 0.005], [-0.01, 0.0024]);
        }
        y += tall;
    }
}

/// The white panels round a window, and its panes: a fixed one between two casements of four lights, or casements of three.
fn window(s: &mut Scene, run: &Run, h: &Hole) {
    let (f, [a, b], [low, high]) = (run.front(), h.at, h.y);
    let edge = 0.225;
    let (left, right) = ([a - edge, a - 0.072], [b + 0.072, b + edge]);
    for (u, y) in [
        (left, [low - edge, high + edge - 0.02]),
        (right, [low - edge, high + edge - 0.02]),
        ([a - 0.072, b + 0.072], [low - edge, low - 0.056]),
        ([a - 0.072, b + 0.072], [high + 0.072, high + edge - 0.02]),
    ] {
        slab(s, WHITE, f, u, y, [-0.01, 0.018]);
    }
    slab(
        s,
        WHITE,
        f,
        [a - edge - 0.02, b + edge + 0.02],
        [low - edge - 0.03, low - edge],
        [-0.01, 0.05],
    );
    let inks = [C(0xc9ccca), C(0xc9ccca)];
    let d = -0.08;
    let wide = b - a;
    let (posts, rows): (Vec<f32>, usize) = if wide > 1.8 {
        (vec![0.44, wide - 0.44], 4)
    } else if wide > 1.2 {
        (vec![0.36, wide / 2.0, wide - 0.36], 3)
    } else if wide > 0.7 {
        (vec![wide / 2.0], 3)
    } else {
        (Vec::new(), 3)
    };
    for u in &posts {
        member(
            s,
            f,
            [a + u - 0.03, a + u + 0.03],
            [low + 0.055, high - 0.055],
            d,
            0.034,
            inks,
        );
    }
    let ends: Vec<f32> = [0.0].into_iter().chain(posts).chain([wide]).collect();
    for w in ends.windows(2).filter(|w| w[1] - w[0] < 0.9) {
        for i in 1..rows {
            let y = low + (high - low) * i as f32 / rows as f32;
            member(
                s,
                f,
                [a + w[0] + 0.03, a + w[1] - 0.03],
                [y - 0.014, y + 0.014],
                d,
                0.03,
                inks,
            );
        }
    }
    // Blinds, partly let down.
    let foot = if wide > 1.8 { low + 0.3 } else { low + 0.55 };
    let mut y = high - 0.09;
    while y > foot {
        slab(
            s,
            C(0xb9b5a6),
            f,
            [a + 0.06, b - 0.06],
            [y, y + 0.01],
            [d - 0.066, d - 0.042],
        );
        y -= 0.05;
    }
}

/// The edge of a sliding door that stands in its pocket, and the track over it.
fn pocket(s: &mut Scene, run: &Run, h: &Hole) {
    let f = run.front();
    let d = -run.thick[0];
    slab(
        s,
        WALLS,
        f,
        [h.at[0] - 0.02, h.at[0] + 0.035],
        [h.y[0] + 0.02, h.y[1] - 0.03],
        [d - 0.014, d + 0.014],
    );
    slab(
        s,
        M(Mat::Metal),
        f,
        [h.at[0] + 0.004, h.at[1] - 0.004],
        [h.y[1] - 0.028, h.y[1] - 0.004],
        [d - 0.02, d + 0.02],
    );
}

/// Carpet in the front rooms, the bedrooms and the hall, and vinyl in the kitchen, the bath and the addition.
fn floors(s: &mut Scene) {
    let y = FLOOR + 0.012;
    let carpet = C(0x8d8069);
    for [u0, v0, u1, v1] in [
        [0.15, 0.15, LIVING, NEAR + 0.02],
        [LIVING + 0.07, 0.15, 9.3, NEAR + 0.02],
        [KITCHEN + 0.07, NEAR + 0.03, GUEST, FAR + 0.02],
        [BATH + 0.07, FAR + 0.03, 9.3, 6.86],
    ] {
        SITE.level(s, carpet, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], y, true);
    }
    let vinyl = |s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], inks: [Ink; 2]| {
        let (across, up) = (
            ((u1 - u0) / 0.305).round() as usize,
            ((v1 - v0) / 0.305).round() as usize,
        );
        let (a, b) = ((u1 - u0) / across as f32, (v1 - v0) / up as f32);
        for i in 0..across {
            for j in 0..up {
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
    };
    vinyl(s, [0.15, NEAR + 0.03, KITCHEN, 6.86], [C(0xb8b2a2), C(0xaea797)]);
    vinyl(s, [KITCHEN + 0.07, FAR + 0.03, BATH, 6.86], [C(0xa99b80), C(0xb7a98d)]);
    vinyl(s, [0.13, 7.15, 4.53, 10.77], [C(0x7c7566), C(0x857e6e)]);
}
