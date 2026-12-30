//! The lodge beside the main gate, with its veranda and round porch, and the round kiosk on the lawn across the drive.
//!
//! Places are `[u, v]` from the south-west corner of the roof: `u` along the gable that looks to the street, `v` in from it.

use super::*;

pub static LODGE: LazyLock<Site> = LazyLock::new(|| Site::new(-946.3, -491.0, -18.2));
pub const GROUND: f32 = 19.4;
/// The walls of the house and of the lean-to on its west side.
const BODY: [f32; 4] = [0.35, 0.35, 6.05, 8.2];
const LEAN: [f32; 4] = [-2.75, 1.4, 0.4, 5.3];
const EAVES: f32 = 23.45;
const RIDGE: f32 = 27.0;
const RIDGE_AT: f32 = 3.2;
/// The middle of the round porch and the radius of its eaves.
const PORCH: [f32; 2] = [9.9, 5.6];
const PORCH_R: f32 = 2.4;
pub const FLOOR: f32 = 19.62;
/// The middle of the kiosk and the radius of its eaves.
pub const KIOSK: Vec2 = Vec2::new(-921.2, -505.3);
const KIOSK_R: f32 = 2.25;

const WHITE: Ink = C(0xd9d6cb);
const CREAM: Ink = C(0xdcd8c8);
const RED: Ink = C(0x93393a);
const DARK_RED: Ink = C(0x7d2f31);
const GREEN: Ink = C(0x1f4238);
const NIGHT: Ink = C(0x20262a);

/// The posts of the round porch, by their direction from its middle, and those of the veranda.
fn posts() -> Vec<([f32; 2], f32)> {
    let round = [-82.0_f32, -28.0, 26.0, 80.0].map(|a| {
        let a = a.to_radians();
        ([PORCH[0] + 2.02 * a.cos(), PORCH[1] + 2.02 * a.sin()], FLOOR)
    });
    let square = [[8.42, 1.12], [6.281, 1.12], [8.42, 4.05]].map(|p| (p, FLOOR + 1.0));
    round.into_iter().chain(square).collect()
}
/// The low walls of the veranda.
const PARAPETS: [[f32; 4]; 2] = [[6.05, 0.95, 8.6, 1.28], [8.27, 1.28, 8.6, 4.22]];

fn kiosk_posts() -> [Vec2; 6] {
    std::array::from_fn(|i| KIOSK + Vec2::from_angle((i as f32 + 0.5) * TAU / 6.0) * 1.85)
}
fn kiosk_floor() -> f32 {
    map::ground(KIOSK) + 0.1
}

pub fn build(m: &mut Model) {
    let site = &*LODGE;
    m.floor(
        site.plan([6.0, 1.0, 8.5, 8.1]),
        FLOOR,
        0.5,
        Mat::Concrete,
        Mat::Concrete,
    );
    let c = site.at(PORCH[0], PORCH[1]);
    m.floor(
        wound(outdoors::round(c, 2.25, 20)),
        FLOOR - 0.004,
        0.5,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        wound(outdoors::round(KIOSK, 2.1, 20)),
        kiosk_floor(),
        0.4,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.light(c, 22.2, 700.0, 7.0);
    m.light(site.at(7.3, 3.0), 22.3, 400.0, 6.0);
}

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    vec![
        (LODGE.plan(BODY), GROUND - 0.6, 25.0),
        (LODGE.plan(LEAN), GROUND - 0.6, 22.6),
    ]
}

