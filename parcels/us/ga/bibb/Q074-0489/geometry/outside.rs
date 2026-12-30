//! Draws the church from outside: towers and spires, facade and porch, walls and windows, roofs and dome.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use super::{
    BRICK,
    shapes::{
        Ink::{C, M},
        *,
    },
    *,
};

/// The towers' middles.
const TOWERS: [f32; 2] = [-366.2, -350.0];
const TOWER_Z: f32 = 356.1;
/// Half a tower across: its core, and the corners of the buttresses.
const CORE: f32 = 2.9;
const CORNER: f32 = 3.3;

/// The glass of one window as it is seen from outside: dark, with pale lead lines.
fn pane(s: &mut Scene, f: Face, outline: &[[f32; 2]], [u0, u1]: [f32; 2], [v0, v1]: [f32; 2]) {
    poly(s, PANE, f, outline, 0.03);
    let mut v = v0 + 0.55;
    while v < v1 {
        slab(s, LEAD, f, [u0, u1], [v - 0.015, v + 0.015], [0.03, 0.045]);
        v += 0.55;
    }
    let mut u = u0 + 0.32;
    while u < u1 - 0.1 {
        slab(s, LEAD, f, [u - 0.012, u + 0.012], [v0, v1], [0.03, 0.04]);
        u += 0.32;
    }
}

/// A head of white blocks and brick by turns, from `r0` to `r1` round a half circle.
fn voussoirs(s: &mut Scene, f: Face, u: f32, v: f32, r0: f32, r1: f32, count: usize) {
    for i in 0..count {
        let (a, b) = (PI * i as f32 / count as f32, PI * (i + 1) as f32 / count as f32);
        let paint = if i % 2 == 0 { MARBLE } else { SHADE };
        band(
            s,
            paint,
            f,
            &circle(u, v, r0, a, b, 3),
            &circle(u, v, r1, a, b, 3),
            [0.0, 0.1],
        );
    }
}

/// The great window of the aisles and towers: two lancets under a six-lobed roundel, in a striped arch on white
/// colonnettes, under a brick hood. `apex` is the top of the striped arch.
fn window(s: &mut Scene, f: Face, u: f32, sill: f32, apex: f32, glass: f32, shafts: usize) {
    let a = glass / 2.0;
    let ring_wide = 0.36;
    let c = apex - ring_wide - a - 0.06;
    let mut outline = vec![[u - a, sill], [u + a, sill]];
    outline.extend(circle(u, c, a, 0.0, PI, 16));
    pane(s, f, &outline, [u - a, u + a], [sill, c]);
    // The roundel and its six lobes.
    ring(s, MARBLE, f, [u, c], a * 0.82, a, [0.0, 0.11]);
    for i in 0..6 {
        let way = Vec2::from_angle(i as f32 * PI / 3.0 + FRAC_PI_2) * a * 0.54;
        ring(s, LEAD, f, [u + way.x, c + way.y], a * 0.22, a * 0.27, [0.02, 0.06]);
    }
    // Two round-headed lancets.
    let spring = c - a - a / 2.0 - 0.02;
    for side in [-1.0, 1.0] {
        let middle = u + side * a / 2.0;
        band(
            s,
            MARBLE,
            f,
            &circle(middle, spring, a / 2.0 - 0.07, 0.0, PI, 10),
            &circle(middle, spring, a / 2.0 + 0.02, 0.0, PI, 10),
            [0.0, 0.09],
        );
    }
    for edge in [-a, 0.0, a] {
        colonnette(s, MARBLE, MARBLE, f.p(u + edge, sill, 0.1), spring - sill, 0.07);
    }
    voussoirs(s, f, u, c, a, a + ring_wide, 13);
    let capital = c - 0.55;
    for side in [-1.0, 1.0] {
        let x = u + side * (a + ring_wide / 2.0);
        let mut v = c;
        let mut white = false;
        while v > capital + 0.02 {
            let next = (v - 0.19).max(capital);
            slab(
                s,
                if white { MARBLE } else { SHADE },
                f,
                [x - ring_wide / 2.0, x + ring_wide / 2.0],
                [next, v],
                [0.0, 0.1],
            );
            (v, white) = (next, !white);
        }
        for i in 0..shafts {
            colonnette(
                s,
                MARBLE,
                MARBLE,
                f.p(u + side * (a + 0.17 + 0.34 * i as f32), sill, 0.13),
                capital - sill,
                0.1,
            );
        }
    }
    // The brick hood, slightly pointed, and the sill.
    let wide = a + ring_wide + 0.05 + 0.3 * shafts.saturating_sub(1) as f32;
    let inner = arch(u, wide, c, wide * 1.06, 12);
    let outer = arch(u, wide + 0.24, c, (wide + 0.24) * 1.08, 12);
    band(s, SHADE, f, &inner, &outer, [0.0, 0.18]);
    for side in [-1.0, 1.0] {
        let x = u + side * (wide + 0.12);
        slab(s, SHADE, f, [x - 0.12, x + 0.12], [capital, c], [0.0, 0.18]);
    }
    slab(
        s,
        MARBLE,
        f,
        [u - a - 0.45, u + a + 0.45],
        [sill - 0.18, sill],
        [0.0, 0.2],
    );
    slab(
        s,
        MARBLE,
        f,
        [u - a - 0.55, u + a + 0.55],
        [sill - 0.42, sill - 0.18],
        [0.0, 0.12],
    );
}

/// Courses of brick teeth, which catch the light in rows.
fn dentils(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], v: f32, rows: usize, d: f32) {
    let step = 0.3;
    for row in 0..rows {
        let mut u = u0 + if row % 2 == 0 { 0.02 } else { 0.17 };
        while u + 0.14 <= u1 {
            panel(
                s,
                SHADE,
                f,
                [u, u + 0.14],
                [v + row as f32 * 0.16, v + row as f32 * 0.16 + 0.14],
                d + 0.07,
            );
            u += step;
        }
        slab(
            s,
            BRICK,
            f,
            [u0, u1],
            [v + row as f32 * 0.16 + 0.14, v + row as f32 * 0.16 + 0.16],
            [d, d + 0.09],
        );
    }
}

/// A crocketed white gable over a window.
fn hood_gable(s: &mut Scene, f: Face, u: f32, v: f32, width: f32, rise: f32, d: f32) {
    let half = width / 2.0;
    for side in [-1.0, 1.0] {
        let (foot, tip) = ([u + side * half, v], [u, v + rise]);
        bar(s, MARBLE, f, foot, tip, 0.14, [d, d + 0.14]);
        crockets(s, f, foot, tip, 0.45, d + 0.14);
    }
    slab(
        s,
        MARBLE,
        f,
        [u - 0.06, u + 0.06],
        [v + rise, v + rise + 0.45],
        [d, d + 0.14],
    );
    slab(
        s,
        MARBLE,
        f,
        [u - 0.2, u + 0.2],
        [v + rise + 0.2, v + rise + 0.32],
        [d, d + 0.14],
    );
}

impl Scene {
    pub(super) fn st_joseph(&mut self) {
        self.go_to([X, 376.0]);
        self.st_joseph_shell();
        self.stj_front();
        self.stj_porch();
        for x in TOWERS {
            self.stj_tower_trim(x);
        }
        self.stj_sides();
        self.stj_transept_trim();
        self.stj_rear();
        self.stj_dome_trim();

        self.stj_glass();
        self.stj_grounds();
        self.go_to([0.0, 0.0]);
    }

    /// Walls, roofs, towers, spires and dome: all that shows from far away.
    pub(super) fn st_joseph_shell(&mut self) {
        self.stj_walls();
        self.stj_roofs();
        for x in TOWERS {
            self.stj_tower(x);
        }
        self.stj_dome();
    }

