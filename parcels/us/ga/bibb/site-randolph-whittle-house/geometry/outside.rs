//! The boards, windows and door, the deep Doric beam round the top, the roofs and the chimneys.

use super::*;

pub fn draw(s: &mut Scene) {
    walls(s);
    let f = SITE.facing(HOUSE[1]);
    lantern(s, f.p(DOOR - 1.6, 40.7, 0.22), 41.2);
    lantern(s, f.p(DOOR + 1.6, 40.7, 0.22), 41.2);
    balcony(s, f);
    beam(s);
    roofs(s);
}

fn walls(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let (r, d) = (REAR, SHED);
    for (f, line, y) in [
        (SITE.left(r[0]), [-d[3], -r[3]], [38.6, 41.9]),
        (SITE.right(d[2]), [r[3], d[3]], [38.6, 41.9]),
        (SITE.behind(d[3]), [-d[2], -d[0]], [38.6, 41.6]),
    ] {
        clapboards(s, LINE, f, line, y, 0.17);
    }
    // Flat posts at the corners.
    for (f, u) in [
        (SITE.facing(v0), [u0, u0 + 0.7]),
        (SITE.facing(v0), [u1 - 0.52, u1]),
        (SITE.left(u0), [-v0 - 0.7, -v0]),
        (SITE.left(u0), [-v1, -v1 + 0.5]),
        (SITE.right(u1), [v0, v0 + 0.7]),
    ] {
        slab(s, WHITE, f, u, [FLOOR - 0.4, CAPS], [0.0, 0.06]);
        slab(s, SHADE, f, u, [CAPS - 0.3, CAPS - 0.12], [0.06, 0.1]);
    }
    let plain = Sash {
        panes: [3, 2],
        shutters: false,
        cornice: false,
    };
    let shed = SITE.behind(d[3]);
    window(s, &PAINT, shed, [-2.6, 0.45], [39.5, 41.0], plain);
    window(s, &PAINT, shed, [3.9, 0.35], [39.7, 41.0], plain);
    slab(
        s,
        WHITE,
        shed,
        [0.4, 1.6],
        [map::ground(SITE.at(-1.0, 21.8)), 40.95],
        [0.0, 0.05],
    );
    leaf(s, shed, [1.0, 0.45], [38.5, 40.8], [C(0x59605c), C(0x434946)]);
    window(s, &PAINT, SITE.right(d[2]), [19.5, 0.42], [39.6, 41.1], plain);
}

/// The small balcony over the front door, and the pair of narrow doors that opens on it.
fn balcony(s: &mut Scene, f: Face) {
    let floor = 42.65;
    for (y, d, half) in [
        ([floor - 0.14, floor], 1.0, 1.35),
        ([floor - 0.32, floor - 0.14], 0.85, 1.25),
        ([floor - 0.46, floor - 0.32], 0.55, 1.15),
    ] {
        slab(s, WHITE, f, [DOOR - half, DOOR + half], y, [0.0, d]);
    }
    let (a, b, v) = (DOOR - 1.27, DOOR + 1.27, HOUSE[1]);
    balusters(
        s,
        WHITE,
        &SITE,
        &[[a, v - 0.06], [a, v - 0.92], [b, v - 0.92], [b, v - 0.06]],
        floor,
    );
    for u in [a, b] {
        slab(s, WHITE, f, [u - 0.09, u + 0.09], [floor, floor + 0.92], [0.83, 1.01]);
    }
    slab(s, WHITE, f, [DOOR - 0.85, DOOR + 0.85], [45.1, 45.18], [0.0, 0.12]);
}

/// The beam: a plain band, a row of drops, upright grooves in threes, and a deep cornice. It goes round the main part.
fn beam(s: &mut Scene) {
    let [u0, _, u1, v1] = HOUSE;
    let mut line = vec![[REAR[0], v1], [u0, v1]];
    line.extend(porch::beam());
    line.push([u1, REAR[3]]);
    let taenia = CAPS + 0.62;
    for (paint, out, y) in [
        (WHITE, [-0.3, 0.02], [CAPS, taenia]),
        (SHADE, [-0.3, 0.1], [taenia, taenia + 0.07]),
        (WHITE, [-0.3, 0.02], [taenia + 0.07, EAVES - 0.32]),
        (WHITE, [0.0, 0.5], [EAVES - 0.32, EAVES - 0.18]),
        (SHADE, [0.0, 0.62], [EAVES - 0.18, EAVES - 0.1]),
        (WHITE, [0.0, 0.7], [EAVES - 0.1, EAVES]),
    ] {
        SITE.run(s, paint, &line, out, y);
    }
    for w in line.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        let count = ((half * 2.0 / 1.35).round() as usize).max(1);
        for i in 0..=count {
            let u = (-half + i as f32 * half * 2.0 / count as f32).clamp(-half + 0.27, (half - 0.27).max(0.27 - half));
            for k in -1..=1 {
                let u = u + k as f32 * 0.16;
                slab(
                    s,
                    WHITE,
                    f,
                    [u - 0.06, u + 0.06],
                    [taenia + 0.07, EAVES - 0.32],
                    [0.02, 0.07],
                );
            }
            for k in 0..5 {
                let u = u + (k as f32 - 2.0) * 0.1;
                slab(s, WHITE, f, [u - 0.03, u + 0.03], [taenia - 0.09, taenia], [0.02, 0.07]);
            }
        }
    }
}

