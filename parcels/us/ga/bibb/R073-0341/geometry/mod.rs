//! 543 Poplar Street: a car park of slanting stalls between the Johnson Lofts' alley and the old salon.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025. Sources are in
//! `docs/research/poplar-st-543.md`.

use glam::{IVec2, Vec2, Vec3};

use crate::city::{
    world::{
        kit::Model,
        outdoors::{fence, rect, up},
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "543 Poplar St",
    numbers: &["R073-0341"],
    evidence: &[
        Evidence {
            what: "Lines of the lot, its fence, stalls, wheel stops, barriers and chain",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Height of the two lamps, from the length of their shadows beside the shadow of 535 Poplar Street",
            known: Known::Measured,
            from: "The same aerial photo, and lidar survey GA_Central_5_2018 for the height of the building",
        },
        Evidence {
            what: "The black iron fence on the alley",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo of 555 Poplar Street, 4 April 2025, which shows its end",
        },
        Evidence {
            what: "Which stalls have a car",
            known: Known::Seen,
            from: "The aerial photo. They are what stood there on one day",
        },
        Evidence {
            what: "Heights of the fence, the barriers and the chain, and the box beside the barrier",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(113.0, 275.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground,
};

const LOT: [f32; 4] = [106.1, 236.4, 120.65, 299.1];
const FENCE: [Vec2; 2] = [Vec2::new(106.2, 236.9), Vec2::new(106.2, 298.8)];
/// The lamps on the wall of the old salon, over its roof.
const LAMPS: [Vec2; 2] = [Vec2::new(120.45, 264.7), Vec2::new(120.45, 295.6)];
const TALL: f32 = 11.6;
/// The first wheel stop, and the space between them.
const FIRST: f32 = 238.7;
const STEP: f32 = 3.65;
/// The stops of a row, which way its cars face, and the stalls that have one.
const ROWS: [(f32, Vec2, &[usize]); 2] = [
    (106.95, Vec2::new(-0.78, -0.626), &[2, 3, 5, 10, 11]),
    (119.65, Vec2::new(0.78, -0.626), &[11, 13, 15]),
];
/// Barriers across the way in from the alley behind: from the post to the end of the arm.
const BARRIERS: [[f32; 2]; 2] = [[106.7, 110.4], [119.3, 116.1]];
const GATE: f32 = 235.3;
const BOX: Vec2 = Vec2::new(119.9, 235.6);
/// The chain along the pavement.
const CHAIN: [f32; 2] = [107.7, 118.9];

fn stop(row: f32, k: usize) -> Vec2 {
    Vec2::new(row, FIRST + STEP * k as f32)
}

fn cars() -> impl Iterator<Item = (Vec2, f32)> {
    ROWS.into_iter().flat_map(|(x, way, taken)| {
        taken
            .iter()
            .map(move |&k| (stop(x, k) - way * 2.35, way.x.atan2(way.y).to_degrees()))
    })
}

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, &rect(LOT), 1);
    for (x, way, _) in ROWS {
        for k in 0..16 {
            // The line on the north side of each stall.
            let from = stop(x, k) + Vec2::new(0.0, -STEP / 2.0) - way * 0.4;
            s.lay(tile, Mat::WhitePaint, &Model::band(from, from - way * 4.9, 0.1), 2);
        }
    }
    s.lay(tile, Mat::Concrete, &rect([106.1, 234.6, 120.6, 236.35]), 1);
}

fn draw(s: &mut Scene) {
    fence(s, &FENCE, 1.5, (0.13, 0.02), Mat::Charcoal);
    for (p, heading) in cars() {
        s.car(p.into(), heading);
    }
    for (x, way, _) in ROWS {
        for k in 0..16 {
            let p = stop(x, k);
            s.mat(Mat::Concrete)
                .block(up(p, 0.05), Vec3::new(-way.y, 0.0, way.x), Vec3::new(1.8, 0.16, 0.16));
        }
    }
    for [a, b] in BARRIERS {
        let post = Vec2::new(a, GATE);
        s.mat(Mat::YellowPaint)
            .block(up(post, 0.5), Vec3::X, Vec3::new(0.32, 1.1, 0.3));
        let count = 6;
        for i in 0..count {
            let mid = a + (b - a) * (i as f32 + 0.5) / count as f32;
            let mat = if i % 2 > 0 { Mat::RedCloth } else { Mat::WhitePaint };
            s.mat(mat).block(
                Vec3::new(mid, up(post, 0.92).y, GATE),
                Vec3::X,
                Vec3::new((b - a).abs() / count as f32, 0.1, 0.05),
            );
        }
    }
    s.mat(Mat::Putty)
        .block(up(BOX, 0.65), Vec3::X, Vec3::new(0.5, 1.4, 0.45));
    s.mat(Mat::Glass)
        .block(up(BOX + Vec2::X * -0.26, 1.05), Vec3::X, Vec3::new(0.02, 0.3, 0.28));
    // The chain hangs a little between its posts.
    let posts = 5;
    let along = |t: f32| Vec2::new(CHAIN[0] + (CHAIN[1] - CHAIN[0]) * t, 298.95);
    for i in 0..posts {
        s.mat(Mat::Charcoal).block(
            up(along(i as f32 / (posts - 1) as f32), 0.42),
            Vec3::X,
            Vec3::new(0.09, 0.96, 0.09),
        );
    }
    let links = (posts - 1) * 6;
    for i in 0..links {
        let hang = |i: usize| 0.8 - 0.2 * ((i % 6) as f32 / 6.0 * std::f32::consts::PI).sin();
        let (a, b) = (
            up(along(i as f32 / links as f32), hang(i)),
            up(along((i + 1) as f32 / links as f32), hang(i + 1)),
        );
        s.mat(Mat::Metal).tilted_block(
            (a + b) / 2.0,
            (b - a).normalize(),
            Vec3::Z,
            Vec3::new(a.distance(b), 0.04, 0.04),
        );
    }
    for p in LAMPS {
        s.mat(Mat::Metal)
            .block(up(p, TALL / 2.0), Vec3::X, Vec3::new(0.12, TALL, 0.12));
        s.mat(Mat::Metal)
            .block(up(p - Vec2::X * 0.55, TALL - 0.1), Vec3::X, Vec3::new(1.1, 0.08, 0.08));
        for z in [-0.35, 0.35] {
            let head = p + Vec2::new(-1.1, z);
            s.mat(Mat::Metal)
                .block(up(head, TALL - 0.1), Vec3::X, Vec3::new(0.62, 0.16, 0.4));
            s.mat(Mat::LampPale)
                .block(up(head, TALL - 0.2), Vec3::X, Vec3::new(0.5, 0.05, 0.3));
        }
    }
}
