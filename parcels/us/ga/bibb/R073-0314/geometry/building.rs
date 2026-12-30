//! Draws the museum: the walls from `plan.rs`, the porches, the dome, and then the rooms and what is in them.

use std::f32::consts::PI;

use crate::city::world::masonry::Face;

use super::{plan::*, *};

/// How deep the strips of a floor or ceiling are cut, for the eye.
const SEEN: f32 = 0.1;

/// A place in the block, from a place on the plan and a height above the ground floor.
fn spot(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(MIDDLE.x + p.x, base() + y, MIDDLE.y + p.y)
}

fn flat(way: Vec2) -> Vec3 {
    Vec3::new(way.x, 0.0, way.y)
}

/// A box on a rectangle of the plan.
fn cube(s: &mut Scene, mat: Mat, [x0, z0, x1, z1]: [f32; 4], y0: f32, y1: f32) {
    let middle = spot(Vec2::new(x0 + x1, z0 + z1) / 2.0, (y0 + y1) / 2.0);
    s.mat(mat).block(middle, Vec3::X, Vec3::new(x1 - x0, y1 - y0, z1 - z0));
}

/// A box along a level line, `thick` across.
fn slab(s: &mut Scene, mat: Mat, a: Vec2, b: Vec2, thick: f32, (y0, y1): (f32, f32)) {
    if y1 - y0 < 0.005 || a.distance(b) < 0.005 {
        return;
    }
    let middle = spot((a + b) / 2.0, (y0 + y1) / 2.0);
    s.mat(mat).block(
        middle,
        flat((b - a).normalize()),
        Vec3::new(a.distance(b), y1 - y0, thick),
    );
}

/// A straight bar between two places.
fn bar(s: &mut Scene, mat: Mat, from: Vec3, to: Vec3, thick: f32) {
    let along = (to - from).normalize();
    let square = if along.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
    let up = (square - along * square.dot(along)).normalize();
    s.mat(mat)
        .tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), thick, thick));
}

/// A flat four-sided face, seen from the side that `towards` is on.
fn face(s: &mut Scene, mat: Mat, corners: [Vec3; 4], towards: Vec3) {
    let normal = (corners[1] - corners[0])
        .cross(corners[2] - corners[0])
        .normalize_or_zero();
    let normal = if normal == Vec3::ZERO {
        (corners[2] - corners[0])
            .cross(corners[3] - corners[0])
            .normalize_or(Vec3::Y)
    } else {
        normal
    };
    let middle = corners.into_iter().sum::<Vec3>() / 4.0;
    let normal = if normal.dot(towards - middle) < 0.0 {
        -normal
    } else {
        normal
    };
    s.mat(mat).triangle([corners[0], corners[1], corners[2]], normal);
    s.mat(mat).triangle([corners[0], corners[2], corners[3]], normal);
}

/// The level pieces of a surface at `y`, seen from above or from below.
fn surface(s: &mut Scene, mat: Mat, pieces: &[[Vec2; 4]], y: f32, up: bool) {
    let normal = if up { Vec3::Y } else { Vec3::NEG_Y };
    for piece in pieces {
        let c = piece.map(|p| spot(p, y));
        s.mat(mat).triangle([c[0], c[1], c[2]], normal);
        s.mat(mat).triangle([c[0], c[2], c[3]], normal);
    }
}

fn turns(count: usize) -> impl Iterator<Item = (f32, f32)> {
    (0..count).map(move |i| (i as f32 * 360.0 / count as f32, (i + 1) as f32 * 360.0 / count as f32))
}

/// How one side of a run of wall is painted.
fn walls(s: &mut Scene, runs: &[Run], near: bool) {
    for run in runs {
        if run.sides[1] == Mat::Gold {
            wall(s, run, near)
        } else {
            ()
        }
    }
}

