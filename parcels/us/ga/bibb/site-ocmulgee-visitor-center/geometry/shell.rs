//! The outer walls and the roofs, the terrace with its walls and steps, and the ground that is cut away for the lower floor.

use super::*;

const ROOF: Ink = C(0xb3afa3);
/// The corner of the theater that bends, and its radius.
const BEND: ([f32; 2], f32) = ([-30.4, -6.35], 7.0);
/// The outer edge of the terrace bends round these places.
const EDGE: f32 = 8.2;
const EDGES: [[f32; 2]; 2] = [[3.6, 3.9], [3.6, -3.9]];
/// Where the front steps begin and end, and half their width.
const STEPS: [f32; 3] = [13.2, 15.0, 4.7];
/// The steps from the terrace to the lodge: between which `u`, and from and to which `v`.
pub const SOUTH: [f32; 4] = [-1.55, 0.85, -13.3, -17.8];
pub const SOUTH_FOOT: f32 = 7.05;
/// The foot of the front steps.
pub const FRONT: f32 = 8.27;

fn bend(r: f32, [from, to]: [f32; 2], at: [f32; 2]) -> Vec<[f32; 2]> {
    (0..=BENDS)
        .map(|i| {
            let a = (from + (to - from) * i as f32 / BENDS as f32).to_radians();
            [at[0] + r * a.cos(), at[1] + r * a.sin()]
        })
        .collect()
}

/// The pieces of the lower floor, all of it cut out of the ground, and the yards that lie as low.
pub fn cuts() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all: Vec<_> = floors()
        .into_iter()
        .map(|plan| (wound(HALL.outline(&plan)), LOW))
        .collect();
    all.push((wound(HALL.outline(&grounds::SUNK)), grounds::SUNK_FLOOR));
    all.push((wound(HALL.outline(&grounds::COURT)), grounds::COURT_FLOOR));
    all.push((wound(HALL.outline(&grounds::PATIO)), grounds::PATIO_FLOOR));
    all
}

fn floors() -> Vec<Vec<[f32; 2]>> {
    let r = |[a, b, c, d]: [f32; 4]| vec![[a, b], [c, b], [c, d], [a, d]];
    let mut round = vec![[3.2, -12.1]];
    round.extend(bend(EDGE, [-90.0, -8.4], EDGES[1]));
    round.extend(bend(EDGE, [8.4, 90.0], EDGES[0]));
    round.push([3.2, 12.1]);
    let mut west = vec![[-30.4, 3.5], [-37.4, 3.5]];
    west.extend(bend(BEND.1, [180.0, 270.0], BEND.0));
    vec![
        round,
        r([11.0, -5.05, STEPS[0], 5.05]),
        r([-19.75, -13.3, 3.55, 7.4]),
        r([-3.0, 7.4, 3.2, 12.25]),
        west,
        r([-30.4, -13.35, -19.75, 3.5]),
        r([-26.35, -23.1, -20.05, -13.35]),
        r([-20.05, -24.3, -13.7, -13.3]),
        r([-30.2, 3.5, -19.4, 15.5]),
    ]
}

/// The whole building in plain blocks, for when it is far away: plan, foot and top.
pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    let r = |r: [f32; 4]| wound(HALL.plan(r));
    let mut west = vec![[-22.1, -13.35], [-22.1, 3.5], [-37.4, 3.5]];
    west.extend(bend(BEND.1, [180.0, 270.0], BEND.0));
    vec![
        (wound(HALL.outline(&rotunda::rounded(7.42, 3.8))), 6.0, 15.2),
        (wound(HALL.outline(&rotunda::rounded(6.1, 2.5))), 15.2, 17.3),
        (r([-22.1, -13.3, -13.7, 7.4]), 5.6, 12.5),
        (r([-13.7, -1.8, -3.0, 7.4]), 6.0, 12.5),
        (r([-26.35, -23.1, -20.05, -13.35]), 5.6, 12.5),
        (r([-20.05, -24.3, -13.7, -13.3]), 5.6, 12.5),
        (r([-3.0, 7.4, 3.6, 12.25]), 6.0, 13.4),
        (r([-30.2, 3.5, -19.4, 15.5]), 5.6, 9.55),
        (wound(HALL.outline(&west)), 5.6, 13.95),
    ]
}

