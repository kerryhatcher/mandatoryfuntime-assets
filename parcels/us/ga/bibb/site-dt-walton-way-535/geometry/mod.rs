//! The office building of Capricorn Records, 535 D.T. Walton Way: a plain front of stucco from the company's time over
//! older brick, one part of it low and one high, where the record company had its head office. It is closed.
//!
//! Places are the map's own. Heights are above the lab's floor, 103.0 m above sea level. Sources are in
//! `docs/research/capricorn-office.md`.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::city::{
    world::{
        facade::{Gap, brickwork, side},
        kit::{Model, wound},
        outdoors::bench,
        parcel::*,
    },
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &[],
    address: "535 D.T. Walton Way",
    evidence: &[
        Evidence {
            what: "The plan, the heights of the low and the high part, the brick pavement, the benches and the steps down at the south end",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "The front: stucco with its ledges, the doorway at the south end with brick steps, the marks of the letters, and at the north end the door in its slanted recess",
            known: Known::Seen,
            from: "Photos of October 2014 at nhpr.org and mercercluster.com, and one of 2020 at macon-newsroom.com; sizes scaled from the measured heights, to about 0.4 m",
        },
        Evidence {
            what: "The part of the front between those, the wall at the back and at the south, and whether the front looks the same today",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "Nothing of the inside is modelled: it was being cleared out for the climbing gym next door, and no picture or plan of it was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-280.0, 409.0),

    open_ground: true,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(low_part(), EAVES), (high_part(), TOP)],

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::RedPaver, &walk(0.0, 3.5), 2);
        s.lay(tile, Mat::Concrete, &walk(3.5, 3.8), 2);
    },
};

/// The front: where the gym ends, where the high part starts, and the south end.
const NORTH: Vec2 = Vec2::new(-266.45, 403.9);
const STEP: Vec2 = Vec2::new(-272.05, 412.45);
const SOUTH: Vec2 = Vec2::new(-275.5, 417.75);
const OUT: Vec2 = Vec2::new(0.837, 0.547);
const FOOT: f32 = 12.4;
const EAVES: f32 = 18.35;
const TOP: f32 = 21.3;
const ROOFS: [f32; 2] = [17.6, 20.7];
/// The steps down behind a low wall at the south end.
const WELL: [f32; 4] = [-280.4, 417.8, -275.9, 418.75];
const BENCHES: [Vec2; 3] = [
    Vec2::new(-265.0, 407.2),
    Vec2::new(-268.4, 412.2),
    Vec2::new(-271.8, 417.1),
];

fn low_part() -> Vec<[f32; 2]> {
    vec![
        [-288.6, 404.65],
        [-288.6, 412.4],
        [-286.5, 412.4],
        STEP.into(),
        NORTH.into(),
        [-282.7, 404.95],
    ]
}

fn high_part() -> Vec<[f32; 2]> {
    vec![[-290.4, 412.45], [-290.4, 417.5], SOUTH.into(), STEP.into()]
}

fn walk(near: f32, far: f32) -> Vec<[f32; 2]> {
    [
        SOUTH + OUT * near,
        NORTH + OUT * near,
        NORTH + OUT * far,
        SOUTH + OUT * far,
    ]
    .map(|p| p.to_array())
    .to_vec()
}

/// The height of the ground by the fronts of this building and the gym. The survey of the bare ground knows nothing of the
/// walls: it draws the hill behind them straight down to the street, which would bury the foot of the front and the
/// pavement by up to 1.5 m. The survey's own points on the pavement say how high that is.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let from = p - Vec2::new(-254.7, 385.9);
    let (along, out) = (from.dot(Vec2::new(-0.547, 0.837)), from.dot(OUT));
    if !(0.5..38.0).contains(&along) || !(-7.0..1.7).contains(&out) {
        return natural;
    }
    let points = [
        12.65, 12.74, 12.78, 12.86, 13.04, 13.13, 13.26, 13.42, 13.58, 13.71, 13.82, 13.86, 13.94, 13.99,
    ];
    let (i, t) = ((along / 3.0) as usize, (along / 3.0).fract());
    natural.min(points[i] + (points[i + 1] - points[i]) * t)
}

const CREAM: Ink = C(0xcbbd9d);
const STAIN: Ink = C(0x77736a);
const SHADE: Ink = C(0xa79c84);
const WHITE: Ink = C(0xd9d5c8);
const BROWN: Ink = C(0x35261f);
const DARK: Ink = C(0x17181a);
const BRICK: Ink = C(0x9a5038);
const OLD: Ink = C(0x8c4c3a);
const MEMBRANE: Ink = C(0xe2e0d8);
const IRON: Ink = C(0x2a2c2f);
/// What is left of the letters: green from the bronze, and grey.
static MARKS: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let (f, _) = side(SOUTH, STEP);
    let at = f.p(4.05, 0.0, 0.004);
    m.sign("CAPRICORN RECORDS", Mat::Sage, Vec2::new(at.x, at.z), 16.35, OUT, 0.036);
    m
});

