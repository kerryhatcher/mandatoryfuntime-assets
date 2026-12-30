//! 987 Washington Avenue: a paved lot that slopes down from the street, with a low kerb along its middle.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/washington-ave-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{
        lot::{Edge, Lot},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0316"],
    address: "987 Washington Ave",
    evidence: &[
        Evidence {
            what: "Paving, kerbs and the strip of grass on the eastern side",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Slope",
            known: Known::Measured,
            from: "The ground of the map, from lidar of 2018: nearly 4 m between the back and the street",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-645.0, 370.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| LOT.draw(s),
    ground: |s, tile| LOT.lay(s, tile),
};

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Asphalt,
            &[
                [-662.8, 352.6],
                [-655.0, 349.5],
                [-650.0, 347.0],
                [-646.5, 344.6],
                [-642.4, 345.2],
                [-641.6, 347.7],
                [-637.1, 356.7],
                [-631.6, 367.0],
                [-627.2, 376.0],
                [-624.6, 381.4],
                [-639.0, 388.0],
                [-646.4, 391.2],
                [-648.2, 388.0],
                [-653.4, 373.2],
                [-655.8, 367.5],
                [-660.2, 360.4],
            ],
            true,
        ),
        (
            Mat::Lawn,
            &[
                [-641.5, 347.5],
                [-639.3, 347.3],
                [-634.4, 356.6],
                [-629.3, 366.6],
                [-625.2, 375.4],
                [-627.0, 376.1],
                [-631.4, 367.0],
                [-636.9, 356.7],
            ],
            false,
        ),
    ],
    lines: &[],
    edges: &[
        Edge {
            mat: Mat::Concrete,
            line: &[[-655.4, 355.5], [-650.2, 366.0], [-645.2, 376.6], [-640.0, 386.2]],
            thick: 0.25,
            high: 0.14,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[
                [-641.6, 347.6],
                [-637.0, 356.7],
                [-631.5, 367.0],
                [-627.1, 376.1],
                [-624.5, 381.4],
            ],
            thick: 0.18,
            high: 0.15,
        },
    ],
    hedges: &[],
    shrubs: &[],
};
