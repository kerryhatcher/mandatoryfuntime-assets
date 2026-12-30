//! Stained glass seen through the exterior openings.
use std::f32::consts::{FRAC_PI_2, PI};

use super::{
    shapes::{Ink::C, *},
    *,
};
use crate::city::world::art::{Place, Rgb, Shape};

const CREAM: Ink = C(0xdbc79e);

const GILT: Ink = C(0xb3852e);

const SHAFT: Ink = C(0xcbc9c6);

const GLASS: [Rgb; 6] = [0x2649a8, 0xa81c28, 0xd9a62e, 0x267040, 0x6a3a86, 0x2f8aa0];

/// A tall pane of stained glass with a figure in it, `width` by `height` metres, its foot at `v` on the face.
fn stained(s: &mut Scene, f: Face, u: f32, v: f32, width: f32, height: f32, seed: usize) {
    let (w, h) = (width * 100.0, height * 100.0);
    let pick = |i: usize| GLASS[(seed * 7 + i * 3) % 6];
    let r = w / 2.0;
    let arched = |inset: f32| {
        let mut points = vec![[inset, h - inset], [w - inset, h - inset]];
        points.extend((0..=10).map(|i| {
            let a = PI * i as f32 / 10.0;
            [r + (r - inset) * a.cos(), r - (r - inset) * a.sin()]
        }));
        points
    };
    let mut shapes = vec![
        Shape::Poly(pick(0), arched(0.0)),
        Shape::Poly(0xe4ddc4, arched(w * 0.09)),
    ];
    // Pale quarries behind, a canopy above and a patterned foot below.
    for (i, y) in (0..((h / 22.0) as usize)).map(|i| (i, i as f32 * 22.0 + r)) {
        let tint = [0xbcd4e8, 0xe4ddc4, 0xcfe0c8, 0x9cc0e0][(seed + i) % 4];
        shapes.push(Shape::rect(tint, [w * 0.12, y, w * 0.88, (y + 20.0).min(h - 8.0)]));
    }
    shapes.push(Shape::Poly(
        pick(1),
        vec![
            [w * 0.15, h * 0.3],
            [w * 0.5, h * 0.08],
            [w * 0.85, h * 0.3],
            [w * 0.5, h * 0.2],
        ],
    ));
    shapes.push(Shape::rect(pick(2), [w * 0.09, h * 0.84, w * 0.91, h * 0.93]));
    let head = h * 0.36;
    shapes.push(Shape::Ellipse(0xe0b440, [w * 0.5, head], [w * 0.25, w * 0.25], 0.0));
    shapes.push(Shape::Poly(
        pick(3),
        vec![
            [w * 0.36, head + w * 0.14],
            [w * 0.66, head + w * 0.14],
            [w * 0.82, h * 0.84],
            [w * 0.18, h * 0.84],
        ],
    ));
    shapes.push(Shape::Poly(
        pick(4),
        vec![
            [w * 0.56, head + w * 0.16],
            [w * 0.68, head + w * 0.2],
            [w * 0.78, h * 0.74],
            [w * 0.52, h * 0.66],
        ],
    ));
    shapes.push(Shape::Ellipse(
        0xd9ab86,
        [w * 0.5, head + 2.0],
        [w * 0.12, w * 0.15],
        0.0,
    ));
    let mut y = r;
    while y < h - 8.0 {
        shapes.push(Shape::Line(0x2c2c30, 2.5, vec![[w * 0.09, y], [w * 0.91, y]]));
        y += 44.0;
    }
    let place = Place {
        corner: f.p(u - width / 2.0, v + height, 0.02),
        right: f.right,
        down: Vec3::NEG_Y,
        out: f.out,
    };
    s.picture(place, [w, h], 0.01, 4.0, &shapes);
}

/// A round window of stained glass with six lobes.
fn roundel(s: &mut Scene, f: Face, u: f32, v: f32, r: f32, seed: usize) {
    disc(s, C(0xd8d0b0), f, [u, v], r, 0.02);
    for i in 0..6 {
        let way = Vec2::from_angle(i as f32 * PI / 3.0 + FRAC_PI_2) * r * 0.62;
        disc(s, C(GLASS[(seed + i) % 6]), f, [u + way.x, v + way.y], r * 0.3, 0.03);
        disc(s, C(0xcfe0f0), f, [u + way.x, v + way.y], r * 0.14, 0.04);
        ring(s, CREAM, f, [u + way.x, v + way.y], r * 0.3, r * 0.36, [0.0, 0.07]);
    }
    disc(s, C(GLASS[(seed + 1) % 6]), f, [u, v], r * 0.34, 0.04);
    disc(s, C(0xe8c060), f, [u, v + r * 0.1], r * 0.12, 0.05);
    disc(s, C(0xd9ab86), f, [u, v + r * 0.1], r * 0.07, 0.06);
    ring(s, CREAM, f, [u, v], r, r * 1.12, [0.0, 0.1]);
}

