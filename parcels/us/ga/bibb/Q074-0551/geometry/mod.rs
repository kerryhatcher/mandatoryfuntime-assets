//! 870 High Street: a brick office of one storey from about 1970 at the corner of Spring Street, with a hipped front, a long
//! wing with dormers beside it, and its car park. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, which is west, and `v`
//! in from it. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-870.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, iron_rail, leaf, window},
            kit::Model,
            lot::{Edge, Lot},
            outdoors::shrub,
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0551", "Q074-0668"],
    address: "870 High St",
    evidence: &[
        Evidence {
            what: "Size, place and height of all parts, their roofs, the dormers and the two white boxes on the roof",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: brick, windows with grilles, entrance with its pediment, brick walk and ramp with rails, sign, shrubs",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Southern end of the wing: gable with louvres, window with blue shutters, brick ledge, machine",
            known: Known::Seen,
            from: "Macon Magazine's photo of the house next door, March 2022",
        },
        Evidence {
            what: "Car park with its painted lines, paving, machines behind",
            known: Known::Measured,
            from: "County aerial photo of 2025, to about 0.4 m",
        },
        Evidence {
            what: "Windows and doors of the other sides, and the front of the dormers",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The inside is left out, as nothing shows it",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-480.0, 531.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(FRONT), 32.0),
            (SITE.plan(BACK), 30.7),
            (SITE.plan(WING), 31.9),
            (SITE.plan(BUMP), 31.2),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Mulch, &SITE.plan([-0.2, -2.6, 16.6, 0.5]), 1);
        LOT.lay(s, tile);
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-466.8, 516.0, 180.0));

/// The car park at Spring Street, the drives, and the yard behind, in the block's coordinates.
static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Concrete,
            &[
                [-499.0, 512.2],
                [-485.0, 512.2],
                [-485.0, 519.0],
                [-492.6, 519.4],
                [-492.6, 527.0],
                [-495.0, 527.0],
                [-495.0, 542.0],
                [-492.6, 542.0],
                [-492.6, 550.0],
                [-504.8, 550.0],
                [-504.8, 516.0],
            ],
            true,
        ),
        (
            Mat::Asphalt,
            &[
                [-504.8, 550.0],
                [-484.0, 549.8],
                [-484.0, 541.6],
                [-467.0, 541.6],
                [-467.0, 553.4],
                [-504.8, 553.4],
            ],
            true,
        ),
        (
            Mat::Concrete,
            &[
                [-477.0, 541.6],
                [-474.4, 541.6],
                [-474.2, 545.6],
                [-475.7, 546.6],
                [-477.2, 545.6],
            ],
            true,
        ),
    ],
    lines: &[
        [[-504.3, 518.7], [-499.6, 515.9]],
        [[-504.3, 522.0], [-499.6, 519.2]],
        [[-504.3, 525.3], [-499.6, 522.5]],
        [[-504.3, 528.6], [-499.6, 525.8]],
        [[-504.3, 531.9], [-499.6, 529.1]],
        [[-504.3, 535.2], [-499.6, 532.4]],
        [[-504.3, 538.5], [-499.6, 535.7]],
        [[-504.3, 541.8], [-499.6, 539.0]],
        [[-504.3, 545.1], [-499.6, 542.3]],
        [[-504.3, 548.4], [-499.6, 545.6]],
    ],
    edges: &[Edge {
        mat: Mat::Concrete,
        line: &[[-499.4, 512.4], [-504.9, 515.8], [-504.9, 548.8]],
        thick: 0.15,
        high: 0.12,
    }],
    hedges: &[],
    shrubs: &[],
};

const BRICK: Ink = M(Mat::RedBrick);
const WHITE: Ink = C(0xeeece6);
const STONE: Ink = C(0xcfc5b1);
const ROOF: Ink = C(0x4a4c4d);
const IRON: Ink = C(0x1e2022);
const BLUE: Ink = C(0x6f93bd);
const PLAIN: Paint = Paint {
    trim: WHITE,
    shade: C(0xc8c6bf),
    shutter: BLUE,
};
const PANES: Sash = Sash {
    panes: [4, 3],
    shutters: false,
    cornice: false,
};
const SHUT: Sash = Sash {
    panes: [3, 2],
    shutters: true,
    cornice: false,
};

