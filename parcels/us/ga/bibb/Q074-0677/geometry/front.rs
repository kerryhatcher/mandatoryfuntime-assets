//! The front on Poplar Street, the other walls, and the roofs.

use super::{super::poplar_st_552::west::*, *};

const RED: Ink = C(0x6a2a2a);
const GLASS: Ink = C(0x4a565a);
const BLACK: Ink = C(0x18181a);
const TIN: Ink = C(0xb9babb);
/// The two old shops, between their piers.
const SHOPS: [[f32; 2]; 2] = [[0.85, 7.98], [8.78, 15.8]];
/// The way in.
const DOOR: [f32; 2] = [2.0, 3.15];
const SILL: f32 = -0.98;
/// The head of the shop glass, and the foot of the prism glass over it.
pub const HEAD: [f32; 2] = [1.3, 1.62];

pub fn door() -> Door {
    Door {
        id: "dannenberg_west",
        label: "Dannenberg West",
        hinge: SITE.p3(DOOR[0] + 0.07, FLOOR, 0.12),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 1.0,
        height: 2.2,
        mat: Mat::Trim,
        panes: 1,
        open: false,
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    for u in SHOPS {
        arches(s, &SITE, u, RED);
        prisms(s, f, u);
        awning(s, &SITE, [u[0] + 0.03, u[1] - 0.03], [0.86, 1.6], 1.05);
    }
    for u in [[0.0, SHOPS[0][0]], [SHOPS[0][1], SHOPS[1][0]], [SHOPS[1][1], wide]] {
        pier(s, &SITE, u, FOOT);
    }
    shops(s, f);
    let paints = Paints {
        brick: C(0x8a4f3d),
        cap: COPING,
        roof: TIN,
        frame: C(0xbdbab0),
        glass: C(0x44525c),
    };
    let windows: Vec<_> = [-1.05, 4.25]
        .into_iter()
        .flat_map(|y| [2.2, 6.2, 10.6, 14.4].map(|u| Gap::new(-u, 0.62, [y, y + 2.1], 0.14)))
        .collect();
    ROW.sides(s, &SITE, &paints, TOP, &windows);
    let rear = ROW.rear;
    for u in [[0.3, SPINE], [SPINE, wide - 0.3]] {
        ridged(s, &SITE, u, [0.3, rear - 0.28], [8.08, 8.95], TIN);
        let middle = (u[0] + u[1]) / 2.0;
        prism(
            s,
            paints.brick,
            SITE.behind(rear),
            &[[-u[1], 8.12], [-u[0], 8.12], [-middle, 9.02]],
            [-0.28, 0.0],
        );
    }
    for [u, v] in [
        [3.0, 9.0],
        [6.2, 14.0],
        [3.0, 22.0],
        [11.0, 11.0],
        [14.0, 17.0],
        [11.0, 26.0],
    ] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.4, u + 0.4], [8.2, 9.6], [v - 0.4, v + 0.4]);
    }
}

/// Old glass of small prisms, gone violet in the sun, over an awning.
fn prisms(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let (low, high) = (HEAD[1], LINTEL);
    slab(
        s,
        C(0x9c98b8),
        f,
        [a + 0.08, b - 0.08],
        [low + 0.08, high - 0.08],
        [-0.13, -0.11],
    );
    for u in [[a, a + 0.08], [b - 0.08, b]] {
        slab(s, RED, f, u, [low, high], [-0.24, 0.0]);
    }
    for y in [[low, low + 0.08], [high - 0.08, high]] {
        slab(s, RED, f, [a + 0.08, b - 0.08], y, [-0.24, 0.0]);
    }
    let count = ((b - a) / 0.16) as usize;
    for i in 1..count {
        let u = a + (b - a) * i as f32 / count as f32;
        let wide = if i % (count / 4) == 0 { 0.03 } else { 0.006 };
        slab(
            s,
            C(0x4b4a5c),
            f,
            [u - wide, u + wide],
            [low + 0.08, high - 0.08],
            [-0.145, -0.095],
        );
    }
    for i in 1..6 {
        let y = low + (high - low) * i as f32 / 6.0;
        slab(
            s,
            C(0x4b4a5c),
            f,
            [a + 0.08, b - 0.08],
            [y - 0.006, y + 0.006],
            [-0.14, -0.1],
        );
    }
}

/// The glass at the pavement: the side light and the door, then a flat's window, and the window of the flat in the west.
fn shops(s: &mut Scene, f: Face) {
    let ([a, b], [p, q]) = (SHOPS[0], DOOR);
    slab(s, RED, f, [a, b], HEAD, [-0.24, -0.02]);
    slab(s, RED, f, [q + 0.02, b], [FOOT, SILL], [-0.22, -0.02]);
    slab(s, RED, f, SHOPS[1], HEAD, [-0.24, -0.02]);
    slab(s, RED, f, SHOPS[1], [FOOT, SILL], [-0.22, -0.02]);
    // The black side light with the number down it.
    slab(s, BLACK, f, [a, p - 0.02], [FOOT, HEAD[0]], [-0.22, -0.08]);
    for (i, n) in ["5", "6", "6"].into_iter().enumerate() {
        s.letters(
            Mat::Trim,
            n,
            f.p((a + p) / 2.0, 0.42 - 0.5 * i as f32, -0.07),
            f.right,
            f.out,
            0.058,
        );
    }
    // White frames round the door, and a pane over it.
    let white = C(0xc9c9c4);
    for u in [[p - 0.02, p + 0.045], [q - 0.045, q + 0.02]] {
        slab(s, white, f, u, [FLOOR - 0.05, HEAD[0]], [-0.22, -0.02]);
    }
    slab(
        s,
        white,
        f,
        [p + 0.045, q - 0.045],
        [FLOOR + 2.24, FLOOR + 2.34],
        [-0.22, -0.03],
    );
    slab(
        s,
        M(Mat::ClearGlass),
        f,
        [p + 0.045, q - 0.045],
        [FLOOR + 2.34, HEAD[0]],
        [-0.13, -0.11],
    );
    slab(s, COPING, f, [p - 0.02, q + 0.02], [FOOT, FLOOR - 0.012], [-0.3, 0.06]);
    for ([a, b], panes, glass) in [([q + 0.02, b], 3, GLASS), (SHOPS[1], 4, M(Mat::ClearGlass))] {
        slab(s, glass, f, [a, b], [SILL, HEAD[0]], [-0.13, -0.11]);
        for i in 0..=panes {
            let u = (a + (b - a) * i as f32 / panes as f32).clamp(a + 0.04, b - 0.04);
            slab(s, white, f, [u - 0.04, u + 0.04], [SILL, HEAD[0]], [-0.18, -0.04]);
        }
    }
}
