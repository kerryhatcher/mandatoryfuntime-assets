//! The front on Mulberry Street, the east side of the front part, and its slate roof.

use super::*;

/// The gables on the front: the lowest and highest x, the foot, and the peak.
const GABLES: [([f32; 2], f32, f32); 2] = [([-70.6, -67.2], 10.85, 12.35), ([-74.2, -71.1], 10.3, 11.75)];
/// The top of the roof: a short ridge.
const TOP: f32 = 15.2;
const RIDGE: [f32; 2] = [-69.4, -67.9];
const RIDGE_Z: f32 = 2.2;
const SLOPE: f32 = (TOP - EAVES) / (RIDGE_Z - NORTH);

pub fn draw(s: &mut Scene) {
    shop(s);
    upper(s);
    side(s);
    roof(s);
}

fn shop(s: &mut Scene) {
    let f = north();
    // The wide window, under a flat arch of granite with a keystone.
    let (u, half) = (68.75, 1.85);
    let (foot, top) = (-1.05, 2.0);
    slab(s, WHITE, f, [u - half, u + half], [foot - 0.1, top], [0.0, 0.07]);
    for way in [-1.0, 1.0] {
        let (a, b) = (u + way * 0.08, u + way * (half - 0.12));
        let part = [a.min(b), a.max(b)];
        panel(s, M(Mat::Glass), f, part, [foot + 0.05, 1.15], 0.08);
        panel(s, C(0x39474c), f, part, [1.3, top - 0.1], 0.08);
        for i in 1..9 {
            let x = part[0] + (part[1] - part[0]) * i as f32 / 9.0;
            slab(s, WHITE, f, [x - 0.013, x + 0.013], [1.3, top - 0.1], [0.08, 0.1]);
        }
        for i in 1..4 {
            let v = 1.3 + i as f32 * 0.15;
            slab(s, WHITE, f, part, [v - 0.013, v + 0.013], [0.08, 0.1]);
        }
    }
    let outline = |low: f32, bow: f32, wide: f32| -> Vec<[f32; 2]> {
        (0..=10)
            .map(|i| i as f32 / 5.0 - 1.0)
            .map(|t| [u + t * wide, low + bow * (1.0 - t * t)])
            .collect()
    };
    band(
        s,
        GRANITE,
        f,
        &outline(2.0, 0.2, 2.15),
        &outline(2.45, 0.25, 2.25),
        [0.0, 0.1],
    );
    poly(s, BRICK, f, &outline(1.99, 0.21, 1.9), 0.01);
    prism(
        s,
        PALE,
        f,
        &[[u - 0.13, 2.15], [u + 0.13, 2.15], [u + 0.19, 2.78], [u - 0.19, 2.78]],
        [0.0, 0.16],
    );
    // The granite bay with the second door.
    ashlar(s, f, [71.3, 74.1], [FOOT, 3.4], 0.05);
    slab(s, PALE, f, [71.25, 74.12], [3.4, 3.55], [0.0, 0.16]);
    let u = 72.7;
    slab(s, WHITE, f, [u - 0.88, u + 0.88], [FOOT, 2.0], [0.0, 0.13]);
    slab(s, GRANITE, f, [u - 1.1, u + 1.1], [2.0, 2.42], [0.0, 0.17]);
    panel(s, C(0x39474c), f, [u - 0.75, u + 0.75], [1.35, 1.9], 0.14);
    for i in 1..8 {
        let x = u - 0.75 + i as f32 * 1.5 / 8.0;
        slab(s, WHITE, f, [x - 0.013, x + 0.013], [1.35, 1.9], [0.14, 0.16]);
    }
    for i in 1..3 {
        let v = 1.35 + i as f32 * 0.183;
        slab(s, WHITE, f, [u - 0.75, u + 0.75], [v - 0.013, v + 0.013], [0.14, 0.16]);
    }
    for way in [-1.0, 1.0] {
        for [low, high] in [[-0.85, 0.05], [0.15, 1.1]] {
            panel(
                s,
                M(Mat::Glass),
                f,
                [u + way * 0.37 - 0.24, u + way * 0.37 + 0.24],
                [low, high],
                0.14,
            );
        }
    }
    slab(s, C(0xb8b5ac), f, [u - 0.015, u + 0.015], [-1.75, 1.2], [0.13, 0.14]);
    // Lamps, a plate of white marble, and pipes.
    for u in [66.75, 70.95] {
        slab(s, PIPE, f, [u - 0.03, u + 0.03], [0.3, 0.75], [0.0, 0.25]);
        slab(s, M(Mat::SignGlow), f, [u - 0.11, u + 0.11], [0.75, 1.15], [0.14, 0.36]);
        slab(s, PIPE, f, [u - 0.15, u + 0.15], [1.15, 1.25], [0.1, 0.4]);
    }
    slab(s, C(0xe4e0d6), f, [66.6, 66.87], [-1.05, -0.5], [0.0, 0.05]);
    for u in [66.2, 71.17] {
        slab(
            s,
            PIPE,
            f,
            [u - 0.05, u + 0.05],
            [if u < 67.0 { 3.4 } else { FOOT }, 10.2],
            [0.0, 0.12],
        );
    }
}

