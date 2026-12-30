//! The windows, belts, balconies and round vents of the brick walls, and the round ends of the wings.

use super::*;
use crate::city::world::facade::{Gap, brickwork};

/// The outline of a round-headed opening, from its left foot to its right.
pub fn arched(u: f32, half: f32, [foot, top]: [f32; 2]) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(arch(u, half, top - half, half, 6))
        .chain([[u + half, foot]])
        .collect()
}

/// The black bars of a round-headed window. Its glass is in the wall, in `rooms`.
pub fn bars(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    for t in [0.33, 0.66] {
        let v = foot + (top - half - foot) * t * 1.2;
        slab(s, BAR, f, [u - half, u + half], [v - 0.025, v + 0.025], [0.05, 0.09]);
    }
    slab(s, BAR, f, [u - 0.03, u + 0.03], [foot, top - 0.02], [0.05, 0.085]);
}

/// A round-headed window in a white frame with a keystone.
pub fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    band(
        s,
        WHITE,
        f,
        &arched(u, half, [foot, top]),
        &arched(u, half + 0.3, [foot, top + 0.3]),
        [-0.4, 0.13],
    );
    slab(s, WHITE, f, [u - 0.14, u + 0.14], [top - 0.02, top + 0.45], [0.0, 0.2]);
    bars(s, f, u, half, [foot, top]);
}

/// A round-headed window in a square white frame, under a small gable on brackets.
fn crowned(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    let (wide, head) = (half + 0.42, top + 0.32);
    brickwork(
        s,
        WHITE,
        f.moved(0.0, 0.0, 0.06),
        [u - wide, u + wide],
        [foot, head],
        0.16,
        &[Gap::new(u, half, [foot, top], half)],
    );
    band(
        s,
        WHITE,
        f,
        &arched(u, half, [foot, top]),
        &arched(u, half + 0.13, [foot, top + 0.13]),
        [-0.24, 0.13],
    );
    bars(s, f, u, half, [foot, top]);
    for way in [-1.0, 1.0] {
        bracket(s, f, u + way * (wide - 0.12), [head - 0.7, head], 0.3);
    }
    slab(
        s,
        WHITE,
        f,
        [u - wide - 0.14, u + wide + 0.14],
        [head, head + 0.16],
        [-0.1, 0.4],
    );
    prism(
        s,
        WHITE,
        f,
        &[
            [u - wide - 0.1, head + 0.15],
            [u + wide + 0.1, head + 0.15],
            [u, head + 0.52],
        ],
        [-0.1, 0.34],
    );
}

/// A square window or door of the lowest floor under a white lintel.
pub fn low(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    for way in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [u + way * (half + 0.05) - 0.05, u + way * (half + 0.05) + 0.05],
            [foot, top + 0.1],
            [-0.01, 0.05],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.24, u + half + 0.24],
        [top + 0.1, top + 0.38],
        [0.0, 0.1],
    );
    for v in [0.25, 0.5, 0.75].map(|t| foot + (top - foot) * t) {
        slab(s, BAR, f, [u - half, u + half], [v - 0.02, v + 0.02], [0.05, 0.085]);
    }
    slab(s, BAR, f, [u - 0.02, u + 0.02], [foot, top], [0.05, 0.08]);
}

/// A balcony on brackets, whose floor is at `v`.
fn balcony(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], v: f32) {
    slab(s, WHITE, f, [u0, u1], [v - 0.28, v], [-0.05, 0.85]);
    balustrade(s, f.moved(0.0, 0.0, 0.7), [u0 + 0.15, u1 - 0.15], v, true);
    for u in [u0 + 0.08, u1 - 0.08] {
        slab(s, WHITE, f, [u - 0.07, u + 0.07], [v, v + 0.8], [0.0, 0.56]);
    }
    for u in [u0 + 0.3, u1 - 0.3] {
        bracket(s, f, u, [v - 1.15, v - 0.28], 0.7);
    }
}

