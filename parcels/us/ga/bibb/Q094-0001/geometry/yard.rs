//! Round the buildings: the conveyors, the silos and the scrubbers, the laboratory, the walls of the siding, the tanks for gas, and the
//! stacks of bricks. All places are measured.

use super::{
    machines::pile,
    stacks::{NORTH, SOUTH},
    *,
};

/// The plant and its yards.
#[rustfmt::skip]
pub const PLANT: [[f32; 2]; 34] = [
    [1531.0, 3412.0], [1541.0, 3448.0], [1552.0, 3487.0], [1567.0, 3542.0], [1581.0, 3594.0], [1598.0, 3655.0], [1612.0, 3710.0], [1622.0, 3740.0], [1745.0, 3742.0], [1754.0, 3700.0], [1776.0, 3672.0], [1805.0, 3645.0],
    [1835.0, 3610.0], [1848.0, 3560.0], [1838.0, 3500.0], [1836.0, 3440.0], [1838.0, 3375.0], [1800.0, 3342.0], [1760.0, 3320.0], [1735.0, 3330.0], [1712.0, 3345.0], [1698.0, 3318.0], [1700.0, 3262.0], [1682.0, 3226.0],
    [1655.0, 3205.0], [1630.0, 3197.0], [1600.0, 3196.0], [1564.0, 3198.0], [1553.0, 3225.0], [1545.0, 3245.0], [1530.0, 3285.0], [1519.0, 3315.0], [1518.0, 3340.0], [1523.0, 3370.0],
];

/// The belts between the buildings: from and to, how wide, and whether it is boarded in.
fn belts() -> [(Vec3, Vec3, f32, bool); 9] {
    let p = |k: usize, u: f32, y: f32, v: f32| SITES[k].p3(u, y, v);
    [
        (p(1, 24.0, 5.4, -25.0), p(2, -28.0, -1.3, -3.6), 2.2, true),
        (p(1, 21.5, 4.6, -22.0), p(1, 21.5, 4.0, -9.0), 1.6, true),
        (p(1, 17.0, 4.6, -22.0), p(1, 4.0, 5.6, 2.0), 1.6, true),
        (p(2, -18.0, 7.6, 15.6), p(0, -6.5, 9.6, 139.5), 1.8, true),
        (p(2, -76.5, 4.6, 10.6), p(4, 2.0, -0.4, 8.0), 2.4, true),
        (p(4, 2.0, -5.2, 30.0), p(5, 0.0, 1.8, -4.0), 1.6, false),
        (p(7, 0.5, 1.4, 1.0), p(0, 34.0, 2.0, 135.8), 1.2, false),
        (p(0, 56.0, 3.8, 3.8), p(0, 146.5, 3.0, 3.8), 1.6, true),
        (p(0, 146.5, 3.0, 3.8), p(8, 0.0, 0.6, -21.5), 1.6, true),
    ]
}

/// The roads that pass under a belt.
const UNDERPASS: [&[Vec2]; 7] = [
    // Waterville Road.
    &[
        vec2(1672.2, 3352.9),
        vec2(1651.9, 3366.3),
        vec2(1557.8, 3403.4),
        vec2(1545.7, 3407.2),
        vec2(1533.6, 3408.5),
    ],
    &[
        vec2(1530.3, 3430.0),
        vec2(1548.4, 3423.2),
        vec2(1560.0, 3447.1),
        vec2(1571.0, 3496.5),
    ],
    &[vec2(1555.7, 3438.1), vec2(1600.1, 3410.7)],
    &[vec2(1533.7, 3410.3), vec2(1537.1, 3427.4)],
    &[vec2(1715.1, 3617.7), vec2(1715.9, 3614.9), vec2(1677.3, 3595.8)],
    &[vec2(1689.4, 3601.8), vec2(1646.4, 3693.3)],
    &[
        vec2(1756.4, 3536.5),
        vec2(1759.1, 3544.7),
        vec2(1754.3, 3561.4),
        vec2(1754.9, 3573.2),
        vec2(1766.1, 3588.2),
    ],
];

