//! The railroad overpass at Ocmulgee: a tunnel of brick of about 1873 under the tracks, through which the park's old road runs. Its arch
//! has the shape of a horseshoe, and walls of brick sweep down and outward on both sides. Walls of concrete above it hold the gravel.
//!
//! In its places `u` goes to the right along the west front and `v` goes in, to the east. Sources are in `docs/research/railroad-overpass.md`.

use std::sync::LazyLock;

use glam::{Vec2, Vec3, vec2};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C},
        *,
    },
};
use crate::{
    city::{
        world::{house::Site, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["S072-0172"],
    address: "Railroad overpass, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "The place, the heights of the road, the banks and the walls, and the barriers on the road",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025",
        },
        Evidence {
            what: "The arch with its rings, the wings with their cornice, the walls of concrete, the signs and the bench",
            known: Known::Seen,
            from: "Photos of 1979 in the National Register nomination, and photos of 2015, 2016 and 2021 on Wikimedia Commons",
        },
        Evidence {
            what: "The places of the signs and the bench, to about 3 m",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1937.7, -1873.4),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground: |s, tile| s.lay_path(tile, Mat::Asphalt, &ROAD, 5.5, 2),
};

/// The middle of the tunnel.
static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(1937.72, -1873.37, 108.13));
/// The faces of the brick at the west and the east.
const FACES: [f32; 2] = [-3.1, 3.5];
/// The road in the tunnel, at its middle.
const FLOOR: f32 = -9.38;
/// Half the width of the arch where it is widest, the height of its middle and the half width at the road.
const HALF: f32 = 1.68;
const SPRING: f32 = FLOOR + 1.36;
const FOOT: f32 = 1.55;
/// The top of the brick over the arch, and of the concrete.
const CROWN: f32 = -5.66;
const TOP: f32 = -4.3;
/// The deck that carries the gravel and the tracks.
pub const DECK: f32 = -4.15;
/// The gravel beside it.
const SHOULDER: f32 = DECK - 0.06;
/// The place where the level part of the top ends, and where the wings end, how far out they swing and how high they are there.
const FLAT: f32 = 2.5;
const WINGS: [[f32; 2]; 2] = [[-7.2, 7.5], [-7.4, 7.0]];
const SWEEP: f32 = 2.0;
const LAST: f32 = -7.45;
/// The ends of the concrete along the tracks.
const CONCRETE: [f32; 2] = [-13.6, 11.2];

/// The old road, between the two parts that the map has.
const ROAD: [Vec2; 6] = [
    vec2(1915.0, -1879.5),
    vec2(1929.0, -1876.4),
    vec2(1933.0, -1875.6),
    vec2(1937.4, -1873.6),
    vec2(1941.2, -1872.2),
    vec2(1946.0, -1870.2),
];
/// Barriers of concrete that keep cars out.
const BARRIERS: [[Vec2; 2]; 2] = [
    [vec2(1922.5, -1875.2), vec2(1923.0, -1877.7)],
    [vec2(1956.1, -1867.4), vec2(1958.1, -1870.5)],
];
/// The bench on the lawn beyond the east end, as `u` and `v`.
const BENCH: [f32; 2] = [2.0, 26.0];
/// The posts of the two signs: the board about the history, then the one beside the west front.
const POSTS: [Vec2; 3] = [vec2(1950.2, -1858.6), vec2(1951.3, -1858.0), vec2(1933.68, -1872.24)];

const BRICK: Ink = C(0x96523f);
const RING: Ink = C(0xa5684c);
const VAULT: Ink = C(0x7f4a3a);
const CAP: Ink = C(0x7a4334);
const CONCRETE_GREY: Ink = C(0xa3a298);
const GROOVE: Ink = C(0x7c7b73);
const IRON: Ink = C(0x4a4b4c);
const WOOD: Ink = C(0x5b3a2c);
const WHITE: Ink = C(0xe6e2d6);

fn from_line(p: Vec2) -> f32 {
    ROAD.windows(2)
        .map(|w| map::distance_to_line(p, w[0], w[1]))
        .fold(f32::MAX, f32::min)
}

