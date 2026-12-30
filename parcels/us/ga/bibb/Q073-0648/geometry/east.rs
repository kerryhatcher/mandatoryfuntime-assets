// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The east end: the wide brick walk from Magnolia Street, the little pump house sunk in the slope, the pole with its
//! cabinets in a ring of boulders, and the way on to the long stair.

use super::{
    stonework::{STONES, boulder},
    *,
};
use crate::outdoors::rect;

/// The brick walk from Magnolia Street, and the narrow one to the round floor in the garden east of it.
pub const WALK: &[Vec2] = &[
    vec2(-796.0, 364.3),
    vec2(-795.0, 369.0),
    vec2(-793.5, 374.0),
    vec2(-792.2, 378.5),
    vec2(-790.8, 383.5),
    vec2(-789.6, 388.0),
    vec2(-788.6, 393.5),
];
pub const SIDE_WALK: &[Vec2] = &[
    vec2(-793.4, 370.0),
    vec2(-788.5, 368.9),
    vec2(-785.0, 367.6),
    vec2(-782.6, 367.7),
];
/// From its end to the long stair, and along the wall between the two flights.
pub const TO_STAIR: &[Vec2] = &[
    vec2(-788.6, 393.5),
    vec2(-787.4, 397.0),
    vec2(-786.45, 399.5),
];
const BETWEEN: &[Vec2] = &[
    vec2(-785.35, 403.1),
    vec2(-783.8, 407.8),
    vec2(-781.82, 413.45),
];
pub const TOP_LANDING: &[Vec2] = &[vec2(-779.82, 420.75), vec2(-779.21, 423.0)];
const WIDE: f32 = 2.7;

/// The pump house: its walls, the height of its roof, and of the ground before its door.
pub const HOUSE: [f32; 4] = [-796.4, 390.1, -793.0, 392.2];
const ROOF: f32 = 24.5;
const SILL: f32 = 22.75;
/// The bricks before its door, which are sunk a step.
const APRON: [f32; 4] = [-792.8, 390.45, -791.4, 391.85];

/// The street lamps along the pavement of the avenue: a globe like an acorn on a fluted post.
const LAMPS: [Vec2; 2] = [vec2(-796.5, 422.3), vec2(-822.8, 426.6)];
const POLE: Vec2 = vec2(-794.6, 395.4);
/// The clipped shrubs in a row along the walk, and how large.
const ROW: [(Vec2, f32); 7] = [
    (vec2(-793.4, 366.1), 0.5),
    (vec2(-792.8, 367.2), 0.5),
    (vec2(-792.7, 368.3), 0.42),
    (vec2(-792.6, 369.3), 0.42),
    (vec2(-792.2, 371.1), 0.45),
    (vec2(-792.5, 372.2), 0.6),
    (vec2(-790.0, 377.6), 1.1),
];
/// The black fence by the garden, down from the walk.
const FENCE: &[Vec2] = &[
    vec2(-788.2, 385.0),
    vec2(-787.4, 389.0),
    vec2(-784.4, 392.6),
    vec2(-782.6, 397.4),
];

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(wound(rect(APRON)), SILL)]
}

