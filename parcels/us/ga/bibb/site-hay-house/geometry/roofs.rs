//! The cornices on brackets, the low copper roofs, the chimneys and the cupola.

use super::*;

/// A white cornice round a part: `out` is how far it reaches and `deep` its height.
fn cornice(s: &mut Scene, part: [f32; 4], eave: f32, out: f32, deep: f32) {
    let [x0, z0, x1, z1] = part;
    let mut ledge = |grow: f32, v: [f32; 2]| rim(s, WHITE, [x0, z0, x1, z1], grow, v);
    ledge(0.13, [eave - deep, eave - deep * 0.9]);
    ledge(0.05, [eave - deep * 0.9, eave - deep * 0.28]);
    ledge(out - 0.15, [eave - deep * 0.28, eave - deep * 0.14]);
    ledge(out, [eave - deep * 0.14, eave]);
    for way in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X] {
        let (f, half) = side(part, way);
        let count = (2.0 * half / 0.72).round() as usize;
        for i in 0..=count {
            bracket(
                s,
                f,
                -half + 2.0 * half * i as f32 / count as f32,
                [eave - deep * 0.78, eave - deep * 0.27],
                out - 0.22,
            );
        }
    }
}

/// A low roof from the eaves up to a flat place, `inset` in from the edge.
/// The same roof with a square hole in its flat top, `half` each way from `at`.
fn open_top(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [eave, top]: [f32; 2], inset: [f32; 2], at: Vec2, half: f32) {
    let ring =
        |a: Vec2, b: Vec2, y: f32| [[a.x, a.y], [b.x, a.y], [b.x, b.y], [a.x, b.y]].map(|[x, z]| Vec3::new(x, y, z));
    let (from, to, by) = (vec2(x0, z0), vec2(x1, z1), Vec2::from(inset));
    let rings = [
        ring(from, to, eave),
        ring(from + by, to - by, top),
        ring(at - half, at + half, top),
    ];
    for pair in rings.windows(2) {
        for i in 0..4 {
            let k = (i + 1) % 4;
            sheet3(
                s,
                COPPER,
                &[pair[0][i], pair[0][k], pair[1][k], pair[1][i]],
                Vec3::new(at.x, 300.0, at.y),
            );
        }
    }
}

fn low_roof(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [eave, top]: [f32; 2], inset: [f32; 2]) {
    let ring = |dx: f32, dz: f32, y: f32| {
        [
            [x0 + dx, z0 + dz],
            [x1 - dx, z0 + dz],
            [x1 - dx, z1 - dz],
            [x0 + dx, z1 - dz],
        ]
        .map(|[x, z]| Vec3::new(x, y, z))
    };
    let (low, high) = (ring(0.0, 0.0, eave), ring(inset[0], inset[1], top));
    let above = Vec3::new((x0 + x1) / 2.0, 300.0, (z0 + z1) / 2.0);
    for i in 0..4 {
        sheet3(
            s,
            COPPER,
            &[low[i], low[(i + 1) % 4], high[(i + 1) % 4], high[i]],
            above,
        );
    }
    sheet3(s, COPPER, &high, above);
}

fn grown([x0, z0, x1, z1]: [f32; 4], by: f32) -> [f32; 4] {
    [x0 - by, z0 - by, x1 + by, z1 + by]
}

/// The long skylight over a wing, with windows on its sides.
fn monitor(s: &mut Scene, part: [f32; 4]) {
    let [x0, z0, x1, z1] = part;
    let (low, high) = (WING_EAVE - 0.2, 31.75);
    cube(s, WHITE, [x0, x1], [low, high], [z0, z1]);
    cube(
        s,
        WHITE,
        [x0 - 0.7, x1 + 0.7],
        [high, high + 0.22],
        [z0 - 0.7, z1 + 0.7],
    );
    low_roof(s, grown(part, 0.7), [high + 0.23, high + 0.5], [1.5, 1.5]);
    for way in [Vec3::NEG_Z, Vec3::X, Vec3::Z, Vec3::NEG_X] {
        let (f, half) = side(part, way);
        let count = if half > 2.8 { 3 } else { 2 };
        let step = 2.0 * half / count as f32;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * step;
            slab(
                s,
                PANE,
                f,
                [u - step / 2.0 + 0.18, u + step / 2.0 - 0.18],
                [high - 1.0, high - 0.22],
                [-0.05, 0.02],
            );
            slab(
                s,
                WHITE,
                f,
                [u - 0.03, u + 0.03],
                [high - 1.0, high - 0.22],
                [0.0, 0.05],
            );
        }
    }
}

