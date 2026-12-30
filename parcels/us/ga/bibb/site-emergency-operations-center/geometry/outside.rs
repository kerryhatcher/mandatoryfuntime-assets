//! The walls and roof, the railings and steps, and the yard behind City Hall.

use glam::{Vec2, Vec3};

use super::*;
use crate::city::world::masonry::{Face, Front};

/// The metal shelter in the yard.
pub const SHELTER: [f32; 4] = [14.3, 5.9, 18.2, 18.5];
pub const SHELTER_TOP: f32 = 12.3;
/// The height of the shelter's eaves. Its roof falls from the wall towards the yard.
const EAVES: f32 = 11.65;
/// The closet at its north end goes this far, and its other end has a wall this thick.
const CLOSET: f32 = 8.1;
const END: f32 = 0.12;
/// The lines between the parking stalls: where the first is, how far apart they are, and how many.
const STALLS: (f32, f32, usize) = (3.5, 3.07, 10);
/// The steps up from the walk: from the foot to the top, and the landing's far side.
const STEPS: [f32; 3] = [4.6, 2.4, 1.4];
const STEPS_OUT: f32 = -1.35;
/// Where the cars drive in from the street.
const DRIVE: f32 = 28.6;
/// The walk from the plaza to the steps.
const WALK: f32 = 11.55;
/// The slim mast by the door, and its top.
const MAST: [f32; 2] = [13.7, 3.15];
const MAST_TOP: f32 = 21.0;
/// Parked cars: on the roof, and by the sign in the yard.
const CARS: [([f32; 2], f32); 3] = [([10.6, 8.1], ROOF), ([10.6, 23.45], ROOF), ([4.2, -3.6], f32::MIN)];

