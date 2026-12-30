//! The walls, towers, spires, windows and roofs, and the steps up to the two doors.

use super::*;

const BRICK: Ink = C(0x8a5241);
const DARK: Ink = C(0x75412f);
const STONE: Ink = C(0xb3ab9c);
const ROUGH: Ink = C(0x9a9184);
const WHITE: Ink = C(0xe4e2dc);
const SHINGLE: Ink = C(0x47474b);
const LOUVRE: Ink = C(0xc9cbc6);
const GAP: Ink = C(0x3c3e40);
const DOOR_LINE: Ink = C(0x7a3a2c);

/// The middles of the nine windows on each side of the nave.
fn bays() -> impl Iterator<Item = f32> {
    (0..9).map(|i| 7.65 + 2.98 * i as f32)
}

/// The middles of the buttresses between them. The first on each side is hidden behind a tower.
pub fn buttresses() -> impl Iterator<Item = f32> {
    (1..9).map(|i| 6.16 + 2.98 * i as f32)
}

fn nave_window(u: f32) -> Gap {
    Gap::new(u, 0.58, [21.1, 25.5], 1.15)
}

pub fn doors() -> [Door; 2] {
    let leaf = |id, label, u: f32, way: f32| Door {
        id,
        label,
        hinge: SITE.p3(u, FLOOR, PORCH + 0.2),
        along: SITE.0.u * way,
        into: SITE.0.v,
        width: HALF - 0.05,
        height: 2.95,
        mat: Mat::Trim,
        panes: 0,
        open: false,
    };
    [
        leaf(
            "first_baptist_new_left",
            "First Baptist Church, New Street",
            DOOR - HALF + 0.04,
            1.0,
        ),
        leaf(
            "first_baptist_new_right",
            "First Baptist Church, New Street",
            DOOR + HALF - 0.04,
            -1.0,
        ),
    ]
}

/// The steps, which can be walked.
pub fn build(m: &mut Model) {
    let stairs = [
        ([DOOR, -4.9], [DOOR, 0.3], [DOOR, PORCH + 0.2]),
        ([-15.6, 3.0], [-10.7, 3.0], [-9.8, 3.0]),
    ];
    for (foot, head, wall) in stairs {
        let [foot, head, wall] = [foot, head, wall].map(|p| SITE.at(p[0], p[1]));
        let low = map::ground(foot);
        outdoors::steps(m, foot, head, 2.5, [low, FLOOR], Mat::Stone);
        m.floor(Model::band(head, wall, 2.5), FLOOR, 0.3, Mat::Stone, Mat::Stone);
        m.solid(Mat::Stone, Model::band(head, wall, 2.5), FOOT, FLOOR - 0.31);
        // The rough stone walls beside them go down in three steps.
        let side = (head - foot).normalize().perp() * 1.45;
        for side in [side, -side] {
            for i in 0..3 {
                let (a, b) = (foot.lerp(head, i as f32 / 3.0), foot.lerp(head, (i + 1) as f32 / 3.0));
                let top = low + (FLOOR - low) * (i as f32 + 1.0) / 3.0;
                m.solid(Mat::Cobble, Model::band(a + side, b + side, 0.4), FOOT, top + 0.12);
                m.solid(Mat::Stone, Model::band(a + side, b + side, 0.5), top + 0.12, top + 0.24);
            }
            m.solid(
                Mat::Cobble,
                Model::band(head + side, wall + side, 0.4),
                FOOT,
                FLOOR + 0.5,
            );
            m.solid(
                Mat::Stone,
                Model::band(head + side, wall + side, 0.5),
                FLOOR + 0.5,
                FLOOR + 0.62,
            );
            let inner = side * 0.78;
            outdoors::handrail(m, foot + inner, head + inner, [low, FLOOR], Mat::Metal);
        }
    }
}

pub fn draw(s: &mut Scene) {
    nave(s);
    vestibule(s);
    front_gable(s);
    tall_tower(s);
    small_tower(s);
}

/// The same face from behind, for what is seen from both sides. Its `u` runs the other way.
fn back(f: Face, deep: f32) -> Face {
    Face {
        at: f.p(0.0, 0.0, -deep),
        right: -f.right,
        out: -f.out,
    }
}