/// A tall stack with four clay pots in a row along z.
fn chimney(s: &mut Scene, [x, z]: [f32; 2]) {
    let dark = C(0x7a3f30);
    let mut stage = |wide: f32, long: f32, v: [f32; 2]| cube(s, dark, [x - wide, x + wide], v, [z - long, z + long]);
    stage(0.66, 1.08, [35.8, 36.9]);
    stage(0.74, 1.16, [36.9, 37.1]);
    stage(0.55, 0.95, [37.1, 38.95]);
    stage(0.64, 1.04, [38.95, 39.15]);
    stage(0.76, 1.18, [39.15, 39.55]);
    stage(0.6, 1.0, [39.55, 39.9]);
    for i in 0..4 {
        let at = [x, z + (i as f32 - 1.5) * 0.46];
        lathe(
            s,
            C(0xc4693f),
            at,
            &[(39.85, 0.21), (41.0, 0.17), (41.02, 0.23), (41.2, 0.23), (41.3, 0.16)],
            8,
            FRAC_PI_8,
        );
    }
}

pub fn draw(s: &mut Scene) {
    cornice(s, MAIN, MAIN_EAVE, 1.0, 1.5);
    // The lower ones end in the walls of the higher parts, and not in the rooms behind these.
    let mid = [MID[0], MID[1] + 0.42, MID[2], MID[3]];
    let west = [WEST[0], WEST[1] + 0.25, WEST[2] - 0.65, WEST[3]];
    let east = [EAST[0] + 0.65, EAST[1], EAST[2], EAST[3]];
    cornice(s, mid, MID_EAVE, 0.7, 1.0);
    cornice(s, west, WING_EAVE, 0.9, 0.95);
    cornice(s, east, WING_EAVE - 0.003, 0.9, 0.95);
    // The stairs go up to the cupola through this one.
    open_top(
        s,
        grown(MAIN, 1.0),
        [MAIN_EAVE + 0.01, 37.6],
        [6.9, 5.0],
        vec2((MAIN[0] + MAIN[2]) / 2.0, (MAIN[1] + MAIN[3]) / 2.0),
        2.35,
    );
    low_roof(s, grown(mid, 0.7), [MID_EAVE + 0.01, 34.4], [4.4, 4.6]);
    for wing in [west, east] {
        low_roof(s, grown(wing, 0.9), [WING_EAVE + 0.01, WING_EAVE + 0.45], [2.4, 2.4]);
    }
    let [x0, z0, x1, z1] = GLAZED;
    cube(s, WHITE, [x0 - 0.1, x1 + 0.1], [25.75, 26.45], [z0, z1 + 0.1]);
    cube(s, WHITE, [x0 - 0.45, x1 + 0.45], [26.45, GLAZED_EAVE], [z0, z1 + 0.45]);
    cube(
        s,
        C(0x4d5052),
        [x0 - 0.3, x1 + 0.3],
        [GLAZED_EAVE, GLAZED_EAVE + 0.05],
        [z0, z1 + 0.3],
    );

    monitor(s, [-581.2, 63.0, -573.4, 67.0]);
    monitor(s, [-560.9, 63.4, -553.3, 67.7]);
    for x in [-575.2, -559.2] {
        for z in [51.3, 57.5] {
            chimney(s, [x, z]);
        }
    }
    for x in [-577.0, -555.6] {
        cube(s, BRICK, [x - 0.4, x + 0.4], [WING_EAVE, 30.6], [68.1, 68.8]);
        lathe(
            s,
            C(0xd9cdb0),
            [x, 68.45],
            &[(30.6, 0.24), (31.75, 0.22), (31.77, 0.28), (31.95, 0.28)],
            8,
            FRAC_PI_8,
        );
    }
    cupola(s);
}

