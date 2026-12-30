//! 1083 Washington Avenue: a small plastered building with a flat roof and tall dark shutters, behind a court of concrete.
//!
//! Its own axes have `u` to the east along the front, from its western corner, and `v` in from there to the north. Heights
//! are above the lab's floor, 103.0 m above sea level. Nothing shows its inside, so it stays shut. Sources are in
//! `docs/research/washington-ave-901-1044-1083.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::wall_lantern,
            house::Site,
            lot::{Edge, Lot},
            outdoors,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0258"],
    address: "1083 Washington Ave",
    evidence: &[
        Evidence {
            what: "Outline, height, flat roof, the low roof at the back and the air conditioner",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018, to about 0.3 m",
        },
        Evidence {
            what: "Court, beds and their kerbs",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front: plaster, double door, metal hood, lanterns, shutters, louvres, two planters",
            known: Known::Seen,
            from: "Photo of the county's blight survey of 2017, and Google Street View, June 2023",
        },
        Evidence {
            what: "Painted bench in the western bed",
            known: Known::Seen,
            from: "Google Street View, June 2023. Its shape is simplified",
        },
        Evidence {
            what: "Sides and back, which are plain here",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-775.0, 409.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, DEEP]), 37.9), (SITE.plan(BACK), 31.4)],

    contents: |s| {
        LOT.draw(s);
        draw(s);
    },
    ground: |s, tile| LOT.lay(s, tile),
};

const PLASTER: Ink = C(0xcdc2b7);
const COPING: Ink = C(0x4b4641);
const WHITE: Ink = C(0xe9e8e3);
const SHUTTER: Ink = C(0x4a4a4c);
const SLAT: Ink = C(0x39393b);
const HOOD: Ink = C(0x4d463f);
const GLASS: Ink = M(Mat::Glass);

const FOOT: f32 = 26.4;
const COURT: f32 = 31.15;
const ROOF: f32 = 35.85;
const TOP: f32 = 36.2;
const WIDE: f32 = 13.3;
const DEEP: f32 = 9.4;
/// The low part at the back.
const BACK: [f32; 4] = [1.0, DEEP, 13.0, 11.9];
const DOOR: f32 = 6.7;
/// The middle of each window with shutters, and half its width.
const WINDOWS: [f32; 2] = [2.75, 10.65];
const HALF: f32 = 1.2;
const SILL: f32 = COURT + 0.85;
const HEAD: f32 = COURT + 3.0;
const PLANTERS: [[f32; 2]; 2] = [[4.95, -0.95], [8.45, -0.95]];
const BENCH: [f32; 2] = [-778.3, 421.6];

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-780.5, 415.7, -15.1));

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Mulch,
            &[
                [-780.8, 416.2],
                [-777.0, 415.2],
                [-775.4, 420.8],
                [-775.8, 423.0],
                [-780.6, 423.2],
            ],
            false,
        ),
        (
            Mat::Mulch,
            &[
                [-770.2, 413.1],
                [-767.4, 412.4],
                [-759.6, 417.6],
                [-760.5, 418.3],
                [-767.7, 414.4],
            ],
            false,
        ),
        (
            Mat::Concrete,
            &[
                [-777.2, 415.0],
                [-770.4, 413.1],
                [-767.7, 414.3],
                [-760.5, 418.3],
                [-763.9, 421.9],
                [-763.9, 423.7],
                [-773.7, 424.5],
                [-775.8, 423.0],
                [-775.4, 420.8],
            ],
            true,
        ),
    ],
    lines: &[],
    edges: &[
        Edge {
            mat: Mat::Concrete,
            line: &[[-776.7, 415.1], [-775.4, 420.8], [-775.8, 423.0]],
            thick: 0.16,
            high: 0.15,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-770.2, 413.3], [-767.7, 414.3], [-760.5, 418.3]],
            thick: 0.16,
            high: 0.15,
        },
    ],
    hedges: &[],
    shrubs: &[
        ([-779.4, 416.4], 0.4, Mat::DarkLeaf),
        ([-778.2, 416.2], 0.42, Mat::DarkLeaf),
        ([-777.2, 420.4], 0.55, Mat::DarkLeaf),
        ([-778.6, 419.3], 0.6, Mat::DarkLeaf),
        ([-771.0, 413.7], 0.4, Mat::DarkLeaf),
        ([-769.4, 413.2], 0.42, Mat::DarkLeaf),
    ],
};

