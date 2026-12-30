//! 859 Washington Avenue: an open lot with grass and bare earth between two houses.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/washington-ave-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{lot::Lot, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0346"],
    address: "859 Washington Ave",
    evidence: &[
        Evidence {
            what: "Grass, bare earth and a corner of old concrete",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Clipped hedge along the drive of 853",
            known: Known::Measured,
            from: "The county aerial photo of 2025, to about 0.5 m; its height from the owner's photo IMG_7499 of 28 December 2026",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-447.0, 285.0),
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
            &[[-454.0, 264.6], [-439.6, 264.6], [-439.6, 301.3], [-454.0, 301.3]],
            false,
        ),
        (
            Mat::Dirt,
            &[
                [-454.0, 272.6],
                [-451.4, 273.6],
                [-449.2, 276.0],
                [-446.8, 280.8],
                [-446.6, 295.0],
                [-443.6, 295.6],
                [-446.6, 297.4],
                [-451.0, 298.3],
                [-454.0, 298.6],
            ],
            false,
        ),
        (
            Mat::Concrete,
            &[[-454.0, 270.2], [-453.2, 270.2], [-452.9, 271.6], [-454.0, 272.3]],
            true,
        ),
    ],
    lines: &[],
    edges: &[],
    hedges: &[(&[[-441.9, 282.5], [-441.9, 292.3]], 1.0, 1.15)],
    shrubs: &[],
};
