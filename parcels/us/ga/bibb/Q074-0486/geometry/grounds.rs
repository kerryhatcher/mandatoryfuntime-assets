//! The lawns, walks, hedges, brick sign and car park. Places are the map's own, read from the county aerial photo of 2025.

use super::*;
use crate::city::world::outdoors::{post_plan, rect, shrub, up};

/// The car park north of the church.
pub const LOT: [f32; 4] = [-370.5, 455.2, -340.6, 470.2];
const LAWNS: [[f32; 4]; 4] = [
    [-345.4, 472.0, -339.0, 478.6],
    [-344.0, 483.4, -339.0, 486.7],
    [-344.0, 488.2, -339.0, 495.4],
    [-377.0, 494.0, -350.0, 498.0],
];
/// Walks of concrete: from the front steps to the pavement, one beside the tall tower, and one along the car park.
const WALKS: [[f32; 4]; 4] = [
    [-340.6, 480.0, -338.6, 483.0],
    [-344.4, 486.8, -338.6, 488.1],
    [-347.0, 470.6, -338.8, 471.8],
    [-349.2, 496.6, -345.4, 498.2],
];
const SHRUBS: [([f32; 2], f32); 12] = [
    ([-343.9, 479.3], 0.85),
    ([-343.7, 484.0], 0.9),
    ([-343.9, 485.6], 0.75),
    ([-343.9, 489.4], 0.7),
    ([-343.9, 491.4], 0.6),
    ([-344.6, 493.2], 0.55),
    ([-339.6, 456.4], 0.7),
    ([-339.6, 458.2], 0.7),
    ([-339.6, 467.0], 0.7),
    ([-339.6, 468.7], 0.7),
    ([-339.6, 470.0], 0.6),
    ([-368.0, 496.2], 0.75),
];
/// The brick sign at the corner, and the way that it faces.
const SIGN: [f32; 2] = [-340.7, 493.9];
/// The bed of gravel along the south wall, and the wall that holds the lawn above it.
const BED: [f32; 4] = [-377.0, 490.4, -350.5, 493.7];
const HOLDS: [f32; 4] = [-377.0, 493.7, -356.8, 494.0];
/// The wide steps from the lawn down into the bed, at its east end.
const BED_STEPS: [f32; 4] = [-356.8, 493.0, -350.5, 494.0];
/// The low wall round the car park behind, and the kerb of the church's own along the walk.
const LOW_WALLS: [[f32; 4]; 2] = [[-383.8, 470.6, -383.5, 490.4], [-354.6, 470.2, -345.6, 470.45]];
/// Air conditioners: where each stands, half its length and depth, and its height.
const COOLERS: [([f32; 2], [f32; 2], f32); 4] = [
    ([-375.4, 492.3], [1.2, 0.6], 1.3),
    ([-378.1, 491.2], [0.4, 0.5], 0.9),
    ([-373.6, 469.5], [0.6, 0.5], 1.0),
    ([-373.3, 467.5], [0.4, 0.4], 0.8),
];
/// The narrow stair at the south-west corner: its foot, its head and the wall, and the height of its landing.
const BACK_STAIR: [[f32; 2]; 3] = [[-379.0, 497.6], [-379.0, 493.6], [-379.0, 489.4]];
const LANDING: f32 = 19.6;
const CARS: [(Vec2, f32); 2] = [(Vec2::new(-352.6, 467.5), 212.0), (Vec2::new(-344.2, 467.4), 212.0)];

