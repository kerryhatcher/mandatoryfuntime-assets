//! The emergency entrance at the back: a porch that one can drive under, the island before it, and the porch of the Outpatient Center. Seen in
//! Google's Street View on 28 December 2026, with places from the county aerial photo of early 2025 and heights from the lidar survey of 2019.

use std::sync::LazyLock;

use super::{
    blocks::{BRICK, LEDGE},
    *,
};
use crate::city::world::{kit::Model, park::*};

const DARK: Ink = C(0x26292d);
const WHITE: Ink = C(0xe6e6e2);
const RED: Ink = C(0xa8332c);
/// The piers of both porches, in the frame of the whole.
const PIERS: [[f32; 2]; 5] = [
    [-54.9, 17.0],
    [-48.4, 17.0],
    [-41.8, 17.0],
    [-47.8, 31.6],
    [-47.8, 38.9],
];

pub static PARK: Park = Park {
    name: "the emergency entrance of Piedmont Macon North",
    areas: &[
        Area(
            Mat::Concrete,
            2,
            &[
                [-7277.4, 522.0],
                [-7271.6, 522.4],
                [-7269.0, 525.4],
                [-7270.4, 530.6],
                [-7274.6, 535.4],
                [-7278.8, 535.2],
                [-7281.8, 531.6],
                [-7281.8, 526.0],
            ],
        ),
        Area(
            Mat::Concrete,
            2,
            &[[-7270.4, 511.6], [-7268.4, 516.4], [-7264.6, 519.2], [-7262.4, 516.2]],
        ),
        Area(
            Mat::Mulch,
            3,
            &[
                [-7270.4, 510.6],
                [-7268.6, 511.4],
                [-7265.6, 514.4],
                [-7268.6, 515.6],
                [-7270.2, 513.8],
            ],
        ),
    ],
    walks: &[
        Walk(Mat::WhitePaint, 0.1, &[[-7277.0, 529.0], [-7271.4, 532.6]]),
        Walk(Mat::WhitePaint, 0.1, &[[-7275.4, 526.4], [-7270.6, 529.4]]),
        Walk(Mat::WhitePaint, 0.1, &[[-7274.0, 523.8], [-7269.6, 526.6]]),
    ],
    lows: &[Low(
        0.16,
        0.16,
        Mat::YellowPaint,
        &[
            [-7277.4, 522.0],
            [-7271.6, 522.4],
            [-7269.0, 525.4],
            [-7270.4, 530.6],
            [-7274.6, 535.4],
            [-7278.8, 535.2],
            [-7281.8, 531.6],
            [-7281.8, 526.0],
            [-7277.4, 522.0],
        ],
    )],
    set: &[
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [-7261.03, 526.96, 0.0]),
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [-7259.22, 528.2, 0.0]),
        Fix(Set::Post(0.09, 1.1, C(0xd8b03a)), [-7272.8, 545.81, 0.0]),
    ],
    walk: ([-7290.0, 520.0], [-7268.0, 526.0], 26.0),
    ..Park::EMPTY
};

pub static MODEL: LazyLock<Model> = LazyLock::new(|| PARK.model());
const PYLON: Vec2 = Vec2::new(-7279.6, 526.6);

/// A wall that looks to the front of the porch (`v` out) or to its left (`-u` out).
fn face(u: f32, v: f32, out: Vec2) -> Face {
    let at = FRAME.at(u, v);
    Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(out.x, 0.0, out.y))
}

