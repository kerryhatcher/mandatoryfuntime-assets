//! 1037 High Street: a white wooden house of about 1890 behind a porch as high as its two storeys, on fluted columns, with
//! an arched entrance under a small balcony. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-1037.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::climb,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, arch_board, balusters, doric, flight, iron_rail, leaf, siding, urn, window},
            kit::Model,
            outdoors::{handrail, lantern},
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q073-0266"],
    address: "1037 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs and low parts behind, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "The whole front: columns, beam with its dentils, windows, entrance, balcony, steps with urns, hedge, steps and lamp at the pavement",
            known: Known::Seen,
            from: "Google Street View, June 2023, from before the house and from before 1061",
        },
        Evidence {
            what: "Machines on the roof of the porch, drive, and the brick posts of the fence behind",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and the height of the fence behind",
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
    at: Vec2::new(-711.0, 521.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(MAIN), 47.1),
            (SITE.plan(PORCH_ROOF), 43.6),
            (SITE.plan([WEST[0], WEST[1], MAIN[0], WEST[3]]), 45.7),
            (SITE.plan([REAR[0], MAIN[3], LOW[2], REAR[3]]), 41.3),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Paver, &SITE.outline(&WALK), 1);
        s.lay(tile, Mat::Concrete, &SITE.outline(&DRIVE), 1);
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-716.3, 531.4, -18.5));

const TRIM: Ink = C(0xf2f1ec);
const SHADE: Ink = C(0xc8c7c0);
const ROOF: Ink = C(0x55585b);
const BRICK: Ink = C(0x8f4a37);
const BOARDS: [Ink; 4] = [C(0xe9e8e3), C(0xc9c8c2), TRIM, SHADE];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const PLAIN: Sash = Sash {
    panes: [2, 1],
    shutters: false,
    cornice: true,
};
const WOOD: [Ink; 2] = [C(0x4a261c), C(0x331912)];

