// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! What stands in the library's rooms. It follows photos, most of them the owner's of December 2026. The study
//! rooms, the meeting room and the Memory Lab are furnished from what the library names. The children's floor and the hall
//! under the skylight are in files of their own.

use super::{rooms::*, *};

/// A row of shelves, along `u` or `v`, with books on the sides that are asked for: towards the other axis's start, and its end.
struct Shelf {
    plan: [f32; 4],
    along_u: bool,
    floor: f32,
    high: f32,
    ends: Mat,
    sides: [bool; 2],
}

/// The colours of the ends of the shelves for adults and for children.
const ENDS: [Mat; 3] = [Mat::Cream, Mat::Yellow, Mat::RedCloth];
const CHILDREN: [Mat; 3] = [Mat::Yellow, Mat::RedCloth, Mat::BlueCloth];

fn shelves() -> Vec<Shelf> {
    let mut all = Vec::new();
    let mut add = |plan: [f32; 4], floor: f32, high: f32, ends: Mat, sides: [bool; 2]| {
        all.push(Shelf {
            plan,
            along_u: plan[2] - plan[0] > plan[3] - plan[1],
            floor,
            high,
            ends,
            sides,
        });
    };
    let both = [true, true];
    // First floor: the genealogy stacks under the reading room, and white shelves round the room in the wing.
    for i in 0..12 {
        let u = -974.0 + i as f32 * 2.05;
        // The last two rows end before the closed room.
        let rows = [[228.3, 232.4], [233.9, 238.2]];
        for &[v0, v1] in &rows[..if u + 0.25 > CLOSED[0] { 1 } else { 2 }] {
            add([u - 0.25, v0, u + 0.25, v1], FIRST, 2.2, Mat::Putty, both);
        }
    }
    add(
        [-975.0, 250.4, -962.4, 250.79],
        FIRST,
        2.1,
        Mat::Trim,
        [true, false],
    );
    // Shelves for old papers along the back of the closed room.
    add(
        [-953.9, 239.6, -950.0, 239.99],
        FIRST,
        2.1,
        Mat::Putty,
        [true, false],
    );
    // Stores for the archives, which are seen from outside only.
    for i in 0..7 {
        let u = -955.8 + i as f32 * 2.6;
        add(
            [u - 0.25, 250.2, u + 0.25, 263.5],
            FIRST,
            2.2,
            Mat::PaintGrey,
            both,
        );
    }
    // Second floor: rows of adult books south and east of the hall under the skylight, end on to it.
    for i in 0..15 {
        let u = -955.6 + i as f32 * 2.0;
        add(
            [u - 0.28, 258.4, u + 0.28, 264.8],
            SECOND,
            2.0,
            ENDS[i % 3],
            both,
        );
    }
    for i in 0..7 {
        let v = 240.8 + i as f32 * 2.3;
        add(
            [-931.4, v - 0.28, -926.4, v + 0.28],
            SECOND,
            2.0,
            ENDS[(i + 1) % 3],
            both,
        );
    }
    // The wall of new books, west of it.
    add(
        [-957.29, 250.0, -956.95, 255.6],
        SECOND,
        1.9,
        Mat::Pine,
        [false, true],
    );
    // Teens, in the north-east corner.
    for v in [229.6, 231.9] {
        add(
            [-930.6, v - 0.25, -926.2, v + 0.25],
            SECOND,
            1.5,
            Mat::Lemon,
            both,
        );
    }
    // Low shelves along the reading room's walls, and four blocks in its middle.
    for [from, to] in [[-975.8, -969.5], [-956.3, -950.2]] {
        add(
            [from, 226.31, to, 226.7],
            SECOND,
            1.2,
            Mat::Pine,
            [false, true],
        );
    }
    add(
        [-968.9, 239.6, -956.9, 239.99],
        SECOND,
        1.2,
        Mat::Pine,
        [true, false],
    );
    add(
        [-976.29, 227.4, -975.9, 239.0],
        SECOND,
        1.2,
        Mat::Pine,
        [false, true],
    );
    for u in [-965.2, -960.6] {
        add(
            [u - 1.2, 232.85, u + 1.2, 233.45],
            SECOND,
            1.6,
            Mat::Stucco,
            both,
        );
    }
    // Third floor: the children's shelves are low, with ends in yellow, red and blue.
    for i in 0..6 {
        let v = 241.5 + i as f32 * 2.4;
        add(
            [-931.2, v - 0.28, -926.6, v + 0.28],
            THIRD,
            1.25,
            CHILDREN[i % 3],
            both,
        );
    }
    for i in 0..2 {
        let u = -931.0 + i as f32 * 2.0;
        add(
            [u - 0.28, 257.8, u + 0.28, 264.6],
            THIRD,
            1.25,
            CHILDREN[2 - i],
            both,
        );
    }
    add(
        [-924.95, 240.5, -924.51, 257.0],
        THIRD,
        0.95,
        Mat::Pine,
        [true, false],
    );
    all
}

/// A table on two legs.
pub(super) fn table(m: &mut Model, [u0, v0, u1, v1]: [f32; 4], floor: f32, high: f32, mat: Mat) {
    m.solid(
        mat,
        FRAME.rect([u0, v0, u1, v1]),
        floor + high - 0.05,
        floor + high,
    );
    let long = u1 - u0 > v1 - v0;
    for end in [0.12, 0.88] {
        let leg = if long {
            let u = u0 + (u1 - u0) * end;
            [u - 0.04, v0 + 0.1, u + 0.04, v1 - 0.1]
        } else {
            let v = v0 + (v1 - v0) * end;
            [u0 + 0.1, v - 0.04, u1 - 0.1, v + 0.04]
        };
        m.solid(Mat::Steel, FRAME.rect(leg), floor, floor + high - 0.05);
    }
}

/// A chair with its back on the side that `back` points to.
pub(super) fn chair(
    m: &mut Model,
    [u, v]: [f32; 2],
    back: [f32; 2],
    floor: f32,
    seat: f32,
    mat: Mat,
) {
    m.solid(
        mat,
        FRAME.rect([u - 0.22, v - 0.22, u + 0.22, v + 0.22]),
        floor + seat - 0.05,
        floor + seat,
    );
    let (bu, bv) = (u + back[0] * 0.21, v + back[1] * 0.21);
    let (du, dv) = if back[0] == 0.0 {
        (0.22, 0.02)
    } else {
        (0.02, 0.22)
    };
    m.solid(
        mat,
        FRAME.rect([bu - du, bv - dv, bu + du, bv + dv]),
        floor + seat + 0.12,
        floor + seat + 0.42,
    );
    for (a, b) in [(-0.19, -0.19), (0.19, -0.19), (-0.19, 0.19), (0.19, 0.19)] {
        let behind = a * back[0] + b * back[1] > 0.0;
        m.show(
            Mat::Steel,
            FRAME.rect([u + a - 0.015, v + b - 0.015, u + a + 0.015, v + b + 0.015]),
            floor,
            floor + if behind { seat + 0.42 } else { seat - 0.05 },
        );
    }
}

