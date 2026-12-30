//! 923 High Street: a large white wooden house of about 1880 with columns as high as its two storeys along the front and
//! the eastern side, behind great magnolias. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-923.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::{climb, world},
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, flight, leaf, siding, window},
            kit::Model,
            lot,
            outdoors::handrail,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0517"],
    address: "923 High St",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house, of the roofs over its columns and of the wing behind, and the banks round the lot",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m. Trees hid the western edge",
        },
        Evidence {
            what: "White boards, deep cornice, round columns on the eastern side, wall at the pavement and the lane, hedge, steps with an iron rail",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Dark roofs and the chimney of the wing",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Number of columns, the whole front with its door and windows, the western side and the back, the front walk",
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
    at: Vec2::new(-573.0, 450.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan([PORCH[0], PORCH[1], PORCH[2], MAIN[3]]), 44.2),
            (SITE.plan(WING), 39.8),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| s.lay(tile, Mat::Concrete, &SITE.plan(WALK), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-576.82, 465.64, -24.8));

const WHITE: Ink = C(0xe9e9e4);
const TRIM: Ink = C(0xf2f1ec);
const SHADE: Ink = C(0xc6c6bf);
const ROOF: Ink = C(0x55565a);
const BRICK: Ink = M(Mat::RedBrick);
const WALL_INKS: [Ink; 4] = [WHITE, C(0xcfcfc9), TRIM, BRICK];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const PANES: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: true,
};

const MAIN: [f32; 4] = [1.2, 2.4, 13.8, 17.2];
/// The floor under the columns, along the front and the eastern side.
const PORCH: [f32; 4] = [0.6, -2.9, 18.3, 17.2];
const WING: [f32; 4] = [8.8, 17.2, 17.2, 28.2];
/// Below the lowest ground at the house.
const FOOT: f32 = 31.6;
const FLOOR: f32 = 33.9;
const EAVES: f32 = 41.5;
const DECK: f32 = 44.1;
/// The columns: along the front, and along the eastern side behind the corner.
const FRONT: [f32; 6] = [1.1, 4.45, 7.8, 11.15, 14.5, 17.8];
const SIDE: [f32; 5] = [0.95, 4.3, 7.7, 11.1, 14.5];
const LINE: f32 = -2.4;
const DOOR: f32 = 7.5;
/// How far the steps before the porch run out.
const RUN: f32 = 1.7;
const WALK: [f32; 4] = [5.4, -11.4, 6.9, -4.6];
/// The steps up from the pavement: their middle, and place and height of foot and head.
const STAIR: f32 = 6.15;
const CLIMB: [[f32; 2]; 2] = [[-13.7, 31.2], [-11.5, 32.6]];
/// The low concrete wall at the pavement on both sides of the steps, and up the lane in the east.
const WALLS: [&[[f32; 2]]; 2] = [
    &[[-4.6, -13.1], [5.2, -13.2]],
    &[[7.1, -13.2], [17.4, -13.2], [18.9, -11.8], [19.0, 4.0], [19.1, 30.0]],
];
/// The hedge along the lane.
const HEDGE: [[f32; 2]; 2] = [[18.2, -9.8], [18.3, -3.4]];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Trim, SITE.plan(MAIN), FOOT, 42.2);
    m.solid(Mat::Trim, SITE.plan(WING), FOOT, 37.45);
    let [u0, v0, u1, v1] = PORCH;
    m.floor(SITE.plan([u0, v0, u1, MAIN[1]]), FLOOR, 0.16, Mat::Slate, Mat::Pine);
    m.floor(
        SITE.plan([MAIN[2], MAIN[1], u1, v1]),
        FLOOR,
        0.16,
        Mat::Slate,
        Mat::Pine,
    );
    m.solid(
        Mat::RedBrick,
        SITE.plan([u0 + 0.1, v0 + 0.1, u1 - 0.1, MAIN[1]]),
        FOOT,
        FLOOR - 0.15,
    );
    m.solid(
        Mat::RedBrick,
        SITE.plan([MAIN[2], MAIN[1], u1 - 0.1, v1 - 0.01]),
        FOOT,
        FLOOR - 0.15,
    );
    let (foot, head) = (SITE.at(DOOR, v0 - RUN), SITE.at(DOOR, v0));
    flight(&mut m, foot, head, 2.6, [map::ground(foot), FLOOR], Mat::Trim);
    climb(&mut m, &SITE, STAIR, 1.4, CLIMB, Mat::Concrete);
    let u = STAIR + 0.6;
    handrail(
        &mut m,
        SITE.at(u, CLIMB[0][0]),
        SITE.at(u, CLIMB[1][0]),
        [CLIMB[0][1], CLIMB[1][1]],
        Mat::Metal,
    );
    m
});

