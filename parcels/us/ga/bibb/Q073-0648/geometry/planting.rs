// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The park's trees, palms, clipped shrubs and clumps of lilies.

use super::*;

/// Trees: place, radius of the crown, height, and leaves.
const TREES: [(Vec2, f32, f32, Mat); 26] = [
    // The great magnolias over the stream and the pool.
    (vec2(-828.2, 380.4), 6.5, 16.0, Mat::DarkLeaf),
    (vec2(-821.4, 375.6), 7.0, 17.0, Mat::DarkLeaf),
    (vec2(-877.0, 430.0), 7.2, 15.5, Mat::DarkLeaf),
    (vec2(-861.6, 432.6), 4.2, 10.0, Mat::DarkLeaf),
    (vec2(-806.2, 397.6), 4.0, 9.0, Mat::FreshLeaf),
    (vec2(-803.5, 413.0), 5.8, 14.0, Mat::DarkLeaf),
    (vec2(-815.8, 423.4), 7.0, 14.0, Mat::DarkLeaf),
    (vec2(-864.0, 418.4), 5.6, 14.0, Mat::FreshLeaf),
    (vec2(-877.0, 418.5), 6.6, 15.6, Mat::FreshLeaf),
    (vec2(-853.0, 430.0), 4.6, 9.0, Mat::FreshLeaf),
    (vec2(-796.0, 412.0), 4.4, 12.0, Mat::DarkLeaf),
    (vec2(-793.0, 398.0), 4.0, 10.0, Mat::FreshLeaf),
    (vec2(-889.0, 402.5), 2.8, 7.0, Mat::FreshLeaf),
    (vec2(-895.5, 402.0), 3.4, 8.0, Mat::OrangeLeaf),
    (vec2(-888.5, 416.5), 4.0, 8.0, Mat::FreshLeaf),
    (vec2(-872.5, 406.5), 3.0, 7.0, Mat::FreshLeaf),
    (vec2(-790.5, 416.0), 4.2, 11.0, Mat::DarkLeaf),
    // By the highest of the west steps. The lidar of 2018 has its crown, not its trunk, and the photo of 2025 shows the steps clear of it: the trunk
    // stands beside them, 1.1 m from the top of the crown.
    (vec2(-881.7, 397.4), 4.6, 12.7, Mat::FreshLeaf),
    // Small oaks that keep their brown leaves, and the leaning one with red leaves by the pump house.
    (vec2(-828.8, 406.8), 3.0, 7.5, Mat::OrangeLeaf),
    (vec2(-837.5, 394.6), 3.0, 8.5, Mat::OrangeLeaf),
    (vec2(-803.2, 399.6), 2.8, 5.5, Mat::RedLeaf),
    // Two young red ones on the lawn.
    (vec2(-799.2, 378.7), 0.8, 3.4, Mat::RedLeaf),
    (vec2(-796.5, 383.6), 0.8, 3.4, Mat::RedLeaf),
    // The camellias at the foot of the winding stair, as high as trees.
    (vec2(-827.3, 414.9), 1.5, 4.2, Mat::DarkLeaf),
    (vec2(-831.8, 417.0), 1.5, 4.6, Mat::DarkLeaf),
    (vec2(-834.6, 416.6), 1.2, 3.2, Mat::DarkLeaf),
];
const PALMS: [(Vec2, f32); 3] = [
    (vec2(-863.8, 392.2), 8.5),
    (vec2(-861.2, 405.8), 8.0),
    (vec2(-877.0, 409.2), 7.0),
];
/// Trees without leaves in winter: place, height, and how many stems go up from the ground. Crape myrtles have many.
const BARE: [(Vec2, f32, usize); 7] = [
    (vec2(-839.4, 408.0), 4.4, 1),
    (vec2(-817.6, 414.6), 6.0, 3),
    (vec2(-802.6, 369.6), 5.0, 6),
    (vec2(-784.3, 417.4), 6.5, 6),
    (vec2(-789.6, 408.2), 8.0, 1),
    (vec2(-796.4, 412.0), 8.0, 1),
    (vec2(-783.6, 421.6), 6.0, 5),
];
/// Trees planted a year or two ago, with a white tube round the foot.
const YOUNG: [Vec2; 4] = [
    vec2(-809.6, 405.6),
    vec2(-800.4, 403.4),
    vec2(-818.6, 412.6),
    vec2(-840.4, 414.6),
];
/// Clipped shrubs: place and size.
const SHRUBS: [(Vec2, f32); 17] = [
    (vec2(-850.4, 411.4), 1.3),
    (vec2(-851.5, 412.6), 1.1),
    (vec2(-850.2, 413.8), 0.9),
    (vec2(-839.4, 416.4), 0.6),
    (vec2(-867.8, 383.4), 0.8),
    (vec2(-858.3, 387.4), 0.6),
    (vec2(-854.9, 390.6), 0.7),
    (vec2(-865.4, 396.2), 0.6),
    (vec2(-864.2, 398.8), 0.8),
    (vec2(-848.6, 408.8), 0.6),
    (vec2(-846.8, 426.4), 1.2),
    (vec2(-844.0, 428.0), 0.9),
    (vec2(-840.0, 428.0), 1.0),
    (vec2(-838.0, 423.4), 0.8),
    (vec2(-842.0, 424.4), 0.6),
    (vec2(-793.0, 422.4), 1.6),
    (vec2(-867.4, 410.0), 0.8),
];
/// Clumps of lilies along the stream.
const LILIES: [Vec2; 16] = [
    vec2(-858.8, 396.0),
    vec2(-856.4, 396.4),
    vec2(-853.6, 396.4),
    vec2(-851.0, 397.9),
    vec2(-862.0, 395.0),
    vec2(-860.3, 398.7),
    vec2(-858.8, 399.8),
    vec2(-855.6, 399.6),
    vec2(-853.0, 401.2),
    vec2(-850.8, 403.0),
    vec2(-863.0, 391.0),
    vec2(-856.8, 391.2),
    vec2(-848.0, 407.4),
    vec2(-848.4, 409.6),
    vec2(-842.0, 412.6),
    vec2(-843.8, 414.6),
];

