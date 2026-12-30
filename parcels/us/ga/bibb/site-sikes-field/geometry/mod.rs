//! Sikes Field at Mercer, for softball: the seats behind the plate with the press box over them, a dugout house on each side, the
//! field in clay and grass with its fence, the board and the masts.
//!
//! Its foul lines run along the axes of the map: the right one to the east and the left one to the south. `t` is how far out along a
//! line a place is, and `w` how far behind it. The frame `u`, `v` stands between them, with `v` to the outfield. Heights are above
//! the lab's floor, 103.0 m above sea level. Sources are in `notes/orthogeorgia-park.md` in the research cache.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3};

use super::{
    five_star_stadium::{
        beam,
        stands::{runs, words},
    },
    st_joseph_church::shapes::{
        Ink::{self, C},
        block, drum,
    },
};
use crate::{
    city::{
        Mat, Scene,
        world::{
            home::*,
            kit::{Model, wound},
            outdoors,
            parcel::*,
        },
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    address: "Sikes Field at the Skelton Complex, Macon University",
    evidence: &[
        Evidence {
            what: "Fence, dugouts, press box, masts and board: place and height; the ground",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 (flown 2019)",
        },
        Evidence {
            what: "Clay, track, grass, seats, walks and the yards for pitching",
            known: Known::Measured,
            from: "The county aerial photo of 2025",
        },
        Evidence {
            what: "Orange benches, press box with its awning and board, padded walls, scoreboard with its arch, dugouts of brick",
            known: Known::Seen,
            from: "Photos of Mercer's athletics pages, 2018 and 2023, and Google's 3D view",
        },
        Evidence {
            what: "Height and number of the rows, floors of the dugouts and the press box, and all that is inside them",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

/// Where the foul lines meet.
const PLATE: Vec2 = Vec2::new(-1148.6, 2067.0);
const HALF: f32 = std::f32::consts::FRAC_1_SQRT_2;
const U: Vec2 = Vec2::new(HALF, -HALF);
const V: Vec2 = Vec2::new(HALF, HALF);
/// The walk before the seats.
const WALK: f32 = 30.2;
/// The wall between it and the field: behind the plate, and behind the lines.
const FRONT: f32 = 7.5;
const SIDE: f32 = 8.9;
/// Where the seats end along the lines, and how far back their level goes.
const END: f32 = 13.6;
const BACK: f32 = 15.0;

fn at(u: f32, v: f32) -> Vec2 {
    PLATE + U * u + V * v
}
/// A place by a line: 1 is the one to the east.
fn arm(s: f32, t: f32, w: f32) -> Vec2 {
    at(s * (t + w) * HALF, (t - w) * HALF)
}
fn frame(p: Vec2) -> [f32; 2] {
    [(p - PLATE).dot(U), (p - PLATE).dot(V)]
}
fn lift(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, y, p.y)
}
fn way(v: Vec2) -> Vec3 {
    Vec3::new(v.x, 0.0, v.y)
}
fn turned(corners: Vec<Vec2>) -> Vec<[f32; 2]> {
    wound(corners.into_iter().map(Into::into).collect())
}
fn plan(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    turned(corners.iter().map(|&[u, v]| at(u, v)).collect())
}
fn strip(s: f32, [t0, t1]: [f32; 2], [w0, w1]: [f32; 2]) -> Vec<[f32; 2]> {
    turned(vec![arm(s, t0, w0), arm(s, t1, w0), arm(s, t1, w1), arm(s, t0, w1)])
}

/// The ground below the walk and the seats is kept under their floor.
pub fn level(p: Vec2, natural: f32) -> f32 {
    if p.distance_squared(PLATE) > 40.0 * 40.0 {
        return natural;
    }
    let [u, v] = frame(p);
    let (t, w) = ((u.abs() + v) * HALF, (u.abs() - v) * HALF);
    let d = (w - SIDE).max(-v - FRONT);
    if t < END && d > 0.0 && w < BACK - 0.1 && v > -14.4 {
        natural.min(if d < 1.4 { 28.9 } else { WALK - 0.15 })
    } else {
        natural
    }
}

const CLAPBOARD: Ink = C(0xd9dad4);
/// The press box, behind the middle seats.
static PRESS: Home = Home {
    at: [-1157.51, 2058.09, -45.0],
    floor: 31.6,
    coat: Coat {
        wall: CLAPBOARD,
        boards: Some(0.16),
        base: C(0xb9b6ae),
        trim: C(0xf0efe9),
        shutter: C(0x2a2d30),
        roof: C(0x6b7074),
        door: C(0x9a9f9d),
    },
    parts: &[Part::new([-3.4, 0.0, 3.4, 3.4], 2.7, 0.05, Crown::Flat(0.12))],
    walls: &[
        (
            On::Front(0.0),
            &[hole(
                Kind::Fixed([1, 1]),
                &[-2.4, -1.2, 0.0, 1.2, 2.4],
                0.52,
                [0.95, 2.05],
            )],
        ),
        (On::Left(-3.4), &[hole(Kind::Door, &[2.4], 0.47, [0.0, 2.15])]),
    ],
    porches: &[Porch {
        deck: [-4.9, 1.7, -3.4, 3.2],
        y: [-0.03, 2.5],
        beam: 0.12,
        over: 0.05,
        roof: Crown::Flat(0.0),
        post: Post::Square(0.05),
        posts: &[[-4.8, 1.8], [-4.8, 3.1]],
        rails: &[&[[-3.5, 1.76], [-4.84, 1.76], [-4.84, 3.14]]],
        steps: &[([-4.15, 3.2], On::Back(0.0), 1.1, Mat::Steel)],
        floor: Mat::Steel,
        ..Porch::EMPTY
    }],

    awnings: &[Awning {
        on: On::Front(0.0),
        span: [-3.3, 3.3],
        top: 2.62,
        down: 0.3,
        out: 0.75,
        edge: 0.16,
        ink: C(0xf5f5ef),
    }],
    envelope: Some(&Envelope {
        name: "sikes_press_box",
        storeys: &[[0.0, 2.45]],
        trim: C(0x8b9092),
        rooms: &[Section {
            level: 0,
            plan: [-3.4, 0.0, 3.4, 3.4],
        }],
    }),
    ..Home::EMPTY
};

/// The dugouts: long houses of brick, open to the field, with a room for gear at one end.
const DUGOUT: Home = Home {
    at: [0.0; 3],
    floor: 28.78,
    coat: Coat {
        wall: C(0x8c4a3a),
        boards: None,
        base: C(0x8c4a3a),
        trim: C(0xcfc6b2),
        shutter: C(0x2a2d30),
        roof: C(0x7b7d7c),
        door: C(0x3a3f43),
    },
    parts: &[Part::new([-7.6, 0.0, 7.6, 5.0], 2.9, 0.35, Crown::Hip(4.5))],
    walls: &[(On::Front(0.0), &[hole(Kind::Open, &[-5.4, -1.5, 2.4], 1.6, [0.0, 2.3])])],
    ..Home::EMPTY
};
const DUGOUT_ROOMS: Envelope = Envelope {
    name: "sikes_dugout",
    storeys: &[[0.0, 2.65]],
    trim: C(0x8b9092),
    rooms: &[
        Section {
            level: 0,
            plan: [-7.6, 0.0, 4.5, 5.0],
        },
        Section {
            level: 0,
            plan: [4.5, 0.0, 7.6, 5.0],
        },
    ],
};
/// Each has a name of its own, as its doors are named after it.
static EAST_ROOMS: Envelope = Envelope {
    name: "sikes_dugout_east",
    ..DUGOUT_ROOMS
};
static SOUTH_ROOMS: Envelope = Envelope {
    name: "sikes_dugout_south",
    ..DUGOUT_ROOMS
};
static EAST: Home = Home {
    at: [-1126.9, 2057.1, 0.0],
    envelope: Some(&EAST_ROOMS),
    ..DUGOUT
};
static SOUTH: Home = Home {
    at: [-1158.3, 2088.9, -90.0],
    envelope: Some(&SOUTH_ROOMS),
    ..DUGOUT
};
static HOMES: [&Home; 3] = [&PRESS, &EAST, &SOUTH];
static MODELS: LazyLock<[Model; 3]> = LazyLock::new(|| HOMES.map(|h| h.model()));
fn homes() -> impl Iterator<Item = (&'static Home, &'static Model)> {
    HOMES.into_iter().zip(MODELS.iter())
}

/// The rows: how many there are behind the plate and by the lines, where they start, and how deep and high each is.
const ROWS: [usize; 2] = [4, 5];
const FIRST: [f32; 2] = [9.8, 10.9];
const DEEP: f32 = 0.8;
const RISE: f32 = 0.3;
/// The blocks of benches: along the line, and behind the plate with room for the press box at the top row.
const BLOCKS: [[f32; 2]; 2] = [[-1.7, 3.0], [3.9, 8.6]];
const MIDDLE: [[f32; 2]; 3] = [[-6.0, -3.2], [-2.3, 2.3], [3.2, 6.0]];

/// The benches: both ends of the front of each row on the map, the way back, and the height of its floor.
fn rows() -> Vec<([Vec2; 2], Vec2, f32)> {
    let mut all = Vec::new();
    for (i, [a, b]) in MIDDLE.into_iter().enumerate() {
        for k in 0..ROWS[0] - usize::from(i == 1) {
            let v = -FIRST[0] - DEEP * k as f32;
            all.push(([at(a, v), at(b, v)], -V, WALK + RISE * (k + 1) as f32));
        }
    }
    for s in [-1.0, 1.0] {
        let back = arm(s, 0.0, 1.0) - PLATE;
        for [a, b] in BLOCKS {
            for k in 0..ROWS[1] {
                let w = FIRST[1] + DEEP * k as f32;
                all.push(([arm(s, a, w), arm(s, b, w)], back, WALK + RISE * (k + 1) as f32));
            }
        }
    }
    all
}

/// The fence round the field, from the eastern dugout to the southern one.
fn fence() -> Vec<Vec2> {
    const OUT: [[f32; 2]; 14] = [
        [45.5, 34.5],
        [45.0, 38.0],
        [42.0, 42.0],
        [36.0, 48.5],
        [30.0, 53.0],
        [20.0, 57.5],
        [10.0, 60.2],
        [0.0, 61.0],
        [-10.0, 60.2],
        [-20.0, 57.6],
        [-26.0, 55.5],
        [-36.0, 49.6],
        [-45.0, 42.0],
        [-50.0, 35.2],
    ];
    [arm(1.0, 31.0, 9.1), arm(1.0, 47.7, 8.8)]
        .into_iter()
        .chain(OUT.iter().map(|&[u, v]| at(u, v)))
        .chain([arm(-1.0, 31.0, 10.3)])
        .collect()
}
/// The wall before the seats, from one dugout to the other.
fn wall() -> [Vec2; 4] {
    let bend = SIDE * std::f32::consts::SQRT_2 - FRONT;
    [
        arm(-1.0, END, SIDE),
        at(-bend, -FRONT),
        at(bend, -FRONT),
        arm(1.0, END, SIDE),
    ]
}
static WHOLE: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| {
    turned(
        fence()
            .into_iter()
            .chain([arm(-1.0, 29.4, 9.7), arm(-1.0, 14.0, 9.7)])
            .chain(wall())
            .chain([arm(1.0, 14.0, 9.9), arm(1.0, 29.4, 9.9)])
            .collect(),
    )
});

/// Yards of concrete for pitching, behind the lines past the dugouts.
const YARDS: [(f32, [f32; 2], [f32; 2]); 2] = [(1.0, [29.9, 46.5], [9.4, 15.6]), (-1.0, [30.6, 38.6], [10.7, 15.4])];
/// The masts and the height of their heads.
const MASTS: [([f32; 2], f32); 5] = [
    ([-1138.1, 2053.2], 47.8),
    ([-1113.2, 2052.6], 46.9),
    ([-1089.0, 2089.0], 46.3),
    ([-1128.0, 2128.0], 46.4),
    ([-1160.9, 2102.3], 46.6),
];
/// The board: both ends in the frame, and from and to in height.
const BOARD: ([[f32; 2]; 2], [f32; 2]) = ([[40.6, 49.4], [36.4, 53.6]], [31.3, 34.6]);

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let bend = wall()[2];
    let [bu, _] = frame(bend);
    m.floor(
        plan(&[[-bu, -FRONT], [bu, -FRONT], [bu, -14.4], [-bu, -14.4]]),
        WALK,
        0.25,
        Mat::Concrete,
        Mat::Concrete,
    );
    for s in [-1.0, 1.0] {
        let side = turned(vec![
            at(s * (bu - 0.03), -FRONT),
            arm(s, END, SIDE),
            arm(s, END, BACK),
            at(s * 6.9, -14.4),
            at(s * (bu - 0.03), -14.4),
        ]);
        m.floor(side, WALK, 0.25, Mat::Concrete, Mat::Concrete);
    }
    for w in wall().windows(2) {
        let long = (w[1] - w[0]).normalize() * 0.08;
        m.solid(
            Mat::Charcoal,
            Model::band(w[0] - long, w[1] + long, 0.18),
            28.2,
            WALK + 0.85,
        );

        m.show(
            Mat::Charcoal,
            Model::band(w[0] - long, w[1] + long, 0.22),
            WALK + 0.85,
            WALK + 0.92,
        );
        m.edge(w[0], w[1], 0.16, WALK, WALK + 1.1);
    }
    for ([a, b], back, y) in rows() {
        // A foot board, which the next row laps over a little, and the riser under it.
        m.floor(
            turned(vec![a, b, b + back * (DEEP + 0.02), a + back * (DEEP + 0.02)]),
            y,
            0.05,
            Mat::Steel,
            Mat::Steel,
        );
        m.show(
            Mat::Steel,
            Model::band(a + back * 0.02, b + back * 0.02, 0.03),
            y - RISE,
            y - 0.05,
        );
    }
    // Rails behind the rows and at the ends of the level.
    for ([a, b], y) in rails() {
        m.edge(a, b, 0.08, WALK - 0.8, y + 1.1);
    }
    // Nobody gets under the higher rows from their ends, or under the level from the field.
    for [a, b] in MIDDLE {
        for u in [a, b] {
            m.edge(
                at(u, -10.5),
                at(u, -FIRST[0] - DEEP * ROWS[0] as f32),
                0.06,
                WALK,
                WALK + 1.7,
            );
        }
    }
    for s in [-1.0, 1.0] {
        m.edge(arm(s, END, SIDE), arm(s, END, BACK), 0.1, 28.0, WALK - 0.1);
    }
    // The ground behind the dugouts lies close under their eaves.
    for home in [&EAST, &SOUTH] {
        let site = home.site();
        for (a, b) in [
            ([-8.0, 1.0], [-8.0, 5.4]),
            ([-8.0, 5.4], [8.0, 5.4]),
            ([8.0, 5.4], [8.0, 1.0]),
        ] {
            m.edge(site.at(a[0], a[1]), site.at(b[0], b[1]), 0.1, 28.0, 31.7);
        }
    }
    // The dugouts have a padded rail before their openings, with ways out at its ends.
    for (home, [u0, u1]) in [(&EAST, [-6.6, 3.0]), (&SOUTH, [-6.6, 3.0])] {
        let site = home.site();
        let (a, b) = (site.at(u0, -0.75), site.at(u1, -0.75));

        m.solid(Mat::Charcoal, Model::band(a, b, 0.14), 29.62, 29.78);
        m.edge(a, b, 0.12, 28.5, 29.75);
        for i in 0..=5 {
            let p = a.lerp(b, 0.01 + 0.98 * i as f32 / 5.0);
            m.show(Mat::Charcoal, outdoors::round(p, 0.04, 6), 28.5, 29.62);
        }
    }
    for w in fence().windows(2) {
        for (a, b) in outdoors::pieces(w, 6.0) {
            let long = (b - a).normalize() * 0.05;
            let [low, high] = [map::ground(a).min(map::ground(b)), map::ground(a).max(map::ground(b))];
            m.solid(
                Mat::Charcoal,
                Model::band(a - long, b + long, 0.14),
                low - 0.4,
                high + 1.8,
            );

            m.show(
                Mat::Charcoal,
                Model::band(a - long, b + long, 0.18),
                high + 1.8,
                high + 1.87,
            );
        }
    }
    for ([x, z], _) in MASTS {
        let p = Vec2::new(x, z);
        m.solid(
            Mat::Steel,
            outdoors::round(p, 0.24, 12),
            map::ground(p) - 0.6,
            map::ground(p) + 3.0,
        );
    }
    for (a, b) in nets() {
        m.edge(
            a,
            b,
            0.08,
            map::ground(a).min(map::ground(b)) - 0.3,
            map::ground(a).max(map::ground(b)) + 1.8,
        );
    }
    let [a, b] = BOARD.0.map(|[u, v]| at(u, v));
    for f in [0.12, 0.88] {
        let p = a.lerp(b, f);
        m.solid(
            Mat::Metal,
            outdoors::round(p, 0.14, 8),
            map::ground(p) - 0.6,
            BOARD.1[0],
        );
    }
    for s in [-1.0, 1.0] {
        let p = arm(s, 59.0, 0.0);
        m.solid(
            Mat::Yellow,
            outdoors::round(p, 0.08, 8),
            map::ground(p) - 0.4,
            map::ground(p) + 6.0,
        );
    }
    m
});

