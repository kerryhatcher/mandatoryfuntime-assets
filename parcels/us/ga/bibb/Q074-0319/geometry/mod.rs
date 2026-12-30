//! 947 Washington Ave: trees and gravel, with a paved drive beside the church at 939.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/washington-ave-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{lot::Lot, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0319"],
    address: "947 Washington Ave",
    evidence: &[Evidence {
        what: "Drive, gravel and grass",
        known: Known::Seen,
        from: "County aerial photo of 2025. Trees and shadows hide the edges, so to about 1 m",
    }],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-598.0, 345.0),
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
            Mat::Lawn,
            &[[-594.3, 365.4], [-583.3, 360.0], [-603.2, 322.6], [-612.8, 327.6]],
            false,
        ),
        (
            Mat::Dirt,
            &[
                [-603.8, 343.6],
                [-600.2, 344.4],
                [-596.8, 346.2],
                [-594.4, 350.2],
                [-596.0, 353.6],
                [-599.4, 354.4],
                [-602.0, 349.6],
            ],
            true,
        ),
        (
            Mat::Asphalt,
            &[
                [-600.0, 335.6],
                [-598.0, 330.4],
                [-594.6, 330.6],
                [-595.4, 338.0],
                [-593.9, 343.0],
                [-591.6, 348.0],
                [-588.6, 353.0],
                [-586.9, 356.5],
                [-585.4, 360.7],
                [-589.4, 362.6],
                [-591.5, 355.4],
                [-594.6, 349.8],
                [-597.2, 344.4],
            ],
            true,
        ),
    ],
    lines: &[],
    edges: &[],
    hedges: &[],
    shrubs: &[],
};