/// Where the ground is bare under the trees, and how far.
pub fn beds() -> impl Iterator<Item = (Vec2, f32)> {
    TREES
        .iter()
        .filter(|tree| tree.1 > 5.0)
        .map(|tree| (tree.0, tree.1 * 0.45))
}

/// The colours of single leaves, in the light: of evergreens, of those that are still green, and of the brown and the red ones.
const LEAF: [[f32; 3]; 4] = [
    [0.030, 0.075, 0.022],
    [0.075, 0.13, 0.028],
    [0.24, 0.11, 0.035],
    [0.20, 0.022, 0.014],
];

/// The whole park, as the map has it, with the corner by College Street where the map's own trees stand.
pub const LAWN: &[[f32; 2]] = &[
    [-906.0, 391.8],
    [-800.9, 362.9],
    [-786.0, 362.5],
    [-783.5, 424.0],
    [-798.6, 424.4],
    [-825.3, 429.0],
    [-883.0, 441.2],
    [-889.4, 439.9],
    [-893.0, 436.4],
];

/// How many of the small things a device draws.
const SHARE: f32 = 1.0;

/// Blades of grass in tufts beside the walks, where one sees them from near.
fn grass(s: &mut Scene) {
    let walks = [MAIN_WALK, EAST_WALK, WEST_STAIRS, east::WALK];
    for _ in 0..(26000.0 * SHARE) as usize {
        let p = vec2(-900.0 + 117.0 * s.random(), 362.0 + 80.0 * s.random());
        let near = walks
            .iter()
            .map(|line| from_line(p, line))
            .fold(f32::MAX, f32::min);
        if near > 7.0 * s.random() + 1.3
            || paved(p)
            || !contains(PLANTED, p)
            || water::near(p, 0.25)
            || beds().any(|(at, size)| at.distance(p) < size)
        {
            continue;
        }
        // It is thick in some places and gone in others.
        if rough::noise(Vec3::new(p.x, 0.0, p.y) * 0.9, 8) < 0.42 {
            continue;
        }
        let on_walk = water::on_pool_walk(p);
        let foot = up(p, 0.0);
        for _ in 0..4 {
            let way = Vec2::from_angle(s.random() * 6.28);
            let (dry, long) = (s.random(), 0.05 + 0.09 * s.random());
            let colour =
                LinearRgba::new(0.07 + 0.16 * dry, 0.12 + 0.07 * dry, 0.03 + 0.05 * dry, 1.0);
            let from = foot + Vec3::new(way.x, 0.0, way.y) * 0.05 * s.random();
            let bend = 0.3 + 0.5 * s.random();
            if !on_walk {
                s.single(Mat::RealGrass, colour, |batch| {
                    rough::blade(batch, from, way, long, 0.009, bend)
                });
            }
        }
    }
}

