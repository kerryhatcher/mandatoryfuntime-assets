//! The pavilion, the pergola, the swings, and the lamps, benches and bins.

use std::f32::consts::{FRAC_PI_4, FRAC_PI_8};

use super::{walks::PAVILION, *};

/// How far the pavilion's roof reaches, and the heights of its eaves and its top, as surveyed.
pub const EAVE: f32 = 4.6;
const EAVE_Y: f32 = 34.45;
const TOP: f32 = 35.95;
const POSTS: f32 = 3.9;

/// The pergola by the lower ring: its middle, the way that it runs, and its length and width.
const PERGOLA: (Vec2, Vec2, f32, f32) = (vec2(-1720.6, 609.7), vec2(-0.35, 0.9367), 8.6, 3.2);

const LAMPS: [Vec2; 16] = [
    vec2(-1793.8, 536.9),
    vec2(-1777.6, 535.4),
    vec2(-1759.3, 537.9),
    vec2(-1755.0, 527.6),
    vec2(-1731.8, 519.6),
    vec2(-1718.6, 530.9),
    vec2(-1725.3, 550.0),
    vec2(-1740.4, 552.6),
    vec2(-1774.9, 560.8),
    vec2(-1752.5, 575.2),
    vec2(-1765.4, 580.4),
    vec2(-1721.2, 590.6),
    vec2(-1724.3, 614.8),
    vec2(-1754.4, 627.6),
    vec2(-1738.2, 625.0),
    vec2(-1735.0, 568.0),
];
/// Benches: where, and the way they face.
const BENCHES: [(Vec2, Vec2); 6] = [
    (vec2(-1728.0, 552.0), vec2(-0.7, -0.7)),
    (vec2(-1740.6, 560.2), vec2(-1.0, 0.0)),
    (vec2(-1764.4, 573.4), vec2(0.4, -0.9)),
    (vec2(-1719.4, 607.2), vec2(-0.94, -0.35)),
    (vec2(-1720.4, 610.0), vec2(-0.94, -0.35)),
    (vec2(-1721.4, 612.6), vec2(-0.94, -0.35)),
];
const BINS: [Vec2; 3] = [vec2(-1726.6, 551.2), vec2(-1740.8, 558.0), vec2(-1727.0, 615.8)];
/// The swing on the lawn, which hangs in a frame.
const SWING: Vec2 = vec2(-1734.6, 546.4);

fn posts() -> impl Iterator<Item = Vec2> {
    (0..8).map(|i| PAVILION + Vec2::from_angle(FRAC_PI_8 + i as f32 * FRAC_PI_4) * POSTS)
}

fn pergola_posts() -> impl Iterator<Item = Vec2> {
    let (at, along, long, wide) = PERGOLA;
    (0..4).flat_map(move |i| {
        [-1.0, 1.0]
            .map(|side| at + along * (i as f32 / 3.0 - 0.5) * (long - 0.8) + along.perp() * side * (wide / 2.0 - 0.3))
    })
}

pub fn draw(s: &mut Scene) {
    pavilion(s);
    pergola(s);
    swing(s);
    for p in LAMPS {
        lantern(s, p);
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Charcoal);
    }
    for p in BINS {
        s.mat(Mat::Metal).block(up(p, 0.45), Vec3::X, Vec3::new(0.5, 0.95, 0.5));
        s.mat(Mat::Charcoal)
            .block(up(p, 0.96), Vec3::X, Vec3::new(0.56, 0.08, 0.56));
    }
}

