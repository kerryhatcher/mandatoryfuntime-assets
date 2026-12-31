// Adapted from mandatoryfuntime f548ee41, copyright 2026 Kerry Hatcher (MIT).
//! The two play towers with their slides, and the benches and the table on the grass behind the building.

use glam::{Vec2, Vec3, vec2};

use crate::{
    city::{
        world::{
            outdoors::{bench, up},
            parcels::st_joseph_church::shapes::{
                Ink::{self, C, M},
                *,
            },
        },
        *,
    },
    map,
};

const TOWER: Vec2 = Vec2::new(-907.5, 873.0);
const SMALL: Vec2 = Vec2::new(-885.8, 876.0);
const TABLE: Vec2 = Vec2::new(-910.0, 889.5);
/// Place, and which way it looks.
const BENCHES: [(Vec2, Vec2); 3] = [
    (Vec2::new(-905.0, 867.55), Vec2::new(0.2, 0.98)),
    (Vec2::new(-917.3, 870.7), Vec2::Y),
    (Vec2::new(-852.7, 843.2), Vec2::Y),
];
const RED: Ink = C(0xc8323c);
const TAN: Ink = C(0xd8c27a);
const DECK: f32 = 1.25;
/// Half the width of the tower.
const HALF: f32 = 0.95;
/// The slides: from the top to the foot, seen from the middle of what they belong to, and the height of the top.
const SLIDES: [(Vec2, [f32; 2], [f32; 2], f32); 4] = [
    (TOWER, [0.95, -0.15], [0.55, -2.45], DECK),
    (TOWER, [-0.95, -0.4], [-3.2, -1.2], DECK),
    (SMALL, [0.95, 0.0], [3.0, -0.9], DECK),
    (SMALL, [-0.95, 0.0], [-3.0, 0.6], DECK),
];

/// What a player walks into.
pub fn draw(s: &mut Scene) {
    tower(s, TOWER);
    tower(s, SMALL);
    for &(at, top, foot, high) in &SLIDES {
        slide(s, at, top, foot, high);
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Metal);
    }
    table(s);
}

fn tower(s: &mut Scene, p: Vec2) {
    let y = map::ground(p);
    for x in [-HALF, HALF] {
        for z in [-HALF, HALF] {
            cube(
                s,
                TAN,
                [p.x + x - 0.06, p.x + x + 0.06],
                [y - 0.3, y + 3.0],
                [p.y + z - 0.06, p.y + z + 0.06],
            );
        }
    }
    cube(
        s,
        C(0xcdb98a),
        [p.x - HALF, p.x + HALF],
        [y + DECK - 0.14, y + DECK],
        [p.y - HALF + 0.06, p.y + HALF - 0.06],
    );
    // Boards on the two sides without a slide.
    for z in [-HALF, HALF] {
        for i in 0..5 {
            let x = p.x - 0.7 + 0.35 * i as f32;
            cube(
                s,
                C(0xd9b23a),
                [x - 0.12, x + 0.12],
                [y + DECK, y + DECK + 0.85],
                [p.y + z - 0.025, p.y + z + 0.025],
            );
        }
    }
    let above = up(p, 300.0);
    let edge = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|[a, b]: [f32; 2]| {
        Vec3::new(p.x + a * (HALF + 0.3), y + 2.95, p.y + b * (HALF + 0.3))
    });
    for i in 0..4 {
        let [a, b] = [edge[i], edge[(i + 1) % 4]];
        sheet3(s, C(0x2f6fae), &[a, b, up(p, 3.75)], above);
        sheet3(s, C(0x2f6fae), &[a, b, up(p, 2.93)], up(p, -300.0));
    }
}

/// The near slide curls around the corner of the deck. Use the same curve for collision.
fn chute(at: Vec2, top: [f32; 2], foot: [f32; 2], t: f32) -> Vec2 {
    let a = Vec2::from(top);
    let b = Vec2::from(foot);
    if at == TOWER && top[0] > 0.0 {
        let turn = vec2(3.45, -0.6);
        at + a.lerp(turn, t).lerp(turn.lerp(b, t), t)
    } else {
        at + a.lerp(b, t)
    }
}

