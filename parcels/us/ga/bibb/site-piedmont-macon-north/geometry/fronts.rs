//! The entrance canopy, the piers and signs of the front, the car shelters and the flag.

use super::{
    blocks::{BRICK, LEDGE},
    *,
};

/// The canopy over the drive: its plan, and the heights of its underside and its top.
const CANOPY: [f32; 4] = [9.0, -2.0, 19.1, 20.2];
const CANOPY_HIGH: [f32; 2] = [60.0, 61.9];
/// The two shelters for cars behind the office buildings.
const SHELTERS: [[f32; 4]; 2] = [[-39.5, -96.0, -32.3, -38.0], [-53.5, -86.0, -46.3, -37.5]];
const FLAG: [f32; 2] = [27.0, -22.0];

/// A wall that looks out of the front, `u` metres out, with its middle at `v`.
fn front(u: f32, v: f32) -> Face {
    let at = FRAME.at(u, v);
    Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(FRAME.u.x, 0.0, FRAME.u.y))
}

fn canopy_posts() -> impl Iterator<Item = Vec2> {
    [0.6, 7.6, 14.0, 18.6].into_iter().map(|v| FRAME.at(17.6, v))
}

fn shelter_posts() -> impl Iterator<Item = Vec2> {
    SHELTERS.into_iter().flat_map(|[u0, v0, u1, v1]| {
        (0..8).map(move |i| FRAME.at((u0 + u1) / 2.0, v0 + 1.5 + i as f32 * (v1 - v0 - 3.0) / 7.0))
    })
}

