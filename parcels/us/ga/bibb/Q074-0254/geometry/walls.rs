//! The brick walls with their bands and corners of stone, windows under low arches, and the bracketed eaves.

use super::*;

const UP: [f32; 2] = [40.3, 42.2];
const DOWN: [f32; 2] = [36.1, 38.2];
/// How far an arch rises.
const RISE: f32 = 0.26;

/// A window of two sashes under a low arch, between shutters.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, spring]: [f32; 2], shutters: bool) {
    let shape = |r: f32, low: f32| {
        let mut line = arch(u, r, spring, RISE * r / half, 5);
        line.extend([[u + r, low], [u - r, low]]);
        line
    };
    prism(s, CREAM, f, &shape(half, foot), [0.0, 0.05]);
    poly(s, M(Mat::Glass), f, &shape(half - 0.07, foot + 0.07), 0.056);
    let middle = (foot + spring) / 2.0 + 0.08;
    slab(
        s,
        CREAM,
        f,
        [u - half + 0.05, u + half - 0.05],
        [middle - 0.03, middle + 0.03],
        [0.05, 0.075],
    );
    slab(
        s,
        CREAM,
        f,
        [u - 0.014, u + 0.014],
        [foot + 0.07, spring + RISE * 0.8],
        [0.05, 0.066],
    );
    slab(
        s,
        STONE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot - 0.13, foot],
        [0.0, 0.1],
    );
    hood(s, f, u, half, spring);
    if shutters {
        for way in [-1.0, 1.0] {
            let middle = u + way * (half * 1.5 + 0.04);
            slab(
                s,
                SHUTTER,
                f,
                [middle - half / 2.0, middle + half / 2.0],
                [foot, spring + 0.05],
                [0.0, 0.07],
            );
            for v in [[foot + 0.1, foot + 0.9], [foot + 1.0, spring - 0.06]] {
                slab(
                    s,
                    C(0x1d2723),
                    f,
                    [middle - half / 2.0 + 0.06, middle + half / 2.0 - 0.06],
                    v,
                    [0.07, 0.077],
                );
            }
        }
    }
}

/// The band of stone goes up over the arch, with a block in the middle.
fn hood(s: &mut Scene, f: Face, u: f32, half: f32, spring: f32) {
    let line = |r: f32, y: f32| arch(u, r, spring + y, RISE, 5);
    band(
        s,
        STONE,
        f,
        &line(half + 0.01, 0.02),
        &line(half + 0.17, 0.19),
        [0.0, 0.065],
    );
    slab(
        s,
        STONE,
        f,
        [u - 0.09, u + 0.09],
        [spring + RISE - 0.02, spring + RISE + 0.27],
        [0.0, 0.09],
    );
}

pub fn draw(s: &mut Scene) {
    // The foot of the walls, a band at each floor and at the head of the windows, and one of paint under the brackets.
    for (paint, y, far) in [
        (STONE, [35.3, 35.5], 0.05),
        (STONE, [38.2, 38.38], 0.035),
        (STONE, [39.45, 39.6], 0.035),
        (STONE, [42.2, 42.38], 0.035),
        (CREAM, [43.4, 43.55], 0.06),
    ] {
        run(s, paint, &OUTLINE, [0.0, far], y);
    }
    corners(s);
    eaves(s);
    for storey in [UP, DOWN] {
        window(s, facing(7.0), -5.6, 0.42, storey, true);
        window(s, left(-4.2), -4.55, 0.42, storey, true);
        window(s, facing(2.1), -2.5, 0.45, storey, true);
        for (a, b, half) in [(5, 6, 0.36), (6, 7, 0.45), (7, 8, 0.45)] {
            window(s, between(OUTLINE[a], OUTLINE[b]).0, 0.0, half, storey, true);
        }
        window(s, facing(7.0), 8.4, 0.36, storey, false);
        for v in [8.9, 11.6] {
            window(s, right(9.3), v, 0.45, storey, true);
        }
    }
    window(s, facing(2.1), 0.5, 0.45, UP, true);
    window(s, right(7.4), 4.6, 0.42, UP, true);
    // The gable at the left has two narrow windows upstairs.
    for v in [9.75, 10.75] {
        window(s, left(-6.9), -v, 0.3, UP, false);
    }
    window(s, left(-6.9), -10.25, 0.45, DOWN, true);
    for u in [-3.2, 1.4, 7.0] {
        window(s, behind(13.5), -u, 0.42, UP, false);
    }
    door(s, facing(2.1), 0.5, 0.62);
    door(s, right(7.4), 5.65, 0.5);
    behind_the_house(s);
}

/// Two leaves with tall panes, and a light over them.
fn door(s: &mut Scene, f: Face, u: f32, half: f32) {
    let spring = 38.2;
    let mut line = arch(u, half + 0.08, spring, RISE, 5);
    line.extend([[u + half + 0.08, FLOOR], [u - half - 0.08, FLOOR]]);
    prism(s, CREAM, f, &line, [0.0, 0.04]);
    hood(s, f, u, half + 0.08, spring);
    slab(
        s,
        M(Mat::Glass),
        f,
        [u - half + 0.04, u + half - 0.04],
        [37.82, 38.2],
        [0.04, 0.047],
    );
    for way in [-1.0, 1.0] {
        let middle = u + way * half / 2.0;
        let r = half / 2.0 - 0.015;
        slab(
            s,
            C(0x4a3226),
            f,
            [middle - r, middle + r],
            [FLOOR + 0.02, 37.72],
            [0.04, 0.06],
        );
        slab(
            s,
            M(Mat::Glass),
            f,
            [middle - r + 0.08, middle + r - 0.08],
            [36.45, 37.55],
            [0.06, 0.066],
        );
        slab(
            s,
            C(0x38251c),
            f,
            [middle - r + 0.07, middle + r - 0.07],
            [35.75, 36.25],
            [0.06, 0.068],
        );
    }
    slab(s, M(Mat::Metal), f, [u + 0.03, u + 0.07], [36.5, 36.62], [0.06, 0.095]);
}

