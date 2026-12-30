//! The low hipped roof with a flat white top, the eaves, two brick chimneys, and the cooling unit.

use super::*;

pub fn draw(s: &mut Scene) {
    let ring =
        |y: f32, [x0, z0, x1, z1]: [f32; 4]| [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[x, z]| Vec3::new(x, y, z));
    let edge = [-408.65, 284.5, -391.25, 298.5];
    let top = [-404.3, 288.6, -395.1, 293.4];
    let high = 31.75;
    cube(
        s,
        SHADE,
        [WEST - 0.12, EAST + 0.12],
        [EAVES - 0.42, EAVES - 0.2],
        [BACK - 0.12, FRONT + 0.12],
    );
    cube(s, CREAM, [edge[0], edge[2]], [EAVES - 0.2, EAVES], [edge[1], edge[3]]);
    let (a, b) = (ring(EAVES + 0.01, edge), ring(high, top));
    for i in 0..4 {
        let j = (i + 1) % 4;
        sheet3(
            s,
            C(0x47464a),
            &[a[i], a[j], b[j], b[i]],
            Vec3::new(-400.0, 900.0, 291.0),
        );
    }
    sheet3(s, C(0xd9d9d4), &b, Vec3::new(-400.0, 900.0, 291.0));
    let (x, z) = (-398.1, 292.4);
    cube(
        s,
        C(0x5d6b70),
        [x - 0.5, x + 0.5],
        [high, high + 1.1],
        [z - 0.5, z + 0.5],
    );
    for f in [
        south(z + 0.5).moved(x, 0.0, 0.0),
        north(z - 0.5).moved(-x, 0.0, 0.0),
        east(x + 0.5).moved(-z, 0.0, 0.0),
        west(x - 0.5).moved(z, 0.0, 0.0),
    ] {
        for i in 0..6 {
            let u = -0.36 + i as f32 * 0.144;
            slab(
                s,
                C(0x2e3639),
                f,
                [u - 0.03, u + 0.03],
                [high + 0.15, high + 0.95],
                [0.0, 0.01],
            );
        }
    }
    for x in [-407.35, -392.55] {
        let z = 294.3;
        cube(s, BRICK, [x - 0.33, x + 0.33], [EAVES, 32.6], [z - 0.68, z + 0.68]);
        cube(
            s,
            C(0x75402f),
            [x - 0.38, x + 0.38],
            [32.6, 32.85],
            [z - 0.73, z + 0.73],
        );
        cube(
            s,
            M(Mat::Metal),
            [x - 0.35, x + 0.35],
            [32.85, 32.9],
            [z - 0.7, z + 0.7],
        );
    }
}
