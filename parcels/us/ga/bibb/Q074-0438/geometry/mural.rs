//! A row of seedlings grows taller across the parking lot wall.
use super::*;

pub fn draw(s: &mut Scene) {
    let f = SITE.right(WIDE).moved(2.8, 6.15, 0.0);
    slab(s, C(0x243b53), f, [-2.45, 2.45], [-2.2, 1.9], [0., 0.006]);
    for i in 0..5 {
        let x = (i as f32 - 2.) * 0.9;
        let top = -0.75 + i as f32 * 0.38;
        let green = C(0x76c79c);
        bar(s, green, f, [x, -1.35], [x, top], 0.06, [0.01, 0.015]);
        for side in [-1., 1.] {
            let y = top + side * 0.13;
            poly(
                s,
                green,
                f,
                &[
                    [x, y],
                    [x + side * 0.09, y + 0.26],
                    [x + side * 0.39, y + 0.36],
                    [x + side * 0.29, y + 0.1],
                ],
                0.018,
            );
        }
        poly(
            s,
            C(0xe99762),
            f,
            &[
                [x - 0.26, -1.24],
                [x + 0.26, -1.24],
                [x + 0.19, -1.64],
                [x - 0.19, -1.64],
            ],
            0.021,
        );
    }
    s.letters(Mat::Trim, "POPLAR", f.p(-1.2, 1.51, 0.03), f.right, f.out, 0.031);
    s.letters(Mat::Trim, "GARDEN WALL", f.p(0.8, 1.51, 0.03), f.right, f.out, 0.031);
}
