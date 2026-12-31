//! The front on Poplar Street, the other walls, and the roof.

use super::*;

const BRICK: Ink = C(0x9f8257);
const DARK_BRICK: Ink = C(0x84693f);
const STONE: Ink = C(0xbfa878);
const CREAM: Ink = C(0xcfc3a4);
const WHITE: Ink = C(0xd4d3cc);
const GLASS: Ink = C(0x414d57);
const GREEN: Ink = C(0x1d3831);
const DARK_GREEN: Ink = C(0x162b26);
const IRON: Ink = C(0x4b3b34);
const TOP: f32 = 16.1;
/// The green cornice over the ground floor.
const LEDGE: [f32; 2] = [4.05, 5.15];
const SPRING: f32 = 11.3;
const HALF: f32 = 1.12;
const BAYS: [f32; 4] = [3.2, 6.47, 9.73, 13.0];
/// The brick piers at both ends.
const ENDS: [[f32; 2]; 2] = [[0.0, 1.45], [14.75, 16.2]];
/// A place where the boards stand back, with a door that is shut.
const NICHE: [f32; 2] = [2.7, 4.6];
const DOOR: [f32; 2] = [8.7, 9.85];

pub fn door() -> Door {
    Door {
        id: "grants_lounge",
        label: "Backbeat Lantern Hall",
        hinge: SITE.p3(DOOR[0] + 0.07, FLOOR, 1.86),
        along: SITE.0.u,
        into: SITE.0.v,
        width: 1.0,
        height: 2.15,
        mat: Mat::Charcoal,
        panes: 0,
        open: false,
    }
}

const COLUMNS: [f32; 2] = [6.95, 8.4];

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let wide = ROW.wide;
    let low = BAYS.map(|u| Gap::new(u, HALF, [5.4, 8.15], 0.0));
    let high = BAYS.map(|u| Gap::new(u, HALF, [9.3, SPRING + HALF], HALF));
    let gaps: Vec<_> = low.iter().chain(&high).copied().collect();
    brickwork(s, BRICK, f, [0.0, wide], [LEDGE[0] - 0.05, TOP - 0.05], 0.35, &gaps);
    for (g, h) in low.iter().zip(&high) {
        lower(s, f, g);
        upper(s, f, h);
    }
    piers(s, f);
    // The frieze, the brackets over the piers, and the great cornice.
    for (y, d) in [([13.42, 13.56], 0.1), ([13.56, 13.66], 0.18), ([14.86, 14.96], 0.12)] {
        slab(s, STONE, f, [0.0, wide], y, [0.0, d]);
    }
    for i in 0..9 {
        let y = 13.8 + 0.115 * i as f32;
        slab(s, DARK_BRICK, f, [0.05, wide - 0.05], [y, y + 0.03], [0.0, 0.02]);
    }
    for u in [0.35, 1.05, 4.83, 8.1, 11.37, 15.15, 15.85] {
        for (y, d) in [
            ([13.9, 14.1], 0.14),
            ([14.1, 14.7], 0.22),
            ([14.7, 14.95], 0.34),
            ([14.95, 15.2], 0.5),
        ] {
            slab(s, STONE, f, [u - 0.2, u + 0.2], y, [0.0, d]);
        }
    }
    for (y, d) in [
        ([15.2, 15.36], 0.34),
        ([15.36, 15.62], 0.5),
        ([15.62, 15.96], 0.62),
        ([15.96, TOP], 0.7),
    ] {
        slab(s, CREAM, f, [-0.04, wide + 0.04], y, [-0.3, d]);
    }
    ground(s, f);
    let tin = C(0xc3c5c5);
    let paints = Paints {
        brick: C(0x8a4f3d),
        cap: C(0x5f574d),
        roof: tin,
        frame: C(0xbdbab0),
        glass: GLASS,
    };
    let windows: Vec<_> = [5.2, 9.0]
        .into_iter()
        .flat_map(|y| [2.4, 6.2, 10.0, 13.8].map(|u| Gap::new(-u, 0.6, [y, y + 2.0], 0.14)))
        .collect();
    ROW.draw(s, &SITE, &paints, TOP, &windows);
    for [u, v] in [[4.0, 9.0], [11.0, 9.6], [4.4, 17.0], [12.0, 18.0]] {
        SITE.cuboid(s, C(0x8f9391), [u - 0.45, u + 0.45], [11.8, 14.0], [v - 0.45, v + 0.45]);
    }
    let back = SITE.behind(ROW.rear);
    slab(s, C(0x3a4147), back, [-3.0, -2.0], [FOOT, 1.2], [0.0, 0.05]);
}

