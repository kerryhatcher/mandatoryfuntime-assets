//! Inside the gym's building: the gym with its gallery, stand and stage, and the rooms round it.

use std::f32::consts::{PI, TAU};

use super::walls::{HOLES, Kind, STAGE_TOP};
use super::*;
use crate::city::world::outdoors;

/// The gallery ends here, and the stand and the two stairs begin.
const EDGE: f32 = 59.6;
const STAIR_FOOT: f32 = 63.6;
const STAND: [f32; 4] = [9.8, EDGE, 33.4, 61.3];
/// The middles of the two stairs, and where each meets the stand.
const STAIRS: [(f32, f32); 2] = [(8.25, 9.75), (34.95, 33.45)];
const WIDE: f32 = 3.1;
const ROWS: usize = 7;
/// The middle of the court.
const COURT: [f32; 2] = [21.6, 74.3];
/// The steps up to the stage in the two rooms beside it: their middle, and the edge of the landing on the open side.
const WINGS: [(f32, f32); 2] = [(67.3, 66.7), (81.3, 81.9)];
const CURTAIN: f32 = 37.7;

/// Desks for one pupil, each with its seat behind: the room's floor plan has them in rows.
const DESKS: [([f32; 3], [f32; 3], f32); 3] = [
    ([-5.4, -3.6, -1.8], [80.9, 83.0, 85.1], 1.0),
    ([1.3, 3.05, 4.75], [80.9, 83.0, 85.1], 1.0),
    ([-4.6, -2.0, 0.6], [68.9, 71.0, 73.1], 1.0),
];