pub fn runs() -> Vec<Run> {
    let sill = MAIN + 0.9;
    let low = LOW + 0.85;
    let pair = |id, other, label| {
        Fill::Pair(
            Leaf {
                id,
                label,
                mat: Mat::Steel,
                panes: 1,
                back: false,
                left: true,
                open: false,
            },
            other,
        )
    };
    vec![
        // The main floor: the rest rooms, the corridor, the lobby and the offices.
        Wall2::main([-3.7, 7.4], [-19.75, 7.4], 12.5)
            .window(-9.3, 1.0, sill, 1)
            .window(-11.5, 1.0, sill, 1)
            .window(-15.2, 1.0, sill, 1)
            .window(-17.2, 1.0, sill, 1)
            .run(),
        Wall2::main([-13.7, -1.8], [-7.43, -1.8], 12.5)
            .window(-10.55, 5.6, sill, 7)
            .run(),
        Wall2::main([-13.7, -24.3], [-13.7, -1.8], 12.5)
            .window(-4.3, 3.1, sill, 3)
            .hole(
                -9.7,
                1.95,
                [MAIN, MAIN + 2.15],
                pair("ocmulgee_terrace_left", "ocmulgee_terrace_right", "Terrace door"),
            )
            .window(-7.95, 1.0, sill, 1)
            .window(-11.45, 1.0, sill, 1)
            .window(-15.6, 3.2, sill, 3)
            .window(-20.9, 3.2, sill, 3)
            .run(),
        Wall2::main([-20.05, -24.3], [-13.7, -24.3], 12.5)
            .window(-16.9, 3.2, sill, 3)
            .run(),
        Wall2::main([-20.05, -23.1], [-20.05, -24.3], 12.5).run(),
        Wall2::main([-26.35, -23.1], [-20.05, -23.1], 12.5)
            .window(-23.2, 3.2, sill, 3)
            .run(),
        Wall2::main([-26.35, -13.35], [-26.35, -23.1], 12.5)
            .window(-17.2, 0.8, sill, 1)
            .run(),
        Wall2::main([-19.75, 7.4], [-19.75, 3.5], 12.5).run(),
        Wall2::main([-19.75, 3.5], [-22.1, 3.5], 12.5).run(),
        // The museum hall and the theater.
        Wall2::main([-30.4, -13.35], [-22.1, -13.35], 13.95).run(),
        Wall2::main([-37.4, 3.5], [-37.4, -6.35], 13.95).run(),
        Wall2::main([-22.1, 3.5], [-37.4, 3.5], 13.95).run(),
        // The shop.
        Wall2::main([3.6, 7.42], [3.6, 12.25], 13.4)
            .window(9.9, 3.0, sill, 3)
            .run(),
        Wall2::main([3.6, 12.25], [-3.0, 12.25], 13.4)
            .window(0.3, 3.1, sill, 3)
            .run(),
        Wall2::main([-3.0, 12.25], [-3.0, 7.42], 13.4).run(),
        // The lower floor.
        Wall2::low([-3.0, 7.4], [-19.75, 7.4]).window(-17.0, 1.9, low, 2).run(),
        Wall2::low([-13.7, -13.3], [3.55, -13.3])
            .window(-10.3, 3.2, low, 3)
            .window(-1.0, 3.6, low + 0.35, 3)
            .hole(
                -6.0,
                1.95,
                [LOW, LOW + 2.1],
                pair("ocmulgee_patio_left", "ocmulgee_patio_right", "Patio door"),
            )
            .run(),
        Wall2::low([3.55, -13.3], [3.55, -12.0]).run(),
        Wall2::low([-13.7, -24.3], [-13.7, -9.4])
            .window(-15.9, 3.2, low, 3)
            .window(-21.0, 3.2, low, 3)
            .run(),
        Wall2::low([-20.05, -24.3], [-13.7, -24.3])
            .window(-16.9, 3.2, low, 3)
            .run(),
        Wall2::low([-20.05, -23.1], [-20.05, -24.3]).run(),
        Wall2::low([-26.35, -23.1], [-20.05, -23.1])
            .window(-23.2, 3.2, low, 3)
            .run(),
        Wall2::low([-26.35, -13.35], [-26.35, -23.1])
            .window(-21.2, 2.2, low, 2)
            .window(-14.8, 0.8, low, 1)
            .hole(
                -17.9,
                1.2,
                [LOW, LOW + 2.1],
                Fill::Door(Leaf {
                    id: "ocmulgee_staff",
                    label: "Staff door",
                    mat: Mat::Steel,
                    panes: 1,
                    back: true,
                    left: true,
                    open: false,
                }),
            )
            .run(),
        Wall2::low([-30.4, -13.35], [-26.35, -13.35])
            .window(-28.2, 0.9, low + 0.2, 1)
            .run(),
        Wall2::low([-37.4, 3.5], [-37.4, -6.35])
            .window(0.6, 2.3, low + 0.55, 2)
            .run(),
        Wall2::low([-19.75, 3.5], [-37.4, 3.5])
            .door(-21.1, LOW, "ocmulgee_furnace", "Furnace room door")
            .door(-26.5, LOW, "ocmulgee_furnace_office", "Furnace room door")
            .run(),
        Wall2::new(
            [-19.4, 7.4],
            [-19.4, 15.5],
            [OUTSIDE, within(C(0xb98a62), LOW)],
            0.35,
            [LOW - 0.5, 9.55],
        )
        .proud()
        .hole(
            10.9,
            1.15,
            [LOW, LOW + 2.05],
            Fill::Door(Leaf {
                id: "ocmulgee_court",
                label: "Door to the service court",
                mat: Mat::Terracotta,
                panes: 0,
                back: true,
                left: true,
                open: false,
            }),
        )
        .window(8.9, 1.5, low + 0.1, 2)
        .run(),
        Wall2::new(
            [-19.4, 15.5],
            [-30.2, 15.5],
            [OUTSIDE, within(C(0xb98a62), LOW)],
            0.35,
            [LOW - 0.5, 9.55],
        )
        .proud()
        .run(),
        Wall2::new(
            [-30.2, 15.5],
            [-30.2, 3.5],
            [OUTSIDE, within(C(0xb98a62), LOW)],
            0.35,
            [LOW - 0.5, 9.55],
        )
        .proud()
        .run(),
        // The walls under the terrace and the shop.
        Wall2::low([STEPS[0], -5.05], [STEPS[0], 5.05]).run(),
        Wall2::low([11.6, -5.05], [STEPS[0], -5.05]).run(),
        Wall2::low([STEPS[0], 5.05], [11.6, 5.05]).run(),
        Wall2::low([3.6, 12.25], [-3.0, 12.25]).run(),
        Wall2::low([-3.0, 12.25], [-3.0, 7.4]).run(),
    ]
}