pub fn build(m: &mut Model) {
    let rect = |r: [f32; 4]| FRAME.rect(r);
    let at = |u: f32, v: f32| FRAME.at(u, v);
    let wall = Mat::Putty;
    // The outer walls. The entrance is in a square notch at the Poplar Street and City Hall corner: a porch under the roof,
    // whose door faces City Hall. At the far end is the emergency exit.
    let half = 0.175;
    let top = ROOF - 0.35;
    m.wall(wall, at(half, 0.0), at(half, LONG), 0.35, FOOT, top, &[]);
    m.wall(
        wall,
        at(0.0, LONG - half),
        at(DEEP, LONG - half),
        0.35,
        FOOT,
        top,
        &[[inside::EXIT[0], inside::EXIT[1], FLOOR - 0.02, FLOOR + 2.15]],
    );
    m.wall(
        wall,
        at(DEEP - half, NOTCH_V),
        at(DEEP - half, LONG),
        0.35,
        FOOT,
        top,
        &[],
    );
    m.wall(wall, at(0.0, half), at(CORNER_U, half), 0.35, FOOT, top, &[]);
    // The front of the porch, the wall of the door behind it, and the side of the notch.
    m.wall(
        wall,
        at(CORNER_U - half, 0.0),
        at(CORNER_U - half, NOTCH_V),
        0.35,
        FOOT,
        top,
        &[[0.45, NOTCH_V, FLOOR - 0.02, FLOOR + 2.55]],
    );
    m.wall(
        wall,
        at(NOTCH_U, 0.0),
        at(NOTCH_U, NOTCH_V + 0.15),
        0.3,
        FOOT,
        top,
        &[[inside::DOOR[0], inside::DOOR[1], FLOOR - 0.02, FLOOR + 2.15]],
    );
    m.wall(
        wall,
        at(NOTCH_U - 0.15, NOTCH_V),
        at(DEEP, NOTCH_V),
        0.3,
        FOOT,
        top,
        &[],
    );
    // The roof is a thick slab. Its edge shows as a band of bare concrete.
    m.floor(FRAME.outline(&DECK), ROOF, 0.35, Mat::Concrete, Mat::Putty);
    let edge = FRAME.outline(&DECK);
    m.course(Mat::Concrete, &edge, 0.04, 0.2, ROOF - 0.36, ROOF);
    m.floor(edge, FLOOR, 0.3, Mat::Concrete, Mat::Concrete);
    for part in [&FORECOURT[..], &CORNER[..]] {
        m.floor(FRAME.outline(part), YARD_AT_DOOR, 0.3, Mat::Concrete, Mat::Concrete);
    }
    m.floor(rect(CORNER_END), YARD_AT_DOOR, 0.3, Mat::Concrete, Mat::Concrete);
    m.ramp(
        at((YARD[0] + YARD[2]) / 2.0, YARD[1]),
        at((YARD[0] + YARD[2]) / 2.0, YARD[3]),
        YARD[2] - YARD[0],
        YARD_LEVELS.0,
        YARD_LEVELS.1,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );

    // A curb and a railing round the roof, with gaps for cars and for the steps.
    m.solid(Mat::Concrete, rect([0.0, 0.0, 0.3, DRIVE]), ROOF, ROOF + 0.2);
    m.solid(Mat::Concrete, rect([0.2, LONG - 0.25, 8.2, LONG]), ROOF, ROOF + 0.35);
    rail(m, at(0.15, 0.1), at(0.15, DRIVE), ROOF);
    rail(m, at(0.15, 0.1), at(STEPS[2], 0.1), ROOF);
    rail(m, at(STEPS[1], 0.1), at(CORNER_U - 0.1, 0.1), ROOF);
    rail(m, at(CORNER_U - 0.1, 0.1), at(CORNER_U - 0.1, NOTCH_V + 0.1), ROOF);
    rail(
        m,
        at(CORNER_U - 0.1, NOTCH_V + 0.1),
        at(DEEP - 0.1, NOTCH_V + 0.1),
        ROOF,
    );
    rail(m, at(DEEP - 0.1, NOTCH_V + 0.1), at(DEEP - 0.1, LONG - 0.1), ROOF);
    rail(m, at(DEEP - 0.1, LONG - 0.1), at(0.4, LONG - 0.1), ROOF);

    // The iron steps along the end wall, up from the walk.
    let middle = STEPS_OUT / 2.0;
    m.floor(
        rect([STEPS[2], STEPS_OUT, STEPS[1], 0.0]),
        ROOF,
        0.1,
        Mat::Metal,
        Mat::Metal,
    );
    m.ramp(
        at(STEPS[0], middle),
        at(STEPS[1], middle),
        -STEPS_OUT,
        WALK,
        ROOF,
        0.05,
        Mat::Metal,
        Mat::Metal,
    );
    for i in 0..8 {
        let u = STEPS[0] - (i as f32 + 0.5) * (STEPS[0] - STEPS[1]) / 8.0;
        let y = WALK + (i + 1) as f32 * (ROOF - WALK) / 8.0;
        m.show(
            Mat::PaintGrey,
            rect([u - 0.15, STEPS_OUT + 0.05, u + 0.15, -0.05]),
            y - 0.05,
            y,
        );
    }
    rail(m, at(STEPS[2], STEPS_OUT + 0.05), at(STEPS[1], STEPS_OUT + 0.05), ROOF);
    rail(m, at(STEPS[2] + 0.05, STEPS_OUT + 0.05), at(STEPS[2] + 0.05, 0.0), ROOF);
    // The rail comes down with the steps. Many short pieces pass for one that slopes.
    let pieces = 32;
    let (step, drop) = ((STEPS[0] - STEPS[1]) / pieces as f32, (ROOF - WALK) / pieces as f32);
    for i in 0..pieces {
        let (u, y) = (STEPS[1] + i as f32 * step, ROOF - i as f32 * drop);
        for high in [0.5, 1.02] {
            m.solid(
                Mat::Metal,
                rect([u, STEPS_OUT + 0.03, u + step, STEPS_OUT + 0.08]),
                y + high - 0.04 - drop,
                y + high,
            );
        }
        if i % 10 == 9 {
            m.show(
                Mat::Metal,
                rect([u, STEPS_OUT + 0.03, u + 0.05, STEPS_OUT + 0.08]),
                y - 0.2,
                y + 1.0,
            );
        }
    }
    // The walk to them, above the yard, with a wall and a wire fence at its edge.
    m.floor(rect([3.4, -6.2, 5.4, 0.0]), WALK, 0.3, Mat::Concrete, Mat::Concrete);
    m.solid(Mat::Putty, rect([5.3, -6.2, 5.55, 0.0]), FOOT, WALK + 0.2);
    fence(m, at(5.42, -6.1), at(5.42, 0.0), WALK + 0.2);
    let (a, b) = (Vec2::new(-217.4, 374.9), Vec2::new(-211.4, 375.2));
    m.solid(Mat::Putty, Model::band(a, b, 0.25), FOOT, WALK + 0.1);
    fence(m, a, b, WALK + 0.1);

    // The shelter: a closet at one end, a wall at the other, a black post between them, and a sloping metal roof.
    let [u0, v0, u1, v1] = SHELTER;
    let pieces = 13;
    for i in 0..pieces {
        let [a, b] = [i, i + 1].map(|i| u0 + (u1 - 0.1 - u0) * i as f32 / pieces as f32);
        for [from, to] in [[v0, CLOSET], [v1 - END, v1]] {
            m.solid(Mat::Putty, rect([a, from, b, to]), FOOT, roof_over(b) - 0.09);
        }
    }
    m.solid(Mat::Metal, rect([17.95, 13.75, 18.05, 13.85]), FOOT, EAVES - 0.05);
    m.show(
        Mat::Metal,
        rect([17.95, CLOSET, 18.05, v1 - END]),
        EAVES - 0.14,
        EAVES - 0.05,
    );
    m.solid(Mat::Pine, rect([18.3, 18.2, 18.42, 18.32]), FOOT, 10.75);
    // The work cart kept in it.
    let y = 9.24;
    for (mat, plan, low, high) in [
        (Mat::Charcoal, [15.6, 8.6, 16.9, 11.1], 0.3, 0.5),
        (Mat::Charcoal, [15.65, 10.0, 16.85, 11.1], 0.62, 0.9),
        (Mat::WhitePaint, [15.65, 8.6, 16.85, 9.1], 0.5, 0.95),
        (Mat::Charcoal, [15.75, 9.6, 16.75, 9.9], 0.5, 0.85),
        (Mat::Charcoal, [15.6, 8.8, 16.9, 10.0], 1.78, 1.84),
    ] {
        m.solid(mat, rect(plan), y + low, y + high);
    }
    for u in [15.62, 16.84] {
        for v in [8.85, 9.92] {
            m.show(Mat::Charcoal, rect([u, v, u + 0.05, v + 0.05]), y + 0.5, y + 1.78);
        }
        for v in [8.75, 10.45] {
            m.show(Mat::Metal, rect([u - 0.06, v, u + 0.1, v + 0.45]), y, y + 0.45);
        }
    }
    way_out(m);
    yard_side(m);
    // The mast stands on three legs.
    let [u, v] = MAST;
    m.solid(Mat::Steel, rect([u - 0.2, v - 0.2, u + 0.2, v + 0.2]), FLOOR, MAST_TOP);
    // A bench and a bin on the plaza, by the lattice.
    let bench = at(1.9, -2.6);
    let ground = map::ground(bench);
    m.solid(Mat::Metal, rect([0.9, -2.9, 2.9, -2.4]), ground + 0.4, ground + 0.46);
    m.solid(Mat::Metal, rect([0.9, -2.45, 2.9, -2.4]), ground + 0.46, ground + 0.9);
    for u in [0.95, 2.8] {
        m.solid(Mat::Metal, rect([u, -2.9, u + 0.06, -2.4]), ground - 0.1, ground + 0.62);
    }
    let bin = at(-0.7, -0.6);
    m.solid(
        Mat::Bark,
        rect([-1.0, -0.9, -0.4, -0.3]),
        map::ground(bin) - 0.1,
        map::ground(bin) + 1.05,
    );
    for (p, y) in cars() {
        m.solid(
            Mat::Charcoal,
            Model::band(p - FRAME.u * 2.1, p + FRAME.u * 2.1, 1.6),
            y + 0.4,
            y + 0.8,
        );
    }
}