/// Rails, with the height of what they stand on: behind each block, and at the ends of the level that lie over the ground.
fn rails() -> Vec<([Vec2; 2], f32)> {
    let mut all = Vec::new();
    for s in [-1.0, 1.0] {
        let top = WALK + RISE * ROWS[1] as f32;
        let w = FIRST[1] + DEEP * ROWS[1] as f32 + 0.05;
        for [a, b] in BLOCKS {
            all.push(([arm(s, a, w), arm(s, b, w)], top));
            all.push(([arm(s, b + 0.03, w - 3.3), arm(s, b + 0.03, w)], top - 0.6));
            all.push(([arm(s, a - 0.03, w - 3.3), arm(s, a - 0.03, w)], top - 0.6));
        }
        let v = -FIRST[0] - DEEP * ROWS[0] as f32 - 0.05;
        all.push(([at(s * 3.95, v), at(s * 6.0, v)], WALK + RISE * ROWS[0] as f32));
    }
    all.push((
        [arm(-1.0, END - 0.1, SIDE + 0.1), arm(-1.0, END - 0.1, BACK - 0.05)],
        WALK,
    ));
    all.push(([arm(-1.0, 8.7, BACK - 0.05), arm(-1.0, END - 0.1, BACK - 0.05)], WALK));
    all
}

