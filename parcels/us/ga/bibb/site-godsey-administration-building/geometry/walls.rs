//! The windows and the belts of the brick walls.

use super::*;

/// A pointed outline, from its left foot round to its right.
pub fn pointed(u: f32, half: f32, foot: f32, spring: f32) -> Vec<[f32; 2]> {
    [[u - half, foot]]
        .into_iter()
        .chain(arch(u, half, spring, half * 1.4, 6))
        .chain([[u + half, foot]])
        .collect()
}

/// A pointed window: white frame and tracery, a hood of darker brick, and a stone sill.
pub fn lancet(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    let spring = top - half * 1.4;
    let hood = |more: f32| pointed(u, half + more, foot, spring);
    band(s, DARK_BRICK, f, &hood(0.08)[1..14], &hood(0.32)[1..14], [0.0, 0.05]);
    band(s, WHITE, f, &hood(-0.04), &hood(0.08), [0.0, 0.07]);
    // Those of the rooms are open up to where the arch begins.
    if foot < OVER - 1.0 {
        poly(s, M(Mat::Glass), f, &hood(0.0)[1..14], 0.03);
        slab(s, WHITE, f, [u - half, u + half], [spring, spring + 0.07], [0.0, 0.075]);
    } else {
        poly(s, M(Mat::Glass), f, &hood(0.0), 0.03);
        let middle = (foot + spring) / 2.0 + 0.1;
        slab(
            s,
            WHITE,
            f,
            [u - half, u + half],
            [middle - 0.04, middle + 0.04],
            [0.03, 0.075],
        );
        slab(
            s,
            WHITE,
            f,
            [u - 0.025, u + 0.025],
            [foot, spring + half * 0.3],
            [0.03, 0.06],
        );
    }
    for way in [-1.0, 1.0] {
        bar(
            s,
            WHITE,
            f,
            [u, spring + half * 0.25],
            [u + way * half * 0.62, spring + half * 0.85],
            0.05,
            [0.03, 0.065],
        );
    }
    slab(
        s,
        C(0xc8bda6),
        f,
        [u - half - 0.2, u + half + 0.2],
        [foot - 0.14, foot],
        [0.0, 0.12],
    );
}

/// What is round a tall square window: a flat fan of bricks over it, and a sill of stone.
pub fn tall(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    prism(
        s,
        DARK_BRICK,
        f,
        &[
            [u - half - 0.1, top + 0.08],
            [u + half + 0.1, top + 0.08],
            [u + half + 0.2, top + 0.38],
            [u, top + 0.48],
            [u - half - 0.2, top + 0.38],
        ],
        [0.0, 0.04],
    );
    slab(
        s,
        C(0xc8bda6),
        f,
        [u - half - 0.18, u + half + 0.18],
        [foot - 0.14, foot],
        [0.0, 0.12],
    );
}

/// One of a part that has no rooms.
pub fn blind(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.08, u + half + 0.08],
        [foot, top + 0.08],
        [0.0, 0.05],
    );
    panel(s, M(Mat::Glass), f, [u - half, u + half], [foot + 0.05, top], 0.06);
    for t in [0.25, 0.5, 0.75] {
        let thick = if t == 0.5 { 0.04 } else { 0.015 };
        let v = foot + (top - foot) * t;
        slab(s, WHITE, f, [u - half, u + half], [v - thick, v + thick], [0.06, 0.085]);
    }
    slab(s, WHITE, f, [u - 0.02, u + 0.02], [foot + 0.05, top], [0.06, 0.08]);
    tall(s, f, u, half, [foot, top]);
}

/// The windows of four floors at `u`: small and square, tall and square, pointed, and none.
fn floors(s: &mut Scene, f: Face, us: &[f32]) {
    for &u in us {
        tall(s, f, u, 0.5, [36.9, 38.9]);
        tall(s, f, u, 0.5, [40.75, 43.9]);
        lancet(s, f, u, 0.5, [46.0, 48.8]);
    }
}

