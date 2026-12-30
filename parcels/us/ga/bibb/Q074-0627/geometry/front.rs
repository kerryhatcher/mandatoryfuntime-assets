//! The outside: the stone front with its terrace, the sides, the roofs and the canopy over the drive.

use super::*;

const BRICK: Ink = C(0x8a5a48);
const ROOF: Ink = C(0xd6d5cf);
const TOP: f32 = 21.35;
/// Where the towers end.
const TOWERS: [f32; 2] = [5.15, WIDE - 5.15];

/// The terrace before the front, with three steps on three sides.
pub fn terrace(m: &mut Model) {
    for (i, top) in [LOBBY - 0.04, 12.05, 11.88, 11.71].into_iter().enumerate() {
        let out = 0.36 * i as f32;
        let (a, b) = (0.75 - out * 0.4, WIDE - 0.75 + out * 0.4);
        let near = if i == 0 { 0.3 } else { -3.0 - out + 0.36 };
        m.floor(
            SITE.plan([a, -3.0 - out, b, near]),
            top,
            top - 10.6,
            Mat::Putty,
            Mat::Putty,
        );
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let ends = [2.6, WIDE - 2.6];
    let bays = [-1.0, 0.0, 1.0].map(|k| MIDDLE + BAY * k);
    let mut gaps: Vec<Gap> = bays
        .iter()
        .map(|&u| Gap::new(u, 0.8, [LOBBY - 0.01, 15.35], 0.0))
        .collect();
    gaps.extend(ends.map(|u| Gap::new(u, 0.72, [LOBBY - 0.01, 15.35], 0.0)));
    gaps.extend(ends.map(|u| Gap::new(u, 0.38, [17.4, 19.6], 0.0)));
    gaps.extend(bays.map(|u| Gap::new(u, 0.8, [17.4, 19.35], 0.0)));
    brickwork(s, STONE, f, [0.0, WIDE], [10.6, TOP - 0.3], 0.29, &gaps);
    blocks(s, f, [0.0, TOWERS[0]], &gaps);
    blocks(s, f, [TOWERS[1], WIDE], &gaps);
    for (k, g) in gaps.iter().enumerate() {
        if g.foot > 15.0 {
            glazed(
                s,
                f,
                g,
                0.22,
                Sash {
                    frame: FRAME,
                    glass: GLASS,
                    panes: [if g.half > 0.5 { 2 } else { 1 }, 1],
                    blind: None,
                },
            );
            continue;
        }
        // The glass over each door, and the doors; those in the middle are real ones.
        slab(
            s,
            C(0x39444c),
            f,
            [g.u - g.half, g.u + g.half],
            [14.6, 15.35],
            [-0.27, -0.2],
        );
        for y in [[LOBBY + 2.24, 14.62], [15.28, 15.35]] {
            slab(s, FRAME, f, [g.u - g.half, g.u + g.half], y, [-0.28, -0.12]);
        }
        if k != 1 {
            shut(s, f, g);
        }
    }
    // Fluted piers between the bays, and the fans of stone between their windows.
    for k in [-1.5, -0.5, 0.5, 1.5] {
        let u = MIDDLE + BAY * k;
        slab(s, STONE, f, [u - 0.42, u + 0.42], [LOBBY - 0.1, 19.75], [0.0, 0.14]);
        for i in 0..5 {
            let x = u - 0.3 + 0.15 * i as f32;
            slab(s, SHADE, f, [x - 0.03, x + 0.03], [LOBBY + 0.3, 19.5], [0.0, 0.146]);
        }
        slab(
            s,
            SHADE,
            f,
            [u - 0.46, u + 0.46],
            [LOBBY - 0.1, LOBBY + 0.25],
            [0.0, 0.18],
        );
    }
    for u in bays {
        slab(s, STONE, f, [u - 0.8, u + 0.8], [15.85, 17.2], [0.0, 0.05]);
        for (r, ink) in [(0.72, SHADE), (0.6, STONE), (0.48, SHADE), (0.36, STONE), (0.24, SHADE)] {
            poly(
                s,
                ink,
                f,
                &arch(u, r, 15.95, r * 1.5, 12)
                    .into_iter()
                    .chain([[u + r, 15.95], [u - r, 15.95]])
                    .collect::<Vec<_>>(),
                0.056 + (0.72 - r) * 0.05,
            );
        }
    }
    winged_moons(s, f, ends);
    frieze(s, f);
    towers(s);
    sides(s);
    roofs(s);
}

/// The joints between the blocks of stone.
fn blocks(s: &mut Scene, f: Face, [a, b]: [f32; 2], gaps: &[Gap]) {
    let clear = |u: f32, y: f32| {
        gaps.iter()
            .all(|g| (u - g.u).abs() > g.half + 0.06 || y < g.foot - 0.05 || y > g.top() + 0.05)
    };
    let (rows, step) = (15, 0.6);
    for i in 0..rows {
        let y = LOBBY + step * i as f32;
        let parts = 9;
        for k in 0..parts {
            let (p, q) = (
                a + (b - a) * k as f32 / parts as f32,
                a + (b - a) * (k + 1) as f32 / parts as f32,
            );
            if clear(p, y) && clear(q, y) && clear((p + q) / 2.0, y) {
                panel(s, SHADE, f, [p, q], [y - 0.012, y + 0.012], 0.004);
            }
        }
        for k in 0..4 {
            let u = a + 0.55 + 1.3 * k as f32 + if i % 2 == 0 { 0.0 } else { 0.6 };
            if u < b - 0.2 && clear(u, y + 0.3) && clear(u, y) && clear(u, y + step) {
                panel(
                    s,
                    SHADE,
                    f,
                    [u - 0.01, u + 0.01],
                    [y, (y + step).min(TOP - 0.35)],
                    0.004,
                );
            }
        }
    }
}

/// A pair of doors that are shut, with boards behind their glass.
fn shut(s: &mut Scene, f: Face, g: &Gap) {
    let top = LOBBY + 2.24;
    slab(
        s,
        C(0xa9793f),
        f,
        [g.u - g.half, g.u + g.half],
        [LOBBY, top],
        [-0.3, -0.22],
    );
    for way in [-1.0, 1.0] {
        for x in [0.045, g.half - 0.06] {
            let u = g.u + way * x;
            slab(s, FRAME, f, [u - 0.045, u + 0.045], [LOBBY, top], [-0.22, -0.16]);
        }
    }
    for y in [LOBBY + 0.12, LOBBY + 1.05, top - 0.06] {
        slab(
            s,
            FRAME,
            f,
            [g.u - g.half, g.u + g.half],
            [y - 0.07, y + 0.06],
            [-0.22, -0.165],
        );
    }
}

/// Over the doors of the towers: a moon with a star between two wings.
fn winged_moons(s: &mut Scene, f: Face, at: [f32; 2]) {
    for u in at {
        slab(s, STONE, f, [u - 1.05, u + 1.05], [15.45, 15.7], [0.0, 0.1]);
        for way in [-1.0, 1.0] {
            for i in 0..7 {
                let a = (0.12 + 0.19 * i as f32) * way;
                let long = 0.92 - 0.05 * (i as f32 - 3.0).abs();
                let from = [u + way * 0.12, 16.42];
                let to = [
                    from[0] + long * a.sin(),
                    16.42 - 0.62 * a.cos().max(0.1) + 0.1 * i as f32 * 0.4,
                ];
                bar(
                    s,
                    if i % 2 == 0 { SHADE } else { STONE },
                    f,
                    from,
                    to,
                    0.17,
                    [0.0, 0.1 + 0.012 * i as f32],
                );
            }
        }
        ring(s, STONE, f, [u, 15.98], 0.17, 0.27, [0.0, 0.21]);
        disc(s, DARK, f, [u, 15.98], 0.17, 0.1);
        for i in 0..5 {
            let a = TAU * i as f32 / 5.0;
            bar(
                s,
                STONE,
                f,
                [u, 15.98],
                [u + 0.13 * a.sin(), 15.98 + 0.13 * a.cos()],
                0.05,
                [0.1, 0.19],
            );
        }
    }
}

/// Camels in a row with those who lead them, over a band of leaves.
fn frieze(s: &mut Scene, f: Face) {
    let [a, b] = TOWERS;
    slab(s, STONE, f, [a, b], [19.75, 20.25], [0.0, 0.08]);
    let leaves = 40;
    for i in 0..leaves {
        let u = a + (b - a) * (i as f32 + 0.5) / leaves as f32;
        disc(s, SHADE, f, [u, 20.08], 0.08, 0.087);
        slab(s, SHADE, f, [u - 0.05, u + 0.05], [19.82, 20.0], [0.0, 0.092]);
    }
    slab(s, SHADE, f, [a, b], [20.25, 20.32], [0.0, 0.16]);
    slab(s, SHADE, f, [a, b], [20.32, 21.12], [0.0, 0.03]);
    let count = 8;
    let d = [0.0, 0.085];
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.55) / count as f32;
        let y = 20.36;
        for x in [-0.28, -0.18, 0.12, 0.22] {
            slab(s, STONE, f, [u + x - 0.03, u + x + 0.03], [y, y + 0.36], d);
        }
        prism(
            s,
            STONE,
            f,
            &[
                [u - 0.33, y + 0.32],
                [u + 0.28, y + 0.32],
                [u + 0.3, y + 0.5],
                [u + 0.08, y + 0.53],
                [u - 0.03, y + 0.7],
                [u - 0.15, y + 0.53],
                [u - 0.33, y + 0.48],
            ],
            d,
        );
        bar(s, STONE, f, [u + 0.26, y + 0.44], [u + 0.45, y + 0.4], 0.09, d);
        bar(s, STONE, f, [u + 0.44, y + 0.38], [u + 0.46, y + 0.64], 0.08, d);
        slab(s, STONE, f, [u + 0.42, u + 0.6], [y + 0.6, y + 0.7], d);
        // The one who leads it.
        let v = u - 0.55;
        slab(s, STONE, f, [v - 0.08, v + 0.08], [y, y + 0.52], [0.0, 0.075]);
        disc(s, STONE, f, [v, y + 0.6], 0.07, 0.08);
    }
    slab(s, STONE, f, [a, b], [21.12, TOP], [-0.3, 0.12]);
    // Heads of stone along the top.
    for i in 0..7 {
        let p = SITE.at(a + 0.35 + (b - a - 0.7) * i as f32 / 6.0, 0.05);
        lathe(
            s,
            DARK,
            [p.x, p.y],
            &[
                (TOP, 0.17),
                (TOP + 0.1, 0.17),
                (TOP + 0.16, 0.08),
                (TOP + 0.22, 0.14),
                (TOP + 0.34, 0.14),
                (TOP + 0.44, 0.05),
            ],
            10,
            0.0,
        );
    }
}

