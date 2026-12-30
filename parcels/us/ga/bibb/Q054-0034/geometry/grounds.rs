//! The grounds: the drive of two strips with brick between, the lawn under the pines, the bed with the lamp post, the paved
//! court, the stepping stones, walls and arbor behind, and the red workshop and shed. Places are `[u, v]` of `SITE` unless
//! they are on the map.

use super::{
    runs::{
        Fill::{self, Glass},
        Hole, Kind, Leaf, Run, Side, spans,
    },
    *,
};
use crate::city::world::furniture::chair;
use outdoors::shrub;

/// The corners of the lot, on the map.
pub const LOT: [[f32; 2]; 4] = [
    [-2511.8, -3044.1],
    [-2530.3, -3059.9],
    [-2587.1, -2996.4],
    [-2562.0, -2977.6],
];

/// The surveyed ground every five metres from here. The bank behind the northern corner of the house is steeper than the
/// grid can show, so it starts a little further from the wall.
const CORNER: Vec2 = Vec2::new(-2590.0, -3060.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 17]; 17] = [
    [46.50, 46.34, 46.00, 45.54, 45.20, 44.80, 44.52, 44.32, 43.74, 43.11, 42.41, 42.45, 41.68, 41.13, 40.24, 36.88, 36.77],
    [46.14, 46.24, 45.74, 45.37, 45.10, 44.71, 43.96, 43.28, 42.81, 42.50, 42.35, 42.39, 41.57, 41.10, 39.51, 36.90, 36.78],
    [45.58, 45.32, 45.20, 45.07, 44.66, 43.68, 42.72, 42.70, 42.49, 42.43, 42.41, 41.49, 41.19, 40.71, 38.77, 36.87, 36.77],
    [45.06, 44.86, 44.50, 44.13, 43.05, 42.77, 42.64, 42.56, 42.45, 42.49, 41.94, 41.39, 40.97, 40.53, 40.00, 38.04, 37.05],
    [44.40, 44.50, 43.89, 43.01, 42.88, 42.76, 42.69, 42.42, 42.46, 42.10, 41.11, 40.98, 40.67, 40.42, 39.82, 39.43, 38.57],
    [43.65, 43.87, 42.98, 42.96, 42.74, 42.80, 42.36, 42.21, 42.47, 40.97, 41.20, 40.61, 40.17, 39.93, 39.56, 38.93, 38.15],
    [43.17, 42.63, 42.52, 42.95, 42.79, 42.87, 41.89, 42.00, 40.54, 40.41, 40.30, 39.89, 39.71, 39.53, 38.93, 38.43, 38.11],
    [42.69, 42.39, 42.38, 42.32, 41.33, 41.56, 40.90, 40.09, 39.64, 39.88, 39.80, 39.68, 39.74, 38.89, 38.51, 37.64, 37.59],
    [41.94, 41.94, 42.18, 42.29, 41.20, 41.27, 39.30, 39.49, 39.44, 39.39, 39.36, 39.34, 39.25, 38.45, 37.80, 37.81, 37.48],
    [41.30, 41.22, 40.95, 41.18, 40.75, 39.46, 39.48, 39.49, 39.50, 39.38, 39.28, 39.13, 38.78, 38.10, 37.80, 37.39, 36.93],
    [40.57, 40.52, 40.25, 40.17, 39.90, 39.42, 39.47, 39.44, 39.40, 39.37, 39.31, 38.52, 38.00, 37.81, 37.22, 37.01, 36.72],
    [39.64, 39.79, 39.57, 39.67, 39.23, 39.25, 39.14, 39.07, 39.45, 39.44, 39.14, 37.82, 37.50, 37.38, 36.12, 36.32, 36.33],
    [38.97, 38.99, 39.07, 38.91, 38.85, 38.82, 38.82, 39.12, 39.16, 39.17, 37.65, 37.33, 37.13, 36.87, 36.01, 35.97, 35.91],
    [38.22, 38.43, 38.22, 38.11, 38.41, 38.67, 38.63, 38.74, 38.65, 38.56, 37.26, 36.97, 36.15, 36.09, 35.96, 35.91, 35.67],
    [37.58, 37.76, 37.59, 37.70, 37.80, 38.09, 38.05, 37.88, 37.26, 36.97, 36.62, 36.65, 36.35, 36.02, 35.95, 35.71, 35.30],
    [37.12, 36.96, 36.99, 37.27, 37.31, 37.20, 37.10, 37.19, 37.03, 36.89, 36.38, 35.90, 35.79, 35.64, 35.51, 35.52, 35.00],
    [36.86, 36.81, 36.55, 36.65, 36.91, 36.76, 36.75, 36.79, 36.59, 36.19, 36.01, 35.75, 35.53, 35.33, 35.34, 35.03, 34.29],
];

/// The height of a point of the ground grid, which is `natural` away from here. The road keeps its own.
pub fn level(p: Vec2, natural: f32) -> f32 {
    let [a, b] = [LOT[2], LOT[3]].map(Vec2::from);
    if (b - a).perp_dot(p - a) > 0.0 {
        natural
    } else {
        outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
    }
}