/// Blocks of stone at the corners, with brick between them.
fn corners(s: &mut Scene) {
    for i in 1..OUTLINE.len() {
        let (f, half) = between(OUTLINE[i - 1], OUTLINE[i]);
        if half < 0.5 {
            continue;
        }
        let turns = |j: usize| {
            let way = |k: usize| Vec2::from(OUTLINE[k]) - Vec2::from(OUTLINE[k - 1]);
            j > 0 && j + 1 < OUTLINE.len() && way(j).perp_dot(way(j + 1)) > 0.0
        };
        let wide = if half < 1.2 { 0.24 } else { 0.4 };
        for k in 0..13 {
            let y = 35.75 + k as f32 * 0.59;
            let y = [y, y + 0.26];
            if turns(i - 1) {
                slab(s, STONE, f, [-half - 0.03, -half + wide], y, [0.0, 0.03]);
            }
            if turns(i) {
                slab(s, STONE, f, [half - wide, half], y, [0.0, 0.03]);
            }
        }
    }
}

fn eaves(s: &mut Scene) {
    let front: Vec<_> = [[-7.3, 7.0]]
        .into_iter()
        .chain(OUTLINE[2..10].iter().copied())
        .chain([[9.7, 7.0]])
        .collect();
    let back = [[9.7, 13.5], [-7.3, 13.5]];
    for line in [&front[..], &back[..]] {
        run(s, CREAM, line, [0.0, 0.3], [44.06, 44.2]);
        run(s, CREAM, line, [0.0, 0.44], [44.2, EAVES]);
        for pair in line.windows(2) {
            let (f, half) = between(pair[0], pair[1]);
            if half < 0.5 {
                continue;
            }
            let count = ((half * 2.0 - 0.5) / 0.85).round().max(1.0) as usize;
            for i in 0..=count {
                let u = -half + 0.25 + (half * 2.0 - 0.5) * i as f32 / count as f32;
                slab(s, CREAM, f, [u - 0.06, u + 0.06], [43.62, 44.06], [0.0, 0.13]);
                slab(s, CREAM, f, [u - 0.06, u + 0.06], [43.86, 44.06], [0.13, 0.26]);
                if i < count && i % 2 == 0 {
                    let u = u + (half * 2.0 - 0.5) / count as f32 / 2.0;
                    slab(s, C(0x2b2421), f, [u - 0.2, u + 0.2], [43.68, 43.9], [0.0, 0.02]);
                }
            }
        }
    }
}

/// A plain window of the low parts.
fn plain(s: &mut Scene, f: Face, u: f32, [foot, top]: [f32; 2]) {
    slab(s, WHITE, f, [u - 0.5, u + 0.5], [foot, top], [0.0, 0.04]);
    let middle = (foot + top) / 2.0;
    for v in [[foot + 0.08, middle - 0.02], [middle + 0.02, top - 0.08]] {
        panel(s, M(Mat::Glass), f, [u - 0.42, u + 0.42], v, 0.045);
    }
    slab(s, STONE, f, [u - 0.58, u + 0.58], [foot - 0.1, foot], [0.0, 0.07]);
}

fn behind_the_house(s: &mut Scene) {
    let (first, cellar) = ([36.3, 38.4], [32.3, 33.9]);
    for v in [14.9, 17.1, 20.3, 22.7] {
        plain(s, left(-6.0), -v, first);
        plain(s, left(-6.0), -v, cellar);
    }
    for v in [15.0, 17.2] {
        plain(s, right(9.3), v, first);
        plain(s, right(9.3), v, cellar);
    }
    for u in [-4.4, -1.2] {
        plain(s, behind(24.2), -u, first);
        plain(s, behind(24.2), -u, cellar);
    }
    for u in [2.6, 7.6] {
        plain(s, behind(18.6), -u, first);
        plain(s, behind(18.6), -u, cellar);
    }
    let f = behind(18.6);
    slab(s, WHITE, f, [-5.7, -4.6], [FLOOR, 38.2], [0.0, 0.04]);
    slab(s, C(0x5b5148), f, [-5.6, -4.7], [FLOOR + 0.02, 38.1], [0.04, 0.06]);
    // Boards on the wooden parts.
    for (f, line, high) in [
        (behind(24.2), [-1.0, 6.0], 39.1),
        (left(-6.0), [-24.2, -18.6], 39.1),
        (behind(24.4), [-2.7, -1.0], 35.7),
        (right(2.7), [21.4, 24.4], 35.7),
    ] {
        let count = ((high - 30.4) / 0.3) as usize;
        for i in 0..count {
            let y = 30.4 + i as f32 * 0.3;
            slab(s, C(0xc4c1b8), f, line, [y - 0.015, y], [0.0, 0.012]);
        }
    }
}
