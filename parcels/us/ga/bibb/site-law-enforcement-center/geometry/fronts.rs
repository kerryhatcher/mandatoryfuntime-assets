//! The fronts at both streets, the white bands along the roofs, and what stands on them.

use glam::{Vec2, Vec3};

use super::*;

const WHITE: Ink = C(0xe9e7e0);
const PALE: Ink = C(0xc9c3b4);
const PANE: Ink = C(0x1d2329);
const UNIT: Ink = C(0xa3a48f);

/// A wall that looks away from Oglethorpe Street (`way` 1) or to it (-1), `v` metres out. Its own `u` runs to the viewer's right.
fn face(u: f32, v: f32, way: f32) -> Face {
    let at = FRAME.at(u, v);
    Face::new(
        Vec3::new(at.x, 0.0, at.y),
        Vec3::new(FRAME.v.x * way, 0.0, FRAME.v.y * way),
    )
}

/// The legs of the portal at Oglethorpe Street and of the balcony's sides.
const LEGS: [f32; 3] = [-46.9, -44.0, -41.1];

/// The posts under the roofs over the walks.
const POSTS: [[f32; 2]; 10] = [
    [-15.0, 37.4],
    [-8.0, 44.0],
    [-1.0, 50.8],
    [0.4, 58.0],
    [0.4, 64.2],
    [9.0, 64.2],
    [16.0, 64.2],
    [20.6, 41.0],
    [30.0, 36.0],
    [40.0, 36.0],
];

/// A band along the top of a wall, from `a` to `b` in the frame of the whole, with its outside to the left of the way.
fn band_along(s: &mut Scene, ink: Ink, line: &[[f32; 2]], low: f32, high: f32) {
    for pair in line.windows(2) {
        let [a, b] = [FRAME.at(pair[0][0], pair[0][1]), FRAME.at(pair[1][0], pair[1][1])];
        let way = (b - a).normalize();
        let f = Face::new(Vec3::new(a.x, 0.0, a.y), Vec3::new(way.y, 0.0, -way.x));
        // From outside, the way from `a` to `b` runs to the left.
        slab(s, ink, f, [-a.distance(b) - 0.05, 0.05], [low, high], [-0.3, 0.07]);
    }
}

