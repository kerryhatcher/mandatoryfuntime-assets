//! What is seen of it.

use super::*;

const PLASTER: Ink = C(0xa8a296);
const SHADE: Ink = C(0x8d877b);
const CAP: Ink = C(0xc3c1ba);
const BRICK: Ink = C(0x7d4536);
const DARK_BRICK: Ink = C(0x66382c);
const TILE: Ink = C(0x8c4a36);
const FRAME: Ink = C(0x34383a);
const GLASS: Ink = C(0x4a5962);
const ROOF: Ink = C(0xa9a89f);
/// The upper windows, and the ledges over the shops on Third Street and on Poplar Street.
const UPPER: [f32; 2] = [3.95, 5.45];
const LEDGE: [f32; 2] = [2.3, 3.05];
/// The light well in the roof of the northernmost shop.
const WELL: [f32; 4] = [26.7, 13.3, 29.15, 21.9];

/// How high each roof is, so far in from Third Street. The third one lies lower.
fn roof(part: usize, v: f32) -> f32 {
    match part {
        0 | 1 => 8.42 - 0.047 * v,
        2 => 8.05 - 0.039 * v,
        _ => 7.42 - 0.01 * v,
    }
}

pub fn draw(s: &mut Scene) {
    third(s);
    poplar(s);
    back(s);
    roofs(s);
}

fn third(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let coat = Coat {
        post: FRAME,
        frame: FRAME,
        field: C(0x4b5052),
        line: FRAME,
        rim: FRAME,
        glass: GLASS,
    };
    // Three shops under one pale front.
    let ends = [0.0, PARTS[0], PARTS[1], PARTS[2]];
    let windows: Vec<_> = ends
        .windows(2)
        .flat_map(|p| [0.2, 0.5, 0.8].map(|t| Gap::new(p[0] + (p[1] - p[0]) * t, 0.55, UPPER, 0.0)))
        .collect();
    brickwork(s, PLASTER, f, [0.0, PARTS[2]], [LEDGE[0], TOP - 0.12], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, CAP, f, w);
    }
    slab(s, SHADE, f, [0.0, PARTS[2]], [6.55, 6.7], [0.0, 0.05]);
    slab(s, CAP, f, [-0.05, PARTS[2]], [TOP - 0.12, TOP], [-0.45, 0.06]);
    slab(
        s,
        CAP,
        f,
        [0.6, PARTS[2] - 0.2],
        [LEDGE[0] - 0.16, LEDGE[0]],
        [0.0, 0.5],
    );
    for (i, p) in ends.windows(2).enumerate() {
        let foot = -2.95 + 0.1 * i as f32;
        let (a, b) = (p[0] + if i == 0 { 0.6 } else { 0.25 }, p[1] - 0.25);
        slab(s, PLASTER, f, [p[0], a], [FOOT, LEDGE[0]], [-0.3, 0.0]);
        slab(s, PLASTER, f, [b, p[1]], [FOOT, LEDGE[0]], [-0.3, 0.0]);
        let glass = (b - a - 1.8) / 4.0;
        let y = Levels {
            foot,
            sill: foot + 0.6,
            bar: 0.6,
            head: 1.6,
        };
        shopfront(
            s,
            f,
            [a, -0.12],
            y,
            coat,
            &[
                (Bay::Glass, glass, -0.12),
                (Bay::Glass, glass, -0.12),
                (Bay::Pair, 1.8, -0.12),
                (Bay::Glass, glass, -0.12),
                (Bay::Glass, glass, -0.12),
            ],
        );
        slab(s, C(0x4b5052), f, [a, b], [1.6, LEDGE[0] - 0.16], [-0.3, -0.02]);
    }
    // The northernmost shop, of red brick and a little taller.
    let (a, b) = (PARTS[2], WIDE);
    let windows = [0.2, 0.5, 0.8].map(|t| Gap::new(a + (b - a) * t, 0.55, [3.7, 5.7], 0.12));
    brickwork(s, BRICK, f, [a, b], [LEDGE[0], 8.92], 0.3, &windows);
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.13,
            Sash {
                frame: C(0xb9b4a6),
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        sill(s, CAP, f, w);
        hood(s, DARK_BRICK, f, w, 0.16, 0.0, 0.03);
    }
    for (y, d) in [
        ([2.4, 2.55], 0.08),
        ([7.3, 7.42], 0.06),
        ([8.3, 8.45], 0.08),
        ([8.45, 8.6], 0.14),
    ] {
        slab(s, DARK_BRICK, f, [a, b], y, [0.0, d]);
    }
    slab(s, CAP, f, [a, b], [8.92, 9.02], [-0.34, 0.08]);
    for u in [[a, a + 0.45], [b - 0.45, b]] {
        slab(s, BRICK, f, u, [FOOT, LEDGE[0]], [-0.3, 0.0]);
    }
    let y = Levels {
        foot: -2.6,
        sill: -2.0,
        bar: 0.8,
        head: 1.8,
    };
    let glass = (b - a - 0.9 - 1.7) / 2.0;
    shopfront(
        s,
        f,
        [a + 0.45, -0.12],
        y,
        coat,
        &[
            (Bay::Glass, glass, -0.12),
            (Bay::Pair, 1.7, -0.12),
            (Bay::Glass, glass, -0.12),
        ],
    );
    slab(s, DARK_BRICK, f, [a + 0.45, b - 0.45], [1.8, LEDGE[0]], [-0.3, -0.02]);
}

