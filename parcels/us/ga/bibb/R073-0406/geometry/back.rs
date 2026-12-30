//! The roofs, the blind side on the alley, and the porches and stair towers behind.

use super::*;

/// The stair towers behind: their plans, and how high they are.
pub const TOWERS: [([f32; 4], f32); 2] = [([6.9, SHALLOW, 10.3, 30.8], 7.7), ([22.7, SHALLOW, 25.4, 30.8], 5.6)];
/// The posts of the open porches.
pub const POSTS: [[f32; 2]; 9] = [
    [0.4, 30.1],
    [3.6, 30.1],
    [6.6, 30.1],
    [13.3, 27.4],
    [16.4, 27.4],
    [19.5, 27.4],
    [25.7, 30.1],
    [28.4, 30.1],
    [31.2, 30.1],
];
const TIN: Ink = C(0x5f6a68);
const GRAVEL: Ink = C(0x77736c);
const MEMBRANE: Ink = C(0xc9c4b8);
const WHITE: Ink = C(0xc6c2b4);

pub fn draw(s: &mut Scene) {
    walls(s);
    roofs(s);
    towers(s);
    // The three porches: from and to along the back, how deep, the floors, and the eaves of the roof.
    porch(s, [0.15, 6.85], 30.3, &[-1.45, 2.75], [5.9, 6.5]);
    porch(s, [10.35, 22.65], 27.6, &[-1.45], [3.2, 3.8]);
    porch(s, [25.45, END - 0.1], 30.3, &[-1.45], [3.3, 4.3]);
}

fn walls(s: &mut Scene) {
    let f = SITE.right(END);
    let windows: Vec<_> = [7.5, 13.0, 18.5, 23.0]
        .iter()
        .map(|&u| Gap::new(u, 0.5, [0.32, 2.7], 0.18))
        .collect();
    brickwork(s, BRICK, f, [0.0, SHALLOW], [FOOT, 4.0], 0.3, &windows);
    for w in &windows {
        cased(s, f, w, [2, 1], None);
        sill(s, DARK_BRICK, f, w);
        hood(s, DARK_BRICK, f, w, 0.22, 0.0, 0.025);
    }
    // The top of the side walls falls with the roof, in steps.
    for (x, y, high) in [(END, f, 7.0), (TALL, SITE.right(TALL), 9.3)] {
        for i in 0..5 {
            let (from, to) = (SHALLOW * i as f32 / 5.0, SHALLOW * (i + 1) as f32 / 5.0);
            let top = high - 0.5 * i as f32;
            let low = if x > 20.0 { 4.0 } else { 3.6 };
            let from = if i == 0 { 0.16 } else { from };
            slab(
                s,
                if x > 20.0 { BRICK } else { OLD_BRICK },
                y,
                [from, to],
                [low, top],
                [-0.3, 0.0],
            );
            slab(s, DARK_BRICK, y, [from, to], [top, top + 0.08], [-0.34, 0.04]);
        }
    }
    let f = SITE.behind(SHALLOW);
    let mut at: Vec<Gap> = Vec::new();
    for u in [1.6, 4.9, 12.0, 14.9, 18.0, 21.0, 27.2, 30.3] {
        at.push(Gap::new(-u, 0.5, [-0.4, 1.95], 0.0));
        at.push(Gap::new(-u, 0.5, [-4.5, -2.4], 0.0));
        if u < TALL {
            at.push(Gap::new(-u, 0.5, [3.6, 5.6], 0.0));
        }
    }
    brickwork(s, OLD_BRICK, f, [-TALL, -0.03], [FOOT, 6.9], 0.3, &at);
    brickwork(s, BRICK, f, [-END, -TALL], [FOOT, 4.2], 0.3, &at);
    for w in &at {
        cased(s, f, w, [2, 1], None);
        sill(s, DARK_BRICK, f, w);
    }
}

