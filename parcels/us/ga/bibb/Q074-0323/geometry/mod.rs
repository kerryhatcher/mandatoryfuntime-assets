//! 913 Washington Avenue: a narrow wooden house of two storeys, nearly black, with a roof of pinkish metal shingles and a
//! carved turquoise door. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-913.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, flight, gablets, iron_rail, siding, window},
            kit::Model,
            outdoors::{self, shrub, young_tree},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0323"],
    address: "913 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, its porch, the lower part behind, and their roofs",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: boards, windows, door, porch with its lattice and rails, small gable on the roof, chimney, steps, gravel bed with plants and a boulder, drive of dark brick, cypresses",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Windows of the western side",
            known: Known::Seen,
            from: "Google Street View from 923 Washington Avenue, June 2023. Their places are by eye",
        },
        Evidence {
            what: "Windows of the eastern side and the back, and the back door",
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
    at: Vec2::new(-541.0, 329.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(MAIN), TOP),
            (SITE.plan(REAR), 31.4),
            (SITE.plan(PORCH), 30.0),
        ]
    },

    contents: draw,
    ground: lay,
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-541.5, 338.0, -19.0));

const BOARD: Ink = C(0x3b3a35);
const LINE: Ink = C(0x2d2c29);
const TRIM: Ink = C(0x46443d);
const CREAM: Ink = C(0xe0d9c4);
const SHINGLE: Ink = C(0xc4917a);
const WALLS: [Ink; 4] = [BOARD, LINE, TRIM, C(0x55504a)];
const PAINT: Paint = Paint {
    trim: CREAM,
    shade: C(0xb9b29e),
    shutter: BOARD,
};
const PANES: Sash = Sash {
    panes: [1, 1],
    shutters: false,
    cornice: false,
};

const MAIN: [f32; 4] = [0.0, 0.3, 7.7, 12.0];
const REAR: [f32; 4] = [0.6, 12.0, 7.2, 16.5];
const PORCH: [f32; 4] = [-0.2, -1.5, 7.9, 0.3];
/// Below the lowest ground, which falls 2 m to the back.
const FOOT: f32 = 23.0;
const FLOOR: f32 = 26.45;
const EAVES: f32 = 32.85;
const TOP: f32 = 36.5;
const POSTS: [f32; 4] = [-0.05, 2.5, 5.0, 7.75];
const DOOR: f32 = 6.2;
/// Three narrow cypresses on the line to the next house.
const CYPRESSES: [[f32; 2]; 3] = [[9.0, -1.3], [9.05, -0.4], [9.1, 0.6]];
const YOUNG_TREE: [f32; 2] = [-2.4, -1.6];
/// Tufts of grass and yucca in the gravel, with their size.
const TUFTS: [([f32; 2], f32); 7] = [
    ([-1.2, -2.6], 0.4),
    ([0.6, -2.4], 0.3),
    ([1.9, -2.3], 0.42),
    ([3.4, -2.2], 0.32),
    ([4.3, -2.35], 0.36),
    ([-0.9, -0.6], 0.42),
    ([2.9, -2.75], 0.22),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Charcoal, SITE.plan(MAIN), FOOT, EAVES - 0.05);
    m.solid(Mat::Charcoal, SITE.plan(REAR), FOOT, 28.75);
    m.floor(SITE.plan(PORCH), FLOOR, 0.14, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::Charcoal,
        SITE.plan([PORCH[0] + 0.1, PORCH[1] + 0.1, PORCH[2] - 0.1, PORCH[3]]),
        24.5,
        FLOOR - 0.13,
    );
    let (foot, head) = (SITE.at(6.45, PORCH[1] - 0.62), SITE.at(6.45, PORCH[1]));
    flight(&mut m, foot, head, 2.6, [map::ground(foot), FLOOR], Mat::Concrete);
    m
});

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    gablets(
        s,
        &SITE,
        [SHINGLE, CREAM, C(0x3a3936)],
        [-0.4, -0.15, 8.1, 12.4],
        [EAVES, 34.75, 34.2, TOP],
        [1.8, 10.8],
    );
    // The low roof behind, with a slope at its end.
    let [u0, v0, u1, v1] = REAR;
    SITE.hip(
        s,
        SHINGLE,
        [u0 - 0.35, v0, u1 + 0.35, v1 + 0.35],
        [3.85, v0, 3.95, 15.0],
        [28.8, 31.35],
    );
    // The dark board in the front gable, and the boxed eaves.
    slab(s, C(0x2f2f2d), SITE.facing(1.8), [3.6, 4.1], [34.8, 35.75], [0.0, 0.03]);
    for (f, across) in [
        (SITE.facing(MAIN[1]), [MAIN[0], MAIN[2]]),
        (SITE.behind(MAIN[3]), [-MAIN[2], -MAIN[0]]),
        (SITE.left(MAIN[0]), [-MAIN[3], -MAIN[1]]),
        (SITE.right(MAIN[2]), [MAIN[1], MAIN[3]]),
    ] {
        slab(s, CREAM, f, across, [EAVES - 0.42, EAVES - 0.04], [0.05, 0.34]);
    }
    SITE.chimney(s, C(0xd9d5ca), [1.2, 8.3], [0.32, 0.32], [EAVES, 36.7]);
    grounds(s);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(MAIN[1]);
    siding(s, WALLS, f, [MAIN[0], MAIN[2]], [FLOOR - 0.1, FLOOR, EAVES - 0.4]);
    for u in [1.55, 3.5, 6.05] {
        window(s, &PAINT, f, [u, 0.39], [30.05, 31.95], PANES);
    }
    for u in [1.55, 3.5] {
        window(s, &PAINT, f, [u, 0.4], [26.95, 28.45], PANES);
    }
    // The carved door: turquoise, with darker leaves and stems.
    slab(s, TRIM, f, [DOOR - 0.6, DOOR + 0.6], [FLOOR, FLOOR + 2.2], [0.0, 0.05]);
    slab(
        s,
        C(0x2f9c8c),
        f,
        [DOOR - 0.47, DOOR + 0.47],
        [FLOOR + 0.02, FLOOR + 2.05],
        [0.05, 0.066],
    );
    let carved = C(0x23776c);
    for way in [-1.0, 1.0] {
        let mut from = [DOOR + way * 0.08, FLOOR + 0.12];
        for i in 1..=9 {
            let to = [
                DOOR + way * (0.22 + 0.13 * (i as f32 * 1.3).sin()),
                FLOOR + 0.12 + i as f32 * 0.2,
            ];
            bar(s, carved, f, from, to, 0.03, [0.066, 0.074]);
            disc(s, carved, f, [to[0] + way * 0.06, to[1] - 0.05], 0.05, 0.072);
            from = to;
        }
    }
    slab(
        s,
        M(Mat::Metal),
        f,
        [DOOR - 0.41, DOOR - 0.36],
        [FLOOR + 0.95, FLOOR + 1.1],
        [0.066, 0.1],
    );
    slab(
        s,
        C(0x8a4a2c),
        f,
        [DOOR - 0.45, DOOR + 0.45],
        [FLOOR + 0.001, FLOOR + 0.013],
        [0.14, 0.6],
    );
    for (i, digit) in ["9", "1", "3"].into_iter().enumerate() {
        s.letters(
            Mat::Trim,
            digit,
            f.p(DOOR - 0.85, FLOOR + 1.85 - i as f32 * 0.2, 0.03),
            f.right,
            f.out,
            0.016,
        );
    }
}