fn columns() -> impl Iterator<Item = [f32; 2]> {
    FRONT
        .into_iter()
        .map(|u| [u, LINE])
        .chain(SIDE.into_iter().map(|v| [FRONT[5], v]))
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    house(s);
    wing(s);
    colonnade(s);
    roofs(s);
    for line in WALLS {
        lot::retaining(s, Mat::Concrete, &world(&SITE, line), 0.35, 0.15);
    }
    // The hedge, in pieces that follow the ground.
    for i in 0..4 {
        let at = |i: usize| Vec2::from(HEDGE[0]).lerp(HEDGE[1].into(), i as f32 / 4.0).to_array();
        let (f, half) = SITE.between(at(i), at(i + 1));
        let y = map::ground(SITE.at(at(i)[0], at(i)[1]));
        slab(
            s,
            M(Mat::FreshLeaf),
            f,
            [-half - 0.01, half + 0.01],
            [y - 0.4, y + 1.6 + (i % 2) as f32 * 0.08],
            [-0.5, 0.5],
        );
    }
}

fn house(s: &mut Scene) {
    let (low, high) = ([FLOOR + 0.35, FLOOR + 2.95], [38.4, 40.3]);
    let f = SITE.facing(MAIN[1]);
    siding(s, WALL_INKS, f, [MAIN[0], MAIN[2]], [FLOOR - 0.1, FLOOR, 41.4]);
    for u in [2.7, 5.0, 10.0, 12.3] {
        window(s, &PAINT, f, [u, 0.5], low, PANES);
    }
    for u in [2.7, 5.0, DOOR, 10.0, 12.3] {
        window(s, &PAINT, f, [u, 0.5], high, PANES);
    }
    // The door with glass at both its sides and over it.
    slab(
        s,
        TRIM,
        f,
        [DOOR - 1.15, DOOR + 1.15],
        [FLOOR, FLOOR + 3.15],
        [0.0, 0.05],
    );
    leaf(s, f, [DOOR, 0.52], [FLOOR, FLOOR + 2.3], [C(0x23282b), C(0x15191b)]);
    for way in [-1.0, 1.0] {
        let u = DOOR + way * 0.82;
        panel(
            s,
            M(Mat::Glass),
            f,
            [u - 0.17, u + 0.17],
            [FLOOR + 0.7, FLOOR + 2.3],
            0.056,
        );
    }
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.98, DOOR + 0.98],
        [FLOOR + 2.45, FLOOR + 2.95],
        0.056,
    );
    let (east, west, back) = (SITE.right(MAIN[2]), SITE.left(MAIN[0]), SITE.behind(MAIN[3]));
    siding(s, WALL_INKS, east, [MAIN[1], MAIN[3]], [FLOOR - 0.1, FLOOR, 41.4]);
    siding(s, WALL_INKS, west, [-MAIN[3], -MAIN[1]], [FOOT, FLOOR, 41.4]);
    siding(s, WALL_INKS, back, [-MAIN[2], -MAIN[0]], [FOOT, FLOOR, 41.4]);
    for v in [4.4, 7.8, 11.2, 14.8] {
        for y in [low, high] {
            window(s, &PAINT, east, [v, 0.5], y, PANES);
            window(s, &PAINT, west, [-v, 0.5], y, PANES);
        }
    }
    for u in [-6.6, -3.2] {
        for y in [low, high] {
            window(s, &PAINT, back, [u, 0.5], y, PANES);
        }
    }
}