/// The covered way out beyond the far end, the ladder well beside it, and the generator and air conditioners on its roof.
/// From the owner's words and two Street View pictures.
fn way_out(m: &mut Model) {
    let rect = |r: [f32; 4]| FRAME.rect(r);
    let at = |u: f32, v: f32| FRAME.at(u, v);
    let (wall, end) = (Mat::Putty, ESCAPE[3]);
    let [u0, v0, u1, _] = ESCAPE;
    m.floor(rect(ESCAPE), FLOOR, 0.3, Mat::Concrete, Mat::Concrete);
    // The top of the walls stands about a metre above the drive.
    let lip = map::ground(at(7.0, end + 1.2)) + 1.0;
    m.wall(
        wall,
        at(2.6, end + 0.12),
        at(u1 + 0.25, end + 0.12),
        0.25,
        FOOT,
        lip,
        &[],
    );
    m.wall(
        wall,
        at(u0 - 0.12, v0),
        at(u0 - 0.12, end),
        0.25,
        FOOT,
        ROOF - 0.35,
        &[],
    );
    m.wall(wall, at(u1 + 0.12, v0), at(u1 + 0.12, end), 0.25, FOOT, lip, &[]);
    // The roof over the way out carries the machines. The well beside it is open.
    m.floor(rect([2.6, v0, WELL, end]), ROOF, 0.35, Mat::Concrete, Mat::Putty);
    // The gate and fence of wire at the well.
    fence(m, at(WELL, end + 0.12), at(u1 + 0.12, end + 0.12), lip);
    fence(m, at(u1 + 0.12, v0), at(u1 + 0.12, end + 0.12), lip);
    // The metal ladder up.
    for v in [35.1, 35.75] {
        m.solid(Mat::Metal, rect([u1 - 0.14, v, u1 - 0.08, v + 0.06]), FLOOR, lip + 0.6);
    }
    for i in 1..((lip - FLOOR) / 0.3) as usize {
        let y = FLOOR + i as f32 * 0.3;
        m.show(Mat::Metal, rect([u1 - 0.13, 35.16, u1 - 0.09, 35.75]), y, y + 0.03);
    }
    // The generator, black with a yellow band and its muffler on top, and two grey air conditioners.
    m.solid(Mat::Charcoal, rect([6.6, 34.6, 9.3, 36.2]), ROOF, ROOF + 1.9);
    m.show(Mat::Yellow, rect([6.59, 34.59, 9.31, 36.21]), ROOF + 1.15, ROOF + 1.4);
    m.show(Mat::Bark, rect([7.4, 35.0, 8.6, 35.5]), ROOF + 1.9, ROOF + 2.35);
    for (u, wide) in [(3.0, 1.4), (4.7, 1.4)] {
        m.solid(Mat::PaintGrey, rect([u, 34.7, u + wide, 36.1]), ROOF, ROOF + 1.7);
    }
    for (a, b) in [
        (at(2.7, v0), at(2.7, end - 0.05)),
        (at(2.7, end - 0.05), at(WELL - 0.05, end - 0.05)),
        (at(WELL - 0.05, end - 0.05), at(WELL - 0.05, v0)),
    ] {
        // The rail stands just outside the wire, so that their posts are not in one place.
        let out = -(b - a).normalize_or_zero().perp() * 0.09;
        fence(m, a, b, ROOF);
        rail(m, a + out, b + out, ROOF);
    }
}

