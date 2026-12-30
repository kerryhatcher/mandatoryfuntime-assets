//! The brick walls: windows under carved lintels, the door, the bow window, and the tower.

use super::*;

const UPSTAIRS: [f32; 2] = [44.95, 46.75];
const DOWNSTAIRS: [f32; 2] = [40.35, 42.55];

/// A sash window under a carved lintel that turns down at its ends. A wide one has a post in the middle.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(s, CREAM, f, [u - half, u + half], [foot, top], [0.0, 0.04]);
    let parts: &[f32] = if half > 0.75 { &[-0.5, 0.5] } else { &[0.0] };
    let wide = half / parts.len() as f32 - 0.07;
    let middle = (foot + top) / 2.0;
    for part in parts {
        let at = u + part * half;
        for v in [[foot + 0.06, middle - 0.025], [middle + 0.025, top - 0.06]] {
            panel(s, M(Mat::Glass), f, [at - wide, at + wide], v, 0.05);
        }
    }
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot - 0.13, foot],
        [0.0, 0.08],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.17, u + half + 0.17],
        [top, top + 0.26],
        [0.0, 0.07],
    );
    slab(
        s,
        PALE,
        f,
        [u - half - 0.05, u + half + 0.05],
        [top + 0.08, top + 0.18],
        [0.07, 0.08],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.2, u + half + 0.2],
        [top + 0.26, top + 0.32],
        [0.0, 0.08],
    );
    for way in [-1.0, 1.0] {
        let at = u + way * (half + 0.09);
        slab(s, CREAM, f, [at - 0.08, at + 0.08], [top - 0.26, top], [0.0, 0.07]);
    }
}

/// The deep cornice under the eaves.
fn cornice(s: &mut Scene, f: Face, [u0, u1]: [f32; 2]) {
    for (v, d) in [
        ([47.35, 47.47], 0.05),
        ([47.47, 47.82], 0.03),
        ([47.82, 48.0], 0.22),
        ([48.0, 48.18], 0.4),
    ] {
        slab(s, CREAM, f, [u0, u1], v, [0.0, d]);
    }
    let count = ((u1 - u0) / 0.16) as usize;
    for i in 0..count {
        let u = u0 + (i as f32 + 0.5) * (u1 - u0) / count as f32;
        slab(s, CREAM, f, [u - 0.04, u + 0.04], [47.72, 47.82], [0.0, 0.1]);
    }
}

pub fn draw(s: &mut Scene) {
    let main = facing(FRONT);
    for v in [UPSTAIRS, DOWNSTAIRS] {
        window(s, main, -1.3, 0.95, v);
    }
    cornice(s, main, [WEST, DOOR - HALF]);
    door(s);
    wing(s);
    tower(s);
    let (l, r, b) = (left(WEST), right(EAST), behind(BACK));
    for v in [UPSTAIRS, DOWNSTAIRS] {
        for at in [13.2, 15.0, 20.0, 23.6] {
            window(s, l, -at, 0.5, v);
        }
        window(s, left(-6.3), -8.0, 0.45, v);
        window(s, left(-6.3), -10.9, 0.3, v);
        for at in [0.4, 6.4, 9.2, 11.8, 17.0] {
            window(s, r, at, 0.5, v);
        }
        for u in [-3.6, 1.6, 3.9, 7.9] {
            window(s, b, -u, if (u - 1.6).abs() < 0.1 { 0.85 } else { 0.5 }, v);
        }
    }
    for at in [19.6, 23.4] {
        window(s, r, at, 0.5, UPSTAIRS);
        window(s, right(10.8), at + 2.2, 0.4, DOWNSTAIRS);
    }
    cornice(s, l, [-BACK, -11.5]);
    cornice(s, l, [-7.1, -FRONT]);
    cornice(s, left(-6.3), [-11.5, -7.1]);
    cornice(s, facing(7.1), [-6.3, WEST]);
    cornice(s, behind(11.5), [-WEST, 6.3]);
    cornice(s, r, [WING, BACK]);
    cornice(s, b, [-EAST, -WEST]);
    // A course of stone between the floors, and one at the floor.
    for (f, u) in [(l, [-BACK, -11.5]), (r, [WING, 20.6]), (b, [-EAST, -WEST])] {
        for v in [[FLOOR - 0.1, FLOOR + 0.05], [44.6, 44.72]] {
            slab(s, DEEP, f, u, v, [0.0, 0.05]);
        }
    }
}