const FRONT: [f32; 4] = [0.4, 0.4, 16.4, 9.5];
const BACK: [f32; 4] = [0.8, 9.5, 16.2, 25.0];
const WING: [f32; 4] = [16.8, 3.4, 25.2, 33.2];
/// The part of the wing that stands further out, under the dormers.
const BUMP: [f32; 4] = [25.2, 11.0, 27.6, 26.0];
/// Below the lowest ground, which falls 2 m to the back.
const FOOT: f32 = 22.4;
const FLOOR: f32 = 25.1;
const EAVES: f32 = 28.0;
const TOP: f32 = 31.9;
/// The recess of the entrance: its two sides and its depth from the front.
const RECESS: ([f32; 2], f32) = ([7.72, 9.68], 1.1);
const DOOR: f32 = 8.7;
const WALK: [f32; 2] = [7.3, 10.1];
/// The ramp off the walk to the east: its two edges in `v`, and its eastern end.
const RAMP: ([f32; 2], f32) = ([-2.3, -1.1], 0.8);
const DORMERS: [f32; 3] = [13.3, 18.0, 22.7];
const SHRUBS: [([f32; 2], f32); 9] = [
    ([11.0, -1.3], 0.5),
    ([12.4, -1.6], 0.7),
    ([13.0, -0.6], 0.5),
    ([15.6, -1.2], 0.95),
    ([17.6, -1.2], 0.8),
    ([5.6, -4.0], 0.55),
    ([4.2, -0.3], 0.35),
    ([2.4, -0.3], 0.35),
    ([0.6, -0.3], 0.35),
];

/// The height of the walk, from the pavement up to the entrance.
fn walk(v: f32) -> f32 {
    let foot = map::ground(SITE.at(DOOR, -4.9));
    foot + (FLOOR - foot) * ((v + 4.9) / 4.5).clamp(0.0, 1.0)
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let brick = Mat::RedBrick;
    let ([a, b], deep) = RECESS;
    let [u0, v0, u1, v1] = FRONT;
    let wall = EAVES - 0.35;
    m.solid(brick, SITE.plan([u0, v0, a, v0 + deep]), FOOT, wall);
    m.solid(brick, SITE.plan([b, v0, u1, v0 + deep]), FOOT, wall);
    m.solid(brick, SITE.plan([u0, v0 + deep, u1, v1]), FOOT, wall);
    m.solid(brick, SITE.plan([a, v0, b, v0 + deep]), 27.4, wall);
    m.floor(
        SITE.plan([a - 0.02, v0 - 0.02, b + 0.02, v0 + deep]),
        FLOOR,
        0.6,
        Mat::RedPaver,
        brick,
    );
    m.solid(brick, SITE.plan(BACK), FOOT, 27.55);
    m.solid(brick, SITE.plan(WING), FOOT, wall);
    m.solid(
        brick,
        SITE.plan([BUMP[0] - 0.01, BUMP[1], BUMP[2], BUMP[3]]),
        FOOT,
        wall - 0.01,
    );
    // The brick walk rises to the entrance, and a ramp falls from it to the east.
    let wide = WALK[1] - WALK[0];
    let middle = (WALK[0] + WALK[1]) / 2.0;
    m.ramp(
        SITE.at(middle, -4.9),
        SITE.at(middle, v0),
        wide,
        walk(-4.9),
        walk(v0),
        0.1,
        Mat::RedPaver,
        brick,
    );
    let ([near, far], end) = RAMP;
    let across = (near + far) / 2.0;
    let (high, low) = (walk(across), map::ground(SITE.at(end, across)));
    m.ramp(
        SITE.at(WALK[0], across),
        SITE.at(end, across),
        far - near,
        high,
        low,
        0.1,
        Mat::RedPaver,
        brick,
    );
    let parts = 6;
    for i in 0..parts {
        let part = |i: usize| i as f32 / parts as f32;
        let v = |i: usize| -4.9 + (v0 + 4.9) * part(i);
        m.solid(
            brick,
            SITE.plan([WALK[0], v(i), WALK[1], v(i + 1)]),
            FOOT,
            walk(v(i)) - 0.08,
        );
        let u = |i: usize| WALK[0] + (end - WALK[0]) * part(i);
        m.solid(
            brick,
            SITE.plan([u(i + 1), near, u(i), far]),
            FOOT,
            high + (low - high) * part(i + 1) - 0.08,
        );
    }
    // The ledge of brick at the southern end of the wing.
    let ledge = [22.0, WING[3], WING[2], WING[3] + 0.45];
    let y = map::ground(SITE.at(23.6, WING[3] + 0.8));
    m.solid(brick, SITE.plan(ledge), FOOT, y + 0.55);
    m
});

