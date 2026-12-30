//! The two floors of porches, with their posts, rails, spindles and lattice.

use super::*;

/// The posts along the front, from the bay outward, east and then west.
const EASTWARD: [f32; 4] = [3.3, 6.2, 8.0, 9.85];
const RAIL: f32 = 0.85;

/// The corners of the pavilion at `r` from its middle.
pub fn octagon(r: f32) -> [[f32; 2]; 8] {
    std::array::from_fn(|i| {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / 4.0;
        [PAVILION[0] + r * a.cos(), PAVILION[1] + r * a.sin()]
    })
}

/// The runs of posts of the lower porch. Each has a rail from post to post.
fn runs() -> Vec<Vec<Vec2>> {
    let x = |u: f32| MIDDLE + u;
    let corner = octagon(2.05).map(|p| vec2(p[0], p[1]));
    let mut east: Vec<Vec2> = vec![vec2(x(1.6), BAY), vec2(x(3.1), BAY)];
    east.extend(EASTWARD.map(|u| vec2(x(u), LINE)));
    east.extend([1608.6, 1611.8].map(|z| vec2(x(EASTWARD[3]), z)));
    // The pavilion's corners that look out go round from the north-east to the south-west.
    let west = vec![
        vec2(x(-1.6), BAY),
        vec2(x(-3.1), BAY),
        vec2(x(-3.3), LINE),
        vec2(x(-6.4), LINE),
        corner[6],
        corner[5],
        corner[4],
        corner[3],
        vec2(-1001.35, 1610.2),
        vec2(-1001.35, 1613.4),
        vec2(-1001.35, 1616.8),
    ];
    vec![east, west]
}

/// A turned post from a floor to the beam above.
fn post(s: &mut Scene, p: Vec2, floor: f32, top: f32) {
    let square = |s: &mut Scene, low: f32, high: f32, r: f32| {
        cube(s, WHITE, [p.x - r, p.x + r], [low, high], [p.y - r, p.y + r])
    };
    square(s, floor, floor + 0.95, 0.075);
    square(s, top - 0.75, top, 0.075);
    let (low, high) = (floor + 0.95, top - 0.75);
    lathe(
        s,
        WHITE,
        [p.x, p.y],
        &[
            (low, 0.05),
            (low + 0.08, 0.08),
            (low + 0.16, 0.045),
            (low + 0.4, 0.07),
            (high - 0.4, 0.055),
            (high - 0.16, 0.045),
            (high - 0.08, 0.08),
            (high, 0.05),
        ],
        8,
        0.0,
    );
}

/// What runs from post to post: boards with a row of cut flowers and spindles, below the beam and above the floor.
fn between(s: &mut Scene, a: Vec2, b: Vec2, [floor, top]: [f32; 2], rail: bool) {
    let long = a.distance(b);
    if long < 0.5 {
        return;
    }
    let along = ((b - a) / long).extend(0.0).xzy();
    let middle = (a + b) / 2.0;
    let mut run = |paint: Ink, low: f32, high: f32, thick: f32| {
        block(
            s,
            paint,
            middle.extend((low + high) / 2.0).xzy(),
            along,
            Vec3::new(long, high - low, thick),
        )
    };
    run(WHITE, top - 0.06, top, 0.09);
    run(WHITE, top - 0.36, top - 0.12, 0.03);
    run(WHITE, top - 0.66, top - 0.62, 0.06);
    if rail {
        run(WHITE, floor + RAIL - 0.06, floor + RAIL, 0.1);
        run(WHITE, floor + 0.08, floor + 0.42, 0.03);
        run(WHITE, floor + 0.42, floor + 0.47, 0.07);
    }
    let count = (long / 0.2) as usize;
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        let mut bit = |paint: Ink, low: f32, high: f32, wide: f32, thick: f32| {
            block(
                s,
                paint,
                p.extend((low + high) / 2.0).xzy(),
                along,
                Vec3::new(wide, high - low, thick),
            )
        };
        bit(WHITE, top - 0.62, top - 0.36, 0.03, 0.03);
        if i % 2 == 0 {
            bit(DARK, top - 0.27, top - 0.21, 0.06, 0.04);
        }
        if rail {
            bit(WHITE, floor + 0.47, floor + RAIL - 0.06, 0.035, 0.035);
            if i % 2 == 0 {
                bit(DARK, floor + 0.18, floor + 0.32, 0.05, 0.04);
                bit(DARK, floor + 0.225, floor + 0.275, 0.14, 0.041);
            }
        }
    }
}

use glam::Vec3Swizzles;