/// Doors in plain openings: the opening's place, an id, a label, which way it opens in `u` and `v`, and whether it is a pair.
type Leaf = ([f32; 2], [&'static str; 2], &'static str, [f32; 2]);
const LEAVES: &[Leaf] = &[
    (
        [6.4, 67.6],
        ["high905_gym_west_a", "high905_gym_west_b"],
        "Doors to the classrooms",
        [-1.0, 0.0],
    ),
    ([6.4, 58.2], ["high905_kitchen", ""], "Kitchen", [-1.0, 0.0]),
    (
        [36.8, 83.4],
        ["high905_stage_north", ""],
        "Door beside the stage",
        [1.0, 0.0],
    ),
    (
        [36.8, 65.6],
        ["high905_stage_south", ""],
        "Door beside the stage",
        [1.0, 0.0],
    ),
    ([36.8, 58.2], ["high905_washrooms", ""], "Washrooms", [1.0, 0.0]),
    ([-7.0, 76.7], ["high905_west", ""], "Western door", [1.0, 0.0]),
    ([-2.0, 78.05], ["high905_room_a", ""], "Classroom", [0.0, 1.0]),
    ([4.9, 78.05], ["high905_room_b", ""], "Classroom", [0.0, 1.0]),
    ([1.5, 75.35], ["high905_room_c", ""], "Classroom", [0.0, -1.0]),
    (
        [43.0, 68.05],
        ["high905_wing_south", ""],
        "Door to the stage",
        [0.0, 1.0],
    ),
    (
        [43.0, 80.55],
        ["high905_wing_north", ""],
        "Door to the stage",
        [0.0, -1.0],
    ),
    ([39.8, 59.7], ["high905_wash_a", ""], "Washroom", [0.0, 1.0]),
    ([43.9, 59.7], ["high905_wash_b", ""], "Washroom", [0.0, 1.0]),
];
const YARD_DOORS: [(f32, [&str; 2]); 4] = [
    (10.7, ["high905_yard_a", "high905_yard_b"]),
    (15.6, ["high905_yard_c", "high905_yard_d"]),
    (26.9, ["high905_yard_e", "high905_yard_f"]),
    (31.0, ["high905_yard_g", "high905_yard_h"]),
];

/// Where the leaves of an opening hang: in the thickness of its wall, near the side to which they open.
fn plane([u, v]: [f32; 2], into: [f32; 2]) -> Vec2 {
    let near = |line: f32, inner: f32, way: f32| if way == 0.0 { line } else { line + inner + way * 0.07 };
    match [u, v] {
        // Walls that run along `v`: the gym's go in from here to the east or the west, and so does the outer one.
        [6.4, _] | [-7.0, _] => Vec2::new(near(u, 0.15, into[0]), v),
        [36.8, _] => Vec2::new(near(u, -0.15, into[0]), v),
        _ => Vec2::new(u, near(v, 0.0, into[1])),
    }
}

pub fn doors() -> Vec<Door> {
    let mut all = Vec::new();
    for &(at, ids, label, into) in LEAVES {
        let hole = HOLES.iter().find(|h| h.at == at && h.kind == Kind::Open).unwrap();
        let middle = plane(at, into);
        let side = if into[0] == 0.0 { Vec2::X } else { Vec2::Y };
        let pair = !ids[1].is_empty();
        for (i, id) in ids.into_iter().filter(|id| !id.is_empty()).enumerate() {
            let way = if i == 0 { side } else { -side };
            let foot = middle - way * (hole.half - 0.07);
            let along = self::way(way.x, way.y);
            all.push(Door {
                id,
                label,
                hinge: SITE.p3(foot.x, hole.y[0], foot.y),
                along,
                into: self::way(into[0], into[1]),
                width: if pair { hole.half - 0.08 } else { 2.0 * hole.half - 0.12 },
                height: hole.y[1] - hole.y[0] - 0.03,
                mat: Mat::OakFloor,
                panes: usize::from(pair || at[0] == -7.0),
                open: false,
            });
        }
    }
    for (u, ids) in YARD_DOORS {
        for (id, way) in ids.into_iter().zip([1.0, -1.0]) {
            all.push(Door {
                id,
                label: "Door to the yard",
                hinge: SITE.p3(u - way * 0.88, FLOOR, 56.55),
                along: self::way(way, 0.0),
                into: self::way(0.0, -1.0),
                width: 0.87,
                height: 2.15,
                mat: Mat::Roof,
                panes: ALL_GLASS + 1,
                open: false,
            });
        }
    }
    all
}

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, plan: [f32; 4], y: f32, thick: f32, top: Mat, under: Mat| {
        m.floor(SITE.plan(plan), y, thick, top, under)
    };
    for &(plan, y) in CELLARS {
        let top = match y {
            GROUND if plan[0] == 6.4 => Mat::OakFloor,
            HIGH_FLOOR | LOW_FLOOR => Mat::Concrete,
            _ => Mat::Stone,
        };
        // Their edges lie in the faces of the walls, so they are of the same brick.
        floor(m, plan, y, 0.2, top, Mat::OrangeBrick);
    }
    // The gallery, with a wall under its edge that the stand hides.
    floor(m, [6.4, 56.41, 36.8, EDGE], FLOOR, 0.3, Mat::Stone, Mat::Putty);
    m.solid(
        Mat::Putty,
        SITE.plan([6.7, EDGE - 0.3, 36.5, EDGE - 0.02]),
        GROUND,
        FLOOR - 0.3,
    );
    for (u, inner) in STAIRS {
        let (foot, head) = (SITE.at(u, STAIR_FOOT), SITE.at(u, EDGE));
        outdoors::steps(m, foot, head, WIDE, [GROUND, FLOOR], Mat::Stone);
        outdoors::handrail(m, SITE.at(u, STAIR_FOOT), SITE.at(u, EDGE), [GROUND, FLOOR], Mat::Roof);
        outdoors::handrail(
            m,
            SITE.at(inner, STAIR_FOOT),
            SITE.at(inner, EDGE),
            [GROUND, FLOOR],
            Mat::Roof,
        );
    }
    // The stage, its pale frame, and the way up to it on both sides.
    floor(
        m,
        [36.51, 67.95, 46.8, 80.65],
        STAGE,
        0.25,
        Mat::OakFloor,
        Mat::Charcoal,
    );
    for plan in [[36.15, 68.2, 36.49, 68.912], [36.15, 79.688, 36.49, 80.4]] {
        m.solid(Mat::Trim, SITE.plan(plan), GROUND, 35.2);
    }
    m.solid(
        Mat::Trim,
        SITE.plan([36.15, 68.912, 36.49, 79.688]),
        STAGE_TOP - 0.012,
        35.2,
    );
    for (v, open) in WINGS {
        outdoors::steps(
            m,
            SITE.at(39.6, v),
            SITE.at(41.8, v),
            1.2,
            [GROUND, STAGE],
            Mat::OakFloor,
        );
        floor(m, [41.8, v - 0.6, 44.3, v + 0.6], STAGE, 0.2, Mat::OakFloor, Mat::Putty);
        m.solid(
            Mat::Putty,
            SITE.plan([41.85, v - 0.58, 44.28, v + 0.58]),
            GROUND,
            STAGE - 0.2,
        );
        let rail = open + (v - open).signum() * 0.05;
        outdoors::handrail(m, SITE.at(39.6, rail), SITE.at(41.8, rail), [GROUND, STAGE], Mat::Metal);
        let (a, b) = (rail.min(v), rail.max(v));
        for plan in [
            [41.8, rail - 0.03, 44.27, rail + 0.03],
            [44.21, a.min(v - 0.55), 44.27, b.max(v + 0.55)],
        ] {
            m.solid(Mat::Metal, SITE.plan(plan), STAGE + 0.88, STAGE + 0.94);
            m.solid(Mat::Metal, SITE.plan(plan), STAGE + 0.42, STAGE + 0.48);
        }
    }

    for u in [11.5, 21.6, 31.7] {
        for v in [63.5, 77.5] {
            m.light(SITE.at(u, v), 35.8, 60_000.0, 17.0);
        }
    }
    for (u, v, y, lumens) in [
        (-3.5, 83.0, 33.6, 20_000.0),
        (3.0, 83.0, 33.6, 20_000.0),
        (-1.7, 71.0, 33.6, 22_000.0),
        (-1.5, 76.7, 33.6, 10_000.0),
        (5.0, 71.5, 33.6, 10_000.0),
        (1.6, 61.5, 33.8, 18_000.0),
        (39.5, 58.3, 33.8, 14_000.0),
        (41.9, 61.0, 34.2, 9_000.0),
        (42.0, 74.3, 34.6, 22_000.0),
        (21.15, 54.6, 34.8, 10_000.0),
    ] {
        m.light(SITE.at(u, v), y, lumens, 9.0);
    }
}

