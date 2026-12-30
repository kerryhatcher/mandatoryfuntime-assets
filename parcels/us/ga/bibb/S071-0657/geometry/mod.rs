//! Fort Hawkins, 735 Woolfolk Street: the hill where the army had a fort from 1806. A blockhouse of 1938 stands in the place of the old
//! one in the southeast corner, with a basement of stone and two storeys of concrete that look like logs. Below it is a visitor
//! center of logs of 2014.
//!
//! The blockhouse is in the places of `BLOCK`, whose front has the door and looks northwest, and the visitor center in those of `CABIN`,
//! whose front looks southeast to Emery Highway. `u` goes to the right along a front and `v` inward. Heights are above the lab's
//! floor. Sources are in `docs/research/fort-hawkins.md`.

mod block;
mod cabin;
pub mod grounds;

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles, vec2, vec3};

use super::{
    ellamae_league_house::beam,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
};
use crate::{
    city::{
        world::{
            house::Site,
            kit::{Model, wound},
            outdoors::{self, up},
            parcel::*,
            runs::{Dice, Fill, Hole, Kind, Leaf, Run, Side},
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["S071-0657", "S071-0658", "S071-0068"],
    address: "Fort Hawkins, 735 Woolfolk Street",
    evidence: &[
        Evidence {
            what: "The plan and roof of the blockhouse and of the visitor center, the ground, the pool, the paths and the fences",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "All sides of the blockhouse and its three floors: the winding stair, the roof frame, the benches, the models and the exhibits",
            known: Known::Seen,
            from: "Photos of 2007 to 2019 on Wikimedia Commons, and those of a visitor's tour in March 2019",
        },
        Evidence {
            what: "The front of the visitor center, its walls of logs, its show cases and its two figures; the cannon, the markers, the signs, the palisade and the shed",
            known: Known::Seen,
            from: "Photos of 2018 and 2019",
        },
        Evidence {
            what: "How the visitor center is divided, its back, the two small sheds of after 2020, and where the exhibits stand",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    also: &[
        Vec2::new(549.5, -1854.8),
        Vec2::new(502.2, -1936.2),
        Vec2::new(575.0, -1878.8),
    ],
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(585.5, -1934.0),
    open_ground: false,

    cellars: || {
        vec![
            (wound(BLOCK.plan([-3.86, 0.01, 3.86, 8.3])), block::FLOORS[0]),
            (cabin::cut(), cabin::YARD),
            (grounds::pool(), grounds::POOL[1] - 0.05),
        ]
    },
    doors: || RUNS.iter().flat_map(Run::doors).collect(),

    tops: || {
        vec![
            (wound(BLOCK.plan([-5.4, -0.95, 5.4, 9.85])), 49.3),
            (wound(CABIN.plan([-10.4, 0.0, 10.4, 11.5])), 38.2),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        for run in RUNS.iter() {
            run.draw(s);
        }
        block::draw(s);
        cabin::draw(s);
        grounds::draw(s);
    },
    ground: grounds::paint,
};

pub use grounds::level;

static BLOCK: LazyLock<Site> = LazyLock::new(|| Site::new(580.76, -1935.37, 144.19));
static CABIN: LazyLock<Site> = LazyLock::new(|| Site::new(552.84, -1850.12, -35.5));

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    block::build(&mut m);
    cabin::build(&mut m);
    grounds::build(&mut m);
    for run in RUNS.iter() {
        run.build(&mut m);
    }
    m
});
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| block::runs().into_iter().chain(cabin::runs()).collect());

const WOOD: Ink = C(0x4a3527);
const PLANK: Ink = C(0xa87c4c);
const PINE: Ink = C(0xc89a5c);
const BLACK: Ink = C(0x1e1e20);
const WHITE: Ink = C(0xe9e6de);
const GREY: Ink = C(0xa5a49e);
const IRON: Ink = C(0x55575a);

/// The four sides of a rectangle, each from its left end to its right one as seen from outside: front, right, back and left.
fn sides(site: &Site, [u0, v0, u1, v1]: [f32; 4]) -> [[Vec2; 2]; 4] {
    let [a, b, c, d] = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| site.at(u, v));
    [[a, b], [b, c], [c, d], [d, a]]
}

/// Courses of logs on a face, which leave out the openings `[from, to, foot, top]`.
fn logs(
    s: &mut Scene,
    f: Face,
    [a, b]: [f32; 2],
    [low, high]: [f32; 2],
    (every, tall, proud): (f32, f32, f32),
    inks: &[Ink],
    holes: &[[f32; 4]],
) {
    let count = ((high - low) / every).round().max(1.0) as usize;
    for i in 0..count {
        let y = low + (high - low) * i as f32 / count as f32 + (every - tall) / 2.0;
        let mut at = a;
        let mut cuts: Vec<_> = holes
            .iter()
            .filter(|h| h[2] < y + tall && h[3] > y)
            .map(|h| [h[0], h[1]])
            .collect();
        cuts.sort_by(|p, q| p[0].total_cmp(&q[0]));
        for [p, q] in cuts.into_iter().chain([[b, b]]) {
            if p > at + 0.02 {
                slab(
                    s,
                    inks[(i * 7 + 3) % inks.len()],
                    f,
                    [at, p],
                    [y, y + tall],
                    [0.0, proud],
                );
            }
            at = q;
        }
    }
}

/// Pieces of wood between places `[u, y, v]`.
fn stick(s: &mut Scene, site: &Site, ink: Ink, a: [f32; 3], b: [f32; 3], size: [f32; 2]) {
    beam(s, ink, site.p3(a[0], a[1], a[2]), site.p3(b[0], b[1], b[2]), size);
}

/// Half of a log on four legs, to sit on.
fn log_bench(s: &mut Scene, at: Vec2, along: Vec2, y: f32, long: f32) {
    let (d, side) = (along.normalize() * long / 2.0, along.normalize().perp());
    let p = |t: f32, w: f32, h: f32| up2(at + d * t + side * w, y + h);
    beam(s, C(0x8a6a4a), p(-1.0, 0.0, 0.38), p(1.0, 0.0, 0.38), [0.3, 0.13]);
    beam(s, C(0x6f5138), p(-1.0, 0.0, 0.29), p(1.0, 0.0, 0.29), [0.2, 0.08]);
    for t in [-0.75, 0.75] {
        for w in [-1.0, 1.0] {
            beam(
                s,
                C(0x6f5138),
                p(t * 1.1, w * 0.19, 0.0),
                p(t, w * 0.08, 0.28),
                [0.06, 0.06],
            );
        }
    }
}

fn up2(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