fn box_in_frame(s: &mut Scene, paint: Ink, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2]) {
    let at = FRAME.at((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    block(
        s,
        paint,
        Vec3::new(at.x, (low + high) / 2.0, at.y),
        Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
        Vec3::new(u1 - u0, high - low, v1 - v0),
    );
}

pub fn draw(s: &mut Scene) {
    // Piers up the lower floors of the first office building, which divide its windows.
    let f = front(13.3, -35.85);
    let half = 17.65;
    for i in 0..=8 {
        let u = -half + 0.5 + (half * 2.0 - 1.0) * i as f32 / 8.0;
        slab(
            s,
            BRICK,
            f,
            [u - 0.35, u + 0.35],
            [55.5, if i % 4 == 0 { 67.0 } else { 62.8 }],
            [0.0, 0.3],
        );
    }
    for u in [-half, half] {
        slab(s, BRICK, f, [u - 0.5, u + 0.5], [55.5, 74.1], [-0.4, 0.5]);
        for y in [62.95, 67.15, 71.35] {
            slab(s, LEDGE, f, [u - 0.6, u + 0.6], [y - 0.02, y + 0.26], [-0.4, 0.62]);
        }
    }

    s.letters(
        Mat::Navy,
        "REDBUD BEND NORTH",
        f.p(4.0, 72.9, 0.06),
        f.right,
        f.out,
        0.082,
    );
    slab(s, M(Mat::Navy), f, [-1.3, -0.9], [72.35, 73.45], [0.0, 0.08]);
    // The tall slot of glass beside the tower.
    let f = front(8.3, -8.7);
    slab(s, M(Mat::Metal), f, [-2.6, 2.6], [57.0, 65.0], [0.0, 0.04]);
    for (i, k) in (0..4).flat_map(|i| (0..4).map(move |k| (i, k))) {
        let (u, y) = (-2.5 + i as f32 * 1.25, 57.1 + k as f32 * 1.95);
        let glass = if s.random() < 0.3 { M(Mat::LitWindow) } else { PANE };
        panel(s, glass, f, [u + 0.05, u + 1.2], [y, y + 1.85], 0.05);
    }
    // The dark glass of the hall under the canopy, between brick piers.
    let f = front(9.0, 10.0);
    panel(s, PANE, f, [-14.0, 14.0], [56.5, 60.0], 0.03);
    for i in 0..6 {
        let u = -13.8 + i as f32 * 5.5;
        slab(s, BRICK, f, [u - 0.4, u + 0.4], [56.0, 60.9], [0.0, 0.3]);
    }
    panel(s, M(Mat::LitWindow), f, [-2.2, 2.2], [56.5, 59.8], 0.05);
    for u in [-2.2, 0.0, 2.2] {
        slab(s, M(Mat::Metal), f, [u - 0.05, u + 0.05], [56.5, 59.8], [0.05, 0.1]);
    }
    // The canopy, cream with a band of blue.
    let [low, high] = CANOPY_HIGH;
    box_in_frame(s, LEDGE, CANOPY, [low, high]);
    let [u0, v0, u1, v1] = CANOPY;
    box_in_frame(
        s,
        C(0x5b4a3a),
        [u0, v0 - 0.12, u1 + 0.12, v1 + 0.12],
        [high, high + 0.12],
    );
    let f = front(u1, (v0 + v1) / 2.0);
    slab(
        s,
        C(0x24407c),
        f,
        [-(v1 - v0) / 2.0 + 0.4, (v1 - v0) / 2.0 - 0.4],
        [low + 0.08, low + 0.95],
        [0.0, 0.05],
    );
    s.letters(
        Mat::Trim,
        "MAIN ENTRANCE",
        f.p(1.0, low + 0.52, 0.06),
        f.right,
        f.out,
        0.09,
    );
    for p in canopy_posts() {
        let y = map::ground(p);
        let along = Vec3::new(FRAME.u.x, 0.0, FRAME.u.y);
        block(
            s,
            BRICK,
            Vec3::new(p.x, (y - 0.3 + low) / 2.0, p.y),
            along,
            Vec3::new(0.9, low - y + 0.3, 0.9),
        );
        block(
            s,
            LEDGE,
            Vec3::new(p.x, low - 0.3, p.y),
            along,
            Vec3::new(1.5, 0.6, 1.2),
        );
    }
    // The sign of the office building, beside the entrance.
    let f = front(14.6, -58.2);
    s.letters(
        Mat::Navy,
        "440 CHARTER BLVD",
        f.p(0.0, 61.0, 0.03),
        f.right,
        f.out,
        0.075,
    );
    // The shelters follow the slope of the ground.
    for [u0, v0, u1, v1] in SHELTERS {
        let y = |v: f32| map::ground(FRAME.at((u0 + u1) / 2.0, v)) + 2.7;
        for i in 0..8 {
            let (a, b) = (v0 + (v1 - v0) * i as f32 / 8.0, v0 + (v1 - v0) * (i + 1) as f32 / 8.0);
            let at = |u: f32, v: f32, drop: f32| {
                let p = FRAME.at(u, v);
                Vec3::new(p.x, y(v) - drop, p.y)
            };
            for (drop, sky) in [(0.0, 500.0), (0.1, -500.0)] {
                sheet3(
                    s,
                    M(Mat::Roof),
                    &[at(u0, a, drop), at(u1, a, drop), at(u1, b, drop), at(u0, b, drop)],
                    at(u0, a, 0.0) + Vec3::Y * sky,
                );
            }
        }
    }
    for p in shelter_posts() {
        let y = map::ground(p);
        cube(
            s,
            M(Mat::Steel),
            [p.x - 0.1, p.x + 0.1],
            [y - 0.3, y + 2.7],
            [p.y - 0.1, p.y + 0.1],
        );
    }
    // The flag on the lawn, with shrubs in flower round it.
    let p = FRAME.at(FLAG[0], FLAG[1]);
    let y = map::ground(p);
    cube(
        s,
        M(Mat::Trim),
        [p.x - 0.07, p.x + 0.07],
        [y - 0.2, y + 12.0],
        [p.y - 0.07, p.y + 0.07],
    );
    let flag = Face::new(Vec3::new(p.x, y + 10.0, p.y), Vec3::new(FRAME.u.x, 0.0, FRAME.u.y));
    for i in 0..7 {
        let v = i as f32 * 0.24;
        slab(
            s,
            if i % 2 == 0 { C(0xa82f35) } else { C(0xe6e2d8) },
            flag,
            [0.08, 2.5],
            [v, v + 0.24],
            [-0.01, 0.01],
        );
    }
    slab(s, C(0x2a3a66), flag, [0.08, 1.05], [0.84, 1.68], [-0.016, 0.016]);
    for i in 0..6 {
        outdoors::shrub(s, p + Vec2::from_angle(i as f32 * 1.05) * 1.8, 0.75, Mat::Coral);
    }
}