/// A pointed window of coloured glass in a white frame, seen from inside too.
fn stained(s: &mut Scene, f: Face, o: &Gap) {
    let set = 0.2;
    for (f, u) in [(f.moved(0.0, 0.0, -set), o.u), (back(f, set + 0.02), -o.u)] {
        let g = Gap { u, ..*o };
        let shape: Vec<_> = g
            .head(0.0)
            .into_iter()
            .chain([[u + g.half, g.foot], [u - g.half, g.foot]])
            .collect();
        poly(s, C(0x9cbcc4), f, &shape, 0.0);
        // A border and a band of deeper colour in each of the two lights.
        for way in [-1.0, 1.0] {
            let middle = u + way * g.half * 0.5;
            for (y, paint) in [
                ([g.foot + 0.25, g.foot + 0.95], C(0x2f7f95)),
                ([g.foot + 1.15, g.foot + 2.0], C(0x4f9a8a)),
                ([g.foot + 2.2, g.spring - 0.1], C(0x2f7f95)),
            ] {
                slab(s, paint, f, [middle - 0.15, middle + 0.15], y, [0.0, 0.006]);
            }
            slab(
                s,
                C(0xc58f3a),
                f,
                [middle - 0.15, middle + 0.15],
                [g.foot + 0.98, g.foot + 1.12],
                [0.0, 0.006],
            );
        }
        disc(s, C(0xa8433a), f, [u, g.spring + g.rise * 0.45], 0.16, 0.006);
        band(s, WHITE, f, &g.inset(0.08).head(0.0), &g.head(0.0), [0.0, 0.07]);
        for x in [
            [u - g.half, u - g.half + 0.08],
            [u - 0.035, u + 0.035],
            [u + g.half - 0.08, u + g.half],
        ] {
            slab(s, WHITE, f, x, [g.foot, g.spring], [0.0, 0.07]);
        }
        for y in [g.foot, (g.foot + g.spring) / 2.0] {
            slab(s, WHITE, f, [u - g.half, u + g.half], [y, y + 0.08], [0.0, 0.065]);
        }
        // The heads of the two lights.
        for way in [-1.0, 1.0] {
            let middle = u + way * g.half * 0.5;
            let half = g.half * 0.5;
            band(
                s,
                WHITE,
                f,
                &arch(middle, half - 0.04, g.spring, half * 1.4, 4),
                &arch(middle, half, g.spring, half * 1.4 + 0.06, 4),
                [0.0, 0.06],
            );
        }
    }
}

/// A flat-headed window of narrow upright lights in white, with a stone under it.
fn lights(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], count: usize) {
    slab(s, WHITE, f, [u - half, u + half], [low, high], [0.0, 0.05]);
    let wide = half * 2.0 / count as f32;
    for i in 0..count {
        let a = u - half + wide * i as f32;
        slab(
            s,
            C(0x5f6f78),
            f,
            [a + 0.07, a + wide - 0.07],
            [low + 0.1, high - 0.1],
            [0.05, 0.054],
        );
    }
    slab(
        s,
        ROUGH,
        f,
        [u - half - 0.1, u + half + 0.1],
        [low - 0.16, low],
        [0.0, 0.1],
    );
    slab(
        s,
        ROUGH,
        f,
        [u - half - 0.06, u + half + 0.06],
        [high, high + 0.2],
        [0.0, 0.04],
    );
}

/// A round-headed opening filled with white slats.
fn louvres(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    let g = Gap::new(u, half, [low, high], half);
    let shape: Vec<_> = g
        .head(0.0)
        .into_iter()
        .chain([[u + half, low], [u - half, low]])
        .collect();
    poly(s, GAP, f, &shape, 0.01);
    let count = ((high - low) / 0.2) as usize;
    for i in 0..count {
        let y = low + 0.06 + 0.2 * i as f32;
        let over = (y + 0.11 - g.spring).max(0.0);
        let half = (half * half - over * over).max(0.0).sqrt();
        slab(s, LOUVRE, f, [u - half, u + half], [y, y + 0.11], [0.01, 0.05]);
    }
    band(s, WHITE, f, &g.inset(0.07).head(0.0), &g.head(0.0), [0.0, 0.07]);
    for x in [[u - half, u - half + 0.07], [u + half - 0.07, u + half]] {
        slab(s, WHITE, f, x, [low, g.spring], [0.0, 0.07]);
    }
    band(s, ROUGH, f, &g.head(0.0), &g.head(0.2), [0.0, 0.04]);
    slab(
        s,
        ROUGH,
        f,
        [u - half - 0.1, u + half + 0.1],
        [low - 0.14, low],
        [0.0, 0.09],
    );
}

