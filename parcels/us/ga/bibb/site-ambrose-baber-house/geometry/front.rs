//! The walls: the front with its porch, and the plainer sides.

use super::*;

const BAYS: [f32; 5] = [MIDDLE - 6.45, MIDDLE - 3.4, MIDDLE, MIDDLE + 3.4, MIDDLE + 6.45];
const ABOVE: [f32; 2] = [5.75, 7.75];
const BELOW: [f32; 2] = [1.1, 3.3];
const CELLAR: [f32; 2] = [-1.62, -0.55];
const COLUMNS: [f32; 2] = [1.5, 2.08];
/// The foot of the beam over the columns, and its top.
const BEAM: [f32; 2] = [2.7, 3.45];

/// A wall over a thin belt, with an iron star or two that ties it to the floor behind.
fn belt(s: &mut Scene, f: Face, u: [f32; 2]) {
    slab(s, FAINT, f, u, [0.42, 0.5], [0.0, 0.04]);
}

fn tie(s: &mut Scene, f: Face, [u, v]: [f32; 2]) {
    slab(s, WHITE, f, [u - 0.09, u + 0.09], [v - 0.12, v + 0.12], [0.0, 0.03]);
    disc(s, C(0x5a5652), f, [u, v], 0.035, 0.04);
}

pub fn draw(s: &mut Scene) {
    for (i, u) in BAYS.into_iter().enumerate() {
        let f = south(if (1..4).contains(&i) { FORWARD } else { FRONT });
        window(s, f, u, ABOVE, true);
        if i != 2 {
            window(s, f, u, BELOW, true);
            window(s, f, u, CELLAR, false);
            tie(s, f, [u, 4.95]);
            tie(s, f, [u, 0.05]);
        }
    }
    belt(s, south(FRONT), [WEST, MIDDLE - BAY]);
    belt(s, south(FRONT), [MIDDLE + BAY, EAST]);
    belt(s, south(FORWARD), [MIDDLE - BAY, MIDDLE - 2.5]);
    belt(s, south(FORWARD), [MIDDLE + 2.5, MIDDLE + BAY]);
    // The pipe that comes down beside the bay.
    slab(
        s,
        C(0x7d7a78),
        south(FRONT),
        [MIDDLE + BAY + 0.02, MIDDLE + BAY + 0.12],
        [FOOT, EAVES - 0.7],
        [0.0, 0.1],
    );
    door(s, south(FORWARD), MIDDLE, 0.98);
    porch(s);
    wing(s);
    sides(s);
}

/// Double doors with panes, under a fan of glass.
fn door(s: &mut Scene, f: Face, u: f32, half: f32) {
    let spring = 2.12;
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.14, u + half + 0.14],
        [SILL, spring + 0.05],
        [0.0, 0.05],
    );
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.18, u + half + 0.18],
        [1.72, spring],
        [0.0, 0.08],
    );
    let rise = half * 0.92;
    let line = |r: f32| -> Vec<[f32; 2]> { arch(u, half * r, spring, rise * r, 14) };
    poly(s, M(Mat::Glass), f, &line(1.0), 0.03);
    band(s, WHITE, f, &line(0.96), &line(1.16), [0.0, 0.08]);
    band(s, WHITE, f, &line(0.36), &line(0.42), [0.03, 0.055]);
    for i in 1..8 {
        let a = std::f32::consts::PI * i as f32 / 8.0;
        bar(
            s,
            WHITE,
            f,
            [u + half * 0.4 * a.cos(), spring + rise * 0.4 * a.sin()],
            [u + half * 0.97 * a.cos(), spring + rise * 0.97 * a.sin()],
            0.025,
            [0.03, 0.055],
        );
    }
    for way in [-1.0, 1.0] {
        let at = u + way * half / 2.0;
        let wide = half / 2.0 - 0.02;
        slab(s, C(0xf1eee6), f, [at - wide, at + wide], [SILL, 1.68], [0.05, 0.065]);
        let pane = wide - 0.1;
        panel(s, M(Mat::Glass), f, [at - pane, at + pane], [-0.45, 1.55], 0.07);
        for i in 1..5 {
            let v = -0.45 + i as f32 * 0.4;
            slab(
                s,
                WHITE,
                f,
                [at - pane, at + pane],
                [v - 0.012, v + 0.012],
                [0.07, 0.08],
            );
        }
        slab(s, WHITE, f, [at - 0.012, at + 0.012], [-0.45, 1.55], [0.07, 0.08]);
    }
}

