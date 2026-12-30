//! The roof, with the deck, the head of its stair, the skylight and the machines.

use super::*;
use crate::city::world::outdoors::handrail;

/// The openings in the roof for the stair and the skylight, as plans.
const HATCH: [f32; 4] = [-5.8, 2.8, -1.8, 4.5];
const SKYLIGHT: [f32; 4] = [2.8, 24.6, 5.3, 27.9];
/// The deck. The head of the stair stands in its corner.
const BOARDS: [f32; 4] = [-5.1, 2.8, -0.4, 8.1];
/// How high the head of the stair is at its low and its high end.
const HOOD: [f32; 2] = [4.05, 6.3];
/// Machines, by their middles.
const MACHINES: [[f32; 2]; 6] = [
    [3.1, 15.0],
    [3.1, 16.5],
    [3.1, 18.0],
    [3.1, 19.6],
    [3.1, 21.0],
    [1.25, 2.0],
];

pub fn build(m: &mut Model) {
    let [s, _, n, w] = INSIDE;
    let ([h0, h1, h2, h3], [k0, k1, k2, k3]) = (HATCH, SKYLIGHT);
    for r in [
        [s, THICK, n, h1],
        [s, h1, h0, h3],
        [h2, h1, n, h3],
        [s, h3, n, k1],
        [s, k1, k0, k3],
        [k2, k1, n, k3],
        [s, k3, n, w],
    ] {
        m.floor(SITE.plan(r), ROOF, ROOF - CEILING, Mat::PaintGrey, Mat::Cream);
    }
    // The kerb of the skylight.
    for r in [
        [k0 - 0.1, k1 - 0.1, k2 + 0.1, k1 + 0.03],
        [k0 - 0.1, k3 - 0.03, k2 + 0.1, k3 + 0.1],
        [k0 - 0.1, k1 + 0.03, k0 + 0.03, k3 - 0.03],
        [k2 - 0.03, k1 + 0.03, k2 + 0.1, k3 - 0.03],
    ] {
        firm(m, Mat::Trim, r, [CEILING - 0.02, ROOF + 0.35]);
    }
    for [u, v] in MACHINES {
        firm(
            m,
            Mat::PaintGrey,
            [u - 0.4, v - 0.4, u + 0.4, v + 0.4],
            [ROOF, ROOF + 0.85],
        );
        show(
            m,
            Mat::Charcoal,
            [u - 0.32, v - 0.32, u + 0.32, v + 0.32],
            [ROOF + 0.85, ROOF + 0.88],
        );
    }
    firm(m, Mat::PaintGrey, [2.5, 2.9, 5.0, 4.2], [ROOF, ROOF + 0.3]);
    // The two beams that carry the mast.
    for v in [22.5, 28.0] {
        firm(
            m,
            Mat::Charcoal,
            [SOUTH - 0.9, v - 0.15, NORTH + 0.9, v + 0.15],
            [5.22, 5.62],
        );
        for u in [SOUTH + 0.2, NORTH - 0.2] {
            firm(m, Mat::Charcoal, [u - 0.12, v - 0.1, u + 0.12, v + 0.1], [4.3, 5.22]);
        }
    }
    // The deck, and the head of the stair.
    let [u0, v0, u1, v1] = BOARDS;
    m.floor(SITE.plan([h2, v0, u1, h3]), DECK, 0.1, Mat::Pine, Mat::Pine);
    m.floor(SITE.plan([u0, h3 + 0.1, u1, v1]), DECK, 0.1, Mat::Pine, Mat::Pine);
    m.floor(SITE.plan([h2, h3, u1, h3 + 0.1]), DECK, 0.1, Mat::Pine, Mat::Pine);
    for r in [
        [u0, v1 - 0.04, u1, v1],
        [u1 - 0.04, v0, u1, v1 - 0.04],
        [u0, h3 + 0.1, u0 + 0.04, v1 - 0.04],
        [h2 + 0.02, v0, u1 - 0.04, v0 + 0.04],
    ] {
        show(m, Mat::Pine, r, [ROOF - 0.02, DECK - 0.1]);
    }
    let parts = 12;
    for i in 0..parts {
        let at = |i: usize| h0 + (h2 - h0) * i as f32 / parts as f32;
        let top = HOOD[0] + (HOOD[1] - HOOD[0]) * i as f32 / parts as f32;
        for v in [h1 - 0.1, h3] {
            firm(m, Mat::Cream, [at(i), v, at(i + 1), v + 0.1], [CEILING, top]);
        }
    }
    firm(m, Mat::Cream, [h0 - 0.1, h1 - 0.1, h0, h3 + 0.1], [CEILING, HOOD[0]]);
    m.wall(
        Mat::Cream,
        SITE.at(h2 + 0.05, h1 - 0.1),
        SITE.at(h2 + 0.05, h3 + 0.1),
        0.1,
        ROOF - 0.05,
        HOOD[1] - 0.02,
        &[[0.45, 1.45, DECK - 0.1, DECK + 2.08]],
    );
    let level = [DECK, DECK];
    let rail = |m: &mut Model, a: [f32; 2], b: [f32; 2]| {
        handrail(m, SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), level, Mat::Trim);
        let count = (Vec2::from(a).distance(b.into()) / 0.13) as usize;
        for i in 1..count {
            let p = Vec2::from(a).lerp(b.into(), i as f32 / count as f32);
            show(
                m,
                Mat::Trim,
                [p.x - 0.016, p.y - 0.016, p.x + 0.016, p.y + 0.016],
                [DECK + 0.06, DECK + 0.88],
            );
        }
    };
    let (a, b, c, d) = (u0 + 0.06, u1 - 0.06, v0 + 0.06, v1 - 0.06);
    rail(m, [a, h3 + 0.12], [a, d]);
    rail(m, [a, d], [b, d]);
    rail(m, [b, d], [b, c]);
    rail(m, [b, c], [h2 + 0.12, c]);
}