/// A row of places with a computer each, along `u` or `v`. It stands at `at`, and is used from the side `way` of it.
#[allow(clippy::too_many_arguments)]
pub(super) fn computers(
    m: &mut Model,
    along_u: bool,
    at: f32,
    [from, to]: [f32; 2],
    way: f32,
    count: usize,
    floor: f32,
    seat: f32,
    chairs: Mat,
) {
    let rect = |[a, x0, b, x1]: [f32; 4]| {
        FRAME.rect(if along_u {
            [x0, a, x1, b]
        } else {
            [a, x0, b, x1]
        })
    };
    let turned = |a: f32, x: f32| if along_u { [x, a] } else { [a, x] };
    let high = seat + 0.29;
    let edge = at + way * 0.6;
    m.solid(
        Mat::Pine,
        rect([at.min(edge), from, at.max(edge), to]),
        floor + high - 0.04,
        floor + high,
    );
    m.solid(
        Mat::Pine,
        rect([at - 0.02, from, at + 0.02, to]),
        floor,
        floor + high + 0.3,
    );
    for i in 0..count {
        let x = from + (to - from) * (i as f32 + 0.5) / count as f32;
        let screen = at + way * 0.16;
        m.show(
            Mat::BlackCar,
            rect([screen - 0.02, x - 0.26, screen + 0.02, x + 0.26]),
            floor + high + 0.12,
            floor + high + 0.44,
        );
        m.show(
            Mat::BlackCar,
            rect([screen - 0.06, x - 0.08, screen + 0.06, x + 0.08]),
            floor + high,
            floor + high + 0.14,
        );
        m.show(
            Mat::BlueCar,
            rect([
                screen + way * 0.02 - 0.005,
                x - 0.24,
                screen + way * 0.02 + 0.005,
                x + 0.24,
            ]),
            floor + high + 0.14,
            floor + high + 0.42,
        );
        m.show(
            Mat::BlackCar,
            rect([
                at + way * 0.42 - 0.08,
                x - 0.22,
                at + way * 0.42 + 0.08,
                x + 0.22,
            ]),
            floor + high,
            floor + high + 0.02,
        );
        chair(
            m,
            turned(at + way * 0.85, x),
            turned(way, 0.0),
            floor,
            seat,
            chairs,
        );
    }
}

/// A closed ring of counter that the staff sit in.
fn desk(m: &mut Model, [u0, v0, u1, v1]: [f32; 4], floor: f32, front: Mat) {
    for part in [
        [u0, v0, u1, v0 + 0.6],
        [u0, v1 - 0.6, u1, v1],
        [u0, v0 + 0.6, u0 + 0.6, v1 - 0.6],
        [u1 - 0.6, v0 + 0.6, u1, v1 - 0.6],
    ] {
        m.solid(front, FRAME.rect(part), floor, floor + 0.98);
        m.solid(Mat::Charcoal, FRAME.rect(part), floor + 0.98, floor + 1.03);
    }
    let v = (v0 + v1) / 2.0;
    for u in [u0 + 1.0, u1 - 1.0] {
        chair(m, [u, v], [0.0, 1.0], floor, 0.46, Mat::Charcoal);
        m.show(
            Mat::BlackCar,
            FRAME.rect([u - 0.28, v0 + 0.3, u + 0.28, v0 + 0.34]),
            floor + 1.12,
            floor + 1.46,
        );
        m.show(
            Mat::BlackCar,
            FRAME.rect([u - 0.08, v0 + 0.25, u + 0.08, v0 + 0.39]),
            floor + 1.03,
            floor + 1.14,
        );
    }
}

/// An easy chair, facing away from `back`.
pub(super) fn armchair(m: &mut Model, [u, v]: [f32; 2], back: [f32; 2], floor: f32, mat: Mat) {
    m.solid(
        mat,
        FRAME.rect([u - 0.38, v - 0.38, u + 0.38, v + 0.38]),
        floor,
        floor + 0.42,
    );
    let (bu, bv) = (u + back[0] * 0.3, v + back[1] * 0.3);
    let (du, dv) = if back[0] == 0.0 {
        (0.38, 0.08)
    } else {
        (0.08, 0.38)
    };
    m.solid(
        mat,
        FRAME.rect([bu - du, bv - dv, bu + du, bv + dv]),
        floor + 0.42,
        floor + 0.88,
    );
}

pub(super) fn build(m: &mut Model) {
    for shelf in shelves() {
        let [u0, v0, u1, v1] = shelf.plan;
        let top = shelf.floor + shelf.high;
        // The dark back of the shelves is well behind the books, so that the two do not flicker.
        m.solid(
            Mat::Charcoal,
            FRAME.rect([u0 + 0.06, v0 + 0.06, u1 - 0.06, v1 - 0.06]),
            shelf.floor,
            top - 0.03,
        );
        m.solid(shelf.ends, FRAME.rect(shelf.plan), top - 0.03, top);
        let ends = if shelf.along_u {
            [[u0, v0, u0 + 0.03, v1], [u1 - 0.03, v0, u1, v1]]
        } else {
            [[u0, v0, u1, v0 + 0.03], [u0, v1 - 0.03, u1, v1]]
        };
        for end in ends {
            m.solid(shelf.ends, FRAME.rect(end), shelf.floor, top);
        }
    }
    first(m);
    second(m);
    reading_room(m);
}

