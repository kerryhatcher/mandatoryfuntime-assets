//! The fluted columns, the deep beam and cornice they carry, the balusters, and what of them a player feels.

use super::*;

const ROW: f32 = EDGE + 0.4;

/// Six columns along the front, one on the curve, and four down the right side.
fn columns() -> Vec<[f32; 2]> {
    let r = CURVE - 0.4;
    let bend = r * std::f32::consts::FRAC_1_SQRT_2;
    let side = HUB[0] + r;
    let front = (0..6).map(|i| [MIDDLE + (i as f32 - 2.5) * 3.0, ROW + if i == 5 { 0.02 } else { 0.0 }]);
    front
        .chain([
            [HUB[0] + bend, HUB[1] - bend],
            [side, 3.6],
            [side, 7.1],
            [side, 10.6],
            [side, 13.95],
        ])
        .collect()
}

/// The lines of the balusters: each has a start and an end.
fn rails() -> Vec<[[f32; 2]; 2]> {
    let v = EDGE + 0.16;
    let mut all = Vec::new();
    // Along the front, a rail fills each gap but the middle one.
    for i in [0, 1, 3, 4] {
        let u = MIDDLE + (i as f32 - 2.5) * 3.0;
        all.push([[u + 0.3, v], [u + 2.7, v]]);
    }
    let bend: Vec<_> = curve(CURVE - 0.16).collect();
    all.extend(bend.windows(2).map(|w| [w[0], w[1]]));
    let u = HUB[0] + CURVE - 0.16;
    all.push([[u, HUB[1]], [u, BACK - 0.1]]);
    all.push([[HOUSE[2] + 0.02, BACK - 0.16], [u, BACK - 0.16]]);
    all.push([[HOUSE[0] - 0.2, HOUSE[1]], [HOUSE[0] - 0.2, ROW + 0.35]]);
    all
}

/// A Greek column: it has no base, twenty hollow flutes, and a cushion under a square slab.
fn column(s: &mut Scene, [u, v]: [f32; 2]) {
    const FLUTES: usize = 20;
    let c = p3(u, 0.0, v);
    let (low, high) = (FLOOR, CAPS - 0.42);
    let marks = [0.0, 0.4, 0.75, 1.0];
    let radius = |t: f32| 0.43 - 0.045 * t - 0.055 * t * t;
    let point = |i: usize, t: f32| {
        let a = std::f32::consts::TAU * i as f32 / (2 * FLUTES) as f32;
        let r = radius(t) - if i % 2 == 1 { 0.03 } else { 0.0 };
        c + Vec3::new(a.cos() * r, low + (high - low) * t, a.sin() * r)
    };
    for w in marks.windows(2) {
        for i in 0..2 * FLUTES {
            let corners = [point(i, w[0]), point(i + 1, w[0]), point(i + 1, w[1]), point(i, w[1])];
            let middle = corners.iter().sum::<Vec3>() / 4.0;
            sheet3(
                s,
                if i % 2 == 0 { WHITE } else { SHADE },
                &corners,
                middle + (middle - c).with_y(0.0) * 900.0,
            );
        }
    }
    let p = at(u, v);
    lathe(
        s,
        WHITE,
        [p.x, p.y],
        &[
            (high, 0.34),
            (high + 0.05, 0.34),
            (high + 0.07, 0.36),
            (high + 0.2, 0.5),
            (high + 0.25, 0.49),
        ],
        24,
        0.0,
    );
    cuboid(s, WHITE, [u - 0.5, u + 0.5], [high + 0.25, CAPS], [v - 0.5, v + 0.5]);
}