fn pavilion(s: &mut Scene) {
    let corner = |i: usize, r: f32, y: f32| {
        let p = PAVILION + Vec2::from_angle(FRAC_PI_8 + i as f32 * FRAC_PI_4) * r;
        Vec3::new(p.x, y, p.y)
    };
    let peak = Vec3::new(PAVILION.x, TOP, PAVILION.y);
    for i in 0..8 {
        let [a, b] = [corner(i, EAVE, EAVE_Y), corner(i + 1, EAVE, EAVE_Y)];
        sheet3(s, M(Mat::Slate), &[a, b, peak], peak + Vec3::Y * 40.0);
        // The ceiling follows the slope of the roof, with a board round the eaves.
        let down = Vec3::Y * 0.14;
        sheet3(
            s,
            M(Mat::Pine),
            &[a - down, b - down, peak - down],
            Vec3::new(PAVILION.x, 20.0, PAVILION.y),
        );
        let along = (b - a).normalize();
        block(
            s,
            M(Mat::Trim),
            (a + b) / 2.0 - Vec3::Y * 0.08,
            along,
            Vec3::new(a.distance(b), 0.2, 0.06),
        );
        // A beam from post to post.
        let [a, b] = [corner(i, POSTS, EAVE_Y - 0.12), corner(i + 1, POSTS, EAVE_Y - 0.12)];
        block(
            s,
            M(Mat::Trim),
            (a + b) / 2.0,
            along,
            Vec3::new(a.distance(b), 0.24, 0.18),
        );
    }
    drum(
        s,
        M(Mat::Slate),
        [PAVILION.x, PAVILION.y],
        (TOP - 0.1, 0.35),
        (TOP + 0.25, 0.05),
        8,
        FRAC_PI_8,
    );
    for p in posts() {
        let y = map::ground(p);
        cube(
            s,
            C(0x9a9386),
            [p.x - 0.22, p.x + 0.22],
            [y - 0.3, y + 0.9],
            [p.y - 0.22, p.y + 0.22],
        );
        cube(
            s,
            C(0xbdb6a7),
            [p.x - 0.26, p.x + 0.26],
            [y + 0.9, y + 0.98],
            [p.y - 0.26, p.y + 0.26],
        );
        cube(
            s,
            M(Mat::Trim),
            [p.x - 0.12, p.x + 0.12],
            [y + 0.98, EAVE_Y - 0.2],
            [p.y - 0.12, p.y + 0.12],
        );
    }
}

fn pergola(s: &mut Scene) {
    let (at, along, long, wide) = PERGOLA;
    let (way, across) = (Vec3::new(along.x, 0.0, along.y), along.perp());
    let top = map::ground(at) + 2.55;
    for p in pergola_posts() {
        let y = map::ground(p) - 0.3;
        s.tinted(0x8a6e4e, |batch| {
            batch.block(
                Vec3::new(p.x, (y + top) / 2.0, p.y),
                way,
                Vec3::new(0.16, top - y, 0.16),
            )
        });
    }
    let place = |u: f32, v: f32, y: f32| {
        let p = at + along * u + across * v;
        Vec3::new(p.x, top + y, p.y)
    };
    for side in [-1.0, 1.0] {
        s.tinted(0x7d6345, |batch| {
            batch.block(
                place(0.0, side * (wide / 2.0 - 0.3), 0.1),
                way,
                Vec3::new(long, 0.2, 0.1),
            )
        });
    }
    let count = (long / 0.4) as usize;
    for i in 0..=count {
        let u = (i as f32 / count as f32 - 0.5) * (long - 0.2);
        s.tinted(0x94785a, |batch| {
            batch.block(place(u, 0.0, 0.28), way, Vec3::new(0.06, 0.16, wide + 0.5))
        });
    }
}

fn swing(s: &mut Scene) {
    let y = map::ground(SWING);
    let wood = C(0x8a6e4e);
    let (x, z) = (SWING.x, SWING.y);
    for side in [-1.35, 1.35] {
        for foot in [-0.5, 0.5] {
            let (a, b) = (
                Vec3::new(x + side, y - 0.1, z + foot),
                Vec3::new(x + side, y + 2.2, z + foot * 0.15),
            );
            s.tinted(0x8a6e4e, |batch| {
                batch.tilted_block(
                    (a + b) / 2.0,
                    (b - a).normalize(),
                    Vec3::X,
                    Vec3::new(a.distance(b), 0.1, 0.1),
                )
            });
        }
    }
    cube(s, wood, [x - 1.5, x + 1.5], [y + 2.12, y + 2.26], [z - 0.07, z + 0.07]);
    cube(s, wood, [x - 0.9, x + 0.9], [y + 0.44, y + 0.5], [z - 0.28, z + 0.24]);
    cube(s, wood, [x - 0.9, x + 0.9], [y + 0.58, y + 0.98], [z - 0.32, z - 0.27]);
    for side in [-0.84, 0.84] {
        cube(
            s,
            M(Mat::Metal),
            [x + side - 0.015, x + side + 0.015],
            [y + 0.5, y + 2.12],
            [z - 0.015, z + 0.015],
        );
    }
}
