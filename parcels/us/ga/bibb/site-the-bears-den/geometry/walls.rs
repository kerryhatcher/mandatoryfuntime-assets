//! The walls, windows, signs and roofs.

use super::*;

/// Clapboards over a shape on a face: the shadow under each board, as wide as the shape is there.
fn boards(s: &mut Scene, f: Face, shape: &[[f32; 2]]) {
    poly(s, SIDING, f, shape, 0.0);
    let (low, high) = shape
        .iter()
        .fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p[1]), h.max(p[1])));
    let mut v = low + 0.18;
    while v < high - 0.05 {
        let mut hits: Vec<f32> = Vec::new();
        for i in 0..shape.len() {
            let ([u0, v0], [u1, v1]) = (shape[i], shape[(i + 1) % shape.len()]);
            if (v0 > v) != (v1 > v) {
                hits.push(u0 + (v - v0) / (v1 - v0) * (u1 - u0));
            }
        }
        hits.sort_by(f32::total_cmp);
        if let [a, .., b] = hits[..] {
            slab(s, SHADOW, f, [a, b], [v - 0.012, v + 0.012], [0.0, 0.012]);
        }
        v += 0.18;
    }
}

fn wall(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]) {
    boards(s, f, &[[a, low], [b, low], [b, high], [a, high]]);
    for u in [a + 0.07, b - 0.07] {
        slab(s, WHITE, f, [u - 0.07, u + 0.07], [low, high], [0.0, 0.03]);
    }
    slab(s, WHITE, f, [a, b], [high - 0.2, high], [0.0, 0.035]);
}

/// Windows side by side in one white frame, each of small panes. With a transom, a plain pane is over each.
fn windows(s: &mut Scene, f: Face, middle: f32, count: usize, wide: f32, [low, high]: [f32; 2], transom: bool) {
    let half = count as f32 * wide / 2.0;
    slab(
        s,
        WHITE,
        f,
        [middle - half - 0.12, middle + half + 0.12],
        [low - 0.12, high + 0.12],
        [0.0, 0.05],
    );
    slab(
        s,
        WHITE,
        f,
        [middle - half - 0.18, middle + half + 0.18],
        [low - 0.2, low - 0.12],
        [0.0, 0.1],
    );
    let top = if transom { high - 0.62 } else { high };
    for i in 0..count {
        let u = middle - half + (i as f32 + 0.5) * wide;
        let (a, b) = (u - wide / 2.0 + 0.05, u + wide / 2.0 - 0.05);
        panel(s, PANE, f, [a, b], [low, top - 0.04], 0.06);
        if transom {
            panel(s, PANE, f, [a, b], [top + 0.05, high], 0.06);
        }
        for k in 1..4 {
            let x = a + (b - a) * k as f32 / 4.0;
            slab(s, WHITE, f, [x - 0.01, x + 0.01], [low, top - 0.04], [0.06, 0.075]);
        }
        for k in 1..6 {
            let y = low + (top - 0.04 - low) * k as f32 / 6.0;
            let half = if k == 3 { 0.03 } else { 0.01 };
            slab(s, WHITE, f, [a, b], [y - half, y + half], [0.06, 0.075]);
        }
    }
}

fn lantern(s: &mut Scene, f: Face, u: f32, v: f32) {
    slab(s, IRON, f, [u - 0.05, u + 0.05], [v + 0.1, v + 0.4], [0.0, 0.04]);
    slab(s, IRON, f, [u - 0.13, u + 0.13], [v + 0.2, v + 0.26], [0.02, 0.28]);
    slab(s, M(Mat::SignGlow), f, [u - 0.08, u + 0.08], [v, v + 0.2], [0.07, 0.23]);
    slab(s, IRON, f, [u - 0.1, u + 0.1], [v - 0.03, v], [0.05, 0.25]);
}

