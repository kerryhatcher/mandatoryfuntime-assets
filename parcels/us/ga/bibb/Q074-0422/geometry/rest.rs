//! The other walls, the roof, and the shed behind.

use super::{west::*, *};

const TIN: Ink = C(0xb4b6b6);

pub fn draw(s: &mut Scene) {
    let (wide, rear) = (ROW.wide, ROW.rear);
    let red = C(0x8a4f3d);
    let paints = Paints {
        brick: red,
        cap: COPING,
        roof: TIN,
        frame: C(0xbdbab0),
        glass: C(0x44525c),
    };
    let windows: Vec<_> = [-1.35, 3.65]
        .into_iter()
        .flat_map(|y| [2.6, 6.5, 10.4].map(|u| Gap::new(-u, 0.62, [y, y + 2.1], 0.14)))
        .collect();
    ROW.sides(s, &SITE, &paints, TOP, &windows);
    ridged(s, &SITE, [0.3, wide - 0.3], [0.3, rear - 0.28], [7.38, 8.15], TIN);
    prism(
        s,
        red,
        SITE.behind(rear),
        &[[0.3 - wide, 7.42], [-0.3, 7.42], [-wide / 2.0, 8.24]],
        [-0.28, 0.0],
    );
    // Windows on the alley.
    let f = SITE.left(0.02);
    for i in 0..6 {
        let v = 4.0 + 5.2 * i as f32;
        slab(s, C(0xbdbab0), f, [-v - 0.55, -v + 0.55], [3.75, 5.75], [0.0, 0.03]);
        for y in [[3.81, 4.72], [4.78, 5.69]] {
            slab(s, C(0x44525c), f, [-v - 0.49, -v + 0.49], y, [0.0, 0.042]);
        }
    }
    for [u, v] in [[3.0, 12.0], [9.6, 16.0], [9.6, 25.0]] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.4, u + 0.4], [7.4, 8.7], [v - 0.4, v + 0.4]);
    }
    shed(s);
}

fn shed(s: &mut Scene) {
    let [u0, v0, u1, v1] = SHED;
    let paint = C(0x7d8290);
    let (eaves, ridge, middle) = (2.62, 3.32, (v0 + v1) / 2.0);
    slab(s, paint, SITE.facing(v0), [u0, u1], [FOOT, eaves], [-0.25, 0.0]);
    slab(s, paint, SITE.behind(v1), [-u1, -u0], [FOOT, eaves], [-0.25, 0.0]);
    let gable = |way: f32| {
        [
            [way * (v0 + 0.01), FOOT],
            [way * (v1 - 0.01), FOOT],
            [way * (v1 - 0.01), eaves],
            [way * middle, ridge - 0.02],
            [way * (v0 + 0.01), eaves],
        ]
    };
    prism(s, paint, SITE.left(u0), &gable(-1.0), [-0.25, 0.0]);
    prism(s, paint, SITE.right(u1), &gable(1.0), [-0.25, 0.0]);
    let tin = [C(0xa3a7aa), C(0x74787a)];
    for v in [v0 - 0.15, v1 + 0.15] {
        SITE.slope(
            s,
            tin,
            &[
                [u0 - 0.1, eaves - 0.01, v],
                [u1 + 0.1, eaves - 0.01, v],
                [u1 + 0.1, ridge + 0.03, middle],
                [u0 - 0.1, ridge + 0.03, middle],
            ],
        );
    }
    // A wide door to the lane, and two to the yard.
    let f = SITE.behind(v1);
    for u in [-7.0, -20.0] {
        slab(s, C(0x5a5f66), f, [u - 1.6, u + 1.6], [FOOT, 0.4], [0.0, 0.04]);
        for i in 0..9 {
            let y = -2.3 + 0.3 * i as f32;
            slab(s, C(0x454a50), f, [u - 1.58, u + 1.58], [y, y + 0.02], [0.04, 0.05]);
        }
    }
    let f = SITE.facing(v0);
    for u in [6.0, 22.0] {
        slab(s, C(0x4a4f55), f, [u - 0.5, u + 0.5], [FOOT, -0.1], [0.0, 0.04]);
    }
}