fn sides(s: &mut Scene) {
    let y = [FOOT, 26.2, EAVES - 0.4];
    let (west, east, back) = (SITE.left(MAIN[0]), SITE.right(MAIN[2]), SITE.behind(MAIN[3]));
    siding(s, WALLS, west, [-MAIN[3], -MAIN[1]], y);
    siding(s, WALLS, east, [MAIN[1], MAIN[3]], y);
    siding(s, WALLS, back, [-MAIN[2], -MAIN[0]], [28.0, 28.1, EAVES - 0.4]);
    for v in [2.6, 5.8, 9.6] {
        window(s, &PAINT, west, [-v, 0.38], [30.05, 31.9], PANES);
        window(s, &PAINT, west, [-v, 0.38], [26.95, 28.7], PANES);
        window(s, &PAINT, east, [v, 0.38], [30.05, 31.9], PANES);
    }
    for u in [-5.8, -2.0] {
        window(s, &PAINT, back, [u, 0.38], [31.0, 32.1], PANES);
    }
    let y = [FOOT, 25.2, 28.75];
    siding(s, WALLS, SITE.left(REAR[0]), [-REAR[3], -REAR[1]], y);
    siding(s, WALLS, SITE.right(REAR[2]), [REAR[1], REAR[3]], y);
    let back = SITE.behind(REAR[3]);
    siding(s, WALLS, back, [-REAR[2], -REAR[0]], y);
    window(s, &PAINT, back, [-5.4, 0.4], [26.4, 27.9], PANES);
    let ground = map::ground(SITE.at(2.2, REAR[3] + 0.4));
    slab(
        s,
        CREAM,
        back,
        [-2.75, -1.65],
        [ground - 0.1, ground + 2.15],
        [0.0, 0.055],
    );
    slab(
        s,
        C(0x2f7a70),
        back,
        [-2.65, -1.75],
        [ground, ground + 2.05],
        [0.055, 0.07],
    );
}