fn upper(s: &mut Scene) {
    let f = north();
    for (group, half) in [(&[67.45, 68.75, 70.05][..], 0.43), (&[72.15, 73.25][..], 0.34)] {
        let (a, b) = (group[0] - half - 0.2, group[group.len() - 1] + half + 0.2);
        for &u in group {
            window(s, f, u, half, [3.85, 6.25]);
        }
        slab(s, GRANITE, f, [a, b], [6.33, 6.78], [0.0, 0.11]);
        slab(s, PALE, f, [a - 0.05, b + 0.05], [3.6, 3.82], [0.0, 0.16]);
    }
    for (us, half) in [([68.2, 69.4], 0.37), ([72.12, 73.22], 0.34)] {
        for u in us {
            arched(s, f, u, half, [7.6, 9.3]);
        }
        slab(
            s,
            PALE,
            f,
            [us[0] - half - 0.12, us[1] + half + 0.12],
            [7.4, 7.57],
            [0.0, 0.13],
        );
        for i in 0..4 {
            // Small blocks of brick under the sill.
            let u = us[0] - 0.2 + i as f32 * (us[1] - us[0] + 0.4) / 3.0;
            slab(s, DARK, f, [u - 0.09, u + 0.09], [7.1, 7.4], [0.0, 0.08]);
        }
    }
    slab(s, DARK, f, span(-66.2, WEST), [7.0, 7.1], [0.0, 0.05]);
    for ([x0, x1], foot, peak) in GABLES {
        let ([u0, u1], middle) = (span(x0, x1), -(x0 + x1) / 2.0);
        prism(
            s,
            BRICK,
            f,
            &[
                [u0, EAVES - 0.02],
                [u1, EAVES - 0.02],
                [u1, foot],
                [middle, peak],
                [u0, foot],
            ],
            [-0.35, 0.03],
        );
        for (end, way) in [(u0, -1.0), (u1, 1.0)] {
            bar(
                s,
                WHITE,
                f,
                [end + way * 0.02, foot + 0.02],
                [middle, peak + 0.06],
                0.3,
                [-0.35, 0.2],
            );
            let foot_of = [end - way * 0.28, end + way * 0.16];
            slab(
                s,
                WHITE,
                f,
                [foot_of[0].min(foot_of[1]), foot_of[0].max(foot_of[1])],
                [foot - 0.17, foot + 0.12],
                [-0.35, 0.22],
            );
        }
    }
    // Rows of small bricks on end under the eaves.
    for (a, b) in [(-66.3, -67.1), (-70.7, -71.05)] {
        let [u0, u1] = span(a, b);
        let count = ((u1 - u0) / 0.13) as usize;
        for i in 0..count {
            let u = u0 + i as f32 * 0.13;
            slab(s, DARK, f, [u + 0.03, u + 0.1], [9.5, 9.85], [0.0, 0.06]);
        }
        slab(s, DARK, f, [u0, u1], [9.85, 9.95], [0.0, 0.08]);
    }
    slab(s, PIPE, f, span(-66.0, -67.1), [EAVES - 0.15, EAVES + 0.02], [0.0, 0.3]);
}