/// The feet of the trestles: where, and the height that they carry.
fn feet() -> Vec<([Vec2; 2], f32)> {
    let mut all = Vec::new();
    for (a, b, wide, _) in belts() {
        let (p, q) = (vec2(a.x, a.z), vec2(b.x, b.z));
        let long = p.distance(q);
        let count = (long / 9.0).floor() as usize;
        let side = (q - p).normalize().perp() * (wide / 2.0 - 0.1);
        for i in 1..=count {
            let t = i as f32 / (count + 1) as f32;
            let at = p.lerp(q, t);
            let y = a.y + (b.y - a.y) * t - 0.5;
            let clear = UNDERPASS.iter().all(|road| outdoors::from_line(at, road) > 5.2)
                && super::all().all(|shed| {
                    shed.plan().iter().all(|c| at.distance(Vec2::from(*c)) > 1.2) && !contains(&shed.plan(), at)
                });
            if clear && y > map::ground(at) + 0.8 {
                all.push(([at - side, at + side], y));
            }
        }
    }
    all
}

/// Round things that stand up: whose, where, the radius, the foot and the top, and whether it has a cone.
type Round = (usize, [f32; 2], f32, [f32; 2], bool);
const TANKS: [Round; 14] = [
    (2, [-63.8, -5.3], 3.7, [-6.5, 7.9], false),
    (2, [-55.9, -5.3], 3.7, [-6.5, 7.9], false),
    (7, [3.5, 0.6], 3.1, [-3.5, 11.6], true),
    (0, [-21.6, 92.6], 1.9, [-2.5, 3.4], true),
    (0, [-17.6, 92.6], 1.7, [-2.5, 3.4], true),
    (1, [101.8, 69.0], 1.9, [-3.6, 6.6], true),
    (1, [109.6, 71.2], 1.7, [-3.8, 7.2], true),
    (0, [4.8, 129.0], 1.5, [-2.8, 18.0], false),
    (0, [-10.4, 51.2], 0.4, [8.0, 10.4], false),
    (0, [-9.0, 53.0], 0.4, [7.9, 10.2], false),
    (0, [40.0, 60.4], 0.6, [6.6, 9.4], false),
    (0, [72.0, 100.2], 0.5, [6.0, 8.8], false),
    (1, [86.0, 21.5], 0.9, [5.4, 8.6], false),
    (1, [86.0, 15.5], 0.9, [5.4, 8.6], false),
];

/// The boxes of the scrubbers and other plant out of doors: whose, where, the foot and the top, and the colour.
const BOXES: [(usize, [f32; 4], [f32; 2], Ink); 14] = [
    (0, [-33.4, 93.0, -29.6, 108.0], [2.0, 7.9], RUSTY),
    (0, [-28.4, 93.0, -24.6, 108.0], [2.0, 7.9], RUSTY),
    (0, [-30.6, 112.0, -24.4, 118.0], [-3.0, 1.9], C(0x8c4a47)),
    (0, [12.0, 123.4, 24.6, 126.0], [3.6, 6.7], PIPE),
    (0, [11.0, 130.6, 28.0, 136.4], [-3.0, 1.4], C(0x9a968a)),
    (1, [103.0, 50.0, 107.6, 63.4], [1.5, 6.5], RUSTY),
    (1, [110.0, 50.0, 114.6, 63.4], [1.5, 6.5], RUSTY),
    (1, [99.6, 74.0, 105.6, 80.0], [-4.2, -0.2], RUSTY),
    (1, [14.0, -29.0, 21.6, -22.0], [3.4, 6.3], C(0x8c4a47)),
    (8, [48.0, -9.0, 53.0, -2.6], [-5.4, 0.6], RUSTY),
    (0, [-24.0, 76.0, -18.4, 84.0], [-2.4, 2.1], C(0x8c4a47)),
    (0, [142.4, 49.0, 145.6, 54.0], [-3.6, 0.3], C(0x8c4a47)),
    (0, [112.0, 86.0, 118.0, 92.0], [-3.4, 0.0], C(0x9a968a)),
    (4, [-4.0, 15.0, 1.6, 24.0], [-7.4, -1.9], C(0x9a968a)),
];