fn on_map(places: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(places.iter().map(|&[u, v]| at(u, v).to_array()).collect())
}

/// The drive: its left and its right edge from the street to the carport, and the apron before the porch.
const DRIVE: [[f32; 3]; 5] = [
    [-10.4, -7.4, -36.0],
    [-10.2, -7.3, -30.0],
    [-9.7, -6.7, -20.0],
    [-9.4, -6.3, -14.0],
    [-9.7, -5.8, -6.0],
];
/// The bed with the lamp post, in the turn between the drive and the porch.
const BED: ([f32; 2], f32) = ([-3.2, -8.3], 1.45);
const APRON: [[f32; 2]; 9] = [
    [-6.6, -14.4],
    [-3.2, -13.8],
    [-0.2, -12.0],
    [0.6, -9.4],
    [0.5, -6.05],
    [-0.9, -6.05],
    [-1.2, -10.0],
    [-3.2, -11.3],
    [-6.3, -10.6],
];
/// The red tiles of the court, the pads at the bedrooms' doors, and the patio behind.
const COURT: [f32; 4] = [4.3, -1.67, 9.95, 2.0];
const PADS: [[f32; 4]; 3] = [[2.1, 8.1, 5.1, 9.5], [-4.4, 8.1, -2.7, 9.2], [-8.6, 8.1, -5.6, 9.4]];
const PATIO: ([f32; 2], f32) = ([-0.6, 12.3], 1.9);
/// The stones one steps on: from the court round the back to the workshop.
const WAY: [[f32; 2]; 8] = [
    [8.7, 2.6],
    [8.7, 6.0],
    [8.6, 9.4],
    [5.6, 10.6],
    [2.0, 12.4],
    [1.7, 16.0],
    [1.4, 23.0],
    [0.4, 28.6],
];
/// The stone wall behind the house, along the foot of the slope, with a gap for the path.
const WALL: [&[[f32; 2]]; 2] = [
    &[[-6.4, 14.4], [-4.6, 15.0], [-2.6, 15.3], [0.6, 15.3]],
    &[[2.7, 15.2], [4.6, 15.5], [7.4, 16.2]],
];
/// The round bed in that wall.
const ROUND: ([f32; 2], f32) = ([-3.6, 16.6], 1.25);
/// The low stone wall at the open side of the court.
const SCREEN: [f32; 4] = [9.95, -1.62, 10.3, 1.6];
/// The two ends of the arbor on the way behind.
const ARBOR: [[f32; 2]; 4] = [[7.75, 4.0], [9.65, 4.0], [7.75, 5.4], [9.65, 5.4]];

pub fn paint(s: &mut Scene, tile: IVec2) {
    // Needles and ivy under the trees, and the lawns before and behind the house.
    s.lay(tile, Mat::Mulch, &wound(LOT.to_vec()), 1);
    s.lay(
        tile,
        Mat::Lawn,
        &on_map(&[
            [-6.4, -20.0],
            [4.0, -19.0],
            [10.5, -14.0],
            [12.0, -8.0],
            [10.6, -6.4],
            [-6.0, -6.4],
        ]),
        2,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &on_map(&[
            [-7.6, 9.2],
            [7.0, 9.2],
            [9.0, 14.4],
            [2.6, 15.0],
            [-4.6, 14.6],
            [-7.0, 13.8],
        ]),
        2,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &on_map(&[[-4.6, 19.0], [7.0, 18.6], [8.0, 28.0], [-4.0, 29.0]]),
        2,
    );
    s.lay(
        tile,
        Mat::Ivy,
        &on_map(&[[7.4, 2.4], [7.9, 2.4], [7.9, 8.4], [7.4, 8.4]]),
        3,
    );
    s.lay(
        tile,
        Mat::Ivy,
        &on_map(&[[9.7, 2.4], [12.6, 1.0], [12.8, 11.0], [9.7, 10.4]]),
        3,
    );
    s.lay(
        tile,
        Mat::Ivy,
        &on_map(&[[-12.4, 2.4], [-9.6, 2.4], [-9.2, 9.6], [-11.6, 13.0]]),
        3,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &on_map(&[[3.4, -6.1], [9.6, -6.1], [9.2, -7.4], [6.4, -8.1], [3.8, -7.5]]),
        3,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &on_map(&[[-5.75, 0.12], [-1.05, 0.12], [-1.05, 1.98], [-5.75, 1.98]]),
        3,
    );
    for (p, r) in [([2.2, -18.1], 1.7), ([-2.75, -15.8], 1.0), (ROUND.0, ROUND.1)] {
        s.lay(tile, Mat::Mulch, &wound(outdoors::round(at(p[0], p[1]), r, 14)), 3);
    }
    // The apron, and the drive: strips of concrete, whole near the street, and brick between them further up.
    s.lay(tile, Mat::Concrete, &on_map(&APRON), 4);
    for w in DRIVE.windows(2) {
        let ([a0, a1, v0], [b0, b1, v1]) = (w[0], w[1]);
        s.lay(
            tile,
            Mat::Concrete,
            &on_map(&[[a0, v0], [a1, v0], [b1, v1], [b0, v1]]),
            4,
        );
        if v0 > -31.0 {
            let part = |a: f32, b: f32, t: f32| a + (b - a) * t;
            let start = if v0 < -29.0 { 0.45 } else { 0.0 };
            let (c0, c1, c) = (part(a0, b0, start), part(a1, b1, start), part(v0, v1, start));
            s.lay(
                tile,
                Mat::RedPaver,
                &on_map(&[
                    [part(c0, c1, 0.33), c],
                    [part(c0, c1, 0.67), c],
                    [part(b0, b1, 0.67), v1],
                    [part(b0, b1, 0.33), v1],
                ]),
                5,
            );
        }
    }
    s.lay(
        tile,
        Mat::Mulch,
        &wound(outdoors::round(at(BED.0[0], BED.0[1]), BED.1, 18)),
        5,
    );
    s.lay(
        tile,
        Mat::Cobble,
        &wound(outdoors::round(at(PATIO.0[0], PATIO.0[1]), PATIO.1, 18)),
        3,
    );
    // The stepping stones.
    let mut dice = Dice(1960);
    for w in WAY.windows(2) {
        let (a, b) = (at(w[0][0], w[0][1]), at(w[1][0], w[1][1]));
        let count = (a.distance(b) / 0.72).round().max(1.0) as usize;
        for i in 0..count {
            let p = a.lerp(b, i as f32 / count as f32) + Vec2::new(dice.roll() - 0.5, dice.roll() - 0.5) * 0.16;
            let turn = dice.roll() * 6.0;
            let stone: Vec<_> = (0..7)
                .map(|k| {
                    let t = turn + k as f32 * std::f32::consts::TAU / 7.0;
                    (p + Vec2::new(t.cos(), t.sin()) * (0.24 + 0.08 * dice.roll())).to_array()
                })
                .collect();
            s.lay(
                tile,
                if dice.roll() < 0.5 { Mat::PaintGrey } else { Mat::Stone },
                &wound(stone),
                5,
            );
        }
    }
}