fn wall(s: &mut Scene, run: &Run, near: bool) {
    let outside = run.sides[1] == Mat::Gold;
    for (s0, s1, low, high) in run.pieces() {
        // Stretched a little, so that the pieces of a curve close up.
        let (e0, e1) = (
            if s0 == 0.0 { s0 - run.thick * 0.4 } else { s0 },
            if s1 == run.length() { s1 + run.thick * 0.4 } else { s1 },
        );
        for (mat, side) in [(run.sides[0], 1.0), (run.sides[1], -1.0)] {
            if !near && side > 0.0 {
                continue;
            }
            let [_, _, b, a] = run.part(e0, e1, 0.0, side * run.thick / 4.0);
            let (a, b) = (
                a - run.along().perp() * side * run.thick / 8.0,
                b - run.along().perp() * side * run.thick / 8.0,
            );
            // The outer skin stops short of the corners, so that it does not show indoors.
            slab(
                s,
                mat,
                a + run.along().perp() * side * run.thick / 4.0,
                b + run.along().perp() * side * run.thick / 4.0,
                run.thick / 2.0,
                (low, high),
            );
            // The wooden base of the walls indoors.
            let floor = if low < 0.0 {
                0.0
            } else if low == JOINT {
                UPPER
            } else {
                low
            };
            if near && !(outside && side < 0.0) && (low <= floor) && high > floor + 0.2 {
                let off = run.along().perp() * side * (run.thick / 2.0 + 0.008);
                let [a, b, ..] = run.part(s0, s1, 0.0, 0.0);
                slab(s, Mat::Maroon, a + off, b + off, 0.016, (floor, floor + 0.14));
            }
        }
    }
    for gap in &run.gaps {
        let (s0, s1) = (gap.at - gap.width / 2.0, gap.at + gap.width / 2.0);
        let [a, b, ..] = run.part(s0, s1, 0.0, 0.0);
        let deep = run.thick + 0.06;
        if gap.fill == Fill::Open {
            continue;
        }
        // The wooden frame.
        for (p, q) in [(s0 - 0.07, s0), (s1, s1 + 0.07)] {
            let [p, q, ..] = run.part(p, q, 0.0, 0.0);
            slab(s, Mat::Pine, p, q, deep, (gap.sill, gap.head));
        }
        slab(s, Mat::Pine, a, b, deep, (gap.head, gap.head + 0.09));
        match gap.fill {
            Fill::Window => {
                // From afar a window is dark.
                let glass = if near { Mat::ClearGlass } else { Mat::Glass };
                slab(s, glass, a, b, 0.02, (gap.sill, gap.head));
                slab(s, Mat::Pine, a, b, deep, (gap.sill - 0.08, gap.sill));
                if near {
                    let rail = gap.sill + (gap.head - gap.sill) * 0.72;
                    slab(s, Mat::Pine, a, b, 0.09, (rail - 0.03, rail + 0.03));
                    if gap.width > 1.0 {
                        let [p, q, ..] = run.part(gap.at - 0.025, gap.at + 0.025, 0.0, 0.0);
                        slab(s, Mat::Pine, p, q, 0.08, (gap.sill, gap.head));
                    }
                }
            }
            Fill::Door(leaf) if !near => slab(
                s,
                if leaf.glazed { Mat::Glass } else { Mat::Pine },
                a,
                b,
                0.05,
                (gap.sill, gap.head),
            ),
            // The light over a door.
            Fill::Door(_) => {
                slab(
                    s,
                    Mat::ClearGlass,
                    a,
                    b,
                    0.02,
                    (gap.sill + 2.35, gap.head.max(gap.sill + 2.36)),
                );
            }
            Fill::Open => {}
        }
    }
}

