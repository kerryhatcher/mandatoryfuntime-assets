//! The terrace, the ramp to the take-out shop, the fences and the planting.

use glam::IVec2;

use super::{
    outdoors::{bench, fence, handrail, shrub, steps, up},
    *,
};

/// The landing at the door of the take-out shop.
pub const DECK: f32 = 27.6;
/// The ramp: from the sidewalk, round the corner room, to the landing.
const RAMP: [Vec2; 3] = [vec2(-835.0, 1250.4), vec2(-831.0, 1247.0), vec2(-831.0, 1245.2)];
const LANDING: [f32; 4] = [-831.6, 1243.0, -830.4, 1245.4];
/// The iron fence round the terrace, open at the west end.
const IRON_FENCE: [Vec2; 4] = [
    vec2(-844.4, 1249.8),
    vec2(-839.0, 1249.9),
    vec2(-837.5, 1248.6),
    vec2(-836.4, 1247.9),
];
/// The boards that hide the kitchen yard.
const SCREEN: [Vec2; 5] = [
    vec2(-848.0, 1230.0),
    vec2(-849.0, 1229.3),
    vec2(-849.0, 1222.2),
    vec2(-840.3, 1222.2),
    vec2(-840.3, 1230.2),
];
const BENCHES: [(Vec2, Vec2); 2] = [
    (vec2(-842.4, 1246.75), vec2(0.0, 1.0)),
    (vec2(-839.3, 1246.75), vec2(0.0, 1.0)),
];
const TREES: [(Vec2, f32); 1] = [(vec2(-841.6, 1248.9), 5.6)];
/// The hedge beside the ramp, on its low wall of blocks.
const HEDGE: [Vec2; 3] = [vec2(-833.2, 1250.4), vec2(-830.0, 1247.6), vec2(-829.7, 1245.6)];