/// A metal roof: a sheet from its low edge to its high one, with its seams running up.
fn tin(s: &mut Scene, low: [Vec3; 2], high: [Vec3; 2]) {
    let above = Vec3::new(low[0].x, 400.0, low[0].z);
    sheet3(s, TIN, &[low[0], low[1], high[1], high[0]], above);
    let count = (low[0].distance(low[1]) / 0.42).round().max(1.0) as usize;
    let normal = (low[1] - low[0]).cross(high[0] - low[0]).normalize_or(Vec3::Y);
    let normal = if normal.y < 0.0 { -normal } else { normal };
    for i in 1..count {
        let t = i as f32 / count as f32;
        let (a, b) = (low[0].lerp(low[1], t), high[0].lerp(high[1], t));
        if a.distance(b) > 0.2 {
            ink(s, SEAMS, |batch| {
                batch.tilted_block(
                    (a + b) / 2.0 + normal * 0.012,
                    (b - a).normalize(),
                    normal,
                    Vec3::new(a.distance(b), 0.03, 0.03),
                )
            });
        }
    }
}

fn south(x: f32, z: f32) -> Face {
    Face::new(Vec3::new(x, 0.0, z), Vec3::Z)
}

pub fn draw(s: &mut Scene) {
    main_room(s);
    entrance(s);
    low_room(s);
    corner(s);
    back(s);
}

fn main_room(s: &mut Scene) {
    let [x0, z0, x1, z1] = MAIN;
    let [eaves, ridge] = MAIN_ROOF;
    let zm = (z0 + z1) / 2.0;
    let half = (z1 - z0) / 2.0;
    // The gables. At the front, only the top stands clear of the rooms that were built on.
    for (z, out, foot) in [(z1, Vec3::Z, inside::CEILING + 0.06), (z0, Vec3::NEG_Z, FLOOR - 0.15)] {
        let f = Face::new(Vec3::new(MAIN_RIDGE, 0.0, z), out);
        let right = f.right.x;
        boards(
            s,
            f,
            &[
                [(x0 - MAIN_RIDGE) * right, foot],
                [(x1 - MAIN_RIDGE) * right, foot],
                [(x1 - MAIN_RIDGE) * right, eaves],
                [0.0, ridge - 0.08],
                [(x0 - MAIN_RIDGE) * right, eaves],
            ],
        );
        for x in [x0, x1] {
            bar(
                s,
                WHITE,
                f,
                [(x - MAIN_RIDGE) * right, eaves - 0.05],
                [0.0, ridge - 0.12],
                0.2,
                [0.0, 0.05],
            );
        }
    }
    wall(s, south(x0, z1 + 0.115), [0.0, ENTRY[0] - x0], [FLOOR - 0.15, eaves]);
    cube(
        s,
        WHITE,
        [x0, ENTRY[0]],
        [eaves - 0.02, eaves + 0.02],
        [z1 - 0.01, z1 + 0.115],
    );
    cube(
        s,
        WHITE,
        [x0 - 0.01, x0 + 0.03],
        [FLOOR - 0.15, eaves],
        [z1 - 0.1, z1 + 0.13],
    );
    cube(
        s,
        WHITE,
        [CORNER[2] - 0.01, x1 + 0.01],
        [FLOOR - 0.45, eaves],
        [z1 - 0.13, z1 + 0.13],
    );
    let west = Face::new(Vec3::new(x0, 0.0, zm), Vec3::NEG_X);
    wall(s, west, [-half, half], [FLOOR - 0.15, eaves]);
    for u in [-4.0, 0.4, 4.4] {
        windows(s, west, u, 2, 0.85, [28.7, 30.0], false);
    }
    let east = Face::new(Vec3::new(x1, 0.0, zm), Vec3::X);
    wall(s, east, [-half, half], [FLOOR - 0.15, eaves]);
    for u in [-2.4, 1.6, 4.8] {
        windows(s, east, u, 2, 0.85, [28.7, 30.0], false);
    }
    // The foundation, which shows where the ground falls away.
    cube(
        s,
        M(Mat::Concrete),
        [x0 + 0.04, x1 - 0.04],
        [FOOT, FLOOR - 0.15],
        [z0 + 0.04, z1 - 0.04],
    );
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    for (x, out) in [(x0, -0.3), (x1, 0.6)] {
        let slope = (ridge - eaves) / (x - MAIN_RIDGE).abs();
        let low = eaves - slope * f32::abs(out) + 0.05;
        tin(
            s,
            [at(x + out, low, z0 - 0.25), at(x + out, low, z1 + 0.15)],
            [at(MAIN_RIDGE, ridge, z0 - 0.25), at(MAIN_RIDGE, ridge, z1 + 0.15)],
        );
        cube(
            s,
            WHITE,
            [(x + out).min(x + out * 0.9), (x + out).max(x + out * 0.9)],
            [low - 0.14, low],
            [z0 - 0.25, z1 + 0.15],
        );
    }
    cube(
        s,
        SEAMS,
        [MAIN_RIDGE - 0.12, MAIN_RIDGE + 0.12],
        [ridge - 0.02, ridge + 0.05],
        [z0 - 0.25, z1 + 0.15],
    );
    lathe(
        s,
        M(Mat::Steel),
        [-841.0, 1234.5],
        &[(32.2, 0.28), (32.75, 0.28), (32.76, 0.42), (32.95, 0.3)],
        10,
        0.0,
    );
    cube(s, M(Mat::Roof), [-844.4, -843.3], [31.4, 32.1], [1234.0, 1234.7]);
}

