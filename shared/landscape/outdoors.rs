//! What stands round a building or in a park: steps, handrails, fences, benches, lamps and shrubs. They follow the
//! ground, and what a player bumps into comes from the same lines as what is drawn.

use crate::types::*;

use super::{kit::Model, parcel::Wall};
use crate::{
    city::{Mat, Scene},
    map,
};

/// A place some way above the ground.
pub fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, map::ground(p) + y, p.y)
}

/// A rectangle from its lowest x and z to its highest.
pub fn rect([x0, z0, x1, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x0, z1], [x1, z1], [x1, z0]]
}

/// A round outline.
pub fn round(at: Vec2, radius: f32, sides: usize) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|i| (at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / sides as f32) * radius).into())
        .collect()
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

/// How far a place is from a line of points.
pub fn from_line(p: Vec2, line: &[Vec2]) -> f32 {
    line.windows(2)
        .map(|w| map::distance_to_line(p, w[0], w[1]))
        .fold(f32::MAX, f32::min)
}

/// A flight of steps: a ramp to walk on, and closed treads that show over it without shared non-manifold edges.
pub fn steps(m: &mut Model, foot: Vec2, head: Vec2, wide: f32, [low, high]: [f32; 2], mat: Mat) {
    m.stairs.push(m.slabs.len());
    m.ramp(
        foot,
        head,
        (wide - 0.02).max(0.05),
        low - 0.004,
        high - 0.004,
        0.05,
        mat,
        mat,
    );
    let count = ((high - low) / 0.16).round().max(1.0) as usize;
    let level = |i: usize| low + (high - low) * i as f32 / count as f32;
    for i in 0..count {
        let from = foot.lerp(head, i as f32 / count as f32);
        m.show(
            mat,
            Model::band(from, head, wide),
            if i == 0 { low - 0.8 } else { level(i) - 0.002 },
            level(i + 1),
        );
    }
}

/// The other rack for bicycles of downtown Macon: a wider black hoop, with a band across it that has a bicycle, a heart and the city's name
/// cut out. The name reads along `along`, for who has that on the right.
pub fn bike_rack_named(s: &mut Scene, at: Vec2, along: Vec2) {
    s.place("bike-rack", "furniture/racks/macon", |s| {
        const DOT: f32 = 0.0135;
        const HEART: [u8; 7] = [0, 10, 31, 31, 14, 4, 0];
        /// The two halves of the bicycle.
        const BICYCLE: [[u8; 7]; 2] = [[0, 6, 2, 15, 20, 18, 12], [0, 12, 8, 30, 5, 9, 6]];
        hoop(s, at, along, [0.42, 0.24, 0.9]);
        let along = along.normalize();
        let level = Vec3::new(along.x, 0.0, along.y);
        let middle = up(at, 0.62);
        s.mat(Mat::Metal).block(middle, level, Vec3::new(0.8, 0.15, 0.012));
        let words = ['M', 'A', 'C', 'O', 'N']
            .map(crate::city::letter)
            .into_iter()
            .chain([HEART])
            .chain(BICYCLE);
        // The bicycle's halves stand closer than letters do.
        let starts = [0.0, 6.0, 12.0, 18.0, 24.0, 31.0, 38.0, 43.0];
        let light = s.mat(Mat::Concrete);
        for (sign, start) in words.zip(starts) {
            for (row, bits) in sign.into_iter().enumerate() {
                for column in (0..5).filter(|column| bits >> (4 - column) & 1 == 1) {
                    let x = (start + column as f32 - 23.5) * DOT;
                    light.block(
                        middle + level * x + Vec3::Y * (3.0 - row as f32) * DOT,
                        level,
                        Vec3::new(DOT, DOT, 0.015),
                    );
                }
            }
        }
    });
}

/// Bicycle rack with an inset metal panel.
pub fn bike_rack(s: &mut Scene, at: Vec2, along: Vec2) {
    s.place("bike-rack", "furniture/racks/panel", |s| {
        hoop(s, at, along, [0.3, 0.2, 0.92]);
        let along = along.normalize();
        let level = Vec3::new(along.x, 0.0, along.y);
        let base = up(at, 0.0);
        s.tinted(0xC9822E, |batch| {
            batch.block(base + Vec3::Y * 0.38, level, Vec3::new(0.5, 0.56, 0.012))
        });
        // The round marks on the panel, four in the corners and one in the middle, on both faces.
        let marks = s.mat(Mat::Metal);
        for (x, y) in [(-0.13, 0.24), (0.13, 0.24), (0.0, 0.38), (-0.13, 0.52), (0.13, 0.52)] {
            marks.block(base + level * x + Vec3::Y * y, level, Vec3::new(0.06, 0.06, 0.016));
        }
    });
}

/// The hoop of a rack without anything in it, as those in the middle of a row are: half its width, how far its corners are round, and its height.
pub fn bike_hoop(s: &mut Scene, at: Vec2, along: Vec2, size: [f32; 3]) {
    s.place("bike-hoop", "furniture/racks/hoop", |s| {
        hoop(s, at, along, size);
    });
}

