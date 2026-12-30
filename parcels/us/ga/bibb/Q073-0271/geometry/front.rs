//! The walls, windows and porches.

use super::*;

/// The middle of each square post of the front porch.
const POSTS: [f32; 2] = [NORTH + 0.2, 645.1];
const BEAM: f32 = 35.35;
const RAIL: f32 = 0.85;

/// Boards over a wall, with a plain one at each end.
fn boards(s: &mut Scene, f: Face, u: [f32; 2], [low, high]: [f32; 2]) {
    clapboards(s, LAP, f, u, [low, high], 0.2);
    for u in [u[0] + 0.09, u[1] - 0.09] {
        slab(s, BOARD, f, [u - 0.09, u + 0.09], [low, high], [0.0, 0.03]);
    }
}

/// Two narrow sashes side by side in one frame, under a small pediment.
fn pair(s: &mut Scene, f: Face, u: f32, [foot, top]: [f32; 2], shutters: bool) {
    slab(s, TAN, f, [u - 0.8, u + 0.8], [foot - 0.06, top + 0.14], [0.0, 0.045]);
    prism(
        s,
        TAN,
        f,
        &[
            [u - 0.92, top + 0.14],
            [u + 0.92, top + 0.14],
            [u + 0.92, top + 0.2],
            [u, top + 0.32],
            [u - 0.92, top + 0.2],
        ],
        [0.0, 0.08],
    );
    slab(s, TAN, f, [u - 0.88, u + 0.88], [foot - 0.14, foot - 0.06], [0.0, 0.08]);
    for at in [u - 0.36, u + 0.36] {
        slab(s, SASH, f, [at - 0.3, at + 0.3], [foot, top], [0.045, 0.052]);
        let middle = (foot + top) / 2.0;
        for [low, high] in [[foot + 0.05, middle - 0.03], [middle + 0.03, top - 0.05]] {
            panel(s, M(Mat::Glass), f, [at - 0.25, at + 0.25], [low, high], 0.06);
            slab(s, SASH, f, [at - 0.012, at + 0.012], [low, high], [0.06, 0.07]);
            slab(
                s,
                SASH,
                f,
                [at - 0.25, at + 0.25],
                [(low + high) / 2.0 - 0.012, (low + high) / 2.0 + 0.012],
                [0.06, 0.07],
            );
        }
    }
    if shutters {
        for way in [-1.0, 1.0] {
            shutter(s, f, u + way * 1.14, 0.3, [foot - 0.04, top + 0.06]);
        }
    }
}

/// A blind with louvres in two panels.
fn shutter(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(s, GREEN, f, [u - half, u + half], [foot, top], [0.0, 0.05]);
    let middle = (foot + top) / 2.0;
    for [low, high] in [[foot + 0.1, middle - 0.06], [middle + 0.06, top - 0.1]] {
        let count = ((high - low) / 0.12) as usize;
        for i in 0..count {
            let v = low + (i as f32 + 0.5) * 0.12;
            slab(
                s,
                C(0x42705f),
                f,
                [u - half + 0.06, u + half - 0.06],
                [v - 0.02, v + 0.02],
                [0.05, 0.06],
            );
        }
    }
}

/// A tall window with a round head, on a face of the tower.
fn round(s: &mut Scene, f: Face, u: f32, foot: f32, spring: f32) {
    let shape = |r: f32, low: f32| {
        let mut line = vec![[u - r, low], [u + r, low]];
        line.extend(arch(u, r, spring, r, 12).into_iter().rev());
        line
    };
    prism(s, TAN, f, &shape(0.56, foot - 0.08), [0.0, 0.045]);
    poly(s, SASH, f, &shape(0.4, foot), 0.05);
    poly(s, M(Mat::Glass), f, &shape(0.34, foot + 0.06), 0.06);
    let top = spring + 0.34;
    slab(s, SASH, f, [u - 0.013, u + 0.013], [foot + 0.06, top], [0.06, 0.07]);
    for v in [0.3, 0.55, 0.8] {
        let v = foot + (spring - foot) * v;
        slab(s, SASH, f, [u - 0.34, u + 0.34], [v - 0.02, v + 0.02], [0.06, 0.071]);
    }
    slab(s, TAN, f, [u - 0.62, u + 0.62], [foot - 0.16, foot - 0.08], [0.0, 0.08]);
}

