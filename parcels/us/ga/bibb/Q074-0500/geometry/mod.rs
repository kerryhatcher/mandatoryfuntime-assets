//! 964 Washington Avenue: a small car park with a low brick wall and a row of clipped shrubs towards the street.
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
    numbers: &["Q074-0500"],
    address: "964 Washington Ave",
    evidence: &[
        Evidence {
            what: "Paving, painted lines, kerbs, brick wall and shrubs",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m. Trees hide the western edge of the drive",
        },
        Evidence {
            what: "Height of the brick wall",
            known: Known::Measured,
            from: "Lidar of 2018: half a metre",
        },
        Evidence {
            what: "The wall goes on to the school, with lawn beside the school",
            known: Known::Seen,
            from: "Street View of 2023, sent by the owner",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-604.0, 400.0),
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
            &[
                [-617.9, 391.9],
                [-616.9, 391.0],
                [-598.4, 382.0],
                [-600.3, 387.6],
                [-615.4, 394.9],
                [-613.1, 399.9],
                [-614.1, 400.4],
            ],
            false,
        ),
        (
            Mat::Asphalt,
            &[
                [-622.3, 391.8],
                [-617.9, 389.9],
                [-618.0, 392.1],
                [-614.3, 400.3],
                [-613.5, 400.8],
                [-612.9, 400.1],
                [-615.2, 395.0],
                [-600.2, 387.9],
                [-598.4, 383.6],
                [-589.2, 406.0],
                [-592.4, 406.0],
                [-609.8, 413.1],
                [-612.7, 408.5],
                [-617.4, 402.2],
            ],
            true,
        ),
        (
            Mat::Lawn,
            &[[-600.1, 387.8], [-598.0, 383.9], [-593.5, 394.0], [-597.0, 395.1]],
            false,
        ),
        (
            Mat::Mulch,
            &[[-594.6, 398.9], [-593.9, 398.5], [-591.2, 404.9], [-592.0, 405.4]],
            false,
        ),
    ],
    lines: &[
        [[-612.6, 394.05], [-610.08, 399.05]],
        [[-610.11, 392.89], [-607.59, 397.89]],
        [[-607.62, 391.73], [-605.1, 396.73]],
        [[-605.13, 390.57], [-602.61, 395.57]],
        [[-602.64, 389.41], [-600.12, 394.41]],
        [[-609.4, 407.1], [-607.01, 411.83]],
        [[-606.9, 405.94], [-604.51, 410.67]],
        [[-604.4, 404.78], [-602.01, 409.51]],
        [[-601.9, 403.62], [-599.51, 408.35]],
        [[-599.4, 402.46], [-597.01, 407.19]],
        [[-596.9, 401.3], [-594.51, 406.03]],
        [[-596.9, 401.3], [-594.7, 400.25]],
        [[-594.7, 400.25], [-592.32, 404.98]],
        [[-596.43, 402.24], [-593.78, 402.08]],
        [[-595.95, 403.18], [-593.31, 403.02]],
        [[-595.48, 404.11], [-592.83, 403.96]],
        [[-595.01, 405.05], [-592.36, 404.89]],
    ],
    edges: &[
        Edge {
            mat: Mat::RedBrick,
            line: &[[-613.9, 398.6], [-616.75, 392.2], [-616.6, 391.1], [-598.7, 382.3]],
            thick: 0.3,
            high: 0.5,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[
                [-617.95, 390.4],
                [-618.0, 392.1],
                [-614.3, 400.3],
                [-613.5, 400.75],
                [-612.95, 400.1],
                [-613.6, 398.7],
            ],
            thick: 0.15,
            high: 0.14,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-612.7, 408.5], [-609.85, 413.1], [-592.0, 405.9]],
            thick: 0.16,
            high: 0.15,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-600.15, 387.8], [-597.0, 395.1], [-595.8, 394.6]],
            thick: 0.15,
            high: 0.14,
        },
    ],
    hedges: &[],
    shrubs: &[
        ([-615.2, 394.3], 0.4, Mat::DarkLeaf),
        ([-614.21, 393.83], 0.4, Mat::DarkLeaf),
        ([-613.22, 393.36], 0.4, Mat::DarkLeaf),
        ([-612.23, 392.9], 0.4, Mat::DarkLeaf),
        ([-611.24, 392.43], 0.4, Mat::DarkLeaf),
        ([-610.25, 391.96], 0.4, Mat::DarkLeaf),
        ([-609.26, 391.49], 0.4, Mat::DarkLeaf),
        ([-608.27, 391.02], 0.4, Mat::DarkLeaf),
        ([-607.28, 390.56], 0.4, Mat::DarkLeaf),
        ([-606.29, 390.09], 0.4, Mat::DarkLeaf),
        ([-605.3, 389.62], 0.4, Mat::DarkLeaf),
        ([-603.32, 388.68], 0.4, Mat::DarkLeaf),
        ([-602.33, 388.22], 0.4, Mat::DarkLeaf),
        ([-601.34, 387.75], 0.4, Mat::DarkLeaf),
    ],
};
