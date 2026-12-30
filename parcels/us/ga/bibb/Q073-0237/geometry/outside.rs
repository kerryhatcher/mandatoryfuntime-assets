//! The boards, the panels and windows of the bay, the frieze with its brackets, and the back.

use super::*;

const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: true,
};

pub fn draw(s: &mut Scene) {
    let ([u0, v0, u1, _], end) = (HOUSE, HIP[3]);
    for (f, line, top) in [
        (SITE.left(u0), [-end, -v0], 37.6),
        (SITE.left(u0), [-BACK[3], -end], 37.2),
        (SITE.right(u1), [v0, REAR[3]], 37.6),
        (SITE.behind(REAR[3]), [-u1, -HIP[2]], EAVES),
        (SITE.right(HIP[2]), [HIP[1], end], 37.6),
        (SITE.right(BACK[2]), [GLAZED[3], BACK[3]], 37.6),
        (SITE.behind(BACK[3]), [-BACK[2], -BACK[0]], 37.2),
    ] {
        slab(s, M(Mat::RedBrick), f, line, [FOOT, 34.75], [0.0, 0.02]);
        slab(s, SHADE, f, line, [34.75, 34.85], [0.0, 0.05]);
        clapboards(s, LINE, f, line, [34.85, top], 0.17);
    }
    // A wall of the low wing goes up past its block, as the roof is higher on this side.
    slab(
        s,
        WHITE,
        SITE.right(BACK[2]),
        [BACK[1], BACK[3]],
        [37.2, 37.62],
        [-0.1, -0.002],
    );
    let corners = [
        (SITE.right(u1), v0),
        (SITE.right(u1), REAR[3] - 0.2),
        (SITE.left(u0), -v0 - 0.2),
        (SITE.left(u0), -BACK[3]),
        (SITE.behind(REAR[3]), -u1),
        (SITE.behind(BACK[3]), -BACK[2]),
        (SITE.behind(BACK[3]), -BACK[0] - 0.2),
    ];
    for (f, u) in corners {
        slab(s, WHITE, f, [u, u + 0.2], [34.85, 37.2], [0.0, 0.035]);
    }
    for (f, line) in [(SITE.right(u1), [v0, REAR[3]]), (SITE.left(u0), [-end, -v0])] {
        slab(s, SHADE, f, line, [37.6, 37.68], [0.0, 0.06]);
        slab(s, WHITE, f, line, [37.68, EAVES], [0.0, 0.03]);
        let count = 7;
        for i in 0..count {
            let u = line[0] + 0.3 + (line[1] - line[0] - 0.6) * i as f32 / (count - 1) as f32;
            slab(s, SHADE, f, [u - 0.05, u + 0.05], [37.72, EAVES - 0.06], [0.03, 0.26]);
        }
    }
    bay(s);
    for (f, us) in [
        (SITE.right(u1), [3.9, 8.6, 13.2, 16.6]),
        (SITE.left(u0), [-4.0, -8.2, -12.6, -16.8]),
    ] {
        for u in us {
            window(s, &PAINT, f, [u, 0.46], [35.4, 37.2], porch::TALL);
        }
    }
    window(s, &PAINT, SITE.left(u0), [-23.6, 0.42], [35.5, 36.8], PLAIN);
    back(s);
}

fn bay(s: &mut Scene) {
    let line = &BAY[..];
    SITE.run(s, M(Mat::RedBrick), line, [0.0, 0.02], [FOOT, 34.75]);
    SITE.run(s, SHADE, line, [0.0, 0.07], [34.75, 34.85]);
    SITE.run(s, SHADE, line, [0.0, 0.07], [35.3, 35.36]);
    SITE.run(s, SHADE, line, [0.0, 0.07], [37.36, 37.44]);
    SITE.run(s, WHITE, line, [0.0, 0.03], [37.44, 37.72]);
    SITE.run(s, SHADE, line, [0.0, 0.08], [37.72, 37.78]);
    for i in 1..4 {
        let (f, half) = SITE.between(BAY[i], BAY[i + 1]);
        window(
            s,
            &PAINT,
            f,
            [0.0, 0.5],
            [35.4, 37.3],
            Sash {
                panes: [3, 2],
                shutters: true,
                cornice: false,
            },
        );
        for u in [-half + 0.12, half - 0.12] {
            slab(s, SHADE, f, [u - 0.045, u + 0.045], [37.8, EAVES - 0.05], [0.0, 0.26]);
        }
    }
}

/// The back: the low wing with its chimney, a glazed corner porch, and the gabled wing beside it.
fn back(s: &mut Scene) {
    let low = SITE.behind(BACK[3]);
    for u in [3.55, 6.6] {
        window(s, &PAINT, low, [u, 0.42], [35.5, 36.8], PLAIN);
    }
    SITE.cuboid(s, WHITE, [-5.45, -4.55], [FOOT, 36.6], [BACK[3], BACK[3] + 0.5]);
    SITE.cuboid(s, WHITE, [-5.3, -4.7], [36.6, 40.4], [BACK[3], BACK[3] + 0.5]);
    SITE.cuboid(s, WHITE, [-5.4, -4.6], [40.4, 40.6], [BACK[3] - 0.1, BACK[3] + 0.6]);
    window(s, &PAINT, SITE.right(BACK[2]), [25.0, 0.4], [35.5, 36.8], PLAIN);
    let [_, v0, u1, v1] = GLAZED;
    for (f, line) in [
        (SITE.behind(v1), [-u1, -GLAZED[0]]),
        (SITE.right(u1), [v0, v1]),
        (SITE.facing(v0), [HIP[2], u1]),
    ] {
        slab(s, SHADE, f, line, [FOOT, 35.1], [0.0, 0.03]);
        let count = ((line[1] - line[0]) / 0.75).round().max(1.0) as usize;
        let every = (line[1] - line[0]) / count as f32;
        for (i, y) in (0..count).flat_map(|i| [[35.15, 35.75], [35.8, 36.4], [36.45, 36.95]].map(|y| (i, y))) {
            let u = line[0] + i as f32 * every;
            panel(s, M(Mat::Glass), f, [u + 0.05, u + every - 0.05], y, 0.012);
        }
    }
    let rear = SITE.behind(REAR[3]);
    leaf(s, rear, [0.0, 0.45], [34.45, 36.7], [C(0x24302b), C(0x17201c)]);
    window(s, &PAINT, rear, [-2.6, 0.45], [35.4, 37.2], PLAIN);
}