pub fn draw(s: &mut Scene) {
    // The sloping cover of the stair.
    let ([h0, h1, h2, h3], [low, high]) = (HATCH, HOOD);
    let line = |u: f32| low + (high - low) * (u - h0) / (h2 - h0) + 0.03;
    let (a, b) = (h0 - 0.25, h2 + 0.4);
    SITE.slope(
        s,
        [M(Mat::Charcoal), M(Mat::Trim)],
        &[
            [a, line(a), h1 - 0.25],
            [b, line(b), h1 - 0.25],
            [b, line(b), h3 + 0.25],
            [a, line(a), h3 + 0.25],
        ],
    );
    // The glass of the skylight, with a low point, and its bars.
    let [k0, k1, k2, k3] = SKYLIGHT;
    let (y, top) = (ROOF + 0.36, ROOF + 0.95);
    let (u, near, far) = ((k0 + k2) / 2.0, k1 + 1.0, k3 - 1.0);
    let p = |u: f32, y: f32, v: f32| SITE.p3(u, y, v);
    for (a, b, c, d) in [
        ((k0, k1), (k0, k3), (u, far), (u, near)),
        ((k2, k3), (k2, k1), (u, near), (u, far)),
        ((k2, k1), (k0, k1), (u, near), (u, near)),
        ((k0, k3), (k2, k3), (u, far), (u, far)),
    ] {
        let corners = [p(a.0, y, a.1), p(b.0, y, b.1), p(c.0, top, c.1), p(d.0, top, d.1)];
        let normal = (corners[1] - corners[0]).cross(corners[2] - corners[0]).normalize();
        let normal = if normal.y < 0.0 { -normal } else { normal };
        for way in [normal, -normal] {
            if c == d {
                tri(s, M(Mat::ClearGlass), [corners[0], corners[1], corners[2]], way)
            } else {
                quad(s, M(Mat::ClearGlass), corners, way)
            }
        }
        beam(s, Mat::Trim, corners[0], corners[3], 0.05);
        for t in [0.33, 0.66] {
            beam(
                s,
                Mat::Trim,
                corners[0].lerp(corners[1], t),
                corners[3].lerp(corners[2], t),
                0.03,
            );
        }
    }
    beam(s, Mat::Trim, p(u, top, near), p(u, top, far), 0.05);
}
