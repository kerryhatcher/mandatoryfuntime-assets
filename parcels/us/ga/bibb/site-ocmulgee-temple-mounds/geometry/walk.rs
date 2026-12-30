//! The boardwalk with its slope and stairs up the large mound, and the short stairs up the small one, all of weathered wood.

use super::*;
use crate::city::world::parcels::ellamae_league_house::beam;

const HALF: f32 = 0.85;
/// The middle of the walk from the gravel path to the top, with the heights that lidar has for its boards. It only bends where it is level.
const LINE: [[f32; 3]; 19] = [
    [1615.4, -2.62, -1041.0],
    [1617.0, -1.6, -1037.3],
    [1624.7, 0.45, -1018.9],
    [1627.1, 1.16, -1013.2],
    [1627.45, 1.18, -1011.5],
    [1628.8, 1.2, -982.9],
    [1626.2, 1.2, -982.9],
    [1624.3, 2.38, -982.9],
    [1623.5, 2.38, -982.9],
    [1623.1, 2.38, -983.35],
    [1620.2, 5.2, -986.7],
    [1619.6, 5.2, -987.4],
    [1619.0, 5.2, -990.0],
    [1618.3, 8.4, -995.0],
    [1618.0, 8.4, -996.8],
    [1616.4, 8.4, -997.6],
    [1612.3, 11.18, -999.6],
    [1610.2, 11.18, -1000.6],
    [1609.45, 11.18, -1003.62],
];
/// The parts of it that are stairs, by the point where each begins.
const STAIRS: [usize; 4] = [6, 9, 12, 15];
const TOP: f32 = 11.2;
/// The platform on top, and its end that lies on the ground there.
const DECK: [[f32; 2]; 4] = [
    [1605.2, -1005.2],
    [1610.4, -1006.6],
    [1611.0, -1004.1],
    [1605.7, -1002.7],
];
const END: [[f32; 2]; 4] = [
    [1603.9, -1004.15],
    [1605.35, -1004.6],
    [1605.75, -1002.8],
    [1604.2, -1002.45],
];
/// The steps from the end of the boardwalk down to the grass, and those up the small mound: foot, head and width.
const DOWN: ([f32; 3], [f32; 3], f32) = ([1627.6, 0.32, -980.0], [1627.6, 1.2, -982.05], 1.3);
const LESSER: ([f32; 3], [f32; 3], f32) = ([1526.4, 0.5, -1050.5], [1522.2, 3.0, -1054.1], 1.3);

const WOOD: Ink = C(0x9c9182);
const DARK: Ink = C(0x7a7063);
const PALE: Ink = C(0xaaa092);

pub fn near(p: Vec2) -> f32 {
    outdoors::from_line(p, &LINE.map(|[x, _, z]| vec2(x, z)))
        .min(p.distance(vec2(1607.5, -1004.5)) - 3.0)
        .min(outdoors::from_line(p, &[vec2(1526.4, -1050.5), vec2(1522.2, -1054.1)]))
}

/// The edges of the walk at each of its points: left and right as one goes up.
fn edges() -> Vec<[Vec3; 2]> {
    let line = LINE.map(Vec3::from);
    (0..line.len())
        .map(|i| {
            let way = |a: usize, b: usize| (line[b] - line[a]).xz().normalize();
            let before = if i > 0 { way(i - 1, i) } else { way(0, 1) };
            let after = if i + 1 < line.len() { way(i, i + 1) } else { before };
            let across = (before.perp() + after.perp()).normalize();
            let far = across * HALF / across.dot(after.perp());
            [-1.0, 1.0].map(|side| line[i] + vec3(far.x, 0.0, far.y) * side)
        })
        .collect()
}

fn stairs(i: usize) -> bool {
    STAIRS.contains(&i)
}