fn low_front(s: &mut Scene) {
    let (f, long) = side(STEP, NORTH);
    // From the right: a post, the recess with the door, a wide field, and the same again.
    let recess = Gap::new(long - 2.45, 0.95, [FOOT, 16.55], 0.0);
    let other = Gap::new(long - 6.35, 0.95, [FOOT, 16.55], 0.0);
    brickwork(s, CREAM, f, [0.0, long], [FOOT, 17.2], 0.7, &[recess, other]);
    for w in [recess, other] {
        let (a, b, d) = (w.u - w.half, w.u + w.half, -0.68);
        slab(s, CREAM, f, [a, b], [FOOT, 16.55], [d - 0.05, d]);
        // Its left side slants in.
        let corners = [
            f.p(a, 13.6, -0.01),
            f.p(a + 0.35, 13.6, d + 0.01),
            f.p(a + 0.35, 16.55, d + 0.01),
            f.p(a, 16.55, -0.01),
        ];
        sheet3(s, SHADE, &corners, corners[0] + f.right * 50.0 + f.out * 50.0);
        slab(s, BROWN, f, [a + 0.5, a + 1.4], [13.75, 15.95], [d, d + 0.04]);
        slab(
            s,
            M(Mat::Steel),
            f,
            [a + 1.27, a + 1.33],
            [14.75, 14.81],
            [d + 0.04, d + 0.1],
        );
    }
    // The field between them is a little proud, and so are the post at the end and the brick along the foot.
    slab(
        s,
        SHADE,
        f,
        [other.u + 0.98, recess.u - 0.98],
        [16.5, 16.62],
        [0.0, 0.05],
    );
    for (u, d) in [
        ([long - 1.3, long - 0.75], 0.07),
        ([long - 0.75, long], 0.12),
        ([0.0, 1.2], 0.07),
    ] {
        slab(s, CREAM, f, u, [FOOT, 17.2], [0.0, d]);
    }
    slab(s, BRICK, f, [1.2, long - 1.3], [FOOT, 13.72], [0.0, 0.1]);
    for (y, d, paint) in [
        ([17.2, 17.6], 0.16, STAIN),
        ([17.6, 17.72], 0.26, STAIN),
        ([17.72, 18.25], 0.1, STAIN),
        ([18.25, EAVES], 0.18, C(0x5d5a53)),
    ] {
        slab(s, paint, f, [0.0, long], y, [-0.3, d]);
    }
    for (i, u) in [0.9, 2.3, 4.1, 5.0, 6.9, 8.6].into_iter().enumerate() {
        let tall = 0.25 + 0.12 * (i % 3) as f32;
        slab(
            s,
            C(0xaba28c),
            f,
            [u, u + 0.35],
            [17.2 - tall, 17.2],
            [0.0, if u < 1.2 { 0.076 } else { 0.006 }],
        );
    }
}

fn high_front(s: &mut Scene) {
    let (f, long) = side(SOUTH, STEP);
    let way = Gap::new(1.2, 0.6, [FOOT, 16.75], 0.0);
    brickwork(s, WHITE, f, [0.0, long], [FOOT, TOP], 0.75, &[way]);
    // The door stands back at the top of two brick steps, all glass in a dark frame.
    slab(s, BRICK, f, [0.6, 1.8], [FOOT, 14.42], [-0.72, 0.0]);
    slab(s, BRICK, f, [0.6, 1.8], [FOOT, 14.24], [0.0, 0.3]);
    slab(s, DARK, f, [0.6, 1.8], [14.42, 16.75], [-0.74, -0.7]);
    slab(s, M(Mat::Glass), f, [0.75, 1.65], [14.55, 16.6], [-0.7, -0.69]);
    slab(s, M(Mat::Steel), f, [1.52, 1.56], [15.1, 15.9], [-0.69, -0.64]);
    // The ledge over the ground floor, stained by the rain, and the edge of the roof.
    slab(s, WHITE, f, [0.0, long], [17.35, 17.55], [0.0, 0.14]);
    slab(s, STAIN, f, [0.0, long], [17.55, 17.62], [0.0, 0.16]);
    slab(s, WHITE, f, [0.0, long], [TOP, TOP + 0.08], [-0.4, 0.05]);
    slab(s, CREAM, f, [long - 0.3, long], [FOOT, 17.35], [0.0, 0.08]);
    for (u, y, tall) in [
        (2.4, 17.35, 0.3),
        (4.9, 17.35, 0.55),
        (6.0, 17.35, 0.35),
        (1.8, TOP, 0.4),
        (4.4, TOP, 0.7),
        (5.6, TOP, 0.45),
    ] {
        slab(s, C(0xb4b0a4), f, [u, u + 0.22], [y - tall, y], [0.0, 0.006]);
    }
    for i in 0..8 {
        let u = 2.55 + 0.42 * i as f32;
        slab(
            s,
            C(0x9db0a2),
            f,
            [u, u + 0.02],
            [16.18 - 0.09 * (1 + i * 5 % 4) as f32, 16.18],
            [0.0, 0.004],
        );
    }
}