/// Pipes as thick as a door is wide, from one of those to another.
fn pipes() -> Vec<(Vec3, Vec3, f32)> {
    let p = |k: usize, u: f32, y: f32, v: f32| SITES[k].p3(u, y, v);
    vec![
        (p(0, -3.0, 10.2, 122.0), p(0, 0.6, 11.4, 84.0), 1.5),
        (p(0, 0.6, 11.4, 84.0), p(0, 3.4, 8.6, 80.0), 1.5),
        (p(0, 4.8, 9.6, 129.0), p(0, 18.0, 6.2, 125.0), 1.3),
        (p(0, -17.6, 1.6, 92.6), p(0, -14.4, 1.6, 90.0), 1.0),
        (p(0, -26.5, 4.0, 93.0), p(0, -21.6, 2.4, 92.6), 1.0),
        (p(1, 96.0, 5.2, 69.0), p(1, 101.8, 5.8, 69.0), 1.0),
        (p(1, 96.0, 5.4, 73.0), p(1, 109.6, 6.4, 71.2), 1.0),
        (p(1, 105.2, 5.4, 63.4), p(1, 101.8, 4.6, 69.0), 0.9),
        (p(1, 112.2, 5.4, 63.4), p(1, 109.6, 4.6, 71.2), 0.9),
        (p(2, -63.8, 8.4, -5.3), p(2, -52.0, 8.4, 5.5), 0.9),
    ]
}

/// The tanks that lie in the fenced yard: the middle, and half the length.
const GAS: [(Vec2, f32); 4] = [
    (vec2(1766.6, 3482.7), 4.2),
    (vec2(1772.3, 3484.0), 4.2),
    (vec2(1779.0, 3485.8), 6.4),
    (vec2(1784.6, 3487.8), 6.4),
];
const FENCE: [Vec2; 5] = [
    vec2(1768.4, 3464.0),
    vec2(1794.0, 3474.6),
    vec2(1770.4, 3523.0),
    vec2(1748.4, 3514.0),
    vec2(1768.4, 3464.0),
];

/// The walls of the sunken siding, and the one below the laboratory.
const BANKS: [[Vec2; 2]; 3] = [
    [vec2(1638.6, 3687.0), vec2(1678.0, 3603.6)],
    [vec2(1643.8, 3689.6), vec2(1683.4, 3606.2)],
    [vec2(1625.0, 3627.6), vec2(1602.0, 3669.4)],
];

/// Steps between the brickyard's ground and the laboratory's are not known, so the wall there has a rail.
fn bank_top(p: Vec2) -> f32 {
    let around = [vec2(1.2, 0.0), vec2(-1.2, 0.0), vec2(0.0, 1.2), vec2(0.0, -1.2)];
    around.iter().map(|&d| map::ground(p + d)).fold(f32::MIN, f32::max)
}

fn tank_at(k: usize, [u, v]: [f32; 2]) -> Vec2 {
    SITES[k].at(u, v)
}

fn piles() -> impl Iterator<Item = (usize, [f32; 4], f32)> {
    SOUTH
        .iter()
        .map(|r| (0, r))
        .chain(NORTH.iter().map(|r| (1, r)))
        .map(|(k, &[u0, v0, u1, v1, top])| (k, [u0, v0, u1, v1], top))
}

fn lying(half: f32) -> [Vec2; 2] {
    let way = SITES[0].at(0.0, 1.0) - SITES[0].at(0.0, 0.0);
    [way * half, way.perp() * 1.35]
}

/// The legs of what stands off the ground.
fn legs() -> impl Iterator<Item = Vec2> {
    BOXES
        .iter()
        .filter(|b| b.2[0] > 0.0)
        .flat_map(|&(k, [u0, v0, u1, v1], ..)| {
            [
                [u0 + 0.2, v0 + 0.2],
                [u1 - 0.2, v0 + 0.2],
                [u1 - 0.2, v1 - 0.2],
                [u0 + 0.2, v1 - 0.2],
            ]
            .map(|at| tank_at(k, at))
        })
}