fn first(m: &mut Model) {
    let rect = |plan: [f32; 4]| FRAME.rect(plan);
    // The lobby: a mat, the desk for loans by the doors, photo panels and machines on the north wall, and a bench.
    m.show(
        Mat::Charcoal,
        rect([-926.0, DOOR - 1.9, -924.6, DOOR + 1.9]),
        FIRST,
        FIRST + 0.012,
    );
    desk(m, [-929.9, 227.9, -926.3, 230.9], FIRST, Mat::BlueCloth);
    for u in [-936.2, -932.2, -931.1] {
        m.solid(
            Mat::Charcoal,
            rect([u - 0.3, 227.45, u + 0.3, 228.0]),
            FIRST,
            FIRST + 1.0,
        );
        m.show(
            Mat::BlackCar,
            rect([u - 0.25, 227.7, u + 0.25, 227.75]),
            FIRST + 1.05,
            FIRST + 1.5,
        );
        m.show(
            Mat::BlueCar,
            rect([u - 0.22, 227.75, u + 0.22, 227.76]),
            FIRST + 1.08,
            FIRST + 1.47,
        );
        m.show(
            Mat::Charcoal,
            rect([u - 0.04, 227.68, u + 0.04, 227.76]),
            FIRST + 1.0,
            FIRST + 1.05,
        );
    }
    m.solid(
        Mat::Maroon,
        rect([-927.4, 238.35, -925.4, 238.85]),
        FIRST,
        FIRST + 0.45,
    );
    // A table with eight sides for new books.
    let eight = |radius: f32| -> Vec<[f32; 2]> {
        FRAME.outline(
            &(0..8)
                .map(|i| {
                    let (sin, cos) = ((i as f32 + 0.5) * std::f32::consts::FRAC_PI_4).sin_cos();
                    [-934.6 + radius * cos, 235.9 + radius * sin]
                })
                .collect::<Vec<_>>(),
        )
    };
    m.solid(Mat::OakFloor, eight(0.35), FIRST, FIRST + 0.7);
    m.solid(Mat::OakFloor, eight(0.7), FIRST + 0.7, FIRST + 0.76);
    m.solid(Mat::OakFloor, eight(0.3), FIRST + 0.76, FIRST + 0.95);
    for i in 0..8 {
        let (sin, cos) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let (u, v) = (-934.6 + 0.48 * cos, 235.9 + 0.48 * sin);
        m.show(
            [Mat::Coral, Mat::Navy, Mat::Butter, Mat::Teal][i % 4],
            rect([u - 0.1, v - 0.08, u + 0.1, v + 0.08]),
            FIRST + 0.76,
            FIRST + 0.8,
        );
    }
    // Two carts of books on their way back to the shelves.
    for v in [234.3, 236.6] {
        for y in [0.2, 0.65, 1.05] {
            m.solid(
                Mat::Pine,
                rect([-936.7, v - 0.45, -936.3, v + 0.45]),
                FIRST + y - 0.03,
                FIRST + y,
            );
        }
        for end in [-0.45, 0.42] {
            m.solid(
                Mat::Pine,
                rect([-936.7, v + end, -936.3, v + end + 0.03]),
                FIRST + 0.08,
                FIRST + 1.1,
            );
        }
        for (i, y) in [0.2, 0.65].into_iter().enumerate() {
            for k in 0..6 {
                let a = v - 0.4 + k as f32 * 0.13;
                m.show(
                    [Mat::Maroon, Mat::Navy, Mat::Ivy, Mat::Butter][(k + i) % 4],
                    rect([-936.65, a, -936.36, a + 0.12]),
                    FIRST + y,
                    FIRST + y + 0.24 + 0.02 * (k % 3) as f32,
                );
            }
        }
    }
    // The meeting room: tables in a ring.
    for plan in [
        [-931.4, 242.6, -926.2, 243.4],
        [-931.4, 246.4, -926.2, 247.2],
    ] {
        table(m, plan, FIRST, 0.74, Mat::Pine);
        for i in 0..5 {
            let side = if plan[1] < 245.0 { -1.0 } else { 1.0 };
            chair(
                m,
                [
                    -930.9 + i as f32 * 1.05,
                    (plan[1] + plan[3]) / 2.0 + side * 0.7,
                ],
                [0.0, side],
                FIRST,
                0.45,
                Mat::BlueCloth,
            );
        }
    }
    // Desks of the staff behind the closed door.
    for v in [258.4, 262.8] {
        table(m, [-934.0, v, -927.0, v + 0.8], FIRST, 0.74, Mat::Pine);
    }

    // Before the genealogy room: a dark cabinet, a bust on its stone, and the fountain for drinking.
    m.solid(
        Mat::OakFloor,
        rect([-956.4, 240.41, -954.6, 240.95]),
        FIRST,
        FIRST + 1.9,
    );
    m.solid(
        Mat::Stone,
        rect([-951.6, 245.7, -951.1, 246.2]),
        FIRST,
        FIRST + 1.15,
    );
    m.solid(
        Mat::Steel,
        rect([-957.68, 247.6, -957.3, 248.1]),
        FIRST + 0.6,
        FIRST + 0.95,
    );
    m.solid(
        Mat::Steel,
        rect([-957.68, 247.75, -957.45, 247.95]),
        FIRST,
        FIRST + 0.6,
    );

    // The genealogy room: long oak tables with bankers' chairs, the desk, and glass cases.
    for v in [243.9, 247.4] {
        for u in [-971.9, -967.6] {
            table(
                m,
                [u - 1.6, v - 0.55, u + 1.6, v + 0.55],
                FIRST,
                0.76,
                Mat::Pine,
            );
            for side in [-1.0, 1.0] {
                for k in [-1.0, 0.0, 1.0] {
                    chair(
                        m,
                        [u + k, v + side * 0.8],
                        [0.0, side],
                        FIRST,
                        0.45,
                        Mat::Pine,
                    );
                }
            }
        }
    }
    m.solid(
        Mat::OakFloor,
        rect([-963.9, 246.6, -963.2, 249.4]),
        FIRST,
        FIRST + 1.05,
    );
    m.solid(
        Mat::OakFloor,
        rect([-970.2, 240.41, -967.6, 240.95]),
        FIRST,
        FIRST + 0.85,
    );
    m.solid(
        Mat::ClearGlass,
        rect([-970.2, 240.41, -967.6, 240.95]),
        FIRST + 0.85,
        FIRST + 1.25,
    );
    for i in 0..5 {
        let u = -969.9 + i as f32 * 0.5;
        m.show(
            [Mat::Butter, Mat::Maroon, Mat::Putty][i % 3],
            rect([u, 240.55, u + 0.3, 240.8]),
            FIRST + 0.85,
            FIRST + 0.89,
        );
    }
    // The table with green seats among the stacks.
    table(
        m,
        [-964.4, 223.9, -961.4, 224.9],
        FIRST,
        0.76,
        Mat::OakFloor,
    );
    for u in [-963.7, -962.1] {
        chair(m, [u, 225.2], [0.0, 1.0], FIRST, 0.46, Mat::Ivy);
    }
    // The closed room: a table to spread papers on, with a chair on each side.
    table(
        m,
        [-952.6, 236.6, -950.9, 237.5],
        FIRST,
        0.76,
        Mat::OakFloor,
    );
    chair(m, [-951.4, 236.35], [0.0, -1.0], FIRST, 0.46, Mat::Pine);
    chair(m, [-952.1, 237.75], [0.0, 1.0], FIRST, 0.46, Mat::Pine);
}