/// The door, in the narrow bay that goes up into a gable.
fn door(s: &mut Scene) {
    let f = facing(BAY);
    let (half, spring) = (0.85, 41.9);
    let line = |r: f32| arch(DOOR, half * r, spring, half * r, 14);
    let wood = C(0x4c3b34);
    band(s, DEEP, f, &line(1.0), &line(1.22), [0.0, 0.06]);
    poly(s, M(Mat::Glass), f, &line(1.0), 0.02);
    for i in 1..6 {
        let a = std::f32::consts::PI * i as f32 / 6.0;
        bar(
            s,
            CREAM,
            f,
            [DOOR, spring],
            [DOOR + half * a.cos(), spring + half * a.sin()],
            0.03,
            [0.02, 0.04],
        );
    }
    slab(s, wood, f, [DOOR - half, DOOR + half], [FLOOR, spring], [0.0, 0.03]);
    for way in [-1.0, 1.0] {
        let u = DOOR + way * half / 2.0;
        for (v, paint) in [
            ([FLOOR + 0.15, FLOOR + 0.9], C(0x5e4a41)),
            ([FLOOR + 1.0, FLOOR + 1.35], C(0x5e4a41)),
            ([FLOOR + 1.45, spring - 0.15], M(Mat::Glass)),
        ] {
            slab(s, paint, f, [u - 0.29, u + 0.29], v, [0.03, 0.045]);
        }
    }
    window(s, f, DOOR, 0.45, UPSTAIRS);
    // Rows of brick that step out under the attic window.
    for (i, v) in [47.6, 47.8, 48.0].into_iter().enumerate() {
        slab(
            s,
            DEEP,
            f,
            [DOOR - HALF + 0.1, DOOR + HALF - 0.1],
            [v, v + 0.2],
            [0.0, 0.03 + i as f32 * 0.03],
        );
    }
    for i in 0..9 {
        let u = DOOR + (i as f32 - 4.0) * 0.23;
        slab(s, BRICK, f, [u - 0.05, u + 0.05], [47.35, 47.6], [0.0, 0.06]);
    }
    window(s, f, DOOR, 0.5, [48.45, 49.4]);
}