const FOUNTAIN: Vec2 = Vec2::new(-944.2, -488.8);
/// Shrubs in the bed and by the west side: place, radius and height.
const SHRUBS: [([f32; 2], f32, f32); 6] = [
    ([-940.2, -491.2], 1.35, 3.2),
    ([-948.6, -489.9], 1.2, 1.5),
    ([-946.7, -489.7], 1.0, 1.3),
    ([-950.0, -490.6], 0.9, 1.4),
    ([-942.5, -487.3], 0.45, 0.6),
    ([-945.8, -486.9], 0.45, 0.6),
];
/// The bed of mulch before the gable.
const BED: [[f32; 2]; 12] = [
    [-949.7, -488.4],
    [-948.2, -486.7],
    [-946.4, -485.5],
    [-944.6, -484.9],
    [-942.6, -484.9],
    [-941.0, -485.5],
    [-939.6, -486.7],
    [-938.7, -488.2],
    [-938.4, -489.8],
    [-938.4, -493.1],
    [-943.0, -491.6],
    [-947.3, -490.2],
];

fn conditioner() -> Site {
    Site::new(-949.4, -496.7, -18.2)
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Mulch, &wound(BED.to_vec()), 4);
    // The ring of plants round the kiosk, and its path of light brick.
    s.lay(tile, Mat::Mulch, &outdoors::round(KIOSK, 3.3, 24), 3);
    s.lay(
        tile,
        Mat::Paver,
        &wound(vec![
            [-930.0, -503.4],
            [-923.0, -505.8],
            [-922.4, -504.1],
            [-928.6, -501.8],
        ]),
        5,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &wound(vec![
            [-918.8, -511.8],
            [-912.9, -514.0],
            [-910.6, -508.9],
            [-912.9, -509.4],
        ]),
        3,
    );
    s.lay(tile, Mat::Concrete, &conditioner().plan([-0.55, -0.55, 0.55, 0.55]), 3);
}

/// Three rows: two of small teeth between two edges that stand out, as the bricks do.
fn teeth(s: &mut Scene, f: Face, [a, b]: [f32; 2], y: f32) {
    slab(s, WHITE, f, [a, b], [y + 0.12, y + 0.2], [-0.02, 0.05]);
    let count = ((b - a) / 0.16).round() as usize;
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
        slab(s, WHITE, f, [u - 0.04, u + 0.04], [y, y + 0.12], [-0.02, 0.04]);
    }
}

/// A red cone with seams on a white cornice, over so many sides, with its finial.
fn cone(s: &mut Scene, at: Vec2, r: f32, [eaves, tip]: [f32; 2]) {
    const SIDES: usize = 24;
    let p = [at.x, at.y];
    lathe(
        s,
        CREAM,
        p,
        &[
            (eaves - 0.28, r - 0.32),
            (eaves - 0.27, r - 0.12),
            (eaves - 0.12, r - 0.05),
            (eaves - 0.02, r),
        ],
        SIDES,
        0.0,
    );
    let rise = tip - eaves;
    let profile = [
        (eaves - 0.02, r + 0.03),
        (eaves + 0.05, r + 0.03),
        (eaves + rise * 0.3, r * 0.68),
        (eaves + rise * 0.62, r * 0.35),
        (eaves + rise * 0.93, r * 0.09),
        (tip, 0.1),
    ];
    lathe(s, RED, p, &profile, SIDES, 0.0);
    for i in 0..SIDES {
        let out = Vec2::from_angle(i as f32 / SIDES as f32 * TAU);
        let on = |(y, r): (f32, f32)| {
            let q = at + out * r;
            vec3(q.x, y + 0.012, q.y)
        };
        for w in profile[1..5].windows(2) {
            beam(s, DARK_RED, on(w[0]), on(w[1]), [0.03, 0.03]);
        }
    }
    lathe(
        s,
        RED,
        p,
        &[
            (tip - 0.02, 0.14),
            (tip + 0.2, 0.09),
            (tip + 0.32, 0.24),
            (tip + 0.42, 0.2),
            (tip + 0.5, 0.06),
            (tip + 0.56, 0.1),
            (tip + 0.64, 0.08),
            (tip + 0.68, 0.0),
        ],
        12,
        0.0,
    );
}

