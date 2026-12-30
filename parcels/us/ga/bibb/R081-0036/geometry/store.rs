//! The tire store: a glass front under a white band, a long shop behind it, and the wing with yellow letters.

use super::*;

pub const FRONT: [f32; 4] = [SOUTH, 0.2, 35.6, 20.4];
pub const REAR: [f32; 4] = [SOUTH, 20.4, 35.6, 63.9];
pub const WING: [f32; 4] = [35.6, 9.3, 58.2, 25.8];

const SIGN: [f32; 2] = [40.1, -2.5];

pub fn build(m: &mut Model) {
    firm(m, Mat::RedBrick, [SOUTH + 0.02, 0.7, 35.6, 20.4], [FOOT, -0.25]);
    firm(m, Mat::GreyBrick, [SOUTH + 0.02, 20.4, 35.6, 63.9], [FOOT, 0.4]);
    firm(m, Mat::RedBrick, [35.6, 9.3, 58.2, 25.8], [FOOT, -0.25]);
    // The white band over the front, which goes out past the glass, and the low wall below that.
    firm(m, Mat::Trim, [SOUTH + 0.02, -0.9, 36.0, 0.68], [-1.95, -0.05]);
    firm(m, Mat::Trim, [35.6, 0.68, 36.0, 9.0], [-1.95, -0.05]);
    firm(m, Mat::GreyBrick, [SOUTH + 0.02, 0.3, 35.62, 0.7], [FOOT, -4.75]);
    for u in [24.0, 28.5, 33.0] {
        m.light(SITE.at(u, -0.6), -2.4, 24_000.0, 7.0);
    }
    // The tall sign by the street on its two posts.
    for d in [-0.75, 0.75] {
        firm(
            m,
            Mat::Trim,
            [SIGN[0] - 0.09, SIGN[1] + d - 0.09, SIGN[0] + 0.09, SIGN[1] + d + 0.09],
            [FOOT, 0.7],
        );
    }
    firm(
        m,
        Mat::Trim,
        [SIGN[0] - 0.2, SIGN[1] - 1.6, SIGN[0] + 0.2, SIGN[1] + 1.6],
        [0.7, 1.9],
    );
}