/// The oval dome on its ring of glass, with a raised rib every sixteenth of the way round.
fn dome(s: &mut Scene) {
    const SIDES: usize = 32;
    const RINGS: usize = 7;
    const RADIUS: f32 = 13.8;
    const BASE: f32 = 13.2;
    const RISE: f32 = 7.4;
    let corner = |i: usize, radius: f32, y: f32| spot(Vec2::from_angle(i as f32 * 2.0 * PI / SIDES as f32) * radius, y);
    for i in 0..SIDES {
        let out = (corner(i, 1.0, 0.0) + corner(i + 1, 1.0, 0.0)) / 2.0 - spot(Vec2::ZERO, 0.0);
        let out = out.with_y(0.0).normalize();
        for (low, high, mat, wide) in [
            (11.7, 12.2, Mat::Charcoal, 0.15),
            (12.2, 13.0, Mat::Glass, 0.0),
            (13.0, BASE, Mat::Charcoal, 0.3),
        ] {
            let r = RADIUS + wide;
            s.mat(mat).quad(
                [
                    corner(i, r, low),
                    corner(i + 1, r, low),
                    corner(i + 1, r, high),
                    corner(i, r, high),
                ],
                out,
            );
            s.mat(Mat::Charcoal).quad(
                [
                    corner(i, RADIUS, high),
                    corner(i + 1, RADIUS, high),
                    corner(i + 1, r, high),
                    corner(i, r, high),
                ],
                Vec3::Y,
            );
        }
        for level in 0..RINGS {
            let [(r0, y0), (r1, y1)] = [level, level + 1].map(|level| {
                let (sin, cos) = (level as f32 / RINGS as f32 * PI / 2.0).sin_cos();
                (RADIUS * cos, BASE + RISE * sin)
            });
            let panel = [
                corner(i, r0, y0),
                corner(i + 1, r0, y0),
                corner(i + 1, r1, y1),
                corner(i, r1, y1),
            ];
            let normal = (out * (y1 - y0) + Vec3::Y * (r0 - r1)).normalize();
            // Neighbouring gores differ a little, like the strands of a woven basket.
            s.mat(if i / 2 % 2 == 0 { Mat::Charcoal } else { Mat::Shingle })
                .quad(panel, normal);
            if i % 2 == 0 {
                let (from, to) = (panel[0] + normal * 0.08, panel[3] + normal * 0.08);
                let along = (to - from).normalize();
                let up = (normal - along * normal.dot(along)).normalize();
                s.mat(Mat::Metal)
                    .tilted_block((from + to) / 2.0, along, up, Vec3::new(from.distance(to), 0.14, 0.16));
            }
        }
    }
}

/// A tall, narrow gabled roof from `from` to `to`, with glass in both its pointed ends.
fn gable(s: &mut Scene, from: Vec2, to: Vec2, half: f32, apex: f32) {
    let base = 12.7;
    let along = (to - from).normalize();
    let side = along.perp() * half;
    for way in [-1.0, 1.0] {
        let rim = side * way;
        let corners = [
            spot(from + rim, base),
            spot(to + rim, base),
            spot(to, apex),
            spot(from, apex),
        ];
        s.slope(Mat::Shingle, &corners);
    }
    for (end, out) in [(from, -along), (to, along)] {
        let out3 = flat(out);
        let [left, tip, right] = [spot(end - side, base), spot(end, apex), spot(end + side, base)];
        s.mat(Mat::Glass).triangle([left, tip, right], out3);
        // The bars of the window, and the dark frame round it.
        for (a, b, thick) in [(left, tip, 0.55), (tip, right, 0.55), (left, right, 0.3)] {
            bar(s, Mat::Charcoal, a + out3 * 0.1, b + out3 * 0.1, thick);
        }
        for share in [0.25_f32, 0.5, 0.75] {
            let p = end + side * (share * 2.0 - 1.0);
            let top = base + (apex - base) * (1.0 - (share * 2.0 - 1.0).abs());
            bar(
                s,
                Mat::Pine,
                spot(p, base) + out3 * 0.06,
                spot(p, top) + out3 * 0.06,
                0.1,
            );
        }
        for y in [15.0, 17.2] {
            let reach = side * (1.0 - (y - base) / (apex - base));
            bar(
                s,
                Mat::Pine,
                spot(end - reach, y) + out3 * 0.06,
                spot(end + reach, y) + out3 * 0.06,
                0.1,
            );
        }
    }
}

