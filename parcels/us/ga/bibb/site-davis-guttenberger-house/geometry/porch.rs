//! The porch: thin posts in pairs, brackets of pierced wood, a frieze of slanting slats, and a rail in two tiers.

use super::*;

/// The line of the posts, from the left end round to the right end.
const POSTS: [[f32; 2]; 7] = [
    [-5.6, 6.4],
    [-5.6, 4.95],
    [-3.6, 2.92],
    [-0.65, 2.92],
    [2.6, 2.92],
    [4.6, 4.92],
    [4.6, 7.68],
];
/// The part between the posts where the steps come up.
const OPEN: usize = 3;
const BEAM: f32 = 53.62;

pub fn draw(s: &mut Scene) {
    for (i, w) in POSTS.windows(2).enumerate() {
        let (f, half) = between(w[0], w[1]);
        side(s, f, half);
        if i != OPEN {
            rail(s, f, half);
        }
    }
    run(s, CREAM, &POSTS, [-0.08, 0.08], [BEAM, 53.82]);
    // The edge of the roof and the boards under it.
    run(s, CREAM, &POSTS, [-0.08, 0.5], [53.82, 53.98]);
    run(
        s,
        CREAM,
        &offset(&POSTS, 0.17),
        [0.0, 0.03],
        [FLOOR - 0.25, FLOOR - 0.13],
    );
    for deck in decks() {
        let ceiling: Vec<Vec3> = deck.iter().map(|&[x, z]| Vec3::new(x, 53.785, z)).collect();
        sheet3(s, C(0x8fa6a6), &ceiling, ceiling[0] - Vec3::Y * 500.0);
    }
    brackets(s);
    // A lantern hangs before the door.
    let p = at(MIDDLE, 4.6).to_array();
    drum(s, M(Mat::Charcoal), p, (53.2, 0.012), (53.8, 0.012), 4, 0.0);
    drum(s, M(Mat::LitGlass), p, (52.8, 0.07), (53.1, 0.1), 6, 0.0);
    drum(s, M(Mat::Charcoal), p, (53.1, 0.12), (53.22, 0.02), 6, 0.0);
    // The rail of the steps stands on the brick at their left.
    let (low, high) = (p3(MIDDLE - 1.74, 50.75, 0.7), p3(MIDDLE - 1.74, 51.2, 2.6));
    for (p, foot) in [(low, 49.95), (high, FLOOR)] {
        drum(s, M(Mat::Charcoal), [p.x, p.z], (foot, 0.02), (p.y, 0.02), 6, 0.0);
    }
    let f = left(MIDDLE - 1.74);
    bar(
        s,
        M(Mat::Charcoal),
        f,
        [-2.6, 51.2],
        [-0.7, 50.75],
        0.05,
        [-0.025, 0.025],
    );
    // The plain porch beside the kitchen.
    for v in [20.0, 21.7, 23.3] {
        cuboid(s, CREAM, [0.94, 1.06], [49.0, 53.5], [v - 0.06, v + 0.06]);
    }
    cuboid(s, CREAM, [0.92, 1.08], [53.35, 53.5], [19.3, 23.4]);
}