/// The fences of wire round the yards for pitching, each open at the end nearer to the plate.
fn nets() -> impl Iterator<Item = (Vec2, Vec2)> {
    YARDS.into_iter().flat_map(|(side, [t0, t1], [w0, w1])| {
        [
            (arm(side, t0 + 1.6, w1), arm(side, t1, w1)),
            (arm(side, t1, w1), arm(side, t1, w0 + 0.2)),
        ]
    })
}

static DETAIL: Detail = Detail {
    at: PLATE,
    open_ground: true,

    cellars: || homes().flat_map(|(h, _)| h.cellars()).collect(),
    doors: || homes().flat_map(|(h, _)| h.doors()).collect(),

    tops: || homes().flat_map(|(h, _)| h.tops()).collect(),

    contents: |s| {
        MODEL.draw(s);
        draw(s);
        for (h, m) in homes() {
            h.draw(s, m);
        }
    },
    ground: |s, tile| {
        homes().for_each(|(h, _)| h.ground(s, tile));
        paint(s, tile);
    },
};

fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RedPaver, &WHOLE, 2);
    let grass: Vec<Vec2> = [
        [20.6, 12.4],
        [44.0, 36.6],
        [41.0, 40.4],
        [34.6, 47.0],
        [28.6, 51.4],
        [19.0, 55.6],
        [9.6, 58.0],
        [0.0, 58.8],
        [-9.6, 58.0],
        [-19.0, 55.6],
        [-25.0, 53.4],
        [-34.6, 47.6],
        [-43.4, 40.2],
        [-47.4, 34.8],
        [-21.4, 12.4],
        [0.0, 6.0],
    ]
    .iter()
    .map(|&[u, v]| at(u, v))
    .collect();
    s.lay(tile, Mat::Lawn, &turned(grass), 3);
    // The clay, on 18.2 m round the plate of the pitcher.
    let mut clay: Vec<Vec2> = (0..=28)
        .map(|i| {
            let a = (5.0 + 170.0 * i as f32 / 28.0_f32).to_radians();
            at(a.cos() * 18.2, 13.1 + a.sin() * 18.2)
        })
        .collect();
    clay.extend(
        [
            [-21.4, 12.4],
            [-8.4, -2.6],
            [-3.0, -4.2],
            [3.0, -4.2],
            [8.4, -2.6],
            [20.6, 12.4],
        ]
        .iter()
        .map(|&[u, v]| at(u, v)),
    );
    s.lay(tile, Mat::Coral, &turned(clay), 4);
    for (side, far) in [(1.0, 58.0), (-1.0, 60.0)] {
        s.lay(tile, Mat::WhitePaint, &strip(side, [0.6, far], [-0.08, 0.0]), 5);
        s.lay(tile, Mat::WhitePaint, &strip(side, [17.9, 18.29], [-0.42, -0.02]), 6);
    }
    s.lay(
        tile,
        Mat::WhitePaint,
        &plan(&[[-0.22, 0.42], [0.22, 0.42], [0.22, 0.2], [0.0, 0.0], [-0.22, 0.2]]),
        6,
    );
    s.lay(
        tile,
        Mat::WhitePaint,
        &plan(&[[-0.3, 13.1], [0.3, 13.1], [0.3, 13.25], [-0.3, 13.25]]),
        6,
    );
    s.lay(
        tile,
        Mat::WhitePaint,
        &plan(&[[0.0, 25.6], [0.27, 25.87], [0.0, 26.14], [-0.27, 25.87]]),
        6,
    );
    // The letters behind the plate, read from the seats.
    s.signage(|s| {
        for (i, c) in "U".chars().enumerate() {
            for (row, [from, to]) in runs(c) {
                let u = |x: usize| 1.55 - (i as f32 * 6.0 + x as f32) * 0.28;
                let v = -6.6 + (6.0 - row as f32) * 0.28;
                s.lay(
                    tile,
                    Mat::WhitePaint,
                    &plan(&[[u(from), v], [u(to), v], [u(to), v + 0.28], [u(from), v + 0.28]]),
                    5,
                );
            }
        }
    });
    for (side, t, w) in YARDS {
        s.lay(tile, Mat::Concrete, &strip(side, t, w), 3);
    }
    // The walk from the car park, and the pads behind the fence.
    s.lay_path(
        tile,
        Mat::Concrete,
        &[
            at(7.0, -18.6),
            arm(1.0, 2.0, 16.2),
            arm(1.0, 13.0, 16.2),
            arm(1.0, 47.0, 16.6),
        ],
        2.0,
        3,
    );
    s.lay(tile, Mat::Concrete, &strip(1.0, [9.0, 13.6], [14.9, 16.4]), 3);
    for [u, v] in [[11.0, 62.6], [23.4, 58.8]] {
        s.lay(
            tile,
            Mat::Coral,
            &plan(&[
                [u - 2.7, v - 2.4],
                [u + 2.7, v - 2.6],
                [u + 2.9, v + 2.4],
                [u - 2.5, v + 2.6],
            ]),
            3,
        );
    }
}