/// The stepped tops of both towers, each with an urn.
fn towers(s: &mut Scene) {
    for [a, b] in [[0.0, TOWERS[0]], [TOWERS[1], WIDE]] {
        SITE.cuboid(s, STONE, [a - 0.05, b + 0.05], [TOP - 0.3, TOP], [-0.06, 5.0]);
        for i in 0..6 {
            let inside = 0.12 + 0.34 * i as f32;
            SITE.cuboid(
                s,
                if i % 2 == 0 { DARK } else { SHADE },
                [a + inside, b - inside],
                [TOP - 0.05 + 0.26 * i as f32, TOP + 0.21 + 0.26 * i as f32],
                [inside, 5.0 - inside],
            );
        }
        let p = SITE.at((a + b) / 2.0, 2.5);
        let y = TOP + 1.51;
        lathe(
            s,
            DARK,
            [p.x, p.y],
            &[
                (y, 0.5),
                (y + 0.12, 0.5),
                (y + 0.14, 0.36),
                (y + 0.75, 0.42),
                (y + 0.8, 0.52),
                (y + 0.96, 0.52),
                (y + 0.98, 0.3),
            ],
            16,
            0.0,
        );
    }
}

fn sides(s: &mut Scene) {
    let deep = BLOCK[1];
    for (f, west) in [(SITE.left(0.0), true), (SITE.right(WIDE), false)] {
        let at = |v: f32| if west { -v } else { v };
        let mut gaps = vec![
            Gap::new(at(2.6), 0.45, [17.4, 19.5], 0.0),
            Gap::new(at(2.6), 0.6, [13.2, 15.2], 0.0),
        ];
        gaps.extend([6.4, 8.8, 11.2].iter().flat_map(|&v| {
            [
                Gap::new(at(v), 0.6, [17.5, 19.5], 0.0),
                Gap::new(at(v), 0.6, [13.2, 15.2], 0.0),
            ]
        }));
        let span = if west { [-deep, 0.0] } else { [0.0, deep] };
        brickwork(s, STONE, f, span, [8.5, TOP - 0.3], 0.3, &gaps);
        for g in &gaps {
            glazed(
                s,
                f,
                g,
                0.15,
                Sash {
                    frame: FRAME,
                    glass: GLASS,
                    panes: [2, 2],
                    blind: None,
                },
            );
            sill(s, SHADE, f, g);
        }
        SITE.cuboid(
            s,
            SHADE,
            if west { [-0.05, 0.3] } else { [WIDE - 0.3, WIDE + 0.05] },
            [TOP - 0.3, TOP],
            [5.0, deep],
        );
        for y in [13.0, 14.8, 16.6, 18.4, 20.2] {
            for (p, q) in [(0.05, 1.7), (3.4, 5.6), (12.0, deep)] {
                panel(
                    s,
                    SHADE,
                    f,
                    if west { [-q, -p] } else { [p, q] },
                    [y - 0.012, y + 0.012],
                    0.004,
                );
            }
        }
    }
    // Vines over the corner, seen on the photos of both years.
    for i in 0..22 {
        let t = i as f32 / 21.0;
        let v = 0.5 + 1.7 * ((i * 7 % 11) as f32 / 10.0);
        let p = SITE.p3(-0.06, 11.0 + 9.6 * t, v);
        s.mat(Mat::Ivy).tuft(p, Vec3::new(0.12, 0.34, 0.36 - 0.18 * t));
    }
    // The block of the hall: stone beside the front, brick from there on.
    let [u0, v0, u1, v1] = BLOCK;
    let front = SITE.facing(v0);
    slab(s, STONE, front, [u0, -0.01], [8.0, TOP], [-0.3, 0.0]);
    slab(s, STONE, front, [WIDE + 0.01, u1], [8.0, TOP], [-0.3, 0.0]);
    for (f, west) in [(SITE.left(u0), true), (SITE.right(u1), false)] {
        let at = |v: f32| if west { -v } else { v };
        let span = |p: f32, q: f32| if west { [-q, -p] } else { [p, q] };
        slab(s, STONE, f, span(v0, 17.3), [7.0, TOP], [-0.3, 0.0]);
        let gaps: Vec<_> = hall::SIDES
            .iter()
            .flat_map(|&v| hall::ROWS.map(|y| Gap::new(at(v), hall::HALF, y, 0.0)))
            .collect();
        brickwork(s, BRICK, f, span(17.3, v1), [FOOT, 22.95], 0.3, &gaps);
        for g in &gaps {
            steel_window(s, f, g);
        }
        for v in [19.0, 23.2, 28.9, v1 - 0.4] {
            slab(
                s,
                C(0x7a4d3e),
                f,
                [at(v) - 0.35, at(v) + 0.35],
                [FOOT, 22.6],
                [0.0, 0.12],
            );
        }
    }
    let back = SITE.behind(v1);
    let gaps: Vec<_> = hall::NORTHS
        .iter()
        .filter(|u| **u != 0.0)
        .flat_map(|&u| hall::ROWS.map(|y| Gap::new(-(MIDDLE + u), hall::HALF, y, 0.0)))
        .collect();
    brickwork(s, BRICK, back, [-u1, -u0], [12.0, 22.95], 0.3, &gaps);
    for g in &gaps {
        steel_window(s, back, g);
    }
    SITE.cuboid(s, SHADE, [u0 - 0.05, u1 + 0.05], [22.95, 23.1], [19.3, v1 + 0.05]);
    ballroom(s);
}