fn second(m: &mut Model) {
    let rect = |plan: [f32; 4]| FRAME.rect(plan);
    let counter = |m: &mut Model, parts: &[[f32; 4]], front: Mat| {
        for &part in parts {
            m.solid(front, FRAME.rect(part), SECOND, SECOND + 1.0);
            m.solid(
                Mat::PaintGrey,
                FRAME.rect(part),
                SECOND + 1.0,
                SECOND + 1.05,
            );
        }
    };
    // Reference: a blue counter against the core, and two copiers.
    counter(
        m,
        &[
            [-952.8, 241.3, -952.1, 244.3],
            [-952.1, 241.3, -950.2, 241.9],
            [-952.1, 243.7, -950.2, 244.3],
        ],
        Mat::BlueCloth,
    );
    chair(m, [-951.2, 242.8], [1.0, 0.0], SECOND, 0.46, Mat::Charcoal);
    for v in [244.75, 245.55] {
        m.solid(
            Mat::Putty,
            rect([-950.95, v - 0.35, -950.25, v + 0.35]),
            SECOND,
            SECOND + 0.95,
        );
        m.show(
            Mat::Charcoal,
            rect([-950.9, v - 0.3, -950.3, v + 0.3]),
            SECOND + 0.95,
            SECOND + 1.08,
        );
    }
    // The way to Teens: computers under the recess's window, and across from them the long counter of the reference staff.
    computers(
        m,
        true,
        230.85,
        [-949.2, -944.0],
        1.0,
        5,
        SECOND,
        0.45,
        Mat::Charcoal,
    );
    counter(
        m,
        &[
            [-948.2, 236.6, -940.2, 237.2],
            [-948.2, 237.2, -947.6, 239.0],
            [-940.8, 237.2, -940.2, 239.0],
        ],
        Mat::OakFloor,
    );
    for u in [-946.0, -942.4] {
        chair(m, [u, 237.9], [0.0, 1.0], SECOND, 0.46, Mat::Charcoal);
        m.show(
            Mat::BlackCar,
            rect([u - 0.28, 237.0, u + 0.28, 237.04]),
            SECOND + 1.12,
            SECOND + 1.46,
        );
        m.show(
            Mat::BlackCar,
            rect([u - 0.08, 236.95, u + 0.08, 237.09]),
            SECOND + 1.05,
            SECOND + 1.14,
        );
    }
    // West of the planters: towers of new books, a round table, and a flag in the corner by the brick.
    for v in [251.6, 254.3] {
        for (i, half) in [0.6, 0.45, 0.3].into_iter().enumerate() {
            let y = SECOND + 0.45 * i as f32;
            m.solid(
                Mat::Pine,
                rect([-954.1 - half, v - half, -954.1 + half, v + half]),
                y,
                y + 0.42,
            );
            m.solid(
                Mat::OakFloor,
                rect([
                    -954.13 - half,
                    v - half - 0.03,
                    -954.07 + half,
                    v + half + 0.03,
                ]),
                y + 0.42,
                y + 0.45,
            );
        }
    }
    m.solid(
        Mat::Steel,
        rect([-950.75, 247.3, -950.71, 247.34]),
        SECOND + 0.06,
        SECOND + 2.3,
    );
    m.solid(
        Mat::Gold,
        rect([-950.88, 247.17, -950.58, 247.47]),
        SECOND,
        SECOND + 0.06,
    );
    // East of them: black easy chairs round small tables.
    for [u, v] in [[-937.0, 251.5], [-937.0, 254.8]] {
        table(
            m,
            [u - 0.4, v - 0.4, u + 0.4, v + 0.4],
            SECOND,
            0.5,
            Mat::OakFloor,
        );
        for side in [-1.0, 1.0] {
            armchair(m, [u + side * 1.2, v], [side, 0.0], SECOND, Mat::Charcoal);
        }
    }
    // Teens: a table by the shelves, and seats by the windows.
    table(m, [-934.9, 230.0, -932.9, 231.2], SECOND, 0.74, Mat::Pine);
    for u in [-934.4, -933.4] {
        for side in [-1.0, 1.0] {
            chair(
                m,
                [u, 230.6 + side * 0.8],
                [0.0, side],
                SECOND,
                0.45,
                Mat::Lemon,
            );
        }
    }
    for v in [235.0, 236.6] {
        armchair(m, [-925.4, v], [1.0, 0.0], SECOND, Mat::Purple);
    }

    // The lab: 26 computers, back to back along one long table.
    for way in [-1.0, 1.0] {
        computers(
            m,
            true,
            243.6 + way * 0.02,
            [-973.4, -961.7],
            way,
            13,
            SECOND,
            0.45,
            Mat::Charcoal,
        );
    }
    // Two desks with a computer in each study room.
    for u in studies() {
        computers(
            m,
            true,
            250.7,
            [u - 1.2, u + 1.2],
            -1.0,
            2,
            SECOND,
            0.45,
            Mat::Charcoal,
        );
    }
    // The Memory Lab's machines for old tapes and pictures.
    m.solid(
        Mat::Pine,
        FRAME.rect([-964.6, 250.1, -958.0, 250.79]),
        SECOND,
        SECOND + 0.75,
    );
    for (i, u) in [-964.0, -962.9, -961.8, -960.7, -959.6, -958.6]
        .into_iter()
        .enumerate()
    {
        let high = [0.18, 0.42, 0.12, 0.3, 0.42, 0.16][i];
        m.show(
            [Mat::Charcoal, Mat::BlackCar, Mat::Steel][i % 3],
            FRAME.rect([u - 0.25, 250.3, u + 0.25, 250.65]),
            SECOND + 0.75,
            SECOND + 0.75 + high,
        );
    }
    for u in [-963.0, -960.2] {
        chair(m, [u, 249.7], [0.0, -1.0], SECOND, 0.45, Mat::Teal);
    }
}

/// The reading room's round-ended tables: the middle of each.
fn reading_tables() -> impl Iterator<Item = [f32; 2]> {
    [-972.2, -968.4, -957.4, -953.4]
        .into_iter()
        .flat_map(|u| [229.9, 236.3].map(|v| [u, v]))
}
const TABLE: [f32; 2] = [1.3, 0.55];

