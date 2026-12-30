//! The play tower with its two slides, the small slide, and the benches and the table on the grass behind the building.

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
const BENCHES: [(Vec2, Vec2); 2] = [(Vec2::new(-917.3, 870.7), Vec2::Y), (Vec2::new(-852.7, 843.2), Vec2::Y)];
const RED: Ink = C(0xc8323c);
const TAN: Ink = C(0xd8c27a);
const DECK: f32 = 1.25;
/// Half the width of the tower.
const HALF: f32 = 0.95;
/// The slides: from the top to the foot, seen from the middle of what they belong to, and the height of the top.
const SLIDES: [(Vec2, [f32; 2], [f32; 2], f32); 3] = [
    (TOWER, [0.95, 0.4], [3.4, 0.4], DECK),
    (TOWER, [-0.95, -0.4], [-3.2, -1.2], DECK),
    (SMALL, [0.3, 0.0], [1.8, 0.0], 0.9),
];

pub fn draw(s: &mut Scene) {
    tower(s);
    for &(at, top, foot, high) in &SLIDES {
        slide(s, at + Vec2::from(top), at + Vec2::from(foot), high);
    }
    // The steps of the small slide.
    let y = map::ground(SMALL);
    cube(
        s,
        TAN,
        [SMALL.x - 0.3, SMALL.x + 0.3],
        [y - 0.2, y + 0.9],
        [SMALL.y - 0.3, SMALL.y + 0.3],
    );
    for by in [-0.3, 0.3] {
        cube(
            s,
            RED,
            [SMALL.x - 0.3, SMALL.x + 0.3],
            [y + 0.9, y + 1.35],
            [SMALL.y + by - 0.03, SMALL.y + by + 0.03],
        );
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Metal);
    }
    table(s);
}

fn tower(s: &mut Scene) {
    let (p, y) = (TOWER, map::ground(TOWER));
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
        [p.x - HALF + 0.06, p.x + HALF - 0.06],
        [y - 0.3, y + DECK],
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
    let above = up(p, y + 300.0);
    let edge = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
        .map(|[a, b]: [f32; 2]| up(p + vec2(a, b) * (HALF + 0.3), y + 2.95));
    for i in 0..4 {
        let [a, b] = [edge[i], edge[(i + 1) % 4]];
        sheet3(s, C(0x2f6fae), &[a, b, up(p, y + 3.75)], above);
        sheet3(s, C(0x2f6fae), &[a, b, up(p, y + 2.93)], up(p, y - 300.0));
    }
}

/// A bed of plastic with a rim on both sides.
fn slide(s: &mut Scene, top: Vec2, foot: Vec2, high: f32) {
    let (a, b) = (up(top, map::ground(top) + high), up(foot, map::ground(foot) + 0.2));
    let side = (foot - top).normalize().perp() * 0.3;
    let side = Vec3::new(side.x, 0.0, side.y);
    let (above, below) = (a + Vec3::Y * 300.0, a - Vec3::Y * 300.0);
    let bed = [a + side, b + side, b - side, a - side];
    sheet3(s, RED, &bed, above);
    sheet3(s, RED, &bed.map(|p| p - Vec3::Y * 0.05), below);
    for way in [-1.0, 1.0] {
        let [p, q] = [a, b].map(|p| p + side * way);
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
                p + side * far,
            );
        }
    }
    // A leg under the lower half.
    let leg = a.lerp(b, 0.6);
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
