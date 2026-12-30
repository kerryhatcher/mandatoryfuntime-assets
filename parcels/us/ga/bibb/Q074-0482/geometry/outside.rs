//! The blocks, the canopy with the entrance under it, the terrace and its steps, and the porch and the walk at the back.

use super::*;

const BRICK: Ink = C(0x9a5c38);
const DARK_BRICK: Ink = C(0x7f4a2d);
const METAL: Ink = C(0x33302d);
const RIB: Ink = C(0x5d7a7c);
const GOLD: Ink = C(0x9b8440);
const SEAM: Ink = C(0x7d6a32);
const MEMBRANE: Ink = C(0xd8d8d2);
const FRAME: Ink = C(0x24211f);
const GLASS: Ink = C(0x2c3940);
const PALE: Ink = C(0xb9bab4);
const WHITE: Ink = C(0xe6e6e0);

/// The steps up from the sidewalk: from the first to the last `u`.
const STEPS: [f32; 2] = [11.6, 14.6];

/// The middles of the two piers on the north side.
pub const PIERS: [f32; 2] = [7.0, 15.4];

/// The wall round the terrace, the side of the steps, and the planter on their other side: plan and top.
pub const LOW_WALLS: [([f32; 4], f32); 4] = [
    ([14.9, -0.5, 25.7, -0.25], PARAPET),
    ([25.45, -0.25, 25.7, 2.4], PARAPET),
    ([14.6, -1.5, 14.9, -0.25], ENTRY + 0.5),
    ([7.6, -1.1, 11.6, -0.02], 19.3),
];