/// A band round a part where its walls are outdoors, so that none goes through a room.
fn course(s: &mut Scene, paint: Ink, part: [f32; 4], out: f32, y: [f32; 2]) {
    let turret = octagon(TURRET.0, TURRET.1);
    for way in [Vec3::NEG_Z, Vec3::Z, Vec3::NEG_X, Vec3::X] {
        let f = side(part, way);
        let half = if way.x == 0.0 {
            part[2] - part[0]
        } else {
            part[3] - part[1]
        } / 2.0;
        let clear = |u: f32| {
            let p = f.p(u, 0.0, 0.15);
            let p = [p.x, p.z];
            !PLANS.iter().any(|plan| contains(plan, p.into())) && !contains(&turret, p.into())
        };
        let count = (half * 2.0 / 0.05).ceil() as usize;
        let at = |i: usize| -half + half * 2.0 * i as f32 / count as f32;
        let mut from = None;
        for i in 0..=count {
            let open = i < count && clear((at(i) + at(i + 1)) / 2.0);
            match (open, from) {
                (true, None) => from = Some(at(i)),
                (false, Some(a)) => {
                    let (a, b) = (
                        if a == -half { a - out } else { a },
                        if i == count { half + out } else { at(i) },
                    );
                    slab(s, paint, f, [a, b], y, [0.0, out]);
                    from = None;
                }
                _ => {}
            }
        }
    }
}

/// A belt of white stone round a part, in two steps.
fn belt(s: &mut Scene, part: [f32; 4], v: f32) {
    course(s, WHITE, part, 0.12, [v - 0.5, v - 0.12]);
    course(s, WHITE, part, 0.24, [v - 0.12, v + 0.06]);
}

pub fn draw(s: &mut Scene) {
    for part in [
        NORTH_WEST,
        SOUTH_WEST,
        SOUTH_EAST,
        MIDDLE,
        NORTH_BAY,
        TALL_TOWER,
        SMALL_TOWER,
    ] {
        belt(s, part, BELT);
    }
    for part in [NORTH_WEST, TALL_TOWER] {
        course(s, DARK_BRICK, part, 0.06, [44.55, 44.85]);
    }
    // South front.
    for part in [SOUTH_WEST, SOUTH_EAST] {
        let f = side(part, Vec3::Z);
        floors(s, f, &[-1.9, 1.9]);
        lancet(s, f, 0.0, 0.5, [50.7, 53.3]);
    }
    let f = side(MIDDLE, Vec3::Z);
    for x in [-1133.7, -1132.4, -1125.0, -1123.9] {
        let u = (x - f.at.x) * f.right.x;
        tall(s, f, u, 0.4, [40.75, 43.9]);
        lancet(s, f, u, 0.4, [46.0, 48.7]);
        if x < -1133.0 || x > -1125.2 {
            tall(s, f, u, 0.4, [36.7, 38.8]);
        }
    }
    // Turret: its windows climb with the stair, so each side has them at other heights.
    let ([x, z], flat) = TURRET;
    for i in 1..4 {
        let a = i as f32 * FRAC_PI_4;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let f = Face::new(Vec3::new(x, 0.0, z) + out * flat, out);
        let drop = if i % 2 == 0 { 0.0 } else { 0.7 };
        for v in [40.6, 44.8, 49.1] {
            lancet(s, f, 0.0, 0.42, [v - drop + 0.35, v - drop + 3.0]);
        }
    }
    // East side, over the porch.
    let f = side(SOUTH_EAST, Vec3::X);
    let us = [1622.2, 1624.3, 1626.4, 1629.6, 1631.4, 1633.2].map(|z| (z - f.at.z) * f.right.z);
    for (i, u) in us.into_iter().enumerate() {
        lancet(s, f, u, 0.45, [46.0, 48.7]);
        if i > 2 {
            tall(s, f, u, 0.45, [36.9, 38.9]);
            tall(s, f, u, 0.45, [40.75, 43.9]);
        }
    }
    north(s);
    west(s);
}

