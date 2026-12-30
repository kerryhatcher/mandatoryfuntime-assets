//! The front on Second Street, the back and the roof.

use super::*;

const PALE: Ink = C(0xb5ad98);
const SHADE: Ink = C(0x978f7b);
const BLACK: Ink = C(0x1b1b1d);
const CLOTH: [Ink; 2] = [C(0x222225), C(0x18181a)];
const GLASS: Ink = C(0x3c464e);
const MEMBRANE: Ink = C(0xcfcbc0);
pub const TOP: f32 = 7.1;
const HEAD: f32 = 4.0;

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let ([a, b], [c, d], deep) = ROW.doorways[0];
    slab(s, PALE, f, [0.0, WIDE], [HEAD, TOP - 0.7], [-0.3, 0.0]);
    cornice(
        s,
        f,
        [0.0, WIDE],
        &Cornice {
            y: [6.35, TOP],
            out: 0.38,
            board: PALE,
            shelf: PALE,
            brackets: Some((SHADE, 0.3, 0.1)),
            teeth: None,
        },
    );
    slab(s, SHADE, f, [0.0, WIDE], [4.95, 5.08], [0.0, 0.07]);
    // The board of the sign, with a diamond on it.
    slab(s, BLACK, f, [2.35, 4.6], [5.15, 6.3], [0.0, 0.06]);
    prism(
        s,
        C(0x8a8a86),
        f,
        &[[2.75, 5.72], [3.475, 5.2], [4.2, 5.72], [3.475, 6.25]],
        [0.06, 0.066],
    );
    prism(
        s,
        BLACK,
        f,
        &[[2.83, 5.72], [3.475, 5.26], [4.12, 5.72], [3.475, 6.19]],
        [0.06, 0.072],
    );
    slab(s, BLACK, f, [2.45, 4.5], [5.62, 5.88], [0.06, 0.078]);
    s.letters(Mat::Trim, "REDEMPTION", f.p(3.475, 5.75, 0.085), f.right, f.out, 0.031);
    // Piers, and the shop front with its doorway set back.
    for u in [[0.0, 0.5], [WIDE - 0.5, WIDE]] {
        slab(s, PALE, f, u, [FOOT, HEAD], [-0.3, 0.0]);
    }
    let coat = Coat {
        post: PALE,
        frame: PALE,
        field: SHADE,
        line: PALE,
        rim: PALE,
        glass: GLASS,
    };
    let y = Levels {
        foot: FOOT + 0.6,
        sill: 2.05,
        bar: HEAD,
        head: HEAD,
    };
    let set = -0.08;
    let step = Levels {
        foot: ROW.stoop,
        sill: 2.05,
        bar: HEAD,
        head: HEAD,
    };
    shopfront(s, f, [0.5, set], y, coat, &[(Bay::Glass, a - 0.5, set)]);
    shopfront(
        s,
        f,
        [a, set],
        step,
        coat,
        &[
            (Bay::Glass, c - a, -deep),
            (Bay::Door, d - c, -deep),
            (Bay::Glass, b - d, set),
        ],
    );
    shopfront(s, f, [b, set], y, coat, &[(Bay::Glass, WIDE - 0.5 - b, set)]);
    s.letters(
        Mat::Trim,
        "487",
        f.p((c + d) / 2.0, 3.72, 0.03 - deep),
        f.right,
        f.out,
        0.025,
    );
    slab(s, SHADE, f, [a, b], [FOOT + 0.5, ROW.stoop - 0.01], [-0.3, -0.02]);
    SITE.level(
        s,
        C(0x9a978f),
        &[[a, 0.0], [b, 0.0], [d, deep], [c, deep]],
        HEAD - 0.01,
        false,
    );
    awning(s, f);
    rest(s);
}

/// A black awning with closed ends.
fn awning(s: &mut Scene, f: Face) {
    let (a, b, far) = (0.12, WIDE - 0.12, 1.15);
    let (high, low, hem) = (4.93, 3.95, 3.68);
    // Its upper side is round.
    let line = [[0.02, high], [0.45, high - 0.12], [0.85, high - 0.45], [far, low]];
    for w in line.windows(2) {
        SITE.slope(
            s,
            CLOTH,
            &[
                [a, w[0][1], -w[0][0]],
                [b, w[0][1], -w[0][0]],
                [b, w[1][1], -w[1][0]],
                [a, w[1][1], -w[1][0]],
            ],
        );
    }
    slab(s, CLOTH[0], f, [a, b], [hem, low], [far - 0.02, far]);
    for u in [a, b] {
        for (own, way) in [(SITE.right(u), -1.0), (SITE.left(u), 1.0)] {
            let mut ends: Vec<_> = line.iter().map(|[d, y]| [d * way, *y]).collect();
            ends.extend([[far * way, hem], [0.02 * way, hem]]);
            poly(s, CLOTH[1], own, &ends, 0.001);
        }
    }
}

fn rest(s: &mut Scene) {
    let paints = Paints {
        brick: C(0x7d4f3f),
        cap: C(0xb9b5aa),
        roof: MEMBRANE,
        frame: C(0xc4bfb0),
        glass: GLASS,
    };
    ROW.sides(s, &SITE, &paints, TOP, &[]);
    // The roof falls to a wall across it, and is lower behind that.
    let (wall, a, b) = (15.6, 0.3, WIDE - 0.3);
    SITE.slope(
        s,
        [MEMBRANE; 2],
        &[[a, 6.95, 0.3], [b, 6.95, 0.3], [b, 5.35, wall], [a, 5.35, wall]],
    );
    SITE.slope(
        s,
        [MEMBRANE; 2],
        &[
            [a, 5.1, wall + 0.25],
            [b, 5.1, wall + 0.25],
            [b, 4.6, REAR - 0.28],
            [a, 4.6, REAR - 0.28],
        ],
    );
    SITE.cuboid(s, paints.brick, [a, b], [4.6, 5.75], [wall, wall + 0.25]);
    SITE.cuboid(s, paints.cap, [a, b], [5.75, 5.81], [wall - 0.03, wall + 0.28]);
    for [u, v, r, h] in [
        [5.5, 2.3, 0.3, 7.2],
        [2.0, 17.6, 0.35, 5.7],
        [5.7, 21.0, 0.5, 5.7],
        [0.9, 21.2, 0.45, 5.5],
        [5.9, 25.0, 0.4, 5.3],
    ] {
        SITE.cuboid(s, C(0x8f9391), [u - r, u + r], [ROW.at(v) - 0.6, h], [v - r, v + r]);
    }
    let f = SITE.behind(REAR);
    slab(s, C(0x5b5f60), f, [-3.2, -2.2], [1.5, 3.6], [0.0, 0.05]);
    slab(s, C(0x474a4b), f, [-3.12, -2.28], [1.52, 3.5], [0.05, 0.058]);
}