/// A pair of white doors with lined panels under a pointed light.
fn shut_doors(s: &mut Scene, f: Face, u: f32) {
    let g = Gap::new(u, HALF, [FLOOR, 23.6], 1.6);
    let shape: Vec<_> = g
        .head(0.0)
        .into_iter()
        .chain([[u + HALF, FLOOR], [u - HALF, FLOOR]])
        .collect();
    poly(s, C(0x44515a), f, &shape, 0.012);
    slab(s, WHITE, f, [u - HALF, u + HALF], [FLOOR, 22.05], [0.0, 0.05]);
    panels(s, f, u);
    slab(s, GAP, f, [u - 0.01, u + 0.01], [FLOOR, 21.95], [0.05, 0.055]);
    band(s, WHITE, f, &g.inset(0.09).head(0.0), &g.head(0.0), [0.0, 0.09]);
    pointed_hood(s, f, &g);
}

fn panels(s: &mut Scene, f: Face, u: f32) {
    for way in [-1.0, 1.0] {
        for y in [
            [FLOOR + 0.25, FLOOR + 0.95],
            [FLOOR + 1.1, FLOOR + 1.95],
            [FLOOR + 2.1, FLOOR + 2.8],
        ] {
            let (a, b) = (u + way * 0.43 - 0.27, u + way * 0.43 + 0.27);
            slab(s, DOOR_LINE, f, [a, b], y, [0.05, 0.056]);
            slab(
                s,
                WHITE,
                f,
                [a + 0.035, b - 0.035],
                [y[0] + 0.035, y[1] - 0.035],
                [0.05, 0.062],
            );
        }
    }
}

/// A ring of bricks on end round a pointed opening.
fn pointed_hood(s: &mut Scene, f: Face, g: &Gap) {
    band(s, DARK, f, &g.head(0.0), &g.head(0.3), [0.0, 0.03]);
}