fn porch(s: &mut Scene) {
    let edge = PORCH[1] + 0.12;
    let f = SITE.facing(edge);
    for u in POSTS {
        let p = SITE.at(u, edge);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (FLOOR, 0.085),
                (FLOOR + 0.85, 0.085),
                (FLOOR + 0.9, 0.06),
                (FLOOR + 1.1, 0.075),
                (FLOOR + 1.7, 0.055),
                (FLOOR + 1.78, 0.085),
                (29.0, 0.085),
            ],
            8,
            0.0,
        );
    }
    // A frieze of small square holes under the roof, and a rail of the same pattern.
    let lattice = |s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2]| {
        for y in [low, (low + high) / 2.0, high] {
            slab(s, TRIM, f, [a, b], [y - 0.025, y + 0.025], [-0.025, 0.025]);
        }
        let count = ((b - a) / 0.2).round().max(1.0) as usize;
        for i in 0..=count {
            let u = a + (b - a) * i as f32 / count as f32;
            slab(s, TRIM, f, [u - 0.03, u + 0.03], [low, high], [-0.02, 0.02]);
        }
    };
    lattice(s, f, [POSTS[0], POSTS[3]], [28.62, 28.94]);
    lattice(s, f, [POSTS[0], POSTS[2]], [FLOOR + 0.12, FLOOR + 0.82]);
    for u in [POSTS[0], POSTS[3]] {
        lattice(s, SITE.right(u), [edge, MAIN[1]], [28.62, 28.94]);
        lattice(s, SITE.right(u), [edge, MAIN[1]], [FLOOR + 0.12, FLOOR + 0.82]);
    }
    let [u0, _, u1, v1] = PORCH;
    SITE.slope(
        s,
        [SHINGLE, TRIM],
        &[
            [u0 - 0.2, 29.0, PORCH[1] - 0.2],
            [u1 + 0.2, 29.0, PORCH[1] - 0.2],
            [u1 + 0.2, 29.85, v1],
            [u0 - 0.2, 29.85, v1],
        ],
    );
    SITE.cuboid(
        s,
        TRIM,
        [u0 - 0.2, u1 + 0.2],
        [28.9, 28.99],
        [PORCH[1] - 0.2, PORCH[1] - 0.15],
    );
    for u in [5.15, 7.75] {
        let foot = PORCH[1] - 0.6;
        iron_rail(
            s,
            &SITE,
            &[[u, map::ground(SITE.at(u, foot)), foot], [u, FLOOR, PORCH[1]]],
        );
    }
}

fn grounds(s: &mut Scene) {
    let ground = |[u, v]: [f32; 2]| map::ground(SITE.at(u, v));
    for ([u, v], size) in TUFTS {
        shrub(s, SITE.at(u, v), size, Mat::FreshLeaf);
    }
    // A pale boulder, and a black pot at the steps.
    outdoors::boulder(s, SITE.at(3.9, -2.55), ground([3.9, -2.55]) + 0.12, 0.36);
    let p = SITE.at(4.75, -1.85);
    let y = ground([4.75, -1.85]);
    lathe(
        s,
        C(0x1f2021),
        [p.x, p.y],
        &[(y, 0.12), (y + 0.5, 0.19), (y + 0.51, 0.15)],
        10,
        0.0,
    );
    lathe(
        s,
        M(Mat::FreshLeaf),
        [p.x, p.y],
        &[(y + 0.45, 0.05), (y + 0.75, 0.24), (y + 0.95, 0.03)],
        7,
        0.0,
    );
    for at in CYPRESSES {
        let (p, y) = (SITE.at(at[0], at[1]), ground(at));
        lathe(
            s,
            M(Mat::DarkLeaf),
            [p.x, p.y],
            &[
                (y - 0.1, 0.2),
                (y + 0.5, 0.34),
                (y + 2.2, 0.36),
                (y + 4.0, 0.24),
                (y + 5.6, 0.03),
            ],
            9,
            0.0,
        );
    }
    young_tree(s, SITE.at(YOUNG_TREE[0], YOUNG_TREE[1]), 5.4, Mat::FreshLeaf);
}

fn drive() -> Vec<[f32; 2]> {
    SITE.outline(&[[-6.0, -4.3], [-3.0, -3.4], [-3.0, 4.6], [-6.0, 4.6]])
}

fn lay(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RedPaver, &drive(), 1);
    // Dark gravel round the plants.
    s.lay(
        tile,
        Mat::Asphalt,
        &SITE.outline(&[
            [-3.0, -3.4],
            [5.0, -2.5],
            [5.0, -1.4],
            [-0.3, -1.4],
            [-0.3, 0.6],
            [-3.0, 0.6],
        ]),
        1,
    );
}

#[test]
fn a_visitor_can_walk_to_the_door_and_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [6.4, -3.6],
        [-4.0, -3.4, 8.6, 18.0],
        &[
            ("the door", [DOOR, -0.4], FLOOR),
            ("the back", [4.0, 17.4], map::ground(SITE.at(4.0, 17.4))),
        ],
    );
}