fn draw(s: &mut Scene) {
    low_front(s);
    high_front(s);
    MARKS.draw(s);
    // The other walls are old brick: the south one, the back, and what shows over the low roof.
    let (south, long) = side(Vec2::new(-290.4, 417.5), SOUTH);
    slab(s, OLD, south, [0.0, long], [FOOT, TOP], [-0.35, 0.0]);
    slab(s, WHITE, south, [long - 0.5, long], [FOOT, TOP], [0.0, 0.02]);
    slab(s, WHITE, south, [0.0, long], [TOP, TOP + 0.08], [-0.38, 0.04]);
    for u in [3.0, 6.4, 9.8] {
        let w = Gap::new(u, 0.5, [18.5, 20.1], 0.0);
        slab(
            s,
            C(0x6f6a60),
            south,
            [w.u - w.half, w.u + w.half],
            [w.foot, w.top()],
            [0.0, 0.02],
        );
        slab(
            s,
            SHADE,
            south,
            [w.u - w.half - 0.06, w.u + w.half + 0.06],
            [w.foot - 0.12, w.foot],
            [0.0, 0.06],
        );
    }
    for (a, b, top) in [
        ([-290.4, 412.45], [-290.4, 417.5], TOP),
        ([-288.6, 404.65], [-288.6, 412.4], EAVES),
        ([-286.5, 412.4], [-288.6, 412.4], ROOFS[0]),
    ] {
        let (f, long) = side(a.into(), b.into());
        slab(s, OLD, f, [0.0, long], [FOOT, top], [-0.35, 0.0]);
    }
    let (over, long) = side(STEP, Vec2::new(-290.4, 412.45));
    slab(s, OLD, over, [0.0, long], [ROOFS[0], TOP], [-0.35, 0.0]);
    ink(s, MEMBRANE, |b| b.sheet(&wound(low_part()), ROOFS[0], true));
    ink(s, MEMBRANE, |b| b.sheet(&wound(high_part()), ROOFS[1], true));
    ink(s, C(0x5a4a3a), |b| {
        b.sheet(
            &wound(vec![
                [-275.4, 407.2],
                [-275.0, 410.6],
                [-272.4, 411.6],
                [-271.4, 407.6],
                [-273.6, 406.6],
            ]),
            ROOFS[0] + 0.02,
            true,
        )
    });
    for x in [-286.4, -284.2] {
        cube(
            s,
            IRON,
            [x - 0.06, x + 0.06],
            [ROOFS[0], ROOFS[0] + 0.14],
            [405.4, 412.0],
        );
    }
    cube(
        s,
        C(0x8b8f94),
        [-286.0, -284.6],
        [ROOFS[0] + 0.14, ROOFS[0] + 1.0],
        [408.6, 410.0],
    );
    // The low wall round the steps down, with a rail.
    let [x0, z0, x1, z1] = WELL;
    let foot = 13.0;
    for (x, z) in [
        ([x0, x1], [z1 - 0.2, z1]),
        ([x1 - 0.2, x1], [z0, z1 - 0.2]),
        ([x0, x0 + 0.2], [z0, z1 - 0.2]),
    ] {
        cube(s, STAIN, x, [foot, 14.95], z);
    }
    cube(s, DARK, [x0 + 0.2, x1 - 0.2], [foot, 14.2], [z0, z1 - 0.2]);
    let mut x = x0 + 0.3;
    while x < x1 - 0.2 {
        cube(s, IRON, [x - 0.01, x + 0.01], [14.95, 15.55], [z1 - 0.11, z1 - 0.09]);
        x += 0.14;
    }
    cube(s, IRON, [x0, x1], [15.55, 15.59], [z1 - 0.12, z1 - 0.08]);
    s.mat(Mat::FreshLeaf)
        .tuft(Vec3::new(x1 - 0.5, 14.9, z0 + 0.45), Vec3::new(0.4, 0.5, 0.35));
    for p in BENCHES {
        bench(s, p, OUT, Mat::Concrete);
    }
}