/// Everything above the walls, and the porches: what is the same from near and afar.
fn roofs(s: &mut Scene) {
    // The flat roof, which is open over the rotunda.
    let roof = floor_pieces([-47.8, -17.4, 27.8, 17.2], SEEN, |p| {
        let w = |r: Vec2| {
            if p.abs() < r.y {
                r.x * (1.0 - (p / r.y).powi(2)).sqrt()
            } else {
                0.0
            }
        };
        let mut holes = vec![(-w(DRUM), w(DRUM))];
        // The corners that the walls step back from.
        if p < -16.8 {
            holes.push((14.2, 27.8));
        }
        holes
    });
    surface(s, Mat::Shingle, &roof, PARAPET - 0.3, true);
    for run in runs()
        .iter()
        .filter(|run| run.sides[1] == Mat::Gold && run.high == PARAPET)
    {
        slab(s, Mat::Lemon, run.a, run.b, run.thick + 0.1, (PARAPET, PARAPET + 0.25));
    }
    dome(s);
    // Two gables cross over the dome: one faces the street and the back, one the two ends.
    gable(s, Vec2::new(0.0, -13.3), Vec2::new(0.0, 13.3), 5.2, 22.0);
    gable(s, Vec2::new(-13.3, 0.0), Vec2::new(13.3, 0.0), 4.8, 21.5);
    for p in [Vec2::new(-43.0, -13.0), Vec2::new(-43.0, -7.5)] {
        cube(
            s,
            Mat::Steel,
            [p.x - 1.8, p.y - 2.0, p.x + 1.8, p.y + 2.0],
            PARAPET - 0.3,
            PARAPET + 0.8,
        );
    }
    porches(s);
}

/// The front and the back: a band carried on four columns, two columns in the recess above, and the yard.
fn porches(s: &mut Scene) {
    for side in [-1.0_f32, 1.0] {
        let line = |z0: f32, z1: f32| [(z0 * side).min(z1 * side), (z0 * side).max(z1 * side)];
        let fill = |s: &mut Scene, mat, x0, x1, z0, z1, y0, y1| {
            let [a, b] = line(z0, z1);
            cube(s, mat, [x0, a, x1, b], y0, y1);
        };
        let (edge, wall) = if side < 0.0 { (17.55, 15.4) } else { (17.35, 15.0) };
        // The band, the soffit under it, and the ledge behind it, open over the vestibule's upper window.
        fill(s, Mat::Gold, -14.35, 14.35, edge - 0.3, edge, 3.3, 5.75);
        fill(s, Mat::Gold, -14.2, 14.2, wall, edge - 0.3, 3.3, 3.5);
        fill(s, Mat::Gold, -14.2, -10.6, wall, edge - 0.3, 3.5, 5.7);
        fill(s, Mat::Gold, 10.6, 14.2, wall, edge - 0.3, 3.5, 5.7);
        fill(s, Mat::Stone, -10.6, 10.6, wall, edge - 0.3, 5.6, 5.7);
        // The soffit and ledge over the recess of the vestibule.
        fill(s, Mat::Gold, -3.6, 3.6, 13.3, wall, 3.3, 3.5);
        fill(s, Mat::Stone, -3.6, 3.6, 12.9, wall, 5.6, 5.7);
        for x in PORCH_COLUMNS {
            let p = spot(Vec2::new(x, side * PORCH_LINE), 0.0);
            s.shaft(
                Mat::Putty,
                Vec2::new(p.x, p.z),
                (base() - 2.6, base() + 3.35),
                (0.6, 0.6),
            );
        }
        // The upper recess: a column on each side of its middle, and the wall above it.
        for x in [-3.66, 3.66] {
            let p = spot(Vec2::new(x, side * PORCH_LINE), 0.0);
            s.shaft(
                Mat::Putty,
                Vec2::new(p.x, p.z),
                (base() + 5.7, base() + 11.0),
                (0.55, 0.55),
            );
        }
        if side < 0.0 {
            fill(s, Mat::Gold, -10.6, 10.6, wall, edge, 10.9, PARAPET + 0.15);
        }
    }
    // The loading yard under the south-west corner: the underside of the hall, its posts, and the screen wall.
    cube(s, Mat::Stucco, [-47.8, 2.0, -33.0, 17.2], 5.3, 5.45);
    for x in [-47.3, -40.2] {
        cube(s, Mat::Steel, [x - 0.15, 16.6, x + 0.15, 16.9], -2.6, 5.3);
    }
    cube(s, Mat::Gold, [-47.8, 16.9, -40.2, 17.2], -2.6, 0.6);
}