pub fn draw(s: &mut Scene) {
    let cube = |s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], y: [f32; 2]| {
        SITE.cuboid(s, paint, [u0, u1], y, [v0, v1])
    };
    stand(s);
    court(s);
    overhead(s);
    stage(s);
    // On the western wall: pads, two grilles and a board for the score.
    let west = SITE.right(6.72);
    for i in 0..9 {
        let v = 70.4 + 1.2 * i as f32;
        slab(
            s,
            BLUE,
            west,
            [v + 0.01, v + 1.19],
            [GROUND + 0.12, GROUND + 2.0],
            [0.0, 0.06],
        );
    }
    for v in [61.8, 65.0] {
        slab(s, C(0x6d6f70), west, [v - 0.65, v + 0.65], [33.0, 34.1], [0.0, 0.04]);
        for i in 0..8 {
            slab(
                s,
                DARK,
                west,
                [v - 0.6, v + 0.6],
                [33.08 + 0.13 * i as f32, 33.14 + 0.13 * i as f32],
                [0.0, 0.05],
            );
        }
    }
    slab(s, DARK, west, [68.9, 69.8], [32.9, 33.6], [0.0, 0.1]);
    seat(s);
    // Classrooms: white boards and the pupils' desks.
    for (f, [a, b]) in [
        (SITE.behind(78.22), [2.9, 6.2]),
        (SITE.behind(78.22), [-3.9, -0.6]),
        (SITE.behind(66.32), [-1.6, 3.8]),
    ] {
        slab(s, C(0xc9ccce), f, [a, b], [GROUND + 0.85, GROUND + 2.15], [0.0, 0.03]);
        slab(
            s,
            C(0xf4f5f3),
            f,
            [a + 0.05, b - 0.05],
            [GROUND + 0.9, GROUND + 2.1],
            [0.0, 0.035],
        );
    }
    for (across, rows, way) in DESKS {
        for u in across {
            for v in rows {
                cube(
                    s,
                    C(0xc8a66c),
                    [u - 0.3, v - 0.22, u + 0.3, v + 0.22],
                    [GROUND + 0.7, GROUND + 0.74],
                );
                let seat = v + 0.5 * way;
                cube(
                    s,
                    BLUE,
                    [u - 0.2, seat - 0.2, u + 0.2, seat + 0.2],
                    [GROUND + 0.42, GROUND + 0.45],
                );
                cube(
                    s,
                    BLUE,
                    [u - 0.2, seat + 0.19, u + 0.2, seat + 0.22],
                    [GROUND + 0.5, GROUND + 0.82],
                );
                for (du, dv, high) in [
                    (-0.27, -0.19, 0.7),
                    (0.27, -0.19, 0.7),
                    (-0.27, 0.19, 0.7),
                    (0.27, 0.19, 0.7),
                    (-0.17, 0.33, 0.42),
                    (0.17, 0.33, 0.42),
                    (-0.17, 0.67, 0.42),
                    (0.17, 0.67, 0.42),
                ] {
                    cube(
                        s,
                        STEEL,
                        [
                            u + du - 0.015,
                            v + dv * way - 0.015,
                            u + du + 0.015,
                            v + dv * way + 0.015,
                        ],
                        [GROUND, GROUND + high],
                    );
                }
            }
        }
    }
    // The kitchen's range and its hood, and the taps and mirrors of the washrooms.
    cube(s, DARK, [-0.9, 65.35, 0.3, 65.95], [FLOOR + 0.9, FLOOR + 0.93]);
    cube(s, STEEL, [-1.1, 65.2, 0.5, 65.97], [FLOOR + 1.95, FLOOR + 2.3]);
    for (u, mirror) in [(41.45, SITE.left(41.73)), (42.35, SITE.right(42.07))] {
        for v in [60.95, 61.65] {
            cube(
                s,
                C(0xdfe3e4),
                [u - 0.17, v - 0.2, u + 0.17, v + 0.2],
                [FLOOR + 0.86, FLOOR + 0.866],
            );
            let at = if u < 41.9 { -v } else { v };
            slab(
                s,
                C(0xa8bac2),
                mirror,
                [at - 0.28, at + 0.28],
                [FLOOR + 1.15, FLOOR + 1.95],
                [0.0, 0.02],
            );
        }
    }
}

