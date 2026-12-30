//! The front: the engine's door, the great window, the gable, and the tower with its round iron opening.

use super::*;

const MIDDLE: f32 = 0.2;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(HOUSE[1]);
    let line = [TOWER[2], HOUSE[2]];
    engine_door(s, f);
    corbels(s, f, line, BAND);
    slab(s, BRICK, f, line, [FOOT, 3.65], [0.0, 0.07]);
    round_window(s, f, [MIDDLE, 0.96], [8.45, 10.25], 4);
    band(
        s,
        BRICK,
        f,
        &arch(MIDDLE, 1.07, 10.25, 1.07, 16),
        &arch(MIDDLE, 1.24, 10.25, 1.24, 16),
        [0.0, 0.07],
    );
    slab(
        s,
        BRICK,
        f,
        [MIDDLE - 0.12, MIDDLE + 0.12],
        [11.36, 11.75],
        [0.07, 0.12],
    );
    blind_arch(s, f, [2.68, 0.6], [BAND[1], 10.45]);
    sides::gable(s, f, [TOWER[2], HOUSE[2]], 1.0);
    tower(s);
}

/// Two leaves of boards under a round head, in a painted frame with a fan of bricks over it.
fn engine_door(s: &mut Scene, f: Face) {
    let (foot, spring, half, outer) = (3.2, 5.55, 0.97, 1.32);
    let shape: Vec<_> = arch(MIDDLE, half, spring, half, 18)
        .into_iter()
        .chain([[MIDDLE + half, foot], [MIDDLE - half, foot]])
        .collect();
    poly(s, DOOR, f, &shape, 0.03);
    band(
        s,
        WHITE,
        f,
        &arch(MIDDLE, half, spring, half, 18),
        &arch(MIDDLE, outer, spring, outer, 18),
        [0.0, 0.1],
    );
    for u in [MIDDLE - outer, MIDDLE + half] {
        slab(s, WHITE, f, [u, u + outer - half], [foot, spring], [0.0, 0.1]);
    }
    slab(
        s,
        WHITE,
        f,
        [MIDDLE - 0.055, MIDDLE + 0.055],
        [foot, spring + half - 0.01],
        [0.03, 0.09],
    );
    slab(
        s,
        WHITE,
        f,
        [MIDDLE - half, MIDDLE + half],
        [spring - 0.03, spring + 0.03],
        [0.03, 0.08],
    );
    for i in 0..10 {
        let u = MIDDLE - half + 0.11 + i as f32 * (half * 2.0 - 0.22) / 9.0;
        slab(
            s,
            C(0x18231d),
            f,
            [u - 0.008, u + 0.008],
            [foot + 0.1, spring - 0.1],
            [0.03, 0.035],
        );
    }
    for u in [MIDDLE - 0.51, MIDDLE + 0.51] {
        slab(s, DOOR, f, [u - 0.42, u + 0.42], [4.05, 4.2], [0.03, 0.06]);
        slab(
            s,
            C(0x8d8a80),
            f,
            [
                u + (MIDDLE - u).signum() * 0.36 - 0.025,
                u + (MIDDLE - u).signum() * 0.36 + 0.025,
            ],
            [4.25, 4.5],
            [0.04, 0.09],
        );
    }
    // Every other brick of the fan stands a little further out.
    for i in 0..19 {
        let (a, b) = (i as f32 / 19.0, (i + 1) as f32 / 19.0);
        let at = |t: f32, r: f32| {
            [
                MIDDLE - r * (t * std::f32::consts::PI).cos(),
                spring + r * (t * std::f32::consts::PI).sin(),
            ]
        };
        let long = if i % 2 == 0 { 0.42 } else { 0.32 };
        prism(
            s,
            BRICK,
            f,
            &[at(a, outer), at(b, outer), at(b, outer + long), at(a, outer + long)],
            [0.0, if i % 2 == 0 { 0.06 } else { 0.035 }],
        );
    }
}

fn tower(s: &mut Scene) {
    let [u0, v0, u1, v1] = TOWER;
    let faces = [
        (SITE.facing(v0), [u0, u1]),
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, HOUSE[1]]),
        (SITE.behind(v1), [-u1, -u0]),
    ];
    for (i, (f, line)) in faces.into_iter().enumerate() {
        let whole = i != 3 && i != 2;
        if i != 3 {
            slab(s, BRICK, f, line, [FOOT, 3.65], [0.0, 0.07]);
            corbels(s, f, line, BAND);
        }
        if whole {
            let middle = (line[0] + line[1]) / 2.0;
            blind_arch(s, f, [middle, 0.68], [BAND[1], 13.85]);
            opening(s, f, [middle, 13.8]);
            for (y, half) in [([4.1, 6.3], 0.68), ([8.6, 10.8], 0.3)] {
                slab(s, RECESS, f, [middle - half, middle + half], y, [0.022, 0.04]);
            }
        }
    }
    // Over the roof of the house the tower is free on every side.
    for (f, line) in [
        (SITE.facing(v0), [u0, u1]),
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, v1]),
        (SITE.behind(v1), [-u1, -u0]),
    ] {
        corbels(s, f, line, [14.65, 15.1]);
    }
    for (more, y) in [(0.16, [15.1, 15.25]), (0.22, [15.25, 15.45])] {
        SITE.cuboid(s, BRICK, [u0 - more, u1 + more], y, [v0 - more, v1 + more]);
    }
    SITE.level(
        s,
        C(0xcfcabd),
        &[
            [u0 + 0.1, v0 + 0.1],
            [u1 - 0.1, v0 + 0.1],
            [u1 - 0.1, v1 - 0.1],
            [u0 + 0.1, v1 - 0.1],
        ],
        15.46,
        true,
    );
}

/// A round hole behind a flower of wrought iron.
fn opening(s: &mut Scene, f: Face, [u, y]: [f32; 2]) {
    disc(s, C(0x0e0f10), f, [u, y], 0.34, 0.04);
    ring(s, BRICK, f, [u, y], 0.34, 0.45, [0.022, 0.07]);
    let iron = C(0x3b3d3e);
    ring(s, iron, f, [u, y], 0.07, 0.1, [0.04, 0.06]);
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.0;
        let at = |r: f32, a: f32| [u + r * a.cos(), y + r * a.sin()];
        for way in [-0.2, 0.2] {
            bar(s, iron, f, at(0.1, a), at(0.24, a + way), 0.014, [0.04, 0.06]);
            bar(s, iron, f, at(0.24, a + way), at(0.33, a), 0.014, [0.04, 0.06]);
        }
    }
}