/// The front: the name, the brick at the foot, and the louvres.
fn front(s: &mut Scene) {
    let f = base() - 0.2;
    let at = |x: f32, z: f32| Face::north(MIDDLE.x + x, MIDDLE.y + z, f);
    let face = at(0.0, -17.55);
    s.letters(
        Mat::Charcoal,
        "TUBMAN",
        face.at(0.0, 5.05, 0.02),
        face.right,
        face.out,
        0.17,
    );
    s.letters(
        Mat::Charcoal,
        "MUSEUM OF AFRICAN AMERICAN ART . HISTORY . CULTURE",
        face.at(0.0, 3.95, 0.02),
        face.right,
        face.out,
        0.052,
    );
    // Banded brick at the foot of the wings, round their windows.
    for (x0, x1, z) in [(-22.0, -14.2, -17.55), (14.2, 27.95, -16.95)] {
        for (low, high) in [(-0.6, 1.0), (2.6, 3.4)] {
            s.on_face(
                Mat::OrangeBrick,
                at((x0 + x1) / 2.0, z),
                0.0,
                (low, high),
                x1 - x0,
                0.0,
                0.08,
            );
        }
        for i in 0..5 {
            s.on_face(
                Mat::Maroon,
                at((x0 + x1) / 2.0, z),
                0.0,
                (-0.3 + 0.3 * i as f32, -0.2 + 0.3 * i as f32),
                x1 - x0,
                0.08,
                0.02,
            );
        }
    }
    s.on_face(Mat::Maroon, at(-40.4, -17.55), 0.0, (6.0, 10.3), 14.4, 0.0, 0.08);
    for i in 0..13 {
        let y = 6.15 + i as f32 * 0.32;
        s.on_face(Mat::Plum, at(-40.4, -17.55), 0.0, (y, y + 0.1), 14.4, 0.0, 0.18);
    }
}

/// The whole museum.
pub(super) fn contents(s: &mut Scene) {
    let runs = runs();
    walls(s, &runs, true);
    roofs(s);
    front(s);
    // The steps up to the back porch.
    for i in 0..12 {
        let z = BACK_STEPS[1] + (BACK_STEPS[3] - BACK_STEPS[1]) * i as f32 / 12.0;
        let top = back_ground() * (i + 1) as f32 / 13.0;
        cube(s, Mat::Concrete, [BACK_STEPS[0], z, BACK_STEPS[2], z + 0.26], -2.8, top);
    }
    cube(s, Mat::Concrete, [-14.2, 15.0, 14.2, 17.4], -2.8, -0.02);
    // The clerestory of the rotunda is seen from outside too.
    crown(s);
    yard_works(s);
    // What the windows and doors show while the rooms are not there.
    for run in runs.iter().filter(|run| run.sides[1] == Mat::Gold) {
        let behind = run.thick / 2.0 + 0.04;
        let [a, b, ..] = run.part(0.0, run.length(), behind, behind);
        s.dark_sheet(
            [MIDDLE + a, MIDDLE + b],
            -run.along().perp(),
            [base() + run.low, base() + run.high],
        );
    }
}