fn roofs(s: &mut Scene) {
    let [u0, _, u1, v1] = HOUSE;
    let slate = C(0x75777b);
    let tin = C(0xd9d7d0);
    let (front, back) = (-1.25, v1 + 0.68);
    let edge = [u0 - 0.68, front, u1 + 0.68, back];
    // White gutters built into the eaves, then the four slopes.
    SITE.hip(
        s,
        tin,
        edge,
        [edge[0] + 0.7, front + 0.7, edge[2] - 0.7, back - 0.7],
        [EAVES + 0.004, EAVES + 0.05],
    );
    let peak = [-0.2, 7.0, 0.2, 7.4];
    SITE.hip(
        s,
        slate,
        [edge[0] + 0.65, front + 0.65, edge[2] - 0.65, back - 0.65],
        peak,
        [EAVES + 0.02, 50.45],
    );
    let portico = porch::beam();
    let (a, b) = (portico[2], portico[3]);
    SITE.slope(
        s,
        [tin, WHITE],
        &[
            [a[0] - 0.68, EAVES + 0.006, a[1] - 0.68],
            [b[0] + 0.68, EAVES + 0.006, b[1] - 0.68],
            [b[0] + 0.68, EAVES + 0.12, front + 0.75],
            [a[0] - 0.68, EAVES + 0.12, front + 0.75],
        ],
    );
    SITE.slope(
        s,
        [tin, WHITE],
        &[
            [REAR[0] - 0.35, 47.5, v1 - 0.2],
            [REAR[2] + 0.35, 47.5, v1 - 0.2],
            [REAR[2] + 0.35, 46.85, REAR[3] + 0.35],
            [REAR[0] - 0.35, 46.85, REAR[3] + 0.35],
        ],
    );
    SITE.slope(
        s,
        [C(0x9b9a96), WHITE],
        &[
            [SHED[0] - 0.35, 42.8, SHED[1]],
            [SHED[2] + 0.35, 42.8, SHED[1]],
            [SHED[2] + 0.35, 41.95, SHED[3] + 0.4],
            [SHED[0] - 0.35, 41.95, SHED[3] + 0.4],
        ],
    );
    // What closes the ends of the two lower roofs.
    for (u, r, y) in [
        (REAR[0], REAR, [46.9, 47.44, 46.88]),
        (SHED[0], SHED, [41.9, 42.74, 42.0]),
        (SHED[2], SHED, [41.9, 42.74, 42.0]),
    ] {
        let shape = [[r[1], y[0]], [r[3], y[0]], [r[3], y[2]], [r[1], y[1]]];
        if u > 0.0 {
            poly(s, WHITE, SITE.right(u), &shape, 0.004);
        } else {
            poly(s, WHITE, SITE.left(u), &shape.map(|[u, v]| [-u, v]), 0.004);
        }
    }
    // A slatted dormer at the back lets the attic breathe.
    let f = SITE.behind(12.4);
    let u = -0.4;
    prism(
        s,
        WHITE,
        f,
        &[
            [u - 0.75, 48.2],
            [u + 0.75, 48.2],
            [u + 0.75, 49.5],
            [u, 49.95],
            [u - 0.75, 49.5],
        ],
        [-3.0, 0.0],
    );
    for i in 0..7 {
        let y = 48.72 + i as f32 * 0.11;
        slab(s, SHADE, f, [u - 0.55, u + 0.55], [y, y + 0.05], [0.0, 0.03]);
    }
    for way in [-1.0, 1.0] {
        let corners = [
            f.p(u + way * 0.95, 49.42, 0.2),
            f.p(u, 49.99, 0.2),
            f.p(u, 49.99, -3.0),
            f.p(u + way * 0.95, 49.42, -3.0),
        ];
        sheet3(s, slate, &corners, corners[0] + Vec3::Y * 900.0);
        sheet3(
            s,
            WHITE,
            &corners.map(|p| p - Vec3::Y * 0.03),
            corners[0] - Vec3::Y * 900.0,
        );
    }
    for [u, v] in [[7.05, 5.6], [7.05, 11.7], [-7.2, 5.0], [-7.2, 11.3]] {
        SITE.chimney(s, C(0x7c4a3e), [u, v], [0.32, 0.5], [47.2, 51.2]);
    }
}