fn draw(s: &mut Scene) {
    let steel = C(0x9aa1a5);
    // Benches of orange boards on frames, one to each row.
    for ([a, b], back, y) in rows() {
        let middle = (a + b) / 2.0 + back * 0.5;

        block(
            s,
            C(0xf5f5ef),
            lift(middle, y + 0.42),
            way((b - a).normalize()),
            Vec3::new(a.distance(b) - 0.36, 0.05, 0.28),
        );
        for i in 0..=2 {
            let p = a.lerp(b, 0.08 + 0.42 * i as f32) + back * 0.5;
            beam(s, steel, lift(p, y), lift(p, y + 0.4), 0.05, 0.05);
        }
    }
    for ([a, b], y) in rails() {
        for h in [0.4, 0.75, 1.1] {
            beam(s, steel, lift(a, y + h), lift(b, y + h), 0.045, 0.045);
        }
        for i in 0..=2 {
            let p = a.lerp(b, i as f32 / 2.0);
            beam(s, steel, lift(p, WALK), lift(p, y + 1.1), 0.045, 0.045);
        }
    }
    // Black posts before the seats hold up the net.
    let posts = wall();
    for w in posts.windows(2) {
        beam(s, C(0x23272b), lift(w[0], 38.0), lift(w[1], 38.0), 0.03, 0.03);
    }
    for p in posts {
        beam(s, C(0x23272b), lift(p, 31.0), lift(p, 38.1), 0.16, 0.16);
    }
    // The board on the roof of the press box.
    let top = PRESS.floor + 2.85;
    let on = |u: f32, y: f32, by: f32| lift(at(u, -12.6 + by), y);
    block(
        s,
        C(0x22262a),
        on(0.0, top + 0.7, 0.0),
        way(U),
        Vec3::new(6.0, 1.3, 0.08),
    );
    for u in [-2.92, 2.92] {
        block(
            s,
            C(0xf5f5ef),
            on(u, top + 0.7, 0.05),
            way(U),
            Vec3::new(0.1, 1.3, 0.04),
        );
    }

    words(
        s,
        C(0xf2f0ea),
        "MACON",
        on(-1.65, top + 0.72, 0.06),
        way(U),
        Vec3::Y,
        0.058,
    );
    words(s, C(0xf5f5ef), "U", on(0.0, top + 0.72, 0.06), way(U), Vec3::Y, 0.08);
    words(
        s,
        C(0xf2f0ea),
        "SOFTBALL",
        on(1.72, top + 0.72, 0.06),
        way(U),
        Vec3::Y,
        0.046,
    );
    for ([x, z], tall) in MASTS {
        let p = Vec2::new(x, z);
        let inward = (at(0.0, 22.0) - p).normalize();
        let aside = inward.perp();
        drum(s, steel, [x, z], (map::ground(p) + 3.0, 0.24), (tall, 0.12), 10, 0.0);
        for row in 0..2 {
            let high = tall - 1.2 + row as f32 * 1.1;
            beam(
                s,
                steel,
                lift(p - aside * 1.7, high),
                lift(p + aside * 1.7, high),
                0.1,
                0.1,
            );
            for i in 0..4 {
                let q = p + aside * (-1.5 + i as f32);
                beam(
                    s,
                    C(0xc9cfd2),
                    lift(q + inward * 0.1, high + 0.3),
                    lift(q + inward * 0.5, high + 0.12),
                    0.5,
                    0.5,
                );
                beam(
                    s,
                    C(0xf6f3e6),
                    lift(q + inward * 0.5, high + 0.12),
                    lift(q + inward * 0.52, high + 0.11),
                    0.44,
                    0.44,
                );
            }
        }
    }
    // The board behind the fence: the count over the runs, and an arch with the name.
    let (ends, [low, high]) = BOARD;
    let [a, b] = ends.map(|[u, v]| at(u, v));
    let long = (b - a).normalize();
    let toward = if long.perp().dot(PLATE - a) > 0.0 {
        long.perp()
    } else {
        -long.perp()
    };
    let right = Vec3::Y.cross(way(toward)).normalize();
    let middle = (a + b) / 2.0;
    let wide = a.distance(b);
    block(
        s,
        C(0x1d2124),
        lift(middle, (low + high) / 2.0),
        way(long),
        Vec3::new(wide, high - low, 0.4),
    );
    let on = |x: f32, y: f32| lift(middle, y) + right * x + way(toward) * 0.23;
    words(
        s,
        C(0xf2f0ea),
        "BALL  STRIKE  OUT",
        on(0.0, high - 0.4),
        right,
        Vec3::Y,
        0.048,
    );
    words(
        s,
        C(0xf2f0ea),
        "1 2 3 4 5 6 7",
        on(0.4, high - 1.0),
        right,
        Vec3::Y,
        0.045,
    );
    for y in [high - 1.6, high - 2.3] {
        for i in 0..9 {
            block(
                s,
                C(0x060708),
                on(-1.6 + i as f32 * 0.5, y),
                way(long),
                Vec3::new(0.34, 0.5, 0.03),
            );
        }
    }
    for i in 0..10 {
        let q = |i: usize| {
            let x = wide * (i as f32 / 10.0 - 0.5);
            lift(middle, high + 0.75 - 0.5 * (2.0 * x / wide).powi(2)) + right * x
        };

        beam(s, C(0xf5f5ef), q(i), q(i + 1), 0.9, 0.12);
    }
    words(
        s,
        C(0xf2f0ea),
        "SIKES FIELD",
        lift(middle, high + 0.62) + way(toward) * 0.08,
        right,
        Vec3::Y,
        0.068,
    );
    // Fences of wire round the yards for pitching.
    for (p, q) in nets() {
        let count = (p.distance(q) / 2.4).ceil() as usize;
        for i in 0..=count {
            let r = p.lerp(q, i as f32 / count as f32);
            beam(
                s,
                steel,
                lift(r, map::ground(r)),
                lift(r, map::ground(r) + 1.8),
                0.05,
                0.05,
            );
        }
        beam(
            s,
            steel,
            lift(p, map::ground(p) + 1.8),
            lift(q, map::ground(q) + 1.8),
            0.04,
            0.04,
        );
    }
}