/// The posts of the open sheds.
fn posts() -> impl Iterator<Item = Vec2> {
    let grid = |k: usize, us: &'static [f32], vs: &'static [f32]| {
        us.iter().flat_map(move |&u| vs.iter().map(move |&v| SITES[k].at(u, v)))
    };
    grid(9, &[0.15, 4.5, 8.85], &[0.15, 5.5, 10.85])
        .chain(grid(10, &[0.15, 5.0, 9.85], &[0.15, 7.35]))
        .chain(grid(10, &[-5.85, -3.0], &[1.15, 5.85]))
        .chain(grid(1, &[53.4, 62.0, 71.0, 89.0, 99.6], &[144.5, 151.7]))
        .chain(grid(5, &[0.2, 26.0, 49.2], &[-0.2, -10.5, -21.0, -31.5, -41.8]))
        .chain(grid(5, &[1.7, 9.0], &[-52.0, -63.0, -74.7]))
        .chain(grid(5, &[9.2, 26.0, 39.4], &[-52.0, -63.0, -74.7, -85.8]))
        .chain(grid(5, &[49.2], &[-65.2, -75.0, -85.8]))
}

fn roof_over(p: Vec2) -> f32 {
    super::all()
        .filter(|shed| shed.open && contains(&shed.plan(), p))
        .map(|shed| {
            let site = shed.site();
            let d = p - site.at(0.0, 0.0);
            let [u, v] = [vec2(1.0, 0.0), vec2(0.0, 1.0)].map(|w| d.dot(site.at(w.x, w.y) - site.at(0.0, 0.0)));
            shed.over(if shed.along { v } else { u })
        })
        .fold(f32::MIN, f32::max)
}

pub fn build(m: &mut Model) {
    let front = &SITES[1];
    let out = front.at(-1.0, 0.0) - front.at(0.0, 0.0);
    m.sign("Cherokee", Mat::Charcoal, front.at(2.93, 26.5), 7.55, out, 0.085);
    m.sign("Brick & Tile Co", Mat::Charcoal, front.at(2.93, 26.5), 6.85, out, 0.055);
    for p in [vec2(1604.0, 3425.0), vec2(1652.0, 3336.0), vec2(1690.0, 3560.0)] {
        m.light(p, map::ground(p) + 7.0, 30_000.0, 24.0);
    }
}

/// Heaps of clay, gravel and broken brick: the middle, the radius, the height and the colour.
fn heaps() -> impl Iterator<Item = (Vec2, f32, f32, Ink)> {
    [
        (SITES[5].at(14.0, -20.0), 6.0, 2.6, C(0xb98a68)),
        (SITES[5].at(36.0, -28.0), 5.0, 2.2, C(0xc6a27c)),
        (SITES[5].at(18.0, -62.0), 5.0, 2.4, C(0xa8765a)),
        (vec2(1741.5, 3446.0), 10.0, 4.4, C(0x9ba0a3)),
        (SITES[6].at(6.0, -5.0), 4.6, 2.6, C(0xc6a27c)),
    ]
    .into_iter()
}

/// The parts of the laboratory, in its places.
const LAB: [[f32; 4]; 5] = [
    [-19.4, 13.0, -5.4, 34.2],
    [-5.4, 22.4, -0.9, 34.2],
    [-13.0, 8.2, 0.4, 17.6],
    [-22.8, 20.0, -19.4, 26.0],
    [-17.4, 34.2, -12.4, 35.8],
];

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all: Vec<_> = LAB
        .iter()
        .zip([6.8, 6.8, 4.4, 2.5, 2.8])
        .map(|(&r, y)| (area(&SITES[LABORATORY], r), y))
        .collect();
    all.extend(
        TANKS
            .iter()
            .map(|&(k, at, r, [_, y], _)| (outdoors::round(tank_at(k, at), r, 12), y)),
    );
    all.extend(BOXES.iter().map(|&(k, r, [_, y], _)| (area(&SITES[k], r), y)));
    all
}

