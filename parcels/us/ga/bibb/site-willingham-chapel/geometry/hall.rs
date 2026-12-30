//! The hall behind: its roof, its pointed windows, and the porches at its sides.

use super::*;

const TIN: Ink = C(0x55656b);
const SHINGLE: Ink = C(0x7f7461);

/// A tall pointed window in a white frame, with two lights and a stone sill.
fn lancet(s: &mut Scene, f: Face, u: f32, v: f32, half: f32, spring: f32) {
    let curve = |half: f32| -> Vec<[f32; 2]> {
        [[u - half, v]]
            .into_iter()
            .chain(arch(u, half, v + spring, half * 1.35, 6))
            .chain([[u + half, v]])
            .collect()
    };
    band(s, DARK_BRICK, f, &curve(half + 0.1), &curve(half + 0.4), [0.0, 0.05]);
    band(s, WHITE, f, &curve(half - 0.05), &curve(half + 0.1), [0.0, 0.08]);
    poly(s, M(Mat::Glass), f, &curve(half), 0.03);
    slab(
        s,
        WHITE,
        f,
        [u - 0.05, u + 0.05],
        [v, v + spring + half * 0.6],
        [0.03, 0.08],
    );
    for y in [0.36, 0.72, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [u - half, u + half],
            [v + spring * y - 0.04, v + spring * y + 0.04],
            [0.03, 0.08],
        );
    }
    for side in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [u, v + spring + half * 0.55],
            [u + side * half * 0.62, v + spring + half * 0.95],
            0.06,
            [0.03, 0.08],
        );
    }
    slab(
        s,
        STONE,
        f,
        [u - half - 0.25, u + half + 0.25],
        [v - 0.2, v],
        [0.0, 0.14],
    );
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = HALL;
    let x = (x0 + x1) / 2.0;
    let ridge = 52.5;
    let above = Vec3::new(x, 200.0, z0);
    // The roof, with seams down it. It starts inside the main building.
    for (edge, side) in [(x0 - 0.35, -1.0), (x1 + 0.35, 1.0)] {
        let low = HALL_EAVES + 0.02;
        sheet3(
            s,
            TIN,
            &[
                Vec3::new(edge, low, z0),
                Vec3::new(edge, low, z1 + 0.2),
                Vec3::new(x, ridge, z1 + 0.2),
                Vec3::new(x, ridge, z0),
            ],
            above,
        );
        let way = (Vec3::new(x, ridge, 0.0) - Vec3::new(edge, low, 0.0)).normalize();
        let normal = Vec3::new(side * way.y, way.x.abs(), 0.0);
        let long = Vec2::new(x - edge, ridge - low).length();
        for i in 0..((z1 - z0) / 0.75) as usize {
            let p =
                (Vec3::new(edge, low, 0.0) + Vec3::new(x, ridge, 0.0)) / 2.0 + Vec3::Z * (z0 + 0.4 + i as f32 * 0.75);
            ink(s, C(0x4a595f), |batch| {
                batch.tilted_block(p + normal * 0.02, way, normal, Vec3::new(long, 0.05, 0.05))
            });
        }
        cube(
            s,
            WHITE,
            if side < 0.0 { [edge, x0] } else { [x1, edge] },
            [HALL_EAVES - 0.35, HALL_EAVES],
            [z0 + 0.05, z1],
        );
    }
    let end = Face::new(Vec3::new(x, 0.0, z1), Vec3::Z);
    let half = (x1 - x0) / 2.0;
    prism(
        s,
        BRICK,
        end,
        &[
            [-half, HALL_EAVES - 0.01],
            [half, HALL_EAVES - 0.01],
            [0.0, ridge - 0.08],
        ],
        [-0.4, 0.0],
    );
    for u in [-5.0, 0.0, 5.0] {
        window(s, end, u, 40.4, [1.1, 2.6]);
        window(s, end, u, 44.6, [1.1, 2.6]);
    }
    disc(s, WHITE, end, [0.0, 50.0], 0.62, 0.05);
    disc(s, M(Mat::Glass), end, [0.0, 50.0], 0.5, 0.07);
    let [cx0, cz0, cx1, cz1] = CHIMNEY;
    cube(s, BRICK, [cx0, cx1], [36.5, 52.3], [cz0, cz1]);

    // The long sides: a window in each bay between buttresses.
    for (edge, out) in [(x0, Vec3::NEG_X), (x1, Vec3::X)] {
        for z in [1630.2, 1634.8, 1639.4, 1644.0, 1661.4] {
            let f = Face::new(Vec3::new(edge, 0.0, z), out);
            if z < 1646.0 {
                lancet(s, f, 0.0, 41.4, 1.05, 3.6);
                window(s, f, 0.0, 39.25, [1.3, 1.2]);
            }
        }
        for z in [1632.5, 1637.1, 1641.7] {
            let f = Face::new(Vec3::new(edge, 0.0, z), out);
            slab(s, BRICK, f, [-0.35, 0.35], [36.0, 46.4], [0.0, 0.5]);
            slab(s, STONE, f, [-0.4, 0.4], [46.4, 46.6], [0.0, 0.56]);
        }
    }

    for (i, [a, z0, b, z1]) in PORCHES.into_iter().enumerate() {
        let (out, outer) = if i == 0 { (Vec3::NEG_X, a) } else { (Vec3::X, b) };
        let (zr, top) = PORCH_RIDGE;
        let paint = if i == 0 { SHINGLE } else { TIN };
        let lip = outer + out.x * 0.3;
        for (z, low) in [(z0 - 0.25, PORCH_EAVES[0]), (z1 + 0.25, PORCH_EAVES[1])] {
            // Each side runs back until it meets the roof of the hall.
            let meet = |y: f32| x + out.x * (ridge - y) / (ridge - HALL_EAVES) * (half + 0.35);
            sheet3(
                s,
                paint,
                &[
                    Vec3::new(lip, low, z),
                    Vec3::new(lip, top, zr),
                    Vec3::new(meet(top), top, zr),
                    Vec3::new(outer - out.x * 4.7, low, z),
                ],
                above,
            );
        }
        let f = Face::new(Vec3::new(outer, 0.0, zr), out);
        let to = |z: f32| (z - zr) * f.right.z;
        let mut gable = [
            [to(z0), PORCH_EAVES[1] - 0.01],
            [to(z1), PORCH_EAVES[1] - 0.01],
            [to(z1), PORCH_EAVES[1]],
            [0.0, top - 0.06],
            [to(z0), PORCH_EAVES[0] - 0.05],
        ];
        if f.right.z < 0.0 {
            gable.reverse();
        }
        prism(s, BRICK, f, &gable, [-0.35, 0.0]);
        // The north wall is higher than the block behind it.
        let side = Face::new(Vec3::new((a + b) / 2.0, 0.0, z0), Vec3::NEG_Z);
        slab(
            s,
            BRICK,
            side,
            [(a - b) / 2.0, (b - a) / 2.0],
            [PORCH_EAVES[1] - 0.01, PORCH_EAVES[0]],
            [-0.35, 0.0],
        );
        for u in [to(1649.4), to(1656.4)] {
            lancet(s, f, u, 41.0, 0.8, 1.7);
        }
        let g = map::ground(Vec2::new(outer + out.x, 1652.9));
        slab(
            s,
            WHITE,
            f,
            [to(1652.9) - 0.75, to(1652.9) + 0.75],
            [g - 0.2, g + 2.45],
            [0.0, 0.05],
        );
        slab(
            s,
            C(0x35251c),
            f,
            [to(1652.9) - 0.62, to(1652.9) + 0.62],
            [g + 0.02, g + 2.3],
            [0.05, 0.09],
        );
    }
}
