//! The fronts on Poplar Street and over the garden, the wall over the neighbour, and the roof.

use super::*;

const YELLOW: Ink = C(0xe0cf9a);
const COVER: Ink = C(0xd9d8d2);
const CHIMNEY: Ink = C(0xa5563c);

pub fn draw(s: &mut Scene) {
    poplar(s);
    garden(s);
    // The wall over the neighbour.
    let line = |by: f32| ROOF.map(|[v, y]| [-v, y + by]);
    let f = SITE.left(0.0);
    for w in line(0.55).windows(2) {
        prism(
            s,
            BRICK_DARK,
            f,
            &[[w[1][0], FOOT], [w[0][0], FOOT], w[0], w[1]],
            [-0.3, 0.006],
        );
        prism(
            s,
            STONE,
            f,
            &[w[1], w[0], [w[0][0], w[0][1] + 0.08], [w[1][0], w[1][1] + 0.08]],
            [-0.34, 0.04],
        );
    }
    roof(s);
}

/// The top of the wall on Poplar Street, along `v`.
const TOP: [[f32; 2]; 8] = [
    [1.5, 21.5],
    [6.3, 21.4],
    [12.7, 20.75],
    [15.3, 20.4],
    [22.4, 19.75],
    [26.8, 18.9],
    [29.5, 18.1],
    [REAR - 0.01, 17.3],
];

fn poplar(s: &mut Scene) {
    let f = SITE.right(WIDE);
    let start = [[0.0, 20.3], TOP[0]];
    for w in [&start[..], &TOP[..]]
        .concat()
        .windows(2)
        .filter(|w| w[1][0] - w[0][0] > 0.01)
    {
        prism(
            s,
            BRICK,
            f,
            &[[w[0][0], FOOT], [w[1][0], FOOT], w[1], w[0]],
            [-0.3, 0.0],
        );
        if w[0][0] > 1.0 {
            prism(
                s,
                BLUE,
                f,
                &[w[0], w[1], [w[1][0], w[1][1] + 0.1], [w[0][0], w[0][1] + 0.1]],
                [-0.36, 0.1],
            );
            // The row of bricks that hang under the top.
            let count = ((w[1][0] - w[0][0]) / 0.36) as usize;
            for i in 0..count {
                let t = (i as f32 + 0.5) / count as f32;
                let (v, y) = (w[0][0] + (w[1][0] - w[0][0]) * t, w[0][1] + (w[1][1] - w[0][1]) * t);
                slab(s, BRICK_DARK, f, [v - 0.07, v + 0.07], [y - 0.95, y - 0.3], [0.0, 0.05]);
            }
        }
    }
    // Piers, with chimneys on the first three.
    for (v, top, stack) in [
        (6.3, 21.4, true),
        (12.7, 20.7, true),
        (15.3, 20.4, false),
        (20.1, 19.9, true),
        (24.7, 19.2, false),
        (29.4, 18.0, false),
    ] {
        slab(s, BRICK, f, [v - 0.34, v + 0.34], [FOOT, top], [0.0, 0.16]);
        if stack {
            for (y0, y1, half, d) in [
                (top, top + 0.5, 0.42, 0.18),
                (top + 0.5, top + 1.5, 0.33, 0.12),
                (top + 1.5, top + 1.65, 0.42, 0.18),
                (top + 1.65, top + 1.85, 0.33, 0.12),
            ] {
                slab(s, CHIMNEY, f, [v - half, v + half], [y0, y1], [-0.55, d]);
            }
        }
    }
    slab(s, BRICK_DARK, f, [2.4, 15.0], [16.3, 16.45], [0.0, 0.06]);
    slab(s, BRICK_DARK, f, [2.4, REAR], [10.9, 11.05], [0.0, 0.07]);
    // The offices and flats.
    let mut single = vec![(4.3, 0.42, [16.9, 19.5]), (4.3, 0.42, [12.0, 14.8])];
    single.extend([7.6, 8.7, 10.3, 11.4].map(|v| (v, 0.42, [16.9, 19.2])));
    single.extend([7.9, 9.5, 11.1].map(|v| (v, 0.45, [12.0, 14.9])));
    single.extend([
        (9.5, 0.4, [7.5, 9.8]),
        (17.8, 0.4, [6.9, 9.2]),
        (22.4, 0.4, [6.6, 8.9]),
        (27.0, 0.4, [6.3, 8.6]),
    ]);
    for (v, half, y) in single {
        window(s, f, v, half, y);
    }
    // The three great windows of the hall, under the slope of its ceiling.
    for (v, tops) in hall::BAYS.into_iter().zip(hall::HEADS) {
        three_part(s, f, [v, hall::HALF_BAY], 11.95, [14.35, 14.35], [YELLOW, GLASS]);
        slab(
            s,
            YELLOW,
            f,
            [v - hall::HALF_BAY, v + hall::HALF_BAY],
            [14.35, 15.05],
            [0.0, 0.02],
        );
        for k in -2..=2 {
            let u = v + 0.44 * k as f32;
            slab(s, CREAM, f, [u - 0.16, u + 0.16], [14.5, 14.86], [0.0, 0.04]);
        }
        three_part(s, f, [v, hall::HALF_BAY], 15.1, tops, [YELLOW, GLASS]);
    }
    // The shop's side on the corner.
    striped(s, f, [0.02, 0.62]);
    let coat = Coat {
        post: BLUE,
        frame: SASH,
        field: BLUE,
        line: CREAM,
        rim: CREAM,
        glass: C(0x36424a),
    };
    slab(s, C(0x20272b), f, [0.62, 3.0], [6.2, 10.7], [0.0, 0.012]);
    shopfront(
        s,
        f,
        [0.62, 0.07],
        Levels {
            foot: 6.1,
            sill: 7.4,
            bar: 9.55,
            head: 10.7,
        },
        coat,
        &[(Bay::Glass, 2.38, 0.07)],
    );
    striped(s, f, [3.0, 3.5]);
    cornice(
        s,
        f,
        [0.0, 3.5],
        &Cornice {
            y: [10.75, 11.75],
            out: 0.34,
            board: CREAM,
            shelf: CREAM,
            brackets: Some((CREAM, 0.3, 0.1)),
            teeth: None,
        },
    );
}