pub fn build(m: &mut Model) {
    let [x0, z0, x1, z1] = HOUSE;
    m.show(Mat::RealRubble, rect(HOUSE), SILL - 0.6, ROOF - 0.2);
    // The thick slab of the roof stands out all round, with earth on it.
    m.show(
        Mat::RealConcrete,
        rect([x0 - 0.22, z0 - 0.22, x1 + 0.28, z1 + 0.22]),
        ROOF - 0.2,
        ROOF,
    );
    m.show(
        Mat::RealLitter,
        rect([x0, z0, x1 - 0.2, z1]),
        ROOF,
        ROOF + 0.05,
    );
    // The door of boards, in a frame.
    let middle = (z0 + z1) / 2.0;
    m.show(
        Mat::BrownShingle,
        rect([x1, middle - 0.55, x1 + 0.05, middle + 0.55]),
        SILL,
        ROOF - 0.26,
    );
    m.show(
        Mat::OakFloor,
        rect([x1 + 0.05, middle - 0.46, x1 + 0.08, middle + 0.46]),
        SILL + 0.03,
        ROOF - 0.34,
    );
    m.floor(rect(APRON), SILL, 0.1, Mat::RealPaving, Mat::RealPaving);
    let [a0, b0, a1, b1] = APRON;
    for b in [b0, b1] {
        m.show(
            Mat::RealRubble,
            rect([a0, b - 0.12, a1, b + 0.12]),
            SILL - 0.4,
            map::ground(vec2(a0, b)).max(map::ground(vec2(a1, b))) + 0.1,
        );
    }
    m.show(
        Mat::RedBrick,
        rect([a1 - 0.02, b0, a1 + 0.12, b1]),
        SILL - 0.3,
        map::ground(vec2(a1, middle)) + 0.03,
    );
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay_real(tile, Mat::RealPaving, PLAIN, WALK, WIDE, 3);
    s.lay_real(tile, Mat::RealPaving, PLAIN, SIDE_WALK, 0.95, 2);
    s.lay_real(
        tile,
        Mat::RealPaving,
        PLAIN,
        &[vec2(-789.2, 391.1), vec2(-791.3, 391.15)],
        1.3,
        2,
    );
    s.lay_real(tile, Mat::RealConcrete, PLAIN, TO_STAIR, 1.5, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, BETWEEN, 1.5, 2);
    s.lay_real(tile, Mat::RealConcrete, PLAIN, TOP_LANDING, 1.72, 2);
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = HOUSE;
    // Stones in the front and in the sides, as far as the slope leaves them free.
    for (a, b, out) in [
        (vec2(x1, z0), vec2(x1, z1), Vec2::X),
        (vec2(x0, z0), vec2(x1, z0), Vec2::NEG_Y),
        (vec2(x1, z1), vec2(x0, z1), Vec2::Y),
    ] {
        let count = (a.distance(b) / 0.38) as usize;
        for (i, row) in (0..count).flat_map(|i| (0..6).map(move |row| (i, row))) {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            let y = SILL + 0.12 + row as f32 * 0.27;
            let door = out == Vec2::X && (p.y - (z0 + z1) / 2.0).abs() < 0.72;
            if door || y < map::ground(p + out * 0.3) - 0.1 && out != Vec2::X {
                continue;
            }
            let rgb = STONES[(s.random() * 5.0) as usize % 5];
            let size = Vec3::new(0.3 + 0.08 * s.random(), 0.2 + 0.06 * s.random(), 0.12);
            s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
                batch.block(Vec3::new(p.x, y, p.y), Vec3::new(-out.y, 0.0, out.x), size)
            });
        }
    }
    for i in 0..9 {
        let p = vec2(
            x0 + 0.4 + (i % 3) as f32 * 1.05,
            z0 + 0.35 + (i / 3) as f32 * 0.7,
        );
        let size = 0.36 + 0.16 * s.random();
        s.mat(if i % 4 == 0 {
            Mat::FreshLeaf
        } else {
            Mat::DarkLeaf
        })
        .tuft(
            Vec3::new(p.x, ROOF + 0.05 + size * 0.6, p.y),
            Vec3::new(size * 1.25, size * 0.8, size * 1.25),
        );
    }
    s.group("east-hedge");
    // The shrub that the photo from above shows behind it.
    for (at, size) in [(vec2(-798.4, 390.3), 1.35), (vec2(-797.8, 392.4), 1.1)]
        .into_iter()
        .chain(ROW)
    {
        outdoors::shrub(s, at, size, Mat::DarkLeaf);
    }

    s.group("utility-pole");
    // Two grey cabinets on the pole, the pipe down from one of them, and boulders round its foot.
    for (x, wide) in [(-0.42, 0.5), (0.45, 0.62)] {
        s.mat(Mat::TowerWall).block(
            up(POLE + vec2(x, 0.12), 1.55),
            Vec3::X,
            Vec3::new(wide, 0.75, 0.32),
        );
        s.mat(Mat::Steel).block(
            up(POLE + vec2(x, 0.12), 1.94),
            Vec3::X,
            Vec3::new(wide + 0.06, 0.04, 0.38),
        );
    }
    s.mat(Mat::Steel).block(
        up(POLE + vec2(0.0, 0.16), 1.2),
        Vec3::X,
        Vec3::new(1.0, 0.06, 0.06),
    );
    s.mat(Mat::Steel).block(
        up(POLE + vec2(0.4, 0.2), 0.6),
        Vec3::X,
        Vec3::new(0.07, 1.2, 0.07),
    );
    for i in 0..11 {
        let turn = Vec2::from_angle(i as f32 * 0.571 + 0.2) * (1.25 + 0.35 * s.random());
        let size = 0.3 + 0.18 * s.random();
        boulder(s, up(POLE + turn, size * 0.3), size);
    }
    s.group("east-fence");
    outdoors::fence(s, FENCE, 1.1, (0.13, 0.02), Mat::Metal);

    for (index, at) in LAMPS.into_iter().enumerate() {
        s.group(format!("lamp-{:02}", index + 1));
        let batch = s.mat(Mat::Charcoal);
        batch.block(up(at, 0.3), Vec3::X, Vec3::new(0.3, 0.7, 0.3));
        batch.block(up(at, 1.75), Vec3::X, Vec3::new(0.11, 3.0, 0.11));
        batch.block(up(at, 3.27), Vec3::X, Vec3::new(0.24, 0.1, 0.24));
        batch.cone(up(at, 3.8), 0.12, 0.16);
        s.mat(Mat::LampWhite)
            .tuft(up(at, 3.56), Vec3::new(0.19, 0.27, 0.19));
    }

    s.group("marker");
    // An old marker post by the pavement, with a red plate.
    let post = vec2(-788.3, 421.8);
    s.mat(Mat::Stone)
        .block(up(post, 0.45), Vec3::X, Vec3::new(0.15, 0.95, 0.15));
    s.mat(Mat::RedCloth).block(
        up(post + vec2(0.0, 0.08), 0.62),
        Vec3::X,
        Vec3::new(0.1, 0.4, 0.012),
    );
}