const MAIN: [f32; 4] = [1.8, 3.2, 14.9, 15.2];
/// The part under the western gable, and the parts of one storey behind.
const WEST: [f32; 4] = [0.4, 7.4, 1.8, 12.3];
const REAR: [f32; 4] = [0.3, 15.2, 5.2, 21.2];
const LOW: [f32; 4] = [5.2, 15.2, 14.6, 18.9];
const LOW_END: [f32; 4] = [5.2, 18.9, 9.4, 21.2];
/// The floor of the porch, and its roof.
const PORCH: [f32; 4] = [1.2, -1.4, 15.3, 3.2];
const PORCH_ROOF: [f32; 4] = [0.85, -1.75, 15.85, 3.3];
/// Below the lowest ground at the house.
const FOOT: f32 = 33.8;
const FLOOR: f32 = 36.05;
const EAVES: f32 = 43.3;
/// The foot of the deep beam on the columns.
const BEAM: f32 = 41.75;
/// The columns in front, and how far in they and the two at the wall stand.
const COLUMNS: [f32; 5] = [1.55, 4.6, 7.6, 10.6, 15.0];
const FRONT: f32 = -1.0;
const BACK: f32 = 2.88;
const THICK: f32 = 0.27;
/// Middle of the door, of the front steps and of those at the pavement.
const DOOR: f32 = 8.85;
const STEPS: f32 = 9.1;
const HALF: f32 = 1.15;
const FAR: [f32; 2] = [-3.55, -1.4];
const STAIR: f32 = 9.2;
const CLIMB: [[f32; 2]; 2] = [[-10.6, 33.48], [-9.6, 34.05]];
const WALK: [[f32; 2]; 4] = [[8.2, -9.6], [10.2, -9.6], [10.2, -3.55], [8.0, -3.55]];
const DRIVE: [[f32; 2]; 6] = [
    [14.7, -12.0],
    [15.5, -5.0],
    [15.6, 7.5],
    [18.3, 7.5],
    [17.9, -5.0],
    [19.0, -12.4],
];
/// The clipped hedge before the porch: from, to.
const HEDGE: [[f32; 2]; 2] = [[0.9, 7.1], [11.1, 15.2]];
const LAMP: [f32; 2] = [6.7, -11.5];
/// The brick posts of the fence behind.
const FENCE: [[f32; 2]; 8] = [
    [-2.0, 20.6],
    [-2.0, 22.8],
    [-2.0, 25.1],
    [-2.0, 26.6],
    [0.2, 26.9],
    [2.5, 26.9],
    [7.0, 27.1],
    [9.4, 27.4],
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in [MAIN, WEST] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, EAVES - 0.05);
    }
    for part in [REAR, LOW, LOW_END] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, 38.85);
    }
    let [u0, v0, u1, v1] = PORCH;
    m.floor(SITE.plan(PORCH), FLOOR, 0.16, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::Trim,
        SITE.plan([u0 + 0.08, v0 + 0.08, u1 - 0.08, v1]),
        FOOT,
        FLOOR - 0.15,
    );
    let (foot, head) = (SITE.at(STEPS, FAR[0]), SITE.at(STEPS, FAR[1]));
    flight(&mut m, foot, head, HALF * 2.0, [map::ground(foot), FLOOR], Mat::Stone);
    // The white blocks beside them.
    for way in [-1.0, 1.0] {
        let u = STEPS + way * (HALF + 0.35);
        m.solid(
            Mat::Trim,
            SITE.plan([u - 0.34, FAR[0] + 0.05, u + 0.34, FAR[1] - 0.001]),
            FOOT,
            FLOOR - 0.12,
        );
        m.solid(
            Mat::Trim,
            SITE.plan([u - 0.4, FAR[0], u + 0.4, FAR[1] - 0.001]),
            FLOOR - 0.12,
            FLOOR - 0.006,
        );
    }
    climb(&mut m, &SITE, STAIR, 2.1, CLIMB, Mat::Concrete);
    for u in [STAIR - 0.98, STAIR + 0.98] {
        handrail(
            &mut m,
            SITE.at(u, CLIMB[0][0]),
            SITE.at(u, CLIMB[1][0]),
            [CLIMB[0][1], CLIMB[1][1]],
            Mat::Metal,
        );
    }
    for [u, v] in FENCE {
        m.solid(
            Mat::RedBrick,
            SITE.plan([u - 0.22, v - 0.22, u + 0.22, v + 0.22]),
            35.0,
            map::ground(SITE.at(u, v)) + 1.6,
        );
    }
    m
});

fn columns() -> impl Iterator<Item = [f32; 2]> {
    COLUMNS
        .into_iter()
        .map(|u| [u, FRONT])
        .chain([[COLUMNS[0], BACK], [COLUMNS[4] - 0.35, BACK]])
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    entrance(s);
    sides(s);
    porch(s);
    roofs(s);
    for [a, b] in HEDGE {
        let pieces = ((b - a) / 1.1).ceil() as usize;
        for i in 0..pieces {
            let u = |i: usize| a + (b - a) * i as f32 / pieces as f32;
            let ground = map::ground(SITE.at((u(i) + u(i + 1)) / 2.0, -2.2));
            SITE.cuboid(
                s,
                M(Mat::DarkLeaf),
                [u(i), u(i + 1)],
                [ground - 0.2, 35.8 + 0.05 * (i % 2) as f32],
                [-2.68, -1.78],
            );
        }
    }
    for w in FENCE.windows(2) {
        let ground = |p: [f32; 2]| map::ground(SITE.at(p[0], p[1]));
        iron_rail(
            s,
            &SITE,
            &[
                [w[0][0], ground(w[0]) + 0.45, w[0][1]],
                [w[1][0], ground(w[1]) + 0.45, w[1][1]],
            ],
        );
    }
    lantern(s, SITE.at(LAMP[0], LAMP[1]));
}