/// A window of the second storey: two sashes, with small panes over them.
fn lower(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b, bar) = (g.u - g.half, g.u + g.half, 7.55);
    slab(s, GLASS, f, [a, b], [g.foot, g.spring], [-0.24, -0.2]);
    for u in [[a, a + 0.12], [b - 0.12, b]] {
        slab(s, WHITE, f, u, [g.foot, g.spring], [-0.2, -0.05]);
    }
    for (y, d) in [
        ([g.foot, g.foot + 0.1], -0.06),
        ([g.spring - 0.1, g.spring], -0.06),
        ([bar - 0.06, bar + 0.06], -0.07),
        ([6.45, 6.53], -0.1),
    ] {
        slab(s, WHITE, f, [a + 0.12, b - 0.12], y, [-0.2, d]);
    }
    slab(
        s,
        WHITE,
        f,
        [g.u - 0.12, g.u + 0.12],
        [g.foot + 0.1, g.spring - 0.1],
        [-0.2, -0.055],
    );
    for u in [g.u - 0.56, g.u + 0.56] {
        slab(
            s,
            WHITE,
            f,
            [u - 0.02, u + 0.02],
            [bar + 0.06, g.spring - 0.1],
            [-0.2, -0.11],
        );
    }
    slab(
        s,
        STONE,
        f,
        [a - 0.12, b + 0.12],
        [g.foot - 0.16, g.foot + 0.02],
        [-0.18, 0.09],
    );
    slab(
        s,
        STONE,
        f,
        [a - 0.12, b + 0.12],
        [g.spring - 0.02, g.spring + 0.2],
        [-0.18, 0.04],
    );
}

/// A window of the top storey: two arched lights under a round one, in a deep arch.
fn upper(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b) = (g.u - g.half, g.u + g.half);
    let shape: Vec<_> = g.head(0.0).into_iter().chain([[b, g.foot], [a, g.foot]]).collect();
    poly(s, GLASS, f, &shape, -0.2);
    let d = [-0.19, -0.05];
    band(s, WHITE, f, &g.inset(0.12).head(0.0), &g.head(0.0), d);
    for u in [[a, a + 0.12], [b - 0.12, b]] {
        slab(s, WHITE, f, u, [g.foot, g.spring], d);
    }
    slab(
        s,
        WHITE,
        f,
        [a + 0.12, b - 0.12],
        [g.foot, g.foot + 0.1],
        [-0.19, -0.06],
    );
    slab(s, WHITE, f, [a + 0.12, b - 0.12], [10.28, 10.36], [-0.19, -0.1]);
    slab(
        s,
        WHITE,
        f,
        [g.u - 0.12, g.u + 0.12],
        [g.foot + 0.1, g.spring + 0.05],
        [-0.19, -0.055],
    );
    let half = g.half / 2.0;
    for side in [-1.0, 1.0] {
        let head = |by: f32| arch(g.u + side * half, half - by, g.spring - 0.1, half - by, 10);
        band(s, WHITE, f, &head(0.11), &head(0.01), [-0.19, -0.065]);
    }
    ring(s, WHITE, f, [g.u, g.spring + 0.68], 0.24, 0.35, [-0.19, -0.07]);
    // The arch: brick on end, and a moulding that ends on small capitals.
    band(s, DARK_BRICK, f, &g.head(0.03), &g.head(0.3), [0.0, 0.03]);
    band(s, STONE, f, &g.head(0.3), &g.head(0.47), [0.0, 0.1]);
    slab(
        s,
        STONE,
        f,
        [a - 0.1, b + 0.1],
        [g.foot - 0.16, g.foot + 0.02],
        [-0.17, 0.09],
    );
    for side in [-1.0, 1.0] {
        let u = g.u + side * (g.half + 0.255);
        slab(
            s,
            STONE,
            f,
            [u - 0.24, u + 0.24],
            [g.spring - 0.32, g.spring + 0.02],
            [0.0, 0.12],
        );
        slab(
            s,
            BRICK,
            f,
            [u - 0.17, u + 0.17],
            [g.foot + 0.05, g.spring - 0.32],
            [0.0, 0.05],
        );
    }
}

