//! The low wings with their blind arches, the part between them behind the house, the outbuildings, and the covered walk.

use super::{
    roof::{chimney, hipped},
    *,
};

/// The covered walk from the wing to the outbuilding on the south.
const WALK: [f32; 4] = [-781.2, -64.0, LINK[0], -61.6];

/// The edge of an arch whose sides go down to `foot`, `grow` bigger all round.
fn blind(u: f32, half: f32, [foot, spring]: [f32; 2], rise: f32, grow: f32) -> Vec<[f32; 2]> {
    let mut line = vec![[u - half - grow, foot]];
    line.extend(arch(u, half + grow, spring, rise + grow, 12));
    line.push([u + half + grow, foot]);
    line
}

fn frame(s: &mut Scene, f: Face, u: f32, half: f32, [foot, spring]: [f32; 2], rise: f32) {
    band(
        s,
        WHITE,
        f,
        &blind(u, half, [foot, spring], rise, 0.0),
        &blind(u, half, [foot, spring], rise, 0.1),
        [0.0, 0.05],
    );
}

pub fn draw(s: &mut Scene) {
    for (i, [x0, z0, x1, z1]) in WINGS.into_iter().enumerate() {
        hipped(s, C(0xbab3aa), [x0, z0, x1, z1], [45.85, 46.75]);
        let z = f32::midpoint(z0, z1);
        // The side that looks east: a wide flat arch over a pair of windows with an iron rail, and a narrow one at each side.
        let f = Face::new(Vec3::new(x1, 0.0, z), Vec3::X);
        frame(s, f, 0.0, 1.95, [40.2, 43.9], 0.7);
        for u in [-3.6, 3.6] {
            frame(s, f, u, 0.75, [40.2, 43.7], 0.75);
        }
        for u in [-0.72_f32, 0.72] {
            slab(s, WHITE, f, [u - 0.46, u + 0.46], [40.35, 43.55], [0.0, 0.05]);
            for v in [[40.45, 41.95], [42.02, 43.45]] {
                panel(s, M(Mat::Glass), f, [u - 0.38, u + 0.38], v, 0.055);
            }
            slab(s, WHITE, f, [u - 0.014, u + 0.014], [40.45, 43.45], [0.055, 0.062]);
            house::shutter(s, f, u + u.signum() * 0.8, 0.3, [40.35, 43.55]);
        }
        house::shutter(s, f, 0.0, 0.24, [40.35, 43.55]);
        for y in [40.35, 41.2] {
            slab(s, IRON, f, [-1.85, 1.85], [y, y + 0.04], [0.05, 0.08]);
        }
        for k in 0..=28 {
            let u = -1.84 + k as f32 * 3.68 / 28.0;
            slab(s, IRON, f, [u - 0.01, u + 0.01], [40.39, 41.2], [0.062, 0.078]);
        }
        // The outer end has three arches, and the west side has windows.
        let end = if i == 0 {
            Face::new(Vec3::new(f32::midpoint(x0, x1), 0.0, z0), -Vec3::Z)
        } else {
            Face::new(Vec3::new(f32::midpoint(x0, x1), 0.0, z1), Vec3::Z)
        };
        for u in [-2.8, 0.0, 2.8] {
            frame(s, end, u, 0.95, [40.2, 43.5], 0.95);
        }
        let west = Face::new(Vec3::new(x0, 0.0, z), -Vec3::X);
        for u in [-3.2, 0.0, 3.2] {
            house::window(s, west, u, 0.5, [41.2, 43.6]);
        }
        let at = if i == 0 { z0 + 1.1 } else { z1 - 1.1 };
        chimney(s, [-770.4, at], [45.9, 47.1], [0.5, 0.35]);
        lathe(
            s,
            STUCCO,
            [-770.4, at],
            &[(47.1, 0.2), (48.15, 0.15), (48.2, 0.2), (48.35, 0.2)],
            10,
            0.0,
        );
    }
    between(s);
    for (i, r) in OUTBUILDINGS.into_iter().enumerate() {
        outbuilding(s, r, if i == 0 { &[-89.4, -84.8] } else { &[-55.5] });
    }
    covered(s);
}