/// The steps of a flight or the slab of a ramp, from `bottom` under each, and the rails beside it.
fn flight(s: &mut Scene, run: &Flight, mat: Mat, solid: Option<f32>, rails: bool) {
    let along = run.head - run.foot;
    let side = along.normalize().perp() * run.width / 2.0;
    let (low, high) = run.rise;
    let point = |share: f32, aside: f32, y: f32| spot(run.foot + along * share + side * aside, y);
    let height = |share: f32| low + (high - low) * share;
    let count = if run.smooth {
        1
    } else {
        ((high - low) / 0.18).ceil().max(2.0) as usize
    };
    for i in 0..count {
        let (a, b) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
        let (y0, y1) = if run.smooth {
            (height(a), height(b))
        } else {
            (height(b), height(b))
        };
        face(
            s,
            mat,
            [
                point(a, -1.0, y0),
                point(a, 1.0, y0),
                point(b, 1.0, y1),
                point(b, -1.0, y1),
            ],
            point(a, 0.0, 99.0),
        );
        if !run.smooth {
            face(
                s,
                mat,
                [
                    point(a, -1.0, height(a)),
                    point(a, 1.0, height(a)),
                    point(a, 1.0, y0),
                    point(a, -1.0, y0),
                ],
                point(a - 1.0, 0.0, y0),
            );
        }
        for aside in [-1.0, 1.0] {
            let under = |share: f32| solid.unwrap_or(height(share) - run.thick);
            face(
                s,
                Mat::Concrete,
                [
                    point(a, aside, under(a)),
                    point(b, aside, under(b)),
                    point(b, aside, y1),
                    point(a, aside, y0),
                ],
                point((a + b) / 2.0, 3.0 * aside, y0),
            );
        }
    }
    let under = |share: f32| solid.unwrap_or(height(share) - run.thick);
    face(
        s,
        Mat::Concrete,
        [
            point(0.0, -1.0, under(0.0)),
            point(0.0, 1.0, under(0.0)),
            point(1.0, 1.0, under(1.0)),
            point(1.0, -1.0, under(1.0)),
        ],
        point(0.5, 0.0, -99.0),
    );
    face(
        s,
        Mat::Concrete,
        [
            point(1.0, -1.0, under(1.0)),
            point(1.0, 1.0, under(1.0)),
            point(1.0, 1.0, high),
            point(1.0, -1.0, high),
        ],
        point(2.0, 0.0, high),
    );
    if rails {
        for aside in [-0.94, 0.94] {
            bar(
                s,
                Mat::Steel,
                point(0.0, aside, low + 1.0),
                point(1.0, aside, high + 1.0),
                0.05,
            );
            for share in [0.0, 0.5, 1.0] {
                bar(
                    s,
                    Mat::Steel,
                    point(share, aside, height(share)),
                    point(share, aside, height(share) + 1.0),
                    0.04,
                );
            }
        }
    }
}

/// The loading yard and the back doors: the dock, its steps and ramp, their rails, and the rolled door.
fn yard_works(s: &mut Scene) {
    for run in yard() {
        let bottom = run.rise.0.min(run.rise.1) - 0.4;
        flight(s, &run, Mat::Concrete, Some(bottom), false);
    }
    let rail = |s: &mut Scene, a: Vec2, y0: f32, b: Vec2, y1: f32| {
        bar(s, Mat::Yellow, spot(a, y0 + 1.0), spot(b, y1 + 1.0), 0.06);
        for (p, y) in [(a, y0), (b, y1), ((a + b) / 2.0, (y0 + y1) / 2.0)] {
            bar(s, Mat::Yellow, spot(p, y), spot(p, y + 1.0), 0.06);
        }
    };
    rail(s, Vec2::new(-40.55, 5.25), 0.0, Vec2::new(-35.0, 5.25), 0.0);
    rail(
        s,
        Vec2::new(-34.85, 5.3),
        0.0,
        Vec2::new(-34.85, 16.4),
        outside(-34.05, 16.4),
    );
    for x in [-47.15, -45.85] {
        rail(s, Vec2::new(x, 2.2), 0.0, Vec2::new(x, 4.9), outside(-46.5, 4.9));
    }
    // Bumpers on the dock, and the big rolled door of receiving, which stays down.
    for x in [-39.5, -37.5, -35.5] {
        cube(s, Mat::Rubber, [x - 0.2, 5.28, x + 0.2, 5.42], -0.5, -0.05);
    }
    for i in 0..14 {
        let y = i as f32 * 0.22;
        for z in [1.82, 2.18] {
            cube(
                s,
                if i % 2 == 0 { Mat::Steel } else { Mat::PaintGrey },
                [-38.4, z - 0.03, -35.9, z + 0.03],
                y,
                y + 0.22,
            );
        }
    }
}