fn piers(s: &mut Scene, f: Face) {
    for [a, b] in ENDS {
        // Bands of brick from the ledge up to a carved shield.
        for i in 0..15 {
            let y = 5.45 + 0.42 * i as f32;
            slab(s, BRICK, f, [a + 0.06, b - 0.06], [y, y + 0.35], [0.0, 0.1]);
        }
        slab(s, STONE, f, [a, b], [LEDGE[1], 5.4], [0.0, 0.16]);
        let u = (a + b) / 2.0;
        prism(
            s,
            STONE,
            f,
            &[
                [u, 11.9],
                [u + 0.36, 12.3],
                [u + 0.36, 13.1],
                [u - 0.36, 13.1],
                [u - 0.36, 12.3],
            ],
            [0.0, 0.12],
        );
        disc(s, CREAM, f, [u, 12.62], 0.24, 0.18);
    }
    // Leaves in the corners between the arches, and small columns under them.
    for pair in BAYS.windows(2) {
        let u = (pair[0] + pair[1]) / 2.0;
        prism(
            s,
            STONE,
            f,
            &[[u, 12.05], [u + 0.42, 13.05], [u - 0.42, 13.05]],
            [0.0, 0.08],
        );
        disc(s, CREAM, f, [u, 12.72], 0.17, 0.12);
        slab(s, STONE, f, [u - 0.3, u + 0.3], [LEDGE[1], 5.38], [0.0, 0.14]);
        slab(s, BRICK, f, [u - 0.24, u + 0.24], [5.38, 7.95], [0.0, 0.06]);
        slab(s, STONE, f, [u - 0.29, u + 0.29], [7.95, 8.2], [0.0, 0.11]);
    }
    for (y, d) in [([8.62, 8.74], 0.08), ([8.95, 9.08], 0.1)] {
        slab(s, STONE, f, [1.45, 14.75], y, [0.0, d]);
    }
}

