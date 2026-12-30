//! What is round the Otis Redding Center: the blue screen, the Zelma Redding Amphitheater with its lawn and planters, the basin
//! with the statue, and the parking places on the lane. Places are in feet and tenths on the site plan, as `at` reads them.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use crate::{
    batch::contains,
    city::{
        Mat, Scene,
        world::{
            graves::level_wall,
            house::Site,
            kit::Model,
            outdoors,
            parcels::st_joseph_church::shapes::{
                Ink::{C, M},
                *,
            },
        },
    },
    map,
};

/// The floor of the building, and the ground at its stage and at the corner of Cherry Street.
const FLOOR: f32 = 4.94;
const APRON: f32 = 3.73;
const CORNER: f32 = 2.95;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-101.05, 197.01, 123.0));

/// A place on the site plan. 21.33 of its units are a metre.
fn at([x, y]: [f32; 2]) -> Vec2 {
    SITE.at((973.0 - x) / 21.33, (y - 366.0) / 21.33)
}
fn line(points: &[[f32; 2]]) -> Vec<Vec2> {
    points.iter().map(|&p| at(p)).collect()
}
fn plan(points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    points.iter().map(|&p| at(p).into()).collect()
}

const PLAZA: [[f32; 2]; 13] = [
    [973.0, 330.0],
    [1722.0, 330.0],
    [1790.0, 285.0],
    [1895.0, 282.0],
    [1980.0, 325.0],
    [2085.0, 480.0],
    [2070.0, 560.0],
    [1965.0, 610.0],
    [1775.0, 520.0],
    [1372.0, 805.0],
    [1015.0, 1060.0],
    [1000.0, 1040.0],
    [973.0, 760.0],
];
const TURF: [[f32; 2]; 8] = [
    [1142.0, 450.0],
    [1668.0, 450.0],
    [1682.0, 487.0],
    [1190.0, 812.0],
    [1204.0, 740.0],
    [1206.0, 690.0],
    [1194.0, 600.0],
    [1120.0, 470.0],
];
/// The planters, and how high the wall round each is above the lab's floor.
const PLANTERS: [(&[[f32; 2]], f32); 5] = [
    (
        &[[977.0, 370.0], [1218.0, 370.0], [1218.0, 408.0], [977.0, 408.0]],
        4.38,
    ),
    (
        &[[1222.0, 370.0], [1722.0, 370.0], [1722.0, 408.0], [1222.0, 408.0]],
        3.8,
    ),
    (
        &[[1366.0, 772.0], [1736.0, 484.0], [1762.0, 512.0], [1392.0, 800.0]],
        3.8,
    ),
    (
        &[[982.0, 414.0], [1016.0, 414.0], [1016.0, 490.0], [985.0, 530.0]],
        3.92,
    ),
    (
        &[[1022.0, 806.0], [1066.0, 806.0], [1136.0, 918.0], [1090.0, 950.0]],
        3.92,
    ),
];
/// The low wall with the name, from the lane to the avenue.
const NAME: [[f32; 2]; 5] = [
    [1888.0, 512.0],
    [1839.0, 499.0],
    [1803.0, 463.0],
    [1790.0, 414.0],
    [1790.0, 366.0],
];
const BASIN: [f32; 2] = [1901.0, 404.0];
const LAMPS: [[f32; 2]; 4] = [[1150.0, 389.0], [1690.0, 389.0], [1392.0, 776.0], [1728.0, 512.0]];

fn trees_of([a, b]: [[f32; 2]; 2], count: usize) -> impl Iterator<Item = [f32; 2]> {
    (0..count).map(move |i| {
        let t = (i as f32 + 0.5) / count as f32;
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    })
}
/// The young trees in the planters: place and foot.
fn trees() -> Vec<(Vec2, f32)> {
    let rows = [
        ([[985.0, 389.0], [1212.0, 389.0]], 9, 4.3),
        ([[1232.0, 389.0], [1712.0, 389.0]], 10, 3.72),
        ([[1390.0, 772.0], [1738.0, 501.0]], 10, 3.72),
    ];
    rows.into_iter()
        .flat_map(|(row, n, foot)| trees_of(row, n).map(move |p| (at(p), foot)))
        .collect()
}

pub fn level(p: Vec2, natural: f32) -> f32 {
    static OUTLINE: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| plan(&PLAZA));
    if p.distance_squared(at([1500.0, 600.0])) > 3600.0 || !contains(&OUTLINE, p) {
        return natural;
    }
    let along = 973.0 - (p - SITE.at(0.0, 0.0)).dot(SITE.0.u) * 21.33;
    APRON + (CORNER - APRON) * ((along - 1200.0) / 520.0).clamp(0.0, 1.0)
}

