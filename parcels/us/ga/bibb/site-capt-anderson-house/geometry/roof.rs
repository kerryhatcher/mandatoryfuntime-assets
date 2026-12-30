//! The roofs, the three gables with their scalloped boards, and the chimneys.

use super::*;

fn face(s: &mut Scene, corners: &[[f32; 3]]) {
    let corners: Vec<Vec3> = corners.iter().map(|&[u, y, v]| p3(u, y, v)).collect();
    sheet3(s, SHINGLE, &corners, p3(0.0, 900.0, 5.0));
}

/// The front of a gable: boards, a vent, and a scalloped edge with a drop at its peak.
fn gable(s: &mut Scene, f: Face, u: f32, half: f32, peak: f32) {
    let low = EAVES - 0.1;
    prism(
        s,
        BOARD,
        f,
        &[[u - half + 0.3, low], [u + half - 0.3, low], [u, peak - 0.2]],
        [-0.3, 0.0],
    );
    let slope = (peak - low) / half;
    let count = ((peak - low) / 0.2) as usize;
    for i in 1..count {
        let v = low + i as f32 * 0.2;
        let wide = (peak - v) / slope - 0.35;
        if wide > 0.1 {
            slab(s, LAP, f, [u - wide, u + wide], [v - 0.012, v], [0.0, 0.012]);
        }
    }
    let v = low + (peak - low) * 0.33;
    poly(
        s,
        WHITE,
        f,
        &[[u - 0.68, v - 0.05], [u + 0.68, v - 0.05], [u, v + 0.75]],
        0.03,
    );
    poly(
        s,
        C(0xb0aea9),
        f,
        &[[u - 0.52, v + 0.01], [u + 0.52, v + 0.01], [u, v + 0.62]],
        0.04,
    );
    for i in 1..6 {
        let rise = i as f32 * 0.095;
        let wide = 0.52 * (1.0 - rise / 0.61);
        slab(
            s,
            C(0x55524e),
            f,
            [u - wide, u + wide],
            [v + rise - 0.015, v + rise + 0.015],
            [0.04, 0.05],
        );
    }
    for way in [-1.0, 1.0] {
        let point = |t: f32, down: f32| [u + way * half * t, peak - 0.06 - (peak - low) * t - down];
        bar(s, WHITE, f, point(1.0, 0.0), point(0.0, 0.0), 0.2, [0.12, 0.42]);
        // Seven scallops hang from the board.
        for i in 0..7 {
            for j in 0..4 {
                let at = |j: usize| {
                    let t = j as f32 / 4.0;
                    point(
                        0.09 + (i as f32 + t) * 0.125,
                        0.14 + 0.2 * (std::f32::consts::PI * t).sin(),
                    )
                };
                bar(s, WHITE, f, at(j), at(j + 1), 0.05, [0.32, 0.38]);
            }
        }
    }
    let top = peak - 0.15;
    poly(
        s,
        WHITE,
        f,
        &[
            [u - 0.1, top - 0.45],
            [u, top - 1.0],
            [u + 0.1, top - 0.45],
            [u + 0.17, top],
            [u - 0.17, top],
        ],
        0.4,
    );
    poly(
        s,
        BLACK,
        f,
        &[
            [u - 0.035, top - 0.45],
            [u, top - 0.78],
            [u + 0.035, top - 0.45],
            [u, top - 0.15],
        ],
        0.41,
    );
}