pub fn draw(s: &mut Scene) {
    for c in columns() {
        column(s, c);
    }
    // The beam, a small moulding, the plain frieze and the cornice.
    let line = colonnade();
    for (paint, out, y) in [
        (WHITE, [-0.36, 0.36], [CAPS, 47.98]),
        (SHADE, [-0.36, 0.43], [47.98, 48.05]),
        (WHITE, [-0.36, 0.34], [48.05, 48.58]),
        (WHITE, [0.0, 0.5], [48.58, 48.7]),
        (WHITE, [0.0, 0.8], [48.7, 48.95]),
        (SHADE, [0.0, 0.9], [48.95, EAVES]),
    ] {
        run(s, paint, &line, out, y);
    }
    // Small drops in a row under the moulding.
    for w in line.windows(2) {
        let (f, half) = between(w[0], w[1]);
        let count = (half * 2.0 / 0.16) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            slab(s, SHADE, f, [u - 0.03, u + 0.03], [47.91, 47.98], [0.36, 0.41]);
        }
    }
    // The ceiling.
    let r = CURVE - 0.4;
    let corner: Vec<_> = [HUB].into_iter().chain(curve(r)).collect();
    let square = |[u0, v0, u1, v1]: [f32; 4]| vec![[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    for part in [
        square([HOUSE[0], ROW, HUB[0], HOUSE[1]]),
        corner,
        square([HOUSE[2], HUB[1], HUB[0] + r, BACK]),
    ] {
        let corners: Vec<_> = part.iter().map(|&[u, v]| p3(u, CAPS + 0.12, v)).collect();
        sheet3(s, SHADE, &corners, corners[0] - Vec3::Y * 900.0);
    }
    for [a, b] in rails() {
        balusters(s, a, b);
    }
    base(s);
    for [u, v] in URNS {
        let p = at(u, v);
        let y = map::ground(p);
        lathe(
            s,
            WHITE,
            [p.x, p.y],
            &[
                (y - 0.1, 0.22),
                (y + 0.1, 0.22),
                (y + 0.13, 0.1),
                (y + 0.24, 0.09),
                (y + 0.36, 0.24),
                (y + 0.55, 0.3),
                (y + 0.62, 0.27),
                (y + 0.68, 0.36),
                (y + 0.72, 0.34),
            ],
            14,
            0.0,
        );
        s.mat(Mat::DarkLeaf).tuft(up(p, 0.78), Vec3::new(0.24, 0.16, 0.24));
    }
}

/// Turned balusters between two rails of wood.
fn balusters(s: &mut Scene, a: [f32; 2], b: [f32; 2]) {
    let (f, half) = between(a, b);
    slab(s, WHITE, f, [-half, half], [FLOOR + 0.07, FLOOR + 0.16], [-0.06, 0.06]);
    slab(s, WHITE, f, [-half, half], [FLOOR + 0.74, FLOOR + 0.86], [-0.08, 0.08]);
    let count = ((half * 2.0 / 0.21).round() as usize).max(1);
    for i in 0..count {
        let p = f.p(-half + (i as f32 + 0.5) * half * 2.0 / count as f32, 0.0, 0.0);
        let y = FLOOR + 0.16;
        lathe(
            s,
            WHITE,
            [p.x, p.z],
            &[
                (y, 0.045),
                (y + 0.06, 0.045),
                (y + 0.2, 0.062),
                (y + 0.42, 0.03),
                (y + 0.5, 0.045),
                (y + 0.58, 0.045),
            ],
            6,
            0.0,
        );
    }
}

/// The plastered foot of the portico, with a band at its top and small arched openings.
fn base(s: &mut Scene) {
    let edge: Vec<_> = [[HOUSE[0] - 0.35, HOUSE[1]], [HOUSE[0] - 0.35, EDGE]]
        .into_iter()
        .chain(curve(CURVE))
        .chain([[HUB[0] + CURVE, BACK]])
        .collect();
    // The steps meet the middle of the front, so the band there stops at both sides of the landing.
    let (left, mut right) = (
        vec![edge[0], edge[1], [stairs::LANDING[0] - 0.02, EDGE]],
        edge[2..].to_vec(),
    );
    right.insert(0, [stairs::LANDING[2] + 0.02, EDGE]);
    for line in [&left, &right] {
        run(s, SHADE, line, [0.0, 0.07], [FLOOR - 0.34, FLOOR - 0.1]);
        run(s, WHITE, line, [0.0, 0.04], [FLOOR - 0.42, FLOOR - 0.34]);
    }
    let opening = |s: &mut Scene, f: Face, u: f32| {
        let shape = |r: f32, low: f32| {
            let mut line = arch(u, r, 39.62, r, 6);
            line.extend([[u + r, low], [u - r, low]]);
            line
        };
        prism(s, SHADE, f, &shape(0.26, 39.05), [0.0, 0.03]);
        poly(s, C(0x1c1e1f), f, &shape(0.19, 39.1), 0.036);
    };
    for u in [-7.3, -5.2, 5.0] {
        opening(s, facing(EDGE), u);
    }
    let bend: Vec<_> = curve(CURVE).collect();
    for i in [2, 7] {
        opening(s, between(bend[i], bend[i + 1]).0, 0.0);
    }
    for v in [5.3, 8.8, 12.3] {
        opening(s, self::right(HUB[0] + CURVE), v);
    }
}