pub fn draw(s: &mut Scene) {
    laboratory(s);
    let mut dice = Dice(1947);
    for (k, r @ [u0, v0, u1, v1], top) in piles() {
        let low = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
            .map(|[u, v]| map::ground(SITES[k].at(u, v)))
            .into_iter()
            .fold(f32::MAX, f32::min);
        pile(s, &SITES[k], r, [low - 0.05, top], &mut dice);
    }
    for (a, b, wide, boarded) in belts() {
        let along = b - a;
        let ink = if boarded { C(0x8c4a47) } else { C(0x9b9687) };
        beam(s, STEEL, a - Vec3::Y * 0.4, b - Vec3::Y * 0.4, [wide, 0.24]);
        beam(s, C(0x2f2d2b), a - Vec3::Y * 0.1, b - Vec3::Y * 0.1, [wide * 0.5, 0.12]);
        let side = along.cross(Vec3::Y).normalize() * (wide / 2.0 - 0.05);
        for w in [side, -side] {
            beam(s, ink, a + w + Vec3::Y * 0.25, b + w + Vec3::Y * 0.25, [0.06, 1.05]);
        }
        if boarded {
            let ridge = Vec3::Y * 1.35;
            for w in [side, -side] {
                let corners = [
                    a + w * 1.15 + Vec3::Y * 0.8,
                    b + w * 1.15 + Vec3::Y * 0.8,
                    b + ridge,
                    a + ridge,
                ];
                sheet3(s, ink, &corners, a + Vec3::Y * 1e4);
                sheet3(s, UNDER, &corners.map(|c| c - Vec3::Y * 0.03), a - Vec3::Y * 1e4);
            }
        }
    }
    for ([p, q], y) in feet() {
        let [p, q] = [p, q].map(|p| [Vec3::new(p.x, map::ground(p) - 0.2, p.y), Vec3::new(p.x, y, p.y)]);
        for [low, high] in [p, q] {
            beam(s, STEEL, low, high, [0.16, 0.16]);
        }
        beam(s, STEEL, p[0] + Vec3::Y * 0.6, q[1] - Vec3::Y * 0.2, [0.08, 0.08]);
        beam(s, STEEL, q[0] + Vec3::Y * 0.6, p[1] - Vec3::Y * 0.2, [0.08, 0.08]);
    }
    for (k, at, r, [low, high], cone) in TANKS {
        let p = tank_at(k, at);
        let ink = if r > 3.5 {
            CEMENT
        } else if r > 3.0 {
            C(0xb09a78)
        } else {
            PIPE
        };
        drum(s, ink, [p.x, p.y], (low, r), (high, r), 24, 0.0);
        if cone {
            drum(
                s,
                C(0xb9b6ab),
                [p.x, p.y],
                (high + 0.01, r + 0.08),
                (high + r * 0.36, 0.1),
                24,
                0.0,
            );
        }
        if r > 3.0 {
            // The hoops round the concrete.
            let mut y = low.max(-5.0) + 0.6;
            while y < high {
                drum(s, RUSTY, [p.x, p.y], (y, r + 0.03), (y + 0.05, r + 0.03), 24, 0.0);
                y += 0.8;
            }
        }
    }
    for (k, [u0, v0, u1, v1], y, ink) in BOXES {
        SITES[k].cuboid(s, ink, [u0, u1], y, [v0, v1]);
        SITES[k].cuboid(
            s,
            STEEL,
            [u0 - 0.06, u1 + 0.06],
            [y[1] - 0.2, y[1] + 0.06],
            [v0 - 0.06, v1 + 0.06],
        );
    }
    for (p, top) in BOXES
        .iter()
        .filter(|b| b.2[0] > 0.0)
        .flat_map(|b| std::iter::repeat_n(b.2[0], 4))
        .zip(legs())
        .map(|(y, p)| (p, y))
    {
        beam(
            s,
            STEEL,
            Vec3::new(p.x, map::ground(p) - 0.2, p.y),
            Vec3::new(p.x, top, p.y),
            [0.24, 0.24],
        );
    }
    for p in posts() {
        beam(
            s,
            STEEL,
            Vec3::new(p.x, map::ground(p) - 0.3, p.y),
            Vec3::new(p.x, roof_over(p) - 0.05, p.y),
            [0.18, 0.18],
        );
    }
    for (a, b, wide) in pipes() {
        beam(s, PIPE, a, b, [wide, wide * 0.55]);
        beam(s, PIPE, a, b, [wide * 0.55, wide]);
    }
    for (p, half) in GAS {
        let [along, _] = lying(half);
        let y = map::ground(p) + 1.9;
        let face = Face::new(
            Vec3::new(p.x, y, p.y) + Vec3::new(along.x, 0.0, along.y),
            Vec3::new(along.x, 0.0, along.y).normalize(),
        );
        prism(
            s,
            C(0xe4e1d6),
            face,
            &circle(0.0, 0.0, 1.3, 0.0, std::f32::consts::TAU, 20)[..20],
            [-half * 2.0, 0.0],
        );
        for t in [-0.6, 0.6] {
            let foot = p + along * t;
            let side = along.normalize().perp() * 0.8;
            beam(
                s,
                CEMENT,
                Vec3::new((foot - side).x, y - 1.55, (foot - side).y),
                Vec3::new((foot + side).x, y - 1.55, (foot + side).y),
                [0.4, 0.9],
            );
        }
    }
    outdoors::fence(s, &FENCE, 2.0, (0.4, 0.02), Mat::Metal);
    for [a, b] in BANKS {
        let count = (a.distance(b) / 5.0) as usize;
        for i in 0..count {
            let (p, q) = (
                a.lerp(b, i as f32 / count as f32),
                a.lerp(b, (i + 1) as f32 / count as f32),
            );
            let top = bank_top(p).max(bank_top(q)) + 0.12;
            beam(
                s,
                CEMENT,
                Vec3::new(p.x, top - 1.4, p.y),
                Vec3::new(q.x, top - 1.4, q.y),
                [0.4, 2.8],
            );
        }
    }
    for (p, r, high, ink) in heaps() {
        let y = map::ground(p);
        lathe(
            s,
            ink,
            [p.x, p.y],
            &[
                (y - 0.6, r),
                (y + high * 0.55, r * 0.5),
                (y + high * 0.9, r * 0.2),
                (y + high, 0.03),
            ],
            14,
            0.3,
        );
    }
}

