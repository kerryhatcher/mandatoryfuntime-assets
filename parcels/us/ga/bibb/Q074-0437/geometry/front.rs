//! The front on Poplar Street, the other walls and the roof.

use super::*;

const LINE: Ink = C(0x35363c);
const DARK: Ink = C(0x6d6e77);
const ROOF: Ink = C(0xd0cec6);
const WOOD: Ink = C(0x6b4129);
pub const PINK: Ink = C(0xc98ab4);
const BAND: f32 = 6.2;
/// The way in: from and to, how deep, where its door is, and the heads of both.
const WAY: [f32; 2] = [7.28, 8.9];
const DEEP: f32 = 1.05;
const DOOR: [f32; 2] = [7.62, 8.58];
const HEAD: f32 = 4.74;
/// The benches: from and to, and the pavement there.
const BENCHES: [([f32; 2], f32); 3] = [([1.65, 3.2], 2.16), ([3.6, 5.05], 2.215), ([5.15, 6.6], 2.265)];

pub fn door() -> Door {
    Door {
        id: "poplar_616_shusters",
        label: "Sprinkle Sparrow",
        hinge: SITE.p3(DOOR[1] - 0.01, FLOOR, DEEP),
        along: -SITE.0.u,
        into: SITE.0.v,
        width: 0.94,
        height: 2.36,
        mat: Mat::BrownShingle,
        panes: 1,
        open: false,
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    upper(s, f, WIDE, [1.2, 3.23, 5.7, 7.8], [0.0, 0.4]);
    slab(s, GREY, f, [0.0, 0.2], [FOOT, BAND], [-0.3, 0.0]);
    slab(s, GREY, f, [9.0, WIDE], [FOOT, BAND], [-0.3, 0.0]);
    slab(s, DARK, f, [8.98, WIDE + 0.02], [FOOT, 3.0], [-0.3, 0.03]);
    // The door to the flats, under ribbed metal.
    slab(s, BLACK, f, [0.2, 0.32], [FOOT, BAND], [-0.3, 0.0]);
    slab(s, BLACK, f, [1.28, 1.4], [FOOT, BAND], [-0.3, 0.0]);
    slab(s, C(0x55565c), f, [0.32, 1.28], [4.75, BAND], [-0.3, -0.08]);
    for i in 0..9 {
        let u = 0.38 + 0.105 * i as f32;
        slab(s, C(0x63646b), f, [u - 0.02, u + 0.02], [4.77, BAND], [-0.08, -0.05]);
    }
    slab(s, WOOD, f, [0.32, 1.28], [1.95, 4.7], [-0.3, -0.24]);
    slab(s, BLACK, f, [0.32, 1.28], [4.6, 4.75], [-0.3, -0.05]);
    slab(s, GLASS, f, [0.48, 1.12], [2.75, 4.45], [-0.24, -0.23]);
    slab(s, C(0xa7a294), f, [1.17, 1.21], [2.95, 3.25], [-0.24, -0.17]);
    slab(s, C(0x8e8b84), f, [0.2, 1.4], [FOOT, 1.95], [-0.3, 0.01]);
    // The black shop front.
    let bays = [[1.55, 3.2], [3.5, 5.1], [5.2, 6.9]];
    let mut holes = vec![Gap::new(
        (WAY[0] + WAY[1]) / 2.0,
        (WAY[1] - WAY[0]) / 2.0,
        [FOOT, 5.8],
        0.0,
    )];
    for [a, b] in bays {
        for y in [[3.25, 4.92], [5.1, 5.8]] {
            holes.push(Gap::new((a + b) / 2.0, (b - a) / 2.0, y, 0.0));
        }
    }
    brickwork(s, BLACK, f, [1.4, 9.0], [FOOT, BAND], 0.24, &holes);
    for w in &holes[1..] {
        slab(
            s,
            M(Mat::ClearGlass),
            f,
            [w.u - w.half, w.u + w.half],
            [w.foot, w.top()],
            [-0.17, -0.15],
        );
    }
    for [a, b] in bays {
        for y in [[2.35, 2.41], [2.95, 3.01]] {
            slab(s, LINE, f, [a, b], y, [0.0, 0.02]);
        }
        for u in [[a, a + 0.06], [b - 0.06, b]] {
            slab(s, LINE, f, u, [2.41, 2.95], [0.0, 0.02]);
        }
    }
    for u in [3.35, 7.09] {
        slab(s, C(0x303137), f, [u - 0.1, u + 0.1], [2.35, 6.1], [0.0, 0.05]);
    }

    for (word, u) in [("CANDY", 2.38), ("TRY A SCOOP", 4.3), ("CREAMERY", 6.05)] {
        s.letters(Mat::Trim, word, f.p(u, 4.62, -0.146), f.right, f.out, 0.02);
    }
    // The way in.
    let d = DEEP;
    for (g, u) in [
        (SITE.right(WAY[0]), [0.0, d - 0.05]),
        (SITE.left(WAY[1]), [0.05 - d, 0.0]),
    ] {
        slab(s, BLACK, g, u, [FLOOR - 0.1, 5.02], [-0.1, 0.0]);
    }
    let g = SITE.facing(d);
    slab(s, BLACK, g, [WAY[0] - 0.1, DOOR[0]], [FLOOR - 0.1, 5.02], [-0.05, 0.05]);
    slab(s, BLACK, g, [DOOR[1], WAY[1] + 0.1], [FLOOR - 0.1, 5.02], [-0.05, 0.05]);
    slab(s, BLACK, g, [DOOR[0], DOOR[1]], [HEAD, 5.02], [-0.05, 0.05]);
    slab(s, BLACK, f, [WAY[0], WAY[1]], [5.02, 5.1], [-d - 0.05, -0.01]);
    slab(s, M(Mat::ClearGlass), f, [WAY[0], WAY[1]], [5.1, 5.8], [-0.17, -0.15]);
    s.letters(Mat::Trim, "616", f.p(8.09, 5.06, 0.0), f.right, f.out, 0.014);
    SITE.slope(
        s,
        [C(0x8d877e); 2],
        &[
            [WAY[0], FLOOR + 0.012, 0.0],
            [WAY[1], FLOOR + 0.012, 0.0],
            [WAY[1], FLOOR + 0.012, d - 0.06],
            [WAY[0], FLOOR + 0.012, d - 0.06],
        ],
    );
    // The sign in its frame, with seven cones in a row, and the cone on the pier.
    slab(s, C(0x1f2023), f, [3.55, 6.9], [7.13, 7.72], [0.31, 0.47]);
    for u in [3.9, 6.5] {
        slab(s, C(0x1f2023), f, [u - 0.03, u + 0.03], [7.2, 7.5], [0.0, 0.31]);
    }

    slab(s, C(0x334455), f, [3.61, 6.84], [7.19, 7.66], [0.47, 0.475]);
    s.letters(
        Mat::Cream,
        "SPRINKLE SPARROW",
        f.p(5.225, 7.49, 0.48),
        f.right,
        f.out,
        0.024,
    );
    s.letters(
        Mat::Trim,
        "CANDY & CREAMERY",
        f.p(5.225, 7.28, 0.48),
        f.right,
        f.out,
        0.0125,
    );
    for side in [-1.0, 1.0] {
        for i in 0..4 {
            let u = 5.225 + side * (0.76 + 0.195 * i as f32);
            let ink = [C(0xffcc55), C(0xea849c), C(0x7ee3de)][i % 3];
            poly(
                s,
                ink,
                f,
                &[[u - 0.05, 7.25], [u - 0.01, 7.25], [u + 0.05, 7.33], [u + 0.01, 7.33]],
                0.48,
            );
        }
    }
    let c = f.p(9.15, 0.0, 0.32);
    slab(s, C(0x1f2023), f, [9.13, 9.17], [4.55, 4.59], [0.0, 0.3]);
    lathe(s, C(0xc98a4a), [c.x, c.z], &[(3.75, 0.01), (4.5, 0.18)], 12, 0.0);
    lathe(
        s,
        C(0xd0709c),
        [c.x, c.z],
        &[(4.45, 0.21), (4.55, 0.22), (4.68, 0.18), (4.78, 0.08), (4.81, 0.0)],
        12,
        0.0,
    );
    for u in [2.38, 4.3, 6.05, 8.1] {
        slab(s, C(0x17181a), f, [u - 0.015, u + 0.015], [6.02, 6.05], [0.0, 0.42]);
        let p = f.p(u, 0.0, 0.42);
        lathe(
            s,
            C(0x17181a),
            [p.x, p.z],
            &[(5.84, 0.15), (5.92, 0.1), (6.06, 0.03)],
            10,
            0.0,
        );
    }
    for (u, y) in BENCHES {
        bench(s, u, y);
    }
    rest(s);
}

/// A pink bench of slats, with its back to the shop.
fn bench(s: &mut Scene, [a, b]: [f32; 2], y: f32) {
    for v in [-0.6, -0.47, -0.34, -0.21] {
        SITE.cuboid(s, PINK, [a, b], [y + 0.42, y + 0.46], [v, v + 0.1]);
    }
    for h in [0.56, 0.7, 0.84] {
        SITE.cuboid(s, PINK, [a, b], [y + h, y + h + 0.1], [-0.13, -0.1]);
    }
    for u in [a + 0.1, b - 0.16] {
        SITE.cuboid(s, PINK, [u, u + 0.06], [y - 0.15, y + 0.42], [-0.57, -0.51]);
        SITE.cuboid(s, PINK, [u, u + 0.06], [y - 0.15, y + 0.92], [-0.1, -0.05]);
        SITE.cuboid(s, PINK, [u, u + 0.06], [y + 0.36, y + 0.42], [-0.51, -0.1]);
    }
}

/// Brick at the side over number 620, most of it painted white, the back, and a white roof with machines.
fn rest(s: &mut Scene) {
    let paints = Paints {
        brick: C(0x6d463b),
        cap: ROOF,
        roof: ROOF,
        frame: C(0xd3d2cc),
        glass: GLASS,
    };
    let windows: Vec<_> = [1.3, 3.4, 5.7, 7.8].map(|u| Gap::new(-u, 0.5, [7.6, 9.7], 0.12)).into();
    ROW.draw(s, &SITE, &paints, 12.95, &windows);
    slab(s, C(0x5b5148), SITE.behind(REAR), [-5.6, -4.5], [1.6, 3.8], [0.0, 0.05]);
    let f = SITE.right(WIDE);
    slab(s, C(0xb7babf), f, [3.6, REAR - 0.1], [8.0, 10.95], [0.0, 0.012]);
    slab(s, C(0xd3d2cc), f, [1.5, 2.7], [9.3, 11.0], [0.0, 0.03]);
    slab(s, GLASS, f, [1.6, 2.6], [9.4, 10.9], [0.03, 0.035]);
    for (u, v) in [(5.6, 13.0), (5.6, 14.2), (4.9, 15.4), (5.6, 16.6), (5.6, 17.8)] {
        let y = ROW.at(v);
        SITE.cuboid(
            s,
            C(0x8f9391),
            [u - 0.4, u + 0.4],
            [y - 0.02, y + 0.75],
            [v - 0.38, v + 0.38],
        );
    }
    for v in [12.7, 16.3] {
        let y = ROW.at(v);
        SITE.cuboid(s, C(0x4f5356), [6.3, 7.6], [y - 0.02, y + 0.25], [v, v + 0.6]);
    }
}