/// The stand with its rows pushed together, and the rail of glass along the gallery and the stairs.
fn stand(s: &mut Scene) {
    let [u0, v0, u1, v1] = STAND;
    let deep = (v1 - v0) / ROWS as f32;
    let tall = (FLOOR - GROUND) / ROWS as f32;
    for i in 0..ROWS {
        let (front, top) = (v0 + deep * (i + 1) as f32, FLOOR - 0.004 - tall * i as f32);
        SITE.cuboid(
            s,
            BLUE,
            [u0 + 0.06, u1 - 0.06],
            [top - tall, top - 0.03],
            [v0, front - 0.1],
        );
        SITE.cuboid(
            s,
            C(0x2a3a7c),
            [u0 + 0.06, u1 - 0.06],
            [top - 0.09, top],
            [front - 0.3, front],
        );
    }
    SITE.cuboid(
        s,
        C(0xc2955a),
        [u0 + 0.06, u1 - 0.06],
        [GROUND, GROUND + 0.09],
        [v0, v1 + 0.02],
    );
    for u in [u0, u1] {
        // The dark board at the side of each stair, which hides the ends of its steps.
        let f = SITE.right(u);
        let line = [
            [EDGE - 0.05, FLOOR - 0.35],
            [EDGE - 0.05, FLOOR + 0.08],
            [STAIR_FOOT + 0.1, GROUND + 0.12],
            [STAIR_FOOT + 0.1, GROUND],
        ];
        prism(
            s,
            BLUE,
            f,
            &[line[0], line[1], line[2], line[3], [STAIR_FOOT - 0.5, GROUND]],
            [-0.05, 0.05],
        );
        for i in 0..4 {
            let v = EDGE + 1.25 * i as f32;
            let y = FLOOR + (GROUND - FLOOR) * i as f32 * 1.25 / (STAIR_FOOT - EDGE);
            SITE.cuboid(
                s,
                BLUE,
                [u - 0.045, u + 0.045],
                [y - 0.1, y + 1.12],
                [v - 0.05, v + 0.05],
            );
        }
    }
    let f = SITE.facing(EDGE - 0.03);
    slab(
        s,
        M(Mat::ClearGlass),
        f,
        [u0, u1],
        [FLOOR + 0.08, FLOOR + 1.02],
        [-0.008, 0.008],
    );
    slab(s, STEEL, f, [u0, u1], [FLOOR + 0.92, FLOOR + 0.965], [0.02, 0.065]);
    slab(s, BLUE, f, [u0, u1], [FLOOR, FLOOR + 0.08], [-0.03, 0.03]);
    for i in 1..16 {
        let u = u0 + (u1 - u0) * i as f32 / 16.0;
        slab(s, BLUE, f, [u - 0.04, u + 0.04], [FLOOR, FLOOR + 1.12], [-0.04, 0.04]);
    }
}