fn reading_room(m: &mut Model) {
    for [u, v] in reading_tables() {
        let [long, wide] = TABLE;
        let corners: Vec<[f32; 2]> = (0..16)
            .map(|i| {
                let (sin, cos) = ((i as f32 + 0.5) * std::f32::consts::TAU / 16.0).sin_cos();
                [
                    u + (long - wide) * cos.signum() + wide * cos,
                    v + wide * sin,
                ]
            })
            .collect();
        m.solid(
            Mat::Butter,
            FRAME.outline(&corners),
            SECOND + 0.7,
            SECOND + 0.75,
        );
        for side in [-0.75, 0.75] {
            m.solid(
                Mat::Steel,
                FRAME.rect([u + side - 0.05, v - 0.2, u + side + 0.05, v + 0.2]),
                SECOND,
                SECOND + 0.7,
            );
        }
        // The low divider with its sockets.
        m.show(
            Mat::Trim,
            FRAME.rect([u - 0.9, v - 0.02, u + 0.9, v + 0.02]),
            SECOND + 0.75,
            SECOND + 1.05,
        );
        for side in [-1.0, 1.0] {
            for k in [-0.5, 0.5] {
                chair(
                    m,
                    [u + k, v + side * 0.8],
                    [0.0, side],
                    SECOND,
                    0.45,
                    Mat::Pine,
                );
            }
        }
    }
    // The sills under the dark arches stop a player.
    for (_, bay) in READING_BAYS
        .into_iter()
        .enumerate()
        .filter(|(i, _)| ![1, 5].contains(i))
    {
        m.solid(
            Mat::Lemon,
            FRAME.rect([bay - 1.2, 239.83, bay + 1.2, 239.99]),
            SECOND + 1.13,
            SECOND + 1.24,
        );
    }
    // The alcove for Sidney Lanier: his bust on a stone between two cases of books.
    m.solid(
        Mat::Stone,
        FRAME.rect([-965.75, 223.35, -965.25, 223.85]),
        SECOND,
        SECOND + 1.2,
    );
    for [a, b] in [[-968.0, -966.6], [-960.0, -957.8]] {
        m.solid(
            Mat::OakFloor,
            FRAME.rect([a, 225.3, b, 225.89]),
            SECOND,
            SECOND + 0.95,
        );
    }
    armchair(m, [-958.1, 224.4], [1.0, 0.0], SECOND, Mat::Maroon);
}

/// The spines of the books on one side of a row of shelves.
fn books(s: &mut Scene, shelf: &Shelf, ahead: bool) {
    const SPINES: [Mat; 9] = [
        Mat::Maroon,
        Mat::Navy,
        Mat::Ivy,
        Mat::Putty,
        Mat::OakFloor,
        Mat::BlueCloth,
        Mat::Butter,
        Mat::PaintGrey,
        Mat::Terracotta,
    ];
    let [u0, v0, u1, v1] = shelf.plan;
    let (front, [from, to]) = if shelf.along_u {
        (
            Front::at_v(&FRAME, if ahead { v1 } else { v0 }, ahead),
            [u0, u1],
        )
    } else {
        (
            Front::at_u(&FRAME, if ahead { u1 } else { u0 }, ahead),
            [v0, v1],
        )
    };
    let rows = (shelf.high / 0.36).round().max(1.0) as usize;
    let step = (shelf.high - 0.12) / rows as f32;
    for row in 0..rows {
        let foot = shelf.floor + 0.09 + row as f32 * step;
        s.on_front(
            shelf.ends,
            front,
            (from + to) / 2.0,
            (foot - 0.025, foot),
            to - from - 0.06,
            -0.06,
            0.06,
        );
        let mut along = from + 0.05;
        while along < to - 0.12 {
            let wide = (0.12 + s.random() * 0.3).min(to - 0.05 - along);
            let tall = step * (0.62 + s.random() * 0.26);
            let mat = SPINES[(s.random() * SPINES.len() as f32) as usize % SPINES.len()];
            let at = |x: f32, y: f32| front.face.at(front.aside(x), y, -0.022);
            if s.random() > 0.08 {
                s.mat(mat).quad(
                    [
                        at(along, foot),
                        at(along + wide, foot),
                        at(along + wide, foot + tall),
                        at(along, foot + tall),
                    ],
                    front.face.out,
                );
            }
            along += wide + 0.012;
        }
    }
    // Uprights between one bay and the next.
    let bays = ((to - from) / 0.9).round() as usize;
    for i in 1..bays {
        s.on_front(
            shelf.ends,
            front,
            from + (to - from) * i as f32 / bays as f32,
            (shelf.floor, shelf.floor + shelf.high - 0.03),
            0.03,
            -0.06,
            0.058,
        );
    }
}

/// A head and shoulders on a block, `y` up.
fn bust(s: &mut Scene, mat: Mat, [u, v]: [f32; 2], y: f32) {
    let p = FRAME.at(u, v);
    let at = |up: f32| Vec3::new(p.x, y + up, p.y);
    s.shaft(mat, p, (y, y + 0.1), (0.13, 0.1));
    s.mat(mat).tuft(at(0.2), Vec3::new(0.24, 0.14, 0.2));
    s.shaft(mat, p, (y + 0.26, y + 0.4), (0.07, 0.06));
    s.mat(mat).tuft(at(0.5), Vec3::new(0.11, 0.15, 0.12));
}

pub(super) fn draw(s: &mut Scene) {
    for shelf in shelves() {
        for (ahead, wanted) in [false, true].into_iter().zip(shelf.sides) {
            if wanted {
                books(s, &shelf, ahead);
            }
        }
    }
    bust(s, Mat::Metal, [-951.35, 245.95], FIRST + 1.15);
    bust(s, Mat::Copper, [-965.5, 223.6], SECOND + 1.2);
    rooms::rails(s);
    signs(s);
    vault(s);
    reading_walls(s);
}

/// Words on a wall that runs along `u` or `v`, black or in another colour.
pub(super) fn words(
    s: &mut Scene,
    front: Front,
    along: f32,
    y: f32,
    text: &str,
    mat: Mat,
    pixel: f32,
) {
    s.letters(
        mat,
        text,
        front.face.at(front.aside(along), y, 0.012),
        front.face.right,
        front.face.out,
        pixel,
    );
}