/// A round vent with an iron flower in it.
fn vent(s: &mut Scene, f: Face, u: f32, v: f32, r: f32) {
    // Those of the attic are its windows.
    let behind = v < 30.0;
    ring(s, WHITE, f, [u, v], r * 0.68, r, [0.0, 0.12]);
    if behind {
        disc(s, C(0x8f8a80), f, [u, v], r * 0.68, 0.03);
    }
    ring(s, WHITE, f, [u, v], r * 0.2, r * 0.32, [0.03, 0.06]);
    for (a, b) in [([-1.0, 0.0], [1.0, 0.0]), ([0.0, -1.0], [0.0, 1.0])] {
        let at = |p: [f32; 2]| [u + p[0] * r * 0.66, v + p[1] * r * 0.66];
        bar(s, WHITE, f, at(a), at(b), 0.04, [0.03, 0.05]);
    }
}

/// A white belt round a part.
fn belt(s: &mut Scene, part: [f32; 4], v: [f32; 2], out: f32) {
    rim(s, WHITE, part, out, v);
}

pub fn draw(s: &mut Scene) {
    for (i, part) in [MAIN, WEST, MID, EAST, GLAZED].into_iter().enumerate() {
        belt(s, part, [BELT - 0.28, BELT], 0.07 + i as f32 * 0.004);
    }
    belt(s, MAIN, [32.5, 32.95], 0.1);
    for part in [WEST, EAST] {
        belt(s, part, [27.6, 27.95], 0.08);
    }
    belt(s, MAIN, [27.32, 27.62], 0.06);

    // The front, over the porch and behind it.
    let (f, half) = side(MAIN, Vec3::NEG_Z);
    for u in [-6.65, -3.45, 3.45, 6.65] {
        crowned(s, f, u, 0.5, [27.75, 31.2]);
        window(s, f, u, 0.55, [23.05, 26.0]);
    }
    for u in [-6.65, -3.45, 0.0, 3.45, 6.65] {
        vent(s, f, u, 33.5, 0.5);
    }
    middle(s, f);

    for out in [Vec3::NEG_X, Vec3::X] {
        let (f, _) = side(MAIN, out);
        for u in [-5.1, -1.2, 1.2, 5.1] {
            window(s, f, u, 0.45, [28.0, 31.3]);
            // On the west the bay stands before the two windows in the middle.
            if out == Vec3::X || u.abs() > 3.0 {
                window(s, f, u, 0.45, [23.1, 26.1]);
                low(s, f, u, 0.45, [19.6, 21.7]);
            }
            vent(s, f, u, 33.5, 0.48);
        }
        for v in [27.7, 22.95] {
            for span in [[-5.95, -4.25], [-2.1, 2.1], [4.25, 5.95]] {
                if out == Vec3::NEG_X && span[0] == -2.1 {
                    continue;
                }
                balcony(s, f, span, v);
            }
        }
    }
    let (f, _) = side(MAIN, Vec3::Z);
    for u in [-half + 1.5, half - 1.5] {
        vent(s, f, u, 33.5, 0.48);
    }

    // The wings.
    for (part, middle) in [(WEST, -579.3), (EAST, -555.0)] {
        let (f, _) = side(part, Vec3::NEG_Z);
        for x in [middle - 1.6, middle + 1.6] {
            let u = (x - f.at.x) * f.right.x;
            crowned(s, f, u, 0.52, [23.0, 26.3]);
            balustrade(s, f.moved(0.0, 0.0, 0.22), [u - 0.5, u + 0.5], 22.95, false);
            // On the east a door stands beside the window nearer to the main part.
            low(
                s,
                f,
                if x == -556.6 { (-555.9 - f.at.x) * f.right.x } else { u },
                0.45,
                [19.6, 21.7],
            );
            vent(s, f, u, 28.27, 0.28);
        }
    }
    back(s);
    for (at, r, way) in BAYS {
        bay(s, at, r, way);
    }
    glazed(s);
}

