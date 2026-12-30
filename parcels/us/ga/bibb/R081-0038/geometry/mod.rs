//! The car park behind Terminal Station's bus lane, 321 Poplar Street: seven rows of stalls between the visitors
//! center and Fifth Street, with the lane where buses wait along its north side.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025, and so are the cars:
//! each stands where one stood that day. Sources are in `docs/research/poplar-st-321.md`.

mod parked;

use glam::{IVec2, Vec2, Vec3};

use crate::city::{
    world::{
        kit::Model,
        outdoors::{rect, shrub, up},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "321 Poplar St",
    numbers: &["R081-0038"],
    evidence: &[
        Evidence {
            what: "Lines of the stalls, the bus lane, the planted islands and the bins",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "Which stalls have a car, and the trucks and buses",
            known: Known::Seen,
            from: "The same photo. They are what stood there on one day",
        },
        Evidence {
            what: "Which way each car faces, and its colour",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Height of the two light poles, judged from the length of their shadows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Kinds of shrubs and the small tree on the islands, and what the green cabinets are",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(491.0, 262.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: |s| {
        parked::draw(s);
        draw(s);
    },
    ground,
};

/// The edge of the car park, which goes round the television station.
const LOT: &[[f32; 2]] = &[
    [456.5, 236.7],
    [538.2, 236.7],
    [538.2, 287.6],
    [498.6, 287.6],
    [494.2, 292.0],
    [494.2, 315.2],
    [456.5, 315.2],
];
const LANE: [f32; 4] = [472.2, 229.8, 527.6, 236.7];
const ISLANDS: [[f32; 4]; 2] = [[476.6, 289.5, 490.2, 292.0], [494.7, 289.9, 498.0, 292.2]];
const POLES: [Vec2; 2] = [Vec2::new(519.35, 257.0), Vec2::new(480.6, 290.6)];
const TALL: f32 = 10.0;
/// The open bin, which stands askew, and the green cabinets.
const BIN: (Vec2, f32) = (Vec2::new(459.8, 239.2), 20.0);
const CABINETS: [Vec2; 2] = [Vec2::new(458.9, 246.4), Vec2::new(462.2, 246.2)];

/// A double or single row of stalls: x from and to, the line down its middle, the first line across, the space
/// between lines, and how many there are.
struct Row {
    x: [f32; 2],
    spine: Option<f32>,
    first: f32,
    step: f32,
    lines: usize,
}

const ROWS: [Row; 6] = [
    Row {
        x: [463.05, 468.4],
        spine: None,
        first: 252.35,
        step: 2.74,
        lines: 23,
    },
    Row {
        x: [475.9, 486.8],
        spine: Some(481.35),
        first: 237.3,
        step: 2.74,
        lines: 18,
    },
    Row {
        x: [477.6, 489.2],
        spine: Some(483.5),
        first: 294.4,
        step: 2.76,
        lines: 7,
    },
    Row {
        x: [494.1, 506.1],
        spine: Some(500.15),
        first: 237.75,
        step: 2.745,
        lines: 16,
    },
    Row {
        x: [513.8, 525.4],
        spine: Some(519.35),
        first: 238.2,
        step: 2.73,
        lines: 16,
    },
    Row {
        x: [532.3, 538.0],
        spine: None,
        first: 238.35,
        step: 2.73,
        lines: 16,
    },
];
/// The slanted stalls along the west side: the ends of the first line, the space between lines, and how many.
const SLANT: ([Vec2; 2], f32, usize) = ([Vec2::new(457.9, 254.8), Vec2::new(462.45, 257.9)], 3.48, 17);

/// The small tree on the long island.
pub static TREES: [[f32; 4]; 1] = [[483.4, 290.5, 1.5, 4.5]];

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, LOT, 1);
    s.lay(tile, Mat::Concrete, &rect(LANE), 2);
    s.lay(tile, Mat::Concrete, &rect([458.2, 249.7, 462.4, 254.7]), 2);
    s.lay(tile, Mat::Concrete, &rect([462.5, 256.0, 462.75, 274.4]), 2);
    for (i, row) in ROWS.iter().enumerate() {
        for k in 0..row.lines {
            let z = row.first + row.step * k as f32;
            // The far end of one row is painted yellow.
            let paint = if i == 4 && k > 9 {
                Mat::YellowPaint
            } else {
                Mat::WhitePaint
            };
            s.lay(tile, paint, &rect([row.x[0], z - 0.05, row.x[1], z + 0.05]), 2);
        }
        if let Some(x) = row.spine {
            s.lay(
                tile,
                Mat::WhitePaint,
                &rect([
                    x - 0.05,
                    row.first,
                    x + 0.05,
                    row.first + row.step * (row.lines - 1) as f32,
                ]),
                3,
            );
        }
    }
    let ([a, b], step, lines) = SLANT;
    for k in 0..lines {
        let down = Vec2::Y * step * k as f32;
        s.lay(tile, Mat::YellowPaint, &Model::band(a + down, b + down, 0.1), 2);
    }
    // Hatched places beside the stalls for people with disabilities, and a blue mark in each of those.
    let [x0, x1] = ROWS[0].x;
    s.lay(tile, Mat::WhitePaint, &rect([x0, 236.95, x1, 237.05]), 2);
    for [z0, z1] in [[240.05, 242.25], [245.4, 249.65]] {
        for z in [z0, z1] {
            s.lay(tile, Mat::WhitePaint, &rect([x0, z - 0.05, x1, z + 0.05]), 2);
        }
        s.lay(tile, Mat::WhitePaint, &rect([x1 - 0.1, z0, x1, z1]), 3);
        for i in 0..5 {
            let x = x0 + 0.1 + 0.95 * i as f32;
            s.lay(
                tile,
                Mat::WhitePaint,
                &Model::band(Vec2::new(x, z0 + 0.1), Vec2::new(x + 1.0, z1 - 0.1), 0.1),
                2,
            );
        }
    }
    for z in [238.55, 243.8, 251.0] {
        s.lay(tile, Mat::BlueCloth, &rect([467.4, z - 0.4, 468.2, z + 0.4]), 2);
    }
    for r in ISLANDS {
        s.lay(tile, Mat::Concrete, &pill(r, 0.0), 2);
        s.lay(tile, Mat::Mulch, &pill(r, 0.18), 3);
    }
}