/// The lines and the badge on the gym's floor, and the two baskets that hang from the roof.
fn court(s: &mut Scene) {
    let [cu, cv] = COURT;
    let strip = |s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], up: f32| {
        SITE.level(s, paint, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], GROUND + up, true)
    };
    let arc = |s: &mut Scene, paint: Ink, at: [f32; 2], r: f32, wide: f32, [from, to]: [f32; 2], up: f32| {
        let (inner, outer) = (
            circle(at[0], at[1], r - wide / 2.0, from, to, 28),
            circle(at[0], at[1], r + wide / 2.0, from, to, 28),
        );
        for i in 1..inner.len() {
            SITE.level(
                s,
                paint,
                &[inner[i - 1], inner[i], outer[i], outer[i - 1]],
                GROUND + up,
                true,
            );
        }
    };
    let white = C(0xeceae2);
    let [u0, v0, u1, v1] = [cu - 12.8, cv - 7.5, cu + 12.8, cv + 7.5];
    for plan in [
        [u0, v0, u1, v0 + 0.06],
        [u0, v1 - 0.06, u1, v1],
        [u0, v0, u0 + 0.06, v1],
        [u1 - 0.06, v0, u1, v1],
        [cu - 0.03, v0, cu + 0.03, cv - 1.9],
        [cu - 0.03, cv + 1.9, cu + 0.03, v1],
    ] {
        strip(s, BLUE, plan, 0.006);
    }
    // The court for volleyball, in white.
    for plan in [
        [cu - 9.0, cv - 4.5, cu + 9.0, cv - 4.45],
        [cu - 9.0, cv + 4.45, cu + 9.0, cv + 4.5],
        [cu - 9.0, cv - 4.5, cu - 8.95, cv + 4.5],
        [cu + 8.95, cv - 4.5, cu + 9.0, cv + 4.5],
    ] {
        strip(s, white, plan, 0.01);
    }
    for way in [-1.0, 1.0] {
        let end = cu + way * 12.8;
        let line = |a: f32, b: f32| [end - way * a, end - way * b];
        for v in [cv - 1.83, cv + 1.83] {
            let [a, b] = line(0.0, 5.8);
            strip(s, BLUE, [a.min(b), v - 0.03, a.max(b), v + 0.03], 0.014);
        }
        let [a, b] = line(5.77, 5.83);
        strip(s, BLUE, [a.min(b), cv - 1.83, a.max(b), cv + 1.83], 0.014);
        let turn = if way < 0.0 { 0.0 } else { PI };
        arc(
            s,
            BLUE,
            [end - way * 5.8, cv],
            1.83,
            0.06,
            [turn - PI / 2.0, turn + PI / 2.0],
            0.018,
        );
        arc(
            s,
            BLUE,
            [end - way * 1.6, cv],
            6.0,
            0.06,
            [turn - PI / 2.0, turn + PI / 2.0],
            0.018,
        );
        basket(s, end - way * 1.2, way);
    }
    // The badge: a ring with the school's letters over a yellow pen stroke.
    arc(s, BLUE, COURT, 1.85, 0.08, [0.0, TAU], 0.006);
    strip(s, C(0xe0cf2e), [cu - 1.1, cv + 0.42, cu + 0.9, cv + 0.6], 0.01);
    let (right, up) = (SITE.turned(Vec2::X), SITE.turned(Vec2::Y));

    s.letters_along(
        Mat::BlueCloth,
        "SCHOOL",
        SITE.p3(cu, GROUND + 0.022, cv),
        (right, up),
        Vec3::Y,
        0.088,
    );
    // The band at the western end.
    strip(s, BLUE, [6.85, cv - 5.6, u0 - 0.12, cv + 5.6], 0.006);

    s.letters_along(
        Mat::Trim,
        "TEAM",
        SITE.p3(7.77, GROUND + 0.012, cv),
        (up, -right),
        Vec3::Y,
        0.17,
    );
}