/// The boards under a round roof.
fn boards(s: &mut Scene, at: Vec2, r: f32, y: f32) {
    let ring: Vec<Vec3> = outdoors::round(at, r, 24)
        .into_iter()
        .map(|[x, z]| vec3(x, y, z))
        .collect();
    sheet3(s, CREAM, &ring, ring[0] - Vec3::Y * 1000.0);
}

/// A square post with a cap, and brackets that curve out to both sides of it along a line.
fn post(s: &mut Scene, at: Vec2, along: Vec2, [low, high]: [f32; 2]) {
    let way = vec3(along.x, 0.0, along.y);
    for (wide, [a, b]) in [
        (0.34, [low - 0.02, low + 0.2]),
        (0.25, [low + 0.2, high - 0.5]),
        (0.34, [high - 0.5, high - 0.42]),
        (0.3, [high - 0.42, high]),
    ] {
        block(s, CREAM, vec3(at.x, (a + b) / 2.0, at.y), way, vec3(wide, b - a, wide));
    }
    let f = Face::new(vec3(at.x, 0.0, at.y), Vec3::Y.cross(way).normalize());
    for side in [-1.0, 1.0] {
        let line = [
            [0.14, high - 1.15],
            [0.17, high - 0.8],
            [0.3, high - 0.4],
            [0.62, high - 0.12],
        ]
        .map(|[u, y]| f.p(u * side, y, 0.0));
        for w in line.windows(2) {
            beam(s, CREAM, w[0], w[1], [0.1, 0.16]);
        }
        slab(
            s,
            CREAM,
            f,
            if side > 0.0 { [0.12, 0.72] } else { [-0.72, -0.12] },
            [high - 0.12, high],
            [-0.055, 0.055],
        );
    }
}

pub fn draw(s: &mut Scene) {
    house(s);
    veranda(s);
    kiosk(s);
    // A basin of stone in the bed, with a smaller one over it.
    let y = map::ground(FOUNTAIN);
    lathe(
        s,
        C(0x8d8a80),
        [FOUNTAIN.x, FOUNTAIN.y],
        &[
            (y - 0.1, 0.3),
            (y + 0.3, 0.18),
            (y + 0.42, 0.55),
            (y + 0.5, 0.58),
            (y + 0.5, 0.48),
            (y + 0.44, 0.1),
            (y + 0.8, 0.08),
            (y + 0.86, 0.26),
            (y + 0.92, 0.27),
            (y + 0.9, 0.06),
            (y + 1.12, 0.05),
            (y + 1.2, 0.0),
        ],
        16,
        0.0,
    );
    for (p, r, high) in SHRUBS {
        graves::bush(
            s,
            p.into(),
            [r, high / 1.9],
            if high > 2.0 { Mat::DarkLeaf } else { Mat::FreshLeaf },
        );
    }
    let ac = conditioner();
    let y = map::ground(ac.at(0.0, 0.0));
    ac.cuboid(s, C(0x8b8f8c), [-0.42, 0.42], [y, y + 0.85], [-0.42, 0.42]);
    ac.cuboid(s, C(0x5d6260), [-0.44, 0.44], [y + 0.12, y + 0.72], [-0.44, 0.44]);
    drum(
        s,
        C(0x3b3f3e),
        [ac.at(0.0, 0.0).x, ac.at(0.0, 0.0).y],
        (y + 0.84, 0.34),
        (y + 0.88, 0.34),
        14,
        0.0,
    );
    // The black frame of a stand that the photo shows in the corner of the walls.
    let p = Vec2::new(-914.2, -512.0);
    let y = map::ground(p);
    let site = Site::new(p.x, p.y, 45.0);
    for (u, v) in [(-0.6, -0.6), (0.6, -0.6), (-0.6, 0.6), (0.6, 0.6)] {
        site.cuboid(s, NIGHT, [u - 0.04, u + 0.04], [y - 0.2, y + 0.9], [v - 0.04, v + 0.04]);
    }
    for r in [
        [-0.64, -0.64, 0.64, -0.56],
        [-0.64, 0.56, 0.64, 0.64],
        [-0.64, -0.56, -0.56, 0.56],
        [0.56, -0.56, 0.64, 0.56],
    ] {
        site.cuboid(s, NIGHT, [r[0], r[2]], [y + 0.88, y + 0.95], [r[1], r[3]]);
    }
}