pub fn draw(s: &mut Scene) {
    upper(s);
    porch(s);
    small_things(s);
    bay(s);
    side(s);
    // The other sides.
    {
        let f = north(NORTH);
        boards(s, f, [657.4, -BACK], [FLOOR, EAVES - 0.3]);
        for u in [659.3, 662.9] {
            pair(s, f, u, [37.0, 39.2], false);
            pair(s, f, u, [33.0, 35.3], false);
        }
        clapboards(s, LAP, f, [-EAST, 657.4], [FLOOR, 35.5], 0.2);
        pair(s, f, 655.5, [33.1, 35.0], false);
    }
    let f = south(SOUTH);
    boards(s, f, [WING, EAST], [FLOOR, EAVES - 0.3]);
    for x in [-664.4, -660.0, -655.6] {
        pair(s, f, x, [37.0, 39.2], false);
    }
    for x in [-664.4, -655.6] {
        pair(s, f, x, [33.0, 35.3], false);
    }
    let f = east(EAST);
    boards(s, f, [-SOUTH, -DOOR[0]], [35.9, EAVES - 0.3]);
    for z in [650.4, 655.0] {
        pair(s, f, -z, [37.2, 39.2], false);
    }
    boards(s, east(-657.4), [-DOOR[0], -NORTH], [37.0, EAVES - 0.3]);
    pair(s, east(-657.4), -645.0, [37.6, 39.3], false);
    let f = east(-645.8);
    for z in [643.0, 649.2, 655.4] {
        pair(s, f, -z, [32.6, 34.6], false);
    }
}

/// The front above the porch, and the tower.
fn upper(s: &mut Scene) {
    boards(s, west(BACK), [NORTH, DOOR[0]], [LEDGE, EAVES - 0.3]);
    for z in [643.6, 646.6] {
        pair(s, west(BACK), z, [36.95, 39.2], false);
    }
    boards(s, west(WING), [DOOR[1], SOUTH], [FLOOR, EAVES - 0.3]);
    pair(s, west(WING), GABLE, [37.2, 39.4], true);
    for (f, u) in [
        (west(LINE), DOOR),
        (east(-663.2), [-DOOR[1], -DOOR[0]]),
        (north(DOOR[0]), [663.2, -LINE]),
        (south(DOOR[1]), [LINE, -663.2]),
    ] {
        let front = f.out.x < -0.5;
        boards(s, f, u, [if front { LEDGE } else { 41.6 }, TOWER_EAVES - 0.3]);
        let middle = (u[0] + u[1]) / 2.0;
        round(s, f, middle, 42.0, 43.35);
        slab(s, TAN, f, u, [41.35, 41.5], [0.0, 0.06]);
        if front {
            round(s, f, middle, 36.95, 38.8);
        }
    }
}