fn nave(s: &mut Scene) {
    let sides = [(SITE.left(SOUTH), -1.0, SOUTH), (SITE.right(NORTH), 1.0, NORTH)];
    for (f, way, _) in sides {
        let span = |a: f32, b: f32| if way > 0.0 { [a, b] } else { [-b, -a] };
        let windows: Vec<_> = bays().map(|v| nave_window(v * way)).collect();
        brickwork(s, BRICK, f, span(GABLE, REAR), [FOOT, EAVES], WALL - 0.05, &windows);
        let [from, to] = span(GABLE + WALL, REAR - WALL);
        brickwork(
            s,
            C(0xd9d2c0),
            back(f, WALL),
            [-to, -from],
            [FLOOR, EAVES],
            0.05,
            &windows.iter().map(|g| Gap { u: -g.u, ..*g }).collect::<Vec<_>>(),
        );
        for (v, g) in bays().zip(&windows) {
            stained(s, f, g);
            slab(s, STONE, f, [g.u - 0.68, g.u + 0.68], [20.96, 21.1], [-0.1, 0.08]);
            band(s, DARK, f, &g.head(0.0), &g.head(0.22), [0.0, 0.03]);
            // The windows of the basement.
            let low = map::ground(SITE.at(if way > 0.0 { NORTH + 0.8 } else { SOUTH - 0.8 }, v)).max(16.6) + 0.15;
            if low < 17.6 {
                lights(s, f, v * way, 0.42, [low, 18.35], 2);
            }
        }
        for v in buttresses() {
            let u = v * way;
            slab(s, BRICK, f, [u - 0.28, u + 0.28], [FOOT, 23.4], [0.0, 0.55]);
            sloped_cap(s, f, [u - 0.31, u + 0.31], 23.4, [0.0, 0.6], 0.5);
        }
        slab(s, STONE, f, span(GABLE, REAR), [18.75, 18.95], [0.0, 0.06]);
        slab(
            s,
            WHITE,
            f,
            span(GABLE, REAR + 0.3),
            [EAVES - 0.3, EAVES - 0.02],
            [0.0, 0.42],
        );
        slab(
            s,
            WHITE,
            f,
            [span(13.7, 13.82)[0], span(13.7, 13.82)[1]],
            [16.0, EAVES - 0.3],
            [0.0, 0.12],
        );
    }
    let b = SITE.behind(REAR);
    poly(
        s,
        BRICK,
        b,
        &[
            [-NORTH, FOOT],
            [-SOUTH, FOOT],
            [-SOUTH, EAVES],
            [-MIDDLE, RIDGE - 0.1],
            [-NORTH, EAVES],
        ],
        0.0,
    );
    // The roof stops at the front gable, which stands a little above it.
    let (pitch, over) = ((RIDGE - EAVES) / (NORTH - MIDDLE), 0.45);
    for side in [SOUTH - over, NORTH + over] {
        let low = EAVES - over * pitch + 0.1;
        SITE.slope(
            s,
            [SHINGLE, WHITE],
            &[
                [side, low, GABLE + 0.3],
                [side, low, REAR + 0.3],
                [MIDDLE, RIDGE, REAR + 0.3],
                [MIDDLE, RIDGE, GABLE + 0.3],
            ],
        );
    }
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            b,
            [-MIDDLE + way * 9.45, EAVES - 0.55],
            [-MIDDLE, RIDGE - 0.12],
            0.3,
            [0.0, 0.32],
        );
    }
    // Four small dormers on each side: a white triangle with slats under a roof of its own.
    for v in [11.1, 17.1, 23.1, 29.1] {
        for way in [-1.0, 1.0] {
            let out = 6.0;
            let y = RIDGE - out * pitch;
            let f = Face::new(SITE.p3(MIDDLE + way * out, y, v), SITE.turned(Vec2::X * way));
            let top = 1.75;
            poly(s, WHITE, f, &[[-0.8, 0.0], [0.8, 0.0], [0.0, top]], 0.0);
            poly(s, GAP, f, &[[-0.45, 0.14], [0.45, 0.14], [0.0, top * 0.68]], 0.01);
            for i in 0..4 {
                let half = 0.42 - 0.1 * i as f32;
                slab(
                    s,
                    LOUVRE,
                    f,
                    [-half, half],
                    [0.2 + 0.24 * i as f32, 0.32 + 0.24 * i as f32],
                    [0.01, 0.04],
                );
            }
            let ridge = MIDDLE + way * (out - top / pitch);
            for end in [-0.85, 0.85] {
                SITE.slope(
                    s,
                    [SHINGLE, WHITE],
                    &[
                        [MIDDLE + way * (out + 0.12), y + top + 0.06, v],
                        [MIDDLE + way * (out + 0.12), y - 0.02, v + end],
                        [ridge, y + top + 0.02, v],
                    ],
                );
            }
        }
    }
}

/// A stone that slopes down from the wall, over a buttress.
fn sloped_cap(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: f32, [near, far]: [f32; 2], rise: f32) {
    let above = f.p(a, y + 60.0, 60.0);
    slab(s, STONE, f, [a, b], [y - 0.12, y], [near, far]);
    sheet3(
        s,
        STONE,
        &[
            f.p(a, y, far),
            f.p(b, y, far),
            f.p(b, y + rise, near),
            f.p(a, y + rise, near),
        ],
        above,
    );
    for (u, way) in [(a, -1.0), (b, 1.0)] {
        tri(
            s,
            STONE,
            [f.p(u, y, near), f.p(u, y, far), f.p(u, y + rise, near)],
            f.right * way,
        );
    }
}