/// Where `z` or `x` lies along a face that runs that way.
fn along(f: Face, x: f32, z: f32) -> f32 {
    (Vec3::new(x, F, z) - f.at).dot(f.right)
}

/// A run of little arches on colonnettes with gold caps: the blind gallery under the upper windows.
fn triforium(s: &mut Scene, f: Face, from: f32, to: f32, v: f32) {
    let count = ((to - from) / 0.6).floor().max(1.0) as usize;
    let step = (to - from) / count as f32;
    slab(s, CREAM, f, [from, to], [v - 0.22, v], [0.0, 0.16]);
    slab(s, GILT, f, [from, to], [v - 0.3, v - 0.24], [0.0, 0.12]);
    panel(s, C(0xb59a76), f, [from, to], [v, v + 1.45], 0.015);
    for i in 0..=count {
        let u = from + i as f32 * step;
        colonnette(s, SHAFT, GILT, f.p(u, v, 0.09), 0.95, 0.055);
    }
    for i in 0..count {
        let u = from + (i as f32 + 0.5) * step;
        band(
            s,
            CREAM,
            f,
            &arch(u, step * 0.36, v + 0.95, step * 0.5, 5),
            &arch(u, step * 0.52, v + 0.95, step * 0.76, 5),
            [0.0, 0.14],
        );
    }
}