/// Shrubs: places, how large, and their leaves. The red ones are azaleas and a maple in the aerial photo.
fn shrubs() -> Vec<([f32; 2], f32, Mat)> {
    let (dark, fresh, ivy, red) = (Mat::DarkLeaf, Mat::FreshLeaf, Mat::Ivy, Mat::RedLeaf);
    let mut all = vec![
        // In the bed with the lamp, and at the open north court.
        ([-4.1, -8.6], 0.3, ivy),
        ([-2.4, -7.7], 0.32, fresh),
        ([-2.5, -9.0], 0.3, ivy),
        ([-3.9, -7.6], 0.28, fresh),
        ([-5.0, 1.35], 0.42, dark),
        ([-3.9, 1.4], 0.36, fresh),
        ([-2.9, 1.35], 0.45, dark),
        ([-1.8, 1.4], 0.36, fresh),
        // Along the bank and the neighbour's drive.
        ([-11.3, -3.4], 0.75, dark),
        ([-11.4, -0.9], 0.85, dark),
        ([-11.7, 1.9], 0.8, fresh),
        ([-12.0, 4.6], 0.95, dark),
        ([-11.6, 7.4], 0.9, dark),
        ([-11.2, 10.4], 0.85, fresh),
        ([-12.6, -7.6], 0.7, dark),
        ([-11.7, -18.6], 0.7, fresh),
        ([-12.4, -21.4], 0.8, red),
        ([-12.0, -24.4], 0.7, dark),
        ([-11.8, -27.0], 0.65, red),
        // On the south side, under the trees.
        ([12.4, -4.6], 0.8, red),
        ([13.0, -1.8], 0.75, red),
        ([12.0, 1.8], 0.6, dark),
        ([12.4, 9.4], 0.75, dark),
        ([11.0, 12.4], 0.7, fresh),
        ([13.4, -9.0], 0.8, dark),
        ([12.4, -12.6], 0.7, fresh),
        // On the slope behind the wall.
        ([-5.6, 16.4], 0.65, dark),
        ([-1.2, 17.0], 0.6, fresh),
        ([3.9, 17.0], 0.7, dark),
        ([6.0, 17.8], 0.7, red),
        ([8.6, 17.4], 0.75, dark),
        ([-7.6, 18.4], 0.8, dark),
        ([-7.9, 11.8], 0.6, red),
        (ROUND.0, 0.55, dark),
        ([ROUND.0[0] - 0.7, ROUND.0[1] + 0.4], 0.36, fresh),
        ([ROUND.0[0] + 0.7, ROUND.0[1] + 0.4], 0.36, red),
        ([-3.6, 32.4], 0.8, dark),
        ([-3.4, 26.4], 0.7, fresh),
        ([9.6, 27.0], 0.8, dark),
        ([10.2, 22.0], 0.75, fresh),
    ];
    // The hedge of two heights before the living room.
    all.extend((0..6).map(|i| ([4.0 + 0.95 * i as f32, -6.95], 0.6, dark)));
    all.extend((0..5).map(|i| ([4.3 + 0.8 * i as f32, -7.75], 0.42, dark)));
    all
}