fn roofs(s: &mut Scene) {
    let sheet = |s: &mut Scene, paint: Ink, [a, b]: [f32; 2], [front, rear]: [f32; 2]| {
        SITE.slope(
            s,
            [paint; 2],
            &[
                [a, front, 0.28],
                [a, rear, SHALLOW - 0.1],
                [b, rear, SHALLOW - 0.1],
                [b, front, 0.28],
            ],
        );
    };
    sheet(s, GRAVEL, [0.05, TALL - 0.28], [8.8, 6.85]);
    sheet(s, GRAVEL, [TALL + 0.02, 15.6], [6.4, 4.75]);
    sheet(s, MEMBRANE, [15.6, 24.3], [6.45, 4.8]);
    sheet(s, GRAVEL, [24.3, END - 0.28], [6.35, 4.15]);
    // Air conditioners in two rows on a frame, then vents and boxes.
    let roof = |v: f32| 6.42 - 0.065 * v;
    for v in [11.9, 14.0] {
        for i in 0..8 {
            let u = 9.9 + 1.85 * i as f32;
            SITE.cuboid(
                s,
                C(0xa5a9a8),
                [u, u + 0.8],
                [roof(v) + 0.35, roof(v) + 1.15],
                [v - 0.4, v + 0.4],
            );
            let p = SITE.at(u + 0.4, v);
            drum(
                s,
                C(0x3a3f42),
                [p.x, p.y],
                (roof(v) + 1.15, 0.3),
                (roof(v) + 1.18, 0.3),
                10,
                0.0,
            );
        }
        SITE.cuboid(
            s,
            C(0x6d7272),
            [9.7, 23.8],
            [roof(v) - 0.1, roof(v) + 0.35],
            [v - 0.06, v + 0.06],
        );
    }
    for (u, y, v) in [
        ([3.2, 4.7], [7.0, 9.4], [13.6, 16.5]),
        ([3.2, 4.4], [7.0, 8.0], [18.4, 19.6]),
        ([18.4, 19.4], [4.9, 6.0], [16.1, 17.2]),
    ] {
        SITE.cuboid(s, C(0x9b9c98), u, y, v);
    }
    for [u, v, y] in [
        [7.8, 8.0, 8.1],
        [4.2, 10.2, 7.9],
        [11.4, 10.4, 5.7],
        [11.6, 23.0, 4.9],
        [18.9, 9.7, 5.8],
        [17.3, 18.8, 5.2],
        [19.6, 23.7, 4.9],
        [26.4, 9.8, 5.5],
        [27.2, 20.8, 4.6],
    ] {
        let p = SITE.at(u, v);
        lathe(
            s,
            C(0xb8bcbb),
            [p.x, p.y],
            &[
                (y - 0.2, 0.16),
                (y + 0.45, 0.16),
                (y + 0.5, 0.34),
                (y + 0.68, 0.34),
                (y + 0.82, 0.1),
            ],
            10,
            0.0,
        );
    }
}

fn towers(s: &mut Scene) {
    for (plan, top) in TOWERS {
        let [u0, v0, u1, v1] = plan;
        SITE.cuboid(s, OLD_BRICK, [u0, u1], [FOOT, top - 0.05], [v0 + 0.02, v1]);
        SITE.hip(
            s,
            TIN,
            [u0 - 0.25, v0 + 0.02, u1 + 0.25, v1 + 0.25],
            [u0 + 1.2, v0 + 0.8, u1 - 1.2, v1 - 1.2],
            [top - 0.05, top + 0.45],
        );
        let f = SITE.behind(v1);
        let u = -(u0 + u1) / 2.0;
        bay(
            s,
            f,
            [[u - 0.5, 0.06], [u + 0.5, 0.06]],
            Levels {
                foot: -5.4,
                sill: -4.4,
                bar: -3.2,
                head: -3.2,
            },
            Coat {
                post: WHITE,
                frame: OLIVE,
                field: OLIVE,
                line: OLIVE,
                rim: OLIVE,
                glass: GLASS,
            },
            Bay::Door,
        );
        for y in [-0.6, 2.9] {
            if y + 1.6 < top - 0.4 {
                slab(s, WHITE, f, [u - 0.55, u + 0.55], [y - 0.1, y + 1.6], [0.0, 0.05]);
                slab(s, GLASS, f, [u - 0.45, u + 0.45], [y, y + 1.5], [0.0, 0.07]);
            }
        }
    }
}

/// An open porch on posts: its upper floors with rails, and a roof that falls away from the building.
fn porch(s: &mut Scene, [a, b]: [f32; 2], end: f32, floors: &[f32], [eave, top]: [f32; 2]) {
    for [u, v] in POSTS.into_iter().filter(|p| p[0] > a && p[0] < b) {
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.09, u + 0.09],
            [FOOT, eave - 0.25],
            [v - 0.09, v + 0.09],
        );
    }
    for &y in floors {
        SITE.cuboid(s, WHITE, [a, b], [y - 0.25, y], [SHALLOW + 0.02, end]);
        SITE.cuboid(s, WHITE, [a, b], [y + 0.95, y + 1.02], [end - 0.24, end - 0.17]);
        SITE.cuboid(s, WHITE, [a, b], [y + 0.08, y + 0.13], [end - 0.23, end - 0.18]);
        let count = ((b - a) / 0.3) as usize;
        for i in 0..count {
            let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
            SITE.cuboid(
                s,
                WHITE,
                [u - 0.015, u + 0.015],
                [y + 0.13, y + 0.95],
                [end - 0.22, end - 0.19],
            );
        }
    }
    SITE.cuboid(s, WHITE, [a, b], [eave - 0.25, eave - 0.02], [end - 0.26, end - 0.14]);
    SITE.slope(
        s,
        [TIN, WHITE],
        &[
            [a, top, SHALLOW + 0.02],
            [b, top, SHALLOW + 0.02],
            [b, eave, end + 0.25],
            [a, eave, end + 0.25],
        ],
    );
}