fn front(s: &mut Scene) {
    let f = SITE.facing(MAIN[1]);
    siding(s, BOARDS, f, [MAIN[0], MAIN[2]], [FLOOR - 0.1, FLOOR, 42.6]);
    let (upper, lower) = ([40.5, 42.25], [FLOOR + 0.35, FLOOR + 2.7]);
    for u in [2.9, 3.95, 6.6, 11.2, 13.3] {
        window(s, &PAINT, f, [u, 0.42], upper, PLAIN);
    }
    for u in [2.9, 3.95, 12.0, 13.1] {
        window(s, &PAINT, f, [u, 0.42], lower, PLAIN);
    }
    window(s, &PAINT, f, [6.5, 0.42], [FLOOR + 1.35, FLOOR + 2.75], PLAIN);
    // The ledge over the windows at the right.
    slab(s, TRIM, f, [10.1, MAIN[2]], [39.7, 39.82], [0.0, 0.14]);
}

/// The entrance under its arch, and the balcony over it with the arched opening behind.
fn entrance(s: &mut Scene) {
    let wall = SITE.facing(MAIN[1]);
    let (u, out) = (DOOR, 0.75);
    // Two piers with a small column at each, and the wall over the arch between them.
    let f = SITE.facing(MAIN[1] - out + 0.05);
    for way in [-1.0, 1.0] {
        let at = u + way * 1.12;
        SITE.cuboid(
            s,
            TRIM,
            [at - 0.13, at + 0.13],
            [FLOOR, 39.55],
            [MAIN[1] - out, MAIN[1]],
        );
        let p = SITE.at(u + way * 0.88, MAIN[1] - out + 0.16);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (FLOOR, 0.11),
                (FLOOR + 0.14, 0.11),
                (FLOOR + 0.18, 0.075),
                (FLOOR + 1.95, 0.065),
                (FLOOR + 2.0, 0.09),
                (FLOOR + 2.12, 0.11),
            ],
            10,
            0.0,
        );
    }
    arch_board(s, [TRIM, SHADE], f, [u - 0.99, u + 0.99], [FLOOR + 2.12, 0.8, 39.55]);
    SITE.cuboid(
        s,
        SHADE,
        [u - 0.99, u + 0.99],
        [39.35, 39.5],
        [MAIN[1] - out + 0.12, MAIN[1]],
    );
    // The double door with a light over it.
    slab(s, TRIM, wall, [u - 0.86, u + 0.86], [FLOOR, FLOOR + 2.85], [0.0, 0.05]);
    for way in [-1.0, 1.0] {
        leaf(s, wall, [u + way * 0.37, 0.36], [FLOOR, FLOOR + 2.2], WOOD);
    }
    panel(
        s,
        M(Mat::Glass),
        wall,
        [u - 0.72, u + 0.72],
        [FLOOR + 2.32, FLOOR + 2.75],
        0.056,
    );
    // The balcony.
    let floor = 39.95;
    SITE.cuboid(
        s,
        TRIM,
        [u - 1.35, u + 1.35],
        [39.55, 39.75],
        [MAIN[1] - out - 0.1, MAIN[1]],
    );
    SITE.cuboid(
        s,
        TRIM,
        [u - 1.45, u + 1.45],
        [39.75, floor],
        [MAIN[1] - out - 0.2, MAIN[1]],
    );
    let edge = MAIN[1] - out - 0.08;
    for at in [u - 1.33, u + 1.33] {
        SITE.cuboid(
            s,
            TRIM,
            [at - 0.08, at + 0.08],
            [floor, floor + 0.88],
            [edge - 0.08, edge + 0.08],
        );
        balusters(s, TRIM, &SITE, &[[at, edge + 0.08], [at, MAIN[1]]], floor);
    }
    balusters(s, TRIM, &SITE, &[[u - 1.25, edge], [u + 1.25, edge]], floor);
    // The opening behind it: three narrow windows under a round arch.
    slab(s, TRIM, wall, [u - 0.98, u + 0.98], [floor, 41.75], [0.0, 0.05]);
    for at in [-0.58, 0.0, 0.58] {
        panel(
            s,
            M(Mat::Glass),
            wall,
            [u + at - 0.23, u + at + 0.23],
            [floor + 0.2, 41.45],
            0.056,
        );
    }
    let arch = |half: f32, tall: f32| -> Vec<[f32; 2]> {
        (0..=14)
            .map(|i| std::f32::consts::PI * i as f32 / 14.0)
            .map(|a| [u + half * a.cos(), 41.6 + tall * a.sin()])
            .collect()
    };
    poly(s, TRIM, wall, &arch(0.98, 0.72), 0.052);
    poly(s, C(0x20242a), wall, &arch(0.8, 0.55), 0.058);
    // A lantern at each side of the entrance.
    for at in [u - 1.65, u + 1.65] {
        slab(
            s,
            C(0x1c1d1f),
            wall,
            [at - 0.09, at + 0.09],
            [FLOOR + 1.7, FLOOR + 2.15],
            [0.02, 0.24],
        );
    }
}

