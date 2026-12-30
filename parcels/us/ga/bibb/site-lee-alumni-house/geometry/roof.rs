//! The roofs: many gables over the house, and shingles that slope up from the lower porch.

use super::*;

const RIDGE: f32 = 43.7;
/// The top of the lower roofs, where they meet the wall.
const WALL: f32 = 34.5;
const SKY: Vec3 = Vec3::new(-991.4, 900.0, 1614.0);

fn face(s: &mut Scene, paint: Ink, corners: &[[f32; 3]]) {
    let corners: Vec<Vec3> = corners.iter().map(|&c| Vec3::from(c)).collect();
    sheet3(s, paint, &corners, SKY);
}

/// A roof hipped at both ends, over `[x0, z0, x1, z1]`, with its ridge from `a` to `b` along x.
fn hipped(s: &mut Scene, [x0, z0, x1, z1]: [f32; 4], [a, b]: [f32; 2], z: f32) {
    let (low, high) = (EAVES, RIDGE);
    face(s, SHINGLE, &[[x0, low, z0], [x1, low, z0], [b, high, z], [a, high, z]]);
    face(s, SHINGLE, &[[x0, low, z1], [x1, low, z1], [b, high, z], [a, high, z]]);
    face(s, SHINGLE, &[[x0, low, z0], [x0, low, z1], [a, high, z]]);
    face(s, SHINGLE, &[[x1, low, z0], [x1, low, z1], [b, high, z]]);
}

/// A gable on a face, from its eaves to `peak`, with a roof that runs `back` into the one behind.
fn gable(s: &mut Scene, f: Face, u: f32, half: f32, [low, peak]: [f32; 2], back: f32) {
    prism(
        s,
        SIDING,
        f,
        &[[u - half + 0.2, low], [u + half - 0.2, low], [u, peak - 0.2]],
        [-0.3, 0.0],
    );
    slab(s, WHITE, f, [u - half, u + half], [low - 0.02, low + 0.16], [-0.1, 0.2]);
    for way in [-1.0, 1.0] {
        let end = [u + way * half, low + 0.02];
        bar(s, WHITE, f, end, [u, peak - 0.1], 0.26, [-0.1, 0.25]);
        let corners = [
            f.p(end[0] + way * 0.08, low + 0.06, 0.32),
            f.p(u, peak + 0.06, 0.32),
            f.p(u, peak + 0.06, -back),
            f.p(end[0] + way * 0.08, low + 0.06, -back),
        ];
        sheet3(s, SHINGLE, &corners, SKY);
    }
}