/// The deck is level, even when the turf drops away beneath it.
fn slide(s: &mut Scene, at: Vec2, top: [f32; 2], foot: [f32; 2], high: f32) {
    let start = map::ground(at) + high;
    let end = map::ground(at + Vec2::from(foot)) + 0.2;
    let section = |t: f32| {
        let p = chute(at, top, foot, t);
        let side = (chute(at, top, foot, t + 0.01) - chute(at, top, foot, t - 0.01))
            .normalize()
            .perp()
            * 0.3;
        let h = start + (end - start) * t * t * (3.0 - 2.0 * t);
        (Vec3::new(p.x, h, p.y), Vec3::new(side.x, 0.0, side.y))
    };
    for j in 0..10 {
        let (a, u) = section(j as f32 / 10.0);
        let (b, v) = section((j + 1) as f32 / 10.0);
        let bed = [a + u, b + v, b - v, a - u];
        sheet3(s, RED, &bed, a + Vec3::Y * 300.0);
        sheet3(
            s,
            RED,
            &bed.map(|p| p - Vec3::Y * 0.05),
            a - Vec3::Y * 300.0,
        );
        for side in [-1.0, 1.0] {
            let (p, q) = (a + u * side, b + v * side);
            for far in [300.0, -300.0] {
                sheet3(
                    s,
                    RED,
                    &[
                        p - Vec3::Y * 0.05,
                        q - Vec3::Y * 0.05,
                        q + Vec3::Y * 0.16,
                        p + Vec3::Y * 0.16,
                    ],
                    p + u * far,
                );
            }
        }
    }
    let leg = section(0.6).0;
    cube(
        s,
        M(Mat::Metal),
        [leg.x - 0.03, leg.x + 0.03],
        [map::ground(vec2(leg.x, leg.z)) - 0.2, leg.y - 0.05],
        [leg.z - 0.03, leg.z + 0.03],
    );
}

/// A table with a seat on both sides.
fn table(s: &mut Scene) {
    let (p, y, wood) = (TABLE, map::ground(TABLE), C(0x8d8578));
    cube(
        s,
        wood,
        [p.x - 0.95, p.x + 0.95],
        [y + 0.69, y + 0.75],
        [p.y - 0.37, p.y + 0.37],
    );
    for z in [-0.66, 0.66] {
        cube(
            s,
            wood,
            [p.x - 0.95, p.x + 0.95],
            [y + 0.4, y + 0.45],
            [p.y + z - 0.13, p.y + z + 0.13],
        );
    }
    for x in [-0.65, 0.65] {
        cube(
            s,
            wood,
            [p.x + x - 0.05, p.x + x + 0.05],
            [y - 0.2, y + 0.69],
            [p.y - 0.3, p.y + 0.3],
        );
        cube(
            s,
            wood,
            [p.x + x - 0.05, p.x + x + 0.05],
            [y + 0.32, y + 0.4],
            [p.y - 0.78, p.y + 0.78],
        );
    }
}

#[test]
fn roofs_and_slides_meet_the_towers() {
    for p in [TOWER, SMALL] {
        let mut s = Scene::default();
        tower(&mut s, p);
        let roof = s
            .mat(Mat::Paint)
            .faces()
            .flat_map(|(points, _)| points)
            .map(|v| v.y)
            .fold(f32::NEG_INFINITY, f32::max);
        assert!((roof - map::ground(p) - 3.75).abs() < 0.01);
    }
    for (p, start, end, h) in SLIDES {
        let mut s = Scene::default();
        slide(&mut s, p, start, end, h);
        let deck = map::ground(p) + h;
        let top = p + Vec2::from(start);
        let mut joined = false;
        for point in s.mat(Mat::Paint).faces().flat_map(|(points, _)| points) {
            assert!(point.y < deck + 0.2);
            joined |= (point.y - deck).abs() < 0.01 && vec2(point.x, point.z).distance(top) < 0.31;
        }
        assert!(joined);
    }
}
