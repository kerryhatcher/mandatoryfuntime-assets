// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
/// A place some way above the ground.
pub fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, map::ground(p) + y, p.y)
}

/// A rectangle from its lowest x and z to its highest.
pub fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

/// A line cut into pieces no longer than `most`.
pub fn pieces(line: &[Vec2], most: f32) -> Vec<(Vec2, Vec2)> {
    let cut = |w: &[Vec2]| {
        let (a, b) = (w[0], w[1]);
        let count = (a.distance(b) / most).ceil().max(1.0) as usize;
        (0..count).map(move |i| {
            (
                a.lerp(b, i as f32 / count as f32),
                a.lerp(b, (i + 1) as f32 / count as f32),
            )
        })
    };
    line.windows(2).flat_map(cut).collect()
}

/// A flight of steps: a ramp to walk on, and the treads that show over it.
pub fn steps(m: &mut Model, foot: Vec2, head: Vec2, wide: f32, [low, high]: [f32; 2], mat: Mat) {
    m.ramp(foot, head, wide, low, high, 0.05, mat, mat);
    let count = ((high - low) / 0.16).round().max(1.0) as usize;
    let level = |i: usize| low + (high - low) * i as f32 / count as f32;
    for i in 0..count {
        let from = foot.lerp(head, i as f32 / count as f32);
        m.show(
            mat,
            Model::band(from, head, wide),
            if i == 0 { low - 0.8 } else { level(i) },
            level(i + 1),
        );
    }
}

/// What a player bumps into of a rack for bicycles.
pub fn bike_rack_plan(at: Vec2, along: Vec2) -> Vec<[f32; 2]> {
    let half = along.normalize() * 0.33;
    wound(Model::band(at - half, at + half, 0.08))
}

/// The rack for bicycles that stands all over downtown Macon: a hoop of black pipe with an orange panel in it, to lock them to.
pub fn bike_rack(s: &mut Scene, at: Vec2, along: Vec2) {
    bike_hoop(s, at, along, [0.3, 0.2, 0.92]);
    let along = along.normalize();
    let level = Vec3::new(along.x, 0.0, along.y);
    let base = up(at, 0.0);
    s.tinted(0xC9822E, |batch| {
        batch.block(base + Vec3::Y * 0.38, level, Vec3::new(0.5, 0.56, 0.012))
    });
    // The round marks on the panel, four in the corners and one in the middle, on both faces.
    let marks = s.mat(Mat::Metal);
    for (x, y) in [
        (-0.13, 0.24),
        (0.13, 0.24),
        (0.0, 0.38),
        (-0.13, 0.52),
        (0.13, 0.52),
    ] {
        marks.block(
            base + level * x + Vec3::Y * y,
            level,
            Vec3::new(0.06, 0.06, 0.016),
        );
    }
}

/// The hoop of a rack without anything in it, as those in the middle of a row are: half its width, how far its corners are round, and its height.
pub fn bike_hoop(s: &mut Scene, at: Vec2, along: Vec2, [half, round, top]: [f32; 3]) {
    let along = along.normalize();
    let level = Vec3::new(along.x, 0.0, along.y);
    let base = up(at, 0.0);
    // The pipe: up, round one corner, across, round the other, and down.
    let corner = |side: f32, turn: f32| {
        Vec2::new(
            side * (half - round + round * turn.cos()),
            top - round + round * turn.sin(),
        )
    };
    let bend = |k: usize| k as f32 * std::f32::consts::FRAC_PI_2 / 5.0;
    let mut line = vec![Vec2::new(half, -0.1)];
    line.extend((0..=5).map(|k| corner(1.0, bend(k))));
    line.extend((0..=5).rev().map(|k| corner(-1.0, bend(k))));
    line.push(Vec2::new(-half, -0.1));
    let pipe = s.mat(Mat::Metal);
    for w in line.windows(2) {
        let (middle, way) = ((w[0] + w[1]) / 2.0, (w[1] - w[0]).normalize());
        pipe.tilted_block(
            base + level * middle.x + Vec3::Y * middle.y,
            level * way.x + Vec3::Y * way.y,
            level * -way.y + Vec3::Y * way.x,
            Vec3::new(w[0].distance(w[1]) + 0.012, 0.048, 0.048),
        );
    }
}