/// The front porch, with the arch before the door.
fn porch(s: &mut Scene) {
    let f = west(BACK);
    slab(s, SMOOTH, f, [NORTH, DOOR[1]], [FLOOR, 35.9], [0.0, 0.03]);
    for z in [643.6, 646.5] {
        slab(s, TAN, f, [z - 0.72, z + 0.72], [FLOOR, 35.1], [0.03, 0.05]);
        slab(s, TAN, f, [z - 0.8, z + 0.8], [35.1, 35.2], [0.03, 0.08]);
        for way in [-1.0, 1.0] {
            shutter(s, f.moved(0.0, 0.0, 0.01), z + way * 0.3, 0.29, [FLOOR + 0.05, 35.0]);
        }
    }
    // The door, between leaded lights and under a low fan.
    let (u, spring) = (MIDDLE, 34.6);
    slab(s, TAN, f, [u - 1.1, u + 1.1], [FLOOR, spring], [0.03, 0.06]);
    let line = |r: f32| arch(u, 1.0 * r, spring, 0.5 * r, 16);
    poly(s, M(Mat::Glass), f, &line(1.0), 0.05);
    band(s, TAN, f, &line(0.97), &line(1.16), [0.03, 0.08]);
    for i in 1..8 {
        let a = std::f32::consts::PI * i as f32 / 8.0;
        bar(
            s,
            SASH,
            f,
            [u, spring],
            [u + 0.97 * a.cos(), spring + 0.48 * a.sin()],
            0.018,
            [0.05, 0.06],
        );
    }
    slab(
        s,
        C(0x7c3d28),
        f,
        [u - 0.5, u + 0.5],
        [FLOOR, spring - 0.1],
        [0.06, 0.07],
    );
    for (v, tall) in [(32.6, 0.28), (33.35, 0.35), (34.15, 0.3)] {
        for way in [-1.0, 1.0] {
            slab(
                s,
                C(0x682f1e),
                f,
                [u + way * 0.22 - 0.16, u + way * 0.22 + 0.16],
                [v - tall, v + tall],
                [0.07, 0.078],
            );
        }
    }
    for way in [-1.0, 1.0] {
        let at = u + way * 0.8;
        panel(
            s,
            M(Mat::Glass),
            f,
            [at - 0.14, at + 0.14],
            [32.9, spring - 0.15],
            0.065,
        );
        bar(
            s,
            SASH,
            f,
            [at - 0.14, 32.9],
            [at + 0.14, spring - 0.15],
            0.015,
            [0.065, 0.072],
        );
        bar(
            s,
            SASH,
            f,
            [at + 0.14, 32.9],
            [at - 0.14, spring - 0.15],
            0.015,
            [0.065, 0.073],
        );
    }
    // Square posts, with a rail of round balusters.
    let post = |s: &mut Scene, x: f32, z: f32, r: f32| {
        cube(s, SMOOTH, [x - r, x + r], [FLOOR, BEAM], [z - r, z + r]);
        for (low, high, more) in [(FLOOR, FLOOR + 0.2, 0.05), (34.5, 34.6, 0.05), (BEAM - 0.2, BEAM, 0.06)] {
            cube(
                s,
                TAN,
                [x - r - more, x + r + more],
                [low, high],
                [z - r - more, z + r + more],
            );
        }
    };
    for z in POSTS {
        post(s, LINE, z, 0.13);
    }
    for z in DOOR {
        post(s, LINE, z, 0.16);
    }
    let ends = [(POSTS[0] + 0.18, POSTS[1] - 0.18), (POSTS[1] + 0.18, DOOR[0] - 0.21)];
    for (a, b) in ends {
        rail(s, [LINE, a], [LINE, b]);
    }
    rail(s, [LINE + 0.18, POSTS[0]], [BACK, POSTS[0]]);
    // The beam, and the ledge above it.
    cube(
        s,
        TAN,
        [LINE - 0.13, LINE + 0.13],
        [BEAM, 36.0],
        [NORTH + 0.07, DOOR[0] - 0.2],
    );
    cube(s, TAN, [LINE + 0.13, BACK], [BEAM, 36.0], [NORTH + 0.07, NORTH + 0.33]);
    cube(s, SMOOTH, [LINE - 0.1, BACK], [35.9, 36.0], [NORTH + 0.08, DOOR[1]]);
    cube(s, TAN, [LINE - 0.35, BACK], [36.0, 36.2], [NORTH - 0.2, DOOR[0]]);
    cube(s, TAN, [LINE - 0.5, BACK], [36.2, 36.34], [NORTH - 0.35, DOOR[0] - 0.2]);
    cube(
        s,
        TAN,
        [LINE - 0.55, LINE + 0.2],
        [36.02, 36.2],
        [DOOR[0] - 0.2, DOOR[1] + 0.2],
    );
    cube(
        s,
        TAN,
        [LINE - 0.7, LINE + 0.2],
        [36.2, 36.39],
        [DOOR[0] - 0.35, DOOR[1] + 0.3],
    );
    // The arch, on both faces and through its thickness.
    let (half, spring, rise, count) = (1.32, 34.6, 1.1, 20);
    let f = west(LINE);
    for i in 0..count {
        let at = |i: usize| -half + 2.0 * half * i as f32 / count as f32;
        let foot = |u: f32| spring + rise * (1.0 - (u / half).powi(2)).max(0.0).sqrt();
        let (a, b) = (at(i), at(i + 1));
        let shape = [
            [MIDDLE + a, foot(a)],
            [MIDDLE + b, foot(b)],
            [MIDDLE + b, 36.02],
            [MIDDLE + a, 36.02],
        ];
        prism(s, SMOOTH, f, &shape, [-0.13, 0.13]);
        poly(
            s,
            SMOOTH,
            east(LINE + 0.13),
            &[
                [-MIDDLE - b, foot(b)],
                [-MIDDLE - a, foot(a)],
                [-MIDDLE - a, 36.02],
                [-MIDDLE - b, 36.02],
            ],
            0.0,
        );
    }
    for z in DOOR {
        let pier = if z < MIDDLE {
            [z - 0.2, MIDDLE - half]
        } else {
            [MIDDLE + half, z + 0.2]
        };
        cube(s, SMOOTH, [LINE - 0.13, LINE + 0.13], [BEAM, 36.02], pier);
        // A console under the ledge.
        cube(s, TAN, [LINE - 0.45, LINE - 0.13], [35.75, 36.02], [z - 0.09, z + 0.09]);
        cube(s, TAN, [LINE - 0.3, LINE - 0.13], [35.2, 35.75], [z - 0.07, z + 0.07]);
    }
    band(
        s,
        TAN,
        f,
        &arch(MIDDLE, half, spring, rise, 20),
        &arch(MIDDLE, half + 0.15, spring, rise + 0.15, 20),
        [0.13, 0.16],
    );
    // The lamp in the arch.
    let x = (LINE + BACK) / 2.0;
    drum(s, M(Mat::Charcoal), [x, MIDDLE], (35.25, 0.012), (35.9, 0.012), 4, 0.0);
    drum(s, M(Mat::LitGlass), [x, MIDDLE], (34.95, 0.08), (35.2, 0.12), 6, 0.0);
    drum(s, M(Mat::Charcoal), [x, MIDDLE], (35.2, 0.14), (35.3, 0.02), 6, 0.0);
}

