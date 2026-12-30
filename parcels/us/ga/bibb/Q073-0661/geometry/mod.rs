//! 1060 High St: Daisy Park, a green with trees between Orange Street and the end of High Street, crossed by a walk of red brick.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/high-st-open-lots.md`.

use glam::Vec2;

use crate::city::{
    world::{
        lot::{Edge, Lot},
        outdoors,
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0661"],
    address: "1060 High St",
    evidence: &[
        Evidence {
            what: "Outline, brick walk, shrubs, hedge, cover of a manhole and two utility cabinets at Orange Street",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Low wall of rough stone along the lane, which turns in at the walk",
            known: Known::Seen,
            from: "Street View, June 2023",
        },
        Evidence {
            what: "Height and colour of the cabinets",
            known: Known::Guess,
            from: "Only seen from above, with long shadows",
        },
        Evidence {
            what: "Name",
            known: Known::Seen,
            from: "docs/research/judge-anderson-house.md",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-706.0, 620.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        LOT.draw(s);
        for (p, [wide, deep, tall], mat) in CABINETS {
            let size = glam::Vec3::new(wide, tall + 0.2, deep);
            s.mat(mat).block(
                outdoors::up(p, tall / 2.0 - 0.1),
                glam::Vec3::new(-OUT.y, 0.0, OUT.x),
                size,
            );
        }
        s.mat(Mat::Steel)
            .block(outdoors::up(COVER, 0.0), glam::Vec3::X, glam::Vec3::new(0.9, 0.06, 0.9));
    },
    ground: |s, tile| LOT.lay(s, tile),
};

/// Each with its width along the street, its depth and its height.
const CABINETS: [(Vec2, [f32; 3], Mat); 2] = [
    (Vec2::new(-721.3, 613.9), [1.1, 0.45, 1.3], Mat::PaintGrey),
    (Vec2::new(-720.3, 615.4), [1.2, 0.7, 1.6], Mat::Cream),
];
/// Away from the street.
const OUT: Vec2 = Vec2::new(0.96, -0.28);
const COVER: Vec2 = Vec2::new(-706.8, 590.4);

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Lawn,
            &[
                [-736.0, 567.8],
                [-697.7, 550.3],
                [-694.0, 549.4],
                [-690.8, 550.2],
                [-688.6, 552.2],
                [-687.4, 554.8],
                [-687.3, 671.0],
                [-705.3, 671.0],
            ],
            false,
        ),
        (
            Mat::RedPaver,
            &[
                [-687.3, 595.7],
                [-697.4, 598.1],
                [-711.4, 602.6],
                [-724.9, 606.0],
                [-725.7, 608.6],
                [-711.0, 605.1],
                [-696.8, 600.6],
                [-687.3, 598.4],
            ],
            true,
        ),
        (
            Mat::RedPaver,
            &[[-705.8, 671.2], [-687.2, 671.2], [-687.2, 673.3], [-706.4, 673.3]],
            true,
        ),
    ],
    lines: &[],
    edges: &[
        Edge {
            mat: Mat::Stone,
            line: &[
                [-697.7, 550.2],
                [-694.0, 549.3],
                [-690.7, 550.1],
                [-688.5, 552.1],
                [-687.35, 554.8],
                [-687.3, 595.5],
                [-689.9, 594.9],
            ],
            thick: 0.4,
            high: 0.3,
        },
        Edge {
            mat: Mat::Stone,
            line: &[[-689.6, 599.2], [-687.3, 598.6], [-687.3, 671.0]],
            thick: 0.4,
            high: 0.3,
        },
    ],
    hedges: &[(&[[-694.6, 569.3], [-689.6, 568.1]], 1.2, 1.1)],
    shrubs: &[
        ([-690.2, 556.0], 0.9, Mat::DarkLeaf),
        ([-690.0, 558.0], 0.9, Mat::DarkLeaf),
        ([-698.8, 556.0], 0.85, Mat::DarkLeaf),
        ([-701.4, 557.0], 0.6, Mat::DarkLeaf),
        ([-699.2, 558.3], 0.9, Mat::DarkLeaf),
        ([-697.1, 562.8], 0.8, Mat::DarkLeaf),
        ([-693.0, 564.3], 0.95, Mat::DarkLeaf),
        ([-689.8, 565.1], 0.75, Mat::DarkLeaf),
        ([-728.0, 591.0], 0.75, Mat::DarkLeaf),
        ([-727.2, 594.6], 0.75, Mat::DarkLeaf),
        ([-725.9, 598.0], 0.75, Mat::DarkLeaf),
        ([-690.0, 625.0], 0.8, Mat::DarkLeaf),
        ([-701.7, 667.2], 0.95, Mat::DarkLeaf),
        ([-694.5, 667.0], 0.7, Mat::DarkLeaf),
        ([-692.0, 666.8], 0.8, Mat::DarkLeaf),
        ([-699.6, 666.0], 0.75, Mat::RedLeaf),
        ([-696.0, 665.6], 0.85, Mat::RedLeaf),
        ([-693.6, 665.4], 0.8, Mat::RedLeaf),
    ],
};