/// Leaves all over the outside of a round crown, of one of the kinds of `LEAF`, over a dark core that keeps one from looking through.
fn crown(s: &mut Scene, middle: Vec3, radii: Vec3, kind: usize, count: usize, size: f32) {
    let seed = seed(s);
    s.real(
        Mat::RealLeaves,
        LEAF[kind].map(|c| c * 3.6),
        Vec2::X,
        |batch| rough::stone(batch, middle, radii * 0.92, seed),
    );
    for _ in 0..(count as f32 * SHARE) as usize {
        let (turn, high) = (s.random() * 6.28, s.random() * 1.75 - 0.75);
        let flat = (1.0 - high * high).max(0.0).sqrt();
        let out = Vec3::new(turn.cos() * flat, high, turn.sin() * flat);
        // Lumps, as branches stand out.
        let lump = 0.82 + 0.26 * rough::noise(out * 2.6, seed);
        let at = middle + out * radii * (lump - 0.1 * s.random());
        let lit = (out / radii).normalize();
        let along = (lit * 0.7
            + Vec3::new(s.random() - 0.5, s.random() - 0.65, s.random() - 0.5) * 1.6)
            .normalize();
        let side = along.cross(lit).try_normalize().unwrap_or(Vec3::X);
        let light = (0.55 + 0.9 * s.random()) * (0.75 + 0.35 * high);
        let long = size * (0.7 + 0.6 * s.random());
        s.single(
            Mat::RealLeaves,
            LinearRgba::rgb(
                LEAF[kind][0] * light,
                LEAF[kind][1] * light,
                LEAF[kind][2] * light,
            ),
            |batch| rough::leaf(batch, at, along, side, lit, long, long * 0.5),
        );
    }
}

/// Which kind of leaf stands for a colour of the map's trees.
fn kind(leaf: Mat) -> usize {
    match leaf {
        Mat::DarkLeaf => 0,
        Mat::FreshLeaf => 1,
        Mat::RedLeaf => 3,
        _ => 2,
    }
}

/// A branch from a place, as long as `way`.
fn branch(s: &mut Scene, from: Vec3, way: Vec3, thick: f32) {
    // It gets thinner to its end. A thin one has few sides.
    let sides = if thick > 0.12 {
        8
    } else if thick > 0.04 {
        5
    } else {
        3
    };
    s.mat(Mat::RealBark).tint(LinearRgba::WHITE);
    rough::limb(
        s.mat(Mat::RealBark),
        &[
            (from, thick / 2.0),
            (
                from + way * 0.55 + Vec3::Y * way.length() * 0.03,
                thick * 0.42,
            ),
            (from + way, thick * 0.26),
        ],
        sides,
    );
}