/// The oldest office, of about 1904, now the laboratory: brick of many kinds under a red roof with a hip on each side.
fn laboratory(s: &mut Scene) {
    let site = &SITES[LABORATORY];
    let red = C(0x8c4a47);
    for (k, r) in LAB.iter().enumerate() {
        let high = [4.25, 4.25, 3.6, 2.2, 2.5][k];
        site.cuboid(
            s,
            [BRICK, BRICK, C(0x9c6450), C(0x84503f), BRICK][k],
            [r[0], r[2]],
            [-2.4, high],
            [r[1], r[3]],
        );
    }
    let (low, top) = (4.1, 6.7);
    let (south, corner, east) = ([-12.4, top, 20.0], [-12.4, top, 28.2], [-6.6, top, 28.2]);
    for face in [
        &[[-20.0, low, 12.4], [-20.0, low, 34.9], corner, south][..],
        &[[-20.0, low, 12.4], [-4.8, low, 12.4], south],
        &[[-4.8, low, 12.4], south, corner, [-4.8, low, 21.6]],
        &[corner, east, [-0.3, low, 21.6], [-4.8, low, 21.6]],
        &[[-0.3, low, 21.6], [-0.3, low, 34.9], east],
        &[[-20.0, low, 34.9], [-0.3, low, 34.9], east, corner],
    ] {
        site.slope(s, [red, TRIM], face);
    }
    site.slope(
        s,
        [red, TRIM],
        &[
            [-13.6, 3.55, 7.7],
            [0.9, 3.55, 7.7],
            [0.9, 4.5, 17.7],
            [-13.6, 4.5, 17.7],
        ],
    );
    site.slope(
        s,
        [C(0x8f8c86), TRIM],
        &[
            [-22.9, 2.3, 19.7],
            [-19.4, 2.6, 19.7],
            [-19.4, 2.6, 26.3],
            [-22.9, 2.3, 26.3],
        ],
    );
    site.slope(
        s,
        [red, TRIM],
        &[
            [-17.8, 3.0, 34.2],
            [-12.0, 3.0, 34.2],
            [-12.0, 2.5, 36.2],
            [-17.8, 2.5, 36.2],
        ],
    );
    // Windows of two sashes, some of them bricked up, and the doors with their small hoods.
    let mut window = |f: Face, u: f32, [low, high]: [f32; 2], pane: Ink| {
        panel(s, TRIM, f, [u - 0.62, u + 0.62], [low - 0.1, high + 0.1], 0.03);
        panel(s, pane, f, [u - 0.5, u + 0.5], [low, high], 0.045);
        slab(
            s,
            TRIM,
            f,
            [u - 0.5, u + 0.5],
            [(low + high) / 2.0 - 0.03, (low + high) / 2.0 + 0.03],
            [0.045, 0.07],
        );
    };
    let (glass, bricked) = (C(0x2c343d), C(0xa06a55));
    for v in [28.6, 31.6] {
        window(site.left(-19.4), -v, [1.5, 3.3], glass);
    }
    window(site.left(-19.4), -17.0, [1.5, 3.3], bricked);
    for (u, pane) in [(-9.4, glass), (-6.4, glass), (-3.0, bricked)] {
        window(site.behind(34.2), -u, [1.5, 3.3], pane);
    }
    for (v, pane) in [(25.0, glass), (28.3, glass), (31.6, glass)] {
        window(site.right(-0.9), v, [1.3, 3.1], pane);
    }
    for (u, pane) in [(-10.6, glass), (-7.4, bricked), (-3.0, glass)] {
        window(site.facing(8.2), u, [1.2, 2.9], pane);
    }
    for (f, u) in [
        (site.behind(35.8), 14.9),
        (site.right(0.4), 13.0),
        (site.left(-22.8), -23.0),
    ] {
        let low = map::ground(vec2(f.p(u, 0.0, 1.0).x, f.p(u, 0.0, 1.0).z)) + 0.1;
        panel(s, TRIM, f, [u - 0.6, u + 0.6], [low, low + 2.15], 0.03);
        panel(s, C(0x7d6a55), f, [u - 0.48, u + 0.48], [low, low + 2.05], 0.045);
        slab(s, CEMENT, f, [u - 0.8, u + 0.8], [low - 0.6, low - 0.02], [0.0, 0.7]);
    }
    // The bay with a round roof of steel, on poles.
    let arch: Vec<_> = (0..=8)
        .map(|i| {
            let a = std::f32::consts::PI * i as f32 / 8.0;
            [-0.7 - 3.3 * a.cos(), 3.6 + 0.95 * a.sin()]
        })
        .collect();
    for p in arch.windows(2) {
        site.slope(
            s,
            [C(0xc4c0b4), UNDER],
            &[
                [p[0][0], p[0][1], -3.5],
                [p[1][0], p[1][1], -3.5],
                [p[1][0], p[1][1], 7.9],
                [p[0][0], p[0][1], 7.9],
            ],
        );
    }
    for u in [-3.9, 2.4] {
        for v in [-3.3, 0.5, 4.2, 7.7] {
            let p = site.at(u, v);
            beam(
                s,
                STEEL,
                Vec3::new(p.x, map::ground(p) - 0.3, p.y),
                Vec3::new(p.x, 3.65, p.y),
                [0.14, 0.14],
            );
        }
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Dirt, &wound(PLANT.to_vec()), 1);
    let (a, b) = (&SITES[0], &SITES[1]);
    for part in [
        area(b, [97.0, -4.0, 122.0, 190.0]),
        area(b, [122.0, 48.0, 176.0, 158.0]),
        area(b, [-6.0, 50.0, 53.0, 140.0]),
        area(b, [53.0, 137.0, 100.0, 158.0]),
        area(a, [-42.0, 30.0, -14.0, 145.0]),
        area(a, [34.0, -60.0, 150.0, 5.0]),
        area(a, [60.0, -170.0, 150.0, -60.0]),
        area(a, [104.0, -4.0, 155.0, 130.0]),
        area(&SITES[LABORATORY], [-32.0, 34.0, 3.0, 60.0]),
    ] {
        s.lay(tile, Mat::Concrete, &part, 2);
    }
    s.lay(tile, Mat::Asphalt, &area(a, [34.6, -44.0, 79.0, -19.6]), 3);
    s.lay(
        tile,
        Mat::RedPaver,
        &area(&SITES[LABORATORY], [-29.0, 30.0, -20.0, 40.0]),
        3,
    );
    for grass in [
        wound(FENCE[..4].iter().map(|p| p.to_array()).collect()),
        wound(vec![
            [1637.6, 3690.0],
            [1641.4, 3691.6],
            [1682.6, 3605.2],
            [1678.6, 3603.4],
        ]),
        area(&SITES[7], [-8.0, 24.6, 30.0, 33.0]),
        area(a, [118.0, 84.0, 128.0, 150.0]),
        area(&SITES[3], [0.0, -0.4, 22.0, 1.4]),
    ] {
        s.lay(tile, Mat::Lawn, &grass, 3);
    }
}