pub fn build(m: &mut Model) {
    let wood = Mat::Buff;
    let low = map::ground(RAMP[0]);
    let half = low + (DECK - low) * 0.75;
    m.ramp(RAMP[0], RAMP[1], 1.15, low, half, 0.12, Mat::Concrete, wood);
    m.ramp(RAMP[1], RAMP[2], 1.15, half, DECK, 0.12, Mat::Concrete, wood);
    m.floor(outdoors::round(RAMP[1], 0.57, 10), half, 0.12, Mat::Concrete, wood);
    m.floor(rect(LANDING), DECK, 0.15, wood, wood);
    m.solid(wood, rect([-831.6, 1243.1, -830.37, 1246.8]), 25.0, DECK - 0.16);
    // Steps from the landing down to the driveway.
    let (head, foot) = (Vec2::new(-830.9, LANDING[1]), Vec2::new(-830.9, 1241.2));
    steps(m, foot, head, 0.95, [map::ground(foot), DECK], wood);
    handrail(
        m,
        foot + Vec2::X * 0.5,
        head + Vec2::X * 0.5,
        [map::ground(foot), DECK],
        wood,
    );
    m.solid(wood, rect([-830.45, 1243.1, -830.37, 1246.8]), DECK + 0.82, DECK + 0.92);
    let slope = (RAMP[1] - RAMP[0]).normalize();
    for side in [-0.6, 0.6] {
        let aside = slope.perp() * side;
        let end = if side < 0.0 {
            RAMP[1] + aside
        } else {
            RAMP[0].lerp(RAMP[1], 0.72) + aside
        };
        let top = if side < 0.0 { half } else { low + (half - low) * 0.72 };
        handrail(m, RAMP[0] + aside, end, [low, top], wood);
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(
        tile,
        Mat::Concrete,
        &[
            [-848.6, 1243.0],
            [-846.2, 1243.0],
            [-846.2, 1246.6],
            [-837.4, 1246.1],
            [-836.0, 1247.9],
            [-838.8, 1250.2],
            [-846.0, 1250.2],
            [-848.6, 1246.6],
        ],
        2,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[[-838.8, 1250.2], [-836.0, 1247.9], [-833.8, 1248.0], [-836.2, 1250.2]],
        1,
    );
    s.lay(tile, Mat::Concrete, &rect([-849.6, 1230.0, -847.8, 1243.0]), 2);
    // The lot behind.
    s.lay(tile, Mat::Asphalt, &rect([-849.0, 1212.0, -829.6, 1222.0]), 1);
    s.lay(tile, Mat::Asphalt, &rect([-840.2, 1222.0, -829.6, 1225.2]), 1);
    s.lay(tile, Mat::Concrete, &rect([-840.2, 1225.2, -830.0, 1227.8]), 1);
    for i in 0..7 {
        let x = -848.4 + i as f32 * 3.0;
        s.lay(tile, Mat::WhitePaint, &rect([x - 0.05, 1217.0, x + 0.05, 1222.0]), 3);
    }
}

pub fn draw(s: &mut Scene) {
    fence(s, &IRON_FENCE, 1.0, (0.13, 0.016), Mat::Metal);
    // Close boards.
    for (a, b) in outdoors::pieces(&SCREEN, 0.16) {
        let along = (b - a).normalize();
        s.mat(if (a.x + a.y).fract().abs() > 0.5 {
            Mat::Pine
        } else {
            Mat::Buff
        })
        .block(
            up((a + b) / 2.0, 1.0),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(0.15, 2.2, 0.03),
        );
    }
    // The pickets of the ramp, under its rails, on the side of the lawn.
    let slope = (RAMP[1] - RAMP[0]).normalize();
    let low = map::ground(RAMP[0]);
    let half = low + (DECK - low) * 0.75;
    let level = Vec3::new(slope.x, 0.0, slope.y);
    for (side, share) in [(-0.6, 1.0), (0.6, 0.72)] {
        let length = RAMP[0].distance(RAMP[1]) * share;
        let count = (length / 0.16) as usize;
        for i in 0..=count {
            let t = i as f32 / count as f32 * share;
            let p = RAMP[0].lerp(RAMP[1], t) + slope.perp() * side;
            let y = low + (half - low) * t;
            s.mat(Mat::Buff)
                .block(Vec3::new(p.x, y + 0.42, p.y), level, Vec3::new(0.06, 0.9, 0.03));
        }
    }
    for i in 0..16 {
        let z = 1243.15 + i as f32 * 0.24;
        s.mat(Mat::Buff)
            .block(Vec3::new(-830.41, DECK + 0.4, z), Vec3::X, Vec3::new(0.03, 0.9, 0.06));
    }
    // The sign on the ramp.
    let p = RAMP[0].lerp(RAMP[1], 0.14) - slope.perp() * 0.66;
    let out = -slope.perp();
    let f = Face::new(Vec3::new(p.x, low + 0.5, p.y), Vec3::new(out.x, 0.0, out.y));
    slab(s, C(0xe2dcc0), f, [-0.36, 0.36], [-0.24, 0.34], [0.0, 0.03]);
    for (i, line) in ["TAKE", "OUT", "SHOP"].into_iter().enumerate() {
        s.letters(
            Mat::Ivy,
            line,
            f.p(0.0, 0.29 - i as f32 * 0.15, 0.035),
            f.right,
            f.out,
            0.017,
        );
    }
    slab(s, M(Mat::Teal), f, [-0.28, 0.28], [-0.2, -0.16], [0.03, 0.035]);
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Charcoal);
    }
    // Crape myrtles, with several stems each.
    for (at, tall) in TREES {
        for i in 0..4 {
            let way = Vec2::from_angle(i as f32 * 1.6) * 0.5;
            let (a, b) = (up(at, 0.0), up(at, tall * 0.62) + Vec3::new(way.x, 0.0, way.y));
            let along = (b - a).normalize();
            let side = along.cross(Vec3::X).normalize();
            s.mat(Mat::Pine)
                .tilted_block((a + b) / 2.0, along, side, Vec3::new(a.distance(b), 0.08, 0.08));
        }
        for i in 0..6 {
            let way = Vec2::from_angle(i as f32 * 1.05) * if i == 0 { 0.0 } else { tall * 0.2 };
            s.mat(if i % 2 == 0 { Mat::DarkLeaf } else { Mat::FreshLeaf }).tuft(
                up(at, tall * (0.68 + 0.05 * (i % 3) as f32)) + Vec3::new(way.x, 0.0, way.y),
                Vec3::new(tall * 0.23, tall * 0.2, tall * 0.23),
            );
        }
    }
    for (a, b) in outdoors::pieces(&HEDGE, 0.45) {
        let (mid, along) = ((a + b) / 2.0, (b - a).normalize());
        s.mat(Mat::Stone).block(
            up(mid, 0.12),
            Vec3::new(along.x, 0.0, along.y),
            Vec3::new(0.42, 0.4, 0.95),
        );
        s.mat(Mat::FreshLeaf).tuft(up(mid, 0.72), Vec3::new(0.42, 0.5, 0.46));
        s.mat(Mat::Orange).tuft(
            up(mid, 1.02) + Vec3::new(along.y, 0.0, -along.x) * 0.2,
            Vec3::splat(0.07),
        );
    }
    for (x, z) in [(-847.2, 1247.6), (-847.9, 1248.5)] {
        shrub(s, Vec2::new(x, z), 0.35, Mat::FreshLeaf);
    }
}