fn entrance(s: &mut Scene) {
    let [x0, z0, x1, z1] = ENTRY;
    let [eaves, ridge] = ENTRY_ROOF;
    let xm = (x0 + x1) / 2.0;
    let h = (x1 - x0) / 2.0;
    let f = south(xm, z1);
    // The boards, round the doorway.
    let (door, head) = ((inside::FRONT[1] - inside::FRONT[0]) / 2.0, FLOOR + 2.12);
    boards(s, f, &[[-h, 27.3], [-door, 27.3], [-door, head], [-h, head]]);
    boards(s, f, &[[door, 27.3], [h, 27.3], [h, head], [door, head]]);
    boards(s, f, &[[-h, head], [h, head], [h, eaves], [0.0, ridge], [-h, eaves]]);
    slab(
        s,
        M(Mat::Concrete),
        f,
        [-door, door],
        [27.0, FLOOR - 0.005],
        [-0.3, 0.0],
    );
    for side in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [side * h - 0.07, side * h + 0.07],
            [27.3, eaves - 0.12],
            [-0.08, 0.05],
        );
        slab(
            s,
            WHITE,
            f,
            [side * h - 0.12, side * h + 0.12],
            [eaves - 0.12, eaves],
            [-0.1, 0.1],
        );
        bar(
            s,
            WHITE,
            f,
            [side * (h + 0.3), eaves - 0.28],
            [0.0, ridge - 0.04],
            0.24,
            [0.0, 0.3],
        );
        let out = Face::new(Vec3::new(xm + side * h, 0.0, (z0 + z1) / 2.0), Vec3::X * side);
        wall(s, out, [-(z1 - z0) / 2.0, (z1 - z0) / 2.0], [27.3, eaves]);
        // A round window looks on to the terrace.
        if side > 0.0 {
            let at = [-1.55, 29.55];
            ring(s, WHITE, out, at, 0.24, 0.34, [0.0, 0.06]);
            disc(s, PANE, out, at, 0.25, 0.03);
        }
        let low = eaves - 0.25;
        tin(
            s,
            [
                Vec3::new(xm + side * (h + 0.3), low, z0),
                Vec3::new(xm + side * (h + 0.3), low, z1 + 0.32),
            ],
            [Vec3::new(xm, ridge + 0.1, z0), Vec3::new(xm, ridge + 0.1, z1 + 0.32)],
        );
    }
    // The round vent.
    ring(s, WHITE, f, [0.0, 31.72], 0.22, 0.31, [0.0, 0.06]);
    disc(s, SHADOW, f, [0.0, 31.72], 0.22, 0.015);
    for i in 0..5 {
        let v = 31.72 - 0.16 + i as f32 * 0.08;
        let w = (0.22f32.powi(2) - (v - 31.72f32).powi(2)).sqrt() - 0.02;
        slab(s, WHITE, f, [-w, w], [v - 0.015, v + 0.015], [0.015, 0.05]);
    }
    // The sign: a rusty bottle cap over a board with the name. The cap has no brand on it here.
    let cap = [0.0, 30.92];
    let rim: Vec<[f32; 2]> = (0..42)
        .map(|i| {
            let way = Vec2::from_angle(i as f32 * std::f32::consts::TAU / 42.0) * if i % 2 == 0 { 0.47 } else { 0.43 };
            [cap[0] + way.x, cap[1] + way.y]
        })
        .collect();
    prism(s, C(0xb8714a), f, &rim, [0.0, 0.05]);
    disc(s, C(0x8a3a2a), f, cap, 0.38, 0.055);
    poly(s, C(0xc58a60), f, &circle(cap[0], cap[1], 0.38, 3.5, 5.9, 12), 0.06);
    slab(s, C(0x8f3226), f, [-0.62, 0.62], [30.17, 30.5], [0.0, 0.06]);

    s.letters(
        Mat::Trim,
        "SKILLET FINCH",
        f.p(0.0, 30.405, 0.065),
        f.right,
        f.out,
        0.014,
    );
    s.letters(Mat::Trim, "KITCHEN", f.p(0.0, 30.255, 0.065), f.right, f.out, 0.012);
    // The frame of the glass doors, which `inside` hangs.
    for side in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [side * (door + 0.05) - 0.05, side * (door + 0.05) + 0.05],
            [FLOOR - 0.1, head + 0.12],
            [0.0, 0.05],
        );
        lantern(s, f, side * 1.2, FLOOR + 1.62);
    }
    slab(s, WHITE, f, [-door, door], [head, head + 0.12], [0.0, 0.05]);
    s.letters(
        Mat::Charcoal,
        "1191",
        f.p(0.0, head + 0.095, 0.055),
        f.right,
        f.out,
        0.01,
    );
}

