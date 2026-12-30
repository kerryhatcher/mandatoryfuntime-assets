//! The front on Poplar Street, and the back with its open porch.

use super::*;

const BRICK: Ink = C(0x87402f);
const PAINTED: Ink = C(0x8c3a30);
const DARK: Ink = C(0x6e3327);
const STONE: Ink = C(0xa8806a);
const WHITE: Ink = C(0xd2d1cb);
const GLASS: Ink = C(0x3e4a53);
const FRAME: Ink = C(0x2c2e33);
const TOP: f32 = 9.05;
/// The raised part of the top in the middle, and its height.
const RAISED: [f32; 2] = [6.3, 11.8];
const HIGH: f32 = 9.95;
/// The head of the shop fronts.
const HEAD: f32 = 2.5;

fn middle(shop: usize) -> f32 {
    3.02 + SHOP * shop as f32
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    let windows: Vec<_> = (0..3)
        .flat_map(|i| [-1.42, 0.0, 1.42].map(|du| Gap::new(middle(i) + du, 0.52, [3.95, 5.7], 0.0)))
        .collect();
    let shops: Vec<_> = (0..3).map(|i| Gap::new(middle(i), 2.2, [FOOT, HEAD], 0.0)).collect();
    brickwork(
        s,
        PAINTED,
        f,
        [0.0, wide],
        [FOOT, 4.55],
        0.3,
        &windows.iter().chain(&shops).copied().collect::<Vec<_>>(),
    );
    brickwork(s, BRICK, f, [0.0, wide], [4.55, TOP - 0.35], 0.3, &windows);
    // The top: lower at both ends, and raised in the middle over a sunk panel.
    for (u, high) in [
        ([0.9, RAISED[0] - 0.5], TOP),
        ([RAISED[0] - 0.5, RAISED[0]], 9.5),
        (RAISED, HIGH),
        ([RAISED[1], RAISED[1] + 0.5], 9.5),
        ([RAISED[1] + 0.5, wide - 0.9], TOP),
    ] {
        slab(s, BRICK, f, u, [TOP - 0.35, high], [-0.3, 0.0]);
        slab(s, C(0x6a6058), f, u, [high, high + 0.07], [-0.33, 0.04]);
    }
    for u in [[0.0, 0.9], [wide - 0.9, wide]] {
        slab(s, C(0x6a6058), f, u, [TOP - 0.35, TOP - 0.28], [-0.33, 0.04]);
    }
    for y in [9.1, 9.6] {
        slab(
            s,
            DARK,
            f,
            [RAISED[0] + 0.35, RAISED[1] - 0.35],
            [y, y + 0.07],
            [0.0, 0.025],
        );
    }
    for u in [RAISED[0] + 0.35, RAISED[1] - 0.42] {
        slab(s, DARK, f, [u, u + 0.07], [9.17, 9.6], [0.0, 0.025]);
    }
    // A long white cornice.
    for (y, d) in [
        ([7.1, 7.22], 0.14),
        ([7.22, 7.72], 0.06),
        ([7.72, 7.84], 0.22),
        ([7.84, 8.0], 0.38),
        ([8.0, 8.1], 0.48),
    ] {
        slab(s, WHITE, f, [0.95, wide - 0.95], y, [0.0, d]);
    }
    for (i, group) in windows.chunks(3).enumerate() {
        for w in group {
            glazed(
                s,
                f,
                w,
                0.14,
                Sash {
                    frame: C(0x3a3f47),
                    glass: GLASS,
                    panes: [2, 1],
                    blind: (i == 1).then_some((C(0x9ba2a6), 0.4)),
                },
            );
        }
        let (a, b) = (group[0].u - 0.7, group[2].u + 0.7);
        slab(s, STONE, f, [a, b], [5.72, 5.94], [-0.05, 0.03]);
        slab(s, STONE, f, [a, b], [3.8, 3.97], [-0.13, 0.08]);
    }
    for i in 0..3 {
        shop(s, f, i);
    }
    // A plain sign over the first in place of its real one, since children play this, and small lights on a wire.
    s.letters(Mat::Trim, "SHOP", f.p(middle(0), 3.2, 0.06), f.right, f.out, 0.075);
    for i in 0..50 {
        let u = 0.8 + 0.33 * i as f32;
        let sag = 0.16 * (u * std::f32::consts::PI / SHOP).sin().abs();
        slab(
            s,
            C(0x1c1c1e),
            f,
            [u, u + 0.33],
            [2.84 - sag, 2.852 - sag],
            [0.1, 0.112],
        );
        slab(
            s,
            M(Mat::SignGlow),
            f,
            [u - 0.02, u + 0.02],
            [2.79 - sag, 2.84 - sag],
            [0.086, 0.126],
        );
    }
}

