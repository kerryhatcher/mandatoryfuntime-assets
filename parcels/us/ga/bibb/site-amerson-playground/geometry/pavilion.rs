//! The pavilion: a roof of metal on timbers, with low walls of brick and tables; and the fence of rails along the car park.

use super::*;

/// The roof in the frame, its ridge, and the heights of eaves and ridge above the pad.
const ROOF: [f32; 4] = [-20.35, 4.0, -8.45, 24.3];
const RIDGE: f32 = -14.4;
const HEIGHTS: [f32; 2] = [3.45, 6.45];
/// The gables across the middle.
const CROSS: [f32; 2] = [14.1, 2.7];
pub const FLOOR: [f32; 4] = [-19.7, 4.8, -9.1, 23.5];
const POSTS: [f32; 2] = [-19.4, -9.4];
const ROWS: [f32; 6] = [5.1, 8.6, 12.1, 16.1, 19.6, 23.2];
/// The tables: eleven in two rows.
const TABLES: [[f32; 2]; 11] = [
    [-16.9, 6.8],
    [-16.9, 10.3],
    [-16.9, 14.1],
    [-16.9, 17.9],
    [-16.9, 21.5],
    [-11.9, 6.8],
    [-11.9, 10.3],
    [-11.9, 17.9],
    [-11.9, 21.5],
    [-14.4, 8.5],
    [-14.4, 19.7],
];
/// The rails by the car park, on the map: open at the two ways in.
const FENCE: [&[[f32; 2]]; 2] = [
    &[[-4331.0, -1979.0], [-4316.4, -1977.4]],
    &[[-4308.6, -1976.2], [-4292.0, -1973.2], [-4270.2, -1970.0]],
];