/// The height of a point of the ground grid, which is `natural` away from here: the road goes on through the tunnel.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.distance(SITE.at(0.0, 0.0)) > 24.0 {
        return natural;
    }
    let middle = SITE.at(0.0, 0.0);
    let [u, v] = [vec2(1.0, 0.0), vec2(0.0, 1.0)].map(|way| (p - middle).dot(SITE.at(way.x, way.y) - middle));
    let road = FLOOR - 0.035 * v;
    let off = from_line(p);
    if off < 2.1 || u.abs() < 6.0 && v.abs() < 5.0 {
        // The grid of the ground is too wide for a bank beside the tunnel: the walls stand in for it.
        road
    } else if v.abs() < 4.6 && u.abs() > 8.7 && u.abs() < 19.0 {
        // The bank that carries the tracks, up to the deck.
        natural.max(DECK - 0.15)
    } else {
        natural
            .min(road + (off - 2.1) * 1.4 + 0.1)
            .max(if v.abs() < 9.0 { road } else { f32::MIN })
    }
}

/// A place on the arch: `t` from 0 at one foot to 1 at the other, grown by `out`.
fn arch(t: f32, out: f32) -> [f32; 2] {
    let below = 0.14;
    if t < below || t > 1.0 - below {
        let f = if t < below { t / below } else { (1.0 - t) / below };
        let u = FOOT + (HALF - FOOT) * f + out;
        [if t < 0.5 { -u } else { u }, FLOOR - 0.35 + (SPRING - FLOOR + 0.35) * f]
    } else {
        let a = std::f32::consts::PI * (t - below) / (1.0 - 2.0 * below);
        [-(HALF + out) * a.cos(), SPRING + (HALF + out) * a.sin()]
    }
}
const STEPS: usize = 26;

/// A wing of a face from its start to its end, `f` from 0 to 1: `u`, `v` and the top.
fn wing(face: usize, side: usize, f: f32) -> [f32; 3] {
    let end = WINGS[face][side];
    let start = FLAT * end.signum();
    let out = if face == 0 { -1.0 } else { 1.0 };
    [
        start + (end - start) * f,
        FACES[face] + out * SWEEP * f * f,
        CROWN + (LAST - CROWN) * f,
    ]
}