/// What stands along the City Hall side towards the far end: the vent of the mechanical room, a tall steel frame, a concrete
/// pad with a manhole, and two outdoor units.
fn yard_side(m: &mut Model) {
    let rect = |r: [f32; 4]| FRAME.rect(r);
    let ground = |v: f32| map::ground(FRAME.at(DEEP + 0.6, v));
    let y = ground(30.0);
    m.solid(Mat::PaintGrey, rect([DEEP, 29.0, DEEP + 0.04, 31.2]), y + 1.1, y + 2.6);
    for i in 0..12 {
        let low = y + 1.15 + i as f32 * 0.12;
        m.show(
            Mat::WhitePaint,
            rect([DEEP + 0.04, 29.05, DEEP + 0.09, 31.15]),
            low,
            low + 0.05,
        );
    }
    for v in [25.6, 27.2] {
        m.solid(
            Mat::Metal,
            rect([DEEP + 0.25, v, DEEP + 0.37, v + 0.12]),
            ground(v) - 0.1,
            ROOF + 2.6,
        );
    }
    for y in [ROOF - 1.6, ROOF + 2.5] {
        m.show(Mat::Metal, rect([DEEP + 0.28, 25.6, DEEP + 0.34, 27.32]), y, y + 0.08);
    }
    let y = ground(26.0);
    m.solid(
        Mat::Concrete,
        rect([DEEP + 0.02, 24.8, DEEP + 1.3, 27.0]),
        y - 0.3,
        y + 0.45,
    );
    m.show(
        Mat::Bark,
        rect([DEEP + 0.4, 25.9, DEEP + 0.95, 26.45]),
        y + 0.45,
        y + 0.46,
    );
    for v in [23.6, 20.4] {
        let y = ground(v);
        m.solid(
            Mat::WhitePaint,
            rect([DEEP + 0.05, v - 0.45, DEEP + 0.45, v + 0.45]),
            y - 0.2,
            y + 0.75,
        );
    }
}