/// The long side on Poplar Street. Its own `u` is `-v`.
fn poplar(s: &mut Scene) {
    let f = SITE.left(0.0);
    let upper: Vec<_> = [2.9, 7.3, 11.9, 16.5, 20.4, 23.6, 27.9]
        .map(|v| Gap::new(-v, 0.55, UPPER, 0.0))
        .into();
    // A shop window at the corner, and a door under a canopy.
    let show = Gap::new(-3.0, 1.9, [-2.25, 1.6], 0.0);
    let door = Gap::new(-7.4, 0.62, [-2.92, 0.75], 0.0);
    let lower: Vec<_> = [12.4, 17.0, 21.6, 26.2]
        .map(|v| Gap::new(-v, 0.8, [-0.4, 1.3], 0.0))
        .into();
    let all: Vec<_> = upper.iter().chain(&lower).chain([&show, &door]).copied().collect();
    brickwork(s, PLASTER, f, [-REAR, 0.0], [FOOT, TOP - 0.12], 0.3, &all);
    for w in upper.iter().chain(&lower) {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: FRAME,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, CAP, f, w);
    }
    glazed(
        s,
        f,
        &show,
        0.12,
        Sash {
            frame: FRAME,
            glass: GLASS,
            panes: [2, 1],
            blind: None,
        },
    );
    slab(
        s,
        FRAME,
        f,
        [door.u - 0.62, door.u + 0.62],
        [-0.75, 0.75],
        [-0.26, -0.2],
    );
    slab(
        s,
        C(0x4b5052),
        f,
        [door.u - 0.56, door.u + 0.56],
        [-2.92, -0.75],
        [-0.26, -0.17],
    );
    slab(s, GLASS, f, [door.u - 0.5, door.u + 0.5], [-0.62, 0.62], [-0.2, -0.19]);
    slab(s, CAP, f, [door.u + 0.38, door.u + 0.42], [-1.95, -1.75], [-0.17, -0.1]);
    slab(s, SHADE, f, [door.u - 0.9, door.u + 0.9], [2.28, 2.42], [0.0, 0.6]);
    slab(s, SHADE, f, [-REAR, 0.0], [6.55, 6.7], [0.0, 0.05]);
    slab(s, CAP, f, [-REAR + 0.8, -2.0], [LEDGE[1] - 0.16, LEDGE[1]], [0.0, 0.3]);
    slab(s, CAP, f, [-REAR, 0.0], [TOP - 0.12, TOP], [-0.45, 0.06]);
    // Three white boxes on the top.
    for v in [3.9, 12.0, 24.9] {
        slab(
            s,
            C(0xd0cfc9),
            f,
            [-v - 0.45, -v + 0.45],
            [TOP - 0.1, 9.5],
            [-0.62, 0.08],
        );
    }
}

/// The back, to the car park: brick, with tiles on the top. Its own `u` is `-u`.
fn back(s: &mut Scene) {
    let f = SITE.behind(REAR);
    let upper: Vec<_> = [3.0, 6.6, 12.0, 15.2, 20.0, 23.6, 28.2, 32.0]
        .map(|u| Gap::new(-u, 0.5, [3.4, 5.2], 0.12))
        .into();
    let lower: Vec<_> = [6.6, 15.2, 23.6, 28.2, 32.0]
        .map(|u| Gap::new(-u, 0.5, [-0.6, 1.2], 0.12))
        .into();
    let all: Vec<_> = upper.iter().chain(&lower).copied().collect();
    brickwork(s, BRICK, f, [0.31 - WIDE, -0.31], [FOOT, 7.72], 0.3, &all);
    for w in &all {
        glazed(
            s,
            f,
            w,
            0.14,
            Sash {
                frame: C(0x8f8c82),
                glass: GLASS,
                panes: [2, 1],
                blind: None,
            },
        );
        sill(s, DARK_BRICK, f, w);
    }
    for u in [3.0, 12.0, 20.0] {
        slab(s, C(0x5a5f61), f, [-u - 0.55, -u + 0.55], [-2.55, -0.35], [0.0, 0.05]);
        slab(s, C(0x474b4d), f, [-u - 0.45, -u + 0.45], [-2.5, -0.45], [0.0, 0.07]);
    }
    tiles(s, f, [0.31 - WIDE, -0.31], |_| 7.72);
    // The wall to the taller neighbour is hidden but for its end.
    slab(s, BRICK, SITE.right(WIDE), [0.31, REAR], [FOOT, 7.72], [-0.3, 0.0]);
}