/// A board with words on it.
pub(super) fn board(
    s: &mut Scene,
    front: Front,
    along: f32,
    y: f32,
    text: &str,
    mat: Mat,
    pixel: f32,
) {
    let wide = (text.len() as f32 * 6.0 + 5.0) * pixel;
    s.on_front(
        mat,
        front,
        along,
        (y - pixel * 6.5, y + pixel * 6.5),
        wide,
        -0.03,
        0.04,
    );
    words(s, front, along, y, text, Mat::WhitePaint, pixel);
}

fn signs(s: &mut Scene) {
    let floors = [FIRST, SECOND, THIRD];
    // The lift is in the north side of the core, and the stair's doors are across from it.
    let hall = Front::at_v(&FRAME, RISERS[1], false);
    let stair = Front::at_v(&FRAME, STAIR_WALL + 0.075, true);
    for (i, floor) in floors.into_iter().enumerate() {
        s.on_front(
            Mat::Steel,
            hall,
            LIFT,
            (floor, floor + 2.15),
            1.3,
            0.0,
            0.03,
        );
        s.on_front(
            Mat::Charcoal,
            hall,
            LIFT,
            (floor, floor + 2.1),
            0.02,
            0.03,
            0.01,
        );
        s.on_front(
            Mat::Steel,
            hall,
            LIFT - 0.85,
            (floor + 1.0, floor + 1.25),
            0.1,
            0.0,
            0.02,
        );
        board(s, hall, LIFT, floor + 2.4, "ELEVATOR", Mat::Navy, 0.016);
        board(
            s,
            stair,
            STAIR_DOOR,
            floor + 2.4,
            [
                "STAIRS FIRST FLOOR",
                "STAIRS SECOND FLOOR",
                "STAIRS THIRD FLOOR",
            ][i],
            Mat::Navy,
            0.012,
        );
        // Doors that stay shut are drawn on the wall: on the first floor at the hall's end, and over it in the short hall.
        for (k, name) in ["WOMEN", "MEN"].into_iter().enumerate() {
            let (front, along) = if i == 0 {
                (Front::at_u(&FRAME, -947.2, false), [240.6, 242.6][k])
            } else {
                (Front::at_v(&FRAME, RESTROOMS[[3, 1][k]], k == 1), -935.4)
            };
            s.on_front(
                Mat::Pine,
                front,
                along,
                (floor, floor + 2.1),
                0.95,
                0.0,
                0.04,
            );
            s.on_front(
                Mat::Steel,
                front,
                along + 0.35,
                (floor + 0.95, floor + 1.05),
                0.12,
                0.04,
                0.05,
            );
            board(s, front, along, floor + 2.35, name, Mat::Navy, 0.016);
        }
        if i > 0 {
            board(
                s,
                Front::at_u(&FRAME, RISERS[2], true),
                244.5,
                floor + 2.45,
                "RESTROOMS",
                Mat::Navy,
                0.018,
            );
        }
    }
    // What is on each floor, beside the lift.
    for (k, line) in [
        "1 CIRCULATION, GENEALOGY, ARCHIVES",
        "2 ADULTS, TEENS, REFERENCE, COMPUTERS",
        "3 CHILDREN",
    ]
    .into_iter()
    .enumerate()
    {
        board(
            s,
            hall,
            -944.6,
            FIRST + 1.95 - k as f32 * 0.2,
            line,
            Mat::Navy,
            0.012,
        );
    }
    // The lobby: the desk, the photo panels, dark doors in the south wall, and the compass in the carpet.
    board(
        s,
        Front::at_v(&FRAME, 230.9, true),
        -928.1,
        FIRST + 0.6,
        "CHECK OUT",
        Mat::Navy,
        0.028,
    );
    let north = Front::at_v(&FRAME, 227.4, true);
    for (u, wide) in [(-936.2, 0.8), (-931.65, 1.7)] {
        s.on_front(
            Mat::Charcoal,
            north,
            u,
            (FIRST + 1.65, FIRST + 2.5),
            wide,
            0.0,
            0.03,
        );
        s.on_front(
            Mat::Sage,
            north,
            u,
            (FIRST + 1.7, FIRST + 2.45),
            wide - 0.1,
            0.03,
            0.005,
        );
    }
    let south = Front::at_v(&FRAME, RISERS[1], false);
    s.on_front(
        Mat::OakFloor,
        south,
        -934.4,
        (FIRST, FIRST + 2.1),
        0.95,
        0.0,
        0.04,
    );
    s.on_front(
        Mat::Steel,
        south,
        -934.05,
        (FIRST + 0.95, FIRST + 1.05),
        0.12,
        0.04,
        0.05,
    );
    board(
        s,
        south,
        -934.4,
        FIRST + 2.35,
        "STAFF ONLY",
        Mat::Navy,
        0.016,
    );
    board(
        s,
        south,
        -930.0,
        FIRST + 2.5,
        "MEETING ROOM",
        Mat::Navy,
        0.018,
    );
    compass(s, [-931.0, 234.4]);
    // The metal letters on the oak door's screen.
    let screen = Front::at_u(&FRAME, SCREEN + 0.05, true);
    s.on_front(
        Mat::Charcoal,
        screen,
        SCREEN_DOOR,
        (FIRST + 2.72, FIRST + 2.98),
        3.0,
        0.0,
        0.03,
    );
    s.letters(
        Mat::SilverCar,
        "GENEALOGY / ARCHIVES",
        screen
            .face
            .at(screen.aside(SCREEN_DOOR), FIRST + 2.85, 0.04),
        screen.face.right,
        screen.face.out,
        0.02,
    );
    // The wires in its glass.
    for side in [-1.0, 1.0] {
        for i in 1..16 {
            s.on_front(
                Mat::Steel,
                screen,
                SCREEN_DOOR + side * (0.5 + i as f32 * 0.094),
                (FIRST, FIRST + 2.7),
                0.004,
                -0.05,
                0.004,
            );
        }
        for i in 1..28 {
            let y = FIRST + i as f32 * 0.096;
            s.on_front(
                Mat::Steel,
                screen,
                SCREEN_DOOR + side * 1.25,
                (y, y + 0.004),
                1.5,
                -0.05,
                0.004,
            );
        }
    }
    // Framed pictures round the genealogy room.
    let old = Front::at_v(&FRAME, 240.4, true);
    for (i, u) in [
        -975.0, -974.2, -970.0, -969.1, -968.2, -967.3, -963.4, -962.5,
    ]
    .into_iter()
    .enumerate()
    {
        s.on_front(
            Mat::OakFloor,
            old,
            u,
            (FIRST + 1.5, FIRST + 2.1),
            0.5,
            0.0,
            0.03,
        );
        s.on_front(
            [Mat::Butter, Mat::Sage, Mat::Putty][i % 3],
            old,
            u,
            (FIRST + 1.56, FIRST + 2.04),
            0.38,
            0.03,
            0.005,
        );
    }
    // The second floor.
    board(
        s,
        Front::at_u(&FRAME, LAB_EAST + 0.075, true),
        LAB_DOOR,
        SECOND + 2.45,
        "COMPUTER LAB",
        Mat::Navy,
        0.022,
    );
    let studies_front = Front::at_v(&FRAME, STUDIES - 0.075, false);
    for (i, u) in studies().into_iter().enumerate() {
        board(
            s,
            studies_front,
            u,
            SECOND + 2.4,
            &format!("STUDY {}", i + 1),
            Mat::Navy,
            0.016,
        );
    }
    board(
        s,
        studies_front,
        -960.4,
        SECOND + 2.45,
        "MEMORY LAB",
        Mat::Teal,
        0.018,
    );
    words(
        s,
        Front::at_v(&FRAME, 236.6, false),
        -944.2,
        SECOND + 0.6,
        "REFERENCE SERVICES",
        Mat::Trim,
        0.03,
    );
    words(
        s,
        Front::at_u(&FRAME, LOBBY_WEST - 0.075, false),
        235.6,
        SECOND + 2.75,
        "TEENS",
        Mat::Purple,
        0.06,
    );
    words(
        s,
        Front::at_u(&FRAME, -957.3, true),
        252.8,
        SECOND + 2.3,
        "NEW BOOKS",
        Mat::Navy,
        0.05,
    );
    // The numbers on the ends of the rows, and the plaques in the lab.
    for i in 0..15 {
        board(
            s,
            Front::at_v(&FRAME, 258.4, false),
            -955.6 + i as f32 * 2.0,
            SECOND + 1.7,
            &(56 - i).to_string(),
            Mat::Navy,
            0.014,
        );
    }
    for i in 0..7 {
        board(
            s,
            Front::at_u(&FRAME, -931.4, false),
            240.8 + i as f32 * 2.3,
            SECOND + 1.7,
            &(41 - i).to_string(),
            Mat::Navy,
            0.014,
        );
    }
    // The flag on its pole by the brick.
    let pole = FRAME.at(-950.73, 247.32);
    for (i, mat) in [Mat::RedCloth, Mat::Trim, Mat::RedCloth, Mat::Navy]
        .into_iter()
        .enumerate()
    {
        s.mat(mat).block(
            Vec3::new(pole.x - 0.03 - 0.05 * i as f32, SECOND + 1.6, pole.y + 0.05),
            Vec3::X,
            Vec3::new(0.05, 1.1, 0.12),
        );
    }
}