pub fn draw(s: &mut Scene) {
    // The offices: a white band under the roof, and windows in white panels between brick.
    band_along(
        s,
        WHITE,
        &[
            [-55.6, -10.2],
            [-55.6, -18.0],
            [-57.3, -18.0],
            [-57.3, -30.2],
            [-27.2, -30.2],
            [-27.2, -18.0],
            [-28.6, -18.0],
            [-28.6, -10.2],
        ],
        18.6,
        19.95,
    );
    let f = face(0.0, -30.2, -1.0);
    for u in [-55.0, -52.6, -50.2, -48.3, -39.7, -37.4, -34.6, -31.8, -29.4] {
        slab(s, WHITE, f, [-u - 0.55, -u + 0.55], [11.2, 18.6], [0.0, 0.12]);
        slab(s, PANE, f, [-u - 0.28, -u + 0.28], [15.1, 17.9], [0.0, 0.15]);
        slab(s, PANE, f, [-u - 0.28, -u + 0.28], [11.7, 13.9], [0.0, 0.15]);
    }
    // The portal: a deep white frame on three legs, with glass behind it.
    let f = face(0.0, -35.3, -1.0);
    slab(s, WHITE, f, [40.8, 47.2], [18.4, 20.4], [-5.2, 0.0]);
    for u in LEGS {
        slab(s, WHITE, f, [-u - 0.3, -u + 0.3], [10.6, 18.4], [-0.6, 0.0]);
    }
    let f = face(0.0, -30.2, -1.0);
    slab(s, PANE, f, [41.2, 46.8], [11.1, 14.2], [0.0, 0.07]);
    slab(s, WHITE, f, [41.2, 46.8], [14.2, 16.0], [0.0, 0.1]);
    slab(s, PANE, f, [41.2, 46.8], [16.0, 18.4], [0.0, 0.07]);
    for u in [41.2, 42.6, 44.0, 45.4, 46.8] {
        slab(s, C(0x8a8d8c), f, [u - 0.05, u + 0.05], [11.1, 14.2], [0.0, 0.11]);
    }
    s.letters(
        Mat::Charcoal,
        "BIBB COUNTY",
        f.p(44.0, 15.45, 0.12),
        f.right,
        f.out,
        0.045,
    );
    s.letters(
        Mat::Charcoal,
        "LAW ENFORCEMENT CENTER",
        f.p(44.0, 14.8, 0.12),
        f.right,
        f.out,
        0.032,
    );
    // The hall at Hawthorne Street: a white band, and between the round corners a recess with a balcony over the door.
    band_along(s, WHITE, &[[-26.9, 43.2], [-26.9, 69.8]], 18.8, 20.0);
    band_along(s, WHITE, &[[-52.9, 69.8], [-52.9, 43.2]], 18.8, 20.0);
    let f = face(0.0, 69.8, 1.0);
    slab(s, WHITE, f, [-49.1, -30.5], [18.8, 20.0], [0.0, 0.07]);
    slab(s, C(0xc9cac8), f, [-43.0, -36.6], [10.4, 18.8], [0.0, 0.05]);
    slab(s, PANE, f, [-41.0, -38.6], [11.0, 13.2], [0.0, 0.09]);
    slab(s, WHITE, f, [-39.84, -39.76], [11.0, 13.2], [0.0, 0.12]);
    slab(s, PANE, f, [-41.0, -38.6], [15.6, 17.8], [0.0, 0.09]);
    slab(s, WHITE, f, [-44.4, -35.2], [14.1, 15.4], [0.0, 1.3]);
    // The newer jail at Oglethorpe Street: a roller door, doors and a grille, and the entrance on the side of the car park.
    let f = face(0.0, -47.0, -1.0);
    for (u, half, high, ink) in [
        (-68.6, 1.5, 3.6, C(0xc4c6c4)),
        (-64.4, 0.5, 2.2, PALE),
        (-62.8, 0.7, 2.6, C(0x55585a)),
        (-59.4, 0.5, 2.2, PALE),
    ] {
        let foot = crate::map::ground(FRAME.at(-u, -47.4)) - 0.05;
        slab(s, ink, f, [u - half, u + half], [foot, foot + high], [0.0, 0.05]);
    }
    let at = FRAME.at(50.0, -42.0);
    let f = Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(-FRAME.u.x, 0.0, -FRAME.u.y));
    let foot = crate::map::ground(FRAME.at(49.4, -42.0));
    slab(s, PANE, f, [-1.5, 1.5], [foot, foot + 2.5], [0.0, 0.06]);
    slab(s, C(0x8a8d8c), f, [-0.05, 0.05], [foot, foot + 2.5], [0.0, 0.1]);
    slab(s, WHITE, f, [-1.9, 1.9], [foot + 2.6, foot + 2.9], [0.0, 1.0]);
    s.letters(
        Mat::Charcoal,
        "BIBB COUNTY",
        f.p(0.0, foot + 5.0, 0.04),
        f.right,
        f.out,
        0.045,
    );
    s.letters(Mat::Charcoal, "JAIL", f.p(0.0, foot + 4.4, 0.04), f.right, f.out, 0.045);
    // Pale courses round the building between the two.
    band_along(s, PALE, &[[54.0, 62.5], [29.6, 62.5]], 16.9, 17.6);
    // Air conditioners and skylights, as the photo from above shows them.
    let mut lump = |ink: Ink, [u, v]: [f32; 2], [a, b]: [f32; 2], low: f32, high: f32| {
        prism_up(s, ink, &FRAME.rect([u - a, v - b, u + a, v + b]), low, high);
    };
    for (at, half, roof) in [
        ([33.0, -12.8], [1.1, 4.0], 18.8),
        ([45.2, -12.8], [1.1, 4.0], 18.8),
        ([33.2, 17.0], [1.1, 4.0], 18.8),
        ([46.0, 14.4], [1.1, 4.0], 18.8),
        ([64.2, -19.6], [1.4, 3.7], 15.5),
        ([75.8, 0.8], [1.1, 4.0], 15.5),
        ([71.5, 3.4], [1.1, 2.6], 15.5),
        ([70.2, 9.4], [1.5, 2.6], 15.5),
        ([81.8, -4.6], [0.8, 2.6], 15.5),
        ([-12.4, 32.0], [1.4, 1.4], 21.2),
    ] {
        lump(UNIT, at, half, roof - 0.05, roof + 1.7);
    }
    lump(C(0x8f9594), [68.8, -39.2], [3.0, 3.0], 15.45, 18.4);
    for u in [32.4, 36.4, 40.4, 44.4] {
        lump(PALE, [u, -25.2], [1.2, 0.6], 18.75, 19.05);
        lump(PALE, [u + 1.0, 26.2], [1.2, 0.6], 18.75, 19.05);
    }
    for v in [-20.6, -17.4, -12.7, -9.6, 11.0, 13.9, 18.4, 21.4] {
        lump(PALE, [28.8, v], [1.2, 0.6], 18.75, 19.05);
        lump(PALE, [49.0, v], [1.2, 0.6], 18.75, 19.05);
    }
    // The posts under the roofs over the walks.
    for [u, v] in POSTS {
        let p = FRAME.at(u, v);
        cube(
            s,
            M(Mat::Steel),
            [p.x - 0.05, p.x + 0.05],
            [crate::map::ground(p) - 0.2, 13.16],
            [p.y - 0.05, p.y + 0.05],
        );
    }
}

/// A box with an outline from above: its sides and its top.
fn prism_up(s: &mut Scene, paint: Ink, plan: &[[f32; 2]], low: f32, high: f32) {
    let middle = plan.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / plan.len() as f32;
    for i in 0..plan.len() {
        let [a, b] = [plan[i], plan[(i + 1) % plan.len()]].map(Vec2::from);
        let out = ((a + b) / 2.0 - middle).normalize();
        let half = a.distance(b) / 2.0;
        let mid = (a + b) / 2.0;
        panel(
            s,
            paint,
            Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(out.x, 0.0, out.y)),
            [-half, half],
            [low, high],
            0.0,
        );
    }
    let up: Vec<Vec3> = plan.iter().map(|p| Vec3::new(p[0], high, p[1])).collect();
    sheet3(s, paint, &up, Vec3::new(middle.x, high + 10.0, middle.y));
}
