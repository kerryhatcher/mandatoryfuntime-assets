//! Everything round the grandstand: the diamond, the outfield and its fence, the light masts, the scoreboard, and the two
//! pavilions of 2018 along the foul lines. Places are on the map, from the county's aerial photo of 2025, and heights
//! are from the lidar.

use std::f32::consts::TAU;

use glam::{IVec2, Vec2};

use super::{
    shapes::{GROUND, Site, disc, up},
    stand,
};
use crate::{
    batch::contains,
    city::{
        Mat, Scene,
        world::kit::{Frame, Model, wound},
    },
    map,
};

/// The point of home plate, and the ways to first and third base.
pub const HOME: Vec2 = Vec2::new(1607.5, -19.0);
const TO_FIRST: Vec2 = Vec2::new(0.303, 0.953);
const TO_THIRD: Vec2 = Vec2::new(0.953, -0.303);
/// From one base to the next, and from home to the pitcher's plate.
const BASES: f32 = 27.43;
const PITCH: f32 = 18.44;

/// A place on the field: how far along the first and third base lines.
pub fn on_field(first: f32, third: f32) -> Vec2 {
    HOME + TO_FIRST * first + TO_THIRD * third
}

/// The outfield fence, from the left field corner to the right.
pub const FENCE: [[f32; 2]; 18] = [
    [1703.0, -52.0],
    [1707.0, -43.8],
    [1710.6, -33.5],
    [1713.8, -22.7],
    [1715.8, -11.4],
    [1718.0, 0.5],
    [1719.4, 13.0],
    [1719.2, 26.1],
    [1715.3, 38.3],
    [1706.4, 47.7],
    [1695.7, 55.0],
    [1685.5, 61.8],
    [1673.9, 66.0],
    [1663.4, 70.4],
    [1650.0, 74.4],
    [1640.0, 77.6],
    [1634.0, 79.2],
    [1626.0, 72.0],
];
/// How far the fence stands above the ground.
const FENCE_HIGH: f32 = 2.9;

/// The open pavilion on the first base side.
const FIRST: Frame = Frame {
    origin: Vec2::new(1586.0, 21.1),
    u: Vec2::new(0.533, 0.846),
    v: Vec2::new(0.846, -0.533),
};
const FIRST_LONG: f32 = 30.4;
/// The block on the third base side: `u` runs out along the line, and `v` towards the road.
const THIRD: Frame = Frame {
    origin: Vec2::new(1626.6, -51.3),
    u: Vec2::new(0.987, 0.160),
    v: Vec2::new(0.160, -0.987),
};
/// Where its white room ends, and its open shed.
const ROOM: f32 = 15.6;
const SHED: f32 = 38.6;

/// The light masts: the middle of the lamps, and their top.
const MASTS: [(Vec2, f32); 6] = [
    (Vec2::new(1722.1, 11.8), 25.6),
    (Vec2::new(1713.5, -30.3), 25.8),
    (Vec2::new(1661.6, -56.9), 27.9),
    (Vec2::new(1659.6, 74.2), 24.8),
    (Vec2::new(1605.2, 45.9), 26.9),
    (Vec2::new(1699.7, 55.8), 25.3),
];

/// The gravel yards with tables, beyond each pavilion.
const LEFT_YARD: [[f32; 2]; 4] = [[1666.0, -59.0], [1702.5, -51.8], [1701.0, -49.6], [1660.5, -37.8]];
const RIGHT_YARD: [[f32; 2]; 5] = [
    [1617.6, 41.8],
    [1605.2, 50.0],
    [1617.0, 61.5],
    [1625.0, 68.5],
    [1630.5, 62.2],
];

/// The open shed with a green roof in the right field yard. It is on the aerial of 2025, but not yet in the lidar.
const SHELTER: Frame = Frame {
    origin: Vec2::new(1604.6, 51.4),
    u: Vec2::new(0.777, 0.629),
    v: Vec2::new(0.629, -0.777),
};
const SHELTER_SIZE: [f32; 2] = [13.6, 3.6];