/// What hangs in the porch and beside the door, the stone over the arch, and the pots by the steps.
fn small_things(s: &mut Scene) {
    // A fan with five blades under the ceiling.
    let at = [(LINE + BACK) / 2.0, 646.2];
    drum(s, M(Mat::Charcoal), at, (35.6, 0.015), (35.9, 0.015), 4, 0.0);
    drum(s, M(Mat::Charcoal), at, (35.46, 0.09), (35.6, 0.09), 8, 0.0);
    for i in 0..5 {
        let a = std::f32::consts::TAU * i as f32 / 5.0 + 0.3;
        let along = Vec3::new(a.cos(), 0.0, a.sin());
        block(
            s,
            M(Mat::Charcoal),
            Vec3::new(at[0], 35.55, at[1]) + along * 0.4,
            along,
            Vec3::new(0.62, 0.02, 0.12),
        );
    }
    // The number and the letter box, to the left of the door.
    let f = west(BACK);
    let z = MIDDLE - 1.34;
    slab(
        s,
        M(Mat::Charcoal),
        f,
        [z - 0.15, z + 0.15],
        [FLOOR + 1.27, FLOOR + 1.45],
        [0.03, 0.045],
    );
    slab(
        s,
        SMOOTH,
        f,
        [z - 0.135, z + 0.135],
        [FLOOR + 1.285, FLOOR + 1.435],
        [0.045, 0.05],
    );
    s.letters(Mat::Charcoal, "642", f.p(z, FLOOR + 1.36, 0.056), f.right, f.out, 0.014);
    slab(
        s,
        M(Mat::Charcoal),
        f,
        [z - 0.13, z + 0.13],
        [FLOOR + 0.98, FLOOR + 1.16],
        [0.03, 0.12],
    );
    slab(
        s,
        M(Mat::Charcoal),
        f,
        [z - 0.145, z + 0.145],
        [FLOOR + 1.16, FLOOR + 1.18],
        [0.03, 0.14],
    );
    // The stone in the top of the arch.
    prism(
        s,
        TAN,
        west(LINE),
        &[
            [MIDDLE - 0.1, 35.66],
            [MIDDLE + 0.1, 35.66],
            [MIDDLE + 0.15, 36.0],
            [MIDDLE - 0.15, 36.0],
        ],
        [0.13, 0.2],
    );
    for [x, z] in POTS {
        let y = map::ground(vec2(x, z)) - 0.02;
        lathe(
            s,
            M(Mat::Terracotta),
            [x, z],
            &[(y, 0.17), (y + 0.36, 0.26), (y + 0.37, 0.29), (y + 0.46, 0.29)],
            12,
            0.0,
        );
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(x, y + 0.58, z), Vec3::new(0.25, 0.2, 0.25));
        for (dx, dz) in [(-0.12, 0.08), (0.1, 0.13), (0.02, -0.14)] {
            s.mat(Mat::RedCloth)
                .tuft(Vec3::new(x + dx, y + 0.78, z + dz), Vec3::splat(0.06));
        }
    }
}