    fn stj_walls(&mut self) {
        let s = self;
        let cream = C(0xdbc79e);
        let (low, eave) = (14.0, F + 15.4);
        // Aisles and their basement.
        for (x, inside) in [(-368.6, -366.0), (-347.6, -350.0)] {
            wall(
                s,
                [x, 359.4],
                [x, 375.3],
                [inside, 367.0],
                0.5,
                [low, F + 8.4],
                BRICK,
                cream,
            );
        }
        // The clerestory above them.
        for (x, inside) in [(-364.2, -360.0), (-352.0, -356.0)] {
            wall(
                s,
                [x, 355.6],
                [x, 375.5],
                [inside, 367.0],
                0.5,
                [F + 8.4, eave],
                BRICK,
                cream,
            );
        }
        // The fronts of the aisles, behind the towers.
        for x in [[-368.6, -364.2], [-352.0, -347.6]] {
            wall(
                s,
                [x[0], 359.4],
                [x[1], 359.4],
                [X, 370.0],
                0.4,
                [low, F + 8.4],
                BRICK,
                cream,
            );
        }
        // Transepts, sanctuary and apse, from the list that also makes them solid.
        for (a, b, thick, top) in WALLS {
            if a[1].max(b[1]) <= 375.3 {
                continue;
            }
            wall(s, a, b, inward(a, b), thick, [low, F + top], BRICK, cream);
        }
        // Above the aisles' ends, the transepts' inner walls.
        for x in [[-368.6, -364.2], [-352.0, -347.6]] {
            wall(
                s,
                [x[0], 375.3],
                [x[1], 375.3],
                [X, 382.0],
                0.3,
                [F + 8.4, eave],
                BRICK,
                cream,
            );
        }
        // The towers' backs between the aisles' ends and the nave, plastered over their brick.
        for x in [[-364.2, -362.85], [-353.35, -352.0]] {
            wall(
                s,
                [x[0], 359.42],
                [x[1], 359.42],
                [X, 370.0],
                0.03,
                [F, eave],
                cream,
                cream,
            );
        }
        // Plaster over the brick ends of the walls that finish inside the church.
        for x in [[-364.22, -363.68], [-352.52, -351.98]] {
            cube(s, cream, x, [F, eave], [388.46, 388.5]);
            cube(s, cream, x, [F + 8.4, eave], [375.5, 375.54]);
        }
        // The inner faces of the towers beside the nave, which stop at the towers' own walls.
        for (x, inside) in [(-362.9, -360.0), (-353.3, -356.0)] {
            wall(
                s,
                [x, 355.6],
                [x, 359.4],
                [inside, 357.0],
                0.05,
                [F, eave],
                cream,
                cream,
            );
        }
        // The front: the door wall with its doorways, and the gable wall above.
        let f = Face::new(Vec3::new(X, F, DOOR_WALL), Vec3::NEG_Z);
        let mut from = -4.8;
        for (u, width) in DOORWAYS.into_iter().chain([(4.8, 0.0)]) {
            let to = u - width / 2.0;
            for (d, paint) in [(0.0, BRICK), (-0.4, cream)] {
                panel(s, paint, f, [from, to], [0.0, 2.7], d);
            }
            // The jambs of the doorway.
            if width > 0.0 {
                for edge in [to, u + width / 2.0] {
                    slab(s, WOOD, f, [edge - 0.03, edge + 0.03], [0.0, 2.7], [-0.4, 0.02]);
                }
                panel(s, WOOD, f, [to, u + width / 2.0], [2.68, 2.72], 0.0);
            }
            from = u + width / 2.0;
        }
        for (d, out, paint) in [(0.0, f.out, BRICK), (-0.4, -f.out, cream)] {
            let points = [[-4.8, 2.7], [4.8, 2.7], [4.8, 17.2], [0.0, 22.5], [-4.8, 17.2]];
            for i in 2..points.len() {
                tri(
                    s,
                    paint,
                    [points[0], points[i - 1], points[i]].map(|[u, v]| f.p(u, v, d)),
                    out,
                );
            }
        }
        // Below the porch, and under the floor at its back.
        panel(s, BRICK, f, [-4.8, 4.8], [-6.0, 0.0], 0.0);
    }

    fn stj_roofs(&mut self) {
        let s = self;
        let (eave, ridge) = (F + 15.4, 44.0);
        let up = Vec3::new(X, 80.0, 370.0);
        // The nave, from the front gable to the apse.
        for x in [-364.45, -351.75] {
            sheet3(
                s,
                VERDIGRIS,
                &[
                    Vec3::new(x, eave, 355.6),
                    Vec3::new(x, eave, 391.0),
                    Vec3::new(X, ridge, 391.0),
                    Vec3::new(X, ridge, 355.6),
                ],
                up,
            );
            // The standing seams.
            let mut z = 356.0;
            while z < 391.0 {
                let (a, b) = (Vec3::new(x, eave + 0.05, z), Vec3::new(X, ridge + 0.05, z));
                sheet3(s, SEAM, &[a, b, b + Vec3::Z * 0.06, a + Vec3::Z * 0.06], up);
                z += 0.8;
            }
        }
        // The apse's half cone.
        let rim = |i: usize| {
            let a = PI * i as f32 / 12.0;
            Vec3::new(X + 6.3 * a.cos(), eave, 391.0 + 6.3 * a.sin())
        };
        for i in 0..12 {
            sheet3(s, VERDIGRIS, &[rim(i), rim(i + 1), Vec3::new(X, ridge, 391.0)], up);
            sheet3(
                s,
                SEAM,
                &[
                    rim(i) + Vec3::Y * 0.05,
                    rim(i) + Vec3::new(0.08, 0.05, 0.0),
                    Vec3::new(X, ridge + 0.06, 391.0),
                ],
                up,
            );
        }
        // The transepts: a ridge out to each end, hipped down to the chamfers.
        for side in [-1.0_f32, 1.0] {
            let at = |dx: f32, y: f32, z: f32| Vec3::new(X + side * dx, y, z);
            let (mid, apex) = (381.9, F + 19.4);
            let crown = |z: f32| at(10.5, ridge, z);
            let inner = [(6.1, 375.2), (6.1, 388.6)];
            for (dx, z) in inner {
                let corner = if z < mid { (10.6, 375.2) } else { (10.6, 388.6) };
                sheet3(
                    s,
                    VERDIGRIS,
                    &[
                        at(0.0, ridge, mid),
                        crown(mid),
                        at(corner.0, eave, corner.1),
                        at(dx, eave, z),
                    ],
                    up,
                );
            }
            let end = at(13.2, apex, mid);
            sheet3(
                s,
                VERDIGRIS,
                &[crown(mid), end, at(13.2, eave, 378.0), at(10.6, eave, 375.2)],
                up,
            );
            sheet3(
                s,
                VERDIGRIS,
                &[crown(mid), at(10.6, eave, 388.6), at(13.2, eave, 385.5), end],
                up,
            );
        }
        // The aisles lean on the clerestory.
        for (x, high) in [(-368.9, -364.2), (-347.3, -352.0)] {
            let (low, top) = (F + 8.4, F + 9.7);
            sheet3(
                s,
                VERDIGRIS,
                &[
                    Vec3::new(x, low, 359.4),
                    Vec3::new(x, low, 375.3),
                    Vec3::new(high, top, 375.3),
                    Vec3::new(high, top, 359.4),
                ],
                up,
            );
            let mut z = 359.8;
            while z < 375.3 {
                let (a, b) = (Vec3::new(x, low + 0.05, z), Vec3::new(high, top + 0.05, z));
                sheet3(s, SEAM, &[a, b, b + Vec3::Z * 0.06, a + Vec3::Z * 0.06], up);
                z += 0.8;
            }
        }
        // The low ring of rooms behind, with their roofs, from the outline on the map.
        let cream = C(0xdbc79e);
        let (foot, top) = (14.0, F + 6.7);
        let outline: [[f32; 2]; 10] = [
            [-368.6, 388.5],
            [-370.3, 388.5],
            [-370.3, 398.7],
            [-350.0, 398.6],
            [-348.6, 398.4],
            [-346.2, 397.2],
            [-345.8, 395.6],
            [-346.4, 393.6],
            [-347.6, 393.0],
            [-347.6, 388.5],
        ];
        for pair in outline.windows(2) {
            wall(s, pair[0], pair[1], [-358.0, 393.0], 0.3, [foot, top], BRICK, cream);
        }
        // Lean-to roofs from the eave up to the apse.
        let eave_y = top + 0.1;
        let high = top + 1.7;
        let outer = [
            [-370.6, 388.3],
            [-370.6, 399.0],
            [-350.0, 398.9],
            [-346.0, 397.4],
            [-345.5, 395.6],
            [-346.2, 393.5],
            [-347.3, 392.8],
            [-347.3, 388.3],
        ];
        let inner = [
            [-364.2, 388.5],
            [-364.2, 391.5],
            [-357.0, 396.6],
            [-352.6, 394.4],
            [-352.1, 393.0],
            [-352.0, 392.0],
            [-352.0, 390.0],
            [-352.0, 388.5],
        ];
        let v = |p: [f32; 2], y: f32| Vec3::new(p[0], y, p[1]);
        for i in 0..outer.len() - 1 {
            sheet3(
                s,
                VERDIGRIS,
                &[
                    v(outer[i], eave_y),
                    v(outer[i + 1], eave_y),
                    v(inner[i + 1], high),
                    v(inner[i], high),
                ],
                up,
            );
        }
        // Two rounded bays with half cones.
        for (x, z, r) in [(-348.3, 390.6, 2.6), (-348.4, 395.8, 2.8)] {
            let bay = |i: usize, out: f32| {
                let a = -FRAC_PI_2 + PI * i as f32 / 8.0;
                [x + (r + out) * a.cos(), z + (r + out) * a.sin()]
            };
            for i in 0..8 {
                wall(
                    s,
                    bay(i, 0.0),
                    bay(i + 1, 0.0),
                    [x, z],
                    0.2,
                    [foot, top + 0.2],
                    BRICK,
                    cream,
                );
                sheet3(
                    s,
                    VERDIGRIS,
                    &[
                        v(bay(i, 0.25), top + 0.2),
                        v(bay(i + 1, 0.25), top + 0.2),
                        Vec3::new(x, top + 2.0, z),
                    ],
                    up,
                );
            }
        }
        // Two chimneys.
        for z in [397.2, 398.0] {
            let x = if z < 397.5 { -347.6 } else { -349.8 };
            cube(
                s,
                BRICK,
                [x - 0.35, x + 0.35],
                [top - 1.0, F + 9.0],
                [z - 0.35, z + 0.35],
            );
            cube(s, SHADE, [x - 0.45, x + 0.45], [F + 9.0, F + 9.3], [z - 0.45, z + 0.45]);
        }
    }