/// Red tiles in a row on the top of a wall, whose height may change along it.
fn tiles(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: impl Fn(f32) -> f32) {
    let count = ((b - a) / 0.68).round() as usize;
    for i in 0..count {
        let (u0, u1) = (
            a + (b - a) * i as f32 / count as f32,
            a + (b - a) * (i + 1) as f32 / count as f32,
        );
        let y = top((u0 + u1) / 2.0);
        slab(s, TILE, f, [u0 + 0.03, u1 - 0.03], [y, y + 0.07], [-0.36, 0.06]);
        slab(s, DARK_BRICK, f, [u0, u1], [y - 0.02, y + 0.04], [-0.34, 0.04]);
    }
}

fn roofs(s: &mut Scene) {
    let ends = [0.31, PARTS[0], PARTS[1], PARTS[2], WIDE - 0.31];
    let mut sheet = |part: usize, [u0, v0, u1, v1]: [f32; 4]| {
        SITE.slope(
            s,
            [ROOF; 2],
            &[
                [u0, roof(part, v0), v0],
                [u1, roof(part, v0), v0],
                [u1, roof(part, v1), v1],
                [u0, roof(part, v1), v1],
            ],
        )
    };
    let far = REAR - 0.31;
    for part in 0..3 {
        sheet(part, [ends[part], 0.31, ends[part + 1], far]);
    }
    // The fourth lies round the light well.
    let [u0, v0, u1, v1] = WELL;
    sheet(3, [ends[3], 0.31, ends[4], v0]);
    sheet(3, [ends[3], v1, ends[4], far]);
    sheet(3, [ends[3], v0, u0, v1]);
    sheet(3, [u1, v0, ends[4], v1]);
    for (u, v) in [
        ([u0 - 0.15, u1 + 0.15], [v0 - 0.15, v0]),
        ([u0 - 0.15, u1 + 0.15], [v1, v1 + 0.15]),
        ([u0 - 0.15, u0], [v0, v1]),
        ([u1, u1 + 0.15], [v0, v1]),
    ] {
        SITE.cuboid(s, BRICK, u, [4.0, 8.3], v);
        SITE.cuboid(
            s,
            CAP,
            [u[0] - 0.02, u[1] + 0.02],
            [8.3, 8.36],
            [v[0] - 0.02, v[1] + 0.02],
        );
    }
    SITE.slope(
        s,
        [C(0x4a4640); 2],
        &[[u0, 4.05, v0], [u1, 4.05, v0], [u1, 4.05, v1], [u0, 4.05, v1]],
    );
    // The walls between the shops go on over the roofs, with tiles.
    for (i, u) in PARTS.into_iter().enumerate() {
        let f = SITE.right(u + 0.15);
        let top = move |v: f32| roof(i.min(1), v) + 0.12;
        for n in 0..8 {
            let v = |n: usize| 0.45 + (far - 0.45) * n as f32 / 8.0;
            slab(s, BRICK, f, [v(n), v(n + 1)], [6.6, top(v(n + 1)) - 0.01], [-0.3, 0.0]);
        }
        tiles(s, f, [0.5, far], top);
    }
    slab(
        s,
        BRICK,
        SITE.behind(0.31),
        [-WIDE + 0.31, -PARTS[2] - 0.17],
        [7.2, 8.9],
        [-0.02, 0.0],
    );
    slab(
        s,
        SHADE,
        SITE.behind(0.31),
        [-PARTS[2] + 0.17, -0.32],
        [7.7, 8.38],
        [-0.02, 0.0],
    );
    slab(s, SHADE, SITE.right(0.31), [0.32, far], [6.7, 8.38], [-0.02, 0.0]);
    // Machines, a red hatch, vents and a small skylight.
    for (part, paint, [u, v], half, tall) in [
        (0, C(0x9a9d9b), [8.2, 22.3], [0.45, 1.0], 0.85),
        (0, TILE, [4.8, 15.4], [0.45, 0.6], 0.35),
        (1, C(0xc9c9c4), [12.8, 5.9], [0.45, 0.45], 0.9),
        (2, C(0x6b6258), [21.4, 11.4], [0.25, 0.5], 0.3),
        (2, C(0x6b6258), [21.4, 20.9], [0.25, 0.5], 0.3),
        (3, C(0xc9c9c4), [29.8, 5.7], [0.4, 0.45], 0.4),
    ] {
        let y = roof(part, v);
        SITE.cuboid(
            s,
            paint,
            [u - half[0], u + half[0]],
            [y - 0.05, y + tall],
            [v - half[1], v + half[1]],
        );
    }
}