/// A sloping rail on posts. Only the rail is in the way.
pub fn handrail(m: &mut Model, foot: Vec2, head: Vec2, [low, high]: [f32; 2], mat: Mat) {
    const PARTS: usize = 24;
    let step = (high - low) / PARTS as f32;
    for i in 0..PARTS {
        let (a, b) = (
            foot.lerp(head, i as f32 / PARTS as f32),
            foot.lerp(head, (i + 1) as f32 / PARTS as f32),
        );
        let y = low + step * (i + 1) as f32;
        m.solid(
            mat,
            Model::band(a, b, 0.05),
            y + 0.87 - step.abs(),
            y + 0.92,
        );
        if i % 6 == 0 || i == PARTS - 1 {
            let along = (head - foot).normalize();
            m.show(
                mat,
                Model::band(a + along * 0.03, a + along * 0.07, 0.04),
                y - 0.3,
                y + 0.88,
            );
        }
    }
}

/// A fence of pickets between posts, with a rail at the top and the bottom. Mesh is drawn as thin pickets.
pub fn fence(s: &mut Scene, line: &[Vec2], high: f32, picket: (f32, f32), mat: Mat) {
    let (every, thick) = picket;
    for (a, b) in pieces(line, 2.4) {
        let (from, to) = (up(a, 0.0), up(b, 0.0));
        let along = (to - from).normalize();
        let level = Vec3::new(along.x, 0.0, along.z).normalize();
        let above = (Vec3::Y - along * along.y).normalize();
        let batch = s.mat(mat);
        batch.block(
            from + Vec3::Y * (high + 0.05) / 2.0,
            level,
            Vec3::new(0.07, high + 0.05, 0.07),
        );
        for y in [0.15, high - 0.06] {
            batch.tilted_block(
                (from + to) / 2.0 + Vec3::Y * y,
                along,
                above,
                Vec3::new(from.distance(to), 0.045, 0.035),
            );
        }
        let count = (a.distance(b) / every).floor() as usize;
        for i in 1..count {
            let p = from.lerp(to, i as f32 / count as f32);
            batch.block(
                p + Vec3::Y * high / 2.0,
                level,
                Vec3::new(thick, high - 0.16, thick),
            );
        }
    }
    if let Some(&end) = line.last() {
        s.mat(mat).block(
            up(end, (high + 0.05) / 2.0),
            Vec3::X,
            Vec3::new(0.07, high + 0.05, 0.07),
        );
    }
}

/// A bench of slats on iron legs. `out` is the way that a sitter looks.
pub fn bench(s: &mut Scene, at: Vec2, out: Vec2, mat: Mat) {
    let out = out.normalize();
    let side = out.perp();
    let (level, base) = (Vec3::new(side.x, 0.0, side.y), up(at, 0.0));
    let forward = Vec3::new(out.x, 0.0, out.y);
    for i in 0..4 {
        s.mat(mat).block(
            base + forward * (i as f32 * 0.12 - 0.12) + Vec3::Y * 0.44,
            level,
            Vec3::new(1.6, 0.04, 0.09),
        );
    }
    for i in 0..3 {
        s.mat(mat).block(
            base - forward * (0.24 + i as f32 * 0.02) + Vec3::Y * (0.58 + i as f32 * 0.14),
            level,
            Vec3::new(1.6, 0.1, 0.04),
        );
    }
    for end in [-0.72, 0.72] {
        s.mat(Mat::Metal).block(
            base + level * end + Vec3::Y * 0.2,
            level,
            Vec3::new(0.06, 0.45, 0.46),
        );
        s.mat(Mat::Metal).block(
            base + level * end - forward * 0.27 + Vec3::Y * 0.5,
            level,
            Vec3::new(0.06, 0.85, 0.05),
        );
    }
}

/// What a bench takes up.
pub fn bench_plan(at: Vec2, out: Vec2) -> Vec<[f32; 2]> {
    let side = out.normalize().perp();
    wound(Model::band(at - side * 0.8, at + side * 0.8, 0.55))
}

pub fn post_plan(at: Vec2, half: f32) -> Vec<[f32; 2]> {
    rect([at.x - half, at.y - half, at.x + half, at.y + half])
}

/// A clipped shrub.
pub fn shrub(s: &mut Scene, at: Vec2, size: f32, leaf: Mat) {
    s.mat(leaf)
        .tuft(up(at, size * 0.6), Vec3::new(size, size * 0.85, size));
}
