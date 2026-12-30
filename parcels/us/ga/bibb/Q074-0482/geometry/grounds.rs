//! The car park round the back, its brick wall, the slab with the stair to the basement, the grass along the street and
//! the sign. Places are the map's own, read from the county aerial photo of 2025.

use super::*;
use crate::city::world::outdoors::{post_plan, rect};

/// The lane beside the building, and the yard behind it.
const ASPHALT: [[f32; 4]; 3] = [
    [-326.8, 384.7, -290.6, 391.6],
    [-302.2, 391.6, -290.6, 409.0],
    [-296.4, 409.0, -290.6, 417.2],
];
const SLAB: [f32; 4] = [-301.3, 409.2, -296.6, 416.9];
const WALK_BACK: [f32; 4] = [-301.2, 402.2, -296.2, 403.5];
const GRASS: [[f32; 4]; 2] = [[-324.5, 392.6, -322.3, 403.1], [-324.5, 406.5, -322.75, 417.2]];
/// The brick wall that holds the car park over the lot to the north, its top, and the piers on its low side.
const WALL: [f32; 4] = [-316.0, 384.25, -290.8, 384.55];
const WALL_TOP: f32 = 19.95;
const FENCE: [Vec2; 3] = [
    Vec2::new(-301.2, 409.05),
    Vec2::new(-296.5, 409.05),
    Vec2::new(-296.5, 416.2),
];
/// The wall round the stair down to the basement.
const STAIR: [f32; 4] = [-301.2, 412.0, -299.7, 416.3];
/// Air conditioners on the ground: where each stands and half its width.
const COOLERS: [([f32; 2], f32); 2] = [([-301.0, 393.8], 0.5), ([-300.1, 407.8], 0.45)];
const CARS: [(Vec2, f32); 5] = [
    (Vec2::new(-320.6, 386.6), 90.0),
    (Vec2::new(-312.8, 386.6), 90.0),
    (Vec2::new(-305.3, 386.6), 270.0),
    (Vec2::new(-296.0, 386.7), 90.0),
    (Vec2::new(-297.6, 404.8), 270.0),
];
/// The white sign on the grass.
const SIGN: [f32; 2] = [-323.9, 400.9];

pub fn build(m: &mut Model) {
    let [x0, z0, x1, z1] = WALL;
    m.solid(Mat::RedBrick, rect(WALL), 15.8, WALL_TOP);
    m.show(
        Mat::Concrete,
        rect([x0 - 0.04, z0 - 0.04, x1, z1 + 0.04]),
        WALL_TOP,
        WALL_TOP + 0.07,
    );
    for i in 0..9 {
        let x = -315.7 + 2.7 * i as f32;
        m.solid(
            Mat::RedBrick,
            rect([x - 0.25, z0 - 0.3, x + 0.25, z0]),
            15.8,
            WALL_TOP - 0.05,
        );
    }
    let [x0, z0, x1, z1] = STAIR;
    let low = map::ground(Vec2::new(x1 + 0.4, (z0 + z1) / 2.0));
    for wall in [
        [x0, z0, x1, z0 + 0.2],
        [x1 - 0.2, z0 + 0.2, x1, z1],
        [x0, z1 - 0.2, x1 - 0.2, z1],
    ] {
        m.solid(Mat::RedBrick, rect(wall), low - 1.0, low + 1.0);
    }
    m.solid(
        Mat::Charcoal,
        rect([x0, z0 + 0.2, x1 - 0.2, z1 - 0.2]),
        low - 1.0,
        low + 0.1,
    );
    for ([x, z], half) in COOLERS {
        let y = map::ground(Vec2::new(x, z));
        m.solid(
            Mat::PaintGrey,
            rect([x - half, z - half, x + half, z + half]),
            y - 0.3,
            y + 0.95,
        );
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for part in ASPHALT {
        s.lay(tile, Mat::Asphalt, &rect(part), 1);
    }
    s.lay(tile, Mat::Concrete, &rect(SLAB), 1);
    s.lay(tile, Mat::Concrete, &rect(WALK_BACK), 2);
    for part in GRASS {
        s.lay(tile, Mat::Lawn, &rect(part), 1);
    }
}

pub fn draw(s: &mut Scene) {
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    for ([x, z], half) in COOLERS {
        let y = map::ground(Vec2::new(x, z)) + 0.95;
        drum(
            s,
            C(0x26282a),
            [x, z],
            (y, half * 0.75),
            (y + 0.03, half * 0.75),
            14,
            0.0,
        );
    }
    outdoors::fence(s, &FENCE, 1.5, (0.12, 0.012), Mat::Metal);
    let y = map::ground(SIGN.into());
    let [x, z] = SIGN;
    cube(
        s,
        C(0xe4e2dc),
        [x - 0.17, x + 0.17],
        [y - 0.2, y + 0.85],
        [z - 0.5, z + 0.5],
    );
    // Low plants in the planter by the steps.
    let bed = SITE.plan([7.8, -0.95, 11.4, -0.15]);
    let (a, b) = (Vec2::from(bed[0]), Vec2::from(bed[2]));
    cube(
        s,
        C(0x3c2d22),
        [a.x.min(b.x), a.x.max(b.x)],
        [19.3, 19.33],
        [a.y.min(b.y), a.y.max(b.y)],
    );
    for i in 0..6 {
        let p = SITE.p3(8.1 + 0.6 * i as f32, 19.4, -0.55);
        s.mat(Mat::DarkLeaf).block(p, Vec3::X, Vec3::new(0.34, 0.3, 0.34));
    }
    for (i, u) in [22.2, 23.0, 23.7, 24.6].into_iter().enumerate() {
        let at = SITE.at(u, -0.4);
        for p in post_plan(at, 0.12) {
            let y = PARAPET - 0.08;
            s.mat(Mat::DarkLeaf)
                .block(Vec3::new(p[0], y, p[1]), Vec3::X, Vec3::new(0.12, 0.2, 0.12));
        }
        block(
            s,
            if i % 2 == 0 { C(0xc2402c) } else { C(0xd8893a) },
            Vec3::new(at.x, PARAPET + 0.1, at.y),
            Vec3::X,
            Vec3::splat(0.14),
        );
    }
}
