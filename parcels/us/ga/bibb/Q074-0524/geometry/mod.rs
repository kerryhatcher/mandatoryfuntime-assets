//! 988 High St: the garden of the house at 996, with a wooden fence, lawns, and a paved yard behind.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/high-st-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{
        lot::{Edge, Lot},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0524"],
    address: "988 High St",
    evidence: &[
        Evidence {
            what: "Lawns, walks, bed, paved yard and where the fences stand",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Height of the fences, from their shadows and the lidar",
            known: Known::Seen,
            from: "The same photo and the lidar of 2018",
        },
        Evidence {
            what: "No building: the map had one here",
            known: Known::Measured,
            from: "The same photo, and level ground in the lidar",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-659.0, 555.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| LOT.draw(s),
    ground: |s, tile| LOT.lay(s, tile),
};

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Lawn,
            &[
                [-664.0, 535.9],
                [-655.0, 531.2],
                [-653.4, 546.0],
                [-653.4, 561.6],
                [-662.4, 561.6],
                [-662.4, 549.0],
                [-664.0, 544.2],
            ],
            true,
        ),
        (
            Mat::Mulch,
            &[
                [-656.2, 531.8],
                [-654.9, 531.0],
                [-653.7, 533.0],
                [-653.8, 536.2],
                [-655.0, 537.3],
                [-656.5, 535.4],
            ],
            false,
        ),
        (
            Mat::RedPaver,
            &[[-665.9, 536.7], [-664.0, 535.7], [-664.0, 544.2], [-665.9, 544.2]],
            true,
        ),
        (
            Mat::Concrete,
            &[[-663.7, 544.8], [-662.2, 544.8], [-662.2, 548.4], [-663.7, 548.4]],
            true,
        ),
        (
            Mat::Concrete,
            &[[-663.6, 551.5], [-662.4, 551.5], [-662.4, 561.7], [-663.6, 561.7]],
            true,
        ),
        (
            Mat::Concrete,
            &[[-664.0, 561.7], [-653.4, 561.7], [-653.4, 573.4], [-664.0, 573.4]],
            true,
        ),
        (
            Mat::Asphalt,
            &[[-662.9, 561.7], [-655.5, 561.7], [-655.5, 566.6], [-662.9, 566.6]],
            true,
        ),
    ],
    lines: &[],
    edges: &[
        Edge {
            mat: Mat::RedPaver,
            line: &[
                [-656.2, 531.6],
                [-656.4, 534.0],
                [-655.9, 537.0],
                [-655.1, 539.8],
                [-654.2, 543.0],
                [-653.4, 545.2],
            ],
            thick: 0.12,
            high: 0.12,
        },
        Edge {
            mat: Mat::Pine,
            line: &[[-662.4, 548.8], [-653.3, 549.0]],
            thick: 0.1,
            high: 1.7,
        },
        Edge {
            mat: Mat::Pine,
            line: &[[-653.3, 545.4], [-653.1, 573.2]],
            thick: 0.1,
            high: 1.8,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-655.3, 562.0], [-655.3, 566.7]],
            thick: 0.2,
            high: 0.3,
        },
    ],
    hedges: &[],
    shrubs: &[
        ([-655.0, 532.6], 0.6, Mat::DarkLeaf),
        ([-655.0, 534.0], 0.65, Mat::DarkLeaf),
        ([-655.0, 535.4], 0.6, Mat::DarkLeaf),
    ],
};
