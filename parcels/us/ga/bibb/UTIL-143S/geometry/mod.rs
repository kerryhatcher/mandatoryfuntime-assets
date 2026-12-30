//! Railway land between Fifth Street and the tracks, south of the Poplar Street tunnel: rough grass, a dirt yard and
//! the drive to the back of Terminal Station. The county lists it as UTIL-143S, without an address. It has no building.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025. The trees are the
//! map's own, from the lidar survey. Sources are in `docs/research/fifth-st-railway-land.md`.

use glam::{IVec2, Vec2};

use crate::city::{
    world::{kit::Model, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "Railway land east of Fifth St, by the Poplar St tunnel",
    numbers: &["UTIL-143S"],
    evidence: &[
        Evidence {
            what: "Edges of the grass, the dirt yard, the old pavement and the drive",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Heights of the ground, and the trees",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Where the county's lot ends to the south and along the tracks",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(590.0, 430.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |_| {},
    ground,
};

/// The drive: a place on each edge and on the line down its middle, all at one z.
const DRIVE: [[f32; 4]; 10] = [
    [594.8, 602.8, 611.8, 357.0],
    [599.6, 604.4, 609.6, 369.0],
    [601.6, 605.8, 609.6, 382.0],
    [603.6, 608.2, 611.4, 396.0],
    [605.2, 609.2, 613.2, 409.0],
    [605.0, 609.0, 612.8, 422.0],
    [603.5, 607.2, 611.0, 436.0],
    [602.4, 606.2, 609.7, 450.0],
    [601.0, 604.8, 608.7, 464.0],
    [599.8, 603.8, 607.4, 477.0],
];
/// The yard where trucks have worn the grass away.
const YARD: &[[f32; 2]] = &[
    [563.0, 357.0],
    [563.2, 371.0],
    [569.5, 376.0],
    [576.8, 381.5],
    [577.5, 390.0],
    [581.0, 397.0],
    [583.0, 406.0],
    [584.0, 418.0],
    [585.5, 421.0],
    [584.5, 427.0],
    [583.0, 436.0],
    [571.0, 438.5],
    [559.0, 440.5],
    [559.0, 432.0],
    [566.0, 430.5],
    [569.5, 426.0],
    [570.3, 420.0],
    [568.0, 414.0],
    [563.0, 403.0],
];
/// Smaller bare places.
const BARE: [[f32; 4]; 4] = [
    [573.5, 440.0, 578.5, 445.0],
    [574.5, 447.5, 578.0, 450.8],
    [583.0, 446.0, 588.5, 452.0],
    [585.0, 463.5, 587.0, 466.0],
];

fn ground(s: &mut Scene, tile: IVec2) {
    // All of it lies under the map's own roads and paths.
    let edge = |i: usize| DRIVE.map(|d| [d[i], d[3]]);
    let west: Vec<_> = [[558.8, 357.0]]
        .into_iter()
        .chain(edge(0))
        .chain([[558.8, 477.0]])
        .collect();
    let east: Vec<_> = [[628.5, 477.0], [628.5, 357.0]]
        .into_iter()
        .rev()
        .chain(edge(2).into_iter().rev())
        .collect();
    let drive: Vec<_> = edge(0).into_iter().chain(edge(2).into_iter().rev()).collect();
    s.lay(tile, Mat::Lawn, &west, -5);
    s.lay(tile, Mat::Lawn, &east, -5);
    s.lay(tile, Mat::Asphalt, &drive, -4);
    s.lay(tile, Mat::Dirt, YARD, -4);
    s.lay(
        tile,
        Mat::Concrete,
        &[[559.0, 357.0], [563.0, 357.0], [563.0, 417.0], [559.0, 417.6]],
        -3,
    );
    for [x0, z0, x1, z1] in BARE {
        let (x, z) = ((x0 + x1) / 2.0, (z0 + z1) / 2.0);
        s.lay(
            tile,
            Mat::Dirt,
            &[
                [x0, z],
                [x - 0.8, z0],
                [x1 - 0.6, z0 + 0.7],
                [x1, z + 0.5],
                [x + 0.6, z1],
                [x0 + 0.7, z1 - 0.8],
            ],
            -4,
        );
    }
    for w in DRIVE.windows(2) {
        s.lay(
            tile,
            Mat::YellowPaint,
            &Model::band(Vec2::new(w[0][1], w[0][3]), Vec2::new(w[1][1], w[1][3]), 0.12),
            1,
        );
    }
}