/// A window of many small panes in steel.
fn steel_window(s: &mut Scene, f: Face, g: &Gap) {
    let (a, b, d) = (g.u - g.half, g.u + g.half, -0.15);
    slab(s, C(0x9fb0b4), f, [a, b], [g.foot, g.spring], [-0.3, d]);
    for i in 0..=4 {
        let u = a + (b - a) * i as f32 / 4.0;
        slab(
            s,
            C(0x5f645f),
            f,
            [u - 0.018, u + 0.018],
            [g.foot, g.spring],
            [d, d + 0.03],
        );
        let y = g.foot + (g.spring - g.foot) * i as f32 / 4.0;
        slab(s, C(0x5f645f), f, [a, b], [y - 0.018, y + 0.018], [d, d + 0.03]);
    }
    sill(s, SHADE, f, g);
}

fn ballroom(s: &mut Scene) {
    let [u0, v0, u1, v1] = BALLROOM;
    for (f, u) in [
        (SITE.left(u0), [-v1, -v0]),
        (SITE.right(u1), [v0, v1]),
        (SITE.behind(v1), [-u1, -u0]),
        (SITE.facing(v0), [u0, BLOCK[0] - 0.01]),
    ] {
        slab(s, BRICK, f, u, [FOOT, 12.7], [-0.3, 0.0]);
        slab(s, SHADE, f, u, [12.7, 12.85], [-0.34, 0.05]);
    }
    for (f, west) in [(SITE.left(u0), true), (SITE.right(u1), false)] {
        for i in 0..6 {
            let v = v0 + 3.0 + 4.6 * i as f32;
            let u = if west { -v } else { v };
            slab(s, C(0x7a4d3e), f, [u + 1.6, u + 2.0], [FOOT, 12.5], [0.0, 0.1]);
            slab(s, C(0x8fa3a6), f, [u - 0.9, u + 0.9], [9.8, 11.4], [0.0, 0.03]);
            for x in [-0.9, -0.3, 0.3, 0.9] {
                slab(
                    s,
                    C(0x6a706c),
                    f,
                    [u + x - 0.03, u + x + 0.03],
                    [9.8, 11.4],
                    [0.0, 0.05],
                );
            }
        }
    }
    SITE.level(
        s,
        C(0x6a6a68),
        &[
            [u0 + 0.3, v0],
            [u1 - 0.3, v0],
            [u1 - 0.3, v1 - 0.3],
            [u0 + 0.3, v1 - 0.3],
        ],
        12.2,
        true,
    );
    for [u, v] in [[5.8, 38.2], [15.4, 38.2], [6.0, 50.0], [14.0, 55.0]] {
        SITE.cuboid(s, C(0x8f9290), [u - 0.5, u + 0.5], [12.2, 13.0], [v - 0.6, v + 0.6]);
    }
}