fn house(s: &mut Scene) {
    let site = &*LODGE;
    let [a, front, b, back] = BODY;
    site.cuboid(s, WHITE, [a, b], [GROUND - 0.6, EAVES + 0.12], [front, back]);
    site.cuboid(
        s,
        WHITE,
        [a - 0.07, b + 0.07],
        [GROUND - 0.6, GROUND + 0.62],
        [front - 0.07, back + 0.07],
    );
    site.gable(
        s,
        [RED, CREAM, WHITE],
        [0.0, 0.0, 6.4, 8.55],
        true,
        [EAVES, RIDGE],
        0.35,
    );
    // Rows of tiles, the boards along the gables and a finial at each end of the ridge.
    for (side, u) in [(-1.0, 0.0), (1.0, 6.4)] {
        for i in 1..14 {
            let t = i as f32 / 14.0;
            let (u, y) = (u + (RIDGE_AT - u) * t, EAVES + (RIDGE - EAVES) * t);
            beam(
                s,
                DARK_RED,
                site.p3(u, y + 0.012, 0.0),
                site.p3(u, y + 0.012, 8.55),
                [0.045, 0.035],
            );
        }
        for v in [-0.03, 8.58] {
            beam(
                s,
                CREAM,
                site.p3(u - side * 0.02, EAVES - 0.1, v),
                site.p3(RIDGE_AT, RIDGE - 0.1, v),
                [0.09, 0.26],
            );
        }
        beam(
            s,
            CREAM,
            site.p3(u, EAVES - 0.06, 0.0),
            site.p3(u, EAVES - 0.06, 8.55),
            [0.12, 0.12],
        );
    }
    beam(
        s,
        DARK_RED,
        site.p3(RIDGE_AT, RIDGE + 0.03, -0.05),
        site.p3(RIDGE_AT, RIDGE + 0.03, 8.6),
        [0.14, 0.09],
    );
    for v in [0.0, 8.55] {
        let p = site.at(RIDGE_AT, v);
        lathe(
            s,
            RED,
            [p.x, p.y],
            &[
                (RIDGE, 0.13),
                (RIDGE + 0.12, 0.11),
                (RIDGE + 0.3, 0.05),
                (RIDGE + 0.36, 0.0),
            ],
            8,
            0.0,
        );
    }
    site.chimney(s, WHITE, [3.3, 3.1], [0.3, 0.52], [25.6, 28.1]);
    for (f, flip) in [(site.facing(front), 1.0), (site.behind(back), -1.0)] {
        let across = |u0: f32, u1: f32| if flip > 0.0 { [u0, u1] } else { [-u1, -u0] };
        teeth(s, f, across(a, b), GROUND + 0.66);
        teeth(s, f, across(a, b), 22.62);
        teeth(s, f, across(1.55, 4.85), 24.0);
        slab(s, WHITE, f, across(a, b), [22.18, 22.26], [-0.02, 0.05]);
        // The round louvre in its ring, and the wide window under an arch.
        let u = RIDGE_AT * flip;
        disc(s, WHITE, f, [u, 24.95], 0.6, 0.06);
        disc(s, GREEN, f, [u, 24.95], 0.47, 0.075);
        for i in 0..7 {
            let h = -0.36 + 0.12 * i as f32;
            let half = (0.45_f32 * 0.45 - h * h).sqrt();
            slab(
                s,
                C(0x2d5a4d),
                f,
                [u - half, u + half],
                [24.95 + h - 0.02, 24.95 + h + 0.02],
                [0.06, 0.1],
            );
        }
        let sill = GROUND + 0.98;
        band(
            s,
            WHITE,
            f,
            &circle(u, sill, 1.3, 0.0, PI, 18),
            &circle(u, sill, 1.52, 0.0, PI, 18),
            [-0.02, 0.07],
        );
        prism(s, NIGHT, f, &circle(u, sill, 1.3, 0.0, PI, 18), [-0.02, 0.02]);
        slab(s, WHITE, f, [u - 1.55, u + 1.55], [sill - 0.12, sill], [-0.02, 0.065]);
        slab(s, GREEN, f, [u - 0.07, u + 0.07], [sill, sill + 1.28], [0.01, 0.06]);
        slab(s, GREEN, f, [u - 1.28, u + 1.28], [sill, sill + 0.07], [0.01, 0.06]);
        band(
            s,
            GREEN,
            f,
            &circle(u, sill, 1.22, 0.0, PI, 18),
            &circle(u, sill, 1.3, 0.0, PI, 18),
            [0.01, 0.06],
        );
        for i in 1..6 {
            let d = 0.21 * i as f32;
            let half = (1.22_f32 * 1.22 - d * d).sqrt();
            slab(
                s,
                GREEN,
                f,
                [u - half, u + half],
                [sill + d - 0.012, sill + d + 0.012],
                [0.01, 0.04],
            );
            for side in [-1.0, 1.0] {
                slab(
                    s,
                    GREEN,
                    f,
                    [u + side * d - 0.012, u + side * d + 0.012],
                    [sill, sill + half],
                    [0.01, 0.038],
                );
            }
        }
    }
    teeth(s, site.left(a), [-back, -5.35], GROUND + 0.66);
    // The lean-to with its low roof.
    let [l, v0, r, v1] = LEAN;
    site.cuboid(s, WHITE, [l, r], [GROUND - 0.6, 22.2], [v0, v1]);
    prism(
        s,
        WHITE,
        site.facing(v0),
        &[[l, 22.15], [r, 22.15], [r, 22.95], [l, 22.4]],
        [v0 - v1, 0.0],
    );
    site.slope(
        s,
        [RED, CREAM],
        &[
            [-3.05, 22.42, v0 - 0.25],
            [0.36, 23.1, v0 - 0.25],
            [0.36, 23.1, v1 + 0.25],
            [-3.05, 22.42, v1 + 0.25],
        ],
    );
    let f = site.left(l);
    let v = -(v0 + v1) / 2.0;
    slab(
        s,
        WHITE,
        f,
        [v - 0.55, v + 0.55],
        [GROUND + 0.95, GROUND + 2.35],
        [-0.02, 0.04],
    );
    slab(
        s,
        NIGHT,
        f,
        [v - 0.45, v + 0.45],
        [GROUND + 1.05, GROUND + 2.25],
        [-0.01, 0.055],
    );
    slab(
        s,
        WHITE,
        f,
        [v - 0.45, v + 0.45],
        [GROUND + 1.63, GROUND + 1.67],
        [0.0, 0.07],
    );
}