/// The height of the shelter's roof.
fn roof_over(u: f32) -> f32 {
    SHELTER_TOP - (SHELTER_TOP - EAVES) * (u - SHELTER[0]) / (SHELTER[2] - SHELTER[0])
}

/// Where each parked car is, and the height of what it stands on.
fn cars() -> impl Iterator<Item = (Vec2, f32)> {
    CARS.into_iter().map(|([u, v], y)| {
        // The one in the yard stands in front of the sign, beyond the fence.
        let p = if y == f32::MIN {
            Vec2::new(-213.6, 380.6)
        } else {
            FRAME.at(u, v)
        };
        (p, if y == f32::MIN { map::ground(p) } else { y })
    })
}

/// A black pipe railing with a rail at the top and one in the middle.
fn rail(m: &mut Model, a: Vec2, b: Vec2, y: f32) {
    m.solid(Mat::Metal, Model::band(a, b, 0.05), y + 1.0, y + 1.05);
    m.solid(Mat::Metal, Model::band(a, b, 0.04), y + 0.52, y + 0.56);
    posts(m, a, b, y, 1.0, 2.2);
}

/// Wire mesh between posts, too fine to draw each wire.
fn fence(m: &mut Model, a: Vec2, b: Vec2, y: f32) {
    m.solid(Mat::Metal, Model::band(a, b, 0.04), y + 1.15, y + 1.19);
    for i in 1..9 {
        m.solid(
            Mat::PaintGrey,
            Model::band(a, b, 0.012),
            y + i as f32 * 0.13,
            y + i as f32 * 0.13 + 0.012,
        );
    }
    posts(m, a, b, y, 1.15, 1.9);
}

fn posts(m: &mut Model, a: Vec2, b: Vec2, y: f32, tall: f32, every: f32) {
    let count = (a.distance(b) / every).ceil().max(1.0) as usize;
    let along = (b - a).normalize_or_zero() * 0.03;
    for i in 0..=count {
        let p = a.lerp(b, i as f32 / count as f32);
        m.show(Mat::Metal, Model::band(p - along, p + along, 0.06), y, y + tall);
    }
}

