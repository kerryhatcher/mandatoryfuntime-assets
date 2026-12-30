//! The bandstand in Central City Park, 1871: a six-sided stage on a high base of boards, with a stair on its south
//! side, arches between the posts, and a tin dome. The stair and the stage can be walked on.
//!
//! Places are in the block coordinates of the map. Heights are above the lab's floor, 103.0 m above sea level. Sources
//! are in `docs/research/central-city-park-bandstand.md`.

mod roof;

use std::{
    f32::consts::{FRAC_PI_3, FRAC_PI_6, TAU},
    sync::LazyLock,
};

use glam::{Vec2, Vec3, vec2};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            kit::Model,
            outdoors::{rect, shrub, steps, up},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Central City Park",
    evidence: &[
        Evidence {
            what: "Place, size and height of the roof and the dome, and which side the stair is on",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Base, stair, posts, arches, eaves, dome, and colours",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, Central City Park Bandstand, one of 2023",
        },
        Evidence {
            what: "Height of the stage",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: MIDDLE,
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(hexagon(EAVES), EDGE)],

    contents: |s| {
        base(s);
        stage(s);
        stair(s);
        roof::draw(s);
        plaque(s);
        shrub(s, BUSH, 0.6, Mat::FreshLeaf);
        MODEL.draw(s);
    },
    ground: |s, tile| s.lay(tile, Mat::RedPaver, &rect(BRICKS), 2),
};

const MIDDLE: Vec2 = vec2(1262.65, -321.04);
const BLUE: Ink = C(0x3e5866);
const DARK: Ink = C(0x324854);
const CREAM: Ink = C(0xcfba93);
const SHADE: Ink = C(0xb5a17c);
const PLAQUE: Vec2 = vec2(1259.9, -315.1);
const BUSH: Vec2 = vec2(1268.3, -320.6);
const BRICKS: [f32; 4] = [1260.9, -314.6, 1264.4, -312.7];

/// From the middle to the corners of the base, the stage, the posts and the roof.
const BASE: f32 = 4.55;
const STAGE: f32 = 3.8;
const POSTS: f32 = 3.45;
const EAVES: f32 = 4.85;
const GROUND: f32 = -15.15;
const FLOOR: f32 = -12.25;
/// The edge of the roof.
const EDGE: f32 = -7.8;
/// The stair: half its width, and where it starts.
const HALF: f32 = 0.85;
const FIRST: f32 = -314.2;

/// The corners of a six-sided shape with flat sides to the north and south.
fn corners(r: f32) -> impl Iterator<Item = Vec2> {
    (0..6).map(move |i| MIDDLE + r * Vec2::from_angle(i as f32 * FRAC_PI_3))
}
fn hexagon(r: f32) -> Vec<[f32; 2]> {
    corners(r).map(Into::into).collect()
}
/// How far the sides are from the middle, for a shape whose corners are at `r`.
fn flat(r: f32) -> f32 {
    r * FRAC_PI_6.cos()
}
/// The six sides of a shape. The second, `i` = 1, is the south side with the stair.
fn sides(r: f32) -> impl Iterator<Item = Face> {
    (0..6).map(move |i| {
        let out = Vec2::from_angle((i as f32 + 0.5) * FRAC_PI_3);
        let at = MIDDLE + flat(r) * out;
        Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(out.x, 0.0, out.y))
    })
}

/// The head of the stair, at the edge of the stage.
fn head() -> Vec2 {
    MIDDLE + Vec2::Y * (flat(STAGE) - 0.02)
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.floor(hexagon(STAGE), FLOOR, 0.12, Mat::Slate, Mat::Slate);
    let foot = vec2(MIDDLE.x, FIRST);
    steps(
        &mut m,
        foot,
        head(),
        HALF * 2.0,
        [map::ground(foot) - 0.02, FLOOR],
        Mat::Slate,
    );
    m
});