/// Where the lift is, near the children's desk.
const LIFT: f32 = -938.4;

/// The star with eight points in a red ring, in the lobby's carpet.
fn compass(s: &mut Scene, [u, v]: [f32; 2]) {
    let at = |radius: f32, turn: f32| {
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        <[f32; 2]>::from(FRAME.at(u + radius * cos, v + radius * sin))
    };
    let mut sheet = |mat: Mat, corners: &[[f32; 2]], up: f32| {
        s.mat(mat)
            .sheet(&crate::kit::wound(corners.to_vec()), FIRST + up, true)
    };
    for i in 0..32 {
        let (a, b) = (i as f32 / 32.0, (i + 1) as f32 / 32.0);
        sheet(
            Mat::Maroon,
            &[at(1.25, a), at(1.5, a), at(1.5, b), at(1.25, b)],
            0.004,
        );
    }
    for i in 0..8 {
        let turn = i as f32 / 8.0;
        let long = if i % 2 == 0 { 1.2 } else { 0.75 };
        for (side, mat) in [(-1.0, Mat::Maroon), (1.0, Mat::Butter)] {
            sheet(
                mat,
                &[
                    [FRAME.at(u, v).x, FRAME.at(u, v).y],
                    at(long, turn),
                    at(0.3, turn + side / 16.0),
                ],
                0.004,
            );
        }
    }
}

/// The reading room's ceiling at a place: a shallow curve along its length, cut into by a round one over each side arch.
fn curve(u: f32, v: f32) -> f32 {
    let half = (240.0 - 226.3) / 2.0;
    let t = ((v - 226.3 - half) / half).clamp(-1.0, 1.0);
    let main = SPRING + (CROWN - SPRING) * (1.0 - t * t).sqrt();
    READING_BAYS.iter().fold(main, |y, bay| {
        let aside = (u - bay).abs();
        if aside < LUNETTE {
            y.max(SPRING + (LUNETTE * LUNETTE - aside * aside).sqrt())
        } else {
            y
        }
    })
}
const LUNETTE: f32 = 1.3;

fn vault(s: &mut Scene) {
    const ACROSS: usize = 32;
    let mut lines = vec![-976.3, -949.4];
    for bay in READING_BAYS {
        lines.extend(
            (0..=10).map(|i| bay - LUNETTE * (i as f32 * std::f32::consts::PI / 10.0).cos()),
        );
    }
    lines.sort_by(f32::total_cmp);
    lines.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let half = (240.0 - 226.3) / 2.0;
    let v =
        |k: usize| 226.3 + half * (1.0 - (k as f32 * std::f32::consts::PI / ACROSS as f32).cos());
    let at = |u: f32, k: usize| {
        let p = FRAME.at(u, v(k));
        Vec3::new(p.x, curve(u, v(k)), p.y)
    };
    for w in lines.windows(2) {
        for k in 0..ACROSS {
            let [a, b, c, d] = [at(w[0], k), at(w[1], k), at(w[1], k + 1), at(w[0], k + 1)];
            for t in [[a, b, c], [a, c, d]] {
                let normal = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
                if normal != Vec3::ZERO {
                    s.mat(Mat::Trim)
                        .triangle(t, if normal.y > 0.0 { -normal } else { normal });
                }
            }
        }
    }
}