pub fn arcs() -> Vec<Arc> {
    let inner = [PLASTER, WHITE, ALU];
    let theater = |y| Arc {
        at: BEND.0,
        r: [BEND.1 - 0.32, BEND.1 + 0.03],
        turn: [180.0, 270.0],
        y,
        ink: inner,
    };
    let edge = |k: usize, turn, r, y| Arc {
        at: EDGES[k],
        r,
        turn,
        y,
        ink: [WHITE, WHITE, WHITE],
    };
    vec![
        theater([SPLIT, 13.95]),
        theater([LOW - 0.5, SPLIT]),
        edge(0, [8.4, 90.0], [EDGE - 0.32, EDGE + 0.03], [LOW - 0.5, SPLIT]),
        edge(1, [-90.0, -8.4], [EDGE - 0.32, EDGE + 0.03], [LOW - 0.5, SPLIT]),
        // The low wall round the terrace.
        edge(0, [8.4, 90.0], [EDGE - 0.3, EDGE + 0.03], [SPLIT, TERRACE + 0.78]),
        edge(1, [-90.0, -8.4], [EDGE - 0.3, EDGE + 0.03], [SPLIT, TERRACE + 0.78]),
    ]
}

/// The low walls round the terrace that are straight: plan and top.
fn parapets() -> Vec<([f32; 4], f32)> {
    let top = TERRACE + 0.78;
    let [a, b, half] = STEPS;
    vec![
        ([11.45, 4.72, a, 5.08], top),
        ([11.45, -5.08, a, -4.72], top),
        ([a, 4.72, b - 0.2, 5.05], top - 0.45),
        ([a, -5.05, b - 0.2, -4.72], top - 0.45),
        ([3.2, -13.33, 3.58, -11.75], top),
        ([0.85, -13.33, 3.2, -12.94], top),
        ([-13.7, -13.33, -1.55, -12.94], top),
        ([SOUTH[1], SOUTH[3], SOUTH[1] + 0.3, SOUTH[2]], 0.0),
        ([SOUTH[0] - 0.3, SOUTH[3], SOUTH[0], SOUTH[2]], 0.0),
    ]
    .into_iter()
    .filter(|(_, y)| *y > 0.0 && half > 0.0)
    .collect()
}