pub fn build(m: &mut Model) {
    // The terrace and the floor under the canopy are one level.
    // Its edges lie inside the wall round it.
    for plan in [CANOPY, [TERRACE[0], TERRACE[1] + 0.1, TERRACE[2] - 0.1, TERRACE[3]]] {
        m.solid(Mat::RedBrick, SITE.plan(plan), FOOT, ENTRY - 0.31);
        m.floor(SITE.plan(plan), ENTRY, 0.3, Mat::Concrete, Mat::Concrete);
    }
    let [a, b] = STEPS;
    let (foot, head) = (SITE.at((a + b) / 2.0, -2.2), SITE.at((a + b) / 2.0, -0.5));
    outdoors::steps(m, foot, head, b - a, [map::ground(foot), ENTRY], Mat::RedBrick);
    for u in [a + 0.12, b - 0.12] {
        let [foot, head] = [SITE.at(u, -2.2), SITE.at(u, -0.5)];
        outdoors::handrail(m, foot, head, [map::ground(foot), ENTRY], Mat::Metal);
    }
    // The posts at the back.
    let porch = [[11.45, 21.75], [14.75, 21.75]];
    let walk = [20.4, 23.3, 26.2, 29.1].into_iter().flat_map(|v| [[6.4, v], [7.4, v]]);
    for (p, top) in porch
        .into_iter()
        .map(|p| (p, PORCH_TOP - 0.3))
        .chain(walk.map(|p| (p, WALK_TOP - 0.3)))
    {
        let at = SITE.at(p[0], p[1]);
        m.solid(
            Mat::Metal,
            outdoors::post_plan(at, 0.06).to_vec(),
            map::ground(at) - 0.3,
            top,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for b in &BLOCKS {
        block_of(s, b);
    }
    for ([u0, v0, u1, v1], top) in LOW_WALLS {
        SITE.cuboid(s, BRICK, [u0, u1], [FOOT, top], [v0, v1]);
    }
    front(s);
    chapel(s);
    entrance(s);
    sides(s);
    for (plan, top) in [(CANOPY, CANOPY_TOP), (PORCH, PORCH_TOP), (WALK, WALK_TOP)] {
        let deep = if top == CANOPY_TOP { 0.75 } else { 0.3 };
        flat_roof(s, plan, top, deep);
    }
    // The ribs in the canopy's band, and its light.
    let f = SITE.facing(CANOPY[1]);
    ribs(s, f, [CANOPY[0], CANOPY[2]], [CANOPY_TOP - 0.6, CANOPY_TOP - 0.15]);
    let p = SITE.p3(13.6, CANOPY_TOP - 0.8, 1.2);
    block(
        s,
        M(Mat::SignGlow),
        p,
        SITE.turned(Vec2::X),
        Vec3::new(0.35, 0.08, 0.35),
    );
    // On the roof.
    for ([u, v], tall) in [([2.6, 4.6], 0.9), ([2.9, 8.1], 1.3), ([2.6, 12.2], 0.9)] {
        let low = roof_at(&MAIN, v);
        SITE.cuboid(s, PALE, [u - 0.65, u + 0.65], [low, low + tall], [v - 0.7, v + 0.7]);
        let at = SITE.at(u, v);
        drum(
            s,
            FRAME,
            at.into(),
            (low + tall, 0.45),
            (low + tall + 0.03, 0.45),
            14,
            0.0,
        );
    }
    let vents = [
        ([10.2, 13.4], &MAIN),
        ([13.0, 17.0], &MIDDLE),
        ([20.9, 19.6], &CHAPEL),
        ([21.9, 19.6], &CHAPEL),
    ];
    for ([u, v], b) in vents {
        let low = roof_at(b, v);
        drum(s, FRAME, SITE.at(u, v).into(), (low, 0.12), (low + 0.35, 0.12), 8, 0.0);
    }
    // The aerial in the photo.
    let low = roof_at(&MAIN, 9.0);
    drum(
        s,
        FRAME,
        SITE.at(5.5, 9.0).into(),
        (low, 0.03),
        (low + 3.0, 0.02),
        6,
        0.0,
    );
}

/// How high the membrane of a roof is, a little under the top of the band.
fn roof_at(b: &Block, v: f32) -> f32 {
    b.front + (b.back - b.front) * (v - b.plan[1]) / (b.plan[3] - b.plan[1]) - 0.1
}

/// The brick walls of a block, its band of metal and its roof. The chapel's front is drawn with its doorway instead.
fn block_of(s: &mut Scene, b: &Block) {
    let [u0, v0, u1, v1] = b.plan;
    let (front, back) = (b.front, b.back);
    if front != CHAPEL.front {
        poly(
            s,
            BRICK,
            SITE.facing(v0),
            &[[u0, FOOT], [u1, FOOT], [u1, front], [u0, front]],
            0.0,
        );
    }
    poly(
        s,
        BRICK,
        SITE.behind(v1),
        &[[-u1, FOOT], [-u0, FOOT], [-u0, back], [-u1, back]],
        0.0,
    );
    poly(
        s,
        BRICK,
        SITE.right(u1),
        &[[v0, FOOT], [v1, FOOT], [v1, back], [v0, front]],
        0.0,
    );
    poly(
        s,
        BRICK,
        SITE.left(u0),
        &[[-v1, FOOT], [-v0, FOOT], [-v0, front], [-v1, back]],
        0.0,
    );
    SITE.slope(
        s,
        [MEMBRANE, METAL],
        &[
            [u0, front - 0.1, v0],
            [u1, front - 0.1, v0],
            [u1, back - 0.1, v1],
            [u0, back - 0.1, v1],
        ],
    );
    // The band stands a little out from the wall, and has upright ribs in its lower half.
    let out = 0.1;
    slab(
        s,
        METAL,
        SITE.facing(v0),
        [u0 - out, u1 + out],
        [front - BAND, front],
        [-0.15, out],
    );
    slab(
        s,
        METAL,
        SITE.behind(v1),
        [-u1 - out, -u0 + out],
        [back - BAND, back],
        [-0.15, out],
    );
    prism(
        s,
        METAL,
        SITE.right(u1),
        &[[v0, front - BAND], [v1, back - BAND], [v1, back], [v0, front]],
        [-0.15, out],
    );
    prism(
        s,
        METAL,
        SITE.left(u0),
        &[[-v1, back - BAND], [-v0, front - BAND], [-v0, front], [-v1, back]],
        [-0.15, out],
    );
    ribs(s, SITE.facing(v0 - out), [u0, u1], [front - BAND + 0.05, front - 0.2]);
    let along = |f: Face, way: f32, s: &mut Scene| {
        for i in 0..((v1 - v0) / 0.5) as usize {
            let v = v0 + 0.25 + 0.5 * i as f32;
            let top = roof_at(b, v) + 0.1;
            slab(
                s,
                RIB,
                f,
                [way * v - 0.13, way * v + 0.13],
                [top - BAND + 0.05, top - 0.24],
                [0.0, 0.015],
            );
        }
    };
    along(SITE.right(u1 + out), 1.0, s);
    along(SITE.left(u0 - out), -1.0, s);
}

fn ribs(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: [f32; 2]) {
    let count = ((b - a) / 0.5) as usize;
    let each = (b - a) / count as f32;
    for i in 0..count {
        let u = a + each * (i as f32 + 0.5);
        slab(s, RIB, f, [u - 0.14, u + 0.14], y, [0.0, 0.015]);
    }
}

fn flat_roof(s: &mut Scene, [u0, v0, u1, v1]: [f32; 4], top: f32, deep: f32) {
    SITE.cuboid(
        s,
        METAL,
        [u0 + 0.02, u1 - 0.02],
        [top - deep, top - 0.02],
        [v0, v1 - 0.02],
    );
    SITE.cuboid(
        s,
        MEMBRANE,
        [u0 + 0.12, u1 - 0.12],
        [top - 0.02, top + 0.02],
        [v0 + 0.1, v1 - 0.12],
    );
}

/// Gold metal between two edges, in upright strips.
fn gold(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: [f32; 2], d: f32) {
    slab(s, GOLD, f, [a, b], y, [d - 0.02, d]);
    let count = ((b - a) / 0.36).round() as usize;
    for i in 1..count {
        let u = a + (b - a) * i as f32 / count as f32;
        slab(s, SEAM, f, [u - 0.012, u + 0.012], y, [d, d + 0.008]);
    }
}

/// The front of the tall block: a gold panel from top to bottom, a low window under it, and the name.
fn front(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let [a, b] = [4.45, 6.6];
    gold(s, f, [a, b], [18.7, MAIN.front - BAND], 0.03);
    slab(s, GLASS, f, [a, b], [17.75, 18.7], [0.0, 0.02]);
    for i in 0..=4 {
        let u = a + (b - a) * i as f32 / 4.0;
        slab(
            s,
            FRAME,
            f,
            [(u - 0.03).max(a), (u + 0.03).min(b)],
            [17.75, 18.7],
            [0.02, 0.05],
        );
    }
    for (line, y) in [("HUTCHINGS", 20.45), ("FUNERAL HOME", 20.1)] {
        s.letters(Mat::Charcoal, line, f.p(8.8, y, 0.03), f.right, f.out, 0.03);
    }
    // A lamp on the wall, and the drain pipe at the corner by the entrance.
    slab(s, FRAME, f, [2.0, 2.2], [21.0, 21.25], [0.0, 0.22]);
    slab(s, METAL, f, [10.62, 10.72], [19.3, CANOPY_TOP - 0.75], [0.0, 0.1]);
}

/// The chapel's front: a doorway set back into the wall, gold over dark doors, between two lanterns.
fn chapel(s: &mut Scene) {
    let [u0, v0, u1, _] = CHAPEL.plan;
    let f = SITE.facing(v0);
    let way = Gap::new(20.4, 1.0, [ENTRY, CHAPEL.front - BAND], 0.0);
    let deep = 0.7;
    brickwork(
        s,
        BRICK,
        f,
        [u0, u1],
        [FOOT, CHAPEL.front],
        deep,
        &[Gap {
            foot: ENTRY - 0.02,
            spring: way.spring + 0.02,
            ..way
        }],
    );
    let (a, b) = (way.u - way.half, way.u + way.half);
    gold(s, f, [a, b], [20.65, way.spring], -deep + 0.04);
    slab(s, FRAME, f, [a, b], [ENTRY, 20.65], [-deep, -deep + 0.05]);
    for u in [way.u - 0.5, way.u + 0.5] {
        slab(
            s,
            C(0x3a2c25),
            f,
            [u - 0.44, u + 0.44],
            [ENTRY + 0.06, 20.55],
            [-deep + 0.05, -deep + 0.08],
        );
        slab(
            s,
            GOLD,
            f,
            [
                u - 0.02 * (u - way.u).signum() - 0.4 * (u - way.u).signum() - 0.02,
                u - 0.42 * (u - way.u).signum() + 0.02,
            ],
            [19.4, 19.75],
            [-deep + 0.08, -deep + 0.13],
        );
    }
    for u in [18.8, 21.95] {
        slab(s, FRAME, f, [u - 0.09, u + 0.09], [20.5, 21.15], [0.0, 0.2]);
        slab(s, M(Mat::SignGlow), f, [u - 0.06, u + 0.06], [20.6, 21.0], [0.2, 0.21]);
    }
    s.letters(Mat::Charcoal, "CHAPEL", f.p(23.2, 20.75, 0.03), f.right, f.out, 0.035);
    slab(s, FRAME, f, [23.6, 23.8], [21.55, 21.75], [0.0, 0.25]);
    // The pale slots in the wall of the terrace, and the flowers behind its top.
    let f = SITE.facing(TERRACE[1]);
    for u in [18.7, 20.6, 22.8] {
        slab(s, WHITE, f, [u - 0.07, u + 0.07], [18.3, 19.1], [0.0, 0.015]);
    }
}

/// Glass doors in dark frames, in the shade of the canopy.
fn entrance(s: &mut Scene) {
    let f = SITE.facing(MIDDLE.plan[1]);
    let (a, b, top) = (10.95, 14.75, CANOPY_TOP - 0.75);
    slab(s, GLASS, f, [a, b], [ENTRY, top], [0.0, 0.03]);
    for u in [a, 11.85, 12.85, 13.85, b - 0.08] {
        slab(s, FRAME, f, [u, u + 0.08], [ENTRY, top], [0.03, 0.09]);
    }
    for y in [ENTRY, ENTRY + 2.15, top - 0.08] {
        slab(s, FRAME, f, [a, b], [y, y + 0.08], [0.03, 0.085]);
    }
    for u in [12.72, 13.02] {
        slab(s, GOLD, f, [u, u + 0.04], [19.4, 19.8], [0.09, 0.14]);
    }
    s.letters(
        Mat::WhitePaint,
        "536",
        f.p(13.4, ENTRY + 2.35, 0.05),
        f.right,
        f.out,
        0.025,
    );
}

/// The narrow windows over the chapel, the pale foot of its south wall, the piers on the north, and doors at the back.
fn sides(s: &mut Scene) {
    let f = SITE.right(MIDDLE.plan[2]);
    for (v, low, high) in [(6.35, 22.65, 24.75), (11.35, 22.65, 24.2)] {
        slab(s, FRAME, f, [v - 0.35, v + 0.35], [low, high], [0.0, 0.03]);
        slab(
            s,
            C(0x7f98a3),
            f,
            [v - 0.29, v + 0.29],
            [low + 0.06, high - 0.06],
            [0.03, 0.036],
        );
    }
    let f = SITE.right(CHAPEL.plan[2]);
    slab(s, PALE, f, [CHAPEL.plan[1], CHAPEL.plan[3]], [FOOT, 18.4], [0.0, 0.03]);
    let low = map::ground(SITE.at(26.2, 5.0));
    slab(s, FRAME, f, [4.4, 5.6], [low - 0.2, low + 1.4], [0.03, 0.05]);
    let f = SITE.left(0.0);
    for v in PIERS {
        slab(
            s,
            DARK_BRICK,
            f,
            [-v - 0.45, -v + 0.45],
            [FOOT, roof_at(&MAIN, v) - 0.55],
            [0.0, 0.3],
        );
    }
    let f = SITE.behind(MAIN.plan[3]);
    for (u, wide) in [(6.9, 0.5), (13.1, 0.95)] {
        let low = map::ground(SITE.at(u, MAIN.plan[3] + 0.5));
        slab(
            s,
            FRAME,
            f,
            [-u - wide - 0.06, -u + wide + 0.06],
            [low - 0.2, low + 2.16],
            [0.0, 0.04],
        );
        slab(s, PALE, f, [-u - wide, -u + wide], [low, low + 2.1], [0.04, 0.06]);
    }
}