/// The window over the door: three lights under a curved gable.
fn middle(s: &mut Scene, f: Face) {
    let (foot, head) = (27.75, 31.55);
    let side = |u: f32| Gap::new(u, 0.2, [foot, 30.4], 0.0);
    brickwork(
        s,
        WHITE,
        f.moved(0.0, 0.0, 0.08),
        [-1.6, 1.6],
        [foot, head],
        0.18,
        &[side(-1.14), Gap::new(0.0, 0.62, [foot, 31.0], 0.62), side(1.14)],
    );
    let f = f.moved(0.0, 0.0, 0.03);
    band(
        s,
        WHITE,
        f,
        &arched(0.0, 0.62, [foot, 31.0]),
        &arched(0.0, 0.8, [foot, 31.18]),
        [-0.2, 0.14],
    );
    bars(s, f, 0.0, 0.62, [foot, 31.0]);
    for way in [-1.0, 1.0] {
        for u in [0.88, 1.45] {
            slab(
                s,
                WHITE,
                f,
                [way * u - 0.08, way * u + 0.08],
                [foot, 30.75],
                [0.0, 0.15],
            );
        }
        bracket(s, f, way * 1.46, [head - 0.75, head], 0.32);
    }
    slab(s, WHITE, f, [-1.78, 1.78], [head, head + 0.16], [-0.1, 0.42]);
    let rise = |half: f32, high: f32| arch(0.0, half, head + 0.15, high, 7);
    prism(s, WHITE, f, &rise(1.6, 0.5), [-0.1, 0.18]);
    band(s, WHITE, f, &rise(1.5, 0.45), &rise(1.76, 0.64), [-0.1, 0.4]);
    ring(s, C(0xd9d4c6), f, [0.0, head + 0.36], 0.1, 0.17, [0.18, 0.24]);
}

fn back(s: &mut Scene) {
    let (f, _) = side(MID, Vec3::Z);
    // The plans show two rows of windows here: the tall one of the stair is over that of the passage, and beside it are the little back room,
    // the linen closet and the nanny's half round one.
    let u = |x: f32| (x - f.at.x) * f.right.x;
    window(s, f, u(-565.05), 0.95, [26.1, 30.9]);
    for (x, y) in [
        (-565.05, [23.4, 24.9]),
        (-568.75, [23.4, 24.9]),
        (-568.75, [26.3, 27.9]),
    ] {
        low(s, f, u(x), 0.5, y);
    }
    low(s, f, u(-568.75), 0.5, [19.4, 21.4]);
    let half = |r: f32| -> Vec<[f32; 2]> {
        (0..=12)
            .map(|i| PI * i as f32 / 12.0)
            .map(|a| [u(-569.3) + r * a.cos(), 28.98 + r * a.sin()])
            .collect()
    };
    band(s, WHITE, f, &half(0.93), &half(1.32), [-0.4, 0.13]);
    for a in [0.8_f32, PI / 2.0, PI - 0.8] {
        bar(
            s,
            BAR,
            f,
            [u(-569.3), 28.98],
            [u(-569.3) + 0.92 * a.cos(), 28.98 + 0.92 * a.sin()],
            0.05,
            [0.05, 0.085],
        );
    }
    // The frame of the visitors' door.
    for x in [-565.9, -564.2] {
        slab(s, WHITE, f, [u(x) - 0.07, u(x) + 0.07], [18.3, 20.95], [-0.01, 0.06]);
    }
    slab(
        s,
        WHITE,
        f,
        [u(-565.05) - 1.05, u(-565.05) + 1.05],
        [20.95, 21.2],
        [-0.01, 0.1],
    );
    let (f, _) = side(MID, Vec3::NEG_X);
    window(s, f, (69.9 - f.at.z) * f.right.z, 0.42, [29.6, 32.0]);
    let (f, _) = side(WEST, Vec3::Z);
    for x in [-580.7, -576.4] {
        let u = (x - f.at.x) * f.right.x;
        window(s, f, u, 0.5, [23.1, 26.4]);
        balcony(s, f, [u - 0.95, u + 0.95], 22.95);
        low(s, f, u, 0.5, [19.6, 21.6]);
        vent(s, f, u, 28.27, 0.28);
    }
}

/// A round balcony on brackets about `at`, which looks to `way` radians round from the x axis.
fn curved_balcony(s: &mut Scene, at: [f32; 2], r: f32, way: f32) {
    half_round(
        s,
        WHITE,
        at,
        way,
        &[
            (BELT - 0.2, 1.9),
            (BELT - 0.2, r - 0.15),
            (BELT + 0.1, r),
            (BELT + 0.35, r),
            (BELT + 0.36, 1.9),
        ],
        12,
    );
    for (f, half) in curve(at, r - 0.16, way - FRAC_PI_2, way + FRAC_PI_2, 12) {
        balustrade(s, f, [-half, half], BELT + 0.35, false);
    }
    for turn in [-0.9, -0.3, 0.3, 0.9] {
        let out = Vec3::new((way + turn).cos(), 0.0, (way + turn).sin());
        let f = Face::new(Vec3::new(at[0], 0.0, at[1]) + out * (r - 1.0), out);
        bracket(s, f, 0.0, [BELT - 1.0, BELT - 0.19], 0.75);
    }
}