fn striped(s: &mut Scene, f: Face, u: [f32; 2]) {
    for y in [6.9, 7.75, 8.6, 9.45, 10.25] {
        slab(s, STONE, f, u, [y, y + 0.28], [0.0, 0.075]);
    }
}

/// A narrow window laid on a wall.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        YELLOW,
        f,
        [u - half - 0.08, u + half + 0.08],
        [low, high + 0.08],
        [0.0, 0.035],
    );
    slab(
        s,
        STONE,
        f,
        [u - half - 0.14, u + half + 0.14],
        [low - 0.14, low],
        [0.0, 0.1],
    );
    slab(s, GLASS, f, [u - half, u + half], [low + 0.06, high], [0.0, 0.047]);
    let middle = (low + high) / 2.0;
    slab(
        s,
        SASH,
        f,
        [u - half, u + half],
        [middle - 0.03, middle + 0.03],
        [0.0, 0.065],
    );
    slab(
        s,
        BRICK_DARK,
        f,
        [u - half - 0.14, u + half + 0.14],
        [high + 0.08, high + 0.3],
        [0.0, 0.045],
    );
}

/// The side over the garden: two parts that stand out, and between them the wall of the hall behind the iron walk.
fn garden(s: &mut Scene) {
    let brick = C(0x8c4b37);
    let f = SITE.behind(REAR);
    for ([a, b], places) in [
        ([0.305, RECESS[0]], [2.6, 5.8]),
        ([RECESS[1], WIDE - 0.01], [24.4, 27.8]),
    ] {
        slab(s, brick, f, [-b, -a], [FOOT, 16.0], [-0.3, 0.0]);
        for u in places {
            for y in [[5.4, 7.6], [8.6, 10.6], [12.2, 14.8]] {
                window(s, f, -u, 0.45, y);
            }
        }
    }
    for (f, u) in [
        (SITE.right(RECESS[0]), [DEEP, REAR]),
        (SITE.left(RECESS[1]), [-REAR, -DEEP]),
    ] {
        slab(s, brick, f, u, [FOOT, 16.0], [-0.3, 0.0]);
    }
    let wall = SITE.behind(DEEP);
    let [_, w0, w1] = hall::WALK_DOOR;
    brickwork(
        s,
        brick,
        wall,
        [-RECESS[1], -RECESS[0]],
        [FOOT, 17.0],
        0.12,
        &[Gap::new(
            -(w0 + w1) / 2.0,
            (w1 - w0) / 2.0,
            [UPPER - 0.01, UPPER + 2.3],
            0.0,
        )],
    );
    for u in hall::ARCHED {
        arched(s, wall, -u);
    }
    for u in [9.8, 13.2, 16.6, 20.0] {
        window(s, wall, -u, 0.5, [6.2, 8.6]);
    }
    // The boards under the eave, its gutter and a pipe.
    SITE.cuboid(s, C(0x9a6a2e), RECESS, [16.42, 16.5], [DEEP - 0.1, 31.3]);
    SITE.cuboid(s, M(Mat::Charcoal), RECESS, [16.36, 16.52], [31.3, 31.45]);
    SITE.cuboid(
        s,
        M(Mat::Charcoal),
        [15.1, 15.22],
        [11.5, 16.4],
        [DEEP + 0.02, DEEP + 0.14],
    );
}