/// The iron rails, each with the height of what it stands on: at both sides of the walk, and of the ramp.
fn rails() -> Vec<Vec<[f32; 3]>> {
    let ([near, far], end) = RAMP;
    let across = (near + far) / 2.0;
    let (high, low) = (walk(across), map::ground(SITE.at(end, across)));
    let ramp = |u: f32| high + (low - high) * (WALK[0] - u) / (WALK[0] - end);
    let at = |u: f32, v: f32| [u, walk(v), v];
    let [a, b] = [WALK[0] + 0.08, WALK[1] - 0.08];
    vec![
        vec![at(a, -4.3), at(a, near)],
        vec![at(a, far), at(a, -0.1)],
        vec![at(b, -4.3), at(b, -0.1)],
        vec![[a, ramp(a), near], [end + 0.3, ramp(end + 0.3), near]],
        vec![[a, ramp(a), far], [end + 0.3, ramp(end + 0.3), far]],
    ]
}

/// Where the sign's two posts, the green box at the pavement and the machines stand.
const SIGN: [f32; 2] = [5.2, 6.7];
const CABINET: [f32; 2] = [3.2, -3.6];
const COOLERS: [[f32; 4]; 3] = [[8.9, 27.4, 1.1, 1.1], [8.9, 28.65, 1.1, 1.1], [20.9, 34.3, 1.0, 1.0]];

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    LOT.draw(s);
    front(s);
    sides(s);
    roofs(s);
    for line in rails() {
        iron_rail(s, &SITE, &line);
    }
    grounds(s);
}

/// A white window with a lintel and a sill of pale stone, and an iron grille before it if `barred`.
fn opening(s: &mut Scene, f: Face, u: f32, y: [f32; 2], sash: Sash, barred: bool) {
    let half = 0.47;
    window(s, &PLAIN, f, [u, half], y, sash);
    slab(
        s,
        STONE,
        f,
        [u - half - 0.22, u + half + 0.22],
        [y[1] + 0.12, y[1] + 0.34],
        [0.0, 0.035],
    );
    slab(
        s,
        STONE,
        f,
        [u - half - 0.18, u + half + 0.18],
        [y[0] - 0.14, y[0] - 0.02],
        [0.0, 0.09],
    );
    if barred {
        for i in 0..=6 {
            let at = u - half + 2.0 * half * i as f32 / 6.0;
            slab(
                s,
                IRON,
                f,
                [at - 0.008, at + 0.008],
                [y[0] - 0.02, y[1] + 0.06],
                [0.11, 0.126],
            );
        }
        for y in [y[0] + 0.12, (y[0] + y[1]) / 2.0, y[1] - 0.1] {
            slab(
                s,
                IRON,
                f,
                [u - half - 0.04, u + half + 0.04],
                [y - 0.012, y + 0.012],
                [0.09, 0.11],
            );
        }
    }
}

