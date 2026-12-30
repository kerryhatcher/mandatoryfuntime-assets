//! The grounds: the pool on its terrace, under a curved wall that holds up the garden behind; the drives, the brick walk, the
//! hedges, two sheds and a play set among tall pines. Places are on the map unless they are said to be `[u, v]`.

use super::*;
use crate::city::world::{
    furniture::{chair, table},
    parcel::vec2,
};
use outdoors::{post_plan, shrub};

pub const LOT: [[f32; 2]; 22] = [
    [-8193.8, 779.1],
    [-8268.1, 774.8],
    [-8277.7, 774.2],
    [-8297.9, 797.8],
    [-8297.5, 803.5],
    [-8296.3, 824.8],
    [-8293.2, 876.2],
    [-8292.7, 886.0],
    [-8291.9, 899.4],
    [-8263.7, 956.5],
    [-8238.5, 939.3],
    [-8222.2, 929.0],
    [-8210.9, 922.7],
    [-8199.3, 917.0],
    [-8187.5, 911.9],
    [-8194.1, 865.8],
    [-8196.9, 854.0],
    [-8199.4, 842.1],
    [-8201.4, 832.1],
    [-8202.0, 823.1],
    [-8201.0, 805.1],
    [-8197.0, 787.6],
];

/// The surveyed ground every five metres from here. One point is under the west wing, and is lower than the survey guessed.
const CORNER: Vec2 = Vec2::new(-8300.0, 815.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 14]; 16] = [
    [43.88, 44.02, 43.90, 43.91, 43.80, 43.43, 43.26, 42.87, 42.33, 41.56, 41.44, 41.01, 40.79, 40.51],
    [43.96, 44.02, 43.93, 43.90, 43.89, 43.46, 42.86, 42.09, 41.82, 41.48, 41.32, 41.17, 40.94, 40.76],
    [44.10, 44.06, 44.01, 43.75, 43.64, 42.79, 42.19, 41.79, 41.56, 41.40, 41.34, 41.25, 41.11, 40.74],
    [44.42, 44.18, 43.66, 41.86, 41.79, 41.79, 42.19, 41.76, 41.61, 41.55, 41.62, 41.30, 41.11, 40.82],
    [44.40, 44.22, 41.84, 41.94, 41.93, 41.90, 41.94, 41.89, 41.91, 41.71, 41.74, 41.40, 41.13, 40.93],
    [44.28, 44.35, 41.91, 42.00, 42.05, 42.07, 42.18, 42.10, 42.06, 41.84, 41.75, 41.48, 41.27, 40.89],
    [44.42, 44.16, 42.10, 42.07, 42.30, 42.30, 42.21, 42.17, 42.08, 41.81, 41.75, 41.46, 41.14, 40.76],
    [44.04, 42.21, 42.28, 42.16, 42.25, 42.30, 42.06, 42.06, 42.09, 41.79, 41.68, 41.37, 40.92, 40.66],
    [43.85, 42.32, 42.30, 42.27, 42.33, 42.16, 42.16, 42.06, 42.08, 41.76, 41.61, 41.19, 40.80, 40.48],
    [43.56, 42.32, 42.30, 42.32, 42.20, 42.16, 41.93, 41.93, 41.84, 41.74, 41.16, 41.05, 40.68, 40.21],
    [43.35, 42.40, 42.26, 42.26, 42.04, 42.01, 41.91, 41.85, 41.71, 41.59, 41.22, 40.95, 40.59, 40.05],
    [43.43, 42.66, 42.19, 42.08, 41.97, 41.99, 41.85, 41.66, 41.55, 41.40, 41.13, 40.76, 40.45, 39.88],
    [43.39, 42.92, 42.40, 42.07, 41.92, 41.91, 41.46, 41.48, 41.42, 41.38, 40.79, 40.34, 40.03, 39.85],
    [43.18, 42.92, 42.53, 42.17, 41.82, 41.55, 41.32, 41.32, 41.09, 40.64, 40.15, 39.72, 39.44, 39.11],
    [42.88, 42.66, 42.28, 42.04, 41.67, 41.31, 41.12, 40.91, 40.39, 39.95, 39.64, 39.39, 39.07, 38.76],
    [42.63, 42.39, 42.03, 41.71, 41.15, 40.87, 40.81, 40.41, 39.98, 39.67, 39.40, 39.02, 38.89, 38.49],
];

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
}