/// A rail from one post to another.
fn rail(s: &mut Scene, a: [f32; 2], b: [f32; 2]) {
    let (a, b) = (Vec2::from(a), Vec2::from(b));
    let (long, middle) = (a.distance(b), (a + b) / 2.0);
    let along = Vec3::new(b.x - a.x, 0.0, b.y - a.y) / long;
    for (v, tall, wide) in [(RAIL - 0.04, 0.08, 0.11), (0.14, 0.07, 0.08)] {
        block(
            s,
            TAN,
            Vec3::new(middle.x, FLOOR + v, middle.y),
            along,
            Vec3::new(long, tall, wide),
        );
    }
    let count = (long / 0.17) as usize;
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        lathe(
            s,
            SMOOTH,
            [p.x, p.y],
            &[
                (FLOOR + 0.17, 0.02),
                (FLOOR + 0.35, 0.04),
                (FLOOR + 0.6, 0.018),
                (FLOOR + RAIL - 0.08, 0.026),
            ],
            6,
            0.0,
        );
    }
}

/// The bay window of the wing.
fn bay(s: &mut Scene) {
    let f = west(-667.4);
    pair(s, f, GABLE, [33.0, 35.35], false);
    let plan = [[WING, 652.6], [-667.4, 653.25], [-667.4, 655.75], [WING, 656.4]].map(Vec2::from);
    for pair in plan.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let out = (b - a).perp();
        let long = a.distance(b);
        let middle = (a + b) / 2.0;
        let out = if out.x > 0.0 { -out } else { out };
        let f = Face::new(Vec3::new(middle.x, 0.0, middle.y), Vec3::new(out.x, 0.0, out.y));
        clapboards(s, LAP, f, [-long / 2.0, long / 2.0], [FLOOR, 35.5], 0.2);
        for (v, d) in [([35.5, 35.75], 0.05), ([35.75, 36.0], 0.18), ([36.0, 36.2], 0.32)] {
            slab(s, TAN, f, [-long / 2.0 - d * 0.42, long / 2.0 + d * 0.42], v, [0.0, d]);
        }
        for u in [-long / 2.0 + 0.09, long / 2.0 - 0.09] {
            slab(s, TAN, f, [u - 0.09, u + 0.09], [FLOOR, 35.5], [0.0, 0.03]);
        }
    }
    let top = [[WING, 652.2], [-667.55, 653.05], [-667.55, 655.95], [WING, 656.8]].map(|[x, z]| Vec3::new(x, 36.22, z));
    sheet3(s, C(0x5d5b59), &top, Vec3::new(-667.0, 900.0, GABLE));
}

/// The porch on the south side.
fn side(s: &mut Scene) {
    let [x0, z0, x1, z1] = SIDE;
    for x in [x0 + 0.13, (x0 + x1) / 2.0, x1 - 0.13] {
        cube(s, SMOOTH, [x - 0.11, x + 0.11], [FLOOR, 35.7], [z1 - 0.24, z1 - 0.02]);
    }
    rail(s, [x0 + 0.24, z1 - 0.13], [x1 - 0.24, z1 - 0.13]);
    for x in [x0 + 0.13, x1 - 0.13] {
        rail(s, [x, z0], [x, z1 - 0.24]);
    }
    cube(s, TAN, [x0 - 0.1, x1 + 0.1], [35.7, 36.0], [z0, z1 + 0.1]);
    cube(s, C(0x5d5b59), [x0 - 0.3, x1 + 0.3], [36.0, 36.15], [z0, z1 + 0.3]);
    let f = south(z0);
    let u = (x0 + x1) / 2.0;
    slab(s, TAN, f, [u - 0.65, u + 0.65], [FLOOR, 34.6], [0.0, 0.05]);
    slab(s, GREEN, f, [u - 0.5, u + 0.5], [FLOOR, 34.4], [0.05, 0.065]);
}