fn sides(s: &mut Scene) {
    let y = [FOOT, FLOOR - 0.1, EAVES - 0.25];
    let (upper, lower) = ([40.5, 42.4], [FLOOR + 0.6, FLOOR + 2.7]);
    let east = SITE.right(MAIN[2]);
    siding(s, BOARDS, east, [MAIN[1], MAIN[3]], y);
    for v in [5.4, 8.6, 12.4] {
        window(s, &PAINT, east, [v, 0.42], upper, PLAIN);
        window(s, &PAINT, east, [v, 0.42], lower, PLAIN);
    }
    let west = SITE.left(MAIN[0]);
    siding(s, BOARDS, west, [-WEST[1], -MAIN[1]], y);
    siding(s, BOARDS, west, [-MAIN[3], -WEST[3]], y);
    window(s, &PAINT, west, [-4.7, 0.42], upper, PLAIN);
    window(s, &PAINT, west, [-4.7, 0.42], lower, PLAIN);
    siding(s, BOARDS, SITE.facing(WEST[1]), [WEST[0], WEST[2]], y);
    siding(s, BOARDS, SITE.behind(WEST[3]), [-WEST[2], -WEST[0]], y);
    let gable = SITE.left(WEST[0]);
    siding(s, BOARDS, gable, [-WEST[3], -WEST[1]], y);
    for v in [8.9, 10.8] {
        window(s, &PAINT, gable, [-v, 0.42], upper, PLAIN);
        window(s, &PAINT, gable, [-v, 0.42], lower, PLAIN);
    }
    let back = SITE.behind(MAIN[3]);
    siding(s, BOARDS, back, [-MAIN[2], -MAIN[0]], [39.0, 39.1, EAVES - 0.25]);
    for u in [4.6, 8.4, 12.2] {
        window(s, &PAINT, back, [-u, 0.42], [41.2, 42.5], PLAIN);
    }
    // The low parts behind.
    let y = [FOOT, FLOOR - 0.2, 38.8];
    let glass = [FLOOR + 0.8, FLOOR + 2.2];
    siding(s, BOARDS, SITE.facing(REAR[1]), [REAR[0], MAIN[0]], y);
    let west = SITE.left(REAR[0]);
    siding(s, BOARDS, west, [-REAR[3], -REAR[1]], y);
    window(s, &PAINT, west, [-18.2, 0.42], glass, PLAIN);
    let back = SITE.behind(REAR[3]);
    siding(s, BOARDS, back, [-LOW_END[2], -REAR[0]], y);
    for u in [2.7, 7.9] {
        window(s, &PAINT, back, [-u, 0.42], glass, PLAIN);
    }
    siding(s, BOARDS, SITE.right(LOW_END[2]), [LOW_END[1], LOW_END[3]], y);
    let back = SITE.behind(LOW[3]);
    siding(s, BOARDS, back, [-LOW[2], -LOW_END[2]], y);
    window(s, &PAINT, back, [-13.2, 0.42], glass, PLAIN);
    let ground = map::ground(SITE.at(11.0, LOW[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-11.55, -10.45],
        [ground - 0.1, ground + 2.2],
        [0.0, 0.055],
    );
    leaf(s, back, [-11.0, 0.45], [ground, ground + 2.08], WOOD);
    siding(s, BOARDS, SITE.right(LOW[2]), [LOW[1], LOW[3]], y);
}

fn porch(s: &mut Scene) {
    for at in columns() {
        doric(s, &PAINT, &SITE, at, [FLOOR, BEAM], THICK);
    }
    // The deep beam round three sides, its two bands, the dentils, the blocks under the cornice, and the cornice.
    let line = [
        [COLUMNS[0], MAIN[1]],
        [COLUMNS[0], FRONT],
        [COLUMNS[4], FRONT],
        [COLUMNS[4], MAIN[1]],
    ];
    let run = |s: &mut Scene, ink: Ink, d: [f32; 2], y: [f32; 2]| SITE.run(s, ink, &line, d, y);
    run(s, TRIM, [-0.27, 0.27], [BEAM, 42.05]);
    run(s, TRIM, [-0.27, 0.3], [42.05, 42.12]);
    run(s, TRIM, [-0.27, 0.27], [42.12, 42.62]);
    run(s, TRIM, [-0.27, 0.33], [42.62, 42.68]);
    run(s, TRIM, [-0.27, 0.3], [42.68, 42.98]);
    run(s, TRIM, [0.3, 0.82], [42.98, 43.14]);
    for w in line.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        let (small, large) = ((half * 2.0 / 0.19) as usize, (half * 2.0 / 0.62) as usize);
        for i in 0..small {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / small as f32;
            slab(s, TRIM, f, [u - 0.05, u + 0.05], [42.7, 42.8], [0.3, 0.38]);
        }
        for i in 0..large {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / large as f32;
            slab(s, SHADE, f, [u - 0.08, u + 0.08], [42.87, 42.979], [0.3, 0.7]);
        }
    }
    let [u0, v0, u1, v1] = PORCH_ROOF;
    SITE.level(
        s,
        C(0xdcdcd6),
        &[
            [COLUMNS[0], FRONT],
            [COLUMNS[4], FRONT],
            [COLUMNS[4], MAIN[1]],
            [COLUMNS[0], MAIN[1]],
        ],
        42.5,
        false,
    );
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [u0, 43.17, v0],
            [u1, 43.17, v0],
            [u1, 43.55, v1 + 1.2],
            [u0, 43.55, v1 + 1.2],
        ],
    );
    // Iron rails and brown urns at the steps.
    let ground = map::ground(SITE.at(STEPS, FAR[0]));
    for way in [-1.0, 1.0] {
        let u = STEPS + way * (HALF - 0.06);
        iron_rail(s, &SITE, &[[u, ground + 0.15, FAR[0] + 0.2], [u, FLOOR, FAR[1]]]);
        let at = SITE.p3(STEPS + way * (HALF + 0.35), FLOOR, FAR[0] + 0.45);
        urn(s, C(0x9a6533), at, 0.75);
    }
    // The two machines on the roof.
    for u in [2.4, 3.65] {
        yard::cooler(s, SITE.at(u, 2.3), 43.47, SITE.0.u);
    }
}