fn vestibule(s: &mut Scene) {
    let f = SITE.facing(PORCH);
    let (a, b) = (TALL[2], SMALL[0]);
    let door = Gap::new(DOOR, HALF, [FLOOR, 23.6], 1.6);
    let sides = [-2.55, 1.75].map(|u| Gap::new(u, 0.72, [19.95, 22.25], 0.0));
    // The holes in the bricks are a little larger than what is set in them, so that no two faces share a plane.
    let holes = [
        Gap::new(DOOR, HALF, [FLOOR - 0.02, 23.6], 1.6),
        Gap {
            foot: 19.93,
            spring: 22.27,
            ..sides[0]
        },
        Gap {
            foot: 19.93,
            spring: 22.27,
            ..sides[1]
        },
    ];
    brickwork(s, BRICK, f, [a, b], [FOOT, 22.95], 0.36, &holes);
    brickwork(
        s,
        C(0xd9d2c0),
        back(f, 0.4),
        [-b, -a],
        [FLOOR, 22.95],
        0.04,
        &holes.map(|g| Gap { u: -g.u, ..g }),
    );
    // The gable over the door goes up through the eaves.
    let [foot, peak] = [22.95, 25.55];
    let field: Vec<_> = [[DOOR - 1.95, foot], [DOOR - HALF, foot]]
        .into_iter()
        .chain(door.head(0.0).into_iter().filter(|p| p[1] > foot))
        .chain([[DOOR + HALF, foot], [DOOR + 1.95, foot], [DOOR, peak]])
        .collect();
    prism(s, BRICK, f, &field, [-0.36, 0.0]);
    pointed_hood(s, f, &door);
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [DOOR + way * 2.05, foot - 0.05],
            [DOOR, peak + 0.15],
            0.3,
            [-0.1, 0.35],
        );
        SITE.slope(
            s,
            [SHINGLE, WHITE],
            &[
                [DOOR + way * 2.05, foot + 0.05, PORCH - 0.3],
                [DOOR, peak + 0.25, PORCH - 0.3],
                [DOOR, peak + 0.25, GABLE],
                [DOOR + way * 2.05, foot + 0.05, GABLE],
            ],
        );
    }
    for u in [[a, DOOR - 1.9], [DOOR + 1.9, b]] {
        slab(s, WHITE, f, u, [22.8, 23.02], [0.0, 0.35]);
        SITE.slope(
            s,
            [SHINGLE, WHITE],
            &[
                [u[0], 23.02, PORCH - 0.35],
                [u[1], 23.02, PORCH - 0.35],
                [u[1], 24.9, GABLE],
                [u[0], 24.9, GABLE],
            ],
        );
    }
    for g in &sides {
        for (f, u) in [(f.moved(0.0, 0.0, -0.2), g.u), (back(f, 0.2), -g.u)] {
            lights(s, f, u, g.half, [19.95, 22.25], 5);
        }
        slab(s, ROUGH, f, [g.u - 0.82, g.u + 0.82], [19.77, 19.95], [0.0, 0.1]);
        slab(s, ROUGH, f, [g.u - 0.8, g.u + 0.8], [22.25, 22.45], [0.0, 0.04]);
    }
    slab(s, STONE, f, [a, DOOR - HALF - 0.1], [18.75, 18.95], [0.0, 0.08]);
    slab(s, STONE, f, [DOOR + HALF + 0.1, b], [18.75, 18.95], [0.0, 0.08]);
    // The light over the door, with the church's name.
    let head = Gap { foot: 21.95, ..door };
    for (f, u) in [(f.moved(0.0, 0.0, -0.2), DOOR), (back(f, 0.2), -DOOR)] {
        let g = Gap { u, ..head };
        let shape: Vec<_> = g
            .head(0.0)
            .into_iter()
            .chain([[u + HALF, g.foot], [u - HALF, g.foot]])
            .collect();
        poly(s, C(0x44515a), f, &shape, 0.0);
        band(s, WHITE, f, &g.inset(0.09).head(0.0), &g.head(0.0), [0.0, 0.09]);
        slab(s, WHITE, f, [u - HALF, u + HALF], [21.95, 22.05], [0.0, 0.09]);
    }
    for (i, line) in ["FIRST", "BAPTIST", "CHURCH", "COTTON AVE"].into_iter().enumerate() {
        s.letters(
            Mat::Trim,
            line,
            f.p(DOOR, 22.98 - 0.2 * i as f32, -0.19),
            f.right,
            f.out,
            0.017,
        );
    }
}

