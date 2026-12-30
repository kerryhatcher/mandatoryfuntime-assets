//! 974 High St: bare ground where a house stood until after 2018.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/high-st-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{lot::Lot, parcel::*, yard},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0523"],
    address: "974 High St",
    evidence: &[
        Evidence {
            what: "Bare earth, grass, an old machine left on the ground",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "No house and no large tree at the street, which are in the lidar of 2018 and on the map",
            known: Known::Measured,
            from: "The same photo",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-644.0, 554.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        LOT.draw(s);
        yard::cooler(s, MACHINE, crate::map::ground(MACHINE), Vec2::Y);
    },
    ground: |s, tile| LOT.lay(s, tile),
};

const MACHINE: Vec2 = Vec2::new(-650.2, 552.1);

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Lawn,
            &[
                [-654.8, 531.2],
                [-644.3, 525.6],
                [-635.4, 525.6],
                [-635.8, 573.2],
                [-653.0, 573.2],
                [-653.3, 545.0],
            ],
            true,
        ),
        (
            Mat::Dirt,
            &[
                [-653.6, 532.0],
                [-646.8, 529.0],
                [-641.2, 532.4],
                [-639.6, 538.8],
                [-642.4, 541.4],
                [-644.2, 544.0],
                [-641.8, 549.0],
                [-643.2, 554.6],
                [-646.4, 559.8],
                [-649.4, 556.6],
                [-650.6, 550.0],
                [-653.2, 547.4],
                [-654.8, 540.4],
            ],
            true,
        ),
    ],
    lines: &[],
    edges: &[],
    hedges: &[],
    shrubs: &[],
};
