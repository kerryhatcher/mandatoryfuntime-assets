//! The house and the quarters: walls of boards and of brick, the tall porch, and the roofs.

use super::*;
use crate::city::world::runs;

/// The middle of the front door, and half the width of the steps up to it.
const DOOR: f32 = -431.3;
const STEPS: f32 = 1.05;
const COLUMN: f32 = 0.36;

pub static PORCH: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let [x0, z0, x1, z1] = PORTICO;
    m.floor(rect(PORTICO), FLOOR, 0.14, Mat::Concrete, Mat::Concrete);
    m.solid(
        Mat::RedBrick,
        rect([x0 + 0.12, z0 + 0.12, x1 - 0.12, z1]),
        FOOT,
        FLOOR - 0.6,
    );
    m.show(
        Mat::RedBrick,
        rect([x0 + 0.12, z0 + 0.12, x1 - 0.12, z1]),
        FLOOR - 0.6,
        FLOOR - 0.14,
    );
    let (foot, head) = (vec2(DOOR, z0 - 2.7), vec2(DOOR, z0));
    let low = map::ground(foot);
    outdoors::steps(&mut m, foot, head, 2.0 * STEPS, [low, FLOOR], Mat::RedBrick);
    for way in [-1.0, 1.0] {
        let aside = Vec2::X * way * (STEPS - 0.08);
        outdoors::handrail(&mut m, foot + aside, head + aside, [low, FLOOR], Mat::Metal);
    }
    m
});

/// The four columns, from the west.
fn columns() -> [Vec2; 4] {
    let [x0, z0, x1, _] = PORTICO;
    [0.0, 1.0, 2.0, 3.0].map(|i| vec2(x0 + 0.55 + i * (x1 - x0 - 1.1) / 3.0, z0 + 0.55))
}

/// The spans of iron rail: all of the edge but the steps.
fn rails() -> [[Vec2; 2]; 4] {
    let ([x0, _, x1, z1], [_, b, c, d]) = (PORTICO, columns());
    let z = b.y - 0.1;
    [
        [vec2(b.x + COLUMN, z), vec2(c.x - COLUMN, z)],
        [vec2(c.x + COLUMN, z), vec2(d.x - COLUMN, z)],
        [vec2(x0 + 0.2, z + 0.5), vec2(x0 + 0.2, z1)],
        [vec2(x1 - 0.2, z + 0.5), vec2(x1 - 0.2, z1)],
    ]
}

/// Boards on a wall, as the lines of shadow under each.
/// Not over the openings: the middle of each, and its foot and top.
fn boards(s: &mut Scene, f: Face, across: [f32; 2], [v0, v1]: [f32; 2], openings: &[(f32, [f32; 2])]) {
    let count = ((v1 - v0) / 0.27) as usize;
    for i in 1..count {
        let v = v0 + i as f32 * 0.27;
        for span in runs::spans(
            across,
            openings
                .iter()
                .filter(|(_, y)| y[0] - 0.05 < v && v < y[1] + 0.12)
                .map(|(u, _)| [u - 0.6, u + 0.6]),
        ) {
            slab(s, C(0xd2d3cf), f, span, [v, v + 0.03], [0.0, 0.02]);
        }
    }
}

/// The white frame of a sash window, and black shutters if there is room for them.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2], shutters: bool) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot - 0.08, foot],
        [0.0, 0.073],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [top, top + 0.16],
        [0.0, 0.073],
    );
    for way in [-1.0, 1.0] {
        let at = u + way * (half + 0.05);
        slab(s, WHITE, f, [at - 0.05, at + 0.05], [foot, top], [0.0, 0.073]);
    }
    if shutters {
        for way in [-1.0, 1.0] {
            let at = u + way * (half * 1.5 + 0.13);
            slab(
                s,
                BLACK,
                f,
                [at - half / 2.0, at + half / 2.0],
                [foot, top + 0.04],
                [0.0, 0.09],
            );
            for i in 1..9 {
                let v = foot + (top - foot) * i as f32 / 9.0;
                slab(
                    s,
                    C(0x33373a),
                    f,
                    [at - half / 2.0 + 0.06, at + half / 2.0 - 0.06],
                    [v - 0.05, v + 0.05],
                    [0.09, 0.105],
                );
            }
        }
    }
}