pub fn build(m: &mut Model) {
    for u in POSTS {
        for v in ROWS {
            m.solid(
                Mat::Bark,
                plan([u - 0.15, v - 0.15, u + 0.15, v + 0.15]),
                PAD - 0.5,
                PAD + HEIGHTS[0] - 0.1,
            );
        }
        // Low walls of brick between the posts, but not under the gable in the middle.
        for [a, b] in [[ROWS[0], ROWS[2]], [ROWS[3], ROWS[5]]] {
            m.solid(
                Mat::RedBrick,
                plan([u - 0.2, a - 0.2, u + 0.2, b + 0.2]),
                PAD - 0.5,
                PAD + 0.55,
            );
            m.show(
                Mat::Concrete,
                plan([u - 0.23, a - 0.23, u + 0.23, b + 0.23]),
                PAD + 0.55,
                PAD + 0.62,
            );
            m.edge(at(u, a), at(u, b), 0.4, PAD - 0.5, PAD + 0.9);
        }
    }
    for [u, v] in TABLES {
        m.edge(at(u - 0.8, v), at(u + 0.8, v), 1.5, PAD - 0.4, PAD + 0.8);
    }
    for rail in FENCE {
        for w in rail.windows(2) {
            for (a, b) in outdoors::pieces(&w.iter().map(|&p| p.into()).collect::<Vec<_>>(), 2.6) {
                m.edge(
                    a,
                    b,
                    0.12,
                    map::ground(a).min(map::ground(b)) - 0.4,
                    map::ground(a).max(map::ground(b)) + 1.15,
                );
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    let metal = C(0xb9bdbb);
    let wood = C(0x7a5a40);
    let [u0, v0, u1, v1] = ROOF;
    let [eave, ridge] = HEIGHTS;
    let [cv, half] = CROSS;
    // Each slope has a gap where the gable across it comes out.
    for side in [u0, u1] {
        let out = up(side * 2.0 - RIDGE, cv, 12.0);
        let top = ridge - 0.15;
        for (a, b) in [(v0, cv - half), (cv + half, v1)] {
            let face = if a == v0 {
                [
                    up(RIDGE, v0, ridge),
                    up(RIDGE, cv, ridge),
                    up(side, b, eave),
                    up(side, v0, eave),
                ]
            } else {
                [
                    up(RIDGE, cv, ridge),
                    up(RIDGE, v1, ridge),
                    up(side, v1, eave),
                    up(side, a, eave),
                ]
            };
            sheet3(s, metal, &face, out);
            sheet3(s, wood, &face, up(RIDGE, cv, -5.0));
        }
        for d in [-half, half] {
            let face = [up(RIDGE, cv, top), up(side, cv, top), up(side, cv + d, eave)];
            sheet3(s, metal, &face, up(side, cv + d * 6.0, 14.0));
            sheet3(s, wood, &face, up(RIDGE + (side - RIDGE) * 0.5, cv, 0.0));
            // The edge of the gable, and boards in its top.
            beam(
                s,
                wood,
                up(side, cv, top - 0.08),
                up(side, cv + d, eave - 0.08),
                0.2,
                0.06,
            );
        }
        beam(
            s,
            wood,
            up(side, cv - half, eave - 0.08),
            up(side, cv + half, eave - 0.08),
            0.24,
            0.12,
        );
        beam(s, wood, up(side, cv, eave), up(side, cv, top - 0.1), 0.2, 0.2);
        for (a, b) in [(v0, cv - half), (cv + half, v1)] {
            beam(s, metal, up(side, a, eave - 0.06), up(side, b, eave - 0.06), 0.16, 0.05);
        }
        // Seams of the metal.
        for i in 0..40 {
            let v = v0 + 0.25 + i as f32 * 0.51;
            // How far down the slope the seam goes before it meets the gable.
            let f = if (v - cv).abs() < half {
                ((v - cv).abs() / half).max(0.02)
            } else {
                1.0
            };
            let foot = up(RIDGE + (side - RIDGE) * f, v, ridge + (eave - ridge) * f + 0.02);
            beam(s, C(0xa7acaa), up(RIDGE, v, ridge + 0.02), foot, 0.035, 0.03);
        }
    }
    beam(
        s,
        metal,
        up(RIDGE, v0, ridge + 0.03),
        up(RIDGE, v1, ridge + 0.03),
        0.06,
        0.3,
    );
    // Beams on the posts, braces, and a truss over each pair.
    for u in POSTS {
        beam(
            s,
            wood,
            up(u, v0 + 0.3, eave + 0.02),
            up(u, v1 - 0.3, eave + 0.02),
            0.3,
            0.2,
        );
        for v in ROWS {
            for d in [-1.0, 1.0] {
                let end = v + d * 0.85;
                if end > v0 && end < v1 {
                    beam(s, wood, up(u, v + d * 0.1, 2.4), up(u, end, eave - 0.1), 0.14, 0.12);
                }
            }
        }
    }
    let [west, east] = POSTS;
    for v in ROWS {
        beam(
            s,
            wood,
            up(west - 0.7, v, eave + 0.28),
            up(east + 0.7, v, eave + 0.28),
            0.26,
            0.18,
        );
        beam(s, wood, up(RIDGE, v, eave + 0.3), up(RIDGE, v, ridge - 0.2), 0.2, 0.18);
        for d in [-1.0, 1.0] {
            beam(
                s,
                wood,
                up(RIDGE, v, eave + 0.45),
                up(RIDGE + d * 2.9, v, ridge - 1.65),
                0.18,
                0.14,
            );
            beam(
                s,
                wood,
                up(RIDGE, v, ridge - 0.22),
                up(RIDGE + d * 5.7, v, eave + 0.08),
                0.2,
                0.16,
            );
            beam(
                s,
                wood,
                up(RIDGE + d * 4.9, v, 2.4),
                up(RIDGE + d * 4.0, v, eave + 0.2),
                0.14,
                0.12,
            );
        }
        // The plate of steel in the middle of each beam.
        block(
            s,
            C(0x2b2f33),
            up(RIDGE, v, eave + 0.3),
            way(U),
            Vec3::new(0.5, 0.36, 0.2),
        );
    }
    for [u, v] in TABLES {
        let board = C(0x6b5644);
        for i in 0..5 {
            block(
                s,
                board,
                up(u, v - 0.3 + i as f32 * 0.15, 0.74),
                way(U),
                Vec3::new(1.8, 0.05, 0.14),
            );
        }
        for d in [-0.65, 0.65] {
            for w in [-0.08, 0.08] {
                block(s, board, up(u, v + d + w, 0.44), way(U), Vec3::new(1.8, 0.05, 0.14));
            }
        }
        for du in [-0.6, 0.6] {
            beam(
                s,
                board,
                up(u + du, v - 0.72, 0.4),
                up(u + du, v + 0.72, 0.4),
                0.1,
                0.05,
            );
            for d in [-1.0, 1.0] {
                beam(
                    s,
                    board,
                    up(u + du, v + d * 0.55, 0.0),
                    up(u + du, v + d * 0.18, 0.72),
                    0.1,
                    0.05,
                );
            }
        }
    }
    for rail in FENCE {
        for w in rail.windows(2) {
            for (a, b) in outdoors::pieces(&w.iter().map(|&p| p.into()).collect::<Vec<_>>(), 2.6) {
                for p in [a, b] {
                    beam(
                        s,
                        wood,
                        lift(p, map::ground(p) - 0.1),
                        lift(p, map::ground(p) + 1.2),
                        0.13,
                        0.13,
                    );
                }
                for h in [0.35, 0.7, 1.05] {
                    beam(
                        s,
                        wood,
                        lift(a, map::ground(a) + h),
                        lift(b, map::ground(b) + h),
                        0.12,
                        0.05,
                    );
                }
            }
        }
    }
}