const LAMP: [f32; 2] = [-3.2, -8.3];
/// The stump and the slabs of stone by the drive.
const STUMP: [f32; 2] = [-4.4, -21.5];

/// The workshop: its own places, with `u` to the right along its front.
static SHOP: LazyLock<Site> = LazyLock::new(|| Site::new(-2542.3, -3037.2, 37.7));
const SHOP_SIZE: [f32; 2] = [5.56, 4.55];
const SHOP_FLOOR: f32 = 41.4;
const SHOP_EAVE: f32 = 43.75;
const SHOP_RIDGE: f32 = 44.9;
/// The shed of the 1970s.
const SHED: [f32; 4] = [4.4, 31.2, 7.0, 34.2];

const RED: Ink = C(0x7d2f26);
const JALOUSIE: [f32; 2] = [SHOP_FLOOR + 1.05, SHOP_FLOOR + 1.95];

fn shop_walls() -> Vec<Run> {
    let out = Side {
        wall: RED,
        trim: C(0x9a9d9b),
        kind: Kind::Plain,
        floor: None,
    };
    let bare = Side {
        wall: C(0xa58358),
        trim: C(0x8a6c46),
        kind: Kind::Plain,
        floor: Some(SHOP_FLOOR),
    };
    let [w, d] = SHOP_SIZE;
    let wall = |a: [f32; 2], b: [f32; 2], crown: Vec<[f32; 2]>, holes: Vec<Hole>| Run {
        a: SHOP.at(a[0], a[1]),
        b: SHOP.at(b[0], b[1]),
        sides: [out, bare],
        thick: [0.06; 2],
        foot: 40.4,
        high: SHOP_EAVE,
        crown,
        lights: Vec::new(),
        base: None,
        holes,
    };
    let gable = vec![[0.0, SHOP_EAVE], [w / 2.0, SHOP_RIDGE - 0.12], [w, SHOP_EAVE]];
    let windows = || {
        (0..5)
            .map(|i| Hole {
                at: [0.3 + 0.82 * i as f32, 0.98 + 0.82 * i as f32],
                y: JALOUSIE,
                fill: Glass(1),
            })
            .collect::<Vec<_>>()
    };
    let doors = Fill::Pair(
        Leaf {
            id: "joe_shop",
            label: "Workshop",
            mat: Mat::RedCloth,
            panes: 0,
            back: true,
            left: false,
            open: false,
        },
        "joe_shop_two",
    );
    vec![
        wall(
            [0.0, 0.0],
            [w, 0.0],
            gable.clone(),
            vec![Hole {
                at: [1.88, 3.68],
                y: [SHOP_FLOOR, SHOP_FLOOR + 2.05],
                fill: doors,
            }],
        ),
        wall([w, 0.0], [w, d], Vec::new(), windows()),
        wall([w, d], [0.0, d], gable, Vec::new()),
        wall([0.0, d], [0.0, 0.0], Vec::new(), windows()),
    ]
}

pub fn doors() -> Vec<Door> {
    shop_walls().iter().flat_map(Run::doors).collect()
}

/// The bench along the back of the workshop, the saw, and the shelf: `[u0, v0, u1, v1]` of the workshop and how high.
const BENCH: [([f32; 4], f32); 3] = [
    ([0.4, 3.75, 5.1, 4.4], 0.9),
    ([2.4, 1.9, 3.1, 2.6], 0.85),
    ([5.0, 0.4, 5.4, 1.9], 0.8),
];

fn walls_of_stone() -> Vec<(Vec2, Vec2)> {
    WALL.iter()
        .flat_map(|line| line.windows(2))
        .map(|w| (at(w[0][0], w[0][1]), at(w[1][0], w[1][1])))
        .collect()
}

fn crest(a: Vec2, b: Vec2) -> f32 {
    map::ground(a).max(map::ground(b)) + 0.55
}

/// The iron table of the court.
const TABLE: ([f32; 2], f32) = ([7.6, -0.2], 0.62);
/// Pots with ferns and others: places, size.
const POTS: [([f32; 2], f32); 5] = [
    ([4.75, 1.6], 0.42),
    ([5.3, 1.65], 0.34),
    ([9.5, 1.5], 0.45),
    ([9.45, -1.25], 0.4),
    ([0.95, -4.8], 0.36),
];