    /// One tower's brickwork, spire and cross.
    fn stj_tower(&mut self, x: f32) {
        let s = self;
        let z = TOWER_Z;
        let core = |s: &mut Scene, half: f32, v0: f32, v1: f32| {
            cube(s, BRICK, [x - half, x + half], [F + v0, F + v1], [z - half, z + half])
        };
        core(s, CORE, -8.0, 20.7);
        core(s, 2.6, 20.7, 31.2);
        // Square buttresses at the corners, up to the top of the second stage.
        for (dx, dz) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let (cx, cz) = (x + dx * (CORNER - 0.45), z + dz * (CORNER - 0.45));
            cube(
                s,
                BRICK,
                [cx - 0.45, cx + 0.45],
                [F - 8.0, F + 20.7],
                [cz - 0.45, cz + 0.45],
            );
            // The octagonal turrets above, with white caps.
            let at = [x + dx * 2.55, z + dz * 2.55];
            drum(s, BRICK, at, (F + 20.7, 0.5), (F + 31.0, 0.5), 8, PI / 8.0);
            drum(s, MARBLE, at, (F + 30.8, 0.66), (F + 31.3, 0.66), 8, PI / 8.0);
            pinnacle(s, MARBLE, Vec3::new(at[0], F + 31.3, at[1]), 0.55, 3.4);
        }
        // The gable over the louvre on each face.
        for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let f = Face::new(Vec3::new(x, F, z) + out * 2.6, out);
            prism(s, BRICK, f, &[[-1.75, 30.0], [1.75, 30.0], [0.0, 34.4]], [-0.5, 0.12]);
            for side in [-1.0, 1.0] {
                bar(s, MARBLE, f, [side * 1.85, 30.0], [0.0, 34.6], 0.22, [0.0, 0.3]);
            }
            slab(s, MARBLE, f, [-0.08, 0.08], [34.5, 35.4], [0.0, 0.2]);
            slab(s, MARBLE, f, [-0.25, 0.25], [34.95, 35.1], [0.0, 0.2]);
            // The belfry's opening with its white louvres.
            let mut outline = vec![[-0.7, 25.0], [0.7, 25.0]];
            let head = arch(0.0, 0.7, 30.1, 1.1, 8);
            outline.extend(head.iter().rev().copied());
            poly(s, C(0x23262c), f, &outline, 0.14);
            let mut v = 25.15;
            while v < 30.1 {
                slab(s, M(Mat::WhitePaint), f, [-0.68, 0.68], [v, v + 0.14], [0.14, 0.22]);
                v += 0.28;
            }
            band(s, MARBLE, f, &head, &arch(0.0, 0.9, 30.1, 1.4, 8), [0.12, 0.26]);
            for u in [-0.78, 0.0, 0.78] {
                slab(s, MARBLE, f, [u - 0.07, u + 0.07], [25.0, 30.2], [0.12, 0.25]);
            }
        }
        // The spire: slate, with white ribs and four bands of red diamonds.
        let (base, radius, tip) = (F + 30.5, 2.45, F + 43.9);
        let turn = PI / 8.0;
        drum(s, SLATE, [x, z], (base, radius), (tip, 0.16), 8, turn);
        let at = |i: f32, v: f32, out: f32| {
            let r = radius + (0.16 - radius) * (v - base) / (tip - base) + out;
            let a = turn + i * PI / 4.0;
            Vec3::new(x + r * a.cos(), v, z + r * a.sin())
        };
        for i in 0..8 {
            let i = i as f32;
            let side = Vec3::new(-(turn + i * PI / 4.0).sin(), 0.0, (turn + i * PI / 4.0).cos()) * 0.07;
            let out = at(i, base, 1.0) - at(i, base, 0.0);
            quad(
                s,
                MARBLE,
                [
                    at(i, base, 0.04) - side,
                    at(i, base, 0.04) + side,
                    at(i, tip, 0.04) + side * 0.4,
                    at(i, tip, 0.04) - side * 0.4,
                ],
                out,
            );
            // Diamonds on the middle of each face.
            let mid = |v: f32, across: f32| {
                let (a, b) = (at(i, v, 0.0), at(i + 1.0, v, 0.0));
                let middle = (a + b) / 2.0;
                let normal = (middle - Vec3::new(x, v, z)).normalize();
                (middle + (b - a).normalize() * across + normal * 0.03, normal)
            };
            for (band, height) in [33.0, 35.6, 38.2, 40.6].into_iter().enumerate() {
                let v = F + height;
                let size = 0.42 - 0.07 * band as f32;
                for (du, dv) in [(-0.5, 0.0), (0.5, 0.0), (0.0, 0.8)] {
                    let (du, v) = (du * size, v + dv * size);
                    let (low, normal) = mid(v - size * 0.6, du);
                    let corners = [
                        low,
                        mid(v, du + size * 0.45).0,
                        mid(v + size * 0.6, du).0,
                        mid(v, du - size * 0.45).0,
                    ];
                    quad(s, DIAMOND, corners, normal);
                }
            }
        }
        lathe(
            s,
            MARBLE,
            [x, z],
            &[
                (tip - 0.1, 0.22),
                (tip + 0.15, 0.36),
                (tip + 0.45, 0.14),
                (tip + 0.7, 0.1),
            ],
            8,
            0.0,
        );
        cross(s, MARBLE, Vec3::new(x, F + 44.1, z), Vec3::NEG_Z, 2.4);
    }

    /// The windows, hoods and cornices up one tower's faces.
    fn stj_tower_trim(&mut self, x: f32) {
        let s = self;
        let z = TOWER_Z;
        let inner = if x < X { Vec3::X } else { Vec3::NEG_X };
        for out in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let f = Face::new(Vec3::new(x, F, z) + out * CORE, out);
            let between = CORNER - 0.9;
            // Low down, only the front and the outer side are clear of the church.
            if out != Vec3::Z && out != inner {
                window(s, f, 0.0, 1.8, 7.5, 1.6, 2);
                window(s, f, 0.0, 10.4, 15.3, 1.5, 1);
                slab(s, MARBLE, f, [-CORNER, CORNER], [0.5, 1.3], [-0.2, 0.55]);
                slab(s, MARBLE, f, [-CORNER, CORNER], [1.3, 1.5], [-0.2, 0.3]);
                for u in [-1.0, 0.0, 1.0] {
                    panel(s, C(0x23262c), f, [u - 0.09, u + 0.09], [-3.0, -1.0], 0.02);
                }
                dentils(s, f, [-between, between], 8.6, 4, 0.0);
                slab(s, MARBLE, f, [-between, between], [9.45, 9.62], [0.0, 0.2]);
                hood_gable(s, f, 0.0, 16.2, 2.6, 2.7, 0.0);
                // Gablets on the buttresses at the foot of each stage.
                for u in [-CORNER + 0.45, CORNER - 0.45] {
                    for v in [9.5, 20.7] {
                        let face = f.moved(0.0, 0.0, CORNER - CORE);
                        gablet(s, face, u, v, 0.95, 0.85, 0.14);
                    }
                }
            }
            slab(s, SHADE, f, [-between, between], [20.0, 20.55], [0.0, 0.14]);
            slab(s, MARBLE, f, [-between, between], [20.55, 20.75], [-0.1, 0.18]);
            // Three pointed arches, the middle one glazed.
            let f = f.moved(0.0, 0.0, -0.3);
            for u in [-1.05, 0.0, 1.05] {
                let head = arch(u, 0.45, 22.5, 0.75, 6);
                let mut outline = vec![[u - 0.45, 20.75], [u + 0.45, 20.75]];
                outline.extend(head.iter().rev().copied());
                poly(s, C(0xd8d5cc), f, &outline, 0.04);
                band(s, MARBLE, f, &head, &arch(u, 0.56, 22.5, 0.94, 6), [0.0, 0.14]);
                if u == 0.0 {
                    let mut glass = vec![[u - 0.3, 20.95], [u + 0.3, 20.95]];
                    glass.extend(arch(u, 0.3, 22.2, 0.5, 6).into_iter().rev());
                    poly(s, PANE, f, &glass, 0.06);
                }
                for edge in [-0.5, 0.5] {
                    colonnette(s, MARBLE, MARBLE, f.p(u + edge, 20.75, 0.08), 1.75, 0.06);
                }
            }
            let hood = arch(0.0, 1.65, 22.6, 1.45, 10);
            band(s, SHADE, f, &arch(0.0, 1.55, 22.6, 1.3, 10), &hood, [0.0, 0.1]);
            // A row of small white blocks under the belfry.
            for i in 0..7 {
                let u = (i as f32 - 3.0) * 0.55;
                slab(s, MARBLE, f, [u - 0.14, u + 0.14], [24.2, 24.48], [0.0, 0.08]);
            }
            dentils(s, f, [-2.2, 2.2], 24.6, 2, 0.0);
        }
    }

    fn stj_front(&mut self) {
        let s = self;
        let f = Face::new(Vec3::new(X, F, DOOR_WALL), Vec3::NEG_Z);
        // The rose window: white tracery over dark glass.
        let v = 12.4;
        disc(s, PANE, f, [0.0, v], 3.2, 0.04);
        ring(s, MARBLE, f, [0.0, v], 3.1, 3.3, [0.0, 0.18]);
        ring(s, MARBLE, f, [0.0, v], 0.55, 0.68, [0.04, 0.16]);
        slab(s, MARBLE, f, [-0.55, 0.55], [v - 0.04, v + 0.04], [0.04, 0.14]);
        slab(s, MARBLE, f, [-0.04, 0.04], [v - 0.55, v + 0.55], [0.04, 0.14]);
        for i in 0..12 {
            let at = |angle: f32, r: f32| [r * angle.cos(), v + r * angle.sin()];
            let angle = i as f32 * PI / 6.0 + PI / 12.0;
            ring(s, MARBLE, f, at(angle, 2.6), 0.46, 0.55, [0.04, 0.15]);
            // A spoke between each two, ending in a small trefoil.
            let spoke = i as f32 * PI / 6.0;
            bar(s, MARBLE, f, at(spoke, 0.65), at(spoke, 2.0), 0.08, [0.04, 0.13]);
            for side in [-1.0, 1.0] {
                bar(
                    s,
                    MARBLE,
                    f,
                    at(spoke, 2.0),
                    at(spoke + side * PI / 12.0, 2.12),
                    0.07,
                    [0.04, 0.12],
                );
            }
            ring(s, MARBLE, f, at(angle, 1.45), 0.2, 0.26, [0.04, 0.12]);
        }
        // Four colonnettes each side of it.
        for side in [-1.0, 1.0] {
            for i in 0..4 {
                colonnette(
                    s,
                    MARBLE,
                    MARBLE,
                    f.p(side * (3.65 + 0.46 * i as f32), 9.3, 0.18),
                    2.4,
                    0.11,
                );
            }
            slab(
                s,
                MARBLE,
                f,
                [side * 4.3 - 0.9, side * 4.3 + 0.9],
                [9.05, 9.3],
                [0.0, 0.36],
            );
        }
        // The great hood: brick orders, a row of white blocks, crockets, and an ogee up to the gable's peak.
        let spring = 11.5;
        for (r0, r1, d, paint) in [
            (3.55, 3.95, 0.12, SHADE),
            (3.95, 4.25, 0.2, BRICK),
            (4.7, 5.0, 0.3, SHADE),
        ] {
            band(
                s,
                paint,
                f,
                &arch(0.0, r0, spring, r0 * 1.2, 20),
                &arch(0.0, r1, spring, r1 * 1.2, 20),
                [0.0, d],
            );
        }
        let blocks = arch(0.0, 4.47, spring, 4.47 * 1.2, 16);
        for p in &blocks[1..blocks.len() - 1] {
            slab(
                s,
                MARBLE,
                f,
                [p[0] - 0.12, p[0] + 0.12],
                [p[1] - 0.12, p[1] + 0.12],
                [0.0, 0.24],
            );
        }
        let outer = arch(0.0, 5.05, spring, 5.05 * 1.2, 20);
        let turn = outer.len() / 2;
        // The crockets follow the arch until it turns upwards.
        let ogee: Vec<[f32; 2]> = outer[..turn - 5]
            .iter()
            .copied()
            .chain([[-1.7, 17.6], [-0.7, 19.2], [-0.22, 20.8], [0.0, 22.5]])
            .collect();
        for side in [1.0, -1.0] {
            let path: Vec<[f32; 2]> = ogee.iter().map(|&[u, v]| [u * side, v]).collect();
            for pair in path.windows(2) {
                bar(s, SHADE, f, pair[0], pair[1], 0.18, [0.0, 0.34]);
                crockets(s, f, pair[0], pair[1], 0.55, 0.4);
            }
        }
        // The little marble triangle with its round window.
        prism(s, MARBLE, f, &[[-1.25, 17.75], [1.25, 17.75], [0.0, 19.9]], [0.0, 0.2]);
        disc(s, PANE, f, [0.0, 18.6], 0.3, 0.22);
        ring(s, VEINED, f, [0.0, 18.6], 0.3, 0.4, [0.2, 0.26]);
        // The gable's rake, with brick teeth, and the cross on its ball.
        for side in [-1.0, 1.0] {
            let (foot, tip) = ([side * 4.8, 17.2], [0.0, 22.5]);
            bar(s, SHADE, f, foot, tip, 0.45, [0.0, 0.25]);
            bar(
                s,
                BRICK,
                f,
                [foot[0], foot[1] - 0.55],
                [tip[0], tip[1] - 0.6],
                0.14,
                [0.0, 0.18],
            );
            for i in 1..14 {
                let p = Vec2::from(foot).lerp(Vec2::from(tip), i as f32 / 14.0);
                slab(
                    s,
                    SHADE,
                    f,
                    [p.x - 0.1, p.x + 0.1],
                    [p.y - 0.75, p.y - 0.35],
                    [0.0, 0.16],
                );
            }
        }
        lathe(
            s,
            C(0x2a2a2e),
            [X, DOOR_WALL],
            &[(F + 22.4, 0.2), (F + 22.7, 0.45), (F + 23.0, 0.45), (F + 23.3, 0.2)],
            10,
            0.0,
        );
        cross(s, MARBLE, Vec3::new(X, F + 23.2, DOOR_WALL), Vec3::NEG_Z, 3.4);
    }

    fn stj_porch(&mut self) {
        let s = self;
        let f = Face::new(Vec3::new(X, F, PORCH), Vec3::NEG_Z);
        let back = Face {
            at: Vec3::new(X, F, PORCH + 0.5),
            out: Vec3::Z,
            ..f
        };
        // Marble floor, and the white vaulted ceiling with its ribs.
        cube(s, VEINED, [-362.9, -353.3], [F - 4.0, F], [PORCH, NAVE_FRONT]);
        cube(
            s,
            M(Mat::WhitePaint),
            [-362.9, -353.3],
            [F + 5.85, F + 6.0],
            [PORCH + 0.4, DOOR_WALL],
        );
        for u in [-4.8, -1.85, 1.85, 4.8] {
            slab(s, MARBLE, f, [u - 0.1, u + 0.1], [5.7, 5.86], [-2.3, -0.4]);
        }
        // Three pointed arches with an ogee over each, on spiral columns.
        for (u, half, spring, apex, finial) in [
            (-3.375, 1.32, 3.0, 5.0, 6.2),
            (0.0, 1.62, 3.0, 5.8, 7.3),
            (3.375, 1.32, 3.0, 5.0, 6.2),
        ] {
            let inner = arch(u, half, spring, apex - spring, 12);
            let outer = arch(u, half + 0.45, spring, apex - spring + 0.5, 12);
            band(s, MARBLE, f, &inner, &outer, [-0.5, 0.14]);
            band(
                s,
                VEINED,
                f,
                &arch(u, half + 0.12, spring, apex - spring + 0.14, 12),
                &arch(u, half + 0.22, spring, apex - spring + 0.25, 12),
                [0.1, 0.18],
            );
            for side in [-1.0, 1.0] {
                bar(
                    s,
                    MARBLE,
                    f,
                    [u + side * (half * 0.55), apex - 0.05],
                    [u + side * 0.12, apex + 0.95],
                    0.18,
                    [0.0, 0.16],
                );
            }
            slab(s, MARBLE, f, [u - 0.09, u + 0.09], [apex + 0.8, finial], [0.0, 0.18]);
            slab(
                s,
                MARBLE,
                f,
                [u - 0.24, u + 0.24],
                [finial - 0.42, finial - 0.26],
                [0.0, 0.18],
            );
            // The brick above the arch, up to the parapet, seen from both sides.
            let (from, to) = (u - half - 0.3, u + half + 0.3);
            let height = |x: f32| {
                outer
                    .windows(2)
                    .find(|w| (w[0][0]..=w[1][0]).contains(&x))
                    .map_or(spring, |w| {
                        w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-4)
                    })
            };
            for i in 0..20 {
                let (a, b) = (
                    from + (to - from) * i as f32 / 20.0,
                    from + (to - from) * (i + 1) as f32 / 20.0,
                );
                let (ya, yb) = (height(a), height(b));
                quad(
                    s,
                    BRICK,
                    [f.p(a, ya, 0.0), f.p(b, yb, 0.0), f.p(b, 6.3, 0.0), f.p(a, 6.3, 0.0)],
                    f.out,
                );
                quad(
                    s,
                    M(Mat::WhitePaint),
                    [f.p(a, ya, -0.5), f.p(b, yb, -0.5), f.p(b, 6.3, -0.5), f.p(a, 6.3, -0.5)],
                    back.out,
                );
            }
        }
        // Spiral columns, two rows of four.
        for dx in [-4.9, -1.85, 1.85, 4.9] {
            for z in [PORCH + 0.25, DOOR_WALL - 0.3] {
                let x = X + dx;
                cube(s, MARBLE, [x - 0.36, x + 0.36], [F, F + 0.5], [z - 0.36, z + 0.36]);
                lathe(
                    s,
                    MARBLE,
                    [x, z],
                    &[(F + 0.5, 0.3), (F + 0.65, 0.22), (F + 2.55, 0.22), (F + 2.75, 0.34)],
                    12,
                    0.0,
                );
                for k in 0..36 {
                    for strand in 0..3 {
                        let a = k as f32 * 0.45 + strand as f32 * TAU / 3.0;
                        let y = F + 0.68 + k as f32 * 0.05;
                        let at = Vec3::new(x + 0.213 * a.cos(), y, z + 0.213 * a.sin());
                        block(
                            s,
                            VEINED,
                            at,
                            Vec3::new(-a.sin(), 0.0, a.cos()),
                            Vec3::new(0.13, 0.03, 0.015),
                        );
                    }
                }
                drum(s, MARBLE, [x, z], (F + 1.6, 0.27), (F + 1.72, 0.27), 12, 0.0);
                cube(
                    s,
                    MARBLE,
                    [x - 0.36, x + 0.36],
                    [F + 2.72, F + 3.02],
                    [z - 0.36, z + 0.36],
                );
            }
        }
        // The parapet: brick lattice, coping and four pinnacles.
        slab(s, BRICK, f, [-5.2, 5.2], [5.8, 6.3], [-0.5, 0.02]);
        let mut u = -5.0;
        while u < 5.0 {
            bar(s, SHADE, f, [u, 5.85], [u + 0.3, 6.25], 0.08, [0.0, 0.07]);
            bar(s, SHADE, f, [u + 0.3, 5.85], [u, 6.25], 0.08, [0.0, 0.07]);
            u += 0.36;
        }
        slab(s, VEINED, f, [-5.2, 5.2], [6.3, 6.45], [-0.55, 0.14]);
        for dx in [-5.0_f32, -2.2, 2.2, 5.0] {
            slab(s, BRICK, f, [dx - 0.28, dx + 0.28], [5.4, 7.3], [-0.45, 0.2]);
            gablet(s, f, dx, 7.3, 0.6, 0.6, 0.22);
            drum(s, VEINED, [X - dx, PORCH], (F + 7.8, 0.2), (F + 9.0, 0.03), 4, PI / 4.0);
            cube(
                s,
                VEINED,
                [X - dx - 0.12, X - dx + 0.12],
                [F + 8.75, F + 9.0],
                [PORCH - 0.12, PORCH + 0.12],
            );
        }
        // The steep brick gablet over the middle, with its fleur.
        prism(s, BRICK, f, &[[-1.9, 6.45], [1.9, 6.45], [0.0, 9.4]], [-0.3, 0.08]);
        for side in [-1.0, 1.0] {
            bar(s, VEINED, f, [side * 2.0, 6.45], [0.0, 9.55], 0.16, [-0.3, 0.2]);
            bar(s, SHADE, f, [side * 1.4, 6.6], [0.0, 8.75], 0.16, [0.0, 0.13]);
        }
        slab(s, MARBLE, f, [-0.09, 0.09], [9.5, 10.2], [-0.05, 0.12]);
        slab(s, MARBLE, f, [-0.26, 0.26], [9.85, 10.0], [-0.05, 0.12]);
        // Four small blind niches behind the parapet.
        let wall = Face::new(Vec3::new(X, F, DOOR_WALL), Vec3::NEG_Z);
        for u in [-3.9, -2.2, 2.2, 3.9] {
            let head = arch(u, 0.45, 7.2, 0.65, 6);
            let mut outline = vec![[u - 0.45, 6.5], [u + 0.45, 6.5]];
            outline.extend(head.iter().rev().copied());
            poly(s, if u.abs() < 3.0 { PANE } else { C(0xd8d5cc) }, wall, &outline, 0.04);
            band(s, MARBLE, wall, &head, &arch(u, 0.55, 7.2, 0.8, 6), [0.0, 0.12]);
        }
        // The pointed tympana of dark traceried glass over the doors.
        for (u, width) in DOORWAYS {
            let half = width / 2.0;
            let top = if width > 2.0 { 4.7 } else { 4.2 };
            let head = arch(u, half, 2.75, top - 2.75, 10);
            poly(s, PANE, wall, &head, 0.04);
            band(
                s,
                WOOD,
                wall,
                &head,
                &arch(u, half + 0.12, 2.75, top - 2.6, 10),
                [0.0, 0.14],
            );
            slab(
                s,
                WOOD,
                wall,
                [u - half - 0.1, u + half + 0.1],
                [2.7, 2.85],
                [0.0, 0.14],
            );
            for k in [-0.5, 0.0, 0.5] {
                slab(
                    s,
                    LEAD,
                    wall,
                    [u + k * half - 0.015, u + k * half + 0.015],
                    [2.85, top - 0.4 - k.abs()],
                    [0.04, 0.06],
                );
            }
            for k in [-0.45, 0.45] {
                ring(s, LEAD, wall, [u + k * half, 3.3], 0.22, 0.26, [0.04, 0.06]);
            }
            ring(s, LEAD, wall, [u, 2.75 + (top - 2.75) * 0.62], 0.26, 0.3, [0.04, 0.06]);
        }
        // The plaque on the wall.
        slab(s, C(0x4a3a20), wall, [2.0, 2.5], [1.5, 1.95], [0.0, 0.04]);
    }

    fn stj_sides(&mut self) {
        let s = self;
        for side in [-1.0_f32, 1.0] {
            let out = Vec3::X * side;
            let wall = Face::new(Vec3::new(X + side * 10.5, F, 367.4), out);
            let clerestory = Face::new(Vec3::new(X + side * 6.1, F, 367.4), out);
            for z in [361.4, 365.4, 369.4, 373.4] {
                let u = (z - 367.4) * wall.right.z;
                window(s, wall, u, 1.5, 6.6, 1.7, 2);
                // The basement: white windows on New Street, stone lintels over the areaway.
                let (v, tall) = if side > 0.0 { (-3.4, 2.4) } else { (-3.2, 1.9) };
                sash(s, wall, u, v, 1.4, tall);
                slab(
                    s,
                    RUBBLE,
                    wall,
                    [u - 0.95, u + 0.95],
                    [v + tall + 0.1, v + tall + 0.4],
                    [0.0, 0.14],
                );
                // A round window in the clerestory, with its brick hood and white arc.
                let v = 12.0;
                disc(s, PANE, clerestory, [u, v], 0.85, 0.03);
                ring(s, MARBLE, clerestory, [u, v], 0.82, 0.95, [0.0, 0.1]);
                for i in 0..6 {
                    let way = Vec2::from_angle(i as f32 * PI / 3.0 + FRAC_PI_2) * 0.48;
                    ring(s, LEAD, clerestory, [u + way.x, v + way.y], 0.24, 0.28, [0.03, 0.06]);
                }
                for k in [-0.28, 0.28] {
                    slab(
                        s,
                        LEAD,
                        clerestory,
                        [u + k - 0.015, u + k + 0.015],
                        [v - 0.8, v + 0.8],
                        [0.03, 0.05],
                    );
                    slab(
                        s,
                        LEAD,
                        clerestory,
                        [u - 0.8, u + 0.8],
                        [v + k - 0.015, v + k + 0.015],
                        [0.03, 0.05],
                    );
                }
                ring(s, SHADE, clerestory, [u, v], 0.95, 1.15, [0.0, 0.08]);
                band(
                    s,
                    MARBLE,
                    clerestory,
                    &circle(u, v, 1.2, 0.3, PI - 0.3, 10),
                    &circle(u, v, 1.34, 0.3, PI - 0.3, 10),
                    [0.0, 0.1],
                );
                band(
                    s,
                    SHADE,
                    clerestory,
                    &arch(u, 1.48, v, 1.75, 10),
                    &arch(u, 1.68, v, 2.0, 10),
                    [0.0, 0.14],
                );
            }
            for z in [359.7, 363.4, 367.4, 371.4, 375.1] {
                let u = (z - 367.4) * wall.right.z;
                // A buttress with three marble caps and a pinnacle.
                slab(s, BRICK, wall, [u - 0.4, u + 0.4], [-5.0, 8.6], [0.0, 0.5]);
                slab(s, BRICK, wall, [u - 0.4, u + 0.4], [-5.0, 4.5], [0.5, 0.7]);
                for (v, d) in [(0.5, 0.75), (4.5, 0.62), (8.1, 0.55)] {
                    gablet(s, wall, u, v, 0.86, 0.8, d);
                }
                slab(s, BRICK, wall, [u - 0.3, u + 0.3], [8.6, 9.5], [-0.1, 0.45]);
                gablet(s, wall, u, 9.5, 0.66, 0.6, 0.48);
                slab(s, VEINED, wall, [u - 0.09, u + 0.09], [10.1, 10.7], [0.1, 0.28]);
                // And a small pilaster above the roof.
                slab(s, BRICK, clerestory, [u - 0.25, u + 0.25], [9.5, 14.2], [0.0, 0.2]);
                gablet(s, clerestory, u, 14.0, 0.6, 0.6, 0.24);
            }
            // Water table, dogtooth band and dentil cornices.
            slab(s, MARBLE, wall, [-8.0, 8.0], [0.5, 1.0], [0.0, 0.14]);
            dentils(s, wall, [-8.0, 8.0], 7.1, 6, 0.0);
            slab(s, C(0x5c7a72), wall, [-8.0, 8.0], [8.25, 8.4], [0.0, 0.3]);
            dentils(s, clerestory, [-12.0, 8.0], 14.4, 4, 0.0);
            slab(s, SHADE, clerestory, [-12.0, 8.0], [15.05, 15.4], [0.0, 0.2]);
        }
    }

    /// The end of each transept arm: its gabled face, the chamfers beside it, and the flying buttresses.
    fn stj_transept_trim(&mut self) {
        let s = self;
        for side in [-1.0_f32, 1.0] {
            let x = if side < 0.0 { -371.3 } else { -344.8 };
            let out = Vec3::X * side;
            let end = Face::new(Vec3::new(x, F, 381.75), out);
            // The gable, and the two tall piers with cream pinnacles.
            prism(s, BRICK, end, &[[-3.75, 15.4], [3.75, 15.4], [0.0, 19.5]], [-0.5, 0.0]);
            for k in [-1.0, 1.0] {
                bar(s, SHADE, end, [k * 3.9, 15.4], [0.0, 19.6], 0.4, [-0.4, 0.25]);
                crockets(s, end, [k * 3.6, 16.0], [0.0, 20.0], 0.5, 0.2);
                slab(
                    s,
                    BRICK,
                    end,
                    [k * 3.6 - 0.42, k * 3.6 + 0.42],
                    [-5.0, 18.0],
                    [-0.3, 0.42],
                );
                slab(
                    s,
                    CREAM_CAP,
                    end,
                    [k * 3.6 - 0.52, k * 3.6 + 0.52],
                    [17.9, 18.15],
                    [-0.4, 0.52],
                );
                pinnacle(s, CREAM_CAP, end.p(k * 3.6, 18.15, 0.06), 0.45, 2.3);
            }
            slab(s, MARBLE, end, [-0.08, 0.08], [19.6, 20.5], [-0.1, 0.1]);
            slab(s, MARBLE, end, [-0.28, 0.28], [20.05, 20.2], [-0.1, 0.1]);
            // A five-part arcade with louvres.
            for i in 0..5 {
                let u = (i as f32 - 2.0) * 0.62;
                let rise = 16.5
                    + if i == 2 {
                        0.45
                    } else if i % 2 == 1 {
                        0.2
                    } else {
                        0.0
                    };
                let mut outline = vec![[u - 0.2, 15.55], [u + 0.2, 15.55]];
                let head = arch(u, 0.2, rise, 0.26, 5);
                outline.extend(head.iter().rev().copied());
                poly(s, C(0xb9b6ae), end, &outline, 0.05);
                band(s, SHADE, end, &head, &arch(u, 0.3, rise, 0.4, 5), [0.0, 0.14]);
                colonnette(s, MARBLE, MARBLE, end.p(u - 0.31, 15.45, 0.1), rise - 15.45, 0.07);
                colonnette(s, MARBLE, MARBLE, end.p(u + 0.31, 15.45, 0.1), rise - 15.45, 0.07);
            }
            // The round window in its striped arch.
            let v = 12.5;
            disc(s, PANE, end, [0.0, v], 0.9, 0.03);
            ring(s, MARBLE, end, [0.0, v], 0.86, 1.0, [0.0, 0.11]);
            for i in 0..6 {
                let way = Vec2::from_angle(i as f32 * PI / 3.0 + FRAC_PI_2) * 0.5;
                ring(s, LEAD, end, [way.x, v + way.y], 0.24, 0.29, [0.03, 0.06]);
            }
            voussoirs(s, end, 0.0, v, 1.1, 1.45, 13);
            for k in [-1.28, 1.28] {
                colonnette(s, MARBLE, MARBLE, end.p(k, 10.4, 0.12), v - 10.4, 0.11);
            }
            band(
                s,
                SHADE,
                end,
                &arch(0.0, 1.5, v, 1.65, 12),
                &arch(0.0, 1.72, v, 1.9, 12),
                [0.0, 0.18],
            );
            // A steep brick gablet.
            prism(s, BRICK, end, &[[-1.5, 7.9], [1.5, 7.9], [0.0, 10.4]], [0.0, 0.2]);
            for k in [-1.0, 1.0] {
                bar(s, SHADE, end, [k * 1.55, 7.9], [0.0, 10.5], 0.18, [0.1, 0.34]);
            }
            // The great window and its two narrow neighbours.
            window(s, end, 0.0, 1.5, 7.7, 1.8, 2);
            for k in [-2.45, 2.45] {
                window(s, end, k, 1.5, 5.6, 0.7, 1);
                sash(s, end, k, -3.2, 0.9, 1.8);
            }
            slab(s, MARBLE, end, [-3.75, 3.75], [0.5, 1.0], [0.0, 0.14]);
            dentils(s, end, [-3.2, 3.2], 14.6, 3, 0.0);
            // The chamfers: a narrower gable with a two-light window.
            for (a, b) in [
                ([x, 378.0], [X + side * 10.5, 375.3]),
                ([X + side * 10.5, 388.5], [x, 385.5]),
            ] {
                let (a, b) = (Vec2::from(a), Vec2::from(b));
                let middle = (a + b) / 2.0;
                let mut n = (b - a).normalize().perp();
                if n.x * side < 0.0 {
                    n = -n;
                }
                let f = Face::new(Vec3::new(middle.x, F, middle.y), Vec3::new(n.x, 0.0, n.y));
                prism(s, BRICK, f, &[[-1.55, 15.3], [1.55, 15.3], [0.0, 17.9]], [-0.4, 0.05]);
                for k in [-1.0, 1.0] {
                    bar(s, SHADE, f, [k * 1.65, 15.3], [0.0, 18.0], 0.3, [-0.2, 0.22]);
                }
                slab(s, MARBLE, f, [-0.07, 0.07], [18.0, 18.7], [0.0, 0.14]);
                window(s, f, 0.0, 10.0, 14.3, 1.3, 1);
                window(s, f, 0.0, 1.5, 6.4, 1.2, 1);
                dentils(s, f, [-1.7, 1.7], 8.0, 4, 0.0);
                slab(s, MARBLE, f, [-1.9, 1.9], [0.5, 1.0], [0.0, 0.14]);
                slab(s, BRICK, f, [-1.95, -1.55], [-5.0, 15.4], [-0.2, 0.3]);
                slab(s, BRICK, f, [1.55, 1.95], [-5.0, 15.4], [-0.2, 0.3]);
            }
            // Free-standing turrets, with two brick half-arches to the wall.
            for (z, ends) in [
                (376.5, [[x, 378.0], [X + side * 10.5, 375.3]]),
                (388.0, [[x, 385.5], [X + side * 10.5, 388.5]]),
            ] {
                let at = [X + side * 14.2, z];
                drum(s, BRICK, at, (14.0, 0.62), (F + 8.5, 0.6), 8, PI / 8.0);
                drum(s, SHADE, at, (F + 8.3, 0.72), (F + 8.7, 0.72), 8, PI / 8.0);
                drum(s, BRICK, at, (F + 8.7, 0.52), (F + 11.2, 0.52), 8, PI / 8.0);
                // The checker of the upper shaft.
                for row in 0..11 {
                    for k in 0..8 {
                        let a = PI / 4.0 * (k as f32 + if row % 2 == 0 { 0.25 } else { 0.75 });
                        let n = Vec3::new(a.cos(), 0.0, a.sin());
                        block(
                            s,
                            SHADE,
                            Vec3::new(at[0], F + 8.85 + row as f32 * 0.21, at[1]) + n * 0.49,
                            Vec3::new(-n.z, 0.0, n.x),
                            Vec3::new(0.16, 0.17, 0.06),
                        );
                    }
                }
                drum(s, CREAM_CAP, at, (F + 11.1, 0.72), (F + 11.5, 0.72), 6, 0.0);
                pinnacle(s, CREAM_CAP, Vec3::new(at[0], F + 11.5, at[1]), 0.62, 3.0);
                for to in ends {
                    let from = Vec2::from(at);
                    let way = Vec2::from(to) - from;
                    let along = Vec3::new(way.x, 0.0, way.y).normalize();
                    let f = Face {
                        at: Vec3::new(from.x, F, from.y),
                        right: along,
                        out: along.cross(Vec3::Y),
                    };
                    let length = way.length();
                    let curve = |lift: f32| -> Vec<[f32; 2]> {
                        (0..=8)
                            .map(|i| {
                                let t = i as f32 / 8.0;
                                [length * t, 8.6 + lift * 0.9 + 3.6 * (t * FRAC_PI_2).sin()]
                            })
                            .collect()
                    };
                    let straight: Vec<[f32; 2]> = (0..=8)
                        .map(|i| [length * i as f32 / 8.0, 10.2 + 3.4 * i as f32 / 8.0])
                        .collect();
                    for face in [f, Face { out: -f.out, ..f }] {
                        band(s, BRICK, face, &curve(0.0), &straight, [0.0, 0.2]);
                    }
                    for i in 0..8 {
                        let (a, b) = (straight[i], straight[i + 1]);
                        let (p, q) = (f.p(a[0], a[1], 0.0), f.p(b[0], b[1], 0.0));
                        let thick = f.out * 0.28;
                        quad(s, SHADE, [p - thick, p + thick, q + thick, q - thick], Vec3::Y);
                    }
                }
            }
        }
        // The pointed door in the west arm's front chamfer, over a bridge across the areaway.
        let f = Face::new(Vec3::new(X - 11.85, F, 376.65), Vec3::new(-1.0, 0.0, -1.0));
        let mut outline = vec![[-0.65, 0.0], [0.65, 0.0]];
        let head = arch(0.0, 0.65, 3.0, 1.0, 8);
        outline.extend(head.iter().rev().copied());
        poly(s, WOOD, f, &outline, 0.34);
        poly(s, PANE, f, &head, 0.36);
        band(s, MARBLE, f, &head, &arch(0.0, 0.82, 3.0, 1.25, 8), [0.2, 0.42]);
        cube(s, RUBBLE, [-372.4, -370.0], [F - 0.35, F - 0.1], [375.0, 376.8]);
        for z in [375.05, 376.75] {
            cube(s, IRON, [-372.4, -370.0], [F + 0.8, F + 0.85], [z - 0.025, z + 0.025]);
            for i in 0..8 {
                let x = -372.35 + i as f32 * 0.33;
                cube(
                    s,
                    IRON,
                    [x - 0.015, x + 0.015],
                    [F - 0.1, F + 0.8],
                    [z - 0.015, z + 0.015],
                );
            }
        }
    }

    /// The apse's tall windows and buttresses, and the rooms round it.
    fn stj_rear(&mut self) {
        let s = self;
        let corners: Vec<Vec2> = [
            [-364.1, 391.0],
            [-362.91, 394.53],
            [-359.84, 396.65],
            [-356.36, 396.65],
            [-353.29, 394.53],
            [-352.1, 391.0],
        ]
        .map(Vec2::from)
        .to_vec();
        for pair in corners.windows(2) {
            let middle = (pair[0] + pair[1]) / 2.0;
            let mut n = (pair[1] - pair[0]).normalize().perp();
            if n.dot(middle - Vec2::new(X, 391.0)) < 0.0 {
                n = -n;
            }
            let f = Face::new(Vec3::new(middle.x, F, middle.y), Vec3::new(n.x, 0.0, n.y));
            window(s, f, 0.0, 9.2, 14.6, 1.7, 1);
            dentils(s, f, [-1.7, 1.7], 14.7, 3, 0.0);
        }
        for c in &corners {
            let n = (*c - Vec2::new(X, 391.0)).normalize();
            let f = Face::new(Vec3::new(c.x, F, c.y), Vec3::new(n.x, 0.0, n.y));
            slab(s, BRICK, f, [-0.3, 0.3], [6.0, 15.0], [-0.2, 0.32]);
            gablet(s, f, 0.0, 12.0, 0.66, 0.7, 0.38);
            gablet(s, f, 0.0, 15.0, 0.6, 0.55, 0.34);
            pinnacle(s, VEINED, f.p(0.0, 15.6, 0.1), 0.18, 1.0);
        }
        // Single lancets in the low walls behind.
        let lancet = |s: &mut Scene, f: Face| {
            let head = arch(0.0, 0.45, 3.6, 0.6, 8);
            let mut outline = vec![[-0.45, 1.4], [0.45, 1.4]];
            outline.extend(head.iter().rev().copied());
            pane(s, f, &outline, [-0.45, 0.45], [1.4, 3.6]);
            band(s, MARBLE, f, &head, &arch(0.0, 0.57, 3.6, 0.76, 8), [0.0, 0.1]);
            for u in [-0.51, 0.51] {
                slab(s, MARBLE, f, [u - 0.06, u + 0.06], [1.4, 3.6], [0.0, 0.1]);
            }
            band(
                s,
                SHADE,
                f,
                &arch(0.0, 0.72, 3.6, 1.0, 8),
                &arch(0.0, 0.92, 3.6, 1.25, 8),
                [0.0, 0.16],
            );
            slab(s, VEINED, f, [-0.75, 0.75], [1.2, 1.4], [0.0, 0.14]);
        };
        let rear = Face::new(Vec3::new(-360.0, F, 398.7), Vec3::Z);
        for u in [-8.6, -5.6, -2.6, 0.4, 3.4, 6.4] {
            lancet(s, rear.moved(u, 0.0, 0.0));
        }
        let west = Face::new(Vec3::new(-370.3, F, 393.6), Vec3::NEG_X);
        for u in [-3.0, 0.0] {
            lancet(s, west.moved(u, 0.0, 0.0));
        }
        // The rear wing's door, and the steps down to the social hall.
        slab(s, MARBLE, west, [2.6, 4.0], [0.0, 2.7], [0.0, 0.1]);
        panel(s, WOOD, west, [2.75, 3.85], [0.0, 2.5], 0.12);
        dentils(s, west, [-5.1, 5.1], 5.5, 4, 0.0);
        dentils(s, rear, [-10.3, 10.0], 5.5, 4, 0.0);
        for (x, z, r) in [(-348.3_f32, 390.6_f32, 2.6_f32), (-348.4, 395.8, 2.8)] {
            for a in [-0.8_f32, 0.0, 0.8] {
                let n = Vec3::new(a.cos(), 0.0, a.sin());
                lancet(s, Face::new(Vec3::new(x, F, z) + n * r * 0.985, n));
            }
        }
    }

    /// The octagonal drum, verdigris dome and lantern over the crossing.
    fn stj_dome(&mut self) {
        let s = self;
        let at = [X, 381.3];
        let turn = PI / 8.0;
        let copper = C(0x4a382e);
        drum(s, copper, at, (F + 17.8, 3.7), (F + 25.9, 3.7), 8, turn);
        lathe(
            s,
            VERDIGRIS,
            at,
            &[
                (F + 25.9, 3.75),
                (F + 26.8, 3.3),
                (F + 27.5, 2.55),
                (F + 28.0, 1.7),
                (F + 28.3, 1.35),
            ],
            8,
            turn,
        );
        drum(s, copper, at, (F + 28.2, 1.25), (F + 29.5, 1.25), 8, turn);
        lathe(
            s,
            VERDIGRIS,
            at,
            &[
                (F + 29.5, 1.6),
                (F + 29.75, 1.1),
                (F + 30.1, 0.62),
                (F + 30.7, 0.25),
                (F + 31.0, 0.1),
            ],
            8,
            turn,
        );
        lathe(
            s,
            MARBLE,
            at,
            &[(F + 30.3, 0.15), (F + 30.55, 0.34), (F + 30.85, 0.15)],
            8,
            0.0,
        );
        cross(s, MARBLE, Vec3::new(at[0], F + 30.8, at[1]), Vec3::NEG_Z, 1.6);
    }

    fn stj_dome_trim(&mut self) {
        let s = self;
        let (x, z) = (X, 381.3);
        let copper = C(0x4a382e);
        for i in 0..8 {
            let a = i as f32 * PI / 4.0;
            let n = Vec3::new(a.cos(), 0.0, a.sin());
            let f = Face::new(Vec3::new(x, F, z) + n * 3.42, n);
            // A round-headed window and a small gable on each face.
            let mut outline = vec![[-0.55, 22.6], [0.55, 22.6]];
            outline.extend(circle(0.0, 24.05, 0.55, 0.0, PI, 10));
            poly(s, C(0x1d222c), f, &outline, 0.03);
            band(
                s,
                C(0x8a8f86),
                f,
                &circle(0.0, 24.05, 0.55, 0.0, PI, 10),
                &circle(0.0, 24.05, 0.68, 0.0, PI, 10),
                [0.0, 0.08],
            );
            prism(s, copper, f, &[[-1.42, 25.2], [1.42, 25.2], [0.0, 26.5]], [-0.6, 0.12]);
            for k in [-1.0, 1.0] {
                bar(s, C(0x2e2420), f, [k * 1.5, 25.2], [0.0, 26.6], 0.16, [0.0, 0.26]);
            }
            slab(s, VERDIGRIS, f, [-0.07, 0.07], [26.6, 27.1], [0.0, 0.14]);
            // Ribs at the corners, with finials, and up the dome.
            let c = a + PI / 8.0;
            let corner = |r: f32, y: f32| Vec3::new(x + r * c.cos(), F + y, z + r * c.sin());
            colonnette(s, C(0x8a8f86), C(0x8a8f86), corner(3.75, 22.3), 3.4, 0.13);
            pinnacle(s, VERDIGRIS, corner(3.75, 25.7), 0.18, 1.3);
            let side = Vec3::new(-c.sin(), 0.0, c.cos()) * 0.06;
            for [(r0, y0), (r1, y1)] in [
                [(3.78, 25.9), (3.34, 26.8)],
                [(3.34, 26.8), (2.6, 27.5)],
                [(2.6, 27.5), (1.75, 28.0)],
            ] {
                let (p, q) = (corner(r0, y0 + 0.05), corner(r1, y1 + 0.05));
                sheet3(
                    s,
                    MARBLE,
                    &[p - side, p + side, q + side, q - side],
                    Vec3::new(x + 9.0 * c.cos(), F + 40.0, z + 9.0 * c.sin()),
                );
            }
            // The little arched openings of the lantern.
            let f = Face::new(Vec3::new(x, F, z) + n * 1.16, n);
            let mut opening = vec![[-0.25, 28.45], [0.25, 28.45]];
            opening.extend(circle(0.0, 29.05, 0.25, 0.0, PI, 8));
            poly(s, C(0x14161c), f, &opening, 0.02);
            band(
                s,
                C(0x8a8f86),
                f,
                &circle(0.0, 29.05, 0.25, 0.0, PI, 8),
                &circle(0.0, 29.05, 0.33, 0.0, PI, 8),
                [0.0, 0.05],
            );
        }
    }
}