fn draw(s: &mut Scene) {
    let site = &*SITE;
    for (face, v) in FACES.into_iter().enumerate() {
        let out = if face == 0 { -1.0 } else { 1.0 };
        let far = site.p3(0.0, 0.0, v + out * 1e4).with_y(-7.0);
        let at = |[u, y]: [f32; 2], proud: f32| site.p3(u, y, v + out * proud);
        // The front over the arch and beside it, in strips up from the arch.
        for i in 0..STEPS {
            let [p, q] = [i, i + 1].map(|k| arch(k as f32 / STEPS as f32, 0.0));
            if (p[0] - q[0]).abs() > 0.001 {
                sheet3(
                    s,
                    BRICK,
                    &[at(p, 0.0), at(q, 0.0), at([q[0], CROWN], 0.0), at([p[0], CROWN], 0.0)],
                    far,
                );
            }
            // Four courses of headers round it.
            let [m, n] = [i, i + 1].map(|k| arch(k as f32 / STEPS as f32, 0.44));
            sheet3(
                s,
                if i % 2 == 0 { RING } else { C(0x9c6048) },
                &[at(p, 0.03), at(q, 0.03), at(n, 0.03), at(m, 0.03)],
                far,
            );
            // The vault.
            if face == 0 {
                let inner = |[u, y]: [f32; 2], v: f32| site.p3(u, y, v);
                sheet3(
                    s,
                    if i % 2 == 0 { VAULT } else { C(0x77453a) },
                    &[
                        inner(p, FACES[0] - 0.03),
                        inner(q, FACES[0] - 0.03),
                        inner(q, FACES[1] + 0.03),
                        inner(p, FACES[1] + 0.03),
                    ],
                    site.p3(0.0, SPRING, 0.0),
                );
            }
        }
        for side in [-1.0f32, 1.0] {
            // From the arch to where the wing starts, below the spring of the arch and above.
            let foot = FLOOR - 0.35;
            sheet3(
                s,
                BRICK,
                &[
                    at([side * FOOT, foot], 0.0),
                    at([side * FLAT, foot], 0.0),
                    at([side * FLAT, CROWN], 0.0),
                    at([side * HALF, CROWN], 0.0),
                    at([side * HALF, SPRING], 0.0),
                ],
                far,
            );
        }
        for side in 0..2 {
            const PARTS: usize = 8;
            for i in 0..PARTS {
                let [p, q] = [i, i + 1].map(|k| wing(face, side, k as f32 / PARTS as f32));
                let [a, b] = [p, q].map(|[u, y, top]| (site.p3(u, -11.0, y), site.p3(u, top, y)));
                sheet3(s, BRICK, &[a.0, b.0, b.1, a.1], far);
                let up = site.p3(p[0], 1e4, v);
                let back = site.p3(0.0, 0.0, -out * 0.5) - site.p3(0.0, 0.0, 0.0);
                sheet3(s, CAP, &[a.1, b.1, b.1 + back, a.1 + back], up);
                sheet3(
                    s,
                    BRICK,
                    &[a.0 + back, b.0 + back, b.1 + back, a.1 + back],
                    site.p3(0.0, -7.0, 0.0) - (far - site.p3(0.0, -7.0, 0.0)),
                );
            }
            let q = wing(face, side, 1.0);
            // The cornice of two courses that runs down the wing, and the end of the wall.
            for i in 0..PARTS {
                let [p, q] = [i, i + 1].map(|k| wing(face, side, k as f32 / PARTS as f32));
                let [p, q] = [p, q].map(|[u, v, top]| site.p3(u, top - 0.08, v + out * 0.03));
                beam(s, CAP, p, q, [0.16, 0.18]);
            }
            let end = |v: f32, y: f32| site.p3(q[0], y, v);
            sheet3(
                s,
                BRICK,
                &[
                    end(q[1], -11.0),
                    end(q[1] - out * 0.5, -11.0),
                    end(q[1] - out * 0.5, q[2]),
                    end(q[1], q[2]),
                ],
                site.p3(q[0] * 1e3, -7.0, q[1]),
            );
        }
        beam(
            s,
            CAP,
            site.p3(-FLAT, CROWN - 0.08, v + out * 0.03),
            site.p3(FLAT, CROWN - 0.08, v + out * 0.03),
            [0.18, 0.2],
        );
        // The white patch with the height.
        let f = if face == 0 {
            site.facing(v - 0.045)
        } else {
            site.behind(v + 0.045)
        };
        panel(
            s,
            WHITE,
            f,
            [-0.62, 0.62],
            [SPRING + HALF + 0.06, SPRING + HALF + 0.36],
            0.0,
        );
        s.letters(
            Mat::Charcoal,
            "HEADROOM 9 FT 9",
            f.p(0.0, SPRING + HALF + 0.155, 0.012),
            f.right,
            f.out,
            0.0125,
        );
        concrete(s, face, out);
    }
    let [a, b] = [FACES[0] + 0.3, FACES[1] - 0.3];
    site.level(
        s,
        C(0x6e675e),
        &[[CONCRETE[0], a], [CONCRETE[1], a], [CONCRETE[1], b], [CONCRETE[0], b]],
        SHOULDER,
        true,
    );
    // The ends of the bank under the deck.
    for (u, way) in [(CONCRETE[0], -1.0), (CONCRETE[1], 1.0)] {
        let p = |v: f32, y: f32| site.p3(u, y, v);
        sheet3(
            s,
            C(0x5a4a3c),
            &[
                p(FACES[0] + 0.32, -9.0),
                p(FACES[1] - 0.32, -9.0),
                p(FACES[1] - 0.32, SHOULDER),
                p(FACES[0] + 0.32, SHOULDER),
            ],
            site.p3(u + way * 1e3, -6.0, 0.0),
        );
    }
    for &[a, b] in &BARRIERS {
        let y = map::ground(a.midpoint(b));
        for (wide, low, high) in [(0.5, -0.2, 0.2), (0.3, 0.2, 0.5), (0.2, 0.5, 0.82)] {
            beam(
                s,
                CONCRETE_GREY,
                Vec3::new(a.x, y + (low + high) / 2.0, a.y),
                Vec3::new(b.x, y + (low + high) / 2.0, b.y),
                [wide, high - low],
            );
        }
    }
    signs(s);
}

