//! 0 Poplar Street: a strip of lawn between the two old warehouses, with a hedge behind it, and the car park of the
//! Lofts that the hedge screens.
//!
//! Places are in the block coordinates of the map, read from the county's aerial photo of 2025. The lot itself is the
//! lawn; the car park belongs to 520 Martin Luther King Jr. Boulevard. Sources are in `docs/research/poplar-st-0.md`.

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
    address: "0 Poplar St",
    numbers: &["R081-0143"],
    evidence: &[
        Evidence {
            what: "Lines of the lawn, hedge, stalls, planted islands and cabinets",
            known: Known::Measured,
            from: "Traced over the Macon-Bibb County aerial photo of 2025, to about 0.2 m",
        },
        Evidence {
            what: "Heights of the hedge and the green cabinet",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018",
        },
        Evidence {
            what: "Which stalls have a car",
            known: Known::Seen,
            from: "The same aerial photo. They are what stood there on one day",
        },
        Evidence {
            what: "Height and make of the fence on the east side and of the light poles, seen only by their shadows",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "What the cabinets are, and the plants of the islands",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(455.0, 340.0),
    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: Vec::new,

    contents: draw,
    ground,
};

const LAWN: [f32; 4] = [428.3, 335.7, 467.2, 343.5];
const PARK: [f32; 4] = [448.4, 344.7, 468.2, 417.5];
/// The middle of the hedge, from the east end to where it turns to the building.
const HEDGE: [Vec2; 6] = [
    Vec2::new(468.2, 344.0),
    Vec2::new(452.0, 343.9),
    Vec2::new(437.0, 344.0),
    Vec2::new(434.4, 344.7),
    Vec2::new(433.1, 346.4),
    Vec2::new(432.9, 349.8),
];
const FENCE: [Vec2; 2] = [Vec2::new(468.45, 345.2), Vec2::new(468.45, 417.0)];
const POLES: [Vec2; 2] = [Vec2::new(468.0, 366.7), Vec2::new(468.0, 404.6)];
const TALL: f32 = 6.5;
/// Lines across the stalls: the first, and the space between them.
const FIRST: f32 = 351.1;
const STEP: f32 = 2.745;
const EAST: [f32; 2] = [463.2, 467.9];
const WEST: [f32; 2] = [450.0, 455.8];
/// Planted islands in the east row, and at its north end.
const ISLANDS: [[f32; 4]; 3] = [
    [463.0, 375.8, 468.0, 378.8],
    [463.0, 405.8, 468.0, 409.0],
    [463.4, 344.8, 468.0, 345.6],
];
/// Cabinets: the plan, the height, and the colour.
const CABINETS: [([f32; 4], f32, Mat); 3] = [
    ([464.0, 339.7, 464.8, 341.5], 1.0, Mat::Putty),
    ([464.1, 337.8, 465.0, 339.4], 0.35, Mat::Concrete),
    ([445.1, 347.4, 446.9, 349.5], 1.9, Mat::Sage),
];
/// The cars on each side, by z.
const CARS: [(f32, &[f32]); 2] = [
    (
        452.6,
        &[
            346.9, 349.6, 358.0, 363.5, 371.7, 379.8, 385.3, 388.0, 393.5, 407.5, 413.0,
        ],
    ),
    (465.4, &[352.5, 388.3, 394.0, 399.4, 415.6]),
];

fn hedge() -> impl Iterator<Item = (Vec2, Vec2)> {
    HEDGE.windows(2).map(|w| (w[0], w[1]))
}

fn cars() -> impl Iterator<Item = (Vec2, f32)> {
    CARS.into_iter().flat_map(|(x, all)| {
        all.iter()
            .enumerate()
            .map(move |(i, &z)| (Vec2::new(x, z), if i % 3 == 1 { 270.0 } else { 90.0 }))
    })
}

fn ground(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Concrete, &rect([428.3, 335.3, 467.4, 337.2]), 2);
    s.lay(tile, Mat::Lawn, &rect(LAWN), 4);
    s.lay(tile, Mat::Lawn, &rect([430.0, 343.5, 448.4, 352.4]), 1);
    s.lay(tile, Mat::Mulch, &rect([433.4, 343.5, 468.3, 344.65]), 2);
    s.lay(tile, Mat::Concrete, &rect([438.8, 351.4, 446.6, 352.6]), 2);
    s.lay(tile, Mat::Concrete, &rect(PARK), 1);
    s.lay(tile, Mat::Asphalt, &rect([449.95, 345.4, 468.1, PARK[3]]), 2);
    let line = |s: &mut Scene, [x0, x1]: [f32; 2], z: f32| {
        s.lay(tile, Mat::WhitePaint, &rect([x0, z - 0.05, x1, z + 0.05]), 3)
    };
    for k in -1..25 {
        let z = FIRST + STEP * k as f32;
        line(s, WEST, z);
        if ISLANDS.iter().all(|r| z < r[1] - 0.4 || z > r[3] + 0.4) {
            line(s, EAST, z);
        }
    }
    for i in 0..6 {
        let x = WEST[0] + 0.1 + 0.95 * i as f32;
        s.lay(
            tile,
            Mat::WhitePaint,
            &Model::band(Vec2::new(x, 397.85), Vec2::new((x + 1.9).min(WEST[1]), 400.2), 0.1),
            3,
        );
    }
    for z in [396.4, 401.8] {
        s.lay(tile, Mat::BlueCloth, &rect([454.7, z - 0.45, 455.6, z + 0.45]), 3);
    }
    for [x0, z0, x1, z1] in ISLANDS {
        s.lay(tile, Mat::Concrete, &rect([x0, z0, x1, z1]), 4);
        s.lay(tile, Mat::Mulch, &rect([x0 + 0.18, z0 + 0.18, x1 - 0.18, z1 - 0.18]), 5);
    }
}

fn draw(s: &mut Scene) {
    for (a, b) in hedge() {
        let count = (a.distance(b) / 0.75).ceil() as usize;
        for i in 0..count {
            let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
            let tall = 0.76 + 0.06 * s.random();
            s.mat(Mat::DarkLeaf)
                .tuft(up(p, tall * 0.9), Vec3::new(0.62, tall, 0.62));
        }
    }
    fence(s, &FENCE, 1.5, (0.14, 0.02), Mat::Metal);
    for (p, heading) in cars() {
        s.car(p.into(), heading);
    }
    for ([x0, z0, x1, z1], high, mat) in CABINETS {
        let p = Vec2::new(x0 + x1, z0 + z1) / 2.0;
        s.mat(Mat::Concrete)
            .block(up(p, 0.0), Vec3::X, Vec3::new(x1 - x0 + 0.3, 0.24, z1 - z0 + 0.3));
        s.mat(mat)
            .block(up(p, high / 2.0), Vec3::X, Vec3::new(x1 - x0, high, z1 - z0));
    }
    for p in POLES {
        s.mat(Mat::Concrete)
            .block(up(p, 0.2), Vec3::X, Vec3::new(0.45, 0.7, 0.45));
        s.mat(Mat::Metal)
            .block(up(p, TALL / 2.0), Vec3::X, Vec3::new(0.13, TALL - 0.4, 0.13));
        s.mat(Mat::Metal)
            .block(up(p - Vec2::X * 0.4, TALL - 0.12), Vec3::X, Vec3::new(1.0, 0.16, 0.36));
        s.mat(Mat::LampPale)
            .block(up(p - Vec2::X * 0.55, TALL - 0.22), Vec3::X, Vec3::new(0.5, 0.04, 0.28));
    }
}