/// A window of a part that has no rooms.
fn blind(s: &mut Scene, f: Face, u: f32, half: f32, y: [f32; 2], shutters: bool) {
    let [foot, top] = y;
    window(s, f, u, half, y, shutters);
    panel(s, PANE, f, [u - half, u + half], [foot, top], 0.06);
    for i in 1..4 {
        let v = foot + (top - foot) * i as f32 / 4.0;
        let thick = if i == 2 { 0.035 } else { 0.014 };
        slab(s, WHITE, f, [u - half, u + half], [v - thick, v + thick], [0.07, 0.1]);
    }
    for t in [-0.33, 0.33] {
        slab(
            s,
            WHITE,
            f,
            [u + t * half - 0.014, u + t * half + 0.014],
            [foot, top],
            [0.07, 0.095],
        );
    }
}

/// A fluted column with a scrolled head.
fn column(s: &mut Scene, p: Vec2) {
    let at = [p.x, p.y];
    cube(
        s,
        WHITE,
        [p.x - 0.42, p.x + 0.42],
        [FLOOR - 0.01, FLOOR + 0.12],
        [p.y - 0.42, p.y + 0.42],
    );
    lathe(
        s,
        WHITE,
        at,
        &[
            (FLOOR + 0.12, 0.41),
            (FLOOR + 0.22, 0.41),
            (FLOOR + 0.26, 0.36),
            (FLOOR + 0.34, 0.38),
            (FLOOR + 0.38, COLUMN - 0.02),
            (BEAM - 0.42, 0.29),
            (BEAM - 0.4, 0.33),
            (BEAM - 0.25, 0.36),
        ],
        20,
        0.0,
    );
    for i in 0..20 {
        let a = i as f32 / 20.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let (low, high) = (
            Vec3::new(p.x, FLOOR + 0.5, p.y) + out * COLUMN * 0.95,
            Vec3::new(p.x, BEAM - 0.5, p.y) + out * 0.29,
        );
        let way = (high - low).normalize();
        ink(s, C(0xd9d9d3), |batch| {
            batch.tilted_block(
                (low + high) / 2.0,
                way,
                (out - way * out.dot(way)).normalize(),
                Vec3::new(low.distance(high), 0.03, 0.03),
            )
        });
    }
    cube(
        s,
        WHITE,
        [p.x - 0.44, p.x + 0.44],
        [BEAM - 0.12, BEAM + 0.01],
        [p.y - 0.42, p.y + 0.42],
    );
    for (out, deep) in [(Vec3::NEG_Z, 0.8), (Vec3::Z, 0.0)] {
        let f = Face::new(Vec3::new(p.x, 0.0, p.y) + out * 0.4, out);
        for way in [-1.0, 1.0] {
            let centre = [way * 0.36, BEAM - 0.31];
            if deep > 0.0 {
                prism(
                    s,
                    WHITE,
                    f,
                    &circle(centre[0], centre[1], 0.19, 0.0, TAU, 14),
                    [-deep, 0.0],
                );
            }
            ring(s, C(0xcfcfc8), f, centre, 0.1, 0.14, [0.0, 0.015]);
            disc(s, C(0xcfcfc8), f, centre, 0.05, 0.02);
        }
    }
}

/// A run of low iron rail.
fn iron(s: &mut Scene, a: Vec3, b: Vec3, high: f32) {
    let way = (b - a).normalize();
    let f = Face::new((a + b) / 2.0, way.cross(Vec3::Y));
    let half = a.distance(b) / 2.0;
    for v in [0.08, high * 0.72, high - 0.03] {
        slab(s, BLACK, f, [-half, half], [v, v + 0.03], [-0.02, 0.02]);
    }
    let count = (half * 2.0 / 0.16).round().max(1.0) as usize;
    for i in 0..=count {
        let u = -half + half * 2.0 * i as f32 / count as f32;
        slab(s, BLACK, f, [u - 0.01, u + 0.01], [0.0, high], [-0.01, 0.01]);
    }
    for i in 0..count / 2 {
        ring(
            s,
            BLACK,
            f,
            [-half + (i as f32 * 2.0 + 1.0) * half / (count / 2) as f32, high * 0.4],
            0.075,
            0.1,
            [-0.01, 0.01],
        );
    }
}