pub fn draw(s: &mut Scene) {
    // The stalls.
    let (first, every, count) = STALLS;
    for i in 0..count {
        let p = FRAME.at(10.6, first + i as f32 * every);
        s.mat(Mat::WhitePaint).block(
            Vec3::new(p.x, ROOF + 0.006, p.y),
            Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
            Vec3::new(3.6, 0.012, 0.1),
        );
    }
    for (p, y) in cars() {
        s.car_on(Vec3::new(p.x, y, p.y), Vec3::Y, 55.8);
    }
    // The long red sign under the railing, on the wall that faces Poplar Street.
    let end = Front::at_v(&FRAME, 0.0, false);
    s.on_front(Mat::RedCloth, end, 7.9, (ROOF - 0.75, ROOF - 0.2), 5.6, 0.05, 0.08);
    s.letters(
        Mat::WhitePaint,
        "EMERGENCY OPERATING CENTER",
        end.face.at(end.aside(7.9), ROOF - 0.475, 0.135),
        end.face.right,
        end.face.out,
        0.034,
    );
    // White lattice with vines, by the steps.
    for i in 0..=14 {
        let u = 0.4 + i as f32 * 0.07;
        s.on_front(Mat::WhitePaint, end, u, (WALK - 0.1, ROOF - 0.45), 0.02, 0.05, 0.02);
    }
    for i in 0..=9 {
        let y = WALK - 0.1 + i as f32 * 0.115;
        s.on_front(Mat::WhitePaint, end, 0.9, (y, y + 0.02), 1.0, 0.05, 0.02);
    }
    for (u, tall) in [(0.55, 0.9), (0.95, 0.7), (1.25, 1.0)] {
        for k in 0..6 {
            let p = end.face.at(
                end.aside(u) + (k % 2) as f32 * 0.09,
                WALK - 0.05 + tall * k as f32 / 6.0,
                0.12,
            );
            s.mat(Mat::OrangeLeaf).tuft(p, Vec3::new(0.1, 0.1, 0.06));
        }
    }
    // The signs by the door.
    let door = Front::at_v(&FRAME, 0.0, false);
    let sign = 12.2;
    s.on_front(Mat::RedCloth, door, sign, (FLOOR + 1.55, FLOOR + 2.85), 0.95, 0.0, 0.03);
    s.on_front(
        Mat::WhitePaint,
        door,
        sign,
        (FLOOR + 1.59, FLOOR + 2.81),
        0.87,
        0.03,
        0.005,
    );
    let lines = [
        ("MACON-BIBB", 2.68),
        ("EMERGENCY", 2.53),
        ("MANAGEMENT", 2.4),
        ("AGENCY", 2.27),
        ("EMERGENCY", 1.95),
        ("OPERATIONS", 1.82),
        ("CENTER", 1.69),
    ];
    for (text, y) in lines {
        s.letters(
            Mat::BlueCloth,
            text,
            door.face.at(door.aside(sign), FLOOR + y, 0.045),
            door.face.right,
            door.face.out,
            0.0125,
        );
    }
    s.on_front(Mat::Coral, door, sign, (FLOOR + 2.06, FLOOR + 2.18), 0.12, 0.035, 0.004);
    s.on_front(
        Mat::WhitePaint,
        door,
        sign,
        (FLOOR + 0.95, FLOOR + 1.5),
        0.45,
        0.0,
        0.02,
    );
    s.letters(
        Mat::RedCloth,
        "STORM",
        door.face.at(door.aside(sign), FLOOR + 1.38, 0.03),
        door.face.right,
        door.face.out,
        0.0125,
    );
    s.letters(
        Mat::RedCloth,
        "READY",
        door.face.at(door.aside(sign), FLOOR + 1.25, 0.03),
        door.face.right,
        door.face.out,
        0.0125,
    );
    // A dark notice case beside the door, and a lamp over it.
    let back = Front::at_u(&FRAME, NOTCH_U + 0.15, true);
    s.on_front(Mat::Charcoal, back, 0.95, (FLOOR + 1.0, FLOOR + 1.95), 0.6, 0.0, 0.05);
    s.on_front(Mat::SignGlow, back, 2.28, (FLOOR + 2.4, FLOOR + 2.5), 0.3, 0.0, 0.14);

    // The mast: three legs, laced.
    let [u, v] = MAST;
    let foot = FRAME.at(u, v);
    let leg = |k: usize| foot + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 3.0) * 0.19;
    let high = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    for k in 0..3 {
        s.shaft(Mat::Steel, leg(k), (FLOOR, MAST_TOP), (0.025, 0.025));
        for i in 0..((MAST_TOP - FLOOR) / 0.4) as usize {
            let y = FLOOR + i as f32 * 0.4;
            let (a, b) = (high(leg(k), y), high(leg((k + 1) % 3), y + 0.4));
            let along = (b - a).normalize();
            let side = along.cross(Vec3::Y).normalize();
            s.mat(Mat::Steel).tilted_block(
                (a + b) / 2.0,
                along,
                side.cross(along),
                Vec3::new(a.distance(b), 0.015, 0.015),
            );
        }
    }
    // The antenna on it, as the aerial shows: a boom with three long arms.
    let boom = FRAME.v;
    let arm = Vec2::new(1.0, 0.05).normalize();
    let level = |p: Vec2| Vec3::new(p.x, 0.0, p.y);
    s.mat(Mat::Steel)
        .block(high(foot, MAST_TOP), level(boom), Vec3::new(4.4, 0.06, 0.06));
    for k in [-2.1, 0.0, 2.1] {
        s.mat(Mat::Steel)
            .block(high(foot + boom * k, MAST_TOP), level(arm), Vec3::new(3.6, 0.03, 0.03));
    }
    // The shelter's roof with its ribs, the closet's door and the sign on the post.
    let [a, from, b, to] = SHELTER;
    let slope = |v: f32| {
        let (p, q) = (FRAME.at(a, v), FRAME.at(b + 0.12, v));
        let (p, q) = (high(p, SHELTER_TOP - 0.04), high(q, roof_over(b + 0.12) - 0.04));
        let along = (q - p).normalize();
        (
            (p + q) / 2.0,
            along,
            (Vec3::Y - along * along.y).normalize(),
            p.distance(q),
        )
    };
    let (middle, along, up, long) = slope((from + to) / 2.0);
    s.mat(Mat::PaleBlue)
        .tilted_block(middle, along, up, Vec3::new(long, 0.08, to - from + 0.2));
    let front = Front::at_u(&FRAME, b - 0.1, true);
    s.on_front(Mat::Buff, front, 6.8, (FLOOR + 0.05, FLOOR + 2.05), 0.8, 0.0, 0.03);
    let post = Front::at_u(&FRAME, 18.05, true);
    s.on_front(Mat::WhitePaint, post, 13.8, (EAVES - 0.6, EAVES - 0.2), 0.46, 0.0, 0.02);
    for (text, y) in [("BLOCK", EAVES - 0.33), ("SHED", EAVES - 0.48)] {
        s.letters(
            Mat::Charcoal,
            text,
            post.face.at(post.aside(13.8), y, 0.03),
            post.face.right,
            post.face.out,
            0.0125,
        );
    }
    for i in 0..42 {
        let (middle, along, up, long) = slope(from + (i as f32 + 0.5) * (to - from) / 42.0);
        s.mat(Mat::PaleBlue)
            .tilted_block(middle + up * 0.055, along, up, Vec3::new(long, 0.05, 0.05));
    }
    // The wall along the street is in panels, with a joint between each.
    let street = Face::between(FRAME.at(0.0, 0.0), FRAME.at(0.0, LONG), 0.0);
    for i in 1..11 {
        s.on_face(
            Mat::PaintGrey,
            street,
            i as f32 * LONG / 11.0 - LONG / 2.0,
            (FOOT, ROOF - 0.35),
            0.03,
            0.0,
            0.01,
        );
    }
}