/// The wing at the right: a bow window under a rail of terracotta, and a wide window over it.
fn wing(s: &mut Scene) {
    let f = facing(WING);
    cornice(s, f, [SIDE, MIDDLE - 1.9]);
    cornice(s, f, [MIDDLE + 1.9, EAST]);
    cornice(s, left(SIDE), [-FRONT, -WING]);
    let edge = bow(0.0);
    for (i, w) in edge.windows(2).enumerate() {
        let (a, b) = (at(w[0][0], w[0][1]), at(w[1][0], w[1][1]));
        let along = b - a;
        let middle = (a + b) / 2.0;
        let mut f = Face::new(Vec3::new(middle.x, 0.0, middle.y), Vec3::new(along.y, 0.0, -along.x));
        if f.out.dot(level(FRAME.v)) > 0.0 {
            f = Face::new(f.at, -f.out);
        }
        let half = along.length() / 2.0;
        if (1..4).contains(&i) {
            window(s, f, 0.0, 0.37, [40.6, 43.0]);
        }
        for (paint, v, d) in [
            (CREAM, [40.3, 40.44], 0.07),
            (DEEP, [43.6, 43.8], 0.08),
            (DEEP, [43.8, 44.0], 0.16),
            (DEEP, [44.0, 44.2], 0.24),
            (DEEP, [44.24, 44.32], 0.2),
            (DEEP, [44.8, 44.92], 0.22),
        ] {
            slab(s, paint, f, [-half - d * 0.33, half + d * 0.33], v, [0.0, d]);
        }
        slab(s, BRICK, f, [-half, half], [44.2, 44.85], [0.02, 0.14]);
        let count = (half * 2.0 / 0.3) as usize;
        for j in 0..count {
            let u = -half + (j as f32 + 0.5) * half * 2.0 / count as f32;
            poly(
                s,
                C(0x5d2417),
                f,
                &[[u - 0.1, 44.56], [u, 44.42], [u + 0.1, 44.56], [u, 44.7]],
                0.145,
            );
        }
    }
    let top: Vec<Vec3> = edge.iter().map(|p| p3(p[0], 44.23, p[1])).collect();
    sheet3(s, C(0x9b9892), &top, p3(MIDDLE, 900.0, WING));
    // The window over it has a low gable of stone on brackets.
    window(s, f, MIDDLE, 1.02, [44.95, 46.7]);
    prism(
        s,
        CREAM,
        f,
        &[
            [MIDDLE - 1.4, 46.98],
            [MIDDLE + 1.4, 46.98],
            [MIDDLE + 1.4, 47.1],
            [MIDDLE, 47.55],
            [MIDDLE - 1.4, 47.1],
        ],
        [0.0, 0.22],
    );
    for way in [-1.0, 1.0] {
        let u = MIDDLE + way * 1.25;
        slab(s, CREAM, f, [u - 0.09, u + 0.09], [46.5, 46.98], [0.0, 0.16]);
    }
    window(s, left(SIDE), -(-0.2), 0.35, DOWNSTAIRS);
}

fn tower(s: &mut Scene) {
    let deep = ROUND * (std::f32::consts::PI / 12.0).cos();
    let side = |i: usize| {
        let a = std::f32::consts::PI * i as f32 / 6.0;
        let out = level(-FRAME.u * a.sin() - FRAME.v * a.cos());
        Face::new(p3(TOWER[0], 0.0, TOWER[1]) + out * deep, out)
    };
    // The shared walls stop a little short of the house where they run into it at a slant. These close the slits.
    let half = ROUND * (std::f32::consts::PI / 12.0).sin();
    for i in 0..12 {
        panel(s, BRICK, side(i), [-half, half], [FOOT, 49.1], -0.02);
    }
    panel(s, BRICK, left(WEST), [-7.0, -FRONT], [FOOT, 48.0], -0.02);
    panel(s, BRICK, facing(FRONT), [WEST, 0.0], [FOOT, 48.0], -0.02);
    for i in [11, 1, 3] {
        let f = side(i);
        window(s, f, 0.0, 0.3, [44.7, 46.6]);
        window(s, f, 0.0, 0.3, DOWNSTAIRS);
    }
    let spot = at(TOWER[0], TOWER[1]).to_array();
    // A band of small terracotta tiles, and the round cornice.
    lathe(s, DEEP, spot, &[(48.05, ROUND + 0.06), (48.12, ROUND + 0.06)], 24, 0.0);
    lathe(s, DEEP, spot, &[(48.68, ROUND + 0.08), (48.76, ROUND + 0.08)], 24, 0.0);
    for i in 0..36 {
        let a = std::f32::consts::TAU * i as f32 / 36.0;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        block(
            s,
            C(0x6b2a1b),
            Vec3::new(spot[0], 48.4, spot[1]) + out * ROUND,
            out,
            Vec3::new(0.08, 0.36, 0.15),
        );
    }
    lathe(
        s,
        CREAM,
        spot,
        &[
            (48.76, ROUND + 0.05),
            (48.95, ROUND + 0.1),
            (49.0, ROUND + 0.22),
            (49.12, ROUND + 0.24),
            (49.16, ROUND + 0.36),
            (49.32, ROUND + 0.38),
        ],
        24,
        0.0,
    );
}
