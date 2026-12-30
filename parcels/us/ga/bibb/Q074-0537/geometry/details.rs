//! Upper masonry, spire and the three groups of pipes under the organ arch.
use super::super::st_joseph_church::shapes::{arch, band, bar, drum, poly, slab};
use super::{C, HOME};
use crate::city::Scene;

pub(super) fn draw(s: &mut Scene) {
    let site = HOME.site();
    let y = HOME.floor;
    let slate = C(0x50555b);
    let buff = C(0xd4bf9b);
    let white = C(0xf6f3eb);
    let turn = std::f32::consts::FRAC_PI_4 + HOME.at[2].to_radians();
    let tower = site.at(3.255, 3.125).to_array();
    drum(s, slate, tower, (y + 18.3, 4.34), (y + 29.3, 0.01), 4, turn);
    drum(s, C(0x3e3a34), tower, (y + 29.2, 0.065), (y + 29.92, 0.015), 8, turn);
    for u in [0.43, 6.08] {
        for v in [0.43, 5.82] {
            let p = site.at(u, v).to_array();
            drum(s, buff, p, (y + 18.28, 0.6), (y + 18.88, 0.6), 4, turn);
            drum(s, slate, p, (y + 18.88, 0.68), (y + 19.75, 0.01), 4, turn);
        }
    }
    let east = site.at(18.08, 6.14).to_array();
    drum(s, slate, east, (y + 10.95, 1.67), (y + 13.42, 0.02), 16, turn);
    drum(s, C(0x342d27), east, (y + 13.4, 0.042), (y + 14.18, 0.03), 6, turn);
    let front = site.facing(0.0).moved(0.0, y, 0.0);
    let west = site.left(0.0).moved(0.0, y, 0.0);
    for (face, a, b) in [(front, 0.0, 6.51), (west, -6.25, 0.0)] {
        for h in [4.48, 7.32, 7.72, 12.93, 17.91] {
            slab(s, buff, face, [a - 0.06, b + 0.06], [h, h + 0.21], [-0.015, 0.14]);
        }
        for u in [2.14, 4.36] {
            let x = if a < 0.0 { -u } else { u };
            band(
                s,
                buff,
                face,
                &arch(x, 0.72, 16.55, 0.72, 12),
                &arch(x, 0.87, 16.55, 0.87, 12),
                [0.01, 0.13],
            );
        }
    }
    for (v, u, r, h) in [(0.0, 3.26, 1.85, 2.56), (1.98, 8.09, 1.37, 2.48)] {
        let f = site.facing(v).moved(0.0, y, 0.0);
        band(
            s,
            white,
            f,
            &arch(u, r - 0.09, h, 1.16, 18),
            &arch(u, r, h, 1.25, 18),
            [-0.02, 1.48],
        );
        poly(s, white, f, &arch(u, r, h, 1.25, 18), 1.49);
    }
    for sign in [-1.0, 1.0] {
        bar(
            s,
            buff,
            front,
            [3.26, 4.39],
            [3.26 + sign * 2.18, 2.62],
            0.21,
            [0.01, 0.19],
        );
    }
    let sign = site.facing(-5.6).moved(0.0, y, 0.0);
    slab(s, white, sign, [-1.4, 0.2], [-0.89, 0.2], [0.01, 0.06]);
    for side in [-1.0, 1.0] {
        bar(
            s,
            slate,
            sign,
            [-0.6, 0.85],
            [-0.6 + side * 1.14, 0.36],
            0.1,
            [-0.64, 0.05],
        );
    }
    let case = site.facing(28.94).moved(0.0, y, 0.0);
    let oak = C(0x875337);
    let ivory = C(0xeae1ce);
    poly(s, C(0x352e2b), case, &arch(10.3, 3.32, 4.47, 3.32, 32), 0.04);
    band(
        s,
        ivory,
        case,
        &arch(10.3, 3.32, 4.47, 3.32, 32),
        &arch(10.3, 3.6, 4.47, 3.6, 32),
        [0.0, 0.24],
    );
    for x in [6.84, 13.76] {
        slab(s, ivory, case, [x - 0.14, x + 0.14], [0.0, 4.47], [0.0, 0.24]);
    }
    for (x, n, h) in [(8.39, 2, 5.49), (10.3, 4, 6.9), (12.21, 2, 5.49)] {
        for k in -n..=n {
            let u = x + 0.245 * k as f32;
            let top = h - 0.23 * (k as f32).abs();
            let p = site.at(u, 28.36).to_array();
            drum(s, C(0xb9a47d), p, (y + 2.2, 0.107), (y + top, 0.107), 10, 0.0);
            drum(
                s,
                C(0x57514a),
                p,
                (y + top + 0.002, 0.081),
                (y + top + 0.006, 0.081),
                10,
                0.0,
            );
        }
        let extent = (n as f32 + 0.58) * 0.245;
        slab(
            s,
            oak,
            case,
            [x - extent, x + extent],
            [h - 1.29, h - 1.14],
            [0.63, 0.76],
        );
        for side in [-1.0, 1.0] {
            let end = x + side * extent;
            slab(s, oak, case, [end - 0.046, end + 0.046], [2.18, h - 0.86], [0.34, 0.78]);
            bar(s, oak, case, [end, h - 0.86], [x, h + 0.21], 0.115, [0.32, 0.8]);
        }
    }
}