pub fn build(m: &mut Model) {
    for plan in floors() {
        m.floor(HALL.outline(&plan), LOW, 0.3, Mat::Concrete, Mat::Dirt);
    }
    // The main floor, and the terrace round the rotunda in strips.
    for r in [
        [-19.75, -13.3, -17.9, -6.92],
        [-17.9, -13.3, -13.7, -1.8],
        [-19.75, -2.5, -17.9, -1.8],
        [-19.75, -1.8, -7.3, 7.4],
        [-3.0, 7.3, 3.6, 12.25],
        [-20.05, -24.3, -13.7, -13.3],
        [-22.35, -13.35, -19.75, 3.5],
    ] {
        m.floor(HALL.plan(r), MAIN, 0.27, Mat::Concrete, Mat::Stucco);
    }
    // Not over the south stairs.
    for r in [[-26.35, -23.1, -20.05, -16.15], [-22.4, -16.15, -20.05, -13.35]] {
        m.floor(HALL.plan(r), MAIN, 0.27, Mat::Concrete, Mat::Stucco);
    }
    let mut west = vec![[-22.1, -13.35], [-22.1, 3.5], [-37.4, 3.5]];
    west.extend(bend(BEND.1, [180.0, 270.0], BEND.0));
    m.floor(HALL.outline(&west), MAIN, 0.27, Mat::Concrete, Mat::Stucco);
    m.floor(
        HALL.outline(&rotunda::rounded(7.3, 3.68)),
        MAIN,
        0.27,
        Mat::Concrete,
        Mat::Stucco,
    );
    for r in [
        [-13.7, -13.3, 3.55, -7.38],
        [-13.7, -7.38, -7.38, -1.8],
        [7.38, -5.05, STEPS[0], 5.05],
    ] {
        m.floor(HALL.plan(r), TERRACE, 0.25, Mat::Rose, Mat::Stucco);
    }
    for (k, sign) in [(0, 1.0), (1, -1.0)] {
        let outer = bend(EDGE - 0.05, [90.0, 8.4], [EDGES[0][0], EDGES[0][1]]);
        let inner = bend(3.75, [90.0, 0.0], [3.62, 3.62]);
        for i in 0..BENDS {
            let quad = [outer[i], outer[i + 1], inner[i + 1], inner[i]].map(|[u, v]| [u, v * sign]);
            m.floor(HALL.outline(&quad), TERRACE, 0.25, Mat::Rose, Mat::Stucco);
        }
        // From the bend to the front.
        let [u, v] = outer[BENDS];
        m.floor(
            HALL.outline(&[[7.3, 3.6 * sign], [u, 3.6 * sign], [u, v * sign], [7.3, v * sign]]),
            TERRACE - 0.004 - 0.001 * k as f32,
            0.24,
            Mat::Rose,
            Mat::Stucco,
        );
    }
    let [a, b, half] = STEPS;
    outdoors::steps(
        m,
        HALL.at(b, 0.0),
        HALL.at(a, 0.0),
        2.0 * half,
        [FRONT, TERRACE],
        Mat::Concrete,
    );
    let u = (SOUTH[0] + SOUTH[1]) / 2.0;
    outdoors::steps(
        m,
        HALL.at(u, SOUTH[3]),
        HALL.at(u, SOUTH[2]),
        SOUTH[1] - SOUTH[0],
        [SOUTH_FOOT, TERRACE],
        Mat::Concrete,
    );
    for (r, top) in parapets() {
        boxed(m, Mat::Trim, r, [if r[0] < STEPS[0] { SPLIT } else { 7.0 }, top]);
    }
    // The cheeks of the south steps go down with them.
    for u in [SOUTH[0] - 0.3, SOUTH[1]] {
        for i in 0..5 {
            let v = SOUTH[2] + (SOUTH[3] - SOUTH[2]) * i as f32 / 5.0;
            let y = TERRACE + (SOUTH_FOOT - TERRACE) * i as f32 / 5.0;
            boxed(m, Mat::Trim, [u, v - 0.9, u + 0.3, v], [6.0, y + 0.55]);
        }
    }
    // The walls beside the front steps end in scrolls.
    for v in [5.9, -5.9] {
        m.solid(
            Mat::Trim,
            outdoors::round(HALL.at(14.9, v), 1.05, 18),
            7.6,
            FRONT + 0.75,
        );
    }
    // The roof over the garage's door and that over the terrace door.
    m.show(
        Mat::Trim,
        HALL.plan([-13.72, -12.3, -12.3, -7.1]),
        MAIN + 2.5,
        MAIN + 2.68,
    );
    m.show(
        Mat::Trim,
        HALL.plan([-38.5, -6.2, -37.35, -2.7]),
        LOW + 2.72,
        LOW + 2.92,
    );
    m.show(
        Mat::Trim,
        HALL.plan([-27.6, -19.2, -26.3, -16.6]),
        LOW + 2.45,
        LOW + 2.62,
    );
    for v in [9.9, 10.3] {
        m.solid(Mat::Steel, outdoors::round(HALL.at(-19.1, v), 0.13, 10), 7.6, 13.4);
    }
    for (u, v, y) in [
        (-13.0, -9.7, MAIN + 2.4),
        (-26.9, -17.9, LOW + 2.35),
        (-37.9, -4.4, LOW + 2.6),
        (10.3, 0.0, MAIN + 2.35),
    ] {
        m.light(HALL.at(u, v), y, 25_000.0, 9.0);
    }
}