/// A louvre in a white frame.
fn louvre(s: &mut Scene, f: Face, u: f32, [low, high]: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - HALF - 0.08, u + HALF + 0.08],
        [low - 0.08, high + 0.08],
        [0.0, 0.05],
    );
    for (a, b) in [(u - HALF, u - 0.04), (u + 0.04, u + HALF)] {
        slab(s, C(0x9c9b96), f, [a, b], [low, high], [0.0, 0.056]);
        for i in 0..7 {
            let y = low + 0.03 + (high - low - 0.06) * i as f32 / 7.0;
            slab(s, WHITE, f, [a, b], [y, y + 0.06], [0.05, 0.07]);
        }
    }
}

/// A pair of shutters hung from the head of a window, their feet pushed out.
fn shutters(s: &mut Scene, f: Face, u: f32) {
    slab(
        s,
        WHITE,
        f,
        [u - HALF - 0.08, u + HALF + 0.08],
        [SILL - 0.08, HEAD + 0.08],
        [0.0, 0.04],
    );
    slab(s, GLASS, f, [u - HALF, u + HALF], [SILL, HEAD], [0.0, 0.046]);
    let out = |y: f32| 0.08 + 0.34 * (HEAD - y) / (HEAD - SILL);
    for (a, b) in [(u - HALF, u - 0.02), (u + 0.02, u + HALF)] {
        for (d, toward) in [(0.0, 40.0), (-0.03, -40.0)] {
            let corners = [
                f.p(a, HEAD, out(HEAD) + d),
                f.p(b, HEAD, out(HEAD) + d),
                f.p(b, SILL, out(SILL) + d),
                f.p(a, SILL, out(SILL) + d),
            ];
            sheet3(s, SHUTTER, &corners, corners[0] + f.out * toward);
        }
        let count = 22;
        for i in 1..count {
            let y = SILL + (HEAD - SILL) * i as f32 / count as f32;
            if i != count / 2 {
                slab(
                    s,
                    SLAT,
                    f,
                    [a + 0.09, b - 0.09],
                    [y - 0.02, y + 0.012],
                    [out(y) - 0.01, out(y) + 0.012],
                );
            }
        }
    }
}