/// Rows of shingles with round ends, on a gable.
fn scales(s: &mut Scene, f: Face, u: f32, half: f32, [low, peak]: [f32; 2]) {
    let count = ((peak - low) / 0.16) as usize;
    for i in 1..count {
        let v = low + i as f32 * 0.16;
        let wide = half * (peak - v) / (peak - low) - 0.35;
        if wide > 0.1 {
            slab(s, LAP, f, [u - wide, u + wide], [v - 0.02, v], [0.0, 0.015]);
            let many = (wide * 2.0 / 0.2) as usize;
            for j in 0..many {
                let at = u - wide + (j as f32 + 0.5 + (i % 2) as f32 * 0.4) * 0.2;
                slab(s, LAP, f, [at - 0.012, at + 0.012], [v - 0.1, v - 0.02], [0.0, 0.012]);
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    let z = 1614.7;
    let main = [HOUSE[0] - 0.4, HOUSE[1] - 0.4, HOUSE[2] + 0.4, HOUSE[3] + 0.35];
    let porch = [MIDDLE - 6.6, 1606.25, MIDDLE + 6.6, 1610.2];
    cube(
        s,
        WHITE,
        [main[0], main[2]],
        [EAVES - 0.2, EAVES - 0.01],
        [porch[3], main[3]],
    );
    for x in [[main[0], porch[0]], [porch[2], main[2]]] {
        cube(s, WHITE, x, [EAVES - 0.2, EAVES - 0.01], [main[1], porch[3]]);
    }
    cube(
        s,
        WHITE,
        [porch[0], porch[2]],
        [EAVES - 0.12, EAVES - 0.01],
        [porch[1], porch[3]],
    );
    cube(
        s,
        WHITE,
        [MIDDLE - 3.15, MIDDLE + 3.15],
        [EAVES - 0.12, EAVES - 0.01],
        [1605.5, porch[1]],
    );
    hipped(s, main, [-993.6, -989.4], z);
    hipped(s, [porch[0], porch[1], porch[2], z + 3.0], [-993.4, -989.6], z + 0.02);
    // The big gable at the front, with its pair of windows of small coloured panes.
    let f = north(1605.5);
    let peak = 40.75;
    gable(s, f, -MIDDLE, 3.45, [EAVES, peak], 6.5);
    scales(s, f, -MIDDLE, 3.25, [EAVES + 0.16, peak - 0.2]);
    slab(
        s,
        WHITE,
        f,
        [-MIDDLE - 0.95, -MIDDLE + 0.95],
        [EAVES + 0.16, EAVES + 1.62],
        [0.0, 0.05],
    );
    for way in [-1.0, 1.0] {
        let u = -MIDDLE + way * 0.43;
        panel(
            s,
            M(Mat::Glass),
            f,
            [u - 0.32, u + 0.32],
            [EAVES + 0.28, EAVES + 1.48],
            0.06,
        );
        for i in 0..8 {
            let v = EAVES + 0.28 + i as f32 * 0.15;
            for t in [-0.26, 0.26] {
                panel(
                    s,
                    C([0x8a5a3a, 0x4a6a8a, 0x6a7a4a][i % 3]),
                    f,
                    [u + t - 0.05, u + t + 0.05],
                    [v + 0.02, v + 0.13],
                    0.065,
                );
            }
        }
        for i in 1..4 {
            slab(
                s,
                WHITE,
                f,
                [u - 0.32, u + 0.32],
                [
                    EAVES + 0.28 + i as f32 * 0.3 - 0.012,
                    EAVES + 0.28 + i as f32 * 0.3 + 0.012,
                ],
                [0.06, 0.07],
            );
        }
        slab(
            s,
            WHITE,
            f,
            [u - 0.012, u + 0.012],
            [EAVES + 0.28, EAVES + 1.48],
            [0.06, 0.071],
        );
    }
    // Two smaller ones at each side, and one at the back.
    for (z, peak) in [(1612.2, 41.0), (1618.3, 40.7)] {
        gable(s, east(main[2] - 0.35), -z, 2.7, [EAVES, peak], 4.0);
        gable(s, west(main[0] + 0.35), z, 2.7, [EAVES, peak], 4.0);
    }
    gable(s, south(main[3] - 0.3), -991.6, 2.7, [EAVES, 40.5], 3.5);
    lower(s);
    pavilion(s);
}

/// The skirt of shingles round the lower floor.
fn lower(s: &mut Scene) {
    let low = LOW_EAVES;
    let (e, w, front) = (-981.2, -1001.6, LINE - 0.4);
    let (far_e, far_w, back) = (EAST_END + 0.4, WEST_END - 0.4, SOUTH + 0.4);
    let [x0, _, x1, z1] = HOUSE;
    let top = 1606.45;
    // The boards of the eaves, which are the ceiling of the porch too.
    for plan in [
        [w, front, e, 1609.6],
        [x1 - 0.1, 1609.6, e, 1611.6],
        [w, 1609.6, x0 + 0.1, 1616.6],
        [x1 - 0.1, 1611.6, far_e, back],
        [far_w, 1616.6, x0 + 0.1, back],
        [x0 + 0.1, z1 - 0.1, x1 - 0.1, back],
    ] {
        cube(
            s,
            WHITE,
            [plan[0], plan[2]],
            [low - 0.12, low - 0.005],
            [plan[1], plan[3]],
        );
    }
    cube(
        s,
        WHITE,
        [MIDDLE - 3.4, MIDDLE + 3.4],
        [low - 0.12, low - 0.005],
        [BAY - 0.3, front],
    );
    face(
        s,
        SHINGLE,
        &[[w, low, front], [e, low, front], [x1, WALL, top], [x0, WALL, top]],
    );
    face(
        s,
        SHINGLE,
        &[[x0, WALL, top], [x1, WALL, top], [x1, WALL, 1609.6], [x0, WALL, 1609.6]],
    );
    face(
        s,
        SHINGLE,
        &[[e, low, front], [x1, WALL, top], [x1, WALL, 1612.2], [e, low, 1612.2]],
    );
    face(
        s,
        SHINGLE,
        &[[w, low, front], [x0, WALL, top], [x0, WALL, 1617.0], [w, low, 1617.0]],
    );
    face(
        s,
        SHINGLE,
        &[
            [far_e, low, 1611.6],
            [x1, WALL, 1611.6],
            [x1, WALL, z1],
            [far_e, low, back],
        ],
    );
    face(
        s,
        SHINGLE,
        &[
            [far_w, low, 1616.6],
            [x0, WALL, 1616.6],
            [x0, WALL, z1],
            [far_w, low, back],
        ],
    );
    face(
        s,
        SHINGLE,
        &[[far_w, low, back], [far_e, low, back], [x1, WALL, z1], [x0, WALL, z1]],
    );
    poly(s, SIDING, north(1611.6), &[[-far_e, low], [-x1, low], [-x1, WALL]], 0.0);
    poly(s, SIDING, north(1616.6), &[[-x0, low], [-far_w, low], [-x0, WALL]], 0.0);
    // The middle comes forward, under a gable of small square panels over the steps.
    for way in [-1.0, 1.0] {
        let x = [MIDDLE + way * 3.05, MIDDLE + way * 3.4];
        face(
            s,
            SHINGLE,
            &[
                [x[1], low, BAY - 0.3],
                [MIDDLE, low, BAY - 0.3],
                [MIDDLE, UPPER - 0.2, 1605.48],
                [x[0], UPPER - 0.2, 1605.48],
            ],
        );
        let corners = [
            [x[1], low, BAY - 0.3],
            [x[0], UPPER - 0.2, 1605.48],
            [x[0], UPPER - 0.2, 1606.5],
            [x[1], low, 1605.4],
        ]
        .map(Vec3::from);
        for part in [[0, 1, 2], [0, 2, 3]] {
            sheet3(
                s,
                SHINGLE,
                &part.map(|i| corners[i]),
                Vec3::new(MIDDLE + way * 90.0, 90.0, 1600.0),
            );
        }
    }
    let f = north(BAY - 0.3);
    let (u, half, peak) = (-MIDDLE, 3.45, 35.15);
    gable(s, f, u, half, [low, peak], 1.0);
    for i in -6..=6_i32 {
        let at = i as f32 * 0.38;
        let high = low + (peak - low) * (1.0 - at.abs() / half) - 0.32;
        slab(
            s,
            WHITE,
            f,
            [u + at - 0.03, u + at + 0.03],
            [low + 0.16, high.max(low + 0.17)],
            [0.0, 0.03],
        );
    }
    for i in 1..5 {
        let v = low + 0.16 + i as f32 * 0.32;
        let wide = half * (1.0 - (v - low) / (peak - low)) - 0.35;
        slab(s, WHITE, f, [u - wide, u + wide], [v - 0.03, v + 0.03], [0.0, 0.031]);
    }
}

/// The steep cap of the pavilion at the corner, flat on top.
fn pavilion(s: &mut Scene) {
    let turn = std::f32::consts::FRAC_PI_8;
    lathe(
        s,
        WHITE,
        PAVILION,
        &[(LOW_EAVES - 0.13, 2.3), (LOW_EAVES + 0.01, 2.36)],
        8,
        turn,
    );
    lathe(s, SHINGLE, PAVILION, &[(LOW_EAVES + 0.01, 2.36), (34.6, 1.66)], 8, turn);
    lathe(s, WHITE, PAVILION, &[(34.6, 1.7), (34.68, 1.8), (34.82, 1.8)], 8, turn);
    let plan: Vec<[f32; 2]> = super::porch::octagon(2.28).to_vec();
    let corners: Vec<Vec3> = plan.iter().map(|p| Vec3::new(p[0], LOW_EAVES - 0.135, p[1])).collect();
    sheet3(s, WHITE, &corners, Vec3::new(-1000.0, -900.0, 1607.0));
}