fn basket(s: &mut Scene, u: f32, way: f32) {
    let v = COURT[1];
    let rim = GROUND + 3.05;
    let f = if way < 0.0 { SITE.right(u) } else { SITE.left(u) };
    let m = if way < 0.0 { v } else { -v };
    slab(
        s,
        M(Mat::ClearGlass),
        f,
        [m - 0.91, m + 0.91],
        [rim - 0.15, rim + 0.92],
        [-0.015, 0.015],
    );
    for (x, y) in [
        ([m - 0.93, m + 0.93], [rim - 0.18, rim - 0.1]),
        ([m - 0.93, m + 0.93], [rim + 0.88, rim + 0.94]),
        ([m - 0.94, m - 0.87], [rim - 0.18, rim + 0.94]),
        ([m + 0.87, m + 0.94], [rim - 0.18, rim + 0.94]),
    ] {
        slab(s, DARK, f, x, y, [-0.03, 0.03]);
    }
    let ring = SITE.at(u - way * 0.4, v);
    lathe(
        s,
        C(0xd9532a),
        ring.into(),
        &[(rim - 0.02, 0.21), (rim - 0.02, 0.245), (rim, 0.245), (rim, 0.21)],
        14,
        0.0,
    );
    lathe(
        s,
        C(0xe8e8e4),
        ring.into(),
        &[(rim - 0.4, 0.13), (rim - 0.02, 0.21)],
        10,
        0.0,
    );
    // The black frame that it hangs on.
    for x in [m - 0.6, m + 0.6] {
        slab(s, DARK, f, [x - 0.05, x + 0.05], [rim, 37.0], [-0.2, -0.1]);
    }
    slab(s, DARK, f, [m - 0.6, m + 0.6], [rim + 1.6, rim + 1.7], [-0.2, -0.1]);
    bar(
        s,
        DARK,
        SITE.facing(v),
        [u + way * 0.15, rim + 1.6],
        [u - way * 3.0, 37.0],
        0.09,
        [-0.04, 0.04],
    );
}

/// White trusses across the gym, two dark ducts, and flat lamps.
fn overhead(s: &mut Scene) {
    let white = C(0xe6e6e1);
    let [u0, v0, u1, v1] = HALL;
    for i in 1..8 {
        let u = u0 + (u1 - u0) * i as f32 / 8.0;
        let f = SITE.right(u);
        for (y, tall) in [(36.0, 0.12), (37.68, 0.12)] {
            slab(s, white, f, [v0, v1], [y, y + tall], [-0.07, 0.07]);
        }
        let parts = 14;
        for j in 0..parts {
            let at = |j: usize| v0 + (v1 - v0) * j as f32 / parts as f32;
            let (a, b) = if j % 2 == 0 { (36.06, 37.74) } else { (37.74, 36.06) };
            bar(s, white, f, [at(j), a], [at(j + 1), b], 0.07, [-0.035, 0.035]);
        }
    }
    for v in [66.5, 82.0] {
        prism(
            s,
            C(0x2a2d33),
            SITE.right(u0),
            &circle(v, 36.9, 0.42, 0.0, TAU, 14),
            [0.3, u1 - u0 - 0.3],
        );
    }
    for i in 0..4 {
        for v in [60.5, 69.0, 74.3, 79.5] {
            let u = 10.4 + 7.45 * i as f32;
            SITE.cuboid(s, white, [u - 0.65, u + 0.65], [36.18, 36.3], [v - 0.32, v + 0.32]);
            SITE.level(
                s,
                M(Mat::SignGlow),
                &[
                    [u - 0.6, v - 0.27],
                    [u + 0.6, v - 0.27],
                    [u + 0.6, v + 0.27],
                    [u - 0.6, v + 0.27],
                ],
                36.17,
                false,
            );
        }
    }
    for (u, v, y) in [
        (-3.5, 83.0, 34.28),
        (3.0, 83.0, 34.28),
        (-1.7, 71.0, 34.28),
        (-1.5, 76.7, 34.28),
        (5.0, 71.5, 34.28),
        (1.6, 61.5, 34.28),
        (39.5, 58.3, 34.28),
        (42.0, 74.3, 35.08),
    ] {
        SITE.level(
            s,
            M(Mat::SignGlow),
            &[
                [u - 0.6, v - 0.3],
                [u + 0.6, v - 0.3],
                [u + 0.6, v + 0.3],
                [u - 0.6, v + 0.3],
            ],
            y,
            false,
        );
    }
}