fn cupola(s: &mut Scene) {
    let at = [(MAIN[0] + MAIN[2]) / 2.0, (MAIN[1] + MAIN[3]) / 2.0];
    let r = |flat: f32| flat / FRAC_PI_8.cos();
    // Bands that are open in the middle, as the round stair goes up through them.
    let hoop = |s: &mut Scene, paint: Ink, steps: &[(f32, f32)]| {
        for w in steps.windows(2) {
            let ([y0, y1], [r0, r1]) = ([w[0].0, w[1].0], [r(w[0].1), r(w[1].1)]);
            for k in 0..8 {
                let [a, b] = [k, k + 1].map(|k| {
                    let a = FRAC_PI_8 + k as f32 * FRAC_PI_4;
                    Vec3::new(a.cos(), 0.0, a.sin())
                });
                let up = |way: Vec3, r: f32, y: f32| Vec3::new(at[0], y, at[1]) + way * r;
                let out = (a + b).normalize() * (y1 - y0) - Vec3::Y * (r1 - r0);
                let corners = [up(a, r0, y0), up(b, r0, y0), up(b, r1, y1), up(a, r1, y1)];
                sheet3(s, paint, &corners, corners[0] + out.normalize() * 90.0);
            }
        }
    };
    let ring = |s: &mut Scene, paint: Ink, steps: &[(f32, f32)]| {
        let steps: Vec<_> = steps.iter().map(|&(y, flat)| (y, r(flat))).collect();
        lathe(s, paint, at, &steps, 8, FRAC_PI_8);
    };
    hoop(
        s,
        WHITE,
        &[(36.6, 3.0), (37.9, 2.95), (37.95, 3.05), (38.1, 3.05), (38.15, 2.5)],
    );
    hoop(
        s,
        WHITE,
        &[(41.2, 2.1), (41.2, 2.35), (41.4, 2.6), (41.6, 2.6), (41.6, 1.46)],
    );
    hoop(s, WHITE, &[(42.95, 1.49), (42.95, 1.6), (43.05, 1.8), (43.2, 1.8)]);
    ring(
        s,
        COPPER,
        &[(43.2, 1.72), (43.6, 1.45), (43.95, 1.0), (44.15, 0.5), (44.22, 0.02)],
    );
    let corner = |i: usize, flat: f32| {
        let a = FRAC_PI_8 + i as f32 * FRAC_PI_4;
        Vec3::new(a.cos(), 0.0, a.sin()) * r(flat)
    };
    for (i, (f, half)) in curve(at, r(2.4), -FRAC_PI_8, -FRAC_PI_8 + FRAC_PI_2 * 4.0, 8).enumerate() {
        if i % 2 == 0 {
            // As the other windows of the house, but not so deep: there is a room behind.
            let (half, hole) = (0.42, [38.6, 40.55]);
            band(
                s,
                WHITE,
                f,
                &walls::arched(0.0, half, hole),
                &walls::arched(0.0, half + 0.3, [hole[0], hole[1] + 0.3]),
                [-0.2, 0.13],
            );
            slab(s, WHITE, f, [-0.14, 0.14], [hole[1] - 0.02, hole[1] + 0.45], [0.0, 0.2]);
            walls::bars(s, f, 0.0, half, hole);
        } else {
            // An upright oval.
            let oval = |more: f32| -> Vec<[f32; 2]> {
                (0..=20)
                    .map(|k| (k as f32 / 20.0) * FRAC_PI_2 * 4.0)
                    .map(|a| [(0.42 + more) * a.cos(), 39.6 + (0.85 + more) * a.sin()])
                    .collect()
            };
            band(s, WHITE, f, &oval(0.0), &oval(0.2), [-0.2, 0.13]);
            slab(s, WHITE, f, [-0.02, 0.02], [38.75, 40.45], [0.05, 0.09]);
            slab(s, WHITE, f, [-0.42, 0.42], [39.58, 39.62], [0.05, 0.09]);
        }
        let f = f.moved(0.0, 0.0, 0.02);
        balustrade(s, f, [-half, half], 41.6, false);
        // A scroll down each corner.
        let out = corner(i, 1.0).normalize();
        let f = Face::new(Vec3::new(at[0], 0.0, at[1]) + out * r(2.05), out);
        bracket(s, f, 0.0, [38.15, 39.4], 0.95);
        bracket(s, f, 0.0, [39.3, 41.25], 0.6);
    }
    s.mat(Mat::Metal)
        .block(Vec3::new(at[0], 45.1, at[1]), Vec3::X, Vec3::new(0.05, 1.9, 0.05));
}