/// The pool, `[u, v]`, with the heights of its water, its bed and its rim.
const POOL: [f32; 4] = [2.55, 23.1, 13.1, 28.25];
const WATER: f32 = 41.86;
const BED: f32 = 40.5;
const RIM: f32 = 42.14;
const TERRACE: [[f32; 2]; 10] = [
    [-0.6, 20.2],
    [-0.6, 26.4],
    [-1.2, 27.8],
    [0.6, 30.6],
    [3.7, 33.2],
    [11.9, 33.2],
    [14.8, 32.4],
    [15.0, 29.7],
    [16.1, 27.2],
    [16.1, 20.2],
];
/// The paved court between the rear block and the west wing, `[u, v]`.
const COURT: [[f32; 2]; 4] = [[-4.7, 12.4], [-0.7, 12.4], [-0.7, 21.6], [-4.7, 21.6]];
const WALK: [[f32; 2]; 6] = [
    [5.1, -1.7],
    [9.85, -1.7],
    [9.85, -3.0],
    [9.0, -5.5],
    [9.4, -10.6],
    [5.8, -10.6],
];

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(area(POOL), BED)]
}

/// The drives: from the corner of the two streets to the house, and round to Rivoli Drive. How the second one ends is a guess,
/// as trees hide it.
const DRIVES: [&[Vec2]; 2] = [
    &[
        vec2(-8195.4, 920.0),
        vec2(-8198.6, 914.5),
        vec2(-8202.5, 908.0),
        vec2(-8210.0, 900.0),
        vec2(-8216.4, 890.0),
        vec2(-8226.0, 881.0),
        vec2(-8234.0, 873.6),
        vec2(-8244.0, 868.6),
        vec2(-8257.0, 868.2),
        vec2(-8263.0, 872.0),
    ],
    &[
        vec2(-8257.0, 868.2),
        vec2(-8263.0, 872.0),
        vec2(-8268.0, 879.0),
        vec2(-8270.6, 886.0),
        vec2(-8270.8, 898.0),
        vec2(-8268.6, 907.0),
        vec2(-8267.0, 918.0),
        vec2(-8264.0, 934.0),
        vec2(-8257.6, 950.0),
    ],
];
const DRIVE_WIDE: f32 = 3.6;
/// The wide part before the house.
const APRON: [[f32; 2]; 7] = [
    [-8236.0, 870.2],
    [-8246.0, 864.4],
    [-8258.0, 865.6],
    [-8265.5, 870.6],
    [-8269.5, 878.0],
    [-8262.0, 878.5],
    [-8252.0, 871.6],
];

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Lawn, &wound(LOT.to_vec()), 1);
    // Pine straw under the trees in the north, the east and the south.
    for bed in [
        &[
            [-8296.0, 800.0],
            [-8277.0, 776.0],
            [-8195.0, 780.0],
            [-8200.0, 806.0],
            [-8232.0, 812.0],
            [-8268.0, 813.0],
            [-8296.0, 822.0],
        ][..],
        &[
            [-8200.0, 806.0],
            [-8201.0, 834.0],
            [-8193.5, 868.0],
            [-8188.5, 911.0],
            [-8200.0, 912.0],
            [-8216.0, 886.0],
            [-8232.0, 868.0],
            [-8234.0, 846.0],
            [-8232.0, 812.0],
        ],
        &[
            [-8266.5, 886.0],
            [-8250.0, 876.0],
            [-8234.0, 878.0],
            [-8214.0, 897.0],
            [-8204.0, 912.0],
            [-8222.0, 926.0],
            [-8262.0, 948.0],
            [-8265.0, 920.0],
        ],
    ] {
        s.lay(tile, Mat::Mulch, &wound(bed.to_vec()), 2);
    }
    // Mulch under the hedges, and round the house where shrubs stand.
    for r in [
        [-0.2, -1.7, 4.9, -0.1],
        [10.1, -1.7, 15.2, -0.1],
        [-12.2, 3.2, -5.4, 4.2],
        [20.5, 3.2, 27.3, 4.2],
        [-5.5, 12.5, -4.7, 19.9],
        [15.1, 12.5, 20.5, 17.6],
    ] {
        s.lay(tile, Mat::Mulch, &area(r), 3);
    }
    for line in DRIVES {
        s.lay_path(tile, Mat::Asphalt, line, DRIVE_WIDE, 4);
    }
    s.lay(tile, Mat::Asphalt, &wound(APRON.to_vec()), 4);
    s.lay(tile, Mat::RedPaver, &on_map(&WALK), 5);
    s.lay(tile, Mat::Buff, &on_map(&TERRACE), 4);
    s.lay(tile, Mat::Slate, &on_map(&COURT), 4);
}