fn low_room(s: &mut Scene) {
    let [x0, z0, x1, z1] = LOW;
    let f = south((x0 + x1) / 2.0, z1);
    let h = (x1 - x0) / 2.0;
    wall(s, f, [-h, h], [27.3, LOW_ROOF[0]]);
    windows(s, f, 0.75, 3, 0.86, [28.45, 30.05], false);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    tin(
        s,
        [
            at(x0, LOW_ROOF[0] - 0.06, z1 + 0.35),
            at(x1, LOW_ROOF[0] - 0.06, z1 + 0.35),
        ],
        [at(x0, LOW_ROOF[1], z0), at(x1, LOW_ROOF[1], z0)],
    );
    cube(
        s,
        WHITE,
        [x0, x1],
        [LOW_ROOF[0] - 0.2, LOW_ROOF[0] - 0.07],
        [z1 + 0.28, z1 + 0.35],
    );
}

fn corner(s: &mut Scene) {
    let plan = corner_room();
    let [x0, z0, x1, z1] = CORNER;
    let eaves = CORNER_ROOF[0];
    let count = plan.len();
    let batch = s.mat(Mat::Concrete);
    mass(
        batch,
        &cut_corners([x0 + 0.04, z0 + 0.04, x1 - 0.04, z1 - 0.04], CUT),
        FOOT,
        FLOOR - 0.45,
    );
    for i in 0..count {
        let (a, b) = (Vec2::from(plan[i]), Vec2::from(plan[(i + 1) % count]));
        // Only the sides that stand clear of the dining room.
        if a.y.max(b.y) < MAIN[3] + 0.8 {
            continue;
        }
        let mid = (a + b) / 2.0;
        let out = (b - a).normalize().perp();
        let out = if out.dot(mid - Vec2::new((x0 + x1) / 2.0, (z0 + z1) / 2.0)) < 0.0 {
            -out
        } else {
            out
        };
        let f = Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(out.x, 0.0, out.y));
        let h = a.distance(b) / 2.0;
        if out.x > 0.9 {
            // This side has the shop's door in it.
            let (half, head) = ((inside::SHOP[1] - inside::SHOP[0]) / 2.0, yard::DECK + 2.12);
            wall(s, f, [-h, -half], [FLOOR - 0.5, eaves]);
            wall(s, f, [half, h], [FLOOR - 0.5, eaves]);
            wall(s, f, [-half, half], [head, eaves]);
        } else {
            wall(s, f, [-h, h], [FLOOR - 0.5, eaves]);
        }
        if out.y > 0.9 {
            windows(s, f, 0.0, 3, 0.84, [28.2, 30.75], true);
        } else if out.y > 0.1 {
            windows(s, f, 0.0, 1, 0.84, [28.2, 30.75], true);
        } else if out.x > 0.5 {
            // The frame of the shop's door, at the head of the ramp.
            let half = (inside::SHOP[1] - inside::SHOP[0]) / 2.0;
            for side in [-1.0, 1.0] {
                slab(
                    s,
                    WHITE,
                    f,
                    [side * (half + 0.05) - 0.05, side * (half + 0.05) + 0.05],
                    [yard::DECK, yard::DECK + 2.24],
                    [0.0, 0.05],
                );
            }
            slab(
                s,
                WHITE,
                f,
                [-half, half],
                [yard::DECK + 2.12, yard::DECK + 2.4],
                [0.0, 0.05],
            );

            s.letters(
                Mat::Charcoal,
                "PICK UP",
                f.p(0.0, yard::DECK + 2.32, 0.055),
                f.right,
                f.out,
                0.0165,
            );
            lantern(s, f, 0.95, 29.5);
        }
    }
    let edge = cut_corners([x0 - 0.35, z0 - 0.3, x1 + 0.35, z1 + 0.35], CUT + 0.15);
    let top = Vec3::new((x0 + x1) / 2.0, CORNER_ROOF[1], (z0 + z1) / 2.0);
    for i in 0..count {
        let (a, b) = (edge[i], edge[(i + 1) % count]);
        let at = |p: [f32; 2]| Vec3::new(p[0], eaves - 0.08, p[1]);
        tin(s, [at(a), at(b)], [top, top]);
        let (a, b) = (at(a), at(b));
        block(
            s,
            WHITE,
            (a + b) / 2.0 - Vec3::Y * 0.08,
            (b - a).normalize(),
            Vec3::new(a.distance(b), 0.13, 0.05),
        );
        let along = (top - a).normalize();
        let side = along.cross(Vec3::Y).normalize();
        ink(s, SEAMS, |batch| {
            batch.tilted_block(
                (a + top) / 2.0 + Vec3::Y * 0.03,
                along,
                side.cross(along),
                Vec3::new(a.distance(top), 0.05, 0.12),
            )
        });
    }
}