/// Between two pairs of posts: a post and a bracket at each end, and the frieze.
fn side(s: &mut Scene, f: Face, half: f32) {
    let thick = [-0.045, 0.045];
    let wide = (half * 0.42).min(0.52);
    for way in [-1.0_f32, 1.0] {
        let span = |a: f32, b: f32| {
            let (a, b) = (way * (half - a), way * (half - b));
            [a.min(b), a.max(b)]
        };
        slab(s, CREAM, f, span(0.05, 0.16), [FLOOR, BEAM], thick);
        slab(s, CREAM, f, span(0.03, 0.18), [FLOOR, FLOOR + 0.2], [-0.065, 0.065]);
        slab(s, CREAM, f, span(0.03, 0.18), [52.3, 52.38], [-0.065, 0.065]);
        // The bracket is a board that widens upward, with a net of sticks and spindles over it.
        let u = |a: f32| way * (half - a);
        let mut board = vec![
            [u(0.16), 52.38],
            [u(0.24), 52.38],
            [u(0.16 + wide), 52.78],
            [u(0.16 + wide), 52.86],
            [u(0.16), 52.86],
        ];
        if way > 0.0 {
            board.reverse();
        }
        prism(s, CREAM, f, &board, thick);
        for k in 0..3 {
            let a = 0.2 + wide * (k as f32 + 0.4) / 3.0;
            slab(
                s,
                SHADE,
                f,
                span(a, a + 0.035),
                [52.62 + k as f32 * 0.05, 52.84],
                [0.045, 0.055],
            );
        }
        slab(s, CREAM, f, span(0.16, 0.16 + wide), [53.14, 53.2], thick);
        for k in 0..3 {
            let a = 0.16 + wide * (k as f32 + 1.0) / 3.0;
            slab(s, CREAM, f, span(a - 0.05, a), [52.86, BEAM], thick);
            let middle = 0.16 + wide * (k as f32 + 0.42) / 3.0;
            for v in [[52.86, 53.14], [53.2, BEAM]] {
                slab(s, CREAM, f, span(middle - 0.02, middle + 0.02), v, [-0.02, 0.02]);
                let y = (v[0] + v[1]) / 2.0;
                slab(
                    s,
                    CREAM,
                    f,
                    span(middle - 0.035, middle + 0.035),
                    [y - 0.05, y + 0.05],
                    [-0.035, 0.035],
                );
            }
        }
    }
    // The frieze: slats that lean toward the middle from both sides.
    let end = half - 0.16 - wide;
    if end < 0.15 {
        return;
    }
    slab(s, CREAM, f, [-end, end], [53.2, 53.26], thick);
    let count = ((end - 0.1) / 0.13) as usize;
    for way in [-1.0_f32, 1.0] {
        for i in 0..count {
            let u = way * (0.24 + i as f32 * 0.13).min(end - 0.02);
            bar(s, CREAM, f, [u, 53.26], [u - way * 0.24, BEAM], 0.04, [-0.02, 0.02]);
        }
    }
}

fn rail(s: &mut Scene, f: Face, half: f32) {
    let end = half - 0.16;
    for (y, tall, thick) in [(51.28, 0.07, 0.055), (51.02, 0.05, 0.035), (50.62, 0.05, 0.035)] {
        slab(s, CREAM, f, [-end, end], [y - tall, y], [-thick, thick]);
    }
    let count = ((end * 2.0) / 0.16) as usize;
    for i in 0..count {
        let u = -end + (i as f32 + 0.5) * end * 2.0 / count as f32;
        slab(s, CREAM, f, [u - 0.018, u + 0.018], [50.62, 50.97], [-0.018, 0.018]);
        slab(s, CREAM, f, [u - 0.032, u + 0.032], [50.7, 50.84], [-0.032, 0.032]);
        if i % 3 == 1 {
            slab(s, CREAM, f, [u - 0.03, u + 0.03], [51.02, 51.21], [-0.025, 0.025]);
        }
    }
}

/// Curved arms that hold the edge of the roof, three at each corner.
fn brackets(s: &mut Scene) {
    let arm = |s: &mut Scene, p: Vec2, out: Vec2| {
        let f = Face::new(p3(p.x, 0.0, p.y), turned(out).cross(Vec3::Y));
        prism(
            s,
            CREAM,
            f,
            &[
                [0.05, 53.1],
                [0.11, 53.1],
                [0.14, 53.36],
                [0.24, 53.56],
                [0.44, 53.7],
                [0.44, 53.82],
                [0.05, 53.82],
            ],
            [-0.03, 0.03],
        );
    };
    for (i, w) in POSTS.windows(2).enumerate() {
        let [a, b] = [Vec2::from(w[0]), Vec2::from(w[1])];
        let d = (b - a).normalize();
        let out = Vec2::new(d.y, -d.x);
        for along in [0.12, 0.45] {
            if i > 0 {
                arm(s, a + d * along, out);
            }
            if i < POSTS.len() - 2 {
                arm(s, b - d * along, out);
            }
        }
    }
}