fn front_gable(s: &mut Scene) {
    let f = SITE.facing(GABLE);
    let pitch = (RIDGE - EAVES) / (NORTH - MIDDLE);
    let top = |u: f32| RIDGE + 0.15 - (u - MIDDLE).abs() * pitch;
    poly(
        s,
        BRICK,
        f,
        &[
            [SOUTH, 22.9],
            [NORTH, 22.9],
            [NORTH, top(NORTH)],
            [MIDDLE, top(MIDDLE)],
            [SOUTH, top(SOUTH)],
        ],
        0.0,
    );
    poly(
        s,
        BRICK,
        SITE.behind(GABLE + 0.32),
        &[
            [-NORTH, 25.0],
            [-SOUTH, 25.0],
            [-SOUTH, top(SOUTH)],
            [-MIDDLE, top(MIDDLE)],
            [-NORTH, top(NORTH)],
        ],
        0.0,
    );
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [MIDDLE + way * 9.0, top(MIDDLE + way * 9.0)],
            [MIDDLE, top(MIDDLE) + 0.05],
            0.34,
            [-0.4, 0.14],
        );
    }
    // Four lights under one round arch.
    let (foot, spring, half) = (26.3, 27.6, 1.95);
    let u = MIDDLE;
    for (i, x) in [-1.5, -0.5, 0.5, 1.5].into_iter().enumerate() {
        let (a, b) = (u + x - 0.38, u + x + 0.38);
        let height = |x: f32| spring + (half * half - (x - u).powi(2)).max(0.0).sqrt() * 0.95;
        let head: Vec<_> = (0..=6)
            .map(|i| a + (b - a) * i as f32 / 6.0)
            .map(|x| [x, height(x)])
            .collect();
        let shape: Vec<_> = [[a, foot], [b, foot]]
            .into_iter()
            .chain(head.iter().rev().copied())
            .collect();
        prism(s, WHITE, f, &shape, [0.0, 0.06]);
        let small: Vec<_> = shape
            .iter()
            .map(|p| [(p[0] - u - x) * 0.72 + u + x, (p[1] - foot) * 0.93 + foot + 0.1])
            .collect();
        poly(s, if i % 2 == 0 { C(0x5a7683) } else { C(0x64808a) }, f, &small, 0.065);
        slab(
            s,
            WHITE,
            f,
            [u + x - 0.03, u + x + 0.03],
            [foot, height(u + x) - 0.05],
            [0.06, 0.08],
        );
        slab(s, WHITE, f, [a, b], [spring - 0.03, spring + 0.05], [0.06, 0.08]);
    }
    band(
        s,
        DARK,
        f,
        &arch(u, half, spring, half, 10),
        &arch(u, half + 0.35, spring, half + 0.35, 10),
        [0.0, 0.03],
    );
    for [x, y] in [
        [-2.15, 26.1],
        [2.15, 26.1],
        [0.0, spring + half + 0.02],
        [-1.4, spring + 1.5],
        [1.4, spring + 1.5],
    ] {
        slab(s, ROUGH, f, [u + x - 0.2, u + x + 0.2], [y, y + 0.36], [0.0, 0.05]);
    }
    slab(s, ROUGH, f, [u - 2.0, u + 2.0], [foot - 0.16, foot], [0.0, 0.1]);
    // The name in the small window near the top.
    let g = Gap::new(u, 0.85, [34.0, 35.35], 1.1);
    let shape: Vec<_> = g
        .head(0.0)
        .into_iter()
        .chain([[u + 0.85, 34.0], [u - 0.85, 34.0]])
        .collect();
    poly(s, C(0x44515a), f, &shape, 0.02);
    band(s, WHITE, f, &g.inset(0.08).head(0.0), &g.head(0.0), [0.0, 0.07]);
    band(s, DARK, f, &g.head(0.0), &g.head(0.24), [0.0, 0.03]);
    slab(s, ROUGH, f, [u - 1.0, u + 1.0], [33.86, 34.0], [0.0, 0.1]);
    for (i, line) in ["FIRST", "BAPTIST", "CHURCH"].into_iter().enumerate() {
        s.letters(
            Mat::Trim,
            line,
            f.p(u, 34.78 - 0.22 * i as f32, 0.03),
            f.right,
            f.out,
            0.022,
        );
    }
}

/// The four walls of a tower, each with its middle at zero, and half its width. First the front, then the left one as seen
/// from the street, the back and the right one.
fn faces([u0, v0, u1, v1]: [f32; 4]) -> [(Face, f32); 4] {
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    let ([wide, deep], y) = ([(u1 - u0) / 2.0, (v1 - v0) / 2.0], 0.0);
    [
        (Face::new(SITE.p3(u, y, v0), SITE.turned(-Vec2::Y)), wide),
        (Face::new(SITE.p3(u0, y, v), SITE.turned(-Vec2::X)), deep),
        (Face::new(SITE.p3(u, y, v1), SITE.turned(Vec2::Y)), wide),
        (Face::new(SITE.p3(u1, y, v), SITE.turned(Vec2::X)), deep),
    ]
}

/// Buttresses at both corners of a tower's wall, which get thinner at each stone.
fn corner_piers(s: &mut Scene, f: Face, half: f32, steps: &[(f32, f32)], wide: f32) {
    let mut from = FOOT;
    for &(top, proud) in steps {
        for u in [[-half, -half + wide], [half - wide, half]] {
            slab(s, BRICK, f, u, [from, top], [0.0, proud]);
            sloped_cap(s, f, u, top, [0.0, proud + 0.04], 0.45);
        }
        from = top;
    }
}