fn wing(s: &mut Scene) {
    let y = [FOOT, 33.7, 37.35];
    let (east, west, back) = (SITE.right(WING[2]), SITE.left(WING[0]), SITE.behind(WING[3]));
    siding(s, WALL_INKS, east, [WING[1], WING[3]], y);
    siding(s, WALL_INKS, west, [-WING[3], -WING[1]], y);
    siding(s, WALL_INKS, back, [-WING[2], -WING[0]], y);
    for v in [19.4, 22.7, 26.0] {
        window(s, &PAINT, east, [v, 0.45], [34.5, 36.5], PANES);
        window(s, &PAINT, west, [-v, 0.45], [34.5, 36.5], PANES);
    }
    window(s, &PAINT, back, [-14.8, 0.45], [34.5, 36.5], PANES);
    let ground = map::ground(SITE.at(11.2, WING[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-11.75, -10.65],
        [ground - 0.1, ground + 2.15],
        [0.0, 0.055],
    );
    leaf(
        s,
        back,
        [-11.2, 0.45],
        [ground, ground + 2.05],
        [C(0x23282b), C(0x15191b)],
    );
}

fn colonnade(s: &mut Scene) {
    for [u, v] in columns() {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.38, u + 0.38],
            [FLOOR, FLOOR + 0.18],
            [v - 0.38, v + 0.38],
        );
        let p = SITE.at(u, v);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (FLOOR + 0.18, 0.36),
                (FLOOR + 0.3, 0.36),
                (FLOOR + 0.36, 0.3),
                (FLOOR + 2.6, 0.3),
                (40.1, 0.245),
                (40.14, 0.29),
                (40.2, 0.29),
                (40.24, 0.25),
                (40.4, 0.25),
                (40.52, 0.35),
            ],
            18,
            0.0,
        );
        SITE.cuboid(s, TRIM, [u - 0.38, u + 0.38], [40.52, 40.7], [v - 0.38, v + 0.38]);
    }
    // The deep beam on the columns, and the cornice round the whole house.
    let [u0, v0, u1, v1] = PORCH;
    let (far, near) = (FRONT[5] + 0.3, FRONT[5] - 0.3);
    SITE.cuboid(s, TRIM, [u0, far], [40.7, 41.25], [LINE - 0.3, LINE + 0.3]);
    SITE.cuboid(s, TRIM, [near, far], [40.7, 41.25], [LINE + 0.3, v1]);
    SITE.cuboid(s, TRIM, [u0, u0 + 0.6], [40.7, 41.25], [LINE + 0.3, MAIN[1]]);
    SITE.cuboid(s, TRIM, [near.min(MAIN[2]), near], [40.7, 41.25], [v1 - 0.4, v1]);
    let ceiling = 41.24;
    SITE.level(
        s,
        C(0xdfe3e2),
        &[
            [u0 + 0.6, LINE + 0.3],
            [near, LINE + 0.3],
            [near, MAIN[1]],
            [u0 + 0.6, MAIN[1]],
        ],
        ceiling,
        false,
    );
    SITE.level(
        s,
        C(0xdfe3e2),
        &[
            [MAIN[2], MAIN[1]],
            [near, MAIN[1]],
            [near, v1 - 0.4],
            [MAIN[2], v1 - 0.4],
        ],
        ceiling,
        false,
    );
    for (more, y) in [(0.12, [41.25, 41.33]), (0.32, [41.33, EAVES - 0.03])] {
        let (a, b, c, d) = (u0 - more, v0 + 0.2 - more, u1 - 0.2 + more, v1 + more);
        for part in [
            [a, b, c, b + 0.4],
            [c - 0.4, b + 0.4, c, d],
            [a, b + 0.4, a + 0.55, d],
            [a + 0.55, d - 0.4, c - 0.4, d],
        ] {
            SITE.cuboid(s, TRIM, [part[0], part[2]], y, [part[1], part[3]]);
        }
    }
}

fn roofs(s: &mut Scene) {
    let [u0, v0, u1, v1] = PORCH;
    let inner = [u0, 2.3, 13.9, 14.3];
    SITE.hip(
        s,
        ROOF,
        [u0 - 0.35, v0 - 0.15, u1 + 0.15, v1 + 0.35],
        inner,
        [EAVES, 42.35],
    );
    SITE.hip(s, ROOF, inner, [4.0, 4.2, 12.2, 12.9], [42.36, DECK]);
    let [u0, v0, u1, v1] = WING;
    SITE.gable(
        s,
        [ROOF, TRIM, WHITE],
        [u0 - 0.4, v0, u1 + 0.4, v1 + 0.35],
        true,
        [37.45, 39.75],
        0.35,
    );
    for (f, across) in [(SITE.right(u1), [v0 + 0.4, v1]), (SITE.left(u0), [-v1, -v0 - 0.4])] {
        slab(s, TRIM, f, across, [37.15, 37.42], [0.05, 0.36]);
    }
    SITE.chimney(s, BRICK, [14.1, 23.4], [0.4, 0.32], [37.4, 41.1]);
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -15.0],
        [-3.8, -12.8, 18.7, 30.0],
        &[
            ("the door", [DOOR, 1.6], FLOOR),
            ("the eastern side", [15.8, 12.0], FLOOR),
            ("the back", [11.2, 29.0], map::ground(SITE.at(11.2, 29.0))),
        ],
    );
}
