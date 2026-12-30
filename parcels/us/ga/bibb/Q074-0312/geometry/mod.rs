//! 1043 Washington Avenue: an old car park over this lot and 1051, two metres below its lawn, with a wall between them and a hedge along the street.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/washington-ave-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{
        lot::{self, Lot},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0312", "Q074-0311"],
    address: "1043 Washington Ave",
    evidence: &[
        Evidence {
            what: "Paving, bare ground, lawn, hedge and shrub",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Wall between car park and lawn, its height, and that of the hedge",
            known: Known::Measured,
            from: "Lidar of 2018: the wall is about 2.1 m tall, the hedge 1.4 m",
        },
        Evidence {
            what: "What the wall is made of",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-722.0, 401.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        LOT.draw(s);
        lot::retaining(s, Mat::Concrete, &WALL, 0.3, 0.05);
    },
    ground: |s, tile| LOT.lay(s, tile),
};

/// Holds back the lawn above the car park.
const WALL: [[f32; 2]; 6] = [
    [-733.0, 412.5],
    [-731.0, 411.7],
    [-728.0, 410.75],
    [-724.0, 409.9],
    [-719.9, 408.55],
    [-713.6, 406.75],
];

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Dirt,
            &[
                [-738.4, 399.2],
                [-735.2, 395.3],
                [-727.0, 391.9],
                [-715.0, 389.9],
                [-709.8, 390.4],
                [-711.9, 406.0],
                [-718.1, 407.6],
                [-724.1, 409.6],
                [-732.8, 411.9],
                [-737.0, 407.6],
                [-738.2, 402.0],
            ],
            false,
        ),
        (
            Mat::Asphalt,
            &[
                [-732.6, 398.2],
                [-727.2, 397.0],
                [-725.2, 397.5],
                [-722.6, 394.0],
                [-720.6, 391.6],
                [-715.0, 390.7],
                [-709.9, 390.6],
                [-712.0, 405.8],
                [-718.2, 407.4],
                [-724.2, 409.3],
                [-730.6, 410.9],
                [-732.9, 408.8],
                [-731.6, 402.4],
            ],
            true,
        ),
        (
            Mat::Lawn,
            &[
                [-732.6, 412.5],
                [-728.0, 411.2],
                [-724.0, 410.2],
                [-719.9, 408.9],
                [-713.6, 407.0],
                [-711.2, 406.8],
                [-709.4, 411.8],
                [-712.6, 413.0],
                [-728.2, 416.8],
            ],
            false,
        ),
    ],
    lines: &[],
    edges: &[],
    hedges: &[
        (&[[-729.0, 413.6], [-726.45, 413.09]], 1.9, 1.4),
        (&[[-726.3, 413.06], [-724.6, 412.72]], 1.9, 1.4),
        (&[[-724.4, 412.68], [-721.85, 412.17]], 1.9, 1.4),
        (&[[-721.7, 412.14], [-715.2, 410.84]], 1.9, 1.4),
        (&[[-715.0, 410.8], [-712.4, 410.28]], 1.9, 1.4),
    ],
    shrubs: &[([-711.6, 410.1], 0.75, Mat::FreshLeaf)],
};