/// The base: upright boards, a slope, and two steps out under the stage.
fn base(s: &mut Scene) {
    let ring = |r: f32, y: f32| corners(r).map(|p| Vec3::new(p.x, y, p.y)).collect::<Vec<_>>();
    let mut skirt = |paint: Ink, (r0, y0): (f32, f32), (r1, y1): (f32, f32)| {
        let (low, high) = (ring(r0, y0), ring(r1, y1));
        for i in 0..6 {
            let j = (i + 1) % 6;
            let middle = (low[i] + low[j]) / 2.0;
            let out = Vec3::new(middle.x - MIDDLE.x, 0.0, middle.z - MIDDLE.y).normalize();
            let toward = middle + out * 200.0 + Vec3::Y * if y1 < y0 + 0.02 { 2000.0 } else { 100.0 };
            sheet3(s, paint, &[low[i], low[j], high[j], high[i]], toward);
        }
    };
    let step = GROUND + 1.15;
    skirt(BLUE, (BASE - 0.03, GROUND - 0.8), (BASE - 0.05, step));
    skirt(DARK, (BASE + 0.03, step - 0.07), (BASE + 0.03, step));
    skirt(DARK, (BASE + 0.03, step), (4.38, step + 0.02));
    skirt(BLUE, (4.38, step + 0.02), (4.27, step + 0.5));
    skirt(BLUE, (4.27, step + 0.5), (4.1, step + 0.9));
    skirt(BLUE, (4.1, step + 0.9), (3.86, step + 1.2));
    skirt(DARK, (3.95, step + 1.2), (3.95, step + 1.36));
    skirt(DARK, (3.95, step + 1.36), (3.72, step + 1.37));
    skirt(BLUE, (3.72, step + 1.37), (3.72, FLOOR - 0.12));
    // The gaps between the boards.
    for f in sides(BASE - 0.03) {
        for i in 1..6 {
            let v = GROUND + i as f32 * 0.19;
            slab(
                s,
                DARK,
                f,
                [-BASE / 2.0 + 0.03, BASE / 2.0 - 0.03],
                [v, v + 0.02],
                [-0.02, 0.012],
            );
        }
    }
    for f in sides(3.72) {
        slab(s, DARK, f, [-1.88, 1.88], [FLOOR - 0.2, FLOOR - 0.13], [0.0, 0.1]);
    }
}

fn stage(s: &mut Scene) {
    for (i, f) in sides(POSTS).enumerate() {
        let reach = POSTS / 2.0;
        // The south side is open where the stair comes up.
        let parts = if i == 1 {
            vec![[-reach, -HALF - 0.1], [HALF + 0.1, reach]]
        } else {
            vec![[-reach, reach]]
        };
        for u in parts {
            slab(s, BLUE, f, u, [FLOOR + 0.86, FLOOR + 0.94], [-0.06, 0.06]);
            slab(s, CREAM, f, u, [FLOOR + 0.1, FLOOR + 0.17], [-0.03, 0.03]);
            lattice(s, f, u, |_| FLOOR + 0.17, 0.69);
        }
    }
    for i in 0..6 {
        let out = Vec2::from_angle(i as f32 * FRAC_PI_3);
        let at = MIDDLE + out * POSTS;
        let out = Vec3::new(out.x, 0.0, out.y);
        post(s, Vec3::new(at.x, 0.0, at.y), out);
    }
}

/// Boards with rows of holes between them, on a foot that may slope.
fn lattice(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], foot: impl Fn(f32) -> f32, high: f32) {
    let count = ((u1 - u0) / 0.15).round().max(1.0) as usize;
    let step = (u1 - u0) / count as f32;
    for i in 0..count {
        let u = u0 + (i as f32 + 0.5) * step;
        let v = foot(u);
        slab(s, CREAM, f, [u - 0.03, u + 0.03], [v, v + high], [-0.015, 0.015]);
        for row in 0..4 {
            let at = v + high * (row as f32 + if i % 2 == 0 { 0.3 } else { 0.8 }) / 4.0;
            slab(
                s,
                CREAM,
                f,
                [u - step / 2.0, u + step / 2.0],
                [at - 0.025, at + 0.025],
                [-0.011, 0.011],
            );
        }
    }
}