/// A tree without leaves: stems that lean out, and branches in two orders.
fn bare(s: &mut Scene, at: Vec2, height: f32, stems: usize) {
    let thick = if stems > 1 { 0.1 } else { 0.24 };
    for i in 0..stems {
        let turn = Vec2::from_angle(i as f32 * 2.4 + at.x);
        let lean = if stems > 1 { 0.28 } else { 0.12 };
        let stem = Vec3::new(turn.x * lean, 1.0, turn.y * lean).normalize()
            * height
            * if stems > 1 { 0.62 } else { 0.4 };
        let foot =
            up(at, -0.1) + Vec3::new(turn.x, 0.0, turn.y) * if stems > 1 { 0.18 } else { 0.0 };
        branch(s, foot, stem, thick);
        let limbs = if stems > 1 { 3 } else { 7 };
        for k in 0..limbs {
            let way = Vec2::from_angle(k as f32 * 2.4 + i as f32 + s.random());
            let limb = Vec3::new(way.x, 0.45 + 0.6 * s.random(), way.y).normalize()
                * height
                * if stems > 1 { 0.32 } else { 0.42 };
            let from = foot + stem * (0.72 + 0.28 * k as f32 / limbs as f32);
            branch(s, from, limb, thick * 0.5);
            for n in 0..3 {
                let way = Vec2::from_angle(n as f32 * 2.1 + k as f32 * 1.7 + s.random());
                let twig = Vec3::new(way.x, 0.7, way.y).normalize() * height * 0.17;
                branch(
                    s,
                    from + limb * (0.55 + 0.22 * n as f32),
                    twig,
                    thick * 0.22,
                );
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    grass(s);
    for (index, (at, radius, height, leaf)) in TREES.into_iter().enumerate() {
        s.group(format!("tree-{:02}", index + 1));
        let deep = (height - 2.2) / 2.0;
        let middle = height - deep;
        let seed = seed(s);
        rough::trunk(
            s.mat(Mat::RealBark),
            up(at, -0.15),
            middle + 0.15,
            0.09 + height * 0.012,
            seed,
        );
        let leaves = (radius * radius * 14.0) as usize;
        let size = if radius < 2.0 { 0.12 } else { 0.32 };
        crown(
            s,
            up(at, middle),
            Vec3::new(radius * 0.8, deep, radius * 0.8),
            kind(leaf),
            leaves,
            size,
        );
        for i in 0..5 {
            let turn = Vec2::from_angle(i as f32 * 1.26 + s.random()) * radius * 0.52;
            let share = 0.45 + 0.12 * s.random();
            let high = middle * (0.85 + 0.25 * s.random());
            let from = up(at, high * 0.62);
            let to = up(at, high) + Vec3::new(turn.x, 0.0, turn.y);
            branch(s, from, to - from, 0.05 + height * 0.006);
            crown(
                s,
                to,
                Vec3::new(radius * share, deep * 0.62, radius * share),
                kind(leaf),
                leaves / 3,
                size,
            );
        }
    }
    for (index, (at, height)) in PALMS.into_iter().enumerate() {
        s.group(format!("palm-{:02}", index + 1));
        let seed = seed(s);
        rough::trunk(s.mat(Mat::RealBark), up(at, -0.15), height + 0.1, 0.2, seed);
        // The skirt of dead leaves, and the green ones over it: each a fan of narrow blades.
        for i in 0..30 {
            let turn = Vec2::from_angle(i as f32 * 2.4);
            let dead = i >= 20;
            let lift = if dead {
                -1.6
            } else {
                0.8 - (i % 5) as f32 * 0.38
            };
            let along = Vec3::new(turn.x, lift, turn.y).normalize();
            let side = Vec3::new(-turn.y, 0.0, turn.x);
            let hub = up(at, height - if dead { 0.35 } else { 0.0 })
                + along * if dead { 0.2 } else { 0.75 };
            let colour = if dead {
                LinearRgba::rgb(0.17, 0.10, 0.045)
            } else {
                LinearRgba::rgb(0.05 + 0.03 * s.random(), 0.12, 0.03)
            };
            let above = side.cross(along);
            s.single(Mat::RealLeaves, colour, |batch| {
                if !dead {
                    rough::leaf(batch, up(at, height), along, side, Vec3::Y, 0.8, 0.05);
                }
                for k in -6..=6 {
                    let spread = k as f32 * 0.17;
                    let way = (along * spread.cos() + side * spread.sin()
                        - above * 0.12 * spread * spread)
                        .normalize();
                    rough::leaf(
                        batch,
                        hub,
                        way,
                        side,
                        (Vec3::Y + along * 0.4).normalize(),
                        0.95 - 0.05 * (k as f32).abs(),
                        0.085,
                    );
                }
            });
        }
    }
    for (index, (at, height, stems)) in BARE.into_iter().enumerate() {
        s.group(format!("bare-tree-{:02}", index + 1));
        bare(s, at, height, stems);
    }
    for (index, at) in YOUNG.into_iter().enumerate() {
        s.group(format!("sapling-{:02}", index + 1));
        branch(s, up(at, -0.05), Vec3::Y * 2.5, 0.05);
        s.mat(Mat::Trim)
            .block(up(at, 0.3), Vec3::X, Vec3::new(0.12, 0.6, 0.12));
        for i in 0..6 {
            let turn = Vec2::from_angle(i as f32 * 2.4);
            branch(
                s,
                up(at, 1.1 + i as f32 * 0.2),
                Vec3::new(turn.x, 1.3, turn.y).normalize() * 0.7,
                0.025,
            );
        }
        crown(s, up(at, 2.3), Vec3::new(0.26, 0.2, 0.26), 2, 60, 0.09);
    }
    for (index, (at, size)) in SHRUBS.into_iter().enumerate() {
        s.group(format!("shrub-{:02}", index + 1));
        crown(
            s,
            up(at, size * 0.55),
            Vec3::new(size, size * 0.85, size),
            0,
            (size * size * 900.0) as usize,
            0.075,
        );
    }
    for (index, at) in LILIES.into_iter().enumerate() {
        s.group(format!("lilies-{:02}", index + 1));
        // Large clumps whose long leaves hang over to the ground, and are yellow at the end of the year.
        for i in 0..64 {
            let turn = Vec2::from_angle(i as f32 * 2.4 + s.random());
            let foot = up(at + turn * 0.22 * s.random(), 0.0);
            let (long, bend, light) = (
                0.6 + 0.4 * s.random(),
                0.35 + 0.62 * s.random(),
                0.6 + 0.8 * s.random(),
            );
            let yellow = if s.random() < 0.3 { 2.2 } else { 1.0 };
            s.single(
                Mat::RealGrass,
                LinearRgba::rgb(
                    0.06 * light * yellow * yellow,
                    0.12 * light * yellow,
                    0.026 * light,
                ),
                |batch| rough::blade(batch, foot, turn, long, 0.045, bend),
            );
        }
    }
}
