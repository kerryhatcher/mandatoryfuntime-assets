// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The park's trees, palms, clipped shrubs and clumps of lilies.

use super::*;

/// Trees: place, radius of the crown, height, and leaves.
const TREES: [(Vec2, f32, f32, Mat); 27] = [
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
    // Large ivy-clad tree on the south-west bank beside the east terraced playground approach (18.8 m lidar canopy).
    (vec2(-782.0, 395.5), 4.9, 16.0, Mat::DarkLeaf),
];
const PALMS: [(Vec2, f32); 3] = [
    (vec2(-863.8, 392.2), 8.5),
    (vec2(-861.2, 405.8), 8.0),
    (vec2(-877.0, 409.2), 7.0),
];
/// Trees without leaves in winter: place, height, and how many stems go up from the ground. Crape myrtles have many.
const BARE: [(Vec2, f32, usize); 11] = [
    (vec2(-839.4, 408.0), 4.4, 1),
    (vec2(-817.6, 414.6), 6.0, 3),
    (vec2(-802.6, 369.6), 5.0, 6),
    (vec2(-784.3, 417.4), 6.5, 6),
    (vec2(-789.6, 408.2), 8.0, 1),
    (vec2(-796.4, 412.0), 8.0, 1),
    (vec2(-783.6, 421.6), 6.0, 5),
    // East terraced garden trees (IMG_6993, IMG_7010, 2025 county aerial).
    (vec2(-785.2, 375.8), 6.5, 1),
    (vec2(-786.5, 379.2), 5.0, 4),
    // On the other side of the cap, by the shutter and behind the fan. Estimated from 7102 and 7110.
    (vec2(-779.15, 417.68), 7.4, 6),
    (vec2(-777.25, 421.6), 7.8, 7),
];
/// Trees planted a year or two ago, with a white tube round the foot.
const YOUNG: [Vec2; 4] = [
    vec2(-809.6, 405.6),
    vec2(-800.4, 403.4),
    vec2(-818.6, 412.6),
    vec2(-840.4, 414.6),
];
/// Clipped shrubs: place and size.
const SHRUBS: [(Vec2, f32); 21] = [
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
    // Clipped evergreens at the edge of the bed. The bench and inner shrubs belong to 1083.
    (vec2(-779.74, 419.3), 0.69),
    (vec2(-779.68, 420.6), 0.66),
    (vec2(-779.75, 421.95), 0.78),
    (vec2(-778.42, 422.53), 0.65),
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

/// The lawn and the concrete both lie 1 cm above the ground. Follow the park side of the
/// College Street sidewalk around the bend onto Washington Avenue so their faces never overlap.
/// Same 2025 county aerial trace as the concrete in streets/x-2500_z0.txt.
pub const LAWN: &[[f32; 2]] = &[
    [-905.44, 391.18],
    [-800.9, 362.9],
    [-786.0, 362.5],
    [-783.5, 424.0],
    [-798.6, 424.4],
    [-825.3, 429.0],
    [-870.33, 439.32],
    [-882.63, 441.00],
    [-885.41, 440.67],
    [-889.07, 439.29],
    [-891.38, 438.33],
    [-894.10, 434.03],
    [-895.15, 429.51],
    [-897.04, 419.59],
    [-898.68, 409.37],
    [-902.55, 399.16],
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
        let skip = water::on_pool_walk(p)
            || east::on_house(p)
            || east::on_garden_feature(p)
            || east::on_playground(p);
        let foot = up(p, 0.0);
        for _ in 0..4 {
            let way = Vec2::from_angle(s.random() * 6.28);
            let (dry, long) = (s.random(), 0.05 + 0.09 * s.random());
            let colour =
                LinearRgba::new(0.07 + 0.16 * dry, 0.12 + 0.07 * dry, 0.03 + 0.05 * dry, 1.0);
            let from = foot + Vec3::new(way.x, 0.0, way.y) * 0.05 * s.random();
            let bend = 0.3 + 0.5 * s.random();
            if !skip {
                s.single(Mat::RealGrass, colour, |batch| {
                    rough::blade(batch, from, way, long, 0.009, bend)
                });
            }
        }
    }
}

pub fn draw(s: &mut Scene) {
    grass(s);
    for (index, (at, radius, height, leaf)) in TREES.into_iter().enumerate() {
        s.group(format!("tree-{:02}", index + 1));
        shared::vegetation::trees::broadleaf(s, at, radius, height, leaf);
    }
    for (index, (at, height)) in PALMS.into_iter().enumerate() {
        s.group(format!("palm-{:02}", index + 1));
        shared::vegetation::trees::palm(s, at, height);
    }
    for (index, (at, height, stems)) in BARE.into_iter().enumerate() {
        s.group(format!("bare-tree-{:02}", index + 1));
        shared::vegetation::trees::bare(
            s,
            at,
            height,
            stems,
            stems > 1 && at.x > -785.0 && at.y > 415.0,
        );
    }
    for (index, at) in YOUNG.into_iter().enumerate() {
        s.group(format!("sapling-{:02}", index + 1));
        shared::vegetation::trees::sapling(s, at);
    }
    for (index, (at, size)) in SHRUBS.into_iter().enumerate() {
        s.group(format!("shrub-{:02}", index + 1));
        shared::vegetation::plants::shrub(s, at, size);
    }
    for (index, at) in LILIES.into_iter().enumerate() {
        s.group(format!("lilies-{:02}", index + 1));
        shared::vegetation::plants::lilies(s, at);
    }
}

// Public collision recipe from mandatoryfuntime decc4d67 (MIT).
pub fn solids() -> Vec<Vec<[f32; 2]>> {
    let trunk = |p: Vec2| {
        vec![
            [p.x - 0.25, p.y - 0.25],
            [p.x + 0.25, p.y - 0.25],
            [p.x + 0.25, p.y + 0.25],
            [p.x - 0.25, p.y + 0.25],
        ]
    };
    TREES
        .iter()
        .map(|tree| trunk(tree.0))
        .chain(PALMS.iter().map(|palm| trunk(palm.0)))
        .chain(BARE.iter().map(|tree| trunk(tree.0)))
        .collect()
}