fn back(s: &mut Scene) {
    let [x0, z0, x1, z1] = KITCHEN;
    cube(s, SIDING, [x0, x1], [FOOT, 30.3], [z0, z1]);
    cube(s, M(Mat::Roof), [x0 - 0.15, x1 + 0.15], [30.3, 30.4], [z0 - 0.15, z1]);
    for (x, z, tall) in [(-846.1, 1228.3, 0.9), (-844.0, 1228.0, 0.7), (-843.0, 1229.1, 0.6)] {
        cube(
            s,
            M(Mat::Steel),
            [x - 0.35, x + 0.35],
            [30.4, 30.4 + tall],
            [z - 0.35, z + 0.35],
        );
    }
    let north = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z);
    slab(s, M(Mat::Steel), north, [-0.5, 0.5], [27.0, 29.1], [0.0, 0.05]);
    let [x0, z0, x1, z1] = LEAN_TO;
    cube(s, SIDING, [x0, x1], [FOOT, 29.7], [z0, z1]);
    let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    tin(
        s,
        [at(x0, 29.75, z0 - 0.3), at(x1 + 0.6, 29.75, z0 - 0.3)],
        [at(x0, 30.15, z1), at(x1 + 0.6, 30.15, z1)],
    );
    let north = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z);
    slab(s, M(Mat::Steel), north, [0.6, 1.6], [26.4, 28.5], [0.0, 0.05]);
}