/// A wide window in three parts under a low arch.
fn arched(s: &mut Scene, f: Face, u: f32) {
    let g = Gap::new(u, 1.25, [12.0, 15.1], 0.42);
    let outline = |g: &Gap| {
        g.head(0.0)
            .into_iter()
            .chain([[g.u + g.half, g.foot], [g.u - g.half, g.foot]])
            .collect::<Vec<_>>()
    };
    poly(s, YELLOW, f, &outline(&g), 0.02);
    hood(s, BRICK_DARK, f, &g, 0.3, 0.0, 0.05);
    slab(s, YELLOW, f, [u - 1.35, u + 1.35], [11.88, 12.0], [0.0, 0.12]);
    for (x, half, top) in [(-0.87, 0.26, 14.62), (0.0, 0.5, 14.9), (0.87, 0.26, 14.62)] {
        slab(s, GLASS, f, [u + x - half, u + x + half], [12.08, top], [0.0, 0.034]);
        slab(s, SASH, f, [u + x - half, u + x + half], [13.4, 13.46], [0.0, 0.05]);
    }
    slab(s, SASH, f, [u - 0.015, u + 0.015], [12.08, 14.9], [0.0, 0.045]);
}

fn roof(s: &mut Scene) {
    for w in ROOF.windows(2) {
        let ([v0, y0], [v1, y1]) = (w[0], w[1]);
        let parts: &[[f32; 2]] = if v0 > 30.0 {
            &[[0.3, RECESS[0]], [RECESS[1], WIDE - 0.3]]
        } else {
            &[[0.3, WIDE - 0.3]]
        };
        for &[a, b] in parts {
            SITE.slope(
                s,
                [COVER, BRICK_DARK],
                &[[a, y0, v0], [b, y0, v0], [b, y1, v1], [a, y1, v1]],
            );
        }
    }
    // Over the walk the eave ends before the wall of the parts beside it.
    let y = roof_at(31.4);
    SITE.slope(
        s,
        [COVER, BRICK_DARK],
        &[
            [RECESS[0], roof_at(30.8), 30.8],
            [RECESS[1], roof_at(30.8), 30.8],
            [RECESS[1], y, 31.4],
            [RECESS[0], y, 31.4],
        ],
    );
    // Machines, their pipes and vents.
    let grey = C(0x9da09d);
    for [u, v, a, b, h] in [
        [3.4, 15.0, 1.0, 2.8, 1.6],
        [9.6, 13.6, 0.45, 0.7, 0.9],
        [11.6, 13.6, 0.45, 0.7, 0.9],
        [13.5, 13.6, 0.45, 0.7, 0.9],
        [15.3, 13.6, 0.45, 0.7, 0.9],
        [17.3, 13.4, 0.7, 0.9, 1.3],
        [12.0, 7.9, 0.3, 0.8, 0.5],
        [14.4, 6.6, 0.3, 0.8, 0.5],
    ] {
        let y = roof_at(v);
        SITE.cuboid(s, grey, [u - a, u + a], [y - 0.1, y + h], [v - b, v + b]);
    }
    for u in [5.1, 9.3, 14.7, 19.1] {
        let p = SITE.at(u, 15.6);
        let y = roof_at(15.6);
        lathe(
            s,
            grey,
            [p.x, p.y],
            &[(y - 0.1, 0.35), (y + 0.7, 0.35), (y + 0.72, 0.5), (y + 0.9, 0.0)],
            12,
            0.0,
        );
    }
}
