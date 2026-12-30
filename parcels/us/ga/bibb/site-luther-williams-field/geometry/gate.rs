//! The way in from the parking lot: the ticket office of 1929 under its iron arch, the steel canopies on both sides, and
//! the iron fence. All of it is in the axes of the stand's middle bay, in front of it, where `v` is below 0.

use glam::Vec3;

use super::{
    shapes::{GROUND, Site, arch, up},
    stand::{middle, tiles},
};
use crate::city::Mat;

/// The front and back of the ticket office.
pub const FRONT: f32 = -15.9;
const REAR: f32 = -11.6;
/// Half the width of its middle part, and of the whole.
const INNER: f32 = 2.35;
const OUTER: f32 = 4.4;
const LOW: f32 = 3.5;
const HIGH: f32 = 5.0;
/// The line of the fence.
const FENCE: f32 = -16.6;
/// The canopies: from where to where along the front, measured.
pub const CANOPIES: [[f32; 2]; 2] = [[0.4, 19.0], [28.5, 45.8]];
/// The small buildings at the far end of each canopy.
pub const ENDS: [[f32; 4]; 2] = [[-5.4, -17.0, 0.4, -10.9], [45.8, -17.2, 51.6, -10.9]];

pub fn ticket_plan() -> Vec<[f32; 2]> {
    let c = middle().tunnel;
    middle().rect([c - OUTER, FRONT, c + OUTER, REAR])
}

pub fn build(m: &mut Site) {
    ticket_office(m);
    iron_arch(m);
    canopies(m);
    fence(m);
}

fn ticket_office(m: &mut Site) {
    let bay = middle();
    let c = bay.tunnel;
    let across = |side: f32, a: f32, b: f32, v0: f32, v1: f32| {
        bay.rect([
            (c + side * a).min(c + side * b),
            v0,
            (c + side * a).max(c + side * b),
            v1,
        ])
    };
    for v in [FRONT + 0.25, REAR - 0.25] {
        m.wall(
            Mat::RedBrick,
            bay.at(c - INNER, v),
            bay.at(c + INNER, v),
            0.5,
            HIGH,
            &arch(INNER, 1.5, 2.75),
        );
        tiles(m, bay, [c - INNER + 0.3, v - 0.3, c + INNER - 0.3, v + 0.3], HIGH);
        m.show(Mat::Trim, bay.rect([c - 0.13, v - 0.31, c + 0.13, v + 0.31]), 4.2, 4.75);
    }
    m.show(
        Mat::Trim,
        bay.rect([c - INNER, FRONT + 0.5, c + INNER, REAR - 0.5]),
        4.6,
        4.75,
    );
    m.light(bay.at(c, (FRONT + REAR) / 2.0), 4.2, 60_000.0, 9.0);
    m.show(Mat::SignGlow, bay.rect([c - 0.2, -13.95, c + 0.2, -13.55]), 4.35, 4.6);
    for side in [-1.0, 1.0] {
        // A booth on each side of the passage, whose wall goes on up to the middle part's roof.
        m.solid(
            Mat::RedBrick,
            across(side, 1.65, OUTER, FRONT + 0.1, REAR - 0.1),
            0.0,
            LOW,
        );
        m.solid(
            Mat::RedBrick,
            across(side, 1.65, INNER, FRONT + 0.1, REAR - 0.1),
            LOW,
            HIGH,
        );
        for (inner, outer, top) in [(1.75, INNER + 0.1, 5.4), (OUTER - 0.5, OUTER + 0.08, 3.9)] {
            for v in [FRONT, REAR] {
                m.solid(Mat::RedBrick, across(side, inner, outer, v - 0.15, v + 0.45), 0.0, top);
                m.show(
                    Mat::Stone,
                    across(side, inner - 0.06, outer + 0.06, v - 0.21, v + 0.51),
                    top,
                    top + 0.14,
                );
                m.show(
                    Mat::Stone,
                    across(side, inner - 0.04, outer + 0.04, v - 0.19, v + 0.49),
                    0.0,
                    0.4,
                );
            }
            m.show(
                Mat::Trim,
                across(side, 1.45, 1.8, FRONT - 0.05, FRONT + 0.55),
                2.6,
                2.78,
            );
        }
        let (a, b) = if side < 0.0 {
            (c - OUTER + 0.5, c - INNER - 0.1)
        } else {
            (c + INNER + 0.1, c + OUTER - 0.5)
        };
        tiles(m, bay, [a, FRONT - 0.05, b, FRONT + 0.4], LOW);
        tiles(m, bay, [a, REAR - 0.4, b, REAR + 0.05], LOW);
        // The ticket window, under a rounded sign.
        let s = (a + b) / 2.0;
        let face = FRONT + 0.1;
        m.show(
            Mat::Trim,
            bay.rect([s - 0.52, face - 0.05, s + 0.52, face + 0.1]),
            1.0,
            2.15,
        );
        m.show(
            Mat::LitWindow,
            bay.rect([s - 0.43, face - 0.08, s + 0.43, face]),
            1.1,
            2.05,
        );
        m.show(Mat::Stone, bay.rect([s - 0.6, face - 0.14, s + 0.6, face]), 0.92, 1.02);
        for i in 0..6 {
            let y = 2.4 + 0.1 * i as f32;
            let half = 0.62 * (1.0 - (i as f32 / 6.4).powi(2)).sqrt();
            m.show(Mat::Trim, bay.rect([s - half, face - 0.06, s + half, face]), y, y + 0.1);
        }
        for (text, y) in [("TICKET", 2.7), ("SALES", 2.52)] {
            m.sign(text, Mat::RedCloth, bay.at(s, face - 0.08), y, -bay.v, 0.02);
        }
        // The side window of each booth in the passage, and its door at the back.
        m.show(Mat::LitWindow, across(side, 1.6, 1.66, -14.6, -13.8), 1.1, 2.05);
        m.show(
            Mat::Trim,
            bay.rect([s - 0.4, REAR - 0.12, s + 0.4, REAR - 0.04]),
            0.0,
            2.1,
        );
        // The iron gates stand open.
        let hinge = bay.at(c + side * 1.42, FRONT + 0.05);
        let leaf = |t: f32| hinge + (bay.v * -1.0 + bay.u * side * 0.25).normalize() * 1.35 * t;
        for i in 0..=8 {
            let t = i as f32 / 8.0;
            m.bar(Mat::Metal, up(leaf(t), 0.08), up(leaf(t), 2.2 - 0.35 * t), 0.035);
        }
        for y in [0.2, 1.1, 1.75] {
            m.bar(Mat::Metal, up(leaf(0.0), y), up(leaf(1.0), y), 0.045);
        }
    }
}