fn front(s: &mut Scene) {
    let f = SITE.facing(FRONT[1]);
    for u in [2.3, 5.1, 12.0, 14.8] {
        opening(s, f, u, [25.5, 27.35], PANES, true);
    }
    // The entrance, set back between flat columns under a low gable.
    let ([a, b], deep) = RECESS;
    let back = SITE.facing(FRONT[1] + deep);
    slab(s, WHITE, back, [a, b], [FLOOR, 27.4], [0.0, 0.04]);
    leaf(s, back, [DOOR, 0.47], [FLOOR, FLOOR + 2.1], [C(0x34383b), C(0x24282a)]);
    for way in [-1.0, 1.0] {
        let u = DOOR + way * 0.7;
        panel(
            s,
            M(Mat::Glass),
            back,
            [u - 0.12, u + 0.12],
            [FLOOR + 0.55, FLOOR + 2.05],
            0.046,
        );
        for y in [0.92, 1.3, 1.68] {
            slab(
                s,
                WHITE,
                back,
                [u - 0.12, u + 0.12],
                [FLOOR + y, FLOOR + y + 0.025],
                [0.046, 0.055],
            );
        }
        let u = DOOR + way * 1.2;
        slab(s, WHITE, f, [u - 0.21, u + 0.21], [FLOOR - 0.02, 27.4], [0.0, 0.12]);
        slab(
            s,
            WHITE,
            f,
            [u - 0.26, u + 0.26],
            [FLOOR - 0.02, FLOOR + 0.16],
            [0.12, 0.16],
        );
        slab(s, WHITE, f, [u - 0.26, u + 0.26], [27.2, 27.32], [0.12, 0.16]);
        // The white lining of the recess.
        let side = if way < 0.0 { SITE.right(a) } else { SITE.left(b) };
        let across = if way < 0.0 {
            [FRONT[1], FRONT[1] + deep]
        } else {
            [-FRONT[1] - deep, -FRONT[1]]
        };
        slab(s, WHITE, side, across, [FLOOR, 27.4], [0.0, 0.02]);
    }
    SITE.level(
        s,
        WHITE,
        &[[a, FRONT[1]], [b, FRONT[1]], [b, FRONT[1] + deep], [a, FRONT[1] + deep]],
        27.395,
        false,
    );
    slab(s, WHITE, f, [DOOR - 1.5, DOOR + 1.5], [27.4, 27.75], [0.0, 0.14]);
    s.letters(
        Mat::Trim,
        "870",
        back.p(DOOR, FLOOR + 1.75, 0.08),
        back.right,
        back.out,
        0.012,
    );
}

fn sides(s: &mut Scene) {
    let (east, back) = (SITE.left(BACK[0]), SITE.behind(BACK[3]));
    for v in [12.0, 15.6, 19.2, 22.8] {
        opening(s, east, -v, [25.5, 27.1], PANES, false);
    }
    opening(s, SITE.left(FRONT[0]), -5.0, [25.5, 27.35], PANES, false);
    for u in [-13.6, -3.4] {
        opening(s, back, u, [25.5, 27.1], PANES, false);
    }
    let door = |s: &mut Scene, f: Face, u: f32, floor: f32| {
        slab(
            s,
            WHITE,
            f,
            [u - 0.58, u + 0.58],
            [floor - 0.05, floor + 2.2],
            [0.0, 0.05],
        );
        leaf(s, f, [u, 0.47], [floor, floor + 2.08], [C(0x34383b), C(0x24282a)]);
    };
    door(s, back, -5.6, map::ground(SITE.at(5.6, BACK[3] + 0.4)));
    // The wing: its two gable ends, and the long side to the car park.
    let (north, south, west) = (SITE.facing(WING[1]), SITE.behind(WING[3]), SITE.right(WING[2]));
    opening(s, north, 21.0, [25.8, 27.3], SHUT, false);
    opening(s, south, -23.3, [25.8, 27.3], SHUT, false);
    for v in [7.2, 29.6] {
        opening(s, west, v, [25.8, 27.3], SHUT, false);
    }
    let out = SITE.right(BUMP[2]);
    for v in [13.3, 22.7] {
        opening(s, out, v, [25.8, 27.3], SHUT, false);
    }
    door(s, out, 18.0, map::ground(SITE.at(BUMP[2] + 0.4, 18.0)));
}

