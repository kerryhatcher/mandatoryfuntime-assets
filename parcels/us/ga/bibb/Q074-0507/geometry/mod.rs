//! 1028 Washington Ave: the eastern end of a car park at the street, with trees and leaves behind it.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/washington-ave-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{lot::Lot, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0507"],
    address: "1028 Washington Ave",
    evidence: &[
        Evidence {
            what: "Paving and the painted lines at the street",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Edge of the paving under the trees",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-692.0, 440.0),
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
            Mat::Mulch,
            &[[-703.0, 435.8], [-683.0, 430.0], [-671.0, 457.2], [-689.8, 465.5]],
            false,
        ),
        (
            Mat::Asphalt,
            &[
                [-705.2, 424.4],
                [-701.4, 422.9],
                [-694.4, 420.6],
                [-686.4, 423.0],
                [-683.8, 430.4],
                [-684.2, 440.0],
                [-687.0, 449.6],
                [-690.6, 450.2],
                [-694.4, 444.4],
                [-695.0, 438.6],
                [-700.0, 437.0],
                [-703.0, 438.2],
                [-705.4, 432.0],
            ],
            true,
        ),
    ],
    lines: &[
        [[-705.0, 424.7], [-701.0, 433.4]],
        [[-704.6, 424.2], [-700.2, 424.1]],
        [[-703.6, 427.0], [-698.6, 426.8]],
        [[-702.4, 429.7], [-697.6, 429.4]],
        [[-701.2, 432.4], [-696.4, 432.1]],
    ],
    edges: &[],
    hedges: &[],
    shrubs: &[],
};