/// The arch of wrought iron with the park's name, from one outer pier to the other.
fn iron_arch(m: &mut Site) {
    let bay = middle();
    let v = FRONT - 0.05;
    let along = Vec3::new(bay.u.x, 0.0, bay.u.y);
    // Seen from the front, north is on the left, so angles run from there.
    let at = |angle: f32, more: f32| {
        up(
            bay.at(bay.tunnel + (4.1 + more) * angle.cos(), v),
            4.05 + (2.45 + more) * angle.sin(),
        )
    };
    let turn = std::f32::consts::PI;
    let steps = 28;
    for i in 0..steps {
        let (a, b) = (turn * i as f32 / steps as f32, turn * (i + 1) as f32 / steps as f32);
        for more in [0.0, 0.5] {
            m.bar(Mat::Metal, at(a, more), at(b, more), 0.06);
        }
    }
    let name = "LUTHER WILLIAMS FIELD";
    let (first, last) = (0.13 * turn, 0.87 * turn);
    for (i, letter) in name.chars().enumerate() {
        let angle = first + (last - first) * i as f32 / (name.len() - 1) as f32;
        let ahead = (at(angle + 0.01, 0.25) - at(angle - 0.01, 0.25)).normalize();
        let above = (at(angle, 0.5) - at(angle, 0.0))
            .reject_from_normalized(ahead)
            .normalize();
        m.glyph(Mat::Metal, letter, at(angle, 0.25), ahead, above, 0.052);
    }
    for side in [-1.0, 1.0] {
        // A lamp on each inner pier, on a stalk through the arch.
        let p = bay.at(bay.tunnel + side * 2.1, v + 0.15);
        m.bar(Mat::Metal, up(p, 5.5), up(p, 7.0), 0.05);
        m.show(Mat::LampPale, super::shapes::square(p, 0.2), 7.0, 7.28);
        m.show(Mat::Metal, super::shapes::square(p, 0.28), 7.28, 7.36);
        for (k, r) in [(0, 0.3), (1, 0.22)] {
            let middle = up(p, 5.85 + 0.5 * k as f32);
            for i in 0..8 {
                let on = |i: i32| {
                    let a = i as f32 * turn / 4.0;
                    middle + along * r * a.cos() + Vec3::Y * r * a.sin()
                };
                m.bar(Mat::Metal, on(i), on(i + 1), 0.035);
            }
        }
        m.light(bay.at(bay.tunnel + side * 2.4, FRONT - 1.6), 4.2, 45_000.0, 9.0);
    }
    let (a, b) = (at(0.36 * turn, -0.35), at(0.64 * turn, -0.35));
    let y = 6.05;
    let (a, b) = (a.with_y(GROUND + y), b.with_y(GROUND + y));
    m.beam(Mat::Trim, a, b, 0.24, 0.04);

    m.sign(
        "HOME OF MACON MOONBATS",
        Mat::Navy,
        bay.at(bay.tunnel, v - 0.03),
        y,
        -bay.v,
        0.022,
    );
}