/// What can be walked on or bumped into, and is drawn from the same parts.
pub fn build(m: &mut Model) {
    // The bed lies 1.2 to 2 m below the lawn, so the wall is cut into lengths that each follow the ground.
    let [x0, z0, x1, z1] = HOLDS;
    for i in 0..8 {
        let at = |i: usize| x0 + (x1 - x0) * i as f32 / 8.0;
        let top = map::ground(Vec2::new(at(i), z1 + 0.6)).max(map::ground(Vec2::new(at(i + 1), z1 + 0.6))) + 0.1;
        m.show(Mat::Concrete, rect([at(i), z0, at(i + 1), z1]), 14.6, top);
    }
    let [x0, z0, x1, z1] = BED_STEPS;
    let [foot, head] = [z0, z1].map(|z| Vec2::new((x0 + x1) / 2.0, z));
    outdoors::steps(
        m,
        foot,
        head,
        x1 - x0,
        [map::ground(foot), map::ground(head + Vec2::Y * 0.4)],
        Mat::Concrete,
    );
    for low in LOW_WALLS {
        let ground = rect(low)
            .into_iter()
            .map(|p| map::ground(p.into()))
            .fold(f32::MIN, f32::max);
        m.show(Mat::Concrete, rect(low), ground - 1.5, ground + 0.35);
    }
    for ([x, z], [w, d], tall) in COOLERS {
        let y = map::ground(Vec2::new(x, z));
        m.solid(
            Mat::Concrete,
            rect([x - w - 0.1, z - d - 0.1, x + w + 0.1, z + d + 0.1]),
            y - 0.5,
            y + 0.08,
        );
        m.solid(Mat::PaintGrey, rect([x - w, z - d, x + w, z + d]), y + 0.08, y + tall);
    }
    let [foot, head, wall] = BACK_STAIR.map(Vec2::from);
    let low = map::ground(foot);
    outdoors::steps(m, foot, head, 1.2, [low, LANDING], Mat::Metal);
    m.floor(Model::band(head, wall, 1.2), LANDING, 0.15, Mat::Metal, Mat::Metal);
    for side in [-0.6, 0.6] {
        let aside = Vec2::new(side, 0.0);
        outdoors::handrail(m, foot + aside, head + aside, [low, LANDING], Mat::Metal);
        outdoors::handrail(m, head + aside, wall + aside, [LANDING, LANDING + 0.001], Mat::Metal);
        for z in [head.y, wall.y + 0.2] {
            m.solid(
                Mat::Metal,
                post_plan(Vec2::new(foot.x + side, z), 0.06).to_vec(),
                14.5,
                LANDING - 0.15,
            );
        }
    }
    m.solid(
        Mat::Metal,
        Model::band(wall - Vec2::X * 0.6, wall + Vec2::X * 0.6, 0.06),
        LANDING,
        LANDING + 1.0,
    );
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &rect(LOT), 1);
    for lawn in LAWNS {
        s.lay(tile, Mat::Lawn, &rect(lawn), 1);
    }
    s.lay(tile, Mat::Mulch, &rect(BED), 1);
    for walk in WALKS {
        s.lay(tile, Mat::Concrete, &rect(walk), 2);
    }
    // Stalls straight along the north side, and slanting ones beside the church.
    for i in 0..10 {
        let x = -368.2 + 2.72 * i as f32;
        s.lay(tile, Mat::WhitePaint, &rect([x - 0.05, 455.4, x + 0.05, 460.6]), 2);
    }
    for i in 0..7 {
        let foot = Vec2::new(-367.0 + 3.9 * i as f32, 469.8);
        s.lay(
            tile,
            Mat::WhitePaint,
            &Model::band(foot, foot + Vec2::new(2.9, -4.4), 0.1),
            2,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for (p, heading) in CARS {
        s.car(p.into(), heading);
    }
    // The fans on top of the air conditioners.
    for ([x, z], [w, d], tall) in COOLERS {
        let y = map::ground(Vec2::new(x, z)) + tall;
        let fans = if w > 1.0 { vec![-w / 2.0, w / 2.0] } else { vec![0.0] };
        for u in fans {
            drum(s, C(0x26282a), [x + u, z], (y, d * 0.75), (y + 0.03, d * 0.75), 14, 0.0);
        }
    }
    for (p, size) in SHRUBS {
        shrub(s, p.into(), size, Mat::DarkLeaf);
    }
    let foot = up(SIGN.into(), 0.0).y;
    let [x, z] = SIGN;
    cube(
        s,
        C(0x8a5241),
        [x - 0.85, x + 0.85],
        [foot - 0.5, foot + 1.75],
        [z - 0.85, z + 0.85],
    );
    cube(
        s,
        C(0x75412f),
        [x - 0.92, x + 0.92],
        [foot + 1.75, foot + 1.88],
        [z - 0.92, z + 0.92],
    );
    for out in [Vec3::X, Vec3::Z] {
        let f = Face::new(Vec3::new(x, foot, z) + out * 0.85, out);
        slab(s, C(0xe4e2dc), f, [-0.55, 0.55], [0.35, 1.55], [0.0, 0.05]);
        for (i, line) in ["FIRST", "BAPTIST", "CHURCH"].into_iter().enumerate() {
            s.letters(
                Mat::Charcoal,
                line,
                f.p(0.0, 1.3 - 0.27 * i as f32, 0.056),
                f.right,
                f.out,
                0.02,
            );
        }
    }
}