fn tall_tower(s: &mut Scene) {
    SITE.cuboid(s, BRICK, [TALL[0], TALL[2]], [FOOT, CORNICE - 0.5], [TALL[1], TALL[3]]);
    for (i, (f, half)) in faces(TALL).into_iter().enumerate() {
        // The back and the right side go down into the nave and the vestibule.
        let open = i < 2;
        corner_piers(
            s,
            f,
            half,
            if open {
                &[(26.0, 0.42), (31.6, 0.3), (38.0, 0.18)]
            } else {
                &[(38.0, 0.18)]
            },
            0.75,
        );
        for u in [-0.95, 0.95] {
            louvres(s, f, u, 0.62, [37.9, 41.0]);
        }
        // Two rounds of brick and a panel of raised bricks under the louvres.
        for u in [-1.0, 1.0] {
            ring(s, DARK, f, [u, 36.9], 0.32, 0.45, [0.0, 0.05]);
        }
        for row in 0..5 {
            for col in 0..9 {
                if (row + col) % 2 == 0 {
                    let (u, y) = (-1.2 + 0.3 * col as f32, 34.55 + 0.32 * row as f32);
                    slab(s, DARK, f, [u - 0.1, u + 0.1], [y, y + 0.14], [0.0, 0.04]);
                }
            }
        }
        lights(s, f, 0.0, 1.0, [31.2, 33.8], 5);
        if open {
            for u in [-0.55, 0.55] {
                lights(s, f, u, 0.32, [26.6, 29.3], 1);
            }
            slab(s, STONE, f, [-half - 0.04, half + 0.04], [18.75, 18.98], [0.0, 0.5]);
        }
        match i {
            0 => lights(s, f, 0.0, 0.75, [20.6, 23.3], 3),
            1 => shut_doors(s, f, 0.05),
            _ => {}
        }
        // Teeth of brick under the white cornice.
        for j in 0..15 {
            let u = -half + 0.2 + (half * 2.0 - 0.4) * j as f32 / 14.0;
            slab(s, DARK, f, [u - 0.09, u + 0.09], [41.25, 41.65], [0.0, 0.14]);
        }
    }
    let grown = |by: f32| ([TALL[0] - by, TALL[2] + by], [TALL[1] - by, TALL[3] + by]);
    for (by, y) in [
        (0.22, [41.65, 41.85]),
        (0.38, [41.85, 42.05]),
        (0.55, [42.05, CORNICE + 0.05]),
    ] {
        let (u, v) = grown(by);
        SITE.cuboid(s, WHITE, u, y, v);
    }
    let middle = [(TALL[0] + TALL[2]) / 2.0, (TALL[1] + TALL[3]) / 2.0];
    spire(s, middle, 3.45, [CORNICE + 0.05, 53.2], 0.24);
    // A gabled dormer on each side of the spire.
    for (f, half) in faces(TALL) {
        let f = f.moved(0.0, 0.0, 0.5 - 1.05);
        let reach = half * 0.4;
        slab(s, WHITE, f, [-0.55, 0.55], [44.3, 45.9], [-reach, 0.0]);
        louvres(s, f, 0.0, 0.32, [44.45, 45.7]);
        prism(s, WHITE, f, &[[-0.68, 45.9], [0.68, 45.9], [0.0, 47.5]], [-reach, 0.04]);
        let above = f.p(0.0, 200.0, 0.0);
        for way in [-1.0, 1.0] {
            sheet3(
                s,
                SHINGLE,
                &[
                    f.p(way * 0.78, 45.85, 0.15),
                    f.p(0.0, 47.65, 0.15),
                    f.p(0.0, 47.65, -1.6),
                    f.p(way * 0.78, 45.85, -1.6),
                ],
                above,
            );
        }
    }
}