pub fn build(m: &mut Model) {
    m.floor(area(COURT), PORCH, 0.4, Mat::RedPaver, Mat::Concrete);
    for r in PADS {
        m.floor(area(r), PORCH, 0.4, Mat::RedPaver, Mat::Concrete);
    }
    let ([u, v], _) = TABLE;
    let way = |u: f32, v: f32| {
        let t = SITE.turned(Vec2::new(u, v));
        Vec2::new(t.x, t.z)
    };
    for turn in [0.4f32, 1.97, 3.54, 5.11] {
        let out = Vec2::new(turn.cos(), turn.sin());
        chair(
            m,
            at(u + out.x * 0.95, v + out.y * 0.95),
            -way(out.x, out.y),
            PORCH,
            Mat::Cream,
            Mat::Metal,
        );
    }
    m.floor(
        wound(SHOP.plan([0.04, 0.04, SHOP_SIZE[0] - 0.04, SHOP_SIZE[1] - 0.04])),
        SHOP_FLOOR,
        0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        wound(SHOP.plan([1.6, -0.9, 3.96, 0.05])),
        SHOP_FLOOR - 0.12,
        0.6,
        Mat::Concrete,
        Mat::Concrete,
    );
    for run in shop_walls() {
        run.build(m);
    }
    m.light(SHOP.at(2.78, 2.6), SHOP_FLOOR + 2.3, 26_000.0, 6.0);
    let lamp = at(LAMP[0], LAMP[1]);
    m.light(lamp, map::ground(lamp) + 2.35, 14_000.0, 7.0);
}

pub fn draw(s: &mut Scene) {
    for ([u, v], size, leaf) in shrubs() {
        shrub(s, at(u, v), size, leaf);
    }
    lamp(s);
    court(s);
    stones(s);
    arbor(s);
    workshop(s);
    shed(s);
    // The stump, and slabs of stone at the edge of the drive.
    let p = at(STUMP[0], STUMP[1]);
    let y = map::ground(p);
    lathe(
        s,
        M(Mat::Bark),
        p.to_array(),
        &[(y - 0.1, 0.48), (y + 0.12, 0.4), (y + 0.42, 0.36)],
        12,
        0.3,
    );
    drum(
        s,
        C(0xa98d66),
        p.to_array(),
        (y + 0.42, 0.35),
        (y + 0.43, 0.34),
        12,
        0.3,
    );
}

/// The black lamp post with its lantern.
fn lamp(s: &mut Scene) {
    let p = at(LAMP[0], LAMP[1]);
    let (q, y) = (p.to_array(), map::ground(p));
    drum(s, BLACK, q, (y - 0.05, 0.09), (y + 0.25, 0.06), 10, 0.0);
    drum(s, BLACK, q, (y + 0.25, 0.04), (y + 2.1, 0.04), 10, 0.0);
    drum(s, BLACK, q, (y + 2.1, 0.09), (y + 2.14, 0.1), 6, 0.0);
    drum(s, M(Mat::LitGlass), q, (y + 2.14, 0.09), (y + 2.44, 0.14), 6, 0.0);
    drum(s, BLACK, q, (y + 2.44, 0.18), (y + 2.6, 0.03), 6, 0.0);
    drum(s, BLACK, q, (y + 2.6, 0.02), (y + 2.7, 0.012), 6, 0.0);
}

fn court(s: &mut Scene) {
    // The lines between the square tiles.
    let y = PORCH + 0.012;
    let [u0, v0, u1, v1] = COURT;
    let line = C(0x6e4a3e);
    let mut u = u0 + 0.4;
    while u < u1 - 0.1 {
        SITE.level(
            s,
            line,
            &[
                [u, v0 + 0.05],
                [u + 0.012, v0 + 0.05],
                [u + 0.012, v1 - 0.02],
                [u, v1 - 0.02],
            ],
            y,
            true,
        );
        u += 0.4;
    }
    let mut v = v0 + 0.4;
    while v < v1 - 0.1 {
        SITE.level(
            s,
            line,
            &[[u0 + 0.02, v], [u1, v], [u1, v + 0.012], [u0 + 0.02, v + 0.012]],
            y + 0.004,
            true,
        );
        v += 0.4;
    }
    // The table with its white umbrella.
    let ([u, v], r) = TABLE;
    let q = at(u, v).to_array();
    drum(s, BLACK, q, (PORCH + 0.66, r), (PORCH + 0.69, r), 20, 0.0);
    drum(s, BLACK, q, (PORCH + 0.012, 0.26), (PORCH + 0.06, 0.2), 16, 0.0);
    drum(s, C(0x7b6a55), q, (PORCH + 0.06, 0.022), (PORCH + 2.62, 0.022), 8, 0.0);
    let c = at(u, v);
    let rim = |i: usize, y: f32, r: f32| {
        let t = i as f32 * std::f32::consts::TAU / 8.0;
        Vec3::new(c.x + t.cos() * r, y, c.y + t.sin() * r)
    };
    let top = Vec3::new(c.x, PORCH + 2.6, c.y);
    for i in 0..8 {
        let sheet = [rim(i, PORCH + 2.12, 1.3), rim(i + 1, PORCH + 2.12, 1.3), top];
        sheet3(s, C(0xe3e0d5), &sheet, top + Vec3::Y * 500.0);
        let under = sheet.map(|p| p - Vec3::Y * 0.015);
        sheet3(s, C(0xc9c6ba), &under, top - Vec3::Y * 500.0);
        let (a, b) = (sheet[0], sheet[1]);
        let out = ((a + b) / 2.0 - top).with_y(0.0) * 500.0;
        for way in [out, -out] {
            sheet3(s, C(0xd6d3c7), &[a, b, b - Vec3::Y * 0.12, a - Vec3::Y * 0.12], a + way);
        }
    }
    for ([u, v], size) in POTS {
        inside::fern(s, at(u, v), PORCH, size);
    }
    // White shutters at the window of the bedrooms' wing.
    let f = SITE.facing(2.0);
    for u in [[5.0, 5.36], [6.44, 6.8]] {
        slab(s, WHITE, f, u, [FLOOR + 0.9, FLOOR + 2.1], [0.016, 0.05]);
        for i in 0..14 {
            let y = FLOOR + 0.97 + 0.077 * i as f32;
            slab(
                s,
                C(0xb9b6ab),
                f,
                [u[0] + 0.04, u[1] - 0.04],
                [y, y + 0.03],
                [0.05, 0.062],
            );
        }
    }
}