pub fn draw(s: &mut Scene) {
    let runs = runs();
    for run in &runs {
        for &p in run {
            post(s, p, LOWER, LOW_EAVES - 0.12);
        }
        for pair in run.windows(2) {
            between(s, pair[0], pair[1], [LOWER, LOW_EAVES - 0.12], true);
        }
    }
    // Over the steps there is no rail.
    between(s, runs[0][0], runs[1][0], [LOWER, LOW_EAVES - 0.12], false);
    for way in [-1.0, 1.0] {
        let x = MIDDLE + way * 1.6;
        let foot = map::ground(vec2(x, BAY - 2.0));
        cube(
            s,
            WHITE,
            [x - 0.07, x + 0.07],
            [foot - 0.1, foot + 0.95],
            [BAY - 2.1, BAY - 1.96],
        );
        for y in [0.35, 0.85] {
            let (a, b) = (Vec3::new(x, foot + y, BAY - 2.0), Vec3::new(x, LOWER + y, BAY));
            ink(s, WHITE, |batch| {
                batch.tilted_block(
                    (a + b) / 2.0,
                    (b - a).normalize(),
                    Vec3::X.cross(b - a).normalize(),
                    Vec3::new(a.distance(b), 0.07, 0.07),
                )
            });
        }
    }
    upstairs(s);
}

/// The porch above: a wide arch in the middle with lattice in its corners, and a bay to each side.
fn upstairs(s: &mut Scene) {
    let (side, bay) = (1606.65, 1605.6);
    let top = EAVES - 0.12;
    cube(
        s,
        WHITE,
        [MIDDLE - 6.3, MIDDLE + 6.3],
        [UPPER - 0.2, UPPER],
        [1606.45, HOUSE[1]],
    );
    cube(
        s,
        WHITE,
        [MIDDLE - 3.1, MIDDLE + 3.1],
        [UPPER - 0.21, UPPER - 0.005],
        [bay - 0.12, 1606.45],
    );
    for way in [-1.0, 1.0] {
        let at = |u: f32, z: f32| vec2(MIDDLE + way * u, z);
        post(s, at(6.15, side), UPPER, top);
        post(s, at(3.12, side), UPPER, top);
        between(s, at(6.15, side), at(3.12, side), [UPPER, top], true);
        between(s, at(6.15, side), at(6.15, HOUSE[1]), [UPPER, top], true);
        between(s, at(3.02, side), at(3.02, bay), [UPPER, top], true);
        between(s, at(3.0, bay), at(1.0, bay), [UPPER, UPPER + 40.0], true);
    }
    // The plain panel in the middle of the rail, over the gable of the steps.
    cube(
        s,
        WHITE,
        [MIDDLE - 1.0, MIDDLE + 1.0],
        [UPPER, UPPER + RAIL],
        [bay - 0.05, bay + 0.05],
    );
    let f = north(bay);
    let u = -MIDDLE;
    let (half, spring, rise) = (2.9, UPPER + RAIL, 2.45);
    for way in [-1.0, 1.0] {
        slab(
            s,
            WHITE,
            f,
            [u + way * 3.02 - 0.09, u + way * 3.02 + 0.09],
            [UPPER, top],
            [-0.09, 0.09],
        );
    }
    slab(s, WHITE, f, [u - 2.93, u + 2.93], [top - 0.12, top], [-0.09, 0.09]);
    let (inner, outer) = (
        arch(u, half - 0.1, spring, rise - 0.1, 24),
        arch(u, half + 0.02, spring, rise + 0.02, 24),
    );
    band(s, WHITE, f, &inner, &outer, [-0.07, 0.07]);
    // The band has no face behind, and it is seen from the porch.
    band(
        s,
        WHITE,
        south(bay),
        &arch(MIDDLE, half - 0.1, spring, rise - 0.1, 24),
        &arch(MIDDLE, half + 0.02, spring, rise + 0.02, 24),
        [0.06, 0.071],
    );
    let every = 0.2;
    for way in [-1.0, 1.0] {
        for i in 1..15 {
            let across = i as f32 * every;
            let low = spring + rise * (1.0 - (across / half).min(1.0).powi(2)).sqrt();
            if top - 0.12 - low > 0.05 {
                let at = u + way * across;
                slab(s, WHITE, f, [at - 0.022, at + 0.022], [low, top - 0.12], [-0.015, 0.02]);
            }
        }
        for i in 1..14 {
            let v = top - 0.12 - i as f32 * every;
            let t = (v - spring) / rise;
            if (0.0..1.0).contains(&t) {
                let from = half * (1.0 - t * t).sqrt();
                let ends = [u + way * from, u + way * 2.93];
                slab(
                    s,
                    WHITE,
                    f,
                    [ends[0].min(ends[1]), ends[0].max(ends[1])],
                    [v - 0.022, v + 0.022],
                    [-0.02, 0.015],
                );
            }
        }
    }
}