/// A steep roof of four sides with a white knobbed line up each corner, and a ball at its tip.
fn spire(s: &mut Scene, [u, v]: [f32; 2], half: f32, [low, high]: [f32; 2], knob: f32) {
    let tip = SITE.p3(u, high, v);
    let corner = |i: usize| {
        let [a, b] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]][i % 4];
        SITE.p3(u + a * half, low, v + b * half)
    };
    let away = |p: Vec3| (p - SITE.p3(u, p.y, v)) * 40.0 + p;
    for i in 0..4 {
        let (a, b) = (corner(i), corner(i + 1));
        sheet3(s, SHINGLE, &[a, b, tip], away((a + b) / 2.0));
        let along = (tip - a).normalize();
        let up = (away(a) - a).normalize();
        let up = (up - along * up.dot(along)).normalize();
        ink(s, WHITE, |batch| {
            batch.tilted_block((a + tip) / 2.0, along, up, Vec3::new(a.distance(tip), 0.12, 0.16))
        });
        let count = ((high - low) / 0.75) as usize;
        for j in 1..count {
            block(
                s,
                WHITE,
                a.lerp(tip, j as f32 / count as f32) + up * 0.09,
                SITE.turned(Vec2::X),
                Vec3::splat(knob * 0.7),
            );
        }
    }
    let at = SITE.at(u, v).into();
    lathe(
        s,
        WHITE,
        at,
        &[
            (high - 0.5, 0.14),
            (high - 0.1, knob),
            (high + 0.15, knob * 0.9),
            (high + 0.35, 0.05),
            (high + 0.8, 0.02),
        ],
        8,
        0.0,
    );
}

fn small_tower(s: &mut Scene) {
    SITE.cuboid(s, BRICK, [SMALL[0], SMALL[2]], [FOOT, 33.6], [SMALL[1], SMALL[3]]);
    for (i, (f, half)) in faces(SMALL).into_iter().enumerate() {
        let open = i == 0 || i == 3;
        corner_piers(
            s,
            f,
            half,
            if open {
                &[(24.9, 0.4), (30.0, 0.28)]
            } else {
                &[(30.0, 0.2)]
            },
            0.7,
        );
        louvres(s, f, 0.0, 0.66, [29.3, 31.9]);
        if open {
            for u in [-0.5, 0.5] {
                lights(s, f, u, 0.28, [25.3, 27.4], 1);
            }
            lights(s, f, 0.0, 0.72, [20.0, 22.6], 3);
            slab(s, STONE, f, [-half - 0.04, half + 0.04], [18.75, 18.98], [0.0, 0.46]);
        }
        // The corners stand above a white gable in the middle of each side.
        for u in [[-half, -half + 1.0], [half - 1.0, half]] {
            slab(s, BRICK, f, u, [33.6, PARAPET], [-1.0, 0.02]);
            slab(
                s,
                STONE,
                f,
                [u[0] - 0.05, u[1] + 0.05],
                [PARAPET, PARAPET + 0.14],
                [-1.05, 0.07],
            );
        }
        let m = half - 1.0;
        prism(
            s,
            WHITE,
            f,
            &[[-m, 33.3], [m, 33.3], [m, 33.8], [0.0, 35.2], [-m, 33.8]],
            [-0.3, 0.05],
        );
        poly(
            s,
            BRICK,
            f,
            &[[-m * 0.55, 33.45], [m * 0.55, 33.45], [0.0, 34.4]],
            0.055,
        );
    }
    let middle = [(SMALL[0] + SMALL[2]) / 2.0, (SMALL[1] + SMALL[3]) / 2.0];
    SITE.cuboid(
        s,
        SHINGLE,
        [SMALL[0] + 0.3, SMALL[2] - 0.3],
        [33.6, 33.75],
        [SMALL[1] + 0.3, SMALL[3] - 0.3],
    );
    let at: [f32; 2] = SITE.at(middle[0], middle[1]).into();
    lathe(s, SHINGLE, at, &[(33.7, 2.1), (34.9, 1.35), (42.2, 0.05)], 8, 0.39);
    for i in 0..8 {
        let way = Vec2::from_angle(0.39 + i as f32 * std::f32::consts::TAU / 8.0);
        let [a, b] = [(34.9, 1.37), (42.2, 0.05)].map(|(y, r)| Vec3::new(at[0] + way.x * r, y, at[1] + way.y * r));
        let along = (b - a).normalize();
        let out = Vec3::new(way.x, 0.0, way.y);
        ink(s, WHITE, |batch| {
            batch.tilted_block(
                (a + b) / 2.0,
                along,
                (out - along * out.dot(along)).normalize(),
                Vec3::new(a.distance(b), 0.05, 0.09),
            )
        });
    }
    cross(s, WHITE, Vec3::new(at[0], 42.1, at[1]), SITE.turned(-Vec2::Y), 0.9);
}