/// The outlines and heights of the two pavilions.
pub fn pavilions() -> [(Vec<[f32; 2]>, f32); 2] {
    [
        (FIRST.rect([0.0, 0.0, FIRST_LONG, 12.0]), 5.45),
        (THIRD.rect([0.0, 0.0, SHED, 12.2]), 5.0),
    ]
}

pub fn build(m: &mut Site) {
    fence(m);
    scoreboard(m);
    for (at, top) in MASTS {
        mast(m, at, top);
    }
    first_pavilion(m);
    third_pavilion(m);
    low_walls(m);
    shelter(m);
    let shelter = SHELTER.rect([-1.5, -1.5, SHELTER_SIZE[0] + 1.5, SHELTER_SIZE[1] + 1.5]);
    for (yard, step) in [(&LEFT_YARD[..], 5.2), (&RIGHT_YARD[..], 5.0)] {
        let low = yard.iter().fold(Vec2::MAX, |low, &p| low.min(p.into()));
        for i in 0..100 {
            let p = low + Vec2::new((i % 10) as f32 + 0.5, (i / 10) as f32 + 0.5) * step;
            let clear = (0..8).all(|k| contains(yard, p + Vec2::from_angle(k as f32 * TAU / 8.0) * 1.7));
            if clear && !contains(&shelter, p) {
                table(m, p, TO_THIRD);
            }
        }
    }
    // The field is lit from the towers and the masts.
    for (first, third, y) in [
        (6.0, 34.0, 19.0),
        (34.0, 6.0, 19.0),
        (20.0, 20.0, 22.0),
        (30.0, 75.0, 22.0),
        (75.0, 30.0, 22.0),
        (62.0, 62.0, 22.0),
    ] {
        m.light(on_field(first, third), y, 14_000_000.0, 80.0);
    }
    for (first, third) in [(BASES, 0.0), (BASES, BASES), (0.0, BASES)] {
        let at = on_field(first, third);
        m.show(Mat::Trim, bag(at), lie(at) - 0.05, lie(at) + 0.12);
    }
}

/// How the ground lies at a place, above the ballpark's own zero.
fn lie(p: Vec2) -> f32 {
    map::ground(p) - GROUND
}

fn bag(p: Vec2) -> Vec<[f32; 2]> {
    Model::band(p - TO_FIRST * 0.2, p + TO_FIRST * 0.2, 0.4)
}

/// A steel picnic table with two benches.
pub fn table(m: &mut Site, p: Vec2, along: Vec2) {
    let side = along.perp();
    let y = lie(p);
    m.solid(
        Mat::TowerWall,
        Model::band(p - along * 0.9, p + along * 0.9, 0.75),
        y + 0.7,
        y + 0.76,
    );
    m.show(
        Mat::Metal,
        Model::band(p - along * 0.7, p + along * 0.7, 0.1),
        y,
        y + 0.7,
    );
    for k in [-1.0, 1.0] {
        let q = p + side * 0.75 * k;
        m.solid(
            Mat::TowerWall,
            Model::band(q - along * 0.9, q + along * 0.9, 0.28),
            y + 0.4,
            y + 0.45,
        );
        m.show(
            Mat::Metal,
            Model::band(q - along * 0.7, q + along * 0.7, 0.06),
            y,
            y + 0.4,
        );
    }
}