pub fn draw(s: &mut Scene) {
    PARK.draw(s, &MODEL, &[]);
    let along = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y);
    for (i, [u, v]) in PIERS.into_iter().enumerate() {
        let (p, top) = (FRAME.at(u, v), if i < 3 { 60.05 } else { 59.95 });
        let low = map::ground(p) - 0.3;
        block(
            s,
            BRICK,
            Vec3::new(p.x, (low + top) / 2.0, p.y),
            along,
            Vec3::new(0.9, top - low, 0.9),
        );
    }
    // The pale edges of the porch, and its three lit signs.
    let (front, left) = (face(-48.6, 17.5, FRAME.v), face(-55.6, 14.25, -FRAME.u));
    slab(s, LEDGE, front, [-7.0, 7.6], [60.0, 60.5], [0.0, 0.08]);
    slab(s, LEDGE, left, [-3.25, 3.25], [60.0, 60.5], [0.0, 0.08]);
    for (f, u, words, half) in [
        (left, 0.0, "EMERGENCY", 1.95),
        (front, -3.2, "EMERGENCY", 1.95),
        (front, 4.0, "AMBULANCE", 1.75),
    ] {
        slab(s, WHITE, f, [u - half, u + half], [60.62, 61.62], [0.0, 0.2]);
        slab(s, RED, f, [u - half + 0.1, u + half - 0.1], [60.72, 61.52], [0.2, 0.22]);
        s.letters(Mat::Trim, words, f.p(u, 61.12, 0.235), f.right, f.out, half * 0.034);
    }
    // The doors at the back of the porch.
    let f = face(-48.5, 11.0, FRAME.v);
    let y = map::ground(FRAME.at(-48.5, 12.0));
    slab(s, M(Mat::Steel), f, [-3.1, 3.1], [y, y + 2.75], [0.0, 0.14]);
    for i in 0..4 {
        let u = -2.25 + 1.5 * i as f32;
        panel(s, DARK, f, [u - 0.68, u + 0.68], [y + 0.08, y + 2.65], 0.16);
    }
    // The tall sign on the island: a red strip with the word down it, between white sides.
    let y = map::ground(PYLON);
    let f = Face::new(Vec3::new(PYLON.x, y, PYLON.y), Vec3::new(-0.86, 0.0, 0.51));
    slab(s, WHITE, f, [-0.75, 0.75], [-0.3, 4.3], [-0.3, 0.3]);
    slab(s, RED, f, [-0.16, 0.2], [0.1, 4.28], [0.3, 0.32]);
    for (i, c) in ["E", "M", "E", "R", "G", "E", "N", "C", "Y"].into_iter().enumerate() {
        s.letters(
            Mat::Trim,
            c,
            f.p(0.02, 3.95 - i as f32 * 0.4, 0.335),
            f.right,
            f.out,
            0.04,
        );
    }
    // The Outpatient Center: a pale porch with its name, doors below it and a tall window over it.
    let f = face(-48.4, 35.25, -FRAME.u);
    slab(s, LEDGE, f, [-4.25, 4.25], [59.95, 61.15], [0.0, 0.1]);
    s.letters(
        Mat::Navy,
        "OUTPATIENT CENTER",
        f.p(0.0, 60.72, 0.12),
        f.right,
        f.out,
        0.062,
    );
    s.letters(
        Mat::Navy,
        "PATIENT DISCHARGE",
        f.p(0.0, 60.22, 0.12),
        f.right,
        f.out,
        0.036,
    );
    let f = face(-43.5, 35.25, -FRAME.u);
    let y = map::ground(FRAME.at(-44.5, 35.2));
    for (a, b, low, high) in [(-1.9, 1.9, y, y + 2.7), (-2.0, 2.0, 62.4, 68.2)] {
        slab(s, M(Mat::Charcoal), f, [a, b], [low, high], [0.0, 0.05]);
        for i in 0..3 {
            let (w, u) = ((b - a) / 3.0, a + (b - a) / 3.0 * i as f32);
            panel(s, PANE, f, [u + 0.06, u + w - 0.06], [low + 0.06, high - 0.06], 0.07);
        }
        if high - low > 4.0 {
            for k in 1..4 {
                slab(
                    s,
                    M(Mat::Charcoal),
                    f,
                    [a, b],
                    [
                        low + (high - low) * k as f32 / 4.0 - 0.04,
                        low + (high - low) * k as f32 / 4.0 + 0.04,
                    ],
                    [0.05, 0.09],
                );
            }
        }
    }
    // The round blue awnings over the windows of the low part, on the side of the drive.
    let f = face(-57.6, -10.0, -FRAME.u);
    for (u, half) in [
        (-22.0, 1.9),
        (-17.4, 0.9),
        (-3.6, 0.95),
        (1.4, 0.9),
        (5.0, 0.9),
        (15.0, 1.0),
    ] {
        let y = map::ground(Vec2::new(f.p(u, 0.0, 1.0).x, f.p(u, 0.0, 1.0).z)).max(55.0);
        panel(s, PANE, f, [u - half + 0.1, u + half - 0.1], [y + 1.0, y + 2.7], 0.03);
        for i in 0..6 {
            let [a, b] = [i, i + 1].map(|k| (k as f32 / 6.0 * std::f32::consts::FRAC_PI_2).sin_cos());
            sheet3(
                s,
                C(0x2f5fa8),
                &[
                    f.p(u - half, y + 2.6 + a.0 * 0.8, a.1 * 0.8),
                    f.p(u + half, y + 2.6 + a.0 * 0.8, a.1 * 0.8),
                    f.p(u + half, y + 2.6 + b.0 * 0.8, b.1 * 0.8),
                    f.p(u - half, y + 2.6 + b.0 * 0.8, b.1 * 0.8),
                ],
                f.p(u, y + 20.0, 20.0),
            );
        }
    }
}