/// Rough stones on a core of wall between two places.
fn masonry(s: &mut Scene, a: Vec2, b: Vec2, [low, high]: [f32; 2], thick: f32, dice: &mut Dice) {
    let (d, long) = ((b - a).normalize(), a.distance(b));
    let along = Vec3::new(d.x, 0.0, d.y);
    let mid = Vec3::new((a.x + b.x) / 2.0, (low + high) / 2.0, (a.y + b.y) / 2.0);
    block(s, C(0x857d70), mid, along, Vec3::new(long, high - low, thick - 0.06));
    let inks = [C(0xa49a88), C(0x8f8675), C(0xb3a994), C(0x7c7467), C(0x9b8c76)];
    for side in [1.0, -1.0] {
        let out = Vec3::new(-d.y, 0.0, d.x) * side;
        let f = Face::new(Vec3::new(a.x, 0.0, a.y) + out * (thick / 2.0 - 0.03), out);
        let start = (Vec3::new(b.x - a.x, 0.0, b.y - a.y))
            .dot(f.p(1.0, 0.0, 0.0) - f.p(0.0, 0.0, 0.0))
            .min(0.0);
        let mut y = low;
        while y < high - 0.05 {
            let tall = (0.12 + 0.09 * dice.roll()).min(high - y);
            let mut u = 0.0;
            while u < long - 0.02 {
                let wide = (0.2 + 0.3 * dice.roll()).min(long - u);
                slab(
                    s,
                    inks[(dice.roll() * 5.0) as usize % 5],
                    f,
                    [start + u + 0.012, start + u + wide - 0.006],
                    [y + 0.01, y + tall - 0.006],
                    [0.0, 0.018 + 0.014 * dice.roll()],
                );
                u += wide;
            }
            y += tall;
        }
    }
    let mut u = 0.0;
    while u < long - 0.02 {
        let wide = (0.35 + 0.3 * dice.roll()).min(long - u);
        let p = a + d * (u + wide / 2.0);
        block(
            s,
            inks[(dice.roll() * 5.0) as usize % 5],
            Vec3::new(p.x, high + 0.025, p.y),
            along,
            Vec3::new(wide - 0.015, 0.05, thick + 0.04),
        );
        u += wide;
    }
}

fn stones(s: &mut Scene) {
    let mut dice = Dice(1959);
    for (a, b) in walls_of_stone() {
        let low = map::ground(a).min(map::ground(b)) - 0.2;
        masonry(s, a, b, [low, crest(a, b)], 0.36, &mut dice);
    }
    let [u0, v0, u1, v1] = SCREEN;
    let u = (u0 + u1) / 2.0;
    masonry(s, at(u, v0), at(u, v1), [39.1, PORCH + 0.75], u1 - u0, &mut dice);
    // The ring of stones round the bed.
    let (c, r) = (at(ROUND.0[0], ROUND.0[1]), ROUND.1);
    for i in 0..18 {
        let t = i as f32 * std::f32::consts::TAU / 18.0;
        let p = c + Vec2::new(t.cos(), t.sin()) * r;
        outdoors::boulder(s, p, 0.06, 0.2);
    }
    let (c, r) = (at(BED.0[0], BED.0[1]), BED.1);
    for i in 0..26 {
        let t = i as f32 * std::f32::consts::TAU / 26.0;
        let p = c + Vec2::new(t.cos(), t.sin()) * r;
        block(
            s,
            C(0x9c5f49),
            Vec3::new(p.x, map::ground(p) + 0.03, p.y),
            Vec3::new(-t.sin(), 0.0, t.cos()),
            Vec3::new(0.3, 0.1, 0.1),
        );
    }
}