pub fn signs(m: &mut Model) {
    let ends = line(&NAME);
    for (i, word) in ["ZELMA", "REDDING", "AMPHITHEATER"].into_iter().enumerate() {
        // The last word is on the straight end.
        let (a, b) = if i == 2 {
            (ends[3], ends[4])
        } else {
            (ends[i], ends[i + 1])
        };
        let out = (at(BASIN) - (a + b) / 2.0).reject_from((b - a).normalize()).normalize();
        m.sign(
            word,
            Mat::Bark,
            (a + b) / 2.0 + out * 0.17,
            CORNER + 0.85,
            out,
            if i == 2 { 0.029 } else { 0.036 },
        );
    }
    // The name on both sides of the screen.
    for (middle, out) in [(SITE.at(4.4, -0.42), -SITE.0.v), (SITE.at(-0.42, 4.6), -SITE.0.u)] {
        for (text, y, dot) in [("OTIS REDDING", 4.2, 0.05), ("CENTER FOR THE ARTS", 3.55, 0.035)] {
            m.sign(text, Mat::Trim, middle, FLOOR + y, out, dot);
        }
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    let outline = |points: &[[f32; 2]]| plan(points);
    s.lay(
        tile,
        Mat::Asphalt,
        &outline(&[
            [1010.0, 1075.0],
            [1372.0, 815.0],
            [1775.0, 530.0],
            [1955.0, 640.0],
            [1990.0, 720.0],
            [1130.0, 1290.0],
            [800.0, 1270.0],
            [712.0, 1175.0],
            [980.0, 1165.0],
        ]),
        1,
    );
    s.lay(
        tile,
        Mat::RedPaver,
        &outline(&[[325.0, 274.0], [1722.0, 274.0], [1722.0, 338.0], [325.0, 338.0]]),
        2,
    );
    s.lay(tile, Mat::Concrete, &outline(&PLAZA), 2);
    s.lay(tile, Mat::Green, &outline(&TURF), 3);
    s.lay(tile, Mat::RedPaver, &outdoors::round(at(BASIN), 4.3, 28), 3);
    for i in 0..=10 {
        let t = i as f32 / 10.0;
        let a = at([1160.0 + 630.0 * t, 985.0 - 415.0 * t]);
        let b = at([1160.0 + 630.0 * t + 112.0, 985.0 - 415.0 * t + 34.0]);
        s.lay_path(tile, Mat::WhitePaint, &[a, b], 0.1, 3);
    }
}

pub fn draw(s: &mut Scene) {
    screen(s);
    for (outline, top) in PLANTERS {
        let ring = line(outline);
        for i in 0..ring.len() {
            level_wall(
                s,
                [C(0xb9b6ad), C(0xc6c3ba)],
                ring[i],
                ring[(i + 1) % ring.len()],
                0.2,
                top,
            );
        }
        let bed: Vec<Vec3> = ring.iter().map(|&p| outdoors::up(p, 0.0).with_y(top - 0.09)).collect();
        sheet3(s, M(Mat::Mulch), &bed, bed[0] + Vec3::Y * 1e4);
    }
    for (i, (p, foot)) in trees().into_iter().enumerate() {
        tree(s, p, foot, 3.4 + 0.25 * ((i * 7) % 5) as f32);
        let by = p + (at([1100.0, 389.0]) - at([1000.0, 389.0])).normalize() * 0.5;
        shrub(
            s,
            by,
            foot,
            0.42,
            if i % 3 == 0 { M(Mat::Coral) } else { M(Mat::DarkLeaf) },
        );
    }
    for (row, foot, count) in [
        ([[998.0, 424.0], [998.0, 505.0]], 3.84, 5),
        ([[1046.0, 820.0], [1104.0, 925.0]], 3.84, 5),
    ] {
        for p in trees_of(row, count) {
            shrub(s, at(p), foot, 0.45, M(Mat::DarkLeaf));
        }
    }
    for pair in line(&NAME).windows(2) {
        level_wall(s, [C(0xb4b1a8), C(0xc0bdb4)], pair[0], pair[1], 0.3, CORNER + 1.15);
    }
    let (a, b) = (at(NAME[1]), at(NAME[2]));
    let out = (at(BASIN) - (a + b) / 2.0).reject_from((b - a).normalize()).normalize();
    let f = Face::new(outdoors::up((a + b) / 2.0, 0.0).with_y(CORNER), vec3(out.x, 0.0, out.y));
    slab(s, C(0xb08a3e), f, [-0.42, 0.42], [0.2, 0.62], [0.14, 0.17]);
    slab(s, C(0x4b4a34), f, [-0.38, 0.38], [0.24, 0.58], [0.16, 0.19]);
    LAMPS.iter().for_each(|&p| lamp(s, at(p)));
    basin(s);
}

/// The blue metal screen round the corner: high at the corner and lower to both ends, and full of small holes.
fn screen(s: &mut Scene) {
    let corner = SITE.at(-0.36, -0.36);
    for (out, long, turn) in [(-SITE.0.v, 9.5, 1.0), (-SITE.0.u, 9.9, -1.0)] {
        let f = Face::new(vec3(corner.x, FLOOR, corner.y), vec3(out.x, 0.0, out.y));
        let top = |u: f32| 7.7 - 2.3 * u / long;
        prism(
            s,
            C(0x1f3f86),
            f,
            &[
                [0.0, -1.1],
                [turn * long, -1.1],
                [turn * long, top(long)],
                [0.0, top(0.0)],
            ],
            [-0.08, 0.0],
        );
        for i in 0..(long / 0.42) as usize {
            for k in 0..15 {
                let (u, y) = (
                    0.3 + 0.42 * i as f32,
                    -0.7 + 0.55 * k as f32 + 0.16 * ((i * 5) % 7) as f32 / 2.0,
                );
                // Not behind the letters.
                if y + 0.3 < top(u) && !((2.0..7.6).contains(&u) && (3.0..5.1).contains(&y)) && (i * 3 + k * 5) % 4 != 0
                {
                    slab(
                        s,
                        C(0x4a6bb4),
                        f,
                        [turn * u - 0.03, turn * u + 0.03],
                        [y, y + 0.2],
                        [-0.02, 0.015],
                    );
                }
            }
        }
    }
}

fn tree(s: &mut Scene, p: Vec2, foot: f32, high: f32) {
    let p = [p.x, p.y];
    drum(
        s,
        M(Mat::Bark),
        p,
        (foot - 0.1, 0.045),
        (foot + high * 0.4, 0.03),
        6,
        0.0,
    );
    lathe(
        s,
        M(Mat::FreshLeaf),
        p,
        &[
            (foot + high * 0.24, 0.12),
            (foot + high * 0.34, 0.62),
            (foot + high * 0.55, 0.52),
            (foot + high * 0.8, 0.27),
            (foot + high, 0.02),
        ],
        8,
        foot + p[0],
    );
}
fn shrub(s: &mut Scene, p: Vec2, foot: f32, r: f32, paint: Ink) {
    lathe(
        s,
        paint,
        p.into(),
        &[
            (foot - 0.08, r * 0.7),
            (foot + r * 0.4, r),
            (foot + r * 0.9, r * 0.7),
            (foot + r * 1.15, 0.03),
        ],
        8,
        p.x,
    );
}

/// A tall black pole with four flat heads.
fn lamp(s: &mut Scene, p: Vec2) {
    let foot = map::ground(p);
    let at = [p.x, p.y];
    drum(
        s,
        M(Mat::Concrete),
        at,
        (foot - 0.2, 0.28),
        (foot + 0.75, 0.28),
        12,
        0.0,
    );
    drum(s, C(0x1b1c1f), at, (foot + 0.75, 0.1), (foot + 9.0, 0.09), 8, 0.0);
    for i in 0..4 {
        let way = Vec2::from_angle(0.6 + i as f32 * std::f32::consts::FRAC_PI_2);
        let q = p + way * 0.55;
        block(
            s,
            C(0x1b1c1f),
            vec3(q.x, foot + 9.0 + 0.004 * i as f32, q.y),
            vec3(way.x, 0.0, way.y),
            vec3(0.85, 0.09, 0.3),
        );
        block(
            s,
            M(Mat::LampWarm),
            vec3(q.x, foot + 8.94, q.y),
            vec3(way.x, 0.0, way.y),
            vec3(0.5, 0.05, 0.22),
        );
    }
}

/// The round basin, and in it a singer of bronze who sits on tree stumps with a guitar.
fn basin(s: &mut Scene) {
    let (p, foot) = (at(BASIN), map::ground(at(BASIN)));
    let round = [p.x, p.y];
    lathe(
        s,
        C(0xbdbab1),
        round,
        &[(foot - 0.3, 2.6), (foot + 0.55, 2.6), (foot + 0.55, 2.3)],
        32,
        0.0,
    );
    lathe(s, C(0x26334a), round, &[(foot + 0.55, 2.3), (foot + 0.3, 2.3)], 32, 0.0);
    lathe(
        s,
        M(Mat::Water),
        round,
        &[(foot + 0.36, 2.3), (foot + 0.36, 0.0)],
        32,
        0.0,
    );
    // He looks at the corner of the two streets.
    let look = -SITE.0.u;
    let side = vec2(look.y, -look.x);
    let base = foot + 0.3;
    let spot = |a: f32, b: f32, y: f32| vec3(p.x + side.x * a + look.x * b, base + y, p.y + side.y * a + look.y * b);
    let (wood, bronze, guitar) = (C(0x3a2c22), C(0x4c3828), C(0x6b4526));
    for (a, b, r, high) in [
        (0.0, -0.1, 0.42, 1.25),
        (-0.62, 0.05, 0.38, 0.95),
        (0.05, 0.62, 0.42, 0.6),
        (0.68, 0.5, 0.36, 0.2),
    ] {
        let q = spot(a, b, 0.0);
        lathe(
            s,
            wood,
            [q.x, q.z],
            &[(base - 0.2, r * 1.06), (base + high, r), (base + high, 0.0)],
            14,
            a,
        );
    }
    // Limbs: from, to and thickness.
    let mut limb = |a: Vec3, b: Vec3, thick: f32| {
        let way = b - a;
        s_block(s, bronze, (a + b) / 2.0, way, thick);
    };
    limb(spot(-0.17, 0.0, 1.38), spot(-0.2, 0.55, 1.4), 0.2);
    limb(spot(-0.2, 0.55, 1.42), spot(-0.12, 0.6, 0.7), 0.16);
    limb(spot(0.17, 0.0, 1.38), spot(0.3, 0.55, 1.3), 0.2);
    limb(spot(0.3, 0.55, 1.32), spot(0.5, 0.6, 0.3), 0.16);
    limb(spot(-0.3, -0.02, 1.98), spot(-0.45, 0.22, 1.66), 0.14);
    limb(spot(-0.45, 0.22, 1.66), spot(-0.14, 0.42, 1.62), 0.12);
    limb(spot(0.3, -0.02, 1.98), spot(0.48, 0.24, 1.68), 0.14);
    limb(spot(0.48, 0.24, 1.68), spot(0.52, 0.48, 1.74), 0.12);
    let chest = spot(0.0, -0.04, 0.0);
    lathe(
        s,
        bronze,
        [chest.x, chest.z],
        &[
            (base + 1.25, 0.24),
            (base + 1.6, 0.23),
            (base + 1.95, 0.31),
            (base + 2.1, 0.1),
            (base + 2.18, 0.09),
        ],
        12,
        0.0,
    );
    let head = spot(0.0, 0.02, 0.0);
    lathe(
        s,
        bronze,
        [head.x, head.z],
        &[
            (base + 2.12, 0.05),
            (base + 2.2, 0.12),
            (base + 2.34, 0.15),
            (base + 2.46, 0.13),
            (base + 2.52, 0.02),
        ],
        12,
        0.0,
    );
    let f = Face::new(spot(-0.08, 0.3, 1.55), vec3(look.x, 0.0, look.y));
    disc_body(s, guitar, f);
}

fn s_block(s: &mut Scene, paint: Ink, middle: Vec3, way: Vec3, thick: f32) {
    // An upright limb is a stack of level blocks, so that it may lean.
    let n = 5;
    for i in 0..n {
        let t = (i as f32 + 0.5) / n as f32 - 0.5;
        let flat = way.with_y(0.0).try_normalize().unwrap_or(Vec3::X);
        let size = vec3(
            way.with_y(0.0).length() / n as f32 + thick,
            way.y.abs() / n as f32 + thick * 0.8,
            thick * (1.0 - 0.02 * i as f32),
        );
        block(s, paint, middle + way * t, flat, size);
    }
}
fn disc_body(s: &mut Scene, paint: Ink, f: Face) {
    prism(
        s,
        paint,
        f,
        &[
            [-0.3, -0.12],
            [-0.18, -0.19],
            [-0.02, -0.12],
            [0.12, -0.13],
            [0.18, 0.0],
            [0.12, 0.13],
            [-0.02, 0.12],
            [-0.18, 0.19],
            [-0.3, 0.12],
        ],
        [0.02, 0.14],
    );
    slab(s, paint, f, [0.16, 0.72], [0.0, 0.05], [0.09, 0.13]);
}