pub fn draw(s: &mut Scene) {
    let low = EAVES;
    for way in [-1.0, 1.0] {
        let u = way * WING;
        let (half, peak, front, end) = (3.3, 50.15, FRONT - 0.42, 2.95);
        for side in [-1.0, 1.0] {
            face(
                s,
                &[
                    [u + side * half, low, front],
                    [u + side * half, low, end],
                    [u, peak, -0.5],
                    [u, peak, front],
                ],
            );
        }
        face(s, &[[u - half, low, end], [u + half, low, end], [u, peak, -0.5]]);
        gable(s, facing(FRONT), u, half, peak);
        // The eaves turn the corner for a short way, on a broad board.
        for side in [-1.0, 1.0] {
            let edge = u + side * half;
            let inner = u + side * (HALF - 0.75);
            cuboid(
                s,
                WHITE,
                [edge.min(inner), edge.max(inner)],
                [low - 0.24, low - 0.02],
                [front, FRONT],
            );
            let wall = u + side * HALF;
            cuboid(
                s,
                WHITE,
                [edge.min(wall), edge.max(wall)],
                [low - 0.24, low - 0.02],
                [FRONT, end],
            );
            slab(
                s,
                WHITE,
                facing(FRONT),
                [(wall - side * 0.65).min(wall), (wall - side * 0.65).max(wall)],
                [low - 0.7, low - 0.24],
                [0.0, 0.05],
            );
        }
        cuboid(s, WHITE, [u - half, u + half], [low - 0.24, low - 0.02], [2.6, end]);
        // Its chimney is on the outside of the wall.
        let wall = u + way * HALF;
        let out = wall + way * 0.5;
        cuboid(s, WHITE, [wall.min(out), wall.max(out)], [FOOT, 50.2], [-0.95, 0.05]);
        cuboid(
            s,
            WHITE,
            [wall.min(out) - 0.06, wall.max(out) + 0.06],
            [50.2, 50.35],
            [-1.01, 0.11],
        );
        // Those of the house are of brick.
        let u = way * 4.1;
        cuboid(s, M(Mat::RedBrick), [u - 0.35, u + 0.35], [49.6, 51.8], [6.9, 7.5]);
        cuboid(s, M(Mat::RedBrick), [u - 0.4, u + 0.4], [51.65, 51.75], [6.85, 7.55]);
    }
    // The house itself, with a gable at each end, and the shallow roof in front of it.
    let (l, r) = (-7.55, 7.05);
    let ridge = [50.45, 7.0];
    face(
        s,
        &[
            [l, 47.8, 2.5],
            [r, 47.8, 2.5],
            [r, ridge[0], ridge[1]],
            [l, ridge[0], ridge[1]],
        ],
    );
    face(
        s,
        &[
            [l, low + 0.1, 12.5],
            [r, low + 0.1, 12.5],
            [r, ridge[0], ridge[1]],
            [l, ridge[0], ridge[1]],
        ],
    );
    face(
        s,
        &[
            [-4.0, low + 0.02, STEP - 0.4],
            [4.0, low + 0.02, STEP - 0.4],
            [4.0, 47.8, 2.5],
            [-4.0, 47.8, 2.5],
        ],
    );
    for (f, way) in [(left(-7.2), -1.0), (right(6.7), 1.0)] {
        let line = |v: f32| v * way;
        let mut points = vec![
            [line(2.6), EAVES - 0.1],
            [line(12.1), EAVES - 0.1],
            [line(12.1), 47.65],
            [line(7.0), 50.35],
            [line(2.6), 47.75],
        ];
        if way < 0.0 {
            points.reverse();
        }
        prism(s, BOARD, f, &points, [-0.2, 0.0]);
        for (v, y) in [(2.5, 47.72), (12.5, low + 0.02)] {
            bar(
                s,
                WHITE,
                f,
                [line(v), y],
                [line(ridge[1]), ridge[0] - 0.08],
                0.18,
                [0.0, 0.34],
            );
        }
    }
    cuboid(s, WHITE, [l, r], [low - 0.14, low + 0.08], [12.1, 12.48]);
    // The middle gable, over the porch.
    let (half, peak, front) = (3.3, 50.1, STEP - 0.45);
    for side in [-1.0, 1.0] {
        face(
            s,
            &[
                [side * half, low + 0.03, front],
                [side * half, low + 0.03, 2.4],
                [0.0, peak, 7.0],
                [0.0, peak, front],
            ],
        );
    }
    gable(s, facing(STEP), 0.0, half, peak);
    cuboid(
        s,
        WHITE,
        [-WING + 3.3, WING - 3.3],
        [low - 0.12, low],
        [front, STEP - 0.12],
    );
    // The flat part behind.
    let corners: Vec<Vec3> = [[-4.6, 11.9], [8.5, 11.9], [8.5, 19.8], [-4.6, 19.8]]
        .map(|[u, v]| p3(u, 47.12, v))
        .to_vec();
    sheet3(s, C(0xb9b7b0), &corners, p3(0.0, 900.0, 15.0));
    for (u, v) in [
        ([-4.6, -4.4], [12.5, 19.8]),
        ([8.3, 8.5], [12.1, 19.8]),
        ([-4.4, 8.3], [19.6, 19.8]),
    ] {
        cuboid(s, WHITE, u, [46.9, 47.11], v);
    }
}