fn veranda(s: &mut Scene) {
    let site = &*LODGE;
    // Its two doors: a white one that is not used, and the one to the office, with glass.
    let f = site.right(BODY[2]);
    slab(s, WHITE, f, [1.55, 2.6], [FLOOR, FLOOR + 2.2], [-0.02, 0.085]);
    slab(s, CREAM, f, [1.64, 2.51], [FLOOR + 0.02, FLOOR + 2.1], [0.0, 0.1]);
    for (i, u) in [1.72, 2.12].into_iter().enumerate() {
        for (a, b) in [(0.2, 0.75), (0.85, 1.45), (1.55, 1.98)] {
            slab(
                s,
                WHITE,
                f,
                [u, u + 0.3],
                [FLOOR + a, FLOOR + b],
                [0.0, 0.115 + 0.0002 * i as f32],
            );
        }
    }
    slab(s, WHITE, f, [4.0, 5.2], [FLOOR, FLOOR + 2.3], [-0.02, 0.085]);
    slab(s, C(0x4a3428), f, [4.1, 5.1], [FLOOR + 0.02, FLOOR + 2.2], [0.0, 0.1]);
    slab(s, NIGHT, f, [4.25, 4.95], [FLOOR + 0.95, FLOOR + 2.05], [0.0, 0.115]);
    // The low walls lean out at their foot, with a row of teeth and a board on top.
    for (i, [u0, v0, u1, v1]) in PARAPETS.into_iter().enumerate() {
        site.cuboid(s, WHITE, [u0, u1], [GROUND - 0.6, FLOOR + 0.93], [v0, v1]);
        site.cuboid(
            s,
            CREAM,
            [u0, u1 + 0.04],
            [FLOOR + 0.93, FLOOR + 1.0],
            [v0 - 0.04, v1 + if i == 0 { -0.0 } else { 0.04 }],
        );
    }
    teeth(s, site.facing(PARAPETS[0][1]), [BODY[2], 8.6], FLOOR + 0.42);
    teeth(s, site.right(8.6), [0.95, 4.22], FLOOR + 0.42);
    let ends = posts();
    for (k, &([u, v], low)) in ends.iter().enumerate() {
        let along = if k < 4 {
            (site.at(u, v) - site.at(PORCH[0], PORCH[1])).normalize().perp()
        } else if k == 6 {
            site.0.v
        } else {
            site.0.u
        };
        post(s, site.at(u, v), along, [low, 22.42]);
    }
    // Beams, the boards of the ceiling and the roof.
    for (a, b) in [([6.05, 1.12], [8.42, 1.12]), ([8.42, 1.0], [8.42, 4.2])] {
        beam(
            s,
            CREAM,
            site.p3(a[0], 22.51, a[1]),
            site.p3(b[0], 22.51, b[1]),
            [0.26, 0.2],
        );
    }
    site.level(
        s,
        CREAM,
        &[[6.05, 0.75], [8.85, 0.75], [8.85, 8.2], [6.05, 8.2]],
        22.6,
        false,
    );
    for corners in [
        vec![
            [6.0, 23.5, 1.7],
            [8.95, 22.66, 0.65],
            [8.95, 22.66, 8.35],
            [6.0, 23.5, 8.35],
        ],
        vec![[6.0, 23.5, 1.7], [6.0, 22.66, 0.65], [8.95, 22.66, 0.65]],
    ] {
        site.slope(s, [RED, CREAM], &corners);
    }
    for (a, b) in [([6.0, 0.63], [8.97, 0.63]), ([8.97, 0.63], [8.97, 3.3])] {
        beam(
            s,
            C(0x33302f),
            site.p3(a[0], 22.6, a[1]),
            site.p3(b[0], 22.6, b[1]),
            [0.1, 0.1],
        );
    }
    let c = site.at(PORCH[0], PORCH[1]);
    boards(s, c, PORCH_R - 0.05, 22.44);
    cone(s, c, PORCH_R, [22.72, 25.5]);
    for i in 0..24 {
        let ring = outdoors::round(c, 2.02, 24);
        let [a, b] = [ring[i], ring[(i + 1) % 24]].map(|[x, z]| vec3(x, 22.38, z));
        beam(s, CREAM, a, b, [0.2, 0.14]);
    }
}

fn kiosk(s: &mut Scene) {
    let y = kiosk_floor();
    for p in kiosk_posts() {
        post(s, p, (p - KIOSK).normalize().perp(), [y, y + 2.62]);
    }
    boards(s, KIOSK, KIOSK_R - 0.05, y + 2.64);
    cone(s, KIOSK, KIOSK_R, [y + 2.92, y + 5.5]);
    for i in 0..18 {
        let p = KIOSK + Vec2::from_angle(i as f32 / 18.0 * TAU) * 2.75;
        if p.x > KIOSK.x - 1.9 {
            graves::bush(s, p, [0.24, 0.22], Mat::FreshLeaf);
        }
    }
}