impl Scene {
    pub(super) fn stj_glass(&mut self) {
        let s = self;
        // The aisle windows: two lancets under a roundel, in each bay.
        for (x, out) in [(-368.1, Vec3::X), (-348.1, Vec3::NEG_X)] {
            let f = Face::new(Vec3::new(x, F, 367.4), out);
            for (i, z) in [361.4, 365.4, 369.4, 373.4].into_iter().enumerate() {
                let u = along(f, x, z);
                for (k, side) in [-0.42, 0.42].into_iter().enumerate() {
                    stained(s, f, u + side, 1.6, 0.68, 2.8, i * 2 + k + if x < X { 0 } else { 3 });
                    band(
                        s,
                        CREAM,
                        f,
                        &circle(u + side, 4.06, 0.34, 0.0, PI, 8),
                        &circle(u + side, 4.06, 0.45, 0.0, PI, 8),
                        [0.0, 0.1],
                    );
                }
                roundel(s, f, u, 5.25, 0.72, i);
                band(
                    s,
                    CREAM,
                    f,
                    &arch(u, 0.95, 5.0, 1.45, 10),
                    &arch(u, 1.12, 5.0, 1.7, 10),
                    [0.0, 0.14],
                );
                for side in [-0.92, 0.0, 0.92] {
                    colonnette(s, SHAFT, GILT, f.p(u + side, 1.55, 0.09), 2.55, 0.07);
                }
                slab(s, CREAM, f, [u - 1.05, u + 1.05], [1.35, 1.55], [0.0, 0.18]);
            }
        }
        // The clerestory roundels.
        for (x, out) in [(-363.7, Vec3::X), (-352.5, Vec3::NEG_X)] {
            let f = Face::new(Vec3::new(x, F, 367.4), out);
            for (i, z) in [361.5, 365.4, 369.4, 373.4].into_iter().enumerate() {
                roundel(s, f, along(f, x, z), 12.0, 0.85, i + 2);
            }
        }
        // The transept ends and the walls beside them.
        for (x, out) in [(-370.8, Vec3::X), (-345.3, Vec3::NEG_X)] {
            let f = Face::new(Vec3::new(x, F, 381.75), out);
            roundel(s, f, 0.0, 12.3, 1.2, 1);
            for (i, u) in [-2.3, -0.5, 0.5, 2.3].into_iter().enumerate() {
                stained(s, f, u, 1.7, 0.8, 4.0, i + 1);
            }
            roundel(s, f, 0.0, 6.4, 0.6, 4);
            for u in [-2.3, 2.3] {
                band(
                    s,
                    CREAM,
                    f,
                    &circle(u, 5.3, 0.4, 0.0, PI, 8),
                    &circle(u, 5.3, 0.55, 0.0, PI, 8),
                    [0.0, 0.12],
                );
            }
            band(
                s,
                CREAM,
                f,
                &arch(0.0, 1.1, 5.6, 1.7, 10),
                &arch(0.0, 1.3, 5.6, 2.0, 10),
                [0.0, 0.14],
            );
            triforium(s, f, -3.5, 3.5, 8.2);
            // The back wall of each arm, over the side altar.
            let f = Face::new(Vec3::new(x + out.x * 4.4, F, 387.96), Vec3::NEG_Z);
            for u in [-0.45, 0.45] {
                stained(s, f, u, 9.2, 0.75, 2.2, (u > 0.0) as usize + 2);
            }
            triforium(s, f, -1.8, 1.8, 7.6);
        }
        // The rose, seen from inside: red, blue and white.
        let f = Face::new(Vec3::new(X, F, NAVE_FRONT), Vec3::Z);
        let v = 12.4;
        disc(s, C(0xcfc9b4), f, [0.0, v], 3.2, 0.02);
        ring(s, CREAM, f, [0.0, v], 3.15, 3.55, [0.0, 0.14]);
        for i in 0..12 {
            let at = |angle: f32, r: f32| [r * angle.cos(), v + r * angle.sin()];
            let angle = i as f32 * PI / 6.0 + PI / 12.0;
            disc(s, C(0x2649a8), f, at(angle, 2.6), 0.46, 0.03);
            for k in 0..6 {
                let way = Vec2::from_angle(k as f32 * PI / 3.0) * 0.27;
                let [x, y] = at(angle, 2.6);
                disc(s, C([0xa81c28, 0xe8e4d0][k % 2]), f, [x + way.x, y + way.y], 0.12, 0.04);
            }
            disc(s, C(0xd9a62e), f, at(angle, 2.6), 0.13, 0.05);
            ring(s, CREAM, f, at(angle, 2.6), 0.46, 0.57, [0.0, 0.1]);
            let spoke = i as f32 * PI / 6.0;
            for (r, size, paint) in [(1.1, 0.2, 0xa81c28), (1.55, 0.26, 0x2649a8), (1.98, 0.17, 0x267040)] {
                disc(s, C(paint), f, at(angle, r), size, 0.04);
                disc(s, C(0xe8c060), f, at(angle, r), size * 0.4, 0.05);
            }
            bar(s, CREAM, f, at(spoke, 0.65), at(spoke, 2.3), 0.09, [0.0, 0.1]);
        }
        disc(s, C(0xa81c28), f, [0.0, v], 0.55, 0.05);
        disc(s, C(0x2649a8), f, [0.0, v], 0.3, 0.06);
        ring(s, CREAM, f, [0.0, v], 0.55, 0.68, [0.0, 0.1]);
        // Over the doors: the Last Supper, between two heads.
        for (u, width) in DOORWAYS {
            let half = width / 2.0;
            let rise = if width > 2.0 { 1.1 } else { 0.9 };
            let head = arch(u, half, 3.0, rise, 10);
            let mut outline = vec![[u - half, 2.75], [u + half, 2.75]];
            outline.extend(head.iter().rev().copied());
            poly(s, C(0x2f6a9c), f, &outline, 0.02);
            band(
                s,
                WOOD,
                f,
                &head,
                &arch(u, half + 0.13, 3.0, rise + 0.14, 10),
                [0.0, 0.1],
            );
            slab(s, WOOD, f, [u - half - 0.13, u + half + 0.13], [2.7, 2.82], [0.0, 0.1]);
            let people: &[f32] = if width > 2.0 {
                &[-0.95, -0.65, -0.35, 0.0, 0.35, 0.65, 0.95]
            } else {
                &[0.0]
            };
            for (i, x) in people.iter().enumerate() {
                let y = if width > 2.0 && i == 3 { 3.5 } else { 3.3 };
                disc(s, C(0xe0b440), f, [u + x, y], 0.2, 0.03);
                disc(s, C(0xd9ab86), f, [u + x, y], 0.11, 0.04);
                prism(
                    s,
                    C(GLASS[(i + if u > 0.0 { 1 } else { 0 }) % 6]),
                    f,
                    &[[u + x - 0.2, 2.82], [u + x + 0.2, 2.82], [u + x, y - 0.1]],
                    [0.0, 0.05],
                );
            }
            if width > 2.0 {
                slab(s, C(0xe8e4d8), f, [u - 1.1, u + 1.1], [2.82, 3.05], [0.0, 0.07]);
            }
        }
    }
}