pub fn draw(s: &mut Scene) {
    // The roofs.
    let r = |[a, b, c, d]: [f32; 4]| [[a, b], [c, b], [c, d], [a, d]];
    for (rect, y) in [
        ([-19.75, -1.8, -3.6, 7.2], 12.3),
        ([-22.0, -13.2, -13.9, -1.8], 12.3),
        ([-22.0, -1.8, -19.75, 3.3], 12.3),
        ([-26.1, -22.9, -20.1, -13.4], 12.3),
        ([-20.1, -24.1, -13.9, -13.2], 12.3),
        ([-2.8, 7.4, 3.4, 12.0], 13.2),
        ([-30.0, 3.5, -19.6, 15.3], 9.35),
    ] {
        HALL.level(s, ROOF, &r(rect), y, true);
        let [a, b, c, d] = rect;
        HALL.level(
            s,
            PLASTER,
            &r([a, b, if c == -3.6 { -7.3 } else { c }, d]),
            y - 0.28,
            false,
        );
    }
    let mut west = vec![[-22.2, -13.2], [-22.2, 3.3], [-37.2, 3.3]];
    west.extend(bend(BEND.1 - 0.2, [180.0, 270.0], BEND.0));
    HALL.level(s, ROOF, &west, 13.7, true);
    // The caps of the walls.
    for run in shell_runs() {
        let f = run.front();
        slab(
            s,
            ALU,
            f,
            [-0.03, run.length() + 0.03],
            [run.high - 0.1, run.high + 0.03],
            [-0.38, 0.04],
        );
        // The dark strip at the foot of the walls on the terrace.
    }
    for [a, b] in [
        [[-13.7, -13.0], [-13.7, -1.8]],
        [[-13.7, -1.8], [-7.4, -1.8]],
        [[3.6, 7.4], [3.6, 11.9]],
    ] {
        let (f, long) = edge(a, b);
        slab(s, GREY, f, [0.0, long], [TERRACE, TERRACE + 0.13], [-0.02, 0.05]);
    }
    // The bars of the panes: every window has four long ones, one over the other.
    for run in RUNS.iter() {
        for h in run
            .holes
            .iter()
            .filter(|h| matches!(h.fill, Fill::Glass(_)) && h.y[1] - h.y[0] < 1.3)
        {
            for i in 1..4 {
                let y = h.y[0] + (h.y[1] - h.y[0]) * i as f32 / 4.0;
                slab(
                    s,
                    ALU,
                    run.front(),
                    [h.at[0] + 0.02, h.at[1] - 0.02],
                    [y - 0.02, y + 0.02],
                    [-0.21, -0.14],
                );
            }
        }
    }
    joints(s);
    scrolls(s);
    // The vents that take the rain from the roofs, and their pipes.
    for (u, v, top) in [(-21.0, -23.13, 12.2), (-14.4, -24.33, 12.2)] {
        let f = HALL.facing(v);
        slab(
            s,
            C(0xb9bcbb),
            f,
            [u - 0.18, u + 0.18],
            [top - 0.35, top - 0.05],
            [0.0, 0.2],
        );
        slab(s, C(0xb9bcbb), f, [u - 0.05, u + 0.05], [6.0, top - 0.35], [0.0, 0.07]);
    }
    // The garage's door, in a red frame.
    let f = HALL.left(-37.4);
    let v = 4.4;
    slab(s, RED, f, [v - 1.45, v + 1.45], [LOW - 0.1, LOW + 2.6], [-0.05, 0.02]);
    for i in 0..5 {
        let y = LOW - 0.1 + 0.5 * i as f32;
        slab(
            s,
            C(0xd9d6cb),
            f,
            [v - 1.25, v + 1.25],
            [y + 0.01, y + 0.49],
            [0.0, 0.05],
        );
    }
    for u in [-0.7, 0.7] {
        slab(
            s,
            DARK,
            f,
            [v + u - 0.2, v + u + 0.2],
            [LOW + 1.5, LOW + 1.68],
            [0.04, 0.06],
        );
    }
    // A thin mast.
    let p = HALL.at(-22.6, -12.8);
    drum(s, ALU, [p.x, p.y], (13.7, 0.05), (22.0, 0.05), 8, 0.0);
}

