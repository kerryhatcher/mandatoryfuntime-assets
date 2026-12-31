// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use crate::{outdoors::up, *};

/// The colours of single leaves, in the light: of evergreens, of those that are still green, and of the brown and the red ones.
const LEAF: [[f32; 3]; 4] = [
    [0.030, 0.075, 0.022],
    [0.075, 0.13, 0.028],
    [0.24, 0.11, 0.035],
    [0.20, 0.022, 0.014],
];
/// Leaves all over the outside of a round crown, of one of the kinds of `LEAF`, over a dark core that keeps one from looking through.
pub(super) fn crown(
    s: &mut Scene,
    middle: Vec3,
    radii: Vec3,
    kind: usize,
    count: usize,
    size: f32,
) {
    let seed = (s.random() * 1e6) as u32;
    s.real(
        Mat::RealLeaves,
        LEAF[kind].map(|c| c * 3.6),
        Vec2::X,
        |batch| rough::stone(batch, middle, radii * 0.92, seed),
    );
    for _ in 0..count {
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

pub fn broadleaf(s: &mut Scene, at: Vec2, radius: f32, height: f32, leaf: Mat) {
    s.shared_model("vegetation/trees/broadleaf");
    let deep = (height - 2.4) / 2.25;
    let middle = height - deep * 0.95;
    let seed = (s.random() * 1e6) as u32;
    rough::trunk(
        s.mat(Mat::RealBark),
        up(at, -0.15),
        middle + 0.15,
        0.10 + height * 0.013,
        seed,
    );
    let leaves = (radius * radius * 14.0) as usize;
    let size = if radius < 2.0 { 0.12 } else { 0.30 };
    // Slightly flatter, broader crown silhouette matching mature Southern magnolias and oaks (IMG_6970, IMG_7038).
    crown(
        s,
        up(at, middle),
        Vec3::new(radius * 0.88, deep * 0.82, radius * 0.88),
        kind(leaf),
        leaves,
        size,
    );
    for i in 0..6 {
        let turn = Vec2::from_angle(i as f32 * 1.05 + s.random()) * radius * 0.56;
        let share = 0.44 + 0.12 * s.random();
        let high = middle * (0.78 + 0.28 * s.random());
        let from = up(at, high * 0.58);
        let to = up(at, high) + Vec3::new(turn.x, 0.0, turn.y);
        branch(s, from, to - from, 0.055 + height * 0.006);
        crown(
            s,
            to,
            Vec3::new(radius * share, deep * 0.52, radius * share),
            kind(leaf),
            leaves / 3,
            size,
        );
    }
}

pub fn palm(s: &mut Scene, at: Vec2, height: f32) {
    s.shared_model("vegetation/trees/palm");
    let seed = (s.random() * 1e6) as u32;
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
        let hub =
            up(at, height - if dead { 0.35 } else { 0.0 }) + along * if dead { 0.2 } else { 0.75 };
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

pub fn bare(s: &mut Scene, at: Vec2, height: f32, stems: usize, myrtle: bool) {
    s.shared_model("vegetation/trees/bare");
    // Smooth, pale trunks beside the long stair, on both sides of the wall (7102 and 7110).
    let branch = |s: &mut Scene, from: Vec3, way: Vec3, thick: f32| {
        if myrtle {
            let mid = from + way * 0.55 + Vec3::Y * way.length() * 0.03;
            let light = 0.68 + 0.58 * rough::noise(from * 8.0, 7102);
            s.real(
                Mat::RealMyrtle,
                [1.22 * light, light, 0.74 * light],
                Vec2::X,
                |batch| {
                    rough::limb(
                        batch,
                        &[
                            (from, thick * 0.6),
                            (mid, thick * 0.49),
                            (from + way, thick * 0.32),
                        ],
                        if thick > 0.04 { 7 } else { 3 },
                    )
                },
            );
        } else {
            branch(s, from, way, thick);
        }
    };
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
                let twig =
                    Vec3::new(way.x, 0.58 + 0.28 * s.random(), way.y).normalize() * height * 0.19;
                let twig_from = from + limb * (0.52 + 0.22 * n as f32);
                branch(s, twig_from, twig, thick * 0.22);
                // Delicate outer winter branchlets matching crape myrtles and winter oaks (IMG_7012, IMG_7042).
                for f in 0..2 {
                    let fway =
                        Vec2::from_angle((f as f32 * 2.3) + n as f32 * 1.5 + k as f32 + s.random());
                    let shoot = Vec3::new(fway.x, 0.72 + 0.35 * s.random(), fway.y).normalize()
                        * height
                        * 0.11;
                    branch(
                        s,
                        twig_from + twig * (0.55 + 0.35 * f as f32),
                        shoot,
                        thick * 0.11,
                    );
                }
            }
        }
    }
}

pub fn sapling(s: &mut Scene, at: Vec2) {
    s.shared_model("vegetation/trees/sapling");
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