/// The low part behind the house, with a flat roof.
fn between(s: &mut Scene) {
    let [x0, z0, _, z1] = LINK;
    cube(s, WHITE, [x0 - 0.3, BACK + 0.05], [44.42, 44.6], [z0, z1]);
    let top = rect([x0 - 0.25, z0, BACK, z1])
        .into_iter()
        .map(|[x, z]| Vec3::new(x, 44.62, z))
        .collect::<Vec<_>>();
    sheet3(s, C(0x8d98a3), &top, Vec3::new(x0, 900.0, z0));
    let f = Face::new(Vec3::new(x0, 0.0, MIDDLE), -Vec3::X);
    slab(s, WHITE, f, [-0.95, 0.95], [40.0, 43.2], [0.0, 0.05]);
    for u in [-0.42, 0.42] {
        slab(s, GREEN, f, [u - 0.4, u + 0.4], [40.02, 42.4], [0.05, 0.07]);
        panel(s, M(Mat::Glass), f, [u - 0.27, u + 0.27], [41.0, 42.25], 0.075);
        panel(s, M(Mat::Glass), f, [u - 0.38, u + 0.38], [42.5, 43.1], 0.055);
    }
    for u in [-9.0, -6.2, -3.4, 3.4, 6.2] {
        house::window(s, f, u, 0.55, [41.2, 43.5]);
    }
}

fn outbuilding(s: &mut Scene, r: [f32; 4], chimneys: &[f32]) {
    let [x0, z0, x1, z1] = r;
    hipped(s, C(0xa65f49), r, [44.45, 45.2]);
    let z = f32::midpoint(z0, z1);
    let (east, west) = (
        Face::new(Vec3::new(x1, 0.0, z), Vec3::X),
        Face::new(Vec3::new(x0, 0.0, z), -Vec3::X),
    );
    for f in [east, west] {
        // Sunk panels between flat piers.
        for u in [-7.2, -2.5, 2.5, 7.2] {
            slab(s, STUCCO, f, [u - 0.35, u + 0.35], [FOOT, 43.95], [0.0, 0.07]);
        }
        slab(s, STUCCO, f, [-7.55, 7.55], [43.6, 43.94], [0.0, 0.06]);
        for u in [-4.8, 4.8] {
            house::window(s, f, u, 0.5, [41.6, 43.2]);
        }
    }
    slab(s, WHITE, east, [-0.65, 0.65], [39.8, 42.7], [0.0, 0.05]);
    slab(s, GREEN, east, [-0.52, 0.52], [39.8, 42.55], [0.05, 0.07]);
    house::window(s, west, 0.0, 0.5, [41.6, 43.2]);
    for &z in chimneys {
        chimney(s, [-784.6, z], [44.6, 47.3], [0.42, 0.42]);
        for (x, z, out) in [
            (-784.18, z, Vec3::X),
            (-785.02, z, -Vec3::X),
            (-784.6, z + 0.42, Vec3::Z),
            (-784.6, z - 0.42, -Vec3::Z),
        ] {
            let f = Face::new(Vec3::new(x, 0.0, z), out);
            slab(s, SHADE, f, [-0.2, 0.2], [45.6, 46.8], [0.0, 0.03]);
        }
    }
}

/// The posts of the covered walk, for a player.
pub fn posts() -> impl Iterator<Item = Vec2> {
    let [x0, z0, x1, z1] = WALK;
    (0..4).flat_map(move |i| [z0 + 0.25, z1 - 0.25].map(|z| Vec2::new(x0 + 0.5 + (x1 - x0 - 1.0) * i as f32 / 3.0, z)))
}

fn covered(s: &mut Scene) {
    let [x0, z0, x1, z1] = WALK;
    for p in posts() {
        cube(
            s,
            WHITE,
            [p.x - 0.09, p.x + 0.09],
            [map::ground(p) - 0.1, 43.0],
            [p.y - 0.09, p.y + 0.09],
        );
    }
    cube(s, WHITE, [x0, x1], [43.0, 43.25], [z0, z1]);
    let z = f32::midpoint(z0, z1);
    for edge in [z0 - 0.3, z1 + 0.15] {
        let corners = [
            Vec3::new(x0, 43.26, edge),
            Vec3::new(x1, 43.26, edge),
            Vec3::new(x1, 43.95, z),
            Vec3::new(x0, 43.95, z),
        ];
        sheet3(s, C(0xa65f49), &corners, Vec3::new(x0, 900.0, z));
    }
    for (x, out) in [(x0 + 0.01, -Vec3::X), (x1 - 0.01, Vec3::X)] {
        let corners = [Vec3::new(x, 43.24, z0), Vec3::new(x, 43.24, z1), Vec3::new(x, 43.93, z)];
        sheet3(s, WHITE, &corners, Vec3::new(x, 43.4, z) + out * 500.0);
    }
}