fn porch(s: &mut Scene) {
    let line = PORCH - 0.3;
    for way in [-1.0, 1.0] {
        for u in COLUMNS {
            let at = [MIDDLE + way * u, line];
            cube(
                s,
                WHITE,
                [at[0] - 0.19, at[0] + 0.19],
                [SILL, SILL + 0.09],
                [line - 0.19, line + 0.19],
            );
            lathe(
                s,
                WHITE,
                at,
                &[
                    (SILL + 0.09, 0.18),
                    (SILL + 0.2, 0.18),
                    (SILL + 0.22, 0.145),
                    (1.0, 0.14),
                    (BEAM[0] - 0.2, 0.115),
                    (BEAM[0] - 0.18, 0.15),
                    (BEAM[0] - 0.08, 0.18),
                ],
                14,
                0.0,
            );
            cube(
                s,
                WHITE,
                [at[0] - 0.19, at[0] + 0.19],
                [BEAM[0] - 0.08, BEAM[0]],
                [line - 0.19, line + 0.19],
            );
        }
        // Flat pillars on the wall behind them, and the beam from there to the columns.
        slab(
            s,
            WHITE,
            south(FORWARD),
            [MIDDLE + way * 1.79 - 0.4, MIDDLE + way * 1.79 + 0.4],
            [SILL, BEAM[0]],
            [0.0, 0.08],
        );
        cube(
            s,
            WHITE,
            [MIDDLE + way * 1.79 - 0.52, MIDDLE + way * 1.79 + 0.52],
            [BEAM[0], BEAM[1] - 0.16],
            [FORWARD, PORCH - 0.08],
        );
        cube(
            s,
            WHITE,
            [MIDDLE + way * 1.79 - 0.62, MIDDLE + way * 1.79 + 0.62],
            [BEAM[1] - 0.16, BEAM[1]],
            [FORWARD, PORCH + 0.02],
        );
    }
    // The gable is open below, with a curved ceiling.
    let f = south(PORCH);
    let (half, peak) = (2.62, 4.55);
    let low = BEAM[1];
    let top = |u: f32| peak - (peak - low) * u.abs() / half;
    let foot = |u: f32| {
        if u.abs() < 1.2 {
            low + 0.5 * (1.0 - (u / 1.2).powi(2))
        } else {
            low
        }
    };
    let count = 20;
    for i in 0..count {
        let at = |i: usize| -half + 0.25 + (half * 2.0 - 0.5) * i as f32 / count as f32;
        let (a, b) = (at(i), at(i + 1));
        prism(
            s,
            WHITE,
            f,
            &[
                [MIDDLE + a, foot(a)],
                [MIDDLE + b, foot(b)],
                [MIDDLE + b, top(b) - 0.04],
                [MIDDLE + a, top(a) - 0.04],
            ],
            [FORWARD - PORCH, -0.1],
        );
    }
    for way in [-1.0, 1.0] {
        let end = [MIDDLE + way * (half + 0.05), low - 0.02];
        bar(s, WHITE, f, end, [MIDDLE, peak - 0.02], 0.16, [FORWARD - PORCH, 0.08]);
        bar(
            s,
            C(0xbcb9b0),
            f,
            [end[0], end[1] + 0.12],
            [MIDDLE, peak + 0.1],
            0.05,
            [FORWARD - PORCH, 0.14],
        );
        for i in 1..16 {
            let u = way * half * i as f32 / 16.5;
            slab(
                s,
                WHITE,
                f,
                [MIDDLE + u - 0.04, MIDDLE + u + 0.04],
                [top(u) - 0.22, top(u) - 0.12],
                [-0.1, 0.0],
            );
        }
    }
}

fn wing(s: &mut Scene) {
    let f = south(WING[3]);
    for u in [46.8, 49.2, 54.1, 56.5] {
        window(s, f, u, [0.95, 3.1], false);
        window(s, f, u, CELLAR, false);
    }
    belt(s, f, [WING[0], WING_DOOR - 1.2]);
    belt(s, f, [WING_DOOR + 1.2, WING[2]]);
    door(s, f, WING_DOOR, 0.7);
    for way in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [WING_DOOR + way * 1.02 - 0.12, WING_DOOR + way * 1.02 + 0.12],
            [SILL, 2.45],
            [0.0, 0.08],
        );
        slab(
            s,
            WHITE,
            f,
            [WING_DOOR + way * 1.02 - 0.17, WING_DOOR + way * 1.02 + 0.17],
            [2.45, 2.65],
            [0.0, 0.2],
        );
        bar(
            s,
            WHITE,
            f,
            [WING_DOOR + way * 1.3, 2.66],
            [WING_DOOR, 3.3],
            0.13,
            [0.0, 0.3],
        );
    }
    let end = west(WING[0]);
    for z in [-236.6, -233.0, -229.4] {
        window(s, end, z, [0.95, 3.1], false);
        window(s, end, z, CELLAR, false);
    }
    for x in [47.4, 50.8, 54.2] {
        window(s, north(WING[1]), -x, [0.95, 3.1], false);
    }
}

fn sides(s: &mut Scene) {
    let f = east(EAST);
    for z in [-229.6, -233.2, -236.8] {
        window(s, f, -z, ABOVE, false);
        window(s, f, -z, BELOW, false);
        window(s, f, -z, CELLAR, false);
    }
    belt(s, f, [-FRONT, -BACK]);
    let high = west(WEST);
    for z in [-229.6, -236.8] {
        window(s, high, z, [6.0, 7.75], false);
    }
    // The wing behind has a row of windows on each floor.
    let f = east(REAR[2]);
    for i in 0..6 {
        let u = 241.4 + i as f32 * 2.7;
        window(s, f, u, [4.3, 6.2], false);
        window(s, f, u, [0.9, 2.9], false);
    }
    let f = west(REAR[0]);
    for z in [-254.6, -252.2, -245.6] {
        window(s, f, z, [4.3, 6.2], false);
        window(s, f, z, [0.9, 2.9], false);
    }
    let f = north(-260.4);
    for x in [63.6, 73.0] {
        window(s, f, -x, [0.6, 2.5], false);
    }
    slab(s, WHITE, f, [-69.2, -67.8], [FOOT, -0.6], [0.0, 0.06]);
    slab(s, SHUTTER, f, [-69.1, -67.9], [FOOT, -0.7], [0.06, 0.075]);
}
