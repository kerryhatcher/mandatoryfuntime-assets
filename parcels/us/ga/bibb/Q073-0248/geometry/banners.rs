// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The five blue banners of the library's hundredth year, 2023, between the windows over the parking lot.

use std::f32::consts::TAU;

use crate::{masonry::Front, *};

/// Their middles along the wall, from the south, and how wide they are.
pub(super) const MIDDLES: [f32; 5] = [261.6, 255.7, 249.9, 244.2, 238.1];
pub(super) const WIDE: f32 = 2.8;
pub(super) const LOW: f32 = 40.3;
pub(super) const HIGH: f32 = 47.3;
/// How far the cloth is out from the wall, clear of its bands, and the paint on it.
const OUT: f32 = 0.18;
const PAINT: f32 = OUT + 0.05;
/// The height of the middle of the figures.
const FIGURES: f32 = 43.75;

pub(super) fn draw(s: &mut Scene, front: Front) {
    for (i, v) in MIDDLES.into_iter().enumerate() {
        // From dark at the top to light at the foot, but the last is the other way up.
        for (k, (from, to)) in [(0.0, 0.4), (0.4, 1.0)].into_iter().enumerate() {
            let (from, to) = if i == 4 {
                (1.0 - to, 1.0 - from)
            } else {
                (from, to)
            };
            let mat = [Mat::BlueCloth, Mat::BlueCar][k];
            s.on_front(
                mat,
                front,
                v,
                (LOW + (HIGH - LOW) * from, LOW + (HIGH - LOW) * to),
                WIDE,
                OUT,
                0.03,
            );
        }
        for y in [LOW, HIGH] {
            s.on_front(
                Mat::Trim,
                front,
                v,
                (y - 0.04, y + 0.04),
                WIDE + 0.1,
                OUT - 0.02,
                0.07,
            );
        }
        // Shards of lighter blue behind the words.
        for (aside, y, size) in [
            (-0.7, 42.6, 0.5),
            (0.8, 45.4, 0.45),
            (0.6, 41.6, 0.4),
            (-0.6, 46.2, 0.35),
        ] {
            let mat = if y < 43.1 {
                Mat::PaleBlue
            } else {
                Mat::BlueCloth
            };
            let at = |x: f32, up: f32| {
                front
                    .face
                    .at(front.aside(v) + aside + x * size, y + up * size, OUT + 0.04)
            };
            s.mat(mat).quad(
                [at(-1.0, -0.6), at(0.7, -1.0), at(1.0, 0.7), at(-0.5, 1.0)],
                front.face.out,
            );
        }
    }
    let (right, out) = (front.face.right, front.face.out);
    let at =
        |i: usize, aside: f32, y: f32| front.face.at(front.aside(MIDDLES[i]) + aside, y, PAINT);
    for (words, aside, y) in [
        ("WASHINGTON", -0.88, 43.7),
        ("MEMORIAL", 0.08, 44.1),
        ("LIBRARY", 0.98, 44.5),
    ] {
        s.letters_along(
            Mat::Trim,
            words,
            at(0, aside, y),
            (Vec3::Y, -right),
            out,
            0.088,
        );
    }
    s.letters_along(
        Mat::Trim,
        "YEARS",
        at(4, 0.0, 43.6),
        (Vec3::NEG_Y, right),
        out,
        0.158,
    );
    one(s, front, MIDDLES[1]);
    for v in [MIDDLES[2], MIDDLES[3]] {
        nought(s, front, v);
    }
}

fn one(s: &mut Scene, front: Front, v: f32) {
    let at = |x: f32, y: f32| front.face.at(front.aside(v) + x, FIGURES + y, PAINT);
    let out = front.face.out;
    s.mat(Mat::Trim).quad(
        [
            at(-0.25, -1.7),
            at(0.65, -1.7),
            at(0.65, 1.7),
            at(-0.25, 1.7),
        ],
        out,
    );
    s.mat(Mat::Trim).quad(
        [
            at(-0.7, 0.55),
            at(-0.25, 0.7),
            at(-0.25, 1.7),
            at(-0.7, 1.15),
        ],
        out,
    );
}

fn nought(s: &mut Scene, front: Front, v: f32) {
    const PARTS: usize = 28;
    let at = |i: usize, wide: f32, tall: f32| {
        let (sin, cos) = (i as f32 * TAU / PARTS as f32).sin_cos();
        front
            .face
            .at(front.aside(v) + cos * wide, FIGURES + sin * tall, PAINT)
    };
    for i in 0..PARTS {
        s.mat(Mat::Trim).quad(
            [
                at(i, 0.5, 0.95),
                at(i, 1.2, 1.72),
                at(i + 1, 1.2, 1.72),
                at(i + 1, 0.5, 0.95),
            ],
            front.face.out,
        );
    }
}