fn ground(s: &mut Scene, f: Face) {
    let wide = ROW.wide;
    let [p, _, q, back] = PORCH;
    for (y, d) in [
        ([LEDGE[0], 4.3], 0.12),
        ([4.3, 4.72], 0.06),
        ([4.72, 4.86], 0.2),
        ([4.86, 5.02], 0.36),
        ([5.02, LEDGE[1]], 0.46),
    ] {
        slab(s, GREEN, f, [-0.02, wide + 0.02], y, [-0.3, d]);
    }
    // Boards in long panels, on both sides of the porch.
    for [a, b] in [[0.95, NICHE[0]], [NICHE[1], p], [q, wide - 0.95]] {
        slab(s, GREEN, f, [a, b], [FOOT, LEDGE[0]], [-0.3, 0.0]);
        for y in [[-0.45, -0.33], [1.62, 1.74], [LEDGE[0] - 0.14, LEDGE[0] - 0.002]] {
            slab(s, DARK_GREEN, f, [a, b], y, [0.0, 0.035]);
        }
        let count = ((b - a) / 1.15).round() as usize;
        for i in 1..count {
            let u = a + (b - a) * i as f32 / count as f32;
            slab(
                s,
                DARK_GREEN,
                f,
                [u - 0.03, u + 0.03],
                [FOOT, LEDGE[0] - 0.14],
                [0.0, 0.025],
            );
        }
    }
    for [a, b] in [[0.0, 0.95], [wide - 0.95, wide]] {
        slab(s, GREEN, f, [a, b], [FOOT, LEDGE[0]], [-0.3, 0.05]);
        slab(s, GREEN, f, [a + 0.12, b - 0.12], [-0.2, 3.3], [0.05, 0.1]);
        for y in [[-1.1, -0.35], [3.45, 3.62], [3.75, LEDGE[0]]] {
            slab(s, GREEN, f, [a + 0.03, b - 0.03], y, [0.05, 0.14]);
        }
    }
    // The niche with its shut door.
    let deep = SITE.facing(0.42);
    slab(s, DARK_GREEN, deep, NICHE, [FOOT, LEDGE[0]], [-0.2, 0.0]);
    for u in [2.82, 3.66] {
        for y in [[-1.0, 0.1], [0.25, 1.3], [1.45, 2.4]] {
            slab(s, GREEN, deep, [u, u + 0.76], y, [0.0, 0.03]);
        }
    }
    // The porch: green walls, a black ceiling, two iron columns.
    let porch = SITE.facing(back);
    let gap = Gap::new(
        (DOOR[0] + DOOR[1]) / 2.0,
        (DOOR[1] - DOOR[0]) / 2.0,
        [FLOOR - 0.06, FLOOR + 2.2],
        0.0,
    );
    brickwork(s, DARK_GREEN, porch, [p, q], [FOOT, LEDGE[0]], 0.12, &[gap]);
    slab(
        s,
        DARK_GREEN,
        SITE.right(p),
        [0.305, back],
        [FOOT, LEDGE[0]],
        [-0.25, 0.0],
    );
    slab(
        s,
        DARK_GREEN,
        SITE.left(q),
        [-back, -0.305],
        [FOOT, LEDGE[0]],
        [-0.1, 0.0],
    );
    SITE.level(s, C(0x1c1d1f), &[[p, 0.0], [q, 0.0], [q, back], [p, back]], 3.6, false);
    slab(s, GREEN, f, [p, q], [3.55, LEDGE[0]], [-0.3, -0.002]);
    // The door to the flats upstairs, beside the club's.
    for u in [7.1, 7.62] {
        for y in [[-0.75, 0.15], [0.3, 1.2]] {
            slab(s, GREEN, porch, [u, u + 0.44], y, [0.0, 0.025]);
        }
    }
    slab(s, GREEN, porch, [7.0, 8.16], [1.34, 1.46], [0.0, 0.045]);
    slab(s, M(Mat::Gold), porch, [7.14, 7.18], [0.1, 0.2], [0.025, 0.07]);
    for u in COLUMNS {
        let at = SITE.at(u, 0.17);
        lathe(
            s,
            IRON,
            [at.x, at.y],
            &[
                (FOOT, 0.17),
                (-0.55, 0.17),
                (-0.45, 0.13),
                (2.9, 0.11),
                (3.0, 0.16),
                (3.2, 0.12),
                (3.5, 0.17),
                (3.56, 0.17),
            ],
            12,
            0.0,
        );
    }
    // A board over the door, a lamp, and posters in frames.
    slab(s, C(0xb8ad95), porch, [8.55, 9.98], [1.62, 2.02], [0.0, 0.05]);

    s.letters(
        Mat::Maroon,
        "MUSIC ROOM",
        porch.p(9.26, 1.82, 0.056),
        porch.right,
        porch.out,
        0.019,
    );
    wall_lantern(s, porch, 9.28, 2.9);
    for (u, ink) in [(11.0, 0xc9c0aa), (12.05, 0xd0663e), (13.1, 0x8a93a8)] {
        slab(s, C(0x6e4a2c), f, [u - 0.36, u + 0.36], [-0.05, 1.3], [0.0, 0.07]);
        slab(s, C(0xd6d2c6), f, [u - 0.3, u + 0.3], [0.02, 1.23], [0.0, 0.078]);
        for (i, y) in [0.1, 0.68].into_iter().enumerate() {
            let shift = 0.04 * i as f32;
            slab(
                s,
                C(ink),
                f,
                [u - 0.26 + shift, u + 0.22 + shift],
                [y, y + 0.46],
                [0.0, 0.086],
            );
        }
    }
    // A small red sign that stands out by the way in.
    slab(
        s,
        C(0xb02a2a),
        SITE.right(q + 0.12),
        [-0.55, -0.1],
        [1.75, 2.45],
        [-0.02, 0.02],
    );
}