/// Above the upper floor: the drum, the clerestory with red mullions, and the cream underside of the dome with its
/// dark red trusses and four pointed windows.
fn crown(s: &mut Scene) {
    const SEGMENTS: usize = 48;
    let at = |t: f32, share: f32, y: f32| spot(Vec2::from_angle(t.to_radians()) * DRUM * share, y);
    let eye = spot(Vec2::ZERO, 8.0);
    let (drum, sill, head, top) = (UPPER_CEILING, 12.15, 13.25, 18.2);
    for (t0, t1) in turns(SEGMENTS) {
        let band = |s: &mut Scene, mat, share: f32, y0: f32, y1: f32| {
            face(
                s,
                mat,
                [
                    at(t0, share, y0),
                    at(t1, share, y0),
                    at(t1, share, y1),
                    at(t0, share, y1),
                ],
                eye,
            )
        };
        band(s, Mat::Trim, 1.0, drum, 10.3);
        face(
            s,
            Mat::Trim,
            [
                at(t0, 1.0, 10.3),
                at(t1, 1.0, 10.3),
                at(t1, 1.06, 10.3),
                at(t0, 1.06, 10.3),
            ],
            spot(Vec2::ZERO, 20.0),
        );
        band(s, Mat::Trim, 1.06, 10.3, sill);
        band(s, Mat::ClearGlass, 1.06, sill, head);
        bar(s, Mat::Maroon, at(t0, 1.05, sill), at(t0, 1.05, head), 0.12);
        bar(s, Mat::Maroon, at(t0, 1.05, sill), at(t1, 1.05, sill), 0.12);
        bar(s, Mat::Maroon, at(t0, 1.05, head), at(t1, 1.05, head), 0.16);
        // The dome.
        let level = |i: usize| {
            let (sin, cos) = (i as f32 / 5.0 * PI / 2.0).sin_cos();
            (1.06 * cos, head + (top - head) * sin)
        };
        for i in 0..5 {
            let ((r0, y0), (r1, y1)) = (level(i), level(i + 1));
            face(
                s,
                Mat::Butter,
                [at(t0, r0, y0), at(t1, r0, y0), at(t1, r1, y1), at(t0, r1, y1)],
                eye,
            );
            if (t0 / 15.0).fract() == 0.0 {
                bar(
                    s,
                    Mat::Trim,
                    at(t0, r0 * 0.99, y0 - 0.02),
                    at(t0, r1 * 0.99, y1 - 0.02),
                    0.1,
                );
            }
        }
    }
    // The white piers of the upper ring.
    for (t, _) in turns(8) {
        let p = at(t + 22.5, 0.98, 0.0);
        s.shaft(
            Mat::Trim,
            Vec2::new(p.x, p.z),
            (base() + drum, base() + head),
            (0.35, 0.35),
        );
    }
    for quarter in 0..4 {
        let t = quarter as f32 * 90.0;
        // The pointed window of a gable, and the truss that runs to it.
        let tip = at(t, 0.55, 17.0);
        let [left, right] = [at(t - 24.0, 1.04, head), at(t + 24.0, 1.04, head)];
        let normal = (eye - tip).normalize();
        s.mat(Mat::PaleBlue).triangle([left, tip, right], normal);
        for (a, b) in [(left, tip), (tip, right), (left, right), (tip, at(t, 0.85, head))] {
            bar(s, Mat::Maroon, a + normal * 0.08, b + normal * 0.08, 0.22);
        }
        for i in 0..5 {
            let point = |i: usize| {
                let (sin, cos) = (i as f32 / 5.0 * PI / 2.0).sin_cos();
                at(t, cos, head + (top - head) * sin - 0.35)
            };
            bar(s, Mat::Maroon, point(i), point(i + 1), 0.3);
        }
    }
}

/// A row of pictures: the first place, the step to the next, the way they face, how many, and their floor.
type Hung = ([f32; 2], [f32; 2], [f32; 2], usize, f32);