fn shop(s: &mut Scene, f: Face, i: usize) {
    let (a, b) = (middle(i) - 2.2, middle(i) + 2.2);
    // Small old panes over the bar.
    slab(s, C(0x5a5d66), f, [a, b], [1.62, HEAD], [-0.3, -0.12]);
    for n in 0..=18 {
        let u = (a + (b - a) * n as f32 / 18.0).clamp(a + 0.012, b - 0.012);
        slab(s, FRAME, f, [u - 0.012, u + 0.012], [1.62, HEAD], [-0.12, -0.1]);
    }
    for y in [1.82, 2.04, 2.26] {
        slab(s, FRAME, f, [a, b], [y, y + 0.02], [-0.12, -0.105]);
    }
    slab(s, FRAME, f, [a, b], [1.5, 1.62], [-0.3, -0.04]);
    let coat = Coat {
        post: FRAME,
        frame: FRAME,
        field: C(0x36383e),
        line: C(0x4a4d54),
        rim: FRAME,
        glass: GLASS,
    };
    let foot = [-1.0, -0.7, -0.45][i];
    let y = Levels {
        foot,
        sill: foot + 0.75,
        bar: 1.5,
        head: 1.5,
    };
    let set = -0.12;
    if i == 0 {
        shopfront(
            s,
            f,
            [a, set],
            y,
            coat,
            &[
                (Bay::Glass, 1.73, set),
                (Bay::Glass, 0.15, -0.9),
                (Bay::Door, 1.2, -0.9),
                (Bay::Glass, 0.15, set),
                (Bay::Glass, 1.17, set),
            ],
        );
        return;
    }
    let doors = if i == 1 { (Bay::Pair, 1.7) } else { (Bay::Door, 1.1) };
    let side = (4.4 - doors.1) / 2.0;
    shopfront(
        s,
        f,
        [a, set],
        y,
        coat,
        &[
            (Bay::Glass, side, set),
            (doors.0, doors.1, set),
            (Bay::Glass, side, set),
        ],
    );
    if i == 2 {
        // A wreath over the door.
        let u = middle(2);
        ring(s, C(0x2f5a38), f, [u, 2.06], 0.17, 0.33, [-0.1, 0.0]);
        disc(s, C(0xb03028), f, [u, 1.8], 0.07, 0.02);
    }
}

pub fn rest(s: &mut Scene) {
    let (wide, rear) = (ROW.wide, ROW.rear);
    let tin = C(0xc9c8c3);
    let paints = Paints {
        brick: BRICK,
        cap: C(0x6a6058),
        roof: tin,
        frame: C(0xbdbab0),
        glass: GLASS,
    };
    let windows: Vec<_> = (0..3)
        .flat_map(|i| [middle(i) - 1.6, middle(i) + 1.6])
        .map(|u| Gap::new(-u, 0.55, [4.0, 5.9], 0.0))
        .collect();
    ROW.draw(s, &SITE, &paints, 8.6, &windows);
    // The walls between the shops go on over the roof.
    for i in 1..3 {
        let u = SHOP * i as f32;
        for n in 0..4 {
            let v = |n: usize| 0.32 + (rear - 0.7) * n as f32 / 4.0;
            SITE.cuboid(
                s,
                BRICK,
                [u - 0.13, u + 0.13],
                [7.0, ROW.at(v(n)) + 0.25],
                [v(n), v(n + 1)],
            );
        }
    }
    for [u, v] in [[3.0, 9.0], [8.6, 6.8], [8.9, 12.6], [15.0, 7.4], [15.4, 12.0]] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.4, u + 0.4], [7.2, 8.3], [v - 0.4, v + 0.4]);
    }
    // The porch: a deck upstairs with a rail, under a roof of blue metal.
    let (blue, wood) = (C(0x5f7480), C(0x7a6a58));
    let end = wide - 4.4;
    SITE.slope(
        s,
        [blue, C(0x9a9488)],
        &[
            [-0.1, 7.05, rear + 0.02],
            [end, 7.05, rear + 0.02],
            [end, 6.5, PORCH + 0.15],
            [-0.1, 6.5, PORCH + 0.15],
        ],
    );
    SITE.cuboid(s, wood, [0.0, end], [2.75, 3.0], [rear + 0.02, PORCH]);
    for u in POSTS {
        SITE.cuboid(
            s,
            wood,
            [u - 0.08, u + 0.08],
            [FOOT, 2.75],
            [PORCH - 0.28, PORCH - 0.12],
        );
        SITE.cuboid(s, wood, [u - 0.08, u + 0.08], [3.0, 6.52], [PORCH - 0.28, PORCH - 0.12]);
    }
    for y in [3.12, 3.95] {
        SITE.cuboid(s, wood, [0.0, end], [y, y + 0.07], [PORCH - 0.23, PORCH - 0.17]);
    }
    for i in 0..68 {
        let u = 0.1 + 0.2 * i as f32;
        SITE.cuboid(
            s,
            wood,
            [u - 0.015, u + 0.015],
            [3.19, 3.95],
            [PORCH - 0.215, PORCH - 0.185],
        );
    }
    let back = SITE.behind(rear);
    for i in 0..3 {
        let u = -middle(i);
        for y in [[FOOT, 1.2], [3.02, 5.1]] {
            slab(s, C(0x4c4038), back, [u - 0.48, u + 0.48], y, [0.0, 0.05]);
        }
    }
}