fn reading_walls(s: &mut Scene) {
    let (old, wing) = (
        Front::at_v(&FRAME, 226.3, true),
        Front::at_v(&FRAME, 240.0, false),
    );
    let (college, end) = (
        Front::at_u(&FRAME, -976.3, true),
        Front::at_u(&FRAME, -949.8, false),
    );
    for (v, foot, wide) in [
        (232.15, SECOND, 3.5),
        (238.05, SECOND, 3.9),
        (READING_EAST, SECOND + 2.5, 2.2),
    ] {
        s.on_front(Mat::Cream, end, v, (foot, CROWN), wide, 0.004, 0.01);
    }
    // Yellow surrounds round the arches, panels between them, and a cornice where the curve starts.
    for (front, bays) in [
        (old, &READING_BAYS[..]),
        (wing, &READING_BAYS[..]),
        (college, &COLLEGE_BAYS[..]),
    ] {
        for &bay in bays {
            s.arch_band(
                Mat::Lemon,
                front.face,
                front.aside(bay),
                SPRING,
                1.1,
                0.16,
                0.06,
            );
            for side in [-1.175, 1.175] {
                s.on_front(
                    Mat::Lemon,
                    front,
                    bay + side,
                    (SECOND, SPRING),
                    0.16,
                    0.0,
                    0.06,
                );
            }
        }
        // Panels in red-brown frames between the arches.
        for pair in bays.windows(2) {
            let (middle, wide) = ((pair[0] + pair[1]) / 2.0, (pair[1] - pair[0]).abs() - 3.0);
            if wide > 0.3 {
                for (low, high, shrink, mat) in [
                    (39.4, 41.2, 0.0, Mat::Terracotta),
                    (39.48, 41.12, 0.16, Mat::Cream),
                ] {
                    s.on_front(
                        mat,
                        front,
                        middle,
                        (low, high),
                        wide - shrink,
                        0.0,
                        if shrink > 0.0 { 0.035 } else { 0.03 },
                    );
                }
            }
            s.on_front(
                Mat::Trim,
                front,
                middle,
                (SPRING - 0.16, SPRING),
                (pair[1] - pair[0]).abs() - 2.55,
                0.0,
                0.14,
            );
        }
    }
    // The arches towards the wing have dark glass, and doors under two of them.
    for (i, bay) in READING_BAYS.into_iter().enumerate() {
        let foot = if i == 1 || i == 5 {
            SECOND + 2.3
        } else {
            SECOND + 1.25
        };
        s.arched(wing, bay, (foot, SPRING), 1.1, Mat::Charcoal, Mat::Lemon);
    }
    // A portrait in an oval either side of the middle, high on each end wall.
    for front in [college, end] {
        for v in [230.4, 234.85] {
            for (mat, wide, tall, out) in [
                (Mat::Gold, 0.46, 0.6, 0.02),
                (Mat::Slate, 0.38, 0.52, 0.03),
                (Mat::Trim, 0.13, 0.17, 0.045),
            ] {
                oval(
                    s,
                    mat,
                    front,
                    v,
                    if out > 0.04 { 42.38 } else { 42.3 },
                    [wide, tall],
                    out,
                );
            }
            oval(s, Mat::Trim, front, v, 42.02, [0.26, 0.17], 0.04);
        }
    }
    // The bowls of light, with brass rims.
    for u in BOWLS {
        for v in LAMP_ROWS {
            let p = FRAME.at(u, v);
            s.shaft(Mat::Gold, p, (LAMP + 0.1, curve(u, v)), (0.02, 0.02));
            s.shaft(Mat::Gold, p, (LAMP, LAMP + 0.1), (0.42, 0.42));
            s.shaft(Mat::SignGlow, p, (LAMP - 0.14, LAMP), (0.28, 0.4));
            s.shaft(Mat::SignGlow, p, (LAMP - 0.2, LAMP - 0.14), (0.05, 0.28));
        }
    }
    let alcove = Front::at_v(&FRAME, 223.85, true);
    words(
        s,
        alcove,
        -965.5,
        SECOND + 0.95,
        "LANIER",
        Mat::Charcoal,
        0.012,
    );
}

fn oval(
    s: &mut Scene,
    mat: Mat,
    front: Front,
    along: f32,
    y: f32,
    [wide, tall]: [f32; 2],
    out: f32,
) {
    let at = |i: usize| {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 24.0).sin_cos();
        front
            .face
            .at(front.aside(along) + cos * wide, y + sin * tall, out)
    };
    for i in 0..24 {
        s.mat(mat).triangle(
            [front.face.at(front.aside(along), y, out), at(i), at(i + 1)],
            front.face.out,
        );
    }
}

/// Where a player should be able to stand in each room, and on which floor.
#[cfg(test)]
pub(super) fn places() -> Vec<(&'static str, Vec2, f32)> {
    [
        ("lobby", -928.0, 236.0, FIRST),
        ("link", -953.0, 243.5, FIRST),
        ("back hall", -959.6, 248.6, FIRST),
        ("genealogy room", -969.8, 245.6, FIRST),
        ("genealogy stacks", -962.7, 239.0, FIRST),
        ("window end of the stacks", -971.0, 227.3, FIRST),
        ("table in the stacks", -966.4, 224.4, FIRST),
        ("closed room", -953.3, 236.5, FIRST),
        ("reading room", -970.3, 233.2, SECOND),
        ("reading room, east", -951.8, 233.2, SECOND),
        ("Lanier alcove", -963.2, 224.6, SECOND),
        ("meeting room", -929.0, 244.9, FIRST),
        ("hall by the lift", -941.0, 236.5, FIRST),
        ("hall past the core", -948.3, 241.5, FIRST),
        ("landing of the stair", -939.2, 232.7, SECOND),
        ("reference", -954.5, 243.0, SECOND),
        ("lab", -966.0, 241.6, SECOND),
        ("study 1", -974.2, 247.6, SECOND),
        ("study 2", -970.8, 247.6, SECOND),
        ("study 3", -967.0, 247.6, SECOND),
        ("Memory Lab", -961.0, 247.6, SECOND),
        ("way to Teens", -943.0, 235.2, SECOND),
        ("Teens", -931.0, 234.5, SECOND),
        ("between the planters", -945.6, 253.0, SECOND),
        ("new books", -955.6, 252.5, SECOND),
        ("south stacks", -944.6, 262.0, SECOND),
        ("east stacks", -929.0, 247.3, SECOND),
        ("easy chairs", -934.2, 253.0, SECOND),
        ("lift, third floor", -938.4, 238.2, THIRD),
        ("children's shelves", -929.0, 245.1, THIRD),
        ("story corner", -938.6, 250.6, THIRD),
        ("play corner", -931.5, 230.5, THIRD),
        ("south end", -928.0, 263.5, THIRD),
        ("restrooms' hall", -936.0, 244.5, THIRD),
    ]
    .map(|(name, u, v, floor)| (name, FRAME.at(u, v), floor))
    .to_vec()
}