/// Four posts with bars over the way behind, and a vine on them.
fn arbor(s: &mut Scene) {
    let y = |[u, v]: [f32; 2]| map::ground(at(u, v));
    let top = ARBOR.iter().map(|&p| y(p)).fold(0.0, f32::max) + 2.2;
    for p in ARBOR {
        cube_on(
            s,
            TRIM,
            [p[0] - 0.045, p[1] - 0.045, p[0] + 0.045, p[1] + 0.045],
            [y(p) - 0.2, top],
        );
    }
    for u in [7.75, 9.65] {
        cube_on(s, TRIM, [u - 0.03, 3.7, u + 0.03, 5.7], [top, top + 0.12]);
        for i in 1..6 {
            let v = 4.0 + 1.4 * i as f32 / 6.0;
            cube_on(
                s,
                C(0x5a4537),
                [u - 0.012, v - 0.015, u + 0.012, v + 0.015],
                [y([u, 4.7]) + 0.15, top],
            );
        }
    }
    for i in 0..7 {
        let v = 3.76 + 0.31 * i as f32;
        cube_on(s, TRIM, [7.45, v - 0.02, 9.95, v + 0.02], [top + 0.12, top + 0.2]);
    }
    for i in 0..12 {
        let p = at(7.6 + 0.19 * i as f32, 4.2 + 0.9 * ((i * 5) % 7) as f32 / 6.0);
        s.mat(if i % 3 == 0 { Mat::FreshLeaf } else { Mat::Ivy })
            .tuft(Vec3::new(p.x, top + 0.3, p.y), Vec3::new(0.34, 0.14, 0.34));
    }
}