fn north(s: &mut Scene) {
    // Between the wing, the middle bay and the tower.
    let f = side(MIDDLE, Vec3::NEG_Z);
    for x in [-1135.2, -1133.5, -1125.2, -1123.1] {
        let u = (x - f.at.x) * f.right.x;
        tall(s, f, u, 0.5, [36.5, 38.6]);
        tall(s, f, u, 0.5, [40.6, 44.1]);
        lancet(s, f, u, 0.5, [46.0, 48.8]);
    }
    let f = side(NORTH_BAY, Vec3::NEG_Z);
    course(s, DARK_BRICK, NORTH_BAY, 0.05, [45.35, 45.7]);
    for way in [-1.0, 1.0] {
        lancet(s, f, way * 1.2, 0.5, [45.95, 48.6]);
        lancet(s, f, way * 0.62, 0.33, [49.9, 51.9]);
        // A small three-sided window with rounded tracery on each side of the porch.
        let u = way * 1.75;
        let curve = |r: f32| -> Vec<[f32; 2]> {
            [[u - r, 43.5 - r * 0.2]]
                .into_iter()
                .chain(arch(u, r, 43.5, r * 1.5, 5))
                .chain([[u + r, 43.5 - r * 0.2]])
                .collect()
        };
        band(s, DARK_BRICK, f, &curve(0.5), &curve(0.68), [0.0, 0.05]);
        band(s, WHITE, f, &curve(0.38), &curve(0.5), [0.0, 0.08]);
        poly(s, M(Mat::Glass), f, &curve(0.38), 0.03);
        ring(s, WHITE, f, [u, 43.68], 0.12, 0.17, [0.03, 0.06]);
    }
    prism(
        s,
        C(0xc8bda6),
        f,
        &[[-0.25, 53.5], [0.25, 53.5], [0.0, 53.8]],
        [0.0, 0.15],
    );

    let f = side(NORTH_WEST, Vec3::NEG_Z);
    for u in [-1.7, 1.7] {
        tall(s, f, u, 0.55, [36.9, 38.9]);
        tall(s, f, u, 0.55, [40.75, 43.6]);
        tall(s, f, u, 0.55, [45.6, 48.6]);
    }
    course(s, WHITE, NORTH_WEST, 0.1, [49.3, 49.55]);
    for u in [-0.62, 0.62] {
        lancet(s, f, u, 0.42, [50.0, 52.8]);
    }
    // The seal of the university, in a pointed frame of brick.
    let curve = |half: f32| arch(0.0, half, 54.6, half * 1.35, 7);
    band(s, DARK_BRICK, f, &curve(1.15), &curve(1.4), [0.0, 0.08]);
    ring(s, DARK_BRICK, f, [0.0, 55.0], 0.62, 0.78, [0.0, 0.1]);
    disc(s, C(0xbfae93), f, [0.0, 55.0], 0.62, 0.05);
    ring(s, C(0x9a8a70), f, [0.0, 55.0], 0.34, 0.4, [0.05, 0.08]);
}

fn west(s: &mut Scene) {
    let f = side(NORTH_WEST, Vec3::NEG_X);
    for z in [1615.4, 1617.4, 1619.4] {
        let u = (z - f.at.z) * f.right.z;
        tall(s, f, u, 0.5, [36.9, 38.9]);
        tall(s, f, u, 0.5, [40.75, 43.6]);
        tall(s, f, u, 0.5, [45.6, 48.6]);
        lancet(s, f, u, 0.46, [50.0, 52.8]);
    }
    let f = side(WEST_BAY, Vec3::NEG_X);
    for v in [45.9, 50.2] {
        lancet(s, f, 0.0, 0.42, [v, v + 2.7]);
    }
    let f = side(SOUTH_WEST, Vec3::NEG_X);
    for z in [1631.0, 1633.15] {
        let u = (z - f.at.z) * f.right.z;
        floors(s, f, &[u]);
    }
}