/// A garage door of steel strips with a row of small panes.
fn garage(s: &mut Scene, f: Face, u: f32, ground: f32) {
    slab(
        s,
        C(0xb7b9b8),
        f,
        [u - 1.55, u + 1.55],
        [ground, ground + 3.1],
        [0.0, 0.02],
    );
    for i in 0..6 {
        let y = ground + 0.05 + 0.5 * i as f32;
        slab(s, C(0xd8d9d6), f, [u - 1.45, u + 1.45], [y, y + 0.46], [0.02, 0.04]);
        if i == 3 {
            for k in 0..4 {
                let a = u - 1.25 + 0.65 * k as f32;
                slab(s, C(0x27303a), f, [a, a + 0.52], [y + 0.08, y + 0.38], [0.04, 0.055]);
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    // Dark glass between thin posts across the front, and round its south end.
    let f = SITE.facing(0.7);
    slab(s, C(0x2b3640), f, [SOUTH + 0.1, 35.5], [-4.75, -1.95], [0.0, 0.03]);
    for i in 0..=8 {
        let u = SOUTH + 0.12 + (14.1 / 8.0) * i as f32;
        slab(s, C(0x9aa0a4), f, [u - 0.03, u + 0.03], [-4.75, -1.95], [0.03, 0.09]);
    }
    slab(s, C(0x9aa0a4), f, [SOUTH + 0.1, 35.5], [-2.65, -2.6], [0.03, 0.08]);
    // One of the panes is the door.
    slab(s, C(0x9aa0a4), f, [28.5, 29.7], [-4.98, -4.75], [0.41, 0.43]);
    slab(s, C(0xb9bdc0), f, [29.45, 29.5], [-4.1, -3.5], [0.03, 0.12]);
    let end = SITE.right(35.6);
    slab(s, C(0x2b3640), end, [0.9, 8.8], [-4.6, -1.95], [0.0, 0.03]);
    for i in 0..5 {
        let v = 0.95 + 1.95 * i as f32;
        slab(s, C(0x9aa0a4), end, [v - 0.03, v + 0.03], [-4.6, -1.95], [0.03, 0.09]);
    }
    // The board on the band, in plain letters.
    let f = SITE.facing(-0.9);
    slab(s, C(0x2f7a4a), f, [24.4, 28.6], [-1.75, -0.3], [0.0, 0.14]);
    s.letters(Mat::Trim, "RAFFIELD", f.p(26.5, -0.95, 0.15), f.right, f.out, 0.055);
    s.letters(Mat::Lemon, "TIRE MASTER", f.p(26.5, -1.5, 0.15), f.right, f.out, 0.045);
    for (d, turn) in [(0.2, 1.0), (-0.2, -1.0)] {
        let f = if turn > 0.0 {
            SITE.right(SIGN[0] + d)
        } else {
            SITE.left(SIGN[0] + d)
        };
        slab(
            s,
            C(0x2c4a7c),
            f,
            [turn * SIGN[1] - 1.5, turn * SIGN[1] + 1.5],
            [0.8, 1.8],
            [0.0, 0.03],
        );
        s.letters(
            Mat::Yellow,
            "TIRES",
            f.p(turn * SIGN[1], 1.08, 0.035),
            f.right,
            f.out,
            0.07,
        );
    }
    // The south wall of the wing: brown brick and yellow words.
    let south = SITE.right(58.2);
    slab(s, C(0x7b6250), south, [9.3, 25.8], [FOOT, -0.25], [0.0, 0.03]);
    s.letters(
        Mat::Yellow,
        "AUTO SERVICE CENTER",
        south.p(17.2, -1.55, 0.04),
        south.right,
        south.out,
        0.12,
    );
    let west = SITE.facing(9.3);
    slab(s, C(0x7b6250), west, [36.05, 58.2], [FOOT, -0.25], [0.0, 0.03]);
    let west = west.moved(0.0, 0.0, 0.03);
    for (k, u) in [40.0, 44.6, 49.2, 53.8].into_iter().enumerate() {
        garage(s, west, u, -5.0 - 0.1 * k as f32);
    }
    let east = SITE.behind(25.8);
    for u in [41.0, 46.0, 51.0] {
        garage(s, east, -u, -5.05);
    }
    // The back of the long shop: two wide doors to the yard, and small high windows.
    let yard = SITE.right(35.6);
    for v in [31.0, 36.5] {
        garage(s, yard, v, -4.95);
    }
    for i in 0..5 {
        let v = 42.0 + 4.4 * i as f32;
        slab(s, C(0x9aa0a4), yard, [v - 0.75, v + 0.75], [-2.4, -1.4], [0.0, 0.05]);
        slab(
            s,
            C(0x27303a),
            yard,
            [v - 0.68, v + 0.68],
            [-2.33, -1.47],
            [0.05, 0.065],
        );
    }
    // Flat roofs with pale edges.
    for (r, y, roof, edge) in [
        (FRONT, -0.1, 0xcfcabd, 0xe2dfd6),
        (REAR, 0.5, 0x7f7f7a, 0xc4c6c4),
        (WING, -0.1, 0xc2bbab, 0xe2dfd6),
    ] {
        let v0 = if r[1] < 1.0 { 0.68 } else { r[1] };
        SITE.cuboid(
            s,
            C(roof),
            [r[0] + 0.05, r[2] - 0.05],
            [y - 0.16, y],
            [v0 + 0.05, r[3] - 0.05],
        );
        for (u, v) in [
            ([r[0], r[2] + 0.04], [v0, v0 + 0.2]),
            ([r[0], r[2] + 0.04], [r[3] - 0.2, r[3] + 0.04]),
            ([r[2] - 0.2, r[2] + 0.04], [v0 + 0.2, r[3] - 0.2]),
        ] {
            SITE.cuboid(s, C(edge), u, [y - 0.2, y + 0.17], v);
        }
    }
    SITE.cuboid(s, M(Mat::PaintGrey), [23.2, 24.6], [-0.12, 1.1], [14.8, 16.6]);
    for [u, v] in [[24.5, 30.6], [27.6, 53.5], [33.6, 28.0]] {
        SITE.cuboid(
            s,
            M(Mat::Metal),
            [u - 0.35, u + 0.35],
            [0.48, 1.0],
            [v - 0.35, v + 0.35],
        );
    }
}
