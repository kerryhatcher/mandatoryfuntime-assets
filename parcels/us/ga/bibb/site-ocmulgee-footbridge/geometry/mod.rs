//! The footbridge over the railway in Ocmulgee Mounds: an arched truss of rusted steel over the tracks, with a way of planks up to
//! it from each side. The trail from the visitor center to the temple mounds goes over it.
//!
//! Heights are above the lab's floor. Sources are in `docs/research/ocmulgee-mounds.md`.

use glam::{Vec2, Vec3, Vec3Swizzles, vec2, vec3};
use std::sync::LazyLock;

use super::{
    ellamae_league_house::beam,
    ocmulgee_visitor_center::board,
    st_joseph_church::shapes::Ink::{self, C},
};
use crate::{
    city::{
        world::{kit::Model, outdoors, parcel::*},
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "Footbridge over the railroad, Ocmulgee Mounds National Historical Park",
    evidence: &[
        Evidence {
            what: "Where the bridge is, the height of its deck, its rails and its trusses, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county's aerial photo of 2025",
        },
        Evidence {
            what: "The arched trusses of rusted steel, the mesh, the wooden rails, the planks and the cages over the tracks",
            known: Known::Seen,
            from: "Two photos named \"bridge over railroad\" on Wikimedia Commons",
        },
        Evidence {
            what: "The posts under it, and that the photos show this bridge",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(1448.0, -1333.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        MODEL.draw(s);
        draw(s);
        outdoors::bench(s, SEAT, SEAT_OUT, Mat::Pine);
        board(s, BOARD, vec2(0.6, -0.8));
    },
    ground: |s, tile| {
        s.lay_path(
            tile,
            Mat::Concrete,
            &[
                A + (A - B).normalize() * 0.2,
                vec2(1480.0, -1294.5),
                vec2(1487.0, -1289.2),
            ],
            2.4,
            3,
        );
        s.lay_path(tile, Mat::Mulch, &[B, vec2(1419.3, -1371.9)], 2.2, 3);
    },
};

/// The two ends of the deck's middle.
const A: Vec2 = Vec2::new(1474.5, -1301.5);
const B: Vec2 = Vec2::new(1418.85, -1367.7);
const BOARD: Vec2 = Vec2::new(1474.0, -1293.0);
const SEAT: Vec2 = Vec2::new(1468.6, -1287.1);
const SEAT_OUT: Vec2 = Vec2::new(0.5, -0.87);
/// The deck by the distance from `A`, and how high the top of the sides is over it.
const DECK: [[f32; 3]; 16] = [
    [0.0, 2.72, 1.28],
    [5.0, 2.95, 1.28],
    [10.0, 3.2, 1.28],
    [20.0, 3.7, 1.28],
    [26.0, 4.05, 1.3],
    [30.0, 4.48, 1.75],
    [34.0, 4.78, 2.0],
    [38.0, 5.0, 2.16],
    [44.0, 5.14, 2.34],
    [50.0, 5.05, 2.34],
    [54.0, 4.9, 2.2],
    [58.0, 4.68, 1.95],
    [62.0, 4.32, 1.6],
    [66.0, 3.94, 1.3],
    [74.0, 3.8, 1.28],
    [86.5, 3.72, 1.28],
];
const TRUSS: [f32; 2] = [26.0, 66.0];
/// Half the width between the sides.
const HALF: f32 = 1.32;
const RUST: Ink = C(0x63382a);
const WOOD: Ink = C(0x8d8272);

fn at(t: f32) -> [f32; 2] {
    let i = DECK.iter().rposition(|d| d[0] <= t).unwrap_or(0).min(DECK.len() - 2);
    let (a, b) = (DECK[i], DECK[i + 1]);
    let k = ((t - a[0]) / (b[0] - a[0])).clamp(0.0, 1.0);
    [a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}
/// A place on the bridge: along it, to a side, and over the deck there.
fn place(t: f32, side: f32, y: f32) -> Vec3 {
    let along = (B - A).normalize();
    let p = A + along * t + along.perp() * side;
    vec3(p.x, at(t)[0] + y, p.y)
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for d in DECK.windows(2) {
        let (p, q) = (place(d[0][0], 0.0, 0.0), place(d[1][0], 0.0, 0.0));
        m.ramp(p.xz(), q.xz(), 2.0 * HALF + 0.1, p.y, q.y, 0.12, Mat::Pine, Mat::Bark);
    }
    m
});

fn steps(from: f32, to: f32, long: f32) -> Vec<[f32; 2]> {
    let n = ((to - from) / long).round().max(1.0);
    (0..n as usize)
        .map(|i| [i as f32, i as f32 + 1.0].map(|k| from + (to - from) * k / n))
        .collect()
}

/// The tops of the posts under the ways up, and of the piers under the ends of the truss.
fn posts() -> Vec<Vec3> {
    [6.0, 12.0, 19.0, 26.0, 66.0, 73.0, 78.5]
        .iter()
        .flat_map(|t| [-1.0f32, 1.0].map(|side| place(*t, side * (HALF - 0.12), -0.12)))
        .collect()
}

fn draw(s: &mut Scene) {
    for post in posts() {
        let y = map::ground(post.xz());
        beam(s, WOOD, vec3(post.x, y - 0.3, post.z), post, [0.26, 0.26]);
    }
    for t in [26.0, 66.0] {
        beam(s, C(0xa7a39a), place(t, -1.6, -0.32), place(t, 1.6, -0.32), [0.5, 0.36]);
    }
    // The end walls that hold the ground.
    beam(
        s,
        C(0x97938a),
        place(85.6, 0.0, -2.0),
        place(85.6, 0.0, -0.13),
        [0.5, 2.7],
    );
    beam(
        s,
        C(0x97938a),
        place(1.4, 0.0, -1.6),
        place(1.4, 0.0, -0.13),
        [0.5, 2.7],
    );
    // The gaps between the planks.
    let mut t = 0.3;
    while t < 86.3 {
        beam(
            s,
            C(0x5d5548),
            place(t, -HALF, 0.008),
            place(t, HALF, 0.008),
            [0.012, 0.008],
        );
        t += 0.6;
    }
    for side in [-1.0f32, 1.0] {
        for [t, u] in steps(0.0, 86.5, 2.0) {
            let steel = t > TRUSS[0] - 0.5 && u < TRUSS[1] + 0.5;
            let top = |t: f32| at(t)[1];
            let o = side * (HALF + 0.08);
            let (ink, size) = if steel {
                (RUST, [0.12, 0.14])
            } else {
                (WOOD, [0.16, 0.06])
            };
            beam(s, ink, place(t, o, top(t) - 0.05), place(u, o, top(u) - 0.05), size);
            beam(
                s,
                if steel { RUST } else { WOOD },
                place(t, o, -0.1),
                place(u, o, -0.1),
                [0.1, 0.24],
            );
            beam(
                s,
                if steel { RUST } else { WOOD },
                place(t, o, -0.2),
                place(t, o, top(t) - 0.08),
                if steel { [0.09, 0.09] } else { [0.12, 0.12] },
            );
            if steel {
                let (p, q) = if ((t / 2.0) as usize).is_multiple_of(2) {
                    (place(t, o, 0.0), place(u, o, top(u) - 0.1))
                } else {
                    (place(t, o, top(t) - 0.1), place(u, o, 0.0))
                };
                beam(s, RUST, p, q, [0.07, 0.07]);
            }
            for y in [0.42, 0.86] {
                beam(
                    s,
                    WOOD,
                    place(t, side * (HALF - 0.01), y),
                    place(u, side * (HALF - 0.01), y),
                    [0.04, 0.15],
                );
            }
            // The mesh.
            let n = 8;
            for k in 0..n {
                let x = |k: usize| t + (u - t) * k as f32 / n as f32;
                beam(
                    s,
                    C(0x777a78),
                    place(x(k), o, 0.02),
                    place(x(k + 1), o, top(x(k + 1)) - 0.1),
                    [0.008, 0.008],
                );
                beam(
                    s,
                    C(0x777a78),
                    place(x(k + 1), o, 0.02),
                    place(x(k), o, top(x(k)) - 0.1),
                    [0.008, 0.008],
                );
            }
        }
        beam(
            s,
            WOOD,
            place(86.45, side * (HALF + 0.08), -0.2),
            place(86.45, side * (HALF + 0.08), at(86.45)[1] - 0.08),
            [0.12, 0.12],
        );
        // The cage that bends in over the tracks.
        let rib = |t: f32, k: usize| {
            let a = k as f32 / 4.0 * 1.25;
            place(
                t,
                side * (HALF + 0.08 - 0.75 * (1.0 - a.cos())),
                at(t)[1] + 0.75 * a.sin(),
            )
        };
        for [t, u] in steps(39.0, 53.0, 1.4) {
            for k in 0..4 {
                beam(s, RUST, rib(t, k), rib(t, k + 1), [0.05, 0.05]);
                beam(s, RUST, rib(t, k + 1), rib(u, k + 1), [0.03, 0.03]);
                beam(s, C(0x777a78), rib(t, k), rib(u, k + 1), [0.01, 0.01]);
                beam(s, C(0x777a78), rib(t, k + 1), rib(u, k), [0.01, 0.01]);
            }
        }
        for k in 0..4 {
            beam(s, RUST, rib(53.0, k), rib(53.0, k + 1), [0.05, 0.05]);
        }
    }
}