/// A low roof from the eaves up to a ridge or a flat place, `inset` in from the edge.
fn roof(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [eave, top]: [f32; 2], inset: [f32; 2]) {
    let ring = |dx: f32, dz: f32, y: f32| {
        [
            [x0 + dx, z0 + dz],
            [x1 - dx, z0 + dz],
            [x1 - dx, z1 - dz],
            [x0 + dx, z1 - dz],
        ]
        .map(|[x, z]| Vec3::new(x, y, z))
    };
    let (low, high) = (ring(0.0, 0.0, eave), ring(inset[0], inset[1], top));
    let above = Vec3::new((x0 + x1) / 2.0, 300.0, (z0 + z1) / 2.0);
    for i in 0..4 {
        sheet3(s, ROOF, &[low[i], low[(i + 1) % 4], high[(i + 1) % 4], high[i]], above);
    }
    sheet3(s, ROOF, &high, above);
}

/// White eaves round a part, in two steps.
fn eaves(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [low, high]: [f32; 2], out: f32) {
    let step = low + (high - low) * 0.55;
    cube(
        s,
        WHITE,
        [x0 - out * 0.35, x1 + out * 0.35],
        [low, step],
        [z0 - out * 0.35, z1 + out * 0.35],
    );
    cube(s, WHITE, [x0 - out, x1 + out], [step, high], [z0 - out, z1 + out]);
}

pub fn draw(s: &mut Scene) {
    front(s);
    sides(s);
    roofs(s);
    quarters(s);
}

fn front(s: &mut Scene) {
    let (f, half) = side(MAIN, Vec3::NEG_Z);
    let [door, middle, east] = [DOOR, -428.55, -425.8].map(|x| along(f, x));
    let (low, up) = ([14.4, 16.7], [17.45, 19.3]);
    boards(
        s,
        f,
        [-half, half],
        [FLOOR, BEAM],
        &[
            (door - 0.35, [FLOOR, 16.75]),
            (door + 0.35, [FLOOR, 16.75]),
            (middle, low),
            (east, low),
            (door, up),
            (middle, [17.05, 19.3]),
            (east, up),
        ],
    );
    for p in columns() {
        column(s, p);
    }
    for way in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [way * (half - 0.25) - 0.25, way * (half - 0.25) + 0.25],
            [FLOOR, BEAM - 0.3],
            [0.0, 0.12],
        );
        slab(
            s,
            WHITE,
            f,
            [way * (half - 0.25) - 0.31, way * (half - 0.25) + 0.31],
            [BEAM - 0.3, BEAM],
            [0.0, 0.18],
        );
    }
    for u in [middle, east] {
        window(s, f, u, 0.5, [14.4, 16.7], true);
    }
    for u in [door, east] {
        window(s, f, u, 0.5, [17.45, 19.3], true);
    }
    // The tall window over the porch, and its iron balcony.
    window(s, f, middle, 0.52, [17.05, 19.3], true);
    slab(s, BLACK, f, [middle - 1.15, middle + 1.15], [16.92, 17.0], [0.0, 0.85]);
    let [a, b, c, d] = [
        [middle - 1.1, 0.1],
        [middle - 1.1, 0.8],
        [middle + 1.1, 0.8],
        [middle + 1.1, 0.1],
    ]
    .map(|[u, out]| f.p(u, 17.0, out));
    for (p, q) in [(a, b), (b, c), (c, d)] {
        iron(s, p, q, 0.72);
    }
    for way in [-1.0, 1.0] {
        let g = Face::new(f.p(middle + way * 1.0, 0.0, 0.0), f.right);
        let deep = g.right.dot(f.out);
        bar(s, BLACK, g, [0.0, 16.3], [deep * 0.75, 16.92], 0.05, [-0.03, 0.03]);
        slab(
            s,
            BLACK,
            g,
            [(deep * 0.05).min(0.0), (deep * 0.05).max(0.0)],
            [16.25, 16.92],
            [-0.03, 0.03],
        );
        ring(s, BLACK, g, [deep * 0.2, 16.72], 0.09, 0.12, [-0.02, 0.02]);
    }
    // A lantern between the door and the window.
    let lamp = f.p((door + middle) / 2.0, 0.0, 0.16);
    s.mat(Mat::Metal)
        .block(lamp.with_y(16.32), Vec3::X, Vec3::new(0.2, 0.05, 0.2));
    s.mat(Mat::SignGlow)
        .block(lamp.with_y(16.12), Vec3::X, Vec3::new(0.14, 0.32, 0.14));
    s.mat(Mat::Metal)
        .block(lamp.with_y(15.94), Vec3::X, Vec3::new(0.18, 0.04, 0.18));

    // The white edge of the porch, and openwork in its brick foot.
    let (f, half) = side(PORTICO, Vec3::NEG_Z);
    let step = along(f, DOOR);
    slab(s, WHITE, f, [-half, half], [FLOOR - 0.32, FLOOR - 0.03], [-0.02, 0.03]);
    for u in (0..5).map(|i| along(f, -429.7 + i as f32 * 1.3)) {
        if (u - step).abs() > 1.6 && u.abs() < half - 0.5 {
            slab(s, C(0x2a1712), f, [u - 0.5, u + 0.5], [13.0, 13.62], [-0.12, -0.1]);
            for k in 0..5 {
                for j in 0..3 {
                    let at = [
                        u - 0.4 + k as f32 * 0.2 + (j % 2) as f32 * 0.1 - 0.05,
                        13.1 + j as f32 * 0.21,
                    ];
                    slab(
                        s,
                        BRICK,
                        f,
                        [at[0] - 0.05, at[0] + 0.05],
                        [at[1] - 0.1, at[1] + 0.1],
                        [-0.1, -0.08],
                    );
                }
            }
        }
    }
    for [a, b] in rails() {
        iron(s, Vec3::new(a.x, FLOOR, a.y), Vec3::new(b.x, FLOOR, b.y), 0.75);
    }
}

