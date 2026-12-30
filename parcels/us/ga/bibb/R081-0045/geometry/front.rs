//! The front on Martin Luther King Jr. Boulevard.

use super::*;

/// The ground at the front, and the top of the stone's foot.
const GROUND: f32 = -5.45;
/// The end parts stand forward a little, as far in as this.
const WING: f32 = 3.05;
const OUT: f32 = 0.1;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    stone(s, f);
    shop(s, f);
    let half = PLAN[2];
    for side in [-1.0, 1.0] {
        let g = |a: f32, b: f32| if side > 0.0 { [a, b] } else { [-b, -a] };
        slab(s, M(Mat::RedBrick), f, g(WING, half), [STONE, 10.1], [0.0, OUT]);
    }
    let wing = f.moved(0.0, 0.0, OUT);
    for (sill, top) in [(0.8, 3.35), (4.4, 6.8)] {
        for u in [-4.85, 4.85] {
            boarded(s, wing, u, 0.72, [sill, top]);
            lintel(s, wing, u, 0.72, top);
        }
        for u in [-1.95, 0.0, 1.95] {
            boarded(s, f, u, 0.65, [sill, top]);
        }
        // One long stone over the three in the middle, with ears that hang beside each window.
        slab(s, CREAM, f, [-2.95, 2.95], [top, top + 0.45], [0.0, 0.06]);
        for u in [-2.78, -0.975, 0.975, 2.78] {
            slab(s, CREAM, f, [u - 0.17, u + 0.17], [top - 0.5, top], [0.0, 0.06]);
        }
    }
    // One window has lost its paint.
    slab(s, C(0x39424d), f, [-2.55, -1.35], [4.5, 6.7], [0.05, 0.065]);
    for u in [-5.2, -4.1, 4.1, 5.2] {
        boarded(s, wing, u, 0.48, [8.0, 9.8]);
    }
    for u in [-1.88, -0.63, 0.63, 1.88] {
        boarded(s, f, u, 0.45, [8.0, 9.8]);
    }
    // A thin course under the top windows, broken by their sills.
    for (g, a, b) in [(wing, -half, -WING), (f, -WING, WING), (wing, WING, half)] {
        slab(s, C(0x5f2f28), g, [a, b], [7.58, 7.74], [0.0, 0.08]);
    }
    cornice(s, f);
}

fn lintel(s: &mut Scene, f: Face, u: f32, half: f32, top: f32) {
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.34, u + half + 0.34],
        [top, top + 0.45],
        [0.0, 0.06],
    );
    for x in [u - half - 0.17, u + half + 0.17] {
        slab(s, CREAM, f, [x - 0.17, x + 0.17], [top - 0.5, top], [0.0, 0.06]);
    }
}

fn stone(s: &mut Scene, f: Face) {
    let half = PLAN[2];
    let d = [0.0, OUT];
    // Round each arch: a pier on both sides, and the stone over the curve.
    for side in [-1.0f32, 1.0] {
        let middle = side * 5.0;
        let (a, b) = (side * WING, side * half);
        let (low, high) = (a.min(b), a.max(b));
        let (r, spring) = (0.95, -2.15);
        slab(s, LIMESTONE, f, [low, middle - r], [FOOT, -0.75], d);
        slab(s, LIMESTONE, f, [middle + r, high], [FOOT, -0.75], d);
        slab(s, LIMESTONE, f, [middle - r, middle + r], [FOOT, GROUND + 0.45], d);
        let line = arch(middle, r, spring, r, 12);
        for w in line.windows(2) {
            if (w[0][0] - w[1][0]).abs() > 0.001 {
                prism(s, LIMESTONE, f, &[w[0], w[1], [w[1][0], -0.75], [w[0][0], -0.75]], d);
            }
        }
        let outer: Vec<_> = line
            .iter()
            .map(|&[x, y]| [middle + (x - middle) * 1.12, spring + (y - spring) * 1.12])
            .collect();
        band(s, CREAM, f, &line, &outer, [OUT, OUT + 0.04]);
        slab(
            s,
            CREAM,
            f,
            [middle - 0.14, middle + 0.14],
            [-1.15, -0.72],
            [OUT, OUT + 0.12],
        );
        // The glass in it.
        poly(s, M(Mat::Glass), f, &line, 0.03);
        slab(
            s,
            M(Mat::Glass),
            f,
            [middle - r, middle + r],
            [GROUND + 0.45, spring],
            [0.0, 0.03],
        );
        slab(s, C(0x5a4433), f, [middle - r, middle + r], [-2.85, -2.7], [0.03, 0.08]);
        if side > 0.0 {
            // A narrow door stands in the south arch.
            for x in [-0.6, 0.6] {
                slab(
                    s,
                    C(0x5a4433),
                    f,
                    [middle + x - 0.05, middle + x + 0.05],
                    [GROUND + 0.45, -2.85],
                    [0.03, 0.08],
                );
            }
        }
    }
    // The courses over the arches: a ledge, a plain band, and a second ledge under the bricks.
    slab(
        s,
        LIMESTONE,
        f,
        [-half - 0.08, half + 0.08],
        [-0.75, -0.55],
        [0.0, 0.32],
    );
    slab(s, LIMESTONE, f, [-half, half], [-0.55, 0.45], [0.0, OUT + 0.03]);
    slab(s, LIMESTONE, f, [-half - 0.04, half + 0.04], [0.45, STONE], [0.0, 0.25]);
    slab(s, C(0x6b5b3f), f, [-1.75, 1.65], [-0.45, 0.2], [OUT + 0.03, OUT + 0.08]);
}