/// The outfield fence: dark green to the field with a yellow top, and white behind.
fn fence(m: &mut Site) {
    for pair in FENCE.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let base = lie((a + b) / 2.0);
        let out = (b - a).normalize().perp() * if (b - a).perp_dot(HOME - a) > 0.0 { -1.0 } else { 1.0 };
        m.solid(Mat::Ivy, Model::band(a, b, 0.12), base - 0.6, base + FENCE_HIGH);
        m.show(
            Mat::Trim,
            Model::band(a + out * 0.1, b + out * 0.1, 0.08),
            base - 0.6,
            base + FENCE_HIGH - 0.02,
        );
        m.show(
            Mat::Yellow,
            Model::band(a, b, 0.22),
            base + FENCE_HIGH,
            base + FENCE_HIGH + 0.12,
        );
        let count = (a.distance(b) / 2.4).ceil() as i32;
        for i in 0..count {
            let p = a.lerp(b, i as f32 / count as f32) + out * 0.22;
            m.show(Mat::Trim, super::shapes::square(p, 0.14), base - 0.6, base + FENCE_HIGH);
        }
    }
    // The words on the back of it, to the road and the lot behind the outfield.

    for (i, text) in [(6, "HOME OF"), (5, "MACON MOONBATS")] {
        let (a, b) = (Vec2::from(FENCE[i]), Vec2::from(FENCE[i + 1]));
        let out = -(b - a).normalize().perp();
        let out = if out.dot(HOME - a) > 0.0 { -out } else { out };

        m.sign(
            text,
            Mat::Lemon,
            (a + b) / 2.0 + out * 0.32,
            lie((a + b) / 2.0) + 1.5,
            out,
            0.17,
        );
    }
    // The distances.
    for (i, text) in [(1, "335"), (7, "400"), (15, "335")] {
        let (a, b) = (Vec2::from(FENCE[i]), Vec2::from(FENCE[i + 1]));
        let inward = (HOME - (a + b) / 2.0).normalize();
        let facing = (b - a).normalize().perp();
        let facing = if facing.dot(inward) > 0.0 { facing } else { -facing };
        m.sign(
            text,
            Mat::Trim,
            (a + b) / 2.0 + facing * 0.09,
            lie((a + b) / 2.0) + 1.6,
            facing,
            0.14,
        );
    }
}

/// The scoreboard, which is worked by hand, behind the fence in right centre.
fn scoreboard(m: &mut Site) {
    let at = Vec2::new(1686.0, 63.4);
    let facing = (HOME - at).normalize();
    let along = facing.perp();
    let base = lie(at);

    m.solid(
        Mat::Navy,
        Model::band(at - along * 6.0, at + along * 6.0, 0.4),
        base + 2.6,
        base + 6.4,
    );
    let face = at + facing * 0.24;
    for side in [-1.0, 1.0] {
        m.solid(
            Mat::Metal,
            super::shapes::square(at + along * side * 4.5 - facing * 0.4, 0.3),
            base - 0.5,
            base + 6.0,
        );
        m.show(
            Mat::Trim,
            Model::band(face + along * side * 5.9, face + along * side * 4.5, 0.06),
            base + 2.8,
            base + 6.2,
        );
    }
    m.sign("LUTHER WILLIAMS FIELD", Mat::Trim, face, base + 5.95, facing, 0.055);
    // Letters are read with the reader's right hand at `right`.
    let right = Vec2::new(facing.y, -facing.x);

    for (row, text) in [(0, "GUEST"), (1, "MOONBATS")] {
        let y = base + 4.7 - 0.95 * row as f32;

        m.sign(text, Mat::Lemon, face - right * 3.35, y, facing, 0.048);
        for i in 0..10 {
            let p = face + right * (-1.9 + 0.62 * i as f32);
            m.show(
                Mat::Charcoal,
                Model::band(p - right * 0.24, p + right * 0.24, 0.06),
                y - 0.35,
                y + 0.35,
            );
        }
    }
}