fn roofs(s: &mut Scene) {
    let deep = BLOCK[1];
    SITE.level(
        s,
        ROOF,
        &[[0.3, 0.3], [WIDE - 0.3, 0.3], [WIDE - 0.3, deep], [0.3, deep]],
        20.98,
        true,
    );
    let [u0, _, u1, v1] = BLOCK;
    for [[y0, a], [y1, b]] in [
        [[21.0, deep], [21.3, 17.0]],
        [[21.3, 17.0], [22.9, 20.3]],
        [[22.9, 20.3], [22.9, v1 - 0.3]],
    ] {
        SITE.slope(
            s,
            [ROOF, SHADE],
            &[
                [u0 + 0.3, y0, a],
                [u1 - 0.3, y0, a],
                [u1 - 0.3, y1, b],
                [u0 + 0.3, y1, b],
            ],
        );
    }
    for u in [2.0, 7.2, 12.4, 17.6] {
        let p = SITE.at(u, 29.4);
        lathe(
            s,
            C(0xa8aaa6),
            [p.x, p.y],
            &[(22.9, 0.25), (23.3, 0.25), (23.32, 0.4), (23.45, 0.0)],
            10,
            0.0,
        );
    }
    SITE.cuboid(s, C(0x8f9290), [15.6, 17.4], [21.0, 22.0], [11.2, 13.0]);
    // The canopy over the drive on the eastern side.
    let [a, b, c, d] = CANOPY;
    SITE.cuboid(s, C(0x8a4634), [a, c], [14.0, 14.22], [b, d]);
    SITE.cuboid(s, C(0xd0ccc2), [a, c - 0.05], [13.86, 14.0], [b + 0.05, d - 0.05]);
}