fn workshop(s: &mut Scene) {
    let [w, d] = SHOP_SIZE;
    for run in shop_walls() {
        run.draw(s);
        let (f, long) = (run.front(), run.length());
        // Upright boards with strips on the joints.
        let mut u = 0.2;
        while u < long - 0.05 {
            let top = run.crown.windows(2).find(|w| u <= w[1][0]).map_or(run.high, |w| {
                w[0][1] + (w[1][1] - w[0][1]) * (u - w[0][0]) / (w[1][0] - w[0][0])
            });
            for [a, b] in spans(
                [40.9, top - 0.02],
                run.holes
                    .iter()
                    .filter(|h| u > h.at[0] - 0.1 && u < h.at[1] + 0.1)
                    .map(|h| [h.y[0] - 0.1, h.y[1] + 0.1]),
            ) {
                slab(s, C(0x6b271f), f, [u - 0.02, u + 0.02], [a, b], [-0.01, 0.016]);
            }
            u += 0.3;
        }
        // The slats of glass, partly open.
        for h in run.holes.iter().filter(|h| matches!(h.fill, Glass(_))) {
            for i in 0..8 {
                let y = h.y[0] + 0.09 + 0.1 * i as f32;
                slab(
                    s,
                    C(0xb9c6c7),
                    f,
                    [h.at[0] + 0.06, h.at[1] - 0.06],
                    [y, y + 0.012],
                    [-0.05, 0.012],
                );
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        let across = |t: f32| w / 2.0 + side * (w / 2.0 + 0.35) * t;
        let drop = (SHOP_RIDGE - SHOP_EAVE) * (w / 2.0 + 0.35) / (w / 2.0);
        let count = 11;
        for i in 0..count {
            let (t0, t1) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            let y = |t: f32| SHOP_RIDGE - drop * t;
            SHOP.slope(
                s,
                [[C(0x57514b), C(0x5f5851), C(0x504a45)][i % 3], C(0x8a6c46)],
                &[
                    [across(t0), y(t0), -0.35],
                    [across(t0), y(t0), d + 0.35],
                    [across(t1), y(t1) + 0.014, d + 0.35],
                    [across(t1), y(t1) + 0.014, -0.35],
                ],
            );
        }
        for v in [-0.35, d + 0.35] {
            beam(
                s,
                C(0x8f8a80),
                SHOP.p3(w / 2.0, SHOP_RIDGE - 0.07, v),
                SHOP.p3(across(1.0), SHOP_RIDGE - drop - 0.07, v),
                [0.03, 0.13],
            );
        }
        beam(
            s,
            C(0x8f8a80),
            SHOP.p3(across(1.0), SHOP_RIDGE - drop - 0.06, -0.35),
            SHOP.p3(across(1.0), SHOP_RIDGE - drop - 0.06, d + 0.35),
            [0.03, 0.12],
        );
    }
    // Inside: the bench with a vice and tools on a board, the saw, and boards on a shelf.
    let wood = C(0x9b7a4e);
    for (r, high) in BENCH {
        SHOP.cuboid(
            s,
            wood,
            [r[0], r[2]],
            [SHOP_FLOOR + high - 0.06, SHOP_FLOOR + high],
            [r[1], r[3]],
        );
        for u in [r[0] + 0.05, r[2] - 0.05] {
            for v in [r[1] + 0.05, r[3] - 0.05] {
                SHOP.cuboid(
                    s,
                    C(0x84653d),
                    [u - 0.04, u + 0.04],
                    [SHOP_FLOOR, SHOP_FLOOR + high - 0.06],
                    [v - 0.04, v + 0.04],
                );
            }
        }
    }
    SHOP.cuboid(
        s,
        C(0x4c5a63),
        [1.0, 1.25],
        [SHOP_FLOOR + 0.9, SHOP_FLOOR + 1.08],
        [3.8, 4.1],
    );
    SHOP.cuboid(
        s,
        STEEL,
        [2.735, 2.745],
        [SHOP_FLOOR + 0.85, SHOP_FLOOR + 0.98],
        [2.1, 2.4],
    );
    let f = SHOP.facing(d - 0.12);
    slab(
        s,
        C(0xb59a6c),
        f,
        [1.0, 4.6],
        [SHOP_FLOOR + 1.15, SHOP_FLOOR + 2.0],
        [0.0, 0.02],
    );
    for i in 0..12 {
        let u = 1.2 + 0.28 * i as f32;
        let long = 0.22 + 0.06 * (i % 4) as f32;
        slab(
            s,
            C(0x7a5432),
            f,
            [u - 0.015, u + 0.015],
            [SHOP_FLOOR + 1.85 - long, SHOP_FLOOR + 1.85],
            [0.018, 0.045],
        );
        slab(
            s,
            STEEL,
            f,
            [u - 0.05, u + 0.05 * (i % 2) as f32 + 0.01],
            [SHOP_FLOOR + 1.85 - long - 0.07, SHOP_FLOOR + 1.85 - long],
            [0.018, 0.04],
        );
    }
    for i in 0..5 {
        SHOP.cuboid(
            s,
            [wood, C(0xb08d5e)][i % 2],
            [5.02 + 0.07 * i as f32, 5.07 + 0.07 * i as f32],
            [SHOP_FLOOR + 0.8, SHOP_FLOOR + 0.86 + 0.03 * i as f32],
            [0.45, 1.85],
        );
    }
    let c = SHOP.at(2.78, 2.6).to_array();
    drum(
        s,
        C(0x5d6a5f),
        c,
        (SHOP_FLOOR + 2.3, 0.2),
        (SHOP_FLOOR + 2.42, 0.05),
        16,
        0.0,
    );
    drum(
        s,
        M(Mat::LitGlass),
        c,
        (SHOP_FLOOR + 2.27, 0.07),
        (SHOP_FLOOR + 2.31, 0.07),
        10,
        0.0,
    );
    drum(
        s,
        BLACK,
        c,
        (SHOP_FLOOR + 2.42, 0.006),
        (SHOP_RIDGE - 0.1, 0.006),
        6,
        0.0,
    );
}

/// The red shed with its bent roof.
fn shed(s: &mut Scene) {
    let [u0, v0, u1, v1] = SHED;
    let ground = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| map::ground(at(u, v)));
    let (low, y) = (
        ground.into_iter().fold(f32::MAX, f32::min) - 0.2,
        ground.into_iter().fold(0.0, f32::max) + 0.1,
    );
    let (eave, knee, peak) = (y + 1.65, y + 2.35, y + 2.7);
    cube_on(s, RED, SHED, [low, eave]);
    let mid = (u0 + u1) / 2.0;
    let bend = 0.45;
    for (f, turn) in [(SITE.facing(v0), 1.0), (SITE.behind(v1), -1.0)] {
        poly(
            s,
            RED,
            f,
            &[
                [u0, eave],
                [u1, eave],
                [u1 - bend, knee],
                [mid, peak],
                [u0 + bend, knee],
            ]
            .map(|[u, y]| [u * turn, y]),
            0.0,
        );
    }
    let roof = [C(0x57514b), C(0x7a6a58)];
    for (side, inner) in [(u0 - 0.1, u0 + bend), (u1 + 0.1, u1 - bend)] {
        SITE.slope(
            s,
            roof,
            &[
                [side, eave - 0.06, v0 - 0.12],
                [side, eave - 0.06, v1 + 0.12],
                [inner, knee + 0.05, v1 + 0.12],
                [inner, knee + 0.05, v0 - 0.12],
            ],
        );
        SITE.slope(
            s,
            roof,
            &[
                [inner, knee + 0.05, v0 - 0.12],
                [inner, knee + 0.05, v1 + 0.12],
                [mid, peak + 0.05, v1 + 0.12],
                [mid, peak + 0.05, v0 - 0.12],
            ],
        );
    }
    let f = SITE.facing(v0);
    for u in [[mid - 0.72, mid - 0.01], [mid + 0.01, mid + 0.72]] {
        slab(s, C(0x8a372d), f, u, [y + 0.04, y + 1.86], [0.0, 0.03]);
        for y in [[y + 0.04, y + 0.12], [y + 0.9, y + 0.98], [y + 1.78, y + 1.86]] {
            slab(s, WHITE, f, u, y, [0.03, 0.045]);
        }
        for u in [[u[0], u[0] + 0.07], [u[1] - 0.07, u[1]]] {
            slab(s, WHITE, f, u, [y + 0.12, y + 1.78], [0.03, 0.044]);
        }
    }
    for f in [SITE.facing(v0), SITE.behind(v1)] {
        let turn = if f.out.dot(SITE.turned(Vec2::Y)) > 0.0 {
            -1.0
        } else {
            1.0
        };
        for u in [u0, u1 - 0.08] {
            let u = if turn > 0.0 { u } else { -u - 0.08 };
            slab(s, WHITE, f, [u, u + 0.08], [low, eave], [0.0, 0.02]);
        }
    }
}