/// The lines of the rails, at the height of the boards.
fn rails() -> Vec<Vec<Vec3>> {
    let edges = edges();
    let at = |[x, z]: [f32; 2]| vec3(x, TOP, z);
    let mut left: Vec<Vec3> = edges.iter().map(|e| e[0]).collect();
    let mut right: Vec<Vec3> = edges.iter().map(|e| e[1]).collect();
    // One side goes round the platform, the other to its end.
    let last = left.len() - 1;
    let (l, r) = (left[last], right[last]);
    let east = if l.x > r.x { &mut left } else { &mut right };
    east.extend([at([1610.95, -1004.15]), at(DECK[1]), at(DECK[0]), at(END[0])]);
    let west = if l.x > r.x { &mut right } else { &mut left };
    west.extend([at([1605.72, -1002.75]), at(END[3])]);
    // The gap for the steps down is in the side toward them.
    let mut all = Vec::new();
    for line in [left, right] {
        match line
            .windows(2)
            .position(|w| w[0].z > -982.3 && w[1].z > -982.3 && (w[0].y - w[1].y).abs() < 0.05)
        {
            Some(i) => {
                let gap = |x: f32| vec3(x, 1.2, line[i].z);
                all.push(line[..=i].iter().copied().chain([gap(DOWN.0[0] + 0.68)]).collect());
                all.push(
                    [gap(DOWN.0[0] - 0.68)]
                        .into_iter()
                        .chain(line[i + 1..].iter().copied())
                        .collect(),
                );
            }
            None => all.push(line),
        }
    }
    for (foot, head, wide) in [DOWN, LESSER] {
        let (a, b) = (Vec3::from(foot), Vec3::from(head));
        let side = (b - a).xz().normalize().perp() * wide / 2.0;
        all.extend([1.0, -1.0].map(|k| vec![a + vec3(side.x, 0.0, side.y) * k, b + vec3(side.x, 0.0, side.y) * k]));
    }
    all
}

/// The bench along the far side of the platform.
fn bench() -> [[f32; 2]; 4] {
    [
        [1605.6, -1005.27],
        [1609.9, -1006.42],
        [1609.8, -1006.0],
        [1605.5, -1004.85],
    ]
}

pub fn draw(s: &mut Scene) {
    let edges = edges();
    let up = Vec3::Y;
    for i in 1..LINE.len() {
        let [a, b] = [edges[i - 1], edges[i]];
        if stairs(i - 1) {
            flight(s, a, b);
            continue;
        }
        sheet3(s, WOOD, &[a[0], b[0], b[1], a[1]], a[0] + up * 100.0);
        sheet3(
            s,
            DARK,
            &[a[0] - up * 0.05, b[0] - up * 0.05, b[1] - up * 0.05, a[1] - up * 0.05],
            a[0] - up * 100.0,
        );
        // The gaps between the boards.
        let n = (a[0].midpoint(a[1]).distance(b[0].midpoint(b[1])) / 0.3) as usize;
        for k in 1..n {
            let t = k as f32 / n as f32;
            let d = (b[0] - a[0]) * 0.012 / a[0].distance(b[0]).max(0.1);
            let (p, q) = (a[0].lerp(b[0], t) + up * 0.008, a[1].lerp(b[1], t) + up * 0.008);
            sheet3(s, DARK, &[p - d, p + d, q + d, q - d], p + up * 100.0);
        }
        for side in 0..2 {
            beam(s, DARK, a[side] - up * 0.17, b[side] - up * 0.17, [0.07, 0.24]);
        }
    }
    for plan in [DECK, END] {
        let on = |y: f32| plan.map(|[x, z]| vec3(x, y, z));
        sheet3(s, WOOD, &on(TOP), on(TOP + 100.0)[0]);
        sheet3(s, DARK, &on(TOP - 0.05), on(TOP - 100.0)[0]);
        for i in 0..4 {
            let [a, b] = [on(TOP - 0.17)[i], on(TOP - 0.17)[(i + 1) % 4]];
            beam(s, DARK, a.lerp(b, 0.02), b.lerp(a, 0.02), [0.07, 0.22]);
        }
    }
    for k in 1..18 {
        let t = k as f32 / 18.0;
        let [a, b, c, d] = DECK.map(|[x, z]| vec3(x, TOP + 0.008, z));
        let (p, q) = (a.lerp(b, t), d.lerp(c, t));
        let w = (b - a).normalize() * 0.012;
        sheet3(s, DARK, &[p - w, p + w, q + w, q - w], p + up * 100.0);
    }
    let seat = bench().map(|[x, z]| vec3(x, TOP + 0.42, z));
    block(
        s,
        PALE,
        (seat[0] + seat[2]) / 2.0,
        (seat[1] - seat[0]).normalize(),
        vec3(4.4, 0.06, 0.4),
    );
    for t in [0.08, 0.5, 0.92] {
        block(
            s,
            DARK,
            seat[0].lerp(seat[1], t).midpoint(seat[3].lerp(seat[2], t)) - up * 0.22,
            (seat[1] - seat[0]).normalize(),
            vec3(0.1, 0.4, 0.34),
        );
    }
    for (foot, head, wide) in [DOWN, LESSER] {
        let (a, b) = (Vec3::from(foot), Vec3::from(head));
        let side = (b - a).xz().normalize().perp() * wide / 2.0;
        let side = vec3(side.x, 0.0, side.y);
        flight(s, [a + side, a - side], [b + side, b - side]);
    }
    for line in rails() {
        rail(s, &line);
    }
    // What it stands on: posts with a foot of concrete, and braces where they are tall.
    for (i, w) in LINE.windows(2).enumerate() {
        let n = (Vec3::from(w[0]).xz().distance(Vec3::from(w[1]).xz()) / 2.6).floor() as usize;
        for k in 0..=n {
            if k == 0 && i > 0 && Vec3::from(LINE[i - 1]).xz().distance(Vec3::from(w[0]).xz()) < 1.2 {
                continue;
            }
            let t = k as f32 / (n + 1) as f32;
            let tops = [0, 1].map(|side| edges[i][side].lerp(edges[i + 1][side], t) - up * 0.28);
            stand(s, tops);
        }
    }
    let on = |[x, z]: [f32; 2]| vec3(x, TOP - 0.28, z);
    stand(s, [on([1610.3, -1006.4]), on([1610.8, -1004.2])]);
    stand(s, [on([1607.8, -1005.75]), on([1608.3, -1003.5])]);
}

