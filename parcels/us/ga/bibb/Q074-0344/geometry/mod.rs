//! 887 Washington Avenue: a car park on a bank above the corner of Spring Street, with trees on both sides.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/washington-ave-open-lots.md`.

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::{Ink::C, *};
use crate::city::{
    world::{
        lot::{Edge, Lot},
        outdoors::up,
        parcel::*,
        yard,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0344"],
    address: "887 Washington Ave",
    evidence: &[
        Evidence {
            what: "Paving, painted lines, kerbs and stops for wheels",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m. Lines that are worn away or in shade follow the spacing of the others",
        },
        Evidence {
            what: "At the street: bed of low juniper with a low edge of brick, and the kerb round it",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.5 m; its look from the owner's photos IMG_7492 and 7498 of 28 December 2026",
        },
        Evidence {
            what: "Green bench, street lamp with the sign of the bus stop, and two trees in the bed, one with red leaves",
            known: Known::Seen,
            from: "The same photos. Places worked out from the hydrant and the edge of the bed, to about 1 m",
        },
        Evidence {
            what: "The bank on both sides",
            known: Known::Measured,
            from: "The ground of the map, from lidar of 2018",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-487.0, 295.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        LOT.draw(s);
        bench(s);
        yard::acorn(s, LAMP);
    },
    ground: |s, tile| LOT.lay(s, tile),
};

/// The lamp also carries the sign of the bus stop, which is in `data/street-devices.txt`.
const LAMP: Vec2 = Vec2::new(-497.6, 318.8);
/// The bench, and the way that who sits on it looks.
const BENCH: Vec2 = Vec2::new(-495.6, 317.5);
const BENCH_FACES: Vec2 = Vec2::new(0.42, 0.91);

/// Two seats of green sheet on one post, with a hoop between them.
fn bench(s: &mut Scene) {
    let green = C(0x1f7a4a);
    let along = Vec3::new(BENCH_FACES.y, 0.0, -BENCH_FACES.x);
    block(s, green, up(BENCH, 0.2), along, Vec3::new(0.12, 0.44, 0.1));
    block(s, green, up(BENCH, 0.01), along, Vec3::new(0.3, 0.02, 0.24));
    for side in [-1.0, 1.0] {
        block(
            s,
            green,
            up(BENCH, 0.45) + along * side * 0.52,
            along,
            Vec3::new(0.84, 0.035, 0.42),
        );
        block(
            s,
            green,
            up(BENCH, 0.36) + along * side * 0.32,
            along,
            Vec3::new(0.55, 0.13, 0.03),
        );
        block(
            s,
            green,
            up(BENCH, 0.56) + along * side * 0.08,
            along,
            Vec3::new(0.025, 0.2, 0.025),
        );
    }
    block(s, green, up(BENCH, 0.665), along, Vec3::new(0.185, 0.025, 0.025));
}

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Mulch,
            &[
                [-500.5, 313.4],
                [-496.0, 311.6],
                [-493.0, 312.9],
                [-491.3, 313.6],
                [-492.5, 315.1],
                [-495.6, 316.8],
                [-497.2, 317.7],
                [-499.6, 318.2],
                [-500.4, 317.0],
            ],
            false,
        ),
        (
            Mat::Asphalt,
            &[
                [-495.9, 279.05],
                [-477.4, 279.3],
                [-477.3, 288.0],
                [-478.3, 291.0],
                [-478.0, 304.0],
                [-478.9, 307.0],
                [-480.6, 310.8],
                [-482.6, 313.2],
                [-489.7, 316.0],
                [-489.5, 314.7],
                [-490.3, 313.3],
                [-492.0, 312.2],
                [-494.4, 311.2],
                [-495.2, 308.0],
            ],
            true,
        ),
    ],
    lines: &[
        [[-495.0, 281.65], [-490.0, 281.65]],
        [[-482.7, 281.65], [-478.6, 281.65]],
        [[-495.0, 284.4], [-490.0, 284.4]],
        [[-482.7, 284.4], [-478.6, 284.4]],
        [[-495.0, 287.15], [-490.0, 287.15]],
        [[-482.7, 287.15], [-478.6, 287.15]],
        [[-495.0, 289.9], [-490.0, 289.9]],
        [[-495.0, 292.65], [-490.0, 292.65]],
        [[-495.0, 295.4], [-490.0, 295.4]],
        [[-495.0, 298.15], [-490.0, 298.15]],
        [[-482.7, 298.15], [-478.6, 298.15]],
        [[-495.0, 300.9], [-490.0, 300.9]],
        [[-482.7, 300.9], [-478.6, 300.9]],
        [[-495.0, 303.65], [-490.0, 303.65]],
        [[-482.7, 303.65], [-478.6, 303.65]],
    ],
    edges: &[
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 279.25], [-495.55, 281.35]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 282.0], [-495.55, 284.1]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 284.75], [-495.55, 286.85]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 287.5], [-495.55, 289.6]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 290.25], [-495.55, 292.35]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 293.0], [-495.55, 295.1]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 295.75], [-495.55, 297.85]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 298.5], [-495.55, 300.6]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 301.25], [-495.55, 303.35]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.55, 304.0], [-495.55, 306.1]],
            thick: 0.18,
            high: 0.13,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-495.9, 278.95], [-477.2, 279.2]],
            thick: 0.2,
            high: 0.18,
        },
        Edge {
            mat: Mat::RedBrick,
            line: &[[-492.5, 315.1], [-495.6, 316.8], [-497.2, 317.7], [-499.2, 318.2]],
            thick: 0.22,
            high: 0.32,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[
                [-495.2, 310.9],
                [-492.0, 312.0],
                [-490.2, 313.2],
                [-489.4, 314.8],
                [-490.2, 316.2],
            ],
            thick: 0.16,
            high: 0.14,
        },
    ],
    hedges: &[],
    shrubs: &[
        ([-492.6, 314.2], 0.4, Mat::DarkLeaf),
        ([-493.5, 314.9], 0.42, Mat::DarkLeaf),
        ([-494.5, 315.4], 0.4, Mat::DarkLeaf),
        ([-495.4, 315.9], 0.44, Mat::DarkLeaf),
        ([-496.4, 316.5], 0.42, Mat::DarkLeaf),
        ([-497.4, 316.9], 0.44, Mat::DarkLeaf),
        ([-498.5, 317.2], 0.42, Mat::DarkLeaf),
        ([-499.5, 317.3], 0.4, Mat::DarkLeaf),
        ([-493.6, 313.6], 0.4, Mat::DarkLeaf),
        ([-494.8, 314.3], 0.42, Mat::DarkLeaf),
    ],
};