fn roofs(s: &mut Scene) {
    let low = EAVES + 0.02;
    let [u0, v0, u1, v1] = [MAIN[0] - 0.55, MAIN[1] + 0.35, MAIN[2] + 0.65, MAIN[3] + 0.4];
    // Two roofs that cross: one along the front, and one that runs back.
    SITE.hip(s, ROOF, [u0, v0, u1, 13.0], [5.4, 8.1, 11.2, 8.2], [low, 47.0]);
    SITE.hip(s, ROOF, [4.4, v0, 13.9, v1], [9.1, 8.0, 9.2, 12.2], [low, 47.05]);
    SITE.level(s, TRIM, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], EAVES - 0.02, false);
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [u0, low, 12.9],
            [4.5, low + 0.12, 12.9],
            [4.5, low, v1],
            [u0, low - 0.05, v1],
        ],
    );
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [13.8, low + 0.12, 12.9],
            [u1, low, 12.9],
            [u1, low - 0.05, v1],
            [13.8, low, v1],
        ],
    );
    // The gables: two to High Street and one to the west.
    let paint = [ROOF, TRIM, BOARDS[0]];
    for (middle, half, tip, back) in [(4.75, 3.2, 46.25, 9.0), (12.3, 1.7, 45.5, 7.5)] {
        let front = v0 + 0.3;
        SITE.gable(
            s,
            paint,
            [middle - half, front, middle + half, back],
            true,
            [low + 0.05, tip],
            0.35,
        );
        let f = SITE.facing(front + 0.35);
        for way in [-1.0, 1.0] {
            bar(
                s,
                TRIM,
                f,
                [middle + way * (half - 0.15), low + 0.12],
                [middle, tip - 0.12],
                0.18,
                [0.28, 0.34],
            );
            bar(
                s,
                TRIM,
                f,
                [middle + way * half * 0.42, tip - half * 0.52],
                [middle, tip - 0.42],
                0.07,
                [0.0, 0.05],
            );
        }
    }
    SITE.gable(
        s,
        paint,
        [WEST[0] - 0.45, WEST[1] - 0.35, 5.4, WEST[3] + 0.35],
        false,
        [low, 45.65],
        0.45,
    );
    let p = SITE.at(2.4, 6.4);
    SITE.chimney(s, BRICK, [2.4, 6.4], [0.52, 0.42], [43.6, 47.4]);
    for way in [-0.26, 0.26] {
        let p = p + SITE.0.u * way;
        lathe(
            s,
            C(0xb5553a),
            [p.x, p.y],
            &[(47.4, 0.15), (47.85, 0.12), (47.9, 0.16), (47.98, 0.16)],
            8,
            0.0,
        );
    }
    // The mouldings along the eaves.
    SITE.run(
        s,
        TRIM,
        &[[u1, MAIN[1]], [u1, v1], [u0, v1], [u0, WEST[3] + 0.35]],
        [-0.5, 0.03],
        [EAVES - 0.14, EAVES],
    );
    // The low roofs behind.
    let paint = [ROOF, TRIM];
    SITE.gable(
        s,
        [ROOF, TRIM, BOARDS[0]],
        [REAR[0] - 0.35, MAIN[3], 6.6, REAR[3] + 0.35],
        true,
        [38.95, 41.15],
        0.35,
    );
    SITE.slope(
        s,
        paint,
        &[
            [4.6, 40.35, MAIN[3]],
            [LOW[2] + 0.35, 40.35, MAIN[3]],
            [LOW[2] + 0.35, 39.2, LOW[3] + 0.4],
            [4.6, 39.2, LOW[3] + 0.4],
        ],
    );
    poly(
        s,
        BOARDS[0],
        SITE.right(LOW[2]),
        &[[LOW[1], 38.7], [LOW[3], 38.7], [LOW[3], 39.25], [LOW[1], 40.3]],
        0.0,
    );
    SITE.slope(
        s,
        paint,
        &[
            [5.6, 39.2, LOW[3] + 0.3],
            [LOW_END[2] + 0.35, 39.2, LOW[3] + 0.3],
            [LOW_END[2] + 0.35, 38.9, LOW_END[3] + 0.4],
            [5.6, 38.9, LOW_END[3] + 0.4],
        ],
    );
    SITE.run(
        s,
        TRIM,
        &[[LOW[2] + 0.35, LOW[3] + 0.38], [LOW_END[2] + 0.4, LOW[3] + 0.38]],
        [-0.4, 0.03],
        [38.8, 39.19],
    );
}

#[test]
fn a_visitor_can_climb_to_the_door_between_the_columns() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -12.4],
        [-1.4, -11.4, 18.4, 26.0],
        &[
            ("the door", [DOOR, 2.0], FLOOR),
            ("the western end of the porch", [2.6, 1.0], FLOOR),
            ("the eastern end of the porch", [14.0, 1.0], FLOOR),
            ("the back door", [11.0, 19.9], map::ground(SITE.at(11.0, 19.9))),
        ],
    );
}