fn stand(s: &mut Scene, tops: [Vec3; 2]) {
    let feet = tops.map(|p| vec3(p.x, map::ground(p.xz()), p.z));
    for (top, foot) in tops.into_iter().zip(feet) {
        if top.y > foot.y + 0.1 {
            beam(s, WOOD, foot - Vec3::Y * 0.1, top, [0.13, 0.13]);
            if top.y > foot.y + 0.9 {
                block(
                    s,
                    C(0xb9b5aa),
                    foot + Vec3::Y * 0.1,
                    (tops[1] - tops[0]).normalize(),
                    vec3(0.4, 0.4, 0.4),
                );
            }
        }
    }
    beam(s, DARK, tops[0] + Vec3::Y * 0.02, tops[1] + Vec3::Y * 0.02, [0.08, 0.2]);
    if tops[0].y > feet[0].y.max(feet[1].y) + 1.3 {
        beam(s, WOOD, feet[0] + Vec3::Y * 0.4, tops[1] - Vec3::Y * 0.15, [0.05, 0.12]);
        beam(s, WOOD, feet[1] + Vec3::Y * 0.4, tops[0] - Vec3::Y * 0.15, [0.05, 0.12]);
    }
}

/// Open stairs between two edges, with a board at both sides.
fn flight(s: &mut Scene, a: [Vec3; 2], b: [Vec3; 2]) {
    let n = ((b[0].y - a[0].y).abs() / 0.18).round().max(1.0);
    let along = (b[0] - a[0]).with_y(0.0) + (b[1] - a[1]).with_y(0.0);
    let run = along.length() / 2.0 / n;
    for i in 0..n as usize {
        let t = (i as f32 + 0.5) / n;
        let (p, q) = (a[0].lerp(b[0], t), a[1].lerp(b[1], t));
        let y = a[0].y + (b[0].y - a[0].y) * (i as f32 + 1.0) / n - 0.03;
        block(
            s,
            if i % 2 == 0 { WOOD } else { PALE },
            p.midpoint(q).with_y(y),
            along.normalize(),
            vec3(run + 0.02, 0.05, p.distance(q) - 0.09),
        );
    }
    for side in 0..2 {
        beam(
            s,
            DARK,
            a[side] - Vec3::Y * 0.12,
            b[side] - Vec3::Y * 0.12,
            [0.06, 0.32],
        );
    }
}

fn rail(s: &mut Scene, line: &[Vec3]) {
    let up = Vec3::Y;
    for w in line.windows(2) {
        let [a, b] = [w[0], w[1]];
        let long = a.distance(b);
        beam(s, PALE, a + up * 1.0, b + up * 1.0, [0.14, 0.05]);
        beam(s, WOOD, a + up * 0.9, b + up * 0.9, [0.045, 0.09]);
        beam(s, WOOD, a + up * 0.12, b + up * 0.12, [0.045, 0.09]);
        let posts = (long / 1.9).ceil() as usize;
        for i in 0..=posts {
            let p = a.lerp(b, i as f32 / posts as f32);
            beam(s, WOOD, p - up * 0.2, p + up * 0.96, [0.1, 0.1]);
        }
        let n = (long / 0.19).floor() as usize;
        for i in 1..n {
            let p = a.lerp(b, i as f32 / n as f32);
            beam(
                s,
                if i % 3 == 0 { PALE } else { WOOD },
                p + up * 0.1,
                p + up * 0.92,
                [0.035, 0.035],
            );
        }
    }
}