fn roofs(s: &mut Scene) {
    let trim =
        |s: &mut Scene, f: Face, across: [f32; 2], y: f32| slab(s, WHITE, f, across, [y - 0.3, y - 0.03], [0.0, 0.36]);
    // The front has a slope on every side, and a small gable over the entrance.
    let [u0, v0, u1, v1] = FRONT;
    SITE.hip(
        s,
        ROOF,
        [u0 - 0.4, v0 - 0.4, u1 + 0.4, v1 + 0.4],
        [4.9, 4.92, 12.2, 4.98],
        [EAVES, TOP],
    );
    trim(s, SITE.facing(v0), [u0 - 0.3, u1 + 0.3], EAVES);
    trim(s, SITE.left(u0), [-v1, -v0], EAVES);
    trim(s, SITE.behind(v1), [-u1, -u0], EAVES);
    SITE.gable(
        s,
        [ROOF, WHITE, WHITE],
        [DOOR - 1.65, v0 - 0.62, DOOR + 1.65, 1.5],
        true,
        [27.85, 28.75],
        0.3,
    );
    let f = SITE.facing(v0 - 0.32);
    for way in [-1.0, 1.0] {
        bar(
            s,
            C(0xc8c6bf),
            f,
            [DOOR + way * 1.2, 27.98],
            [DOOR, 28.6],
            0.05,
            [0.0, 0.03],
        );
    }
    for u in [4.9, 11.5] {
        SITE.cuboid(s, WHITE, [u - 0.5, u + 0.5], [30.8, 32.8], [4.85, 5.85]);
        SITE.cuboid(s, C(0x6a6c6c), [u - 0.56, u + 0.56], [32.8, 32.88], [4.79, 5.91]);
    }
    // The back is lower and flatter, with a slope at its southern end.
    let [u0, _, u1, v1] = BACK;
    SITE.hip(
        s,
        ROOF,
        [u0 - 0.4, 6.0, u1 + 0.4, v1 + 0.4],
        [8.45, 6.2, 8.55, 20.8],
        [27.75, 30.6],
    );
    trim(s, SITE.left(u0), [-v1, -9.9], 27.75);
    trim(s, SITE.behind(v1), [-u1, -u0], 27.75);
    // The wing with its louvred gables and three dormers.
    let [u0, v0, u1, v1] = WING;
    SITE.gable(
        s,
        [ROOF, WHITE, BRICK],
        [u0 - 0.4, v0 - 0.3, u1 + 0.4, v1 + 0.3],
        true,
        [EAVES, 31.8],
        0.3,
    );
    let middle = (u0 + u1) / 2.0;
    for (f, at) in [(SITE.facing(v0), middle), (SITE.behind(v1), -middle)] {
        for way in [-1.0, 1.0] {
            bar(
                s,
                WHITE,
                f,
                [at + way * 4.55, EAVES - 0.14],
                [at, 31.68],
                0.26,
                [0.0, 0.3],
            );
        }
        for i in 0..9 {
            let y = 30.0 + i as f32 * 0.14;
            let half = (31.4 - y) * 1.1;
            if half > 0.08 {
                slab(s, WHITE, f, [at - half, at + half], [y, y + 0.08], [0.0, 0.04]);
            }
        }
    }
    let fall = (31.8 - EAVES) / (u1 + 0.4 - middle);
    trim(s, SITE.right(u1), [v0, BUMP[1]], EAVES);
    trim(s, SITE.right(u1), [BUMP[3], v1], EAVES);
    let [_, v0, u1, v1] = BUMP;
    let joint = 24.4;
    let high = 31.8 - (joint - middle) * fall + 0.03;
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [joint, high, v0 - 0.25],
            [u1 + 0.4, EAVES, v0 - 0.25],
            [u1 + 0.4, EAVES, v1 + 0.25],
            [joint, high, v1 + 0.25],
        ],
    );
    trim(s, SITE.right(u1), [v0, v1], EAVES);
    for (f, way) in [(SITE.facing(v0), 1.0), (SITE.behind(v1), -1.0)] {
        poly(
            s,
            BRICK,
            f,
            &[
                [way * 25.2, EAVES - 0.35],
                [way * u1, EAVES - 0.35],
                [way * u1, EAVES + 0.05],
                [way * 25.2, high - 0.45],
            ],
            0.0,
        );
    }
    for v in DORMERS {
        SITE.gable(
            s,
            [ROOF, WHITE, WHITE],
            [middle + 1.0, v - 1.05, 25.75, v + 1.05],
            false,
            [30.15, 30.95],
            0.2,
        );
        let wall = 25.55;
        SITE.cuboid(s, WHITE, [middle + 1.8, wall], [28.6, 30.2], [v - 0.85, v + 0.85]);
        window(
            s,
            &PLAIN,
            SITE.right(wall),
            [v, 0.42],
            [29.15, 30.0],
            Sash {
                panes: [3, 2],
                shutters: false,
                cornice: false,
            },
        );
    }
}