fn sides(s: &mut Scene) {
    for out in [Vec3::NEG_X, Vec3::X] {
        let (f, half) = side(MAIN, out);
        let at = |z: f32| (z - f.at.z) * f.right.z;
        boards(
            s,
            f,
            [-half, half],
            [13.4, BEAM],
            &[
                (at(8.4), [14.4, 16.5]),
                (at(12.6), [14.4, 16.5]),
                (at(8.4), [17.45, 19.2]),
                (at(12.6), [17.45, 19.2]),
            ],
        );
        for z in [8.4, 12.6] {
            let u = (z - f.at.z) * f.right.z;
            // The stair goes up behind one of them.
            if out == Vec3::NEG_X && z > 10.0 {
                blind(s, f, u, 0.45, [14.4, 16.5], true);
            } else {
                window(s, f, u, 0.45, [14.4, 16.5], true);
            }
            window(s, f, u, 0.45, [17.45, 19.2], true);
        }
        for way in [-1.0, 1.0] {
            slab(
                s,
                WHITE,
                f,
                [way * (half - 0.15) - 0.15, way * (half - 0.15) + 0.15],
                [13.3, BEAM],
                [0.0, 0.06],
            );
        }
        slab(s, BRICK, f, [-half, half], [FOOT, 13.35], [0.0, 0.03]);
        let (f, half) = side(BACK, out);
        boards(
            s,
            f,
            [-half, half],
            [13.5, 20.9],
            &[
                (-1.4, [14.6, 16.5]),
                (1.4, [14.6, 16.5]),
                (-1.4, [18.3, 19.9]),
                (1.4, [18.3, 19.9]),
            ],
        );
        for u in [-1.4, 1.4] {
            window(s, f, u, 0.42, [18.3, 19.9], true);
            if out == Vec3::NEG_X {
                window(s, f, u, 0.42, [14.6, 16.5], true);
            }
        }
    }
    let (f, half) = side(BACK, Vec3::Z);
    boards(
        s,
        f,
        [-half, half],
        [17.4, 20.9],
        &[(-1.9, [18.3, 19.9]), (1.9, [18.3, 19.9])],
    );
    for u in [-1.9, 1.9] {
        window(s, f, u, 0.45, [18.3, 19.9], true);
    }
    for out in [Vec3::NEG_X, Vec3::Z] {
        let (f, half) = side(LOW_BACK, out);
        boards(s, f, [-half, half], [13.6, 16.3], &[]);
        for u in [-half * 0.55, half * 0.55] {
            blind(s, f, u, 0.42, [14.4, 15.9], false);
        }
    }
    // The low rooms on the east, with a door to the garden walk.
    for out in [Vec3::NEG_Z, Vec3::X, Vec3::Z] {
        let (f, half) = side(LOW_SIDE, out);
        boards(s, f, [-half, half], [13.4, 17.5], &[]);
        let doors = out == Vec3::NEG_Z;
        for u in [-half * 0.6, half * 0.6] {
            blind(s, f, u, 0.42, [14.3, 16.2], true);
        }
        if doors {
            let ground = map::ground(Vec2::new(f.at.x, f.at.z - 0.4));
            slab(s, WHITE, f, [-0.6, 0.6], [ground - 0.1, ground + 2.5], [0.0, 0.06]);
            slab(s, BLACK, f, [-0.45, 0.45], [ground, ground + 2.1], [0.06, 0.09]);
            panel(s, PANE, f, [-0.45, 0.45], [ground + 2.15, ground + 2.4], 0.07);
        }
    }
}