/// The windows on the east side follow the stair up, and the highest stands in a tall blind arch.
fn side(s: &mut Scene) {
    let f = east();
    arched(s, f, -1.2, 0.3, [-0.5, 0.75]);
    arched(s, f, -4.7, 0.3, [2.3, 3.6]);
    let tall = |more: f32| arch(-4.7, 0.62 + more, 8.3, 0.62 + more, 8);
    band(s, DARK, f, &tall(0.0), &tall(0.22), [0.0, 0.07]);
    arched(s, f, -4.7, 0.36, [6.0, 7.8]);
    for z in [1.2, 4.7] {
        let sill = if z < 2.0 { -0.5 } else { 2.3 };
        slab(
            s,
            PALE,
            f,
            [-z - 0.45, -z + 0.45],
            [sill - 0.18, sill - 0.02],
            [0.0, 0.12],
        );
    }
    slab(s, PALE, f, [-5.2, -4.2], [5.8, 5.98], [0.0, 0.12]);
    slab(s, DARK, f, [-JOINT, 0.2], [EAVES - 0.5, EAVES - 0.1], [0.0, 0.1]);
    // The chimney comes out of the wall as a flat pier.
    cube(s, BRICK, [EAST - 1.0, EAST + 0.16], [7.0, 14.0], [2.3, 3.5]);
    cube(s, BRICK, [EAST - 0.1, EAST + 0.12], [FOOT, 7.0], [2.4, 3.4]);
    for i in 0..3 {
        let z = 2.6 + i as f32 * 0.3;
        slab(s, DARK, f, [-z - 0.05, -z + 0.05], [7.4, 9.8], [0.16, 0.2]);
    }
    cube(s, DARK, [EAST - 1.08, EAST + 0.24], [13.6, 13.8], [2.22, 3.58]);
    // The back of the front part, over the roof of the reading room.
    let west = Face::new(Vec3::new(WEST, 0.0, 0.0), Vec3::NEG_X);
    slab(
        s,
        DARK,
        west,
        [NORTH + 0.3, JOINT],
        [EAVES - 0.5, EAVES - 0.1],
        [0.0, 0.1],
    );
    for z in [-0.6, 3.4] {
        window(s, west, z, 0.42, [3.85, 6.1]);
        window(s, west, z, 0.42, [7.5, 9.6]);
    }
}

fn roof(s: &mut Scene) {
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
    let above = p(-68.6, 300.0, 1.0);
    let lip = 0.22;
    let low = EAVES - 0.02;
    let (w, e, n, b) = (WEST - lip, EAST + lip, NORTH - 0.05, JOINT + lip);
    let (r0, r1) = (p(RIDGE[0], TOP, RIDGE_Z), p(RIDGE[1], TOP, RIDGE_Z));
    let hip = p(e, low, n).lerp(r1, 0.25);
    sheet3(s, SLATE, &[p(w, low, n), p(turret::CUT[0], low, n), hip, r1, r0], above);
    sheet3(s, SLATE, &[p(e, low, turret::CUT[1]), p(e, low, b), r1, hip], above);
    sheet3(s, SLATE, &[p(w, low, b), p(w, low, n), r0], above);
    sheet3(s, SLATE, &[p(w, low, b), p(e, low, b), r1, r0], above);
    // Each gable has a small roof that runs back into the slope.
    for ([x0, x1], foot, peak) in GABLES {
        let middle = (x0 + x1) / 2.0;
        let meets = |y: f32| NORTH - 0.05 + (y - low) / SLOPE;
        for x in [x0, x1] {
            sheet3(
                s,
                SLATE,
                &[
                    p(x, foot, NORTH + 0.3),
                    p(middle, peak, NORTH + 0.3),
                    p(middle, peak, meets(peak)),
                    p(x, foot, meets(foot)),
                ],
                above,
            );
        }
    }
    // The iron crest.
    let iron = C(0xa9b4b8);
    cube(
        s,
        iron,
        [RIDGE[0] - 0.1, RIDGE[1] + 0.1],
        [TOP - 0.05, TOP + 0.07],
        [RIDGE_Z - 0.09, RIDGE_Z + 0.09],
    );
    let f = Face::new(p(0.0, TOP, RIDGE_Z), Vec3::NEG_Z);
    for i in 0..7 {
        let u = -RIDGE[1] + 0.05 + i as f32 * 0.233;
        prism(
            s,
            iron,
            f,
            &[[u - 0.09, 0.06], [u + 0.09, 0.06], [u, 0.24]],
            [-0.02, 0.02],
        );
    }
    for (u, way) in [(-RIDGE[1] - 0.05, -1.0), (-RIDGE[0] + 0.05, 1.0)] {
        ring(s, iron, f, [u + way * 0.05, 0.2], 0.07, 0.13, [-0.025, 0.025]);
    }
}