/// A tall pole with two rows of lamps that face the middle of the field.
fn mast(m: &mut Site, at: Vec2, top: f32) {
    let facing = (on_field(24.0, 24.0) - at).normalize();
    let along = facing.perp();
    let base = lie(at);
    m.solid(Mat::TowerWall, disc(at, 0.32, 8), base - 0.5, top * 0.5);
    m.show(Mat::TowerWall, disc(at, 0.24, 8), top * 0.5, top);
    for y in [top - 0.35, top - 1.55] {
        m.bar(Mat::TowerWall, up(at - along * 2.5, y), up(at + along * 2.5, y), 0.12);
        for i in 0..6 {
            let p = at + along * (-2.35 + 0.94 * i as f32) + facing * 0.3;
            m.show(
                Mat::Metal,
                Model::band(p - along * 0.25, p + along * 0.25, 0.4),
                y - 0.25,
                y + 0.25,
            );
            let q = p + facing * 0.22;
            m.show(
                Mat::LampPale,
                Model::band(q - along * 0.22, q + along * 0.22, 0.03),
                y - 0.22,
                y + 0.2,
            );
        }
    }
}

/// The pavilion on the first base side: a raised deck, open to the field, with counters to eat at.
fn first_pavilion(m: &mut Site) {
    const DECK: f32 = 1.0;
    let f = FIRST;
    let edge = 15.6;
    m.floor(
        f.rect([0.0, 0.6, FIRST_LONG + 2.6, edge]),
        DECK,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    for (a, b) in [
        ((0.0, 0.6), (FIRST_LONG + 2.6, 0.6)),
        ((0.0, edge), (FIRST_LONG + 2.6, edge)),
        ((0.0, 0.6), (0.0, 3.4)),
        ((0.0, 5.8), (0.0, edge)),
        ((FIRST_LONG + 2.6, 0.6), (FIRST_LONG + 2.6, edge)),
    ] {
        m.solid(
            Mat::Concrete,
            Model::band(f.at(a.0, a.1), f.at(b.0, b.1), 0.2),
            0.0,
            DECK - 0.05,
        );
    }
    m.ramp((f.at(-4.0, 4.6), 0.0), (f.at(0.0, 4.6), DECK), 2.3, Mat::Concrete);
    // The roof falls away from the field.
    let slope = 0.071;
    let high = |v: f32| 4.6 + slope * v;
    m.sheet(
        f.rect([0.0, 0.0, FIRST_LONG, 12.0]),
        f.at(0.0, 0.0),
        high(0.0),
        f.v * slope,
        Mat::Slate,
        Mat::TowerWall,
    );
    for v in [0.05, 11.95] {
        m.beam(
            Mat::Navy,
            up(f.at(0.0, v), high(v) - 0.17),
            up(f.at(FIRST_LONG, v), high(v) - 0.17),
            0.3,
            0.12,
        );
    }
    for i in 0..=5 {
        let s = 0.4 + (FIRST_LONG - 0.8) * i as f32 / 5.0;
        for v in [0.9, 11.2] {
            m.post(Mat::Navy, f.at(s, v), 0.24, DECK, high(v) - 0.2);
        }
        m.beam(
            Mat::Navy,
            up(f.at(s, 0.0), high(0.0) - 0.26),
            up(f.at(s, 12.0), high(12.0) - 0.26),
            0.3,
            0.16,
        );
        if i < 5 {
            m.light(f.at(s + 3.0, 6.0), 4.4, 70_000.0, 10.0);
            // A fan under the roof.
            let hub = up(f.at(s + 3.0, 8.5), high(8.5) - 0.7);
            m.bar(Mat::Trim, hub, hub + glam::Vec3::Y * 0.6, 0.06);
            for k in 0..5 {
                let way = Vec2::from_angle(k as f32 * TAU / 5.0) * 0.7;
                m.beam(Mat::Trim, hub, hub + glam::Vec3::new(way.x, 0.0, way.y), 0.02, 0.13);
            }
        }
    }
    // White stalls along the back, one for each suite.
    m.solid(Mat::Trim, f.rect([5.5, 0.6, FIRST_LONG, 0.75]), DECK, DECK + 1.15);
    m.solid(Mat::Trim, f.rect([5.5, 5.0, FIRST_LONG, 5.15]), DECK, DECK + 1.05);
    for i in 0..=4 {
        let s = 5.5 + 6.2 * i as f32;
        m.solid(Mat::Trim, f.rect([s, 0.75, s + 0.12, 3.6]), DECK, DECK + 1.15);
    }
    // Counters of pierced steel, with stools behind them.
    for (v, lengths) in [(8.2, 4), (12.6, 4), (14.4, 4)] {
        for i in 0..lengths {
            let (s0, s1) = (1.2 + 7.4 * i as f32, 7.2 + 7.4 * i as f32);
            m.solid(Mat::PaintGrey, f.rect([s0, v, s1, v + 0.4]), DECK + 1.0, DECK + 1.06);
            m.show(
                Mat::PaintGrey,
                f.rect([s0, v + 0.38, s1, v + 0.42]),
                DECK + 1.06,
                DECK + 1.22,
            );
            for k in 0..=2 {
                let s = s0 + 0.2 + (s1 - s0 - 0.4) * k as f32 / 2.0;
                m.show(
                    Mat::Metal,
                    f.rect([s - 0.05, v + 0.15, s + 0.05, v + 0.25]),
                    DECK,
                    DECK + 1.0,
                );
            }
            for k in 0..6 {
                let s = s0 + 0.5 + k as f32;
                m.solid(
                    Mat::Metal,
                    f.rect([s - 0.2, v - 0.65, s + 0.2, v - 0.25]),
                    DECK + 0.68,
                    DECK + 0.74,
                );
                m.show(
                    Mat::Metal,
                    f.rect([s - 0.2, v - 0.68, s + 0.2, v - 0.63]),
                    DECK + 0.74,
                    DECK + 1.1,
                );
                for (a, b) in [(-0.17, -0.62), (0.17, -0.62), (-0.17, -0.28), (0.17, -0.28)] {
                    m.bar(
                        Mat::Metal,
                        up(f.at(s + a, v + b), DECK),
                        up(f.at(s + a, v + b), DECK + 0.7),
                        0.03,
                    );
                }
            }
        }
    }
    let gap = FIRST_LONG + 2.5;
    m.rail(
        Mat::Metal,
        (f.at(0.1, edge - 0.1), DECK),
        (f.at(gap, edge - 0.1), DECK),
        1.05,
    );
    m.rail(Mat::Metal, (f.at(gap, 0.7), DECK), (f.at(gap, edge - 0.1), DECK), 1.05);
    m.rail(Mat::Metal, (f.at(0.1, 5.9), DECK), (f.at(0.1, edge - 0.1), DECK), 1.05);
    m.rail(Mat::Metal, (f.at(FIRST_LONG, 0.7), DECK), (f.at(gap, 0.7), DECK), 1.05);
    m.rail(Mat::Metal, (f.at(0.1, 0.7), DECK), (f.at(5.5, 0.7), DECK), 1.05);
    round_tables(m, (f.at(1.5, edge + 1.1), f.at(FIRST_LONG + 1.0, edge + 1.1)), 11);
}

fn shelter(m: &mut Site) {
    let (f, [long, deep]) = (SHELTER, SHELTER_SIZE);
    let (eaves, ridge) = (2.6, 3.3);
    let slope = (ridge - eaves) / (deep / 2.0);
    let base = lie(f.at(long / 2.0, deep / 2.0));
    for (v, way) in [(0.0, 1.0), (deep / 2.0, -1.0)] {
        let low = if way > 0.0 { eaves } else { ridge };
        m.sheet(
            f.rect([0.0, v, long, v + deep / 2.0]),
            f.at(0.0, v),
            base + low,
            f.v * slope * way,
            Mat::Copper,
            Mat::Pine,
        );
    }
    for i in 0..=4 {
        for v in [0.3, deep - 0.3] {
            m.post(
                Mat::Pine,
                f.at(0.3 + (long - 0.6) * i as f32 / 4.0, v),
                0.16,
                base - 0.3,
                base + eaves + 0.05,
            );
        }
    }
}

/// Small round tables for two, in a row next to the field.
fn round_tables(m: &mut Site, (a, b): (Vec2, Vec2), count: usize) {
    for i in 0..count {
        let p = a.lerp(b, i as f32 / (count - 1) as f32);
        let y = lie(p);
        m.solid(Mat::Trim, disc(p, 0.45, 10), y + 0.74, y + 0.79);
        m.show(Mat::Metal, disc(p, 0.05, 6), y, y + 0.74);
    }
}

/// The block on the third base side: a white room that sells food and beer, and an open shed beyond it.
fn third_pavilion(m: &mut Site) {
    let f = THIRD;
    let high = |v: f32| 5.02 - 0.083 * v;
    let (c0, c1, v0, v1) = (0.9, ROOM, 1.1, 11.4);
    for (mat, low, top) in [(Mat::RedBrick, 0.0, 0.7), (Mat::Trim, 0.7, 4.0)] {
        m.solid(mat, f.rect([c0, v0, c1, v1]), low, top);
    }
    m.show(Mat::Trim, f.rect([c0, v0, c1, v0 + 4.0]), 4.0, 4.5);
    for (roof, s0, s1) in [(Mat::Roof, 0.0, ROOM), (Mat::Slate, ROOM, SHED)] {
        m.sheet(
            f.rect([s0, 0.0, s1, 12.2]),
            f.at(s0, 0.0),
            high(0.0),
            f.v * -0.083,
            roof,
            Mat::TowerWall,
        );
    }
    for v in [0.05, 12.15] {
        m.beam(
            Mat::Charcoal,
            up(f.at(0.0, v), high(v) - 0.17),
            up(f.at(SHED, v), high(v) - 0.17),
            0.3,
            0.12,
        );
    }
    // A door and the hatches, to the field and to the shed.
    m.show(Mat::Charcoal, f.rect([12.6, v0 - 0.05, 13.6, v0]), 0.0, 2.1);
    for v in [2.6, 5.4, 8.2] {
        m.show(Mat::LitWindow, f.rect([c1, v, c1 + 0.05, v + 2.0]), 1.1, 2.4);
        m.solid(Mat::Stone, f.rect([c1, v - 0.1, c1 + 0.4, v + 2.1]), 1.0, 1.08);
    }
    m.sign(
        "HISTORIC LUTHER WILLIAMS FIELD",
        Mat::Navy,
        f.at(6.7, v0 - 0.06),
        3.1,
        -f.v,
        0.055,
    );

    m.sign("PATIO", Mat::Navy, f.at(c1 + 0.06, 6.4), 3.1, f.u, 0.09);
    for i in 0..=4 {
        let s = ROOM + 1.0 + (SHED - ROOM - 1.4) * i as f32 / 4.0;
        for v in [0.7, 11.4] {
            m.post(Mat::Charcoal, f.at(s, v), 0.2, 0.0, high(v) - 0.2);
        }
        m.beam(
            Mat::Charcoal,
            up(f.at(s, 0.0), high(0.0) - 0.25),
            up(f.at(s, 12.2), high(12.2) - 0.25),
            0.28,
            0.14,
        );
        if i < 4 {
            m.light(f.at(s + 2.7, 6.0), 4.0, 70_000.0, 10.0);
            for v in [3.6, 8.4] {
                table(m, f.at(s + 2.7, v), f.u);
            }
        }
    }
    // Counters on the paving in front.
    for i in 0..5 {
        let s = 4.0 + 6.0 * i as f32;
        m.solid(Mat::PaintGrey, f.rect([s, -3.4, s + 4.6, -3.0]), 1.0, 1.06);
        for k in [0.3, 4.3] {
            m.show(Mat::Metal, f.rect([s + k - 0.04, -3.24, s + k + 0.04, -3.16]), 0.0, 1.0);
        }
    }
    round_tables(m, (Vec2::new(1629.5, -46.0), Vec2::new(1655.0, -41.1)), 11);
}

/// The low walls between the seats and the field, with a yellow pad on top. A gap at each end of the stand leads in.
fn low_walls(m: &mut Site) {
    let left = [[1629.0, -44.8], [1655.2, -39.8], [1660.3, -37.4], [1702.0, -50.0]];
    let right = [[1600.2, 13.6], [1617.4, 41.0], [1631.0, 62.4]];
    let across = [[1604.8, 50.4], [1617.4, 41.4]];
    for line in [&left[..], &right[..], &across[..]] {
        for pair in line.windows(2) {
            let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
            let base = lie((a + b) / 2.0);
            m.solid(Mat::Ivy, Model::band(a, b, 0.12), base - 0.4, base + 1.05);
            m.show(Mat::Yellow, Model::band(a, b, 0.22), base + 1.05, base + 1.17);
        }
    }
}

/// All the ground inside the fence.
fn lawn() -> Vec<[f32; 2]> {
    let mut all = FENCE.to_vec();
    all.extend([
        [1605.0, 50.5],
        [1618.0, 41.0],
        [1600.0, 12.5],
        [1594.4, 9.4],
        [1587.6, -11.7],
        [1601.5, -38.7],
        [1622.6, -45.3],
        [1628.0, -45.0],
        [1655.2, -39.8],
        [1660.3, -37.4],
    ]);
    all
}

/// The plazas and yards, and what each is covered in.
fn paving() -> Vec<(Mat, Vec<[f32; 2]>)> {
    vec![
        (
            Mat::Concrete,
            vec![
                [1550.0, -14.5],
                [1577.0, -68.0],
                [1617.0, -68.0],
                [1616.2, -65.4],
                [1586.9, -56.1],
                [1565.3, -13.8],
                [1574.5, 15.3],
                [1571.0, 18.0],
                [1559.0, -8.0],
            ],
        ),
        (Mat::Concrete, stand::outline()),
        // From the parking lot to the ticket office.
        (Mat::Concrete, stand::middle().rect([18.0, -21.5, 29.5, -14.0])),
        (
            Mat::Concrete,
            vec![
                [1617.0, -68.0],
                [1666.5, -59.5],
                [1660.5, -37.6],
                [1655.2, -39.8],
                [1628.0, -45.0],
                [1622.6, -45.3],
                [1616.2, -65.4],
            ],
        ),
        (
            Mat::Concrete,
            vec![
                [1571.0, 18.0],
                [1574.5, 15.3],
                [1594.4, 9.4],
                [1600.0, 13.0],
                [1618.0, 41.2],
                [1604.8, 50.0],
                [1598.5, 50.0],
                [1588.0, 34.0],
                [1580.5, 37.5],
            ],
        ),
        (Mat::Cobble, LEFT_YARD.to_vec()),
        (Mat::Cobble, RIGHT_YARD.to_vec()),
    ]
}

/// Paints a surface, whichever way its outline runs.
fn lay(s: &mut Scene, tile: IVec2, mat: Mat, outline: &[[f32; 2]], layer: i32) {
    s.paint_in(tile, mat, &wound(outline.to_vec()), layer);
}

/// The part of the ground in a tile.
pub(in crate::city) fn paint(s: &mut Scene, tile: IVec2) {
    let clay = Mat::OrangeBrick;
    lay(s, tile, Mat::Lawn, &lawn(), 0);
    // The warning track inside the fence, and along the stand.
    for pair in FENCE[..17].windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let (c, d) = (a + (HOME - a).normalize() * 4.0, b + (HOME - b).normalize() * 4.0);
        lay(s, tile, Mat::Dirt, &[a.into(), b.into(), d.into(), c.into()], 1);
    }
    let track: [([f32; 2], [f32; 2]); 9] = [
        ([1631.0, 62.4], [1633.8, 61.0]),
        ([1617.4, 41.0], [1621.0, 39.4]),
        ([1600.2, 13.6], [1603.4, 10.0]),
        ([1594.4, 9.4], [1600.0, 6.0]),
        ([1587.6, -11.7], [1593.4, -13.6]),
        ([1601.5, -38.7], [1604.0, -34.5]),
        ([1622.6, -45.3], [1625.0, -40.5]),
        ([1629.0, -44.8], [1629.5, -40.6]),
        ([1660.3, -37.4], [1658.8, -35.2]),
    ];
    for (i, w) in track.windows(2).enumerate() {
        // Behind home plate the grass comes up to the wall.
        if i != 4 {
            lay(s, tile, clay, &[w[0].0, w[1].0, w[1].1, w[0].1], 1);
        }
    }
    // The clay of the infield: out to an arc round the pitcher's plate.
    let pitcher = on_field(PITCH / 2f32.sqrt(), PITCH / 2f32.sqrt());
    let mut skin: Vec<[f32; 2]> = vec![on_field(-1.0, -1.0).into(), on_field(-1.0, 13.0).into()];
    let (from, to) = (off(pitcher, on_field(-1.0, 38.0)), off(pitcher, on_field(38.0, -1.0)));
    skin.extend(
        (0..=24).map(|i| <[f32; 2]>::from(pitcher + Vec2::from_angle(from + (to - from) * i as f32 / 24.0) * 28.96)),
    );
    skin.push(on_field(13.0, -1.0).into());
    lay(s, tile, clay, &skin, 1);
    // The grass inside the bases, with its corners cut round them.
    let (near, far, cut) = (1.5, 24.6, 3.6);
    let grass = [
        (near, near + cut),
        (near, far - cut),
        (near + cut, far),
        (far - cut, far),
        (far, far - cut),
        (far, near + cut),
        (far - cut, near),
        (near + cut, near),
    ];
    lay(s, tile, Mat::Lawn, &grass.map(|(a, b)| on_field(a, b).into()), 2);
    lay(s, tile, clay, &disc(HOME, 3.96, 28), 3);
    lay(s, tile, clay, &disc(pitcher, 2.75, 24), 3);
    let line = |s: &mut Scene, a: Vec2, b: Vec2, wide: f32| lay(s, tile, Mat::WhitePaint, &Model::band(a, b, wide), 4);
    // The foul lines stop short of the plate, at the batters' boxes.
    line(s, on_field(1.3, 0.0), on_field(101.0, 0.0), 0.12);
    line(s, on_field(0.0, 1.3), on_field(0.0, 101.0), 0.12);
    let ahead = (TO_FIRST + TO_THIRD).normalize();
    let side = ahead.perp();
    for k in [-1.0, 1.0] {
        let (a, b) = (side * k * 0.37, side * k * 1.59);
        let corners = [
            HOME + a - ahead * 0.7,
            HOME + b - ahead * 0.7,
            HOME + b + ahead * 1.13,
            HOME + a + ahead * 1.13,
        ];
        for i in 0..4 {
            line(s, corners[i], corners[(i + 1) % 4], 0.1);
        }
    }
    let plate = [(0.0, 0.0), (0.22, -0.22), (0.43, -0.22), (0.43, 0.22), (0.22, 0.22)];
    lay(
        s,
        tile,
        Mat::WhitePaint,
        &plate.map(|(a, b)| (HOME + ahead * a + side * b).into()),
        5,
    );
    line(s, pitcher - side * 0.3, pitcher + side * 0.3, 0.15);
    for (mat, outline) in paving() {
        lay(s, tile, mat, &outline, if mat == Mat::Cobble { 2 } else { 1 });
    }
}

/// The angle from one place to another.
fn off(from: Vec2, to: Vec2) -> f32 {
    (to - from).to_angle()
}