/// The round end of a wing.
fn bay(s: &mut Scene, at: [f32; 2], r: f32, way: f32) {
    half_round(
        s,
        WHITE,
        at,
        way,
        &[
            (BELT - 0.27, 1.9),
            (BELT - 0.27, r + 0.06),
            (BELT - 0.03, r + 0.06),
            (BELT - 0.03, 1.9),
        ],
        12,
    );
    curved_balcony(s, at, 3.15, way);
    let f = Face::new(
        Vec3::new(at[0], 0.0, at[1]),
        if way == 0.0 { Vec3::X } else { Vec3::NEG_X },
    );
    for u in [-3.3, 3.3] {
        vent(s, f, u, 28.27, 0.28);
    }
    let f = f.moved(0.0, 0.0, r);
    brickwork(
        s,
        WHITE,
        f.moved(0.0, 0.0, 0.02),
        [-1.32, 1.32],
        [22.96, 26.95],
        0.24,
        &[Gap::new(0.0, 0.92, [22.96, 26.5], 0.92)],
    );
    band(
        s,
        WHITE,
        f,
        &arched(0.0, 0.92, [22.96, 26.5]),
        &arched(0.0, 1.2, [22.96, 26.78]),
        [-0.3, 0.12],
    );
    bars(s, f, 0.0, 0.95, [22.9, 26.5]);
    for u in [-0.48, 0.48] {
        slab(s, BAR, f, [u - 0.02, u + 0.02], [22.9, 26.2], [0.05, 0.085]);
    }
    for way in [-1.0, 1.0] {
        bracket(s, f, way * 1.22, [26.0, 26.95], 0.32);
    }
    // The hood and the cornice follow the curve.
    half_round(
        s,
        WHITE,
        at,
        way,
        &[
            (27.45, 1.9),
            (27.45, r + 0.02),
            (27.55, r + 0.12),
            (27.8, r + 0.12),
            (28.0, r + 0.45),
            (28.25, r + 0.5),
            (28.4, r + 0.5),
            (28.5, r + 0.2),
            (28.6, 0.02),
        ],
        12,
    );
    slab(s, WHITE, f, [-1.5, 1.5], [26.95, 27.15], [-0.6, 0.38]);
    slab(s, WHITE, f, [-1.42, 1.42], [27.15, 27.27], [-0.6, 0.28]);
    low(s, f.moved(0.0, 0.0, 0.0), 0.0, 0.5, [19.5, 21.3]);
}

/// The glazed porch behind the dining room, over a floor of brick.
fn glazed(s: &mut Scene) {
    for out in [Vec3::X, Vec3::Z] {
        let (f, half) = side(GLAZED, out);
        slab(s, WHITE, f, [-half, half], [BELT, 23.49], [-0.01, 0.05]);
        slab(s, WHITE, f, [-half, half], [25.44, 25.75], [-0.01, 0.05]);
        let count = if out == Vec3::X { 2 } else { 3 };
        let step = 2.0 * half / count as f32;
        for i in 0..count {
            let (u0, u1) = (-half + i as f32 * step + 0.18, -half + (i + 1) as f32 * step - 0.18);
            for k in 1..3 {
                let u = u0 + (u1 - u0) * k as f32 / 3.0;
                slab(s, WHITE, f, [u - 0.04, u + 0.04], [23.5, 25.45], [0.05, 0.1]);
            }
            slab(s, WHITE, f, [u0, u1], [24.42, 24.5], [0.05, 0.1]);
            balustrade(s, f.moved(0.0, 0.0, 0.1), [u0, u1], BELT + 0.02, false);
            window(s, f, (u0 + u1) / 2.0, 0.4, [18.96, 21.4]);
        }
        for i in 0..=count {
            let u = (-half + i as f32 * step).clamp(-half + 0.18, half - 0.18);
            slab(s, WHITE, f, [u - 0.18, u + 0.18], [BELT, 25.8], [0.0, 0.16]);
        }
    }
}