fn draw(s: &mut Scene) {
    let site = &*SITE;
    let front = site.facing(0.0);
    let y = [FOOT, TOP];
    for (f, u) in [
        (front, [0.0, WIDE]),
        (site.right(WIDE), [0.0, DEEP]),
        (site.left(0.0), [-DEEP, 0.0]),
        (site.behind(DEEP), [-WIDE, 0.0]),
    ] {
        slab(s, PLASTER, f, u, y, [-0.25, 0.0]);
        slab(
            s,
            COPING,
            f,
            [u[0] - 0.03, u[1] + 0.03],
            [TOP, TOP + 0.06],
            [-0.28, 0.03],
        );
    }
    let [u0, v0, u1, v1] = [0.24, 0.24, WIDE - 0.24, DEEP - 0.24];
    site.level(s, C(0x9b9993), &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], ROOF, true);
    // The paler roof over the western half, and the low red-brown one at the back.
    site.cuboid(
        s,
        C(0xb9b7b0),
        [0.26, 5.6],
        [ROOF - 0.02, ROOF + 0.07],
        [3.4, DEEP - 0.26],
    );
    let [a, b, c, d] = BACK;
    site.cuboid(s, PLASTER, [a, c], [FOOT, 31.2], [b, d]);
    site.cuboid(s, C(0x7d4f3c), [a - 0.15, c + 0.15], [31.2, 31.3], [b, d + 0.2]);
    // The air conditioner.
    site.cuboid(s, C(0x8e8f8c), [6.2, 7.2], [ROOF - 0.02, 37.8], [4.2, 5.2]);
    site.cuboid(s, SLAT, [6.3, 7.1], [37.8, 37.83], [4.3, 5.1]);
    for i in 0..8 {
        let y = ROOF + 0.35 + 0.18 * i as f32;
        site.cuboid(s, SLAT, [6.19, 7.21], [y, y + 0.05], [4.19, 5.21]);
    }
    for u in WINDOWS {
        shutters(s, front, u);
        louvre(s, front, u, [COURT + 3.5, COURT + 4.25]);
    }
    // The double door with twelve panes in each leaf, the light with the number, and the hood.
    let sill = map::ground(site.at(DOOR, -0.4)).min(COURT);
    slab(
        s,
        WHITE,
        front,
        [DOOR - 1.05, DOOR + 1.05],
        [sill, COURT + 3.0],
        [0.0, 0.03],
    );
    slab(
        s,
        C(0x20242a),
        front,
        [DOOR - 0.88, DOOR + 0.88],
        [COURT + 2.5, COURT + 2.9],
        [0.0, 0.037],
    );
    for way in [-1.0, 1.0] {
        let u = DOOR + way * 0.45;
        slab(
            s,
            WHITE,
            front,
            [u - 0.43, u + 0.43],
            [COURT + 0.02, COURT + 2.36],
            [0.0, 0.045],
        );
        for i in 0..3 {
            for k in 0..4 {
                let (at, y) = (u + (i as f32 - 1.0) * 0.22, COURT + 0.42 + 0.46 * k as f32);
                slab(s, GLASS, front, [at - 0.095, at + 0.095], [y, y + 0.41], [0.0, 0.052]);
            }
        }
        slab(
            s,
            M(Mat::Metal),
            front,
            [DOOR + way * 0.07 - 0.02, DOOR + way * 0.07 + 0.02],
            [COURT + 0.98, COURT + 1.12],
            [0.0, 0.075],
        );
        wall_lantern(s, front, DOOR + way * 1.42, COURT + 2.35);
        slab(
            s,
            C(0x2a2c2e),
            front,
            [DOOR + way * 1.42 - 0.12, DOOR + way * 1.42 + 0.12],
            [COURT + 1.35, COURT + 1.55],
            [0.0, 0.03],
        );
    }
    crate::city::world::facade::cloth(
        s,
        HOOD,
        front,
        [DOOR - 1.8, DOOR + 1.8],
        [COURT + 4.0, COURT + 3.2, COURT + 3.1],
        0.75,
    );
    for i in 0..13 {
        let u = DOOR - 1.77 + 0.295 * i as f32;
        let (top, foot) = (front.p(u, COURT + 4.02, 0.01), front.p(u, COURT + 3.22, 0.752));
        let along = (foot - top).normalize();
        ink(s, C(0x3a342f), |b| {
            b.tilted_block(
                (top + foot) / 2.0,
                along,
                front.right.cross(along).normalize(),
                glam::Vec3::new(top.distance(foot), 0.03, 0.03),
            )
        });
    }
    for [u, v] in PLANTERS {
        let low = map::ground(site.at(u, v));
        site.cuboid(
            s,
            C(0xa9a69e),
            [u - 0.25, u + 0.25],
            [low - 0.1, low + 0.42],
            [v - 0.25, v + 0.25],
        );
        outdoors::shrub(s, site.at(u, v), 0.24, Mat::FreshLeaf);
        let p = site.p3(u, low + 0.62, v);
        s.mat(Mat::Rose).tuft(p, glam::Vec3::new(0.24, 0.2, 0.24));
    }
    bench(s);
}

/// A seat before a back like two wings, one pink and one blue.
fn bench(s: &mut Scene) {
    let at = Vec2::from(BENCH);
    let low = map::ground(at);
    let f = Face::new(glam::Vec3::new(at.x, low, at.y - 0.2), glam::Vec3::Z);
    let wing = |way: f32| {
        [
            [0.02, 0.25],
            [0.5, 0.35],
            [0.68, 0.7],
            [0.7, 1.25],
            [0.42, 1.2],
            [0.02, 0.75],
        ]
        .map(|[u, v]| [u * way, v])
    };
    prism(s, C(0xc4577c), f, &wing(-1.0), [-0.05, 0.05]);
    prism(s, C(0x4f79b8), f, &wing(1.0), [-0.05, 0.05]);
    slab(s, C(0x4f79b8), f, [-0.62, 0.62], [0.4, 0.47], [0.05, 0.5]);
    for u in [-0.55, 0.49] {
        slab(s, C(0x33383f), f, [u, u + 0.06], [-0.1, 0.4], [0.05, 0.46]);
    }
}