/// A rectangle with round ends to the west and east, less an edge.
fn pill([x0, z0, x1, z1]: [f32; 4], edge: f32) -> Vec<[f32; 2]> {
    let r = (z1 - z0) / 2.0;
    let end = |x: f32, from: f32| {
        (0..=8).map(move |i| {
            let (sin, cos) = (from + i as f32 * std::f32::consts::PI / 8.0).sin_cos();
            [x + (r - edge) * sin, z0 + r - (r - edge) * cos]
        })
    };
    end(x1 - r, 0.0).chain(end(x0 + r, std::f32::consts::PI)).collect()
}

fn draw(s: &mut Scene) {
    for p in POLES {
        s.mat(Mat::Concrete)
            .block(up(p, 0.3), Vec3::X, Vec3::new(0.6, 0.9, 0.6));
        s.mat(Mat::Metal)
            .block(up(p, TALL / 2.0), Vec3::X, Vec3::new(0.16, TALL - 0.6, 0.16));
        s.mat(Mat::Metal)
            .block(up(p, TALL - 0.24), Vec3::X, Vec3::new(0.1, 0.1, 2.4));
        for z in [-1.35, 1.35] {
            let head = p + Vec2::Y * z;
            let top = up(p, TALL - 0.24).y;
            s.mat(Mat::Metal)
                .block(Vec3::new(head.x, top, head.y), Vec3::X, Vec3::new(0.42, 0.16, 0.62));
            s.mat(Mat::LampPale).block(
                Vec3::new(head.x, top - 0.1, head.y),
                Vec3::X,
                Vec3::new(0.32, 0.04, 0.5),
            );
        }
    }
    // The open bin: four sides with ribs, and rubbish below the rim.
    let (p, heading) = BIN;
    let along = glam::Quat::from_rotation_y(heading.to_radians()) * Vec3::X;
    let side = Vec3::new(-along.z, 0.0, along.x);
    let c = up(p, 0.0);
    for d in [-1.0, 1.0] {
        s.mat(Mat::Ivy)
            .block(c + side * d * 2.25 + Vec3::Y * 0.95, along, Vec3::new(4.2, 1.8, 0.1));
        s.mat(Mat::Ivy)
            .block(c + along * d * 2.05 + Vec3::Y * 0.95, along, Vec3::new(0.1, 1.76, 4.4));
        for k in 0..5 {
            s.mat(Mat::Ivy).block(
                c + side * d * 2.33 + along * (k as f32 - 2.0) * 0.95 + Vec3::Y * 0.92,
                along,
                Vec3::new(0.12, 1.6, 0.1),
            );
        }
    }
    s.mat(Mat::Charcoal)
        .block(c + Vec3::Y * 0.6, along, Vec3::new(4.0, 1.0, 4.4));
    for i in 0..7 {
        let at = c + along * (i as f32 * 0.5 - 1.5) + side * ((i * 3 % 5) as f32 * 0.7 - 1.4) + Vec3::Y * 1.15;
        s.mat([Mat::Buff, Mat::Putty, Mat::PaintGrey][i % 3]).block(
            at,
            (along + side * (i as f32 * 0.4 - 1.0)).normalize(),
            Vec3::new(0.9, 0.35, 0.5),
        );
    }
    for p in CABINETS {
        s.mat(Mat::Concrete)
            .block(up(p, 0.02), Vec3::X, Vec3::new(2.0, 0.3, 1.8));
        s.mat(Mat::Sage).block(up(p, 0.85), Vec3::X, Vec3::new(1.6, 1.4, 1.4));
    }
    let [x0, z0, x1, z1] = ISLANDS[0];
    for i in 0..9 {
        let p = Vec2::new(
            x0 + 2.0 + (x1 - x0 - 3.2) * i as f32 / 8.0,
            (z0 + z1) / 2.0 + if i % 2 == 0 { 0.35 } else { -0.3 },
        );
        if TREES[0][0] - p.x > 0.8 || p.x - TREES[0][0] > 0.8 {
            shrub(s, p, 0.42, Mat::DarkLeaf);
        }
    }
    for x in [495.8, 496.9] {
        shrub(s, Vec2::new(x, 291.1), 0.45, Mat::DarkLeaf);
    }
}