fn shell_runs() -> impl Iterator<Item = &'static Run> {
    RUNS.iter()
        .filter(|r| r.high > 9.5 && r.high < 14.5 && r.sides[0].floor.is_none() && r.sides[1].floor.is_some())
}

/// The joints between the slabs of the terrace.
fn joints(s: &mut Scene) {
    let inside = |u: f32, v: f32| {
        let square = |half: f32, r: f32| {
            let d = vec2(u.abs() - (half - r), v.abs() - (half - r));
            d.max(Vec2::ZERO).length() < r && u.abs() < half && v.abs() < half
        };
        if square(7.42, 3.8) {
            return false;
        }
        let bow = v.abs() > 3.9 && u > 3.6 && vec2(u - 3.6, v.abs() - 3.9).length() < EDGE - 0.34;
        let shop = v > 7.4 && u < 3.6;
        (u > -13.7 && u < 3.2 && v > -12.98 && v < -1.8 && !(u > -7.4 && v > -7.4))
            || ((3.2..3.6).contains(&u) && v < -7.3 && v > -11.7)
            || (bow && !shop)
            || (u > 7.4 && u < STEPS[0] && v.abs() < 4.7)
    };
    let mut line = |along: bool, fixed: f32| {
        let mut from: Option<f32> = None;
        let mut t = -14.0;
        while t < 14.0 {
            let ok = if along { inside(t, fixed) } else { inside(fixed, t) };
            match (ok, from) {
                (true, None) => from = Some(t),
                (false, Some(a)) => {
                    let r = if along {
                        [a, fixed - 0.008, t - 0.1, fixed + 0.008]
                    } else {
                        [fixed - 0.008, a, fixed + 0.008, t - 0.1]
                    };
                    HALL.level(
                        s,
                        C(0x8b5f58),
                        &[[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]],
                        TERRACE + if along { 0.009 } else { 0.014 },
                        true,
                    );
                    from = None;
                }
                _ => {}
            }
            t += 0.1;
        }
    };
    for i in -16..16 {
        line(true, i as f32 * 0.81);
        line(false, i as f32 * 0.81);
    }
}

fn scrolls(s: &mut Scene) {
    for v in [5.9, -5.9] {
        let p = HALL.at(14.9, v);
        for r in [0.95, 0.6] {
            drum(
                s,
                C(0xd6d1c3),
                [p.x, p.y],
                (FRONT + 0.74, r),
                (FRONT + 0.74 + (1.1 - r) * 0.2, r - 0.12),
                18,
                0.0,
            );
        }
    }
}
