//! The brick walls on the west and south, the roof, and what stands behind.

use super::*;

pub fn draw(s: &mut Scene) {
    let (south, west) = (SITE.left(0.0), SITE.behind(WIDE));
    brickwork(s, RED, south, [-WIDE, -0.36], [FOOT, 10.85], 0.35, &[]);
    slab(s, BUFF, south, [-0.36, 0.0], [FOOT, 12.8], [-0.35, 0.0]);
    slab(s, BUFF, south, [-0.36, 0.0], [12.8, 12.88], [-0.35, 0.03]);
    slab(s, DARK, south, [-WIDE, -0.37], [10.85, 10.95], [-0.37, 0.05]);
    // The west wall steps down from the street to the back.
    let steps = [
        (END - 1.6, END - 0.36, 12.3),
        (END - 3.0, END - 1.6, 11.7),
        (END - 4.2, END - 3.0, 11.2),
        (0.36, END - 4.2, 10.7),
    ];
    for (a, b, top) in steps {
        slab(s, RED, west, [-b, -a], [FOOT, top], [-0.35, 0.0]);
        slab(s, DARK, west, [-b, -a], [top, top + 0.09], [-0.38, 0.04]);
    }
    slab(s, BUFF, west, [-END, -(END - 0.36)], [FOOT, 12.8], [-0.35, 0.0]);
    // An old stair door in the south wall, and gutters.
    slab(s, C(0x5a3b30), south, [-5.4, -4.5], [-3.55, -1.4], [0.0, 0.03]);
    for u in [-0.62, -WIDE + 0.5] {
        slab(s, C(0x8b8d8c), south, [u - 0.05, u + 0.05], [-3.4, 10.4], [0.0, 0.1]);
    }
    // The metal roof, hipped at both ends, inside the parapets.
    let tin = C(0x97999a);
    let (eaves, ridge) = (
        [0.37, 0.37, END - 0.37, WIDE - 0.37],
        [4.4, WIDE / 2.0 - 0.05, END - 4.4, WIDE / 2.0 + 0.05],
    );
    SITE.hip(s, tin, eaves, ridge, [9.9, 11.25]);
    let seam = C(0x85888a);
    for i in 0..58 {
        let u = 4.6 + 0.42 * i as f32;
        if u < END - 4.6 {
            let rise = |v: f32| 9.92 + 1.35 * (v - 0.37) / (WIDE / 2.0 - 0.42);
            let far = WIDE / 2.0 - 0.07;
            SITE.slope(
                s,
                [seam; 2],
                &[
                    [u, rise(far), far],
                    [u + 0.04, rise(far), far],
                    [u + 0.04, rise(0.4), 0.4],
                    [u, rise(0.4), 0.4],
                ],
            );
            SITE.slope(
                s,
                [seam; 2],
                &[
                    [u, rise(far), WIDE - far],
                    [u + 0.04, rise(far), WIDE - far],
                    [u + 0.04, rise(0.4), WIDE - 0.4],
                    [u, rise(0.4), WIDE - 0.4],
                ],
            );
        }
    }
    // A skylight, a hatch, and the air conditioners along the west wall.
    SITE.cuboid(s, CREAM, [14.8, 18.4], [10.0, 10.95], [7.5, 8.8]);
    for u in [14.95, 16.1, 17.25] {
        SITE.cuboid(s, GLASS, [u, u + 1.0], [10.95, 10.97], [7.65, 8.65]);
    }
    SITE.cuboid(s, C(0xb0b0ab), [9.6, 11.2], [10.0, 10.9], [7.6, 8.7]);
    for u in [2.6, 4.2, 7.2, 8.6, 20.0, 21.7] {
        unit(s, [u, WIDE - 1.0], 9.95);
    }
    for at in UNITS {
        unit(s, at, map::ground(SITE.at(at[0], at[1])) - 0.05);
    }
}

/// An air conditioner, with its fan on top.
fn unit(s: &mut Scene, [u, v]: [f32; 2], y: f32) {
    SITE.cuboid(s, C(0x8f9391), [u - 0.4, u + 0.4], [y, y + 0.95], [v - 0.4, v + 0.4]);
    let at = SITE.at(u, v);
    drum(s, C(0x4b5052), [at.x, at.y], (y + 0.95, 0.3), (y + 0.97, 0.3), 12, 0.0);
}
