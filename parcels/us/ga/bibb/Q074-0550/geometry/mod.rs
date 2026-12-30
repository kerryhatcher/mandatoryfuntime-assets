//! 862 High St: a paved strip as a car park between two houses, with a low part of ground at its side and a white shed.
//!
//! Places are in the block coordinates of the map. Sources are in `docs/research/high-st-open-lots.md`.

use std::sync::LazyLock;

use glam::{Vec2, Vec3};

use super::st_joseph_church::shapes::Ink::M;
use crate::city::{
    world::{
        house::Site,
        kit::Model,
        lot::{Edge, Lot},
        outdoors::{rect, up},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0550"],
    address: "862 High St",
    evidence: &[
        Evidence {
            what: "Paving, kerbs, island, shed and shrubs",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.3 m; the shed also in the lidar of 2018",
        },
        Evidence {
            what: "Painted lines, which are worn: some can be made out and the rest follow in the same steps",
            known: Known::Seen,
            from: "The same photo",
        },
        Evidence {
            what: "Front of the shed, wall of rough stone on the eastern side, sign",
            known: Known::Seen,
            from: "Street View, June 2023",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-460.0, 530.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        LOT.draw(s);
        SHED.draw(s);
        // Along x of the map, with v against z.
        Site::new(0.0, 0.0, 0.0).gable(
            s,
            [M(Mat::BrownShingle), M(Mat::BrownShingle), M(Mat::Trim)],
            [-453.35, -555.4, -448.45, -547.7],
            true,
            [24.65, 25.45],
            0.25,
        );
        sign(s);
    },
    ground: |s, tile| LOT.lay(s, tile),
};

/// The shed, half on the next lot: white boards under a low roof of brown shingles, its gable toward the street.
static SHED: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Trim, rect([-453.1, 547.95, -448.7, 555.2]), 21.0, 24.7);
    m
});

/// The sign on the island: patients' parking, without the name of the practice.
const SIGN: Vec2 = Vec2::new(-457.9, 512.5);

fn sign(s: &mut Scene) {
    s.mat(Mat::Olive)
        .block(up(SIGN, 0.9), Vec3::X, Vec3::new(0.06, 2.2, 0.06));
    s.mat(Mat::Trim)
        .block(up(SIGN, 1.65) - Vec3::Z * 0.05, Vec3::X, Vec3::new(0.46, 0.62, 0.02));
    for (words, high) in [("RESERVED", 1.82), ("PARKING", 1.68), ("ONLY", 1.5)] {
        s.letters(
            Mat::Charcoal,
            words,
            up(SIGN, high) - Vec3::Z * 0.063,
            Vec3::NEG_X,
            Vec3::NEG_Z,
            0.008,
        );
    }
}

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Asphalt,
            &[
                [-466.2, 511.8],
                [-453.3, 511.8],
                [-453.2, 561.3],
                [-464.9, 561.3],
                [-465.3, 551.4],
                [-471.0, 552.0],
                [-471.0, 543.6],
                [-466.2, 543.6],
            ],
            true,
        ),
        (
            Mat::Mulch,
            &[
                [-459.0, 511.3],
                [-452.8, 511.3],
                [-452.8, 513.4],
                [-456.8, 513.4],
                [-458.2, 512.9],
            ],
            false,
        ),
        (
            Mat::Mulch,
            &[[-453.2, 513.4], [-452.3, 513.4], [-452.3, 534.6], [-453.2, 534.6]],
            false,
        ),
        (
            Mat::Concrete,
            &[
                [-455.0, 535.4],
                [-453.2, 534.6],
                [-451.0, 535.9],
                [-451.0, 537.2],
                [-453.0, 537.4],
                [-453.2, 538.8],
            ],
            true,
        ),
        (
            Mat::Lawn,
            &[[-464.8, 561.6], [-451.0, 561.6], [-450.9, 567.0], [-464.8, 567.0]],
            false,
        ),
    ],
    lines: &[
        [[-458.8, 516.2], [-453.6, 516.2]],
        [[-458.8, 519.2], [-453.6, 519.2]],
        [[-458.8, 522.0], [-453.6, 522.0]],
        [[-458.8, 524.8], [-453.6, 524.8]],
        [[-458.8, 527.6], [-453.6, 527.6]],
        [[-458.8, 530.4], [-453.6, 530.4]],
        [[-458.8, 533.2], [-453.6, 533.2]],
        [[-458.8, 536.3], [-453.6, 536.3]],
        [[-458.8, 539.3], [-453.6, 539.3]],
        [[-458.8, 542.0], [-453.6, 542.0]],
        [[-458.8, 544.8], [-453.6, 544.8]],
        [[-458.8, 536.3], [-458.8, 539.3]],
    ],
    edges: &[
        Edge {
            mat: Mat::Cobble,
            line: &[[-452.1, 512.6], [-452.1, 520.0], [-452.15, 534.3]],
            thick: 0.35,
            high: 0.6,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[
                [-459.0, 511.3],
                [-452.8, 511.3],
                [-452.8, 513.4],
                [-456.8, 513.4],
                [-458.2, 512.9],
                [-459.0, 511.3],
            ],
            thick: 0.15,
            high: 0.14,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-453.25, 513.5], [-453.25, 534.6]],
            thick: 0.15,
            high: 0.14,
        },
    ],
    hedges: &[],
    shrubs: &[
        ([-466.6, 525.8], 0.38, Mat::DarkLeaf),
        ([-466.6, 527.9], 0.38, Mat::DarkLeaf),
        ([-466.6, 530.0], 0.38, Mat::DarkLeaf),
        ([-466.6, 532.0999999999999], 0.38, Mat::DarkLeaf),
        ([-466.6, 534.1999999999999], 0.38, Mat::DarkLeaf),
        ([-466.6, 536.3], 0.38, Mat::DarkLeaf),
        ([-466.6, 538.4], 0.38, Mat::DarkLeaf),
        ([-466.6, 540.5], 0.38, Mat::DarkLeaf),
    ],
};