fn grounds(s: &mut Scene) {
    for ([u, v], size) in SHRUBS {
        shrub(
            s,
            SITE.at(u, v),
            size,
            if size > 0.65 { Mat::FreshLeaf } else { Mat::DarkLeaf },
        );
    }
    // The sign: a white oval between two dark posts. It carries the number alone.
    let f = SITE.facing(-3.7);
    let y = map::ground(SITE.at(5.95, -3.7));
    for u in SIGN {
        slab(s, IRON, f, [u - 0.055, u + 0.055], [y - 0.2, y + 1.55], [-0.055, 0.055]);
    }
    let oval: Vec<[f32; 2]> = (0..20)
        .map(|i| {
            let turn = i as f32 / 20.0 * std::f32::consts::TAU;
            [5.95 + 0.62 * turn.cos(), y + 1.05 + 0.36 * turn.sin()]
        })
        .collect();
    prism(s, C(0xe4e0d4), f, &oval, [-0.03, 0.03]);
    slab(s, IRON, f, [SIGN[0], SIGN[1]], [y + 1.44, y + 1.5], [-0.02, 0.02]);
    s.letters(Mat::Charcoal, "870", f.p(5.95, y + 1.05, 0.036), f.right, f.out, 0.022);
    // A green box of the power or telephone company.
    let [u, v] = CABINET;
    let y = map::ground(SITE.at(u, v));
    SITE.cuboid(
        s,
        C(0x3f6e63),
        [u - 0.55, u + 0.55],
        [y - 0.1, y + 0.68],
        [v - 0.45, v + 0.45],
    );
    SITE.cuboid(
        s,
        C(0x37625a),
        [u - 0.58, u + 0.58],
        [y + 0.68, y + 0.74],
        [v - 0.48, v + 0.48],
    );
    for [u, v, ..] in COOLERS {
        let p = SITE.at(u, v);
        yard::cooler(s, p, map::ground(p), SITE.0.v);
    }
}

#[test]
fn a_visitor_can_walk_to_the_door_and_round_the_building() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [DOOR, -6.0],
        [-0.8, -5.0, 29.0, 35.5],
        &[
            ("the entrance", [DOOR, 0.9], FLOOR),
            (
                "the ramp",
                [3.0, -1.7],
                (walk(-1.7) - map::ground(SITE.at(0.8, -1.7))) * 2.2 / 6.5 + map::ground(SITE.at(0.8, -1.7)),
            ),
            ("the car park", [30.0, 18.0], map::ground(SITE.at(30.0, 18.0))),
        ],
    );
}