/// Low steel roofs over the plaza, on both sides of the ticket office, each with a small building at its end.
fn canopies(m: &mut Site) {
    let bay = middle();
    let (v0, v1) = (-17.0, -11.3);
    let high = |v: f32| 3.35 + (v - v0) * 0.075;
    for [s0, s1] in CANOPIES {
        m.sheet(
            bay.rect([s0, v0, s1, v1]),
            bay.at(s0, v0),
            high(v0),
            bay.v * 0.075,
            Mat::Slate,
            Mat::PaintGrey,
        );
        for v in [v0, v1] {
            m.beam(
                Mat::PaintGrey,
                up(bay.at(s0, v), high(v) - 0.12),
                up(bay.at(s1, v), high(v) - 0.12),
                0.26,
                0.1,
            );
        }
        let count = ((s1 - s0) / 4.6).round() as i32;
        for i in 0..=count {
            let s = s0 + 0.3 + (s1 - s0 - 0.6) * i as f32 / count as f32;
            for v in [v0 + 0.7, v1 - 0.6] {
                m.post(Mat::PaintGrey, bay.at(s, v), 0.16, 0.0, high(v) - 0.12);
            }
            m.beam(
                Mat::PaintGrey,
                up(bay.at(s, v0), high(v0) - 0.2),
                up(bay.at(s, v1), high(v1) - 0.2),
                0.22,
                0.12,
            );
        }
        // Picnic tables in the shade.
        for i in 0..count {
            super::grounds::table(
                m,
                bay.at(s0 + (s1 - s0) * (i as f32 + 0.5) / count as f32, -14.0),
                bay.u,
            );
        }
        m.light(bay.at((s0 + s1) / 2.0, -14.0), 3.0, 90_000.0, 13.0);
    }
    for plan in ENDS {
        m.solid(Mat::RedBrick, bay.rect(plan), 0.0, 3.6);
        m.show(
            Mat::Trim,
            bay.rect([plan[0] - 0.1, plan[1] - 0.1, plan[2] + 0.1, plan[3] + 0.1]),
            3.6,
            3.85,
        );
        let s = (plan[0] + plan[2]) / 2.0;
        m.show(
            Mat::Charcoal,
            bay.rect([s - 0.5, plan[3], s + 0.5, plan[3] + 0.04]),
            0.0,
            2.1,
        );
    }
}

/// The iron fence along the parking lot, with a row of red bushes in front of it.
fn fence(m: &mut Site) {
    let bay = middle();
    let c = bay.tunnel;
    for [s0, s1] in [[0.4, c - OUTER], [c + OUTER, 45.8]] {
        let v = FENCE;
        m.felt
            .push((bay.rect([s0, v - 0.04, s1, v + 0.04]), GROUND - 0.5, GROUND + 2.0));
        for y in [0.2, 1.75] {
            m.bar(Mat::Metal, up(bay.at(s0, v), y), up(bay.at(s1, v), y), 0.05);
        }
        let count = ((s1 - s0) / 0.2) as i32;
        for i in 0..=count {
            let p = bay.at(s0 + (s1 - s0) * i as f32 / count as f32, v);
            m.bar(
                Mat::Metal,
                up(p, 0.0),
                up(p, 2.0),
                if i % 12 == 0 { 0.08 } else { 0.03 },
            );
        }
    }
    for [s0, s1] in [[1.0, c - 7.0], [c + 7.0, 48.0]] {
        let count = ((s1 - s0) / 1.0) as i32;
        for i in 0..count {
            m.bush(up(bay.at(s0 + i as f32 + 0.6, FENCE - 1.7), 0.35));
        }
    }
}