/// The panels of concrete that hold the gravel of the tracks: long blocks in three courses, with plates of iron at the joints.
fn concrete(s: &mut Scene, face: usize, out: f32) {
    let site = &*SITE;
    let v = FACES[face] - out * 0.02;
    let (near, far) = (v.min(v - out * 0.3), v.max(v - out * 0.3));
    site.cuboid(s, CONCRETE_GREY, CONCRETE, [CROWN - 0.3, TOP], [near, far]);
    // It goes deeper beside the arch, where the brick is lower.
    for u in [[CONCRETE[0], -FLAT], [FLAT, CONCRETE[1]]] {
        site.cuboid(s, CONCRETE_GREY, u, [CROWN - 0.9, CROWN - 0.3], [near, far]);
    }
    let f = if face == 0 { site.facing(v) } else { site.behind(v) };
    let turn = |u: f32| if face == 0 { u } else { -u };
    let [a, b] = CONCRETE.map(turn);
    let (a, b) = (a.min(b), a.max(b));
    for y in [TOP - 0.42, TOP - 0.86, TOP - 1.28] {
        panel(s, GROOVE, f, [a, b], [y, y + 0.03], 0.012);
    }
    let count = ((b - a) / 2.5) as usize;
    for i in 0..count {
        let u = a + (b - a) * (i as f32 + 0.5) / count as f32;
        for (k, y) in [TOP - 0.52, TOP - 0.96].into_iter().enumerate() {
            for j in -1..=1 {
                let u = u + 0.2 * j as f32 - 0.12 * k as f32;
                slab(s, IRON, f, [u - 0.04, u + 0.04], [y, y + 0.17], [0.0, 0.025]);
            }
        }
        if i % 2 == 1 {
            let u = u + (b - a) / count as f32 / 2.0;
            panel(s, GROOVE, f, [u - 0.015, u + 0.015], [TOP - 0.86, TOP], 0.012);
        }
    }
}

/// The board about the history, the sign for walkers, and the bench.
fn signs(s: &mut Scene) {
    let site = &*SITE;
    let [a, b, c] = POSTS.map(|p| Vec3::new(p.x, map::ground(p), p.y));
    for p in [a, b] {
        beam(s, WOOD, p - Vec3::Y * 0.3, p + Vec3::Y * 1.0, [0.09, 0.09]);
    }
    let along = (b - a).with_y(0.0).normalize();
    let back = Vec3::Y.cross(along);
    let mid = a.midpoint(b).with_y(a.y.max(b.y) + 1.05);
    let board = |w: f32, d: f32, y: f32| {
        [
            mid - along * w - back * d + Vec3::Y * (y - d * 0.6),
            mid + along * w - back * d + Vec3::Y * (y - d * 0.6),
            mid + along * w + back * d + Vec3::Y * (y + d * 0.6),
            mid - along * w + back * d + Vec3::Y * (y + d * 0.6),
        ]
    };
    sheet3(s, WOOD, &board(0.68, 0.4, 0.0), mid + Vec3::Y * 1e4);
    sheet3(s, WOOD, &board(0.68, 0.4, -0.03), mid - Vec3::Y * 1e4);
    sheet3(s, C(0xcfc9b6), &board(0.6, 0.32, 0.015), mid + Vec3::Y * 1e4);
    beam(s, C(0x2f5a48), c - Vec3::Y * 0.3, c + Vec3::Y * 1.75, [0.06, 0.06]);
    let f = Face::new(c, site.facing(0.0).out);
    slab(s, C(0x9c3a26), f, [-0.42, 0.42], [1.35, 1.75], [0.035, 0.06]);
    s.letters(
        Mat::Trim,
        "PARK CLOSES 5 PM",
        f.p(0.0, 1.58, 0.07),
        f.right,
        f.out,
        0.0075,
    );
    s.letters(
        Mat::Trim,
        "WATCH FOR PEDESTRIANS",
        f.p(0.0, 1.45, 0.07),
        f.right,
        f.out,
        0.0062,
    );
    let p = site.at(BENCH[0], BENCH[1]);
    let y = map::ground(p);
    let place = |u: f32, up: f32, v: f32| site.p3(BENCH[0] + u, y + up, BENCH[1] + v);
    for v in [-0.18, 0.0, 0.18] {
        beam(
            s,
            C(0x7d6a50),
            place(-0.75, 0.45, v),
            place(0.75, 0.45, v),
            [0.15, 0.05],
        );
    }
    for up in [0.62, 0.8] {
        beam(
            s,
            C(0x7d6a50),
            place(-0.75, up, 0.27),
            place(0.75, up, 0.27),
            [0.05, 0.14],
        );
    }
    for u in [-0.6, 0.6] {
        beam(s, IRON, place(u, -0.1, -0.15), place(u, 0.43, -0.15), [0.06, 0.06]);
        beam(s, IRON, place(u, -0.1, 0.24), place(u, 0.88, 0.24), [0.06, 0.06]);
    }
}
