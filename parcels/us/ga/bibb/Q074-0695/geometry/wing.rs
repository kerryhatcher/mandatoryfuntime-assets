//! The wing south of the corner: four storeys of brown brick, with a flat top.

use super::*;

const BROWN: Ink = C(0x7a5240);
const LOWER: Ink = C(0x9a6a54);
const LINE: Ink = C(0x7c5342);
const CLAY: Ink = C(0x74402f);
const STONE: Ink = C(0xb4aea0);
const ROOF: Ink = C(0xcfccc3);

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(-0.02);
    let columns = [2.3, 5.95, 9.6, 13.25];
    let rows = [[7.75, 10.0], [11.2, 13.45], [14.65, 16.9]];
    let below = columns.map(|u| Gap::new(u, 0.98, [2.95, 5.35], 0.0));
    let above: Vec<_> = columns
        .iter()
        .flat_map(|&u| rows.map(|y| Gap::new(u, 0.98, y, 0.0)))
        .collect();
    slab(s, STONE, f, [0.0, JOINT - 0.03], [FOOT, 1.9], [-0.3, 0.05]);
    brickwork(s, LOWER, f, [0.0, JOINT - 0.03], [1.9, 6.7], 0.3, &below);
    let lines: Vec<f32> = (0..9).map(|k| 2.3 + 0.47 * k as f32).collect();
    joints(s, LINE, f, [0.0, JOINT - 0.03], &lines, &below, 0.0);
    brickwork(s, BROWN, f, [0.0, JOINT - 0.03], [6.7, WING_TOP - 0.1], 0.3, &above);
    for g in below.iter().chain(&above) {
        window(s, f, g);
        sill(s, STONE, f, g);
        slab(
            s,
            LINE,
            f,
            [g.u - g.half - 0.1, g.u + g.half + 0.1],
            [g.spring, g.spring + 0.28],
            [0.0, 0.02],
        );
    }
    for (y, d, ink) in [
        ([6.6, 6.8], 0.12, CLAY),
        ([6.8, 7.2], 0.05, CLAY),
        ([7.2, 7.4], 0.2, CLAY),
        ([17.8, 17.95], 0.12, STONE),
        ([17.95, 18.2], 0.3, STONE),
        ([WING_TOP - 0.1, WING_TOP], 0.05, STONE),
    ] {
        slab(s, ink, f, [0.006, JOINT - 0.036], y, [-0.3, d]);
    }
    // Round ornaments and panels in the wall over the cornice.
    for u in [0.9, JOINT - 0.95] {
        disc(s, STONE, f, [u, 19.6], 0.3, 0.02);
        ring(s, CLAY, f, [u, 19.6], 0.2, 0.26, [0.0, 0.035]);
    }
    slab(s, LINE, f, [2.0, JOINT - 2.05], [18.9, 20.2], [0.0, 0.015]);
    slab(s, BROWN, f, [2.1, JOINT - 2.15], [19.0, 20.1], [0.0, 0.022]);
    sides(s);
}

/// A wide window of a pair of sashes in the middle and a narrow one at each side.
fn window(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b) = (g.u - g.half, g.u + g.half);
    slab(s, GLASS, f, [a, b], [g.foot, g.spring], [-0.2, -0.16]);
    let d = [-0.18, -0.09];
    for u in [
        [a, a + 0.07],
        [b - 0.07, b],
        [g.u - 0.56, g.u - 0.46],
        [g.u + 0.46, g.u + 0.56],
    ] {
        slab(s, DARK, f, u, [g.foot, g.spring], d);
    }
    let middle = (g.foot + g.spring) / 2.0;
    for y in [
        [g.foot, g.foot + 0.07],
        [middle - 0.03, middle + 0.03],
        [g.spring - 0.07, g.spring],
    ] {
        slab(s, DARK, f, [a, b], y, d);
    }
    for u in [g.u - 0.155, g.u + 0.155] {
        slab(s, DARK, f, [u - 0.012, u + 0.012], [g.foot, g.spring], [-0.18, -0.13]);
    }
    for y in [(g.foot + middle) / 2.0, (middle + g.spring) / 2.0] {
        slab(s, DARK, f, [a, b], [y - 0.012, y + 0.012], [-0.18, -0.132]);
    }
}

fn sides(s: &mut Scene) {
    // Over the neighbour in the south, over the roof of the corner building, and at the back.
    let brick = C(0x7d5644);
    slab(
        s,
        brick,
        SITE.left(0.0),
        [-WEST, -0.29],
        [FOOT, WING_TOP - 0.1],
        [-0.3, 0.0],
    );
    slab(
        s,
        brick,
        SITE.right(JOINT),
        [0.29, WEST],
        [EAVE - 0.5, WING_TOP - 0.1],
        [-0.3, 0.0],
    );
    let f = SITE.behind(WEST);
    let windows: Vec<_> = [-2.6, -6.2, -9.8, -13.4]
        .iter()
        .flat_map(|&u| [[3.0, 5.0], [7.75, 9.8], [11.2, 13.25], [14.65, 16.7]].map(|y| Gap::new(u, 0.5, y, 0.0)))
        .collect();
    brickwork(
        s,
        brick,
        f,
        [-JOINT + 0.31, -0.31],
        [FOOT, WING_TOP - 0.1],
        0.3,
        &windows,
    );
    for w in &windows {
        glazed(
            s,
            f,
            w,
            0.12,
            Sash {
                frame: DARK,
                glass: GLASS,
                panes: [1, 1],
                blind: None,
            },
        );
        sill(s, STONE, f, w);
    }
    for plan in [
        [0.0, 0.3, 0.34, WEST],
        [JOINT - 0.34, 0.3, JOINT, WEST],
        [0.35, WEST - 0.34, JOINT - 0.35, WEST],
    ] {
        SITE.cuboid(
            s,
            STONE,
            [plan[0], plan[2]],
            [WING_TOP - 0.1, WING_TOP - 0.02],
            [plan[1], plan[3]],
        );
    }
    SITE.level(
        s,
        ROOF,
        &[
            [0.3, 0.3],
            [JOINT - 0.3, 0.3],
            [JOINT - 0.3, WEST - 0.3],
            [0.3, WEST - 0.3],
        ],
        20.15,
        true,
    );
    SITE.cuboid(s, C(0x86543f), [13.4, JOINT - 0.31], [20.15, 21.0], [11.3, 14.2]);
    SITE.cuboid(s, C(0xb7b4aa), [13.1, 14.6], [20.15, 20.75], [6.3, 10.3]);
    for [u, v] in [[2.2, 2.9], [11.6, 5.4], [11.6, 14.5], [14.6, 17.6]] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.4, u + 0.4], [20.15, 20.9], [v - 0.4, v + 0.4]);
    }
}
