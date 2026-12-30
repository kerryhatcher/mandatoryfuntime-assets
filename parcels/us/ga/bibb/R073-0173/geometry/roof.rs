//! The roof: slopes of red tile behind the parapet, a flat deck, the light court, and what stands on the deck.

use super::*;

const LOW: (f32, f32) = (0.6, 15.7);
const HIGH: (f32, f32) = (3.9, DECK);

pub fn draw(s: &mut Scene) {
    let up = Vec3::Y * 1000.0;
    let (low, high) = (inset(LOW.0), inset(HIGH.0));
    let p = |[x, z]: [f32; 2], y: f32| Vec3::new(x, y, z);
    for i in 0..8 {
        let j = (i + 1) % 8;
        sheet3(
            s,
            TILE,
            &[
                p(low[i], LOW.1),
                p(low[j], LOW.1),
                p(high[j], HIGH.1),
                p(high[i], HIGH.1),
            ],
            up,
        );
        let (a, b) = (p(high[i], DECK), p(high[j], DECK));
        block(
            s,
            BLACK,
            (a + b) / 2.0 + Vec3::Y * 0.05,
            (b - a).normalize(),
            Vec3::new(a.distance(b) + 0.2, 0.24, 0.2),
        );
        // Rows of tiles.
        for row in 1..7 {
            let t = row as f32 / 7.0;
            let (a, b) = (
                p(low[i], LOW.1).lerp(p(high[i], HIGH.1), t),
                p(low[j], LOW.1).lerp(p(high[j], HIGH.1), t),
            );
            block(
                s,
                C(0x8d4430),
                (a + b) / 2.0,
                (b - a).normalize(),
                Vec3::new(a.distance(b), 0.05, 0.07),
            );
        }
    }
    deck(s);
    gable(s);
    court(s);
    above(s);
}

fn deck(s: &mut Scene) {
    let [[w, front], [e, _], [_, bend], [we, _], [_, back], [ww, _], ..] = inset(HIGH.0);
    let [x0, z0, x1, z1] = COURT;
    for [a, b, c, d] in [
        [w, z1, e, front],
        [w, z0, x0, z1],
        [x1, z0, e, z1],
        [w, bend, e, z0],
        [ww, back, we, bend],
    ] {
        let corners = [[a, b], [c, b], [c, d], [a, d]].map(|[x, z]| Vec3::new(x, DECK, z));
        quad(s, C(0xa9a9a6), corners, Vec3::Y);
    }
}

/// The roof behind the pediment runs back into the slope.
fn gable(s: &mut Scene) {
    let peak = 18.3;
    let back = |y: f32| SOUTH - LOW.0 - (y - LOW.1) / (HIGH.1 - LOW.1) * (HIGH.0 - LOW.0);
    for way in [-1.0, 1.0] {
        let x = MIDDLE + way * (HALF + 0.3);
        let corners = [
            Vec3::new(MIDDLE, peak, PORTICO - 0.45),
            Vec3::new(x, TOP + 0.12, PORTICO - 0.45),
            Vec3::new(x, TOP + 0.12, SOUTH - 0.4),
            Vec3::new(MIDDLE, peak, back(peak)),
        ];
        sheet3(s, TILE, &corners, Vec3::Y * 1000.0);
    }
}

fn court(s: &mut Scene) {
    let [x0, z0, x1, z1] = COURT;
    let (low, high) = (6.4, DECK);
    quad(
        s,
        C(0x8f908d),
        [[x0, z0], [x1, z0], [x1, z1], [x0, z1]].map(|[x, z]| Vec3::new(x, low, z)),
        Vec3::Y,
    );
    let (cx, cz) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
    for (at, out, half) in [
        ([cx, z0], Vec3::Z, (x1 - x0) / 2.0),
        ([cx, z1], Vec3::NEG_Z, (x1 - x0) / 2.0),
        ([x0, cz], Vec3::X, (z1 - z0) / 2.0),
        ([x1, cz], Vec3::NEG_X, (z1 - z0) / 2.0),
    ] {
        let f = Face::new(Vec3::new(at[0], 0.0, at[1]), out);
        panel(s, CREAM, f, [-half, half], [low, high], 0.0);
        slab(s, MARBLE, f, [-half, half], [high - 0.1, high + 0.3], [-0.25, 0.05]);
        let count = (half * 2.0 / 3.2) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            for [a, b] in [[7.0, 9.2], [10.8, 12.6]] {
                slab(s, BRONZE, f, [u - 0.6, u + 0.6], [a, b], [0.0, 0.04]);
                panel(s, M(Mat::Glass), f, [u - 0.52, u + 0.52], [a + 0.08, b - 0.08], 0.05);
            }
        }
    }
}

fn above(s: &mut Scene) {
    // The house for the elevator, in cream brick under a small roof of tile.
    let [x0, z0, x1, z1] = [244.8, -97.2, COURT[0], -92.0];
    cube(s, CREAM, [x0, x1], [DECK - 0.2, 21.2], [z0, z1]);
    cube(
        s,
        C(0x8d4430),
        [x0 - 0.25, x1 + 0.25],
        [21.1, 21.3],
        [z0 - 0.25, z1 + 0.25],
    );
    let top = [
        [x0 + 1.1, z0 + 1.1],
        [x1 - 1.1, z0 + 1.1],
        [x1 - 1.1, z1 - 1.1],
        [x0 + 1.1, z1 - 1.1],
    ]
    .map(|[x, z]| Vec3::new(x, 21.95, z));
    let foot = rect([x0 - 0.25, z0 - 0.25, x1 + 0.25, z1 + 0.25])
        .into_iter()
        .map(|[x, z]| Vec3::new(x, 21.3, z))
        .collect::<Vec<_>>();
    let near = |p: Vec3| {
        *top.iter()
            .min_by(|a, b| a.distance(p).total_cmp(&b.distance(p)))
            .unwrap_or(&p)
    };
    for i in 0..4 {
        let (a, b) = (foot[i], foot[(i + 1) % 4]);
        sheet3(s, TILE, &[a, b, near(b), near(a)], Vec3::Y * 1000.0);
    }
    quad(s, C(0xa9a9a6), top, Vec3::Y);
    // The fan, and other machines.
    let grey = C(0x9da3a5);
    cube(s, grey, [255.8, 260.2], [DECK, 19.8], [-112.2, -107.6]);
    lathe(
        s,
        BLACK,
        [258.0, -109.9],
        &[(19.8, 1.5), (20.3, 1.5), (20.35, 1.3)],
        16,
        0.0,
    );
    lathe(s, grey, [260.0, -112.0], &[(19.7, 0.03), (22.9, 0.02)], 6, 0.0);
    for ([x, z], [w, d], h) in [
        ([235.6, -110.6], [2.4, 1.6], 1.3),
        ([238.1, -109.3], [1.6, 1.4], 1.8),
        ([248.4, -110.0], [2.6, 1.6], 1.2),
        ([266.2, -107.4], [1.6, 2.6], 1.7),
        ([248.6, -87.6], [3.2, 1.2], 1.6),
    ] {
        cube(
            s,
            grey,
            [x - w / 2.0, x + w / 2.0],
            [DECK, DECK + h],
            [z - d / 2.0, z + d / 2.0],
        );
    }
    lathe(
        s,
        grey,
        [264.7, -96.7],
        &[(DECK, 0.9), (19.9, 0.9), (20.4, 0.55), (20.7, 0.1)],
        14,
        0.0,
    );
}