/// The walls round the terrace, 1.85 m high, from their left ends as seen from the garden behind. Each holds up a bed.
const WALLS: [&[Vec2]; 2] = [
    &[
        vec2(-8294.4, 848.6),
        vec2(-8290.6, 844.7),
        vec2(-8289.4, 841.0),
        vec2(-8289.5, 837.5),
        vec2(-8288.3, 833.6),
        vec2(-8284.5, 831.0),
        vec2(-8281.5, 828.9),
        vec2(-8278.6, 827.9),
    ],
    &[
        vec2(-8278.6, 827.9),
        vec2(-8276.8, 830.1),
        vec2(-8274.5, 831.4),
        vec2(-8272.0, 832.0),
        vec2(-8269.5, 831.4),
        vec2(-8267.3, 830.2),
        vec2(-8266.2, 828.2),
    ],
];
const CREST: f32 = 43.75;
const SOIL: f32 = 43.62;
const DEEP: f32 = 1.9;

/// The way from each corner of a wall to the back of its bed.
fn backs(line: &[Vec2]) -> Vec<Vec2> {
    let out = |i: usize| {
        let d = (line[i + 1] - line[i]).normalize();
        vec2(d.y, -d.x)
    };
    (0..line.len())
        .map(|i| (out(i.saturating_sub(1)) + out(i.min(line.len() - 2))).normalize())
        .collect()
}