/// The shop front between the arches: leaded glass over a bar, tall panes, and a pair of doors.
fn shop(s: &mut Scene, f: Face) {
    let (bronze, dark) = (C(0x4d3a2a), M(Mat::Glass));
    slab(s, dark, f, [-WING, WING], [GROUND + 0.35, -0.75], [0.0, 0.03]);
    slab(s, LIMESTONE, f, [-WING, -0.85], [FOOT, GROUND + 0.35], [0.0, 0.08]);
    slab(s, LIMESTONE, f, [0.85, WING], [FOOT, GROUND + 0.35], [0.0, 0.08]);
    slab(s, bronze, f, [-WING, WING], [-2.25, -2.05], [0.03, 0.12]);
    slab(s, C(0x6e3b30), f, [-WING, WING], [-0.95, -0.8], [0.03, 0.2]);
    for i in 1..16 {
        let u = -WING + 2.0 * WING * i as f32 / 16.0;
        slab(s, C(0x59605e), f, [u - 0.012, u + 0.012], [-2.05, -0.95], [0.03, 0.045]);
    }
    for u in [-WING + 0.05, -0.9, 0.9, WING - 0.05] {
        slab(s, bronze, f, [u - 0.05, u + 0.05], [GROUND + 0.35, -2.25], [0.03, 0.12]);
    }
    // The doors.
    slab(s, bronze, f, [-0.85, 0.85], [GROUND + 0.02, -2.7], [0.03, 0.06]);
    for u in [-0.41, 0.41] {
        slab(s, dark, f, [u - 0.28, u + 0.28], [GROUND + 0.5, -2.95], [0.06, 0.08]);
    }
    slab(s, C(0x8a7a45), f, [-0.012, 0.012], [GROUND + 0.02, -2.7], [0.06, 0.09]);
    // A gilt crest over them.
    slab(s, C(0x9a8a4a), f, [-0.95, 0.95], [-2.05, -1.85], [0.045, 0.16]);
    prism(
        s,
        C(0x9a8a4a),
        f,
        &[[-0.7, -1.85], [0.7, -1.85], [0.25, -1.62], [0.0, -1.5], [-0.25, -1.62]],
        [0.045, 0.1],
    );
}

/// The cornice goes round the corners: for 5 m on the north side, and for one on the south.
fn cornice(s: &mut Scene, f: Face) {
    let half = PLAN[2];
    let north = SITE.left(-half);
    let south = SITE.right(half);
    for (face, a, b, corner) in [
        (f, -half, half, true),
        (north, -5.0, 0.0, false),
        (south, 0.0, 1.0, false),
    ] {
        for (y, out) in [
            ([10.1, 10.3], 0.2),
            ([10.3, 10.75], 0.14),
            ([10.95, 11.12], 0.62),
            ([11.12, 11.3], 0.75),
            ([11.3, 11.42], 0.85),
        ] {
            let more = if corner { out } else { 0.0 };
            slab(s, CREAM, face, [a - more, b + more], y, [0.0, out]);
        }
        slab(s, CREAM, face, [a, b], [10.75, 10.95], [0.0, 0.3]);
        let count = ((b - a) / 0.34).round() as usize;
        for i in 0..count {
            let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
            slab(s, CREAM, face, [u - 0.09, u + 0.09], [10.76, 10.94], [0.3, 0.5]);
            slab(s, CREAM, face, [u - 0.06, u + 0.06], [10.32, 10.5], [0.14, 0.24]);
        }
    }
    // Rusty metal along the top of the wall.
    slab(
        s,
        C(0x7a3529),
        f,
        [-half - 0.03, half + 0.03],
        [TOP, TOP + 0.06],
        [-0.44, 0.06],
    );
}