fn stage(s: &mut Scene) {
    // Pads on the front of the stage, the cross over it, and the curtain in folds.
    let f = SITE.left(36.48);
    for i in 0..9 {
        let v = 68.92 + 1.197 * i as f32;
        slab(
            s,
            BLUE,
            f,
            [-v - 1.187, -v - 0.01],
            [GROUND + 0.08, STAGE - 0.12],
            [0.0, 0.06],
        );
    }
    cross(
        s,
        C(0x8a5a2c),
        SITE.p3(36.1, 34.1, COURT[1]),
        SITE.turned(-Vec2::X),
        0.95,
    );
    for [from, to] in [[68.2, 73.6], [75.0, 80.4]] {
        let count = ((to - from) / 0.2) as usize;
        for i in 0..count {
            let v = from + (to - from) * i as f32 / count as f32;
            let d = if i % 2 == 0 { 0.09 } else { 0.03 };
            SITE.cuboid(
                s,
                if i % 2 == 0 { BLUE } else { C(0x18234f) },
                [CURTAIN - d, CURTAIN + d],
                [STAGE + 0.02, STAGE_TOP + 0.3],
                [v, v + (to - from) / count as f32],
            );
        }
    }
    SITE.cuboid(
        s,
        BLUE,
        [CURTAIN - 0.13, CURTAIN - 0.1],
        [STAGE_TOP - 0.45, STAGE_TOP + 0.3],
        [68.2, 80.4],
    );
}

/// The place behind the arched window: blue seats with yellow cushions, a framed portrait, a saint on a shelf, and a round badge.
fn seat(s: &mut Scene) {
    let yellow = C(0xd9a419);
    for (wall, way) in [(24.0, -1.0), (18.3, 1.0)] {
        let mut put = |paint: Ink, near: f32, far: f32, y: [f32; 2], v: [f32; 2]| {
            let (a, b): (f32, f32) = (wall + way * near, wall + way * far);
            SITE.cuboid(s, paint, [a.min(b), a.max(b)], y, v);
        };
        put(BLUE, 0.05, 0.62, [FLOOR + 0.3, FLOOR + 0.4], [53.55, 55.45]);
        put(yellow, 0.1, 0.6, [FLOOR + 0.4, FLOOR + 0.48], [53.6, 55.4]);
        for y in [0.55, 0.7, 0.85] {
            put(BLUE, 0.05, 0.09, [FLOOR + y, FLOOR + y + 0.08], [53.55, 55.45]);
        }
        for v in [53.5, 55.42] {
            put(BLUE, 0.03, 0.65, [FLOOR, FLOOR + 0.62], [v, v + 0.08]);
            put(BLUE, 0.03, 0.1, [FLOOR, FLOOR + 1.0], [v, v + 0.08]);
        }
        for v in [53.62, 55.02] {
            put(yellow, 0.12, 0.26, [FLOOR + 0.48, FLOOR + 0.84], [v, v + 0.36]);
        }
    }
    let east = SITE.left(23.97);
    slab(
        s,
        C(0xb08a3a),
        east,
        [-55.0, -54.35],
        [FLOOR + 1.45, FLOOR + 2.3],
        [0.0, 0.04],
    );
    slab(
        s,
        C(0x55606a),
        east,
        [-54.95, -54.4],
        [FLOOR + 1.5, FLOOR + 2.25],
        [0.0, 0.045],
    );
    slab(
        s,
        C(0x5a3a22),
        east,
        [-53.6, -53.3],
        [FLOOR + 1.5, FLOOR + 1.56],
        [0.0, 0.24],
    );
    let at = SITE.at(23.84, 53.45);
    lathe(
        s,
        C(0xb9a57c),
        at.into(),
        &[
            (FLOOR + 1.56, 0.1),
            (FLOOR + 1.9, 0.065),
            (FLOOR + 2.02, 0.085),
            (FLOOR + 2.06, 0.03),
            (FLOOR + 2.1, 0.05),
            (FLOOR + 2.16, 0.05),
            (FLOOR + 2.2, 0.01),
        ],
        10,
        0.0,
    );
    let west = SITE.right(18.33);
    disc(s, BLUE, west, [54.5, FLOOR + 1.9], 0.48, 0.02);
    disc(s, C(0xeef0f2), west, [54.5, FLOOR + 1.9], 0.4, 0.026);
    let Face { right, out, .. } = west;

    s.letters(
        Mat::BlueCloth,
        "SCHOOL",
        west.p(54.5, FLOOR + 1.9, 0.034),
        right,
        out,
        0.019,
    );
}