fn beds() -> Vec<[Vec2; 4]> {
    WALLS
        .iter()
        .flat_map(|line| {
            let back = backs(line);
            (0..line.len() - 1)
                .map(move |i| {
                    [
                        line[i],
                        line[i + 1],
                        line[i + 1] + back[i + 1] * DEEP,
                        line[i] + back[i] * DEEP,
                    ]
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Clipped hedges before the front, `[u, v]`.
const HEDGES: [[f32; 4]; 4] = [
    [0.1, -1.25, 3.0, -0.45],
    [11.9, -1.25, 14.85, -0.45],
    [-11.3, 3.35, -6.3, 4.0],
    [21.3, 3.35, 26.4, 4.0],
];
const HEDGE: f32 = 0.85;

/// Round shrubs: `[u, v]`, their size and their leaves.
const SHRUBS: [([f32; 2], f32, Mat); 15] = [
    ([3.9, -1.8], 0.72, Mat::DarkLeaf),
    ([4.35, -3.0], 0.5, Mat::DarkLeaf),
    ([11.0, -1.8], 0.72, Mat::DarkLeaf),
    ([-15.6, 8.6], 0.75, Mat::DarkLeaf),
    ([-15.8, 7.1], 0.75, Mat::DarkLeaf),
    ([28.1, 16.4], 0.6, Mat::FreshLeaf),
    ([28.1, 17.7], 0.6, Mat::FreshLeaf),
    ([-5.1, 14.0], 0.45, Mat::FreshLeaf),
    ([-5.1, 16.4], 0.45, Mat::DarkLeaf),
    ([-5.1, 19.1], 0.5, Mat::FreshLeaf),
    ([17.4, 15.6], 1.0, Mat::FreshLeaf),
    ([19.0, 16.3], 0.8, Mat::DarkLeaf),
    ([16.2, 14.6], 0.7, Mat::DarkLeaf),
    ([31.0, 10.0], 1.1, Mat::DarkLeaf),
    ([32.4, 8.3], 1.2, Mat::DarkLeaf),
];

/// The two sheds: their corners from the back left as seen from their door, the foot and the height of their walls and of their
/// roof's highest edge. The first has a flat roof under leaves.
type Shed = (Vec<[f32; 2]>, [f32; 3]);

fn sheds() -> [Shed; 2] {
    [
        (
            wound(vec![
                [-8291.2, 794.7],
                [-8287.2, 794.7],
                [-8287.4, 802.1],
                [-8291.4, 802.1],
            ]),
            [42.6, 45.55, 45.75],
        ),
        (
            wound(vec![
                [-8225.2, 785.0],
                [-8219.4, 783.4],
                [-8218.6, 786.2],
                [-8224.4, 787.8],
            ]),
            [36.2, 38.7, 39.5],
        ),
    ]
}

/// The low timber round the leaf court beside the first shed, and by the other.
const TIMBER: [&[Vec2]; 2] = [
    &[vec2(-8287.0, 802.3), vec2(-8275.2, 802.9), vec2(-8276.4, 799.6)],
    &[vec2(-8224.9, 788.6), vec2(-8223.7, 792.8), vec2(-8228.8, 793.4)],
];

/// The deck of the play set, and the foot of its slide.
const PLAY: [f32; 4] = [-8280.6, 806.4, -8279.0, 808.4];

/// The terrace's table, and the chairs to lie on: `[u, v]`.
const TABLE: [f32; 2] = [2.9, 31.0];
const LOUNGES: [[f32; 2]; 3] = [[6.6, 31.6], [8.4, 31.7], [10.2, 31.6]];

/// The feet of the swings' frame.
const SWINGS: [[f32; 2]; 2] = [[-8276.2, 806.6], [-8276.2, 808.2]];

pub fn build(m: &mut Model) {
    // The pool, with its white rim.
    let plan = area(POOL);
    m.floor(plan.clone(), BED, 0.1, Mat::Trim, Mat::Concrete);
    m.course(Mat::Trim, &plan, 0.32, 0.34, BED - 0.1, RIM);
    m.show(Mat::Water, plan, WATER - 0.02, WATER);
    for line in WALLS {
        for w in line.windows(2) {
            m.show(Mat::TanBrick, Model::band(w[0], w[1], 0.3), 41.3, CREST - 0.08);
            m.show(Mat::Stone, Model::band(w[0], w[1], 0.4), CREST - 0.08, CREST);
        }
        for p in line {
            m.show(Mat::TanBrick, post_plan(*p, 0.17), 41.3, CREST - 0.075);
            m.show(Mat::Stone, post_plan(*p, 0.23), CREST - 0.085, CREST + 0.006);
        }
    }
    for b in beds() {
        m.show(Mat::Mulch, b.map(Into::into).to_vec(), 41.3, SOIL);
    }
    for (plan, [low, wall, _]) in sheds() {
        m.show(Mat::Bark, plan, low, wall);
    }
    // The table on the terrace with chairs, under a parasol.
    let p = at(TABLE[0], TABLE[1]);
    let y = map::ground(p) + 0.03;
    table(
        m,
        p,
        at(1.0, 0.0) - at(0.0, 0.0),
        Vec2::splat(1.0),
        y,
        Mat::Metal,
        Mat::Metal,
    );
    for (du, dv) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0)] {
        let q = at(TABLE[0] + du, TABLE[1] + dv);
        chair(
            m,
            q,
            (p - q).normalize(),
            map::ground(q) + 0.03,
            Mat::Charcoal,
            Mat::Metal,
        );
    }
}

pub fn draw(s: &mut Scene) {
    pool(s);
    // Shrubs in the raised beds: clipped and copper brown in the east, mixed and higher in the west.
    for (k, line) in WALLS.iter().enumerate() {
        let back = backs(line);
        for i in 0..line.len() - 1 {
            let count = (line[i].distance(line[i + 1]) / 0.75).ceil() as usize;
            for j in 0..count {
                let t = (j as f32 + 0.5) / count as f32;
                let (p, way) = (line[i].lerp(line[i + 1], t), back[i].lerp(back[i + 1], t));
                for (row, deep) in [0.62f32, 1.32].into_iter().enumerate() {
                    let q = p + way * deep;
                    let grown = if k == 0 {
                        0.75 + 0.5 * s.random() + 0.35 * row as f32
                    } else {
                        0.62
                    };
                    let leaf = if k == 1 {
                        Mat::OrangeLeaf
                    } else {
                        [Mat::DarkLeaf, Mat::FreshLeaf, Mat::DarkLeaf, Mat::OrangeLeaf][(j + i + row) % 4]
                    };
                    s.mat(leaf).tuft(
                        Vec3::new(q.x, SOIL + grown * 0.5, q.y),
                        Vec3::new(0.52, grown * 0.62, 0.52),
                    );
                }
            }
        }
    }
    for [u0, v0, u1, v1] in HEDGES {
        let y = map::ground(at((u0 + u1) / 2.0, v0));
        cube_on(
            s,
            M(Mat::DarkLeaf),
            [u0 + 0.06, v0 + 0.06, u1 - 0.06, v1 - 0.06],
            [y - 0.4, y + HEDGE - 0.08],
        );
        let count = ((u1 - u0) / 0.32) as usize;
        for i in 0..count {
            for v in [v0 + 0.22, v1 - 0.22] {
                let p = at(u0 + 0.2 + (u1 - u0 - 0.4) * i as f32 / (count - 1) as f32, v);
                let h = HEDGE * (0.94 + 0.08 * s.random());
                s.mat(Mat::DarkLeaf)
                    .tuft(Vec3::new(p.x, y + h / 2.0, p.y), Vec3::new(0.24, h / 2.0, 0.24));
            }
        }
    }
    for ([u, v], size, leaf) in SHRUBS {
        shrub(s, at(u, v), size, leaf);
    }
    yard(s);
}

fn pool(s: &mut Scene) {
    let [u0, v0, u1, v1] = POOL;
    // Blue tiles above the water, all round inside the rim.
    for (f, [a, b]) in [
        (SITE.behind(v0), [-u1, -u0]),
        (SITE.facing(v1), [u0, u1]),
        (SITE.right(u0), [v0, v1]),
        (SITE.left(u1), [-v1, -v0]),
    ] {
        slab(s, C(0x2f6f86), f, [a, b], [WATER - 0.12, RIM - 0.06], [0.021, 0.03]);
    }
    // The diving board on its stand.
    cube_on(s, TRIM, [12.45, 25.55, 15.0, 26.05], [RIM + 0.36, RIM + 0.42]);
    for u in [13.75, 14.75] {
        cube_on(s, STEEL, [u - 0.05, 25.58, u + 0.05, 26.02], [41.8, RIM + 0.36]);
    }
    // The rails of the ladder in the shallow end.
    for v in [25.4, 25.9] {
        let p = |u: f32, y: f32| SITE.p3(u, y, v);
        for (a, b) in [
            (p(2.1, RIM - 0.2), p(2.1, RIM + 0.7)),
            (p(2.1, RIM + 0.7), p(2.75, RIM + 0.6)),
            (p(2.75, RIM + 0.6), p(2.75, WATER - 0.6)),
        ] {
            beam(s, STEEL, a, b, [0.045, 0.045]);
        }
    }
    // The parasol, and the chairs to lie on.
    let p = at(TABLE[0], TABLE[1]);
    let y = map::ground(p);
    drum(s, TRIM, p.to_array(), (y, 0.025), (y + 2.5, 0.025), 8, 0.0);
    lathe(
        s,
        C(0x3a4650),
        p.to_array(),
        &[(y + 2.05, 1.35), (y + 2.12, 1.35), (y + 2.55, 0.05)],
        8,
        0.0,
    );
    for [u, v] in LOUNGES {
        let y = map::ground(at(u, v));
        cube_on(
            s,
            C(0x8f8570),
            [u - 0.32, v - 0.9, u + 0.32, v + 0.35],
            [y + 0.28, y + 0.35],
        );
        for (a, b) in [(-0.3, -0.85), (0.3, -0.85), (-0.3, 0.3), (0.3, 0.3)] {
            cube_on(
                s,
                STEEL,
                [u + a - 0.02, v + b - 0.02, u + a + 0.02, v + b + 0.02],
                [y - 0.05, y + 0.28],
            );
        }
        beam(
            s,
            C(0x8f8570),
            SITE.p3(u, y + 0.33, v + 0.33),
            SITE.p3(u, y + 0.75, v + 0.85),
            [0.64, 0.07],
        );
    }
}

fn yard(s: &mut Scene) {
    let posts = |s: &mut Scene, a: Vec2, b: Vec2, y: [f32; 2], size: [f32; 2], ink: Ink| {
        beam(s, ink, Vec3::new(a.x, y[0], a.y), Vec3::new(b.x, y[1], b.y), size)
    };
    let wood = C(0x6f5238);
    // The roofs of the sheds, and a door in each.
    let [(flat, [_, wall, top]), (_, [_, eave, ridge])] = sheds();
    let middle = |p: &[[f32; 2]]| p.iter().fold(Vec2::ZERO, |sum, &q| sum + Vec2::from(q)) / p.len() as f32;
    let wider = |p: &[[f32; 2]], by: f32| {
        let c = middle(p);
        p.iter()
            .map(|&q| {
                let q = Vec2::from(q);
                (q + (q - c).normalize() * by).to_array()
            })
            .collect::<Vec<_>>()
    };
    mass(s.mat(Mat::Bark), &wider(&flat, 0.25), wall, top);
    let leaves = wider(&flat, 0.2);
    sheet3(
        s,
        M(Mat::Mulch),
        &leaves
            .iter()
            .map(|&[x, z]| Vec3::new(x, top + 0.01, z))
            .collect::<Vec<_>>(),
        Vec3::new(-8289.0, 500.0, 798.0),
    );
    let f = Face::new(Vec3::new(-8287.2, 0.0, 798.2), Vec3::X);
    slab(s, wood, f, [-0.5, 0.5], [43.0, 45.0], [-0.1, 0.12]);
    for u in [-0.5, 0.42] {
        slab(s, C(0x8a6a4a), f, [u, u + 0.08], [43.0, 45.05], [0.0, 0.14]);
    }
    let [a, b, c, d] = [[-8225.5, 785.0], [-8219.2, 783.2], [-8218.3, 786.3], [-8224.6, 788.1]].map(Vec2::from);
    let (p, q) = ((a + d) / 2.0, (b + c) / 2.0);
    let up = |p: Vec2, y: f32| Vec3::new(p.x, y, p.y);
    for (e, g) in [(a, b), (d, c)] {
        for (lift, face) in [(0.05, Vec3::Y * 1000.0), (0.0, Vec3::Y * -1000.0)] {
            sheet3(
                s,
                C(0xa9adab),
                &[
                    up(e, eave - 0.08 + lift),
                    up(g, eave - 0.08 + lift),
                    up(q, ridge + lift),
                    up(p, ridge + lift),
                ],
                face,
            );
        }
        posts(s, e, g, [eave - 0.07; 2], [0.05, 0.12], C(0x8d918f));
    }
    for (end, [e, g]) in [(p, [a, d]), (q, [b, c])] {
        let inner = |r: Vec2| r.lerp((p + q) / 2.0, 0.08);
        let tri = [
            up(inner(e), eave - 0.02),
            up(inner(g), eave - 0.02),
            up(inner(end), ridge - 0.04),
        ];
        for way in [1.0f32, -1.0] {
            sheet3(
                s,
                M(Mat::Bark),
                &tri,
                up(end, eave) + up((end - (p + q) / 2.0) * 10.0 * way, 0.0),
            );
        }
    }
    for line in TIMBER {
        for w in line.windows(2) {
            posts(
                s,
                w[0],
                w[1],
                [map::ground(w[0]) + 0.08, map::ground(w[1]) + 0.08],
                [0.15, 0.2],
                wood,
            );
        }
    }
    // The play set: a deck with a roof, a green slide, and two swings.
    let [x0, z0, x1, z1] = PLAY;
    let y = map::ground(vec2(-8279.8, 807.4));
    let green = C(0x1f7a4d);
    for x in [x0 + 0.06, x1 - 0.06] {
        for z in [z0 + 0.06, z1 - 0.06] {
            posts(s, vec2(x, z), vec2(x, z + 0.001), [y - 0.3, y + 2.7], [0.1, 0.1], wood);
        }
        posts(s, vec2(x, z0), vec2(x, z1), [y + 2.0; 2], [0.05, 0.12], wood);
    }
    block(
        s,
        wood,
        Vec3::new((x0 + x1) / 2.0, y + 1.25, (z0 + z1) / 2.0),
        Vec3::X,
        Vec3::new(x1 - x0, 0.08, z1 - z0),
    );
    let top = [
        vec2(x0 - 0.1, z0 - 0.1),
        vec2(x1 + 0.1, z0 - 0.1),
        vec2(x1 + 0.1, z1 + 0.1),
        vec2(x0 - 0.1, z1 + 0.1),
    ];
    let peak = Vec3::new((x0 + x1) / 2.0, y + 3.3, (z0 + z1) / 2.0);
    for i in 0..4 {
        let (a, b) = (up(top[i], y + 2.65), up(top[(i + 1) % 4], y + 2.65));
        sheet3(s, green, &[a, b, peak], (a + b) / 2.0 + Vec3::Y * 50.0);
        sheet3(s, green, &[a, b, peak], peak - Vec3::Y * 50.0);
    }
    posts(
        s,
        vec2(-8279.8, z1),
        vec2(-8279.8, 811.6),
        [y + 1.3, y + 0.25],
        [0.55, 0.06],
        green,
    );
    for x in [-8280.1, -8279.5] {
        posts(s, vec2(x, z1), vec2(x, 811.6), [y + 1.4, y + 0.35], [0.05, 0.2], green);
    }
    posts(
        s,
        vec2(x1, 807.4),
        vec2(-8276.2, 807.4),
        [y + 2.35; 2],
        [0.1, 0.14],
        wood,
    );
    for [x, z] in SWINGS {
        posts(
            s,
            vec2(x, z),
            vec2(-8276.2, 807.4),
            [y - 0.2, y + 2.35],
            [0.09, 0.09],
            wood,
        );
    }
    for x in [-8278.3, -8277.2] {
        for d in [-0.22, 0.22] {
            posts(
                s,
                vec2(x + d, 807.4),
                vec2(x + d, 807.401),
                [y + 0.5, y + 2.3],
                [0.015, 0.015],
                STEEL,
            );
        }
        posts(
            s,
            vec2(x - 0.24, 807.4),
            vec2(x + 0.24, 807.4),
            [y + 0.5; 2],
            [0.18, 0.03],
            green,
        );
    }
}