/// A square post with sunk panels, and a head for the arches to stand on.
fn post(s: &mut Scene, at: Vec3, out: Vec3) {
    for turn in 0..4 {
        let way = if turn % 2 == 0 { out } else { Vec3::Y.cross(out) } * if turn < 2 { 1.0 } else { -1.0 };
        let f = Face::new(at + way * 0.17, way);
        panel(s, CREAM, f, [-0.17, 0.17], [FLOOR, roof::SPRING], 0.0);
        for u in [-0.075, 0.075] {
            for v in [[FLOOR + 0.12, FLOOR + 0.66], [FLOOR + 1.15, roof::SPRING - 0.55]] {
                panel(s, BLUE, f, [u - 0.045, u + 0.045], v, 0.008);
            }
        }
    }
    let along = Vec3::Y.cross(out);
    for (y, size, tall) in [
        (FLOOR + 0.03, 0.4, 0.06),
        (roof::SPRING - 0.42, 0.42, 0.08),
        (roof::SPRING - 0.12, 0.44, 0.1),
        (roof::SPRING - 0.03, 0.52, 0.08),
    ] {
        block(s, CREAM, at + Vec3::Y * y, along, Vec3::new(size, tall, size));
    }
}

/// The rails of the stair: three posts on each side, and boards between two sloping rails.
fn stair(s: &mut Scene) {
    let foot = map::ground(vec2(MIDDLE.x, FIRST));
    let end = head().y;
    let high = |z: f32| foot + (FLOOR - foot) * ((FIRST - z) / (FIRST - end)).clamp(0.0, 1.0);
    for way in [-1.0, 1.0] {
        let f = Face::new(Vec3::new(MIDDLE.x + way * (HALF + 0.05), 0.0, 0.0), Vec3::X * way);
        // `u` runs along z, forwards or backwards.
        let sign = f.right.z;
        let p = |z: f32, up: f32| [z * sign, high(z) + up];
        let half = (FIRST + end) / 2.0;
        for (z, up) in [(FIRST - 0.05, 1.12), (half, 1.12), (end - 0.05, 1.05)] {
            let u = z * sign;
            let foot = if z == half { foot - 0.6 } else { high(z) - 0.6 };
            slab(s, CREAM, f, [u - 0.09, u + 0.09], [foot, high(z) + up], [-0.09, 0.09]);
            slab(
                s,
                BLUE,
                f,
                [u - 0.12, u + 0.12],
                [high(z) + up, high(z) + up + 0.06],
                [-0.12, 0.12],
            );
        }
        for (a, b) in [(FIRST - 0.14, half + 0.09), (half - 0.09, end + 0.04)] {
            bar(s, BLUE, f, p(a, 0.95), p(b, 0.95), 0.08, [-0.06, 0.06]);
            bar(s, CREAM, f, p(a, 0.2), p(b, 0.2), 0.06, [-0.03, 0.03]);
            let u = [(a * sign).min(b * sign), (a * sign).max(b * sign)];
            lattice(s, f, u, |u| high(u * sign) + 0.22, 0.7);
        }
        // The board that carries the steps.
        bar(s, BLUE, f, p(FIRST, -0.12), p(end, -0.12), 0.3, [-0.06, 0.03]);
        slab(
            s,
            BLUE,
            f,
            [
                ((end - 0.1) * sign).min((end - 0.45) * sign),
                ((end - 0.1) * sign).max((end - 0.45) * sign),
            ],
            [FLOOR + 0.86, FLOOR + 0.94],
            [-0.05, 0.05],
        );
    }
}

/// The plaque of the Daughters of the Confederacy on its post. Its words are left out.
fn plaque(s: &mut Scene) {
    let f = Face::new(up(PLAQUE, 0.0), Vec3::new(-0.35, 0.0, 1.0));
    slab(s, DARK, f, [-0.045, 0.045], [-0.3, 1.25], [-0.045, 0.045]);
    slab(s, C(0x3f4a44), f, [-0.42, 0.42], [1.25, 1.8], [-0.03, 0.03]);
    for i in 0..6 {
        slab(
            s,
            C(0x8d9484),
            f,
            [-0.34, 0.34],
            [1.33 + i as f32 * 0.07, 1.35 + i as f32 * 0.07],
            [0.03, 0.036],
        );
    }
}