fn hoop(s: &mut Scene, at: Vec2, along: Vec2, [half, round, top]: [f32; 3]) {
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

/// A flight of steps with nothing between its treads, held by a beam at each side.
pub fn steps_open(m: &mut Model, foot: Vec2, head: Vec2, wide: f32, [low, high]: [f32; 2], mat: Mat) {
    let count = ((high - low) / 0.18).round().max(1.0) as usize;
    let (along, long) = ((head - foot).normalize(), foot.distance(head));
    let slope = (high - low) / long;
    m.stairs.push(m.slabs.len());
    m.ramp(foot, head, wide, low, high, 0.05, mat, mat);
    for side in [-1.0, 1.0] {
        let by = along.perp() * side * (wide / 2.0 - 0.02);
        m.ramp(foot + by, head + by, 0.05, low - 0.06, high - 0.06, 0.24, mat, mat);
    }
    for i in 0..count {
        let (a, b) = (
            foot + along * long * i as f32 / count as f32,
            foot + along * long * (i + 1) as f32 / count as f32,
        );
        let y = low + slope * long * (i + 1) as f32 / count as f32;
        m.show(mat, Model::band(a, b, wide - 0.1), y - 0.045, y);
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
        m.solid(mat, Model::band(a, b, 0.05), y + 0.87 - step.abs(), y + 0.92);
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
    for (seg_idx, (a, b)) in pieces(line, 2.4).into_iter().enumerate() {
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
        let dz = (seg_idx % 2) as f32 * 0.0006;
        for y in [0.15, high - 0.06] {
            batch.tilted_block(
                (from + to) / 2.0 + Vec3::Y * (y + dz),
                along,
                above,
                Vec3::new(from.distance(to), 0.045 + dz, 0.035 + dz),
            );
        }
        let count = (a.distance(b) / every).floor() as usize;
        for i in 1..count {
            let p = from.lerp(to, i as f32 / count as f32);
            batch.block(p + Vec3::Y * high / 2.0, level, Vec3::new(thick, high - 0.16, thick));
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
    s.instance("bench", |object| crate::benches::slatted(object, at, out, mat));
}

/// An old-fashioned lamp: a fluted black post with a lantern.
pub fn lantern(s: &mut Scene, at: Vec2) {
    s.place("lantern", "lighting/posts/lantern", |s| {
        let batch = s.mat(Mat::Metal);
        batch.block(up(at, 0.25), Vec3::X, Vec3::new(0.3, 0.6, 0.3));
        batch.block(up(at, 1.7), Vec3::X, Vec3::new(0.11, 3.0, 0.11));
        batch.block(up(at, 3.22), Vec3::X, Vec3::new(0.26, 0.08, 0.26));
        batch.cone(up(at, 3.72), 0.26, 0.28);
        s.mat(Mat::LampPale)
            .block(up(at, 3.49), Vec3::X, Vec3::new(0.22, 0.46, 0.22));
    });
}

pub fn post_plan(at: Vec2, half: f32) -> Vec<[f32; 2]> {
    rect([at.x - half, at.y - half, at.x + half, at.y + half])
}

/// What a player feels of a shrub, for one that is as high as the knee or higher.
pub fn bush(at: Vec2, size: f32) -> Wall {
    let ground = map::ground(at);
    Wall {
        plan: round(at, size * 0.95, 8),
        low: ground - 0.5,
        high: ground + size * 1.3,
    }
}

/// A clipped shrub.
pub fn shrub(s: &mut Scene, at: Vec2, size: f32, leaf: Mat) {
    s.place("shrub", "vegetation/plants/clipped", |s| {
        s.mat(leaf).tuft(up(at, size * 0.6), Vec3::new(size, size * 0.85, size));
    });
}

/// A young tree that was planted: a thin trunk under a few tufts.
pub fn young_tree(s: &mut Scene, at: Vec2, tall: f32, leaf: Mat) {
    s.place("young-tree", "vegetation/trees/young", |s| {
        let bare = tall * 0.34;
        s.mat(Mat::Bark)
            .block(up(at, bare / 2.0), Vec3::X, Vec3::new(0.11, bare + 0.5, 0.11));
        for (x, z, y, wide) in [
            (0.0, 0.0, 0.5, 0.24),
            (0.1, 0.04, 0.66, 0.21),
            (-0.09, 0.07, 0.6, 0.2),
            (0.03, -0.1, 0.72, 0.18),
            (0.0, 0.0, 0.86, 0.13),
        ] {
            s.mat(leaf).tuft(
                up(at + Vec2::new(x, z) * tall, tall * y),
                Vec3::new(wide, 0.16, wide) * tall,
            );
        }
    });
}

/// A closed sheet of a roof from its corners, facing up.
pub fn roof(s: &mut Scene, mat: Mat, corners: &[[f32; 3]]) {
    if corners.len() < 3 {
        return;
    }
    let pts: Vec<Vec3> = corners.iter().map(|&p| p.into()).collect();
    let below: Vec<Vec3> = pts.iter().map(|&c| c - Vec3::Y * 0.05).collect();
    let center = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
    let ink = super::shapes::Ink::M(mat);
    super::shapes::sheet3(s, ink, &pts, center + Vec3::Y * 900.0);
    super::shapes::sheet3(s, ink, &below, center - Vec3::Y * 900.0);
    for i in 0..pts.len() {
        let j = (i + 1) % pts.len();
        let mid = (pts[i] + pts[j]) * 0.5;
        let edge = (pts[j] - pts[i]).with_y(0.0);
        let mut n = Vec3::new(edge.z, 0.0, -edge.x).normalize_or_zero();
        if n.dot((mid - center).with_y(0.0)) < 0.0 {
            n = -n;
        }
        super::shapes::quad(s, ink, [below[i], below[j], pts[j], pts[i]], n);
    }
}

/// A fence line cut into runs, with a gap at each gate that is on it.
pub fn with_gates(line: &[Vec2], gates: &[Vec2], half: f32) -> Vec<[Vec2; 2]> {
    let mut runs = Vec::new();
    for w in line.windows(2) {
        let along = (w[1] - w[0]).normalize();
        let mut cuts: Vec<f32> = gates
            .iter()
            .filter(|gate| map::distance_to_line(**gate, w[0], w[1]) < 0.2)
            .map(|gate| (*gate - w[0]).dot(along))
            .collect();
        cuts.sort_by(f32::total_cmp);
        let mut from = w[0];
        for cut in cuts {
            runs.push([from, w[0] + along * (cut - half)]);
            from = w[0] + along * (cut + half);
        }
        runs.push([from, w[1]]);
    }
    runs
}

/// A stone lying at a height above the ground.
pub fn boulder(s: &mut Scene, p: Vec2, y: f32, size: f32) {
    let rgb = [0x8d8274, 0x9d9080, 0x776c60, 0xa89a84, 0x857b70][(s.random() * 5.0) as usize % 5];
    let radii = Vec3::new(
        size * (0.8 + 0.4 * s.random()),
        size * 0.7,
        size * (0.8 + 0.4 * s.random()),
    );
    s.tinted(rgb, |batch| batch.tuft(up(p, y), radii));
}

/// The height of a point of the ground grid from a table of surveyed ones, five metres apart: `corner` is where the first
/// is, rows run along x, and there is one row for each z. Away from the table it stays `natural`.
pub fn surveyed<const W: usize, const H: usize>(table: &[[f32; W]; H], corner: Vec2, p: Vec2, natural: f32) -> f32 {
    let at = ((p - corner) / map::CELL).round();
    if at.x < 0.0 || at.y < 0.0 {
        return natural;
    }
    table
        .get(at.y as usize)
        .and_then(|row| row.get(at.x as usize))
        .copied()
        .unwrap_or(natural)
}

/// The same as `surveyed`, but with even slopes between the points of the table, for places where the ground grid is finer than it.
pub fn smooth<const W: usize, const H: usize>(table: &[[f32; W]; H], corner: Vec2, p: Vec2, natural: f32) -> f32 {
    let at = (p - corner) / map::CELL;
    if at.x < 0.0 || at.y < 0.0 || at.x > (W - 1) as f32 || at.y > (H - 1) as f32 {
        return natural;
    }
    let (x, y) = ((at.x as usize).min(W - 2), (at.y as usize).min(H - 2));
    let (u, v) = (at.x - x as f32, at.y - y as f32);
    let along = |row: &[f32; W]| row[x] + (row[x + 1] - row[x]) * u;
    along(&table[y]) + (along(&table[y + 1]) - along(&table[y])) * v
}

pub fn tuft(s: &mut Scene, p: Vec2, high: f32, turn: f32, ink: super::shapes::Ink) {
    let y = map::ground(p) - 0.05;
    for k in 0..3 {
        let d = Vec2::from_angle(turn + 2.1 * k as f32);
        let a = p + d.perp() * 0.15;
        let b = p - d.perp() * 0.15;
        let back = p - d * 0.03;
        let tip = p + d * 0.3;
        let v0 = vec3(a.x, y, a.y);
        let v1 = vec3(b.x, y, b.y);
        let v2 = vec3(back.x, y, back.y);
        let v3 = vec3(tip.x, y + high, tip.y);
        let center = (v0 + v1 + v2 + v3) * 0.25;
        for tri in [[v0, v1, v2], [v0, v1, v3], [v1, v2, v3], [v2, v0, v3]] {
            let mid = (tri[0] + tri[1] + tri[2]) / 3.0;
            super::shapes::sheet3(s, ink, &tri, mid + (mid - center) * 100.0);
        }
    }
}