fn roofs(s: &mut Scene) {
    // One entablature goes over the house and its porch.
    let whole = [PORTICO[0], PORTICO[1], PORTICO[2], MAIN[3] + 0.05];
    let [x0, z0, x1, z1] = whole;
    cube(s, WHITE, [x0, x1], [BEAM, BEAM + 0.55], [z0, z1]);
    cube(
        s,
        WHITE,
        [x0 - 0.07, x1 + 0.07],
        [BEAM + 0.55, BEAM + 0.66],
        [z0 - 0.07, z1 + 0.07],
    );
    cube(
        s,
        WHITE,
        [x0 - 0.01, x1 + 0.01],
        [BEAM + 0.66, EAVE - 0.4],
        [z0 - 0.01, z1 + 0.01],
    );
    eaves(s, whole, [EAVE - 0.4, EAVE], 0.45);
    let grown = |[x0, z0, x1, z1]: [f32; 4], by: f32| [x0 - by, z0 - by, x1 + by, z1 + by];
    roof(s, grown(whole, 0.45), [EAVE + 0.01, 23.25], [5.15, 5.2]);
    eaves(s, BACK, [21.0, 21.35], 0.3);
    roof(s, grown(BACK, 0.3), [21.36, 21.7], [3.0, 2.4]);
    eaves(s, LOW_BACK, [16.35, 16.6], 0.3);
    roof(s, grown(LOW_BACK, 0.3), [16.61, 17.9], [4.55, 2.55]);
    eaves(s, LOW_SIDE, [17.55, 17.85], 0.3);
    roof(s, grown(LOW_SIDE, 0.3), [17.86, 18.15], [2.0, 2.0]);
}

/// The kitchen with rooms over it, where the people whom the family held in slavery worked and lived.
fn quarters(s: &mut Scene) {
    for out in [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X] {
        let (f, half) = side(QUARTERS, out);
        let long = half > 3.0;
        for &u in if long { [-3.2, 3.2].as_slice() } else { [0.0].as_slice() } {
            for v in [[14.3, 15.9], [17.2, 18.7]] {
                if long || v[0] > 17.0 {
                    window(s, f, u, 0.42, v, true);
                    slab(
                        s,
                        C(0xb9ab97),
                        f,
                        [u - 0.6, u + 0.6],
                        [v[0] - 0.2, v[0] - 0.09],
                        [0.0, 0.1],
                    );
                }
            }
        }
    }
    eaves(s, QUARTERS, [19.2, 19.62], 0.28);
    let [x0, z0, x1, z1] = QUARTERS;
    roof(
        s,
        [x0 - 0.28, z0 - 0.28, x1 + 0.28, z1 + 0.28],
        [19.63, 20.1],
        [2.6, 2.6],
    );
    for x in [x0 + 0.5, x1 - 0.5] {
        cube(s, BRICK, [x - 0.35, x + 0.35], [19.5, 21.4], [31.2, 32.1]);
        cube(s, C(0x74392b), [x - 0.42, x + 0.42], [21.1, 21.25], [31.13, 32.17]);
    }
}
