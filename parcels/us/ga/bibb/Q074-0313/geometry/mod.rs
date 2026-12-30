//! 1027 Washington Avenue: the pale yellow house that Holsey Temple next door uses as its education building. It stands
//! in a hollow behind a plastered wall. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front, and `v` in from it. Heights are above the
//! lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-1011.md`.

use std::sync::LazyLock;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            facade::wall_lantern,
            house::{Paint, Sash, Site, entrance, flight, iron_rail, window},
            kit::Model,
            outdoors::{self},
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0313"],
    address: "1027 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house and its roofs, the chimney, and the hollow in front",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.3 m",
        },
        Evidence {
            what: "Front: boards, porch with four columns, door, windows with shutters, sign, and the wall at the street with its rails and gate",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Wall at the street, two machines, vents, and the covered way along the eastern side",
            known: Known::Measured,
            from: "Traced on the county aerial photo of 2025, to about 0.5 m",
        },
        Evidence {
            what: "Windows of the sides and the back, and the steps down from the walk",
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
    at: Vec2::new(-700.0, 399.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(FRONT), RIDGE + 0.1),
            (SITE.plan(WEST), RIDGE),
            (SITE.plan(EAST), 34.95),
            (SITE.plan(BETWEEN), 34.6),
            (SITE.plan(PORCH), 33.3),
        ]
    },

    contents: |s| {
        MODEL.draw(s);
        house(s);
        roofs(s);
        porch(s);
        street(s);
        covered_way(s);
    },
    ground: |_, _| {},
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-701.0, 408.0, -10.5));

const BOARDS: Ink = C(0xd9c993);
const WHITE: Ink = C(0xdedcd4);
const ROOF: Ink = C(0x5f6466);
const IRON: Ink = C(0x242324);
const PAINT: Paint = Paint {
    trim: WHITE,
    shade: C(0xb9b6ac),
    shutter: C(0xcfd0ca),
};
const PANES: Sash = Sash {
    panes: [3, 2],
    shutters: true,
    cornice: false,
};

/// The front part with its ridge along the street, two wings behind it, and the low part between those.
const FRONT: [f32; 4] = [-5.3, 1.7, 6.6, 7.4];
const WEST: [f32; 4] = [-5.3, 7.4, 0.3, 16.6];
const EAST: [f32; 4] = [3.4, 7.4, 10.2, 16.6];
const BETWEEN: [f32; 4] = [0.3, 7.4, 3.4, 15.4];
const PORCH: [f32; 4] = [-5.3, -0.45, 6.6, 1.7];
/// Below the lowest ground, which falls to the back.
const FOOT: f32 = 24.6;
const FLOOR: f32 = 29.8;
const EAVES: f32 = 33.3;
const RIDGE: f32 = 35.2;
const COLUMNS: [f32; 4] = [-5.0, -0.85, 1.6, 6.3];
/// The front door, and the walk to it from the gate over the hollow.
const DOOR: f32 = 0.75;
const WALK: [f32; 2] = [-0.75, 1.35];
const GATE: f32 = 0.0;
/// The line of the wall at the street.
const LINE: [[f32; 2]; 2] = [[-8.5, -2.9], [17.6, -1.45]];
/// Posts of that wall, and what is between each two: a solid wall, iron rails over a kerb, or the gate.
const POSTS: [f32; 5] = [-6.0, -1.25, 1.25, 7.0, 12.8];
const MACHINES: [Vec2; 2] = [Vec2::new(-709.6, 398.7), Vec2::new(-708.6, 402.8)];
/// The covered way of white metal along the eastern side.
const COVER: [f32; 4] = [10.7, 5.6, 12.4, 16.8];
const COVER_TOP: f32 = 29.9;

/// How far in the wall at the street stands.
fn line(u: f32) -> f32 {
    let [[a, from], [b, to]] = LINE;
    from + (to - from) * (u - a) / (b - a)
}

fn street_ground(u: f32) -> f32 {
    map::ground(SITE.at(u, line(u) - 0.5))
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in [FRONT, WEST, EAST, BETWEEN] {
        m.solid(Mat::Cream, SITE.plan(part), FOOT, EAVES - 0.05);
    }
    m.floor(SITE.plan(PORCH), FLOOR, 0.25, Mat::Concrete, Mat::Concrete);
    m.solid(
        Mat::Concrete,
        SITE.plan([PORCH[0] + 0.1, PORCH[1] + 0.12, PORCH[2] - 0.1, PORCH[3]]),
        26.0,
        FLOOR - 0.24,
    );
    // The walk falls a little from the pavement to the porch.
    let middle = (WALK[0] + WALK[1]) / 2.0;
    m.ramp(
        SITE.at(middle, line(0.0) + 0.14),
        SITE.at(middle, PORCH[1]),
        WALK[1] - WALK[0],
        street_ground(0.0) + 0.01,
        FLOOR,
        0.25,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.solid(
        Mat::Concrete,
        SITE.plan([WALK[0] + 0.1, line(0.0) + 0.3, WALK[1] - 0.1, PORCH[1]]),
        26.5,
        FLOOR - 0.3,
    );
    let (foot, head) = (SITE.at(4.1, -1.2), SITE.at(WALK[1], -1.2));
    flight(&mut m, foot, head, 1.1, [map::ground(foot), FLOOR + 0.1], Mat::Concrete);
    for u in COLUMNS {
        m.solid(
            Mat::Trim,
            SITE.plan([u - 0.24, -0.4, u + 0.24, 0.08]),
            FLOOR - 0.02,
            FLOOR + 0.75,
        );
    }
    for i in 0..5 {
        let v = COVER[1] + 0.1 + i as f32 * (COVER[3] - COVER[1] - 0.2) / 4.0;
        let p = SITE.at(COVER[2] - 0.08, v);
        m.solid(
            Mat::Trim,
            outdoors::post_plan(p, 0.045),
            map::ground(p) - 0.3,
            COVER_TOP - 0.1,
        );
    }
    m
});

fn house(s: &mut Scene) {
    let y = [FLOOR - 0.15, EAVES];
    let siding = |s: &mut Scene, f: Face, across: [f32; 2]| {
        clapboards(s, BOARDS, f, across, y, 0.14);
        slab(
            s,
            WHITE,
            f,
            [across[0], across[1]],
            [EAVES - 0.2, EAVES - 0.02],
            [0.0, 0.05],
        );
        for (at, way) in [(across[0], 1.0f32), (across[1], -1.0)] {
            slab(
                s,
                WHITE,
                f,
                [at.min(at + way * 0.13), at.max(at + way * 0.13)],
                y,
                [0.0, 0.045],
            );
        }
        // The level below, plastered.
        slab(
            s,
            C(0xc9c3b2),
            f,
            [across[0] + 0.004, across[1] - 0.004],
            [FOOT, FLOOR - 0.15],
            [-0.02, 0.01],
        );
    };
    let front = SITE.facing(FRONT[1]);
    siding(s, front, [FRONT[0], FRONT[2]]);
    entrance(s, &PAINT, front, DOOR, [FLOOR, FLOOR + 2.1], [C(0x5b3323), C(0x47261a)]);
    for u in [-2.8, 4.6] {
        window(s, &PAINT, front, [u, 0.45], [30.5, 32.25], PANES);
    }
    for u in [DOOR - 1.6, DOOR + 1.6] {
        wall_lantern(s, front, u, FLOOR + 2.02);
    }
    s.letters(
        Mat::Charcoal,
        "1027",
        front.p(DOOR + 1.6, FLOOR + 1.0, 0.03),
        front.right,
        front.out,
        0.016,
    );
    let plain = Sash {
        shutters: false,
        ..PANES
    };
    let (west, east) = (SITE.left(FRONT[0]), SITE.right(EAST[2]));
    siding(s, west, [-WEST[3], -FRONT[1]]);
    for v in [4.4, 9.2, 13.6] {
        window(s, &PAINT, west, [-v, 0.42], [30.5, 32.2], plain);
    }
    siding(s, SITE.right(FRONT[2]), [FRONT[1], FRONT[3]]);
    siding(s, SITE.facing(EAST[1]), [FRONT[2], EAST[2]]);
    siding(s, east, [EAST[1], EAST[3]]);
    for v in [9.6, 14.4] {
        window(s, &PAINT, east, [v, 0.42], [30.5, 32.2], plain);
    }
    // The door to the covered way.
    let ground = map::ground(SITE.at(EAST[2] + 0.6, 12.2));
    slab(
        s,
        WHITE,
        east,
        [11.65, 12.75],
        [ground - 0.2, ground + 2.15],
        [0.0, 0.05],
    );
    slab(
        s,
        C(0x6d5a46),
        east,
        [11.75, 12.65],
        [ground - 0.2, ground + 2.05],
        [0.05, 0.07],
    );
    let back = SITE.behind(WEST[3]);
    siding(s, back, [-WEST[2], -WEST[0]]);
    siding(s, back, [-EAST[2], -EAST[0]]);
    for u in [2.5, -6.8] {
        window(s, &PAINT, back, [u, 0.42], [30.5, 32.2], plain);
    }
    siding(s, SITE.behind(BETWEEN[3]), [-BETWEEN[2], -BETWEEN[0]]);
    siding(s, SITE.right(WEST[2]), [BETWEEN[3], WEST[3]]);
    siding(s, SITE.left(EAST[0]), [-EAST[3], -BETWEEN[3]]);
}

fn roofs(s: &mut Scene) {
    let over = 0.35;
    let paint = [ROOF, WHITE, BOARDS];
    let [u0, v0, u1, v1] = FRONT;
    SITE.gable(
        s,
        paint,
        [u0 - over, v0 - over, u1 + over, v1 + 0.6],
        false,
        [EAVES, RIDGE],
        over,
    );
    // The wings run in under the back of it.
    let [u0, v0, u1, v1] = WEST;
    SITE.gable(
        s,
        paint,
        [u0 - over, v0 - 2.6, u1 + over, v1 + over],
        true,
        [EAVES + 0.01, RIDGE - 0.08],
        over,
    );
    let [u0, v0, u1, v1] = EAST;
    SITE.gable(
        s,
        paint,
        [u0 - over, v0 - over, u1 + over, v1 + over],
        true,
        [EAVES + 0.01, 34.95],
        over,
    );
    // A low roof between them falls to the back.
    SITE.slope(
        s,
        [C(0x6d7274), WHITE],
        &[
            [WEST[2] - 0.6, 34.75, 5.4],
            [EAST[0] + 0.6, 34.75, 5.4],
            [EAST[0] + 0.6, 33.55, BETWEEN[3] + 0.3],
            [WEST[2] - 0.6, 33.55, BETWEEN[3] + 0.3],
        ],
    );
    SITE.chimney(s, M(Mat::RedBrick), [6.05, 4.75], [0.3, 0.3], [EAVES, 36.3]);
    for p in [Vec2::new(-699.1, 391.2), Vec2::new(-706.1, 392.3)] {
        lathe(
            s,
            C(0x8e9294),
            [p.x, p.y],
            &[(33.5, 0.07), (35.25, 0.07), (35.26, 0.13), (35.36, 0.02)],
            8,
            0.0,
        );
    }
}

fn porch(s: &mut Scene) {
    let [u0, v0, u1, v1] = PORCH;
    let beam = [FLOOR + 2.5, FLOOR + 3.0];
    SITE.cuboid(s, WHITE, [u0, u1], beam, [v0 + 0.12, v0 + 0.46]);
    for u in [u0 + 0.12, u1 - 0.12] {
        SITE.cuboid(s, WHITE, [u - 0.12, u + 0.12], beam, [v0 + 0.46, v1]);
    }
    let (low, high) = (beam[1] + 0.06, EAVES - 0.06);
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [u0 - 0.35, low, v0 - 0.3],
            [u1 + 0.35, low, v0 - 0.3],
            [u1 + 0.35, high, v1],
            [u0 - 0.35, high, v1],
        ],
    );
    SITE.cuboid(
        s,
        WHITE,
        [u0 - 0.35, u1 + 0.35],
        [low - 0.13, low - 0.01],
        [v0 - 0.33, v0 - 0.29],
    );
    let f = SITE.facing(v0 + 0.12);
    slab(
        s,
        C(0xeceae3),
        f,
        [DOOR - 1.45, DOOR + 1.45],
        [beam[0] + 0.06, beam[1] - 0.06],
        [0.0, 0.03],
    );
    s.letters(
        Mat::Charcoal,
        "CHRISTIAN EDUCATION BUILDING",
        f.p(DOOR, beam[0] + 0.2, 0.034),
        f.right,
        f.out,
        0.0145,
    );
    for u in COLUMNS {
        let v = -0.16;
        for (half, y) in [
            (0.3, [FLOOR + 0.75, FLOOR + 0.84]),
            (0.2, [FLOOR + 0.84, FLOOR + 0.95]),
            (0.15, [FLOOR + 0.95, beam[0] - 0.2]),
            (0.19, [beam[0] - 0.2, beam[0] - 0.09]),
            (0.24, [beam[0] - 0.09, beam[0]]),
        ] {
            SITE.cuboid(s, WHITE, [u - half, u + half], y, [v - half, v + half]);
        }
    }
    let y = FLOOR;
    for (a, b) in [
        (COLUMNS[0] + 0.24, COLUMNS[1] - 0.24),
        (COLUMNS[2] + 0.24, COLUMNS[3] - 0.24),
    ] {
        iron_rail(s, &SITE, &[[a, y, v0 + 0.05], [b, y, v0 + 0.05]]);
    }
}

fn street(s: &mut Scene) {
    let pale = C(0xcdc0a6);
    let top = |u: f32| street_ground(u);
    // Solid pieces, whose tops fall with the pavement.
    let solid = |s: &mut Scene, a: f32, b: f32, tall: f32| {
        let count = ((b - a) / 1.6) as usize + 1;
        for i in 0..count {
            let [p, q] = [i, i + 1].map(|i| a + (b - a) * i as f32 / count as f32);
            let (from, to) = (Vec2::from([p, line(p)]), Vec2::from([q, line(q)]));
            let (f, half) = SITE.between(from.into(), to.into());
            let y = top((p + q) / 2.0);
            slab(s, pale, f, [-half, half], [y - 2.0, y + tall], [-0.12, 0.12]);
        }
    };
    solid(s, LINE[0][0], POSTS[0], 0.8);
    solid(s, POSTS[0], POSTS[1], 0.22);
    solid(s, POSTS[2], POSTS[3], 0.22);
    solid(s, POSTS[3], LINE[1][0], 0.8);
    for u in POSTS {
        let y = top(u);
        SITE.cuboid(
            s,
            pale,
            [u - 0.24, u + 0.24],
            [y - 1.5, y + 1.02],
            [line(u) - 0.17, line(u) + 0.17],
        );
    }
    // Three thick rails between the posts before the porch.
    for (a, b) in [(POSTS[0] + 0.24, POSTS[1] - 0.24), (POSTS[2] + 0.24, POSTS[3] - 0.24)] {
        let (f, half) = SITE.between([a, line(a)], [b, line(b)]);
        for (i, h) in [0.4, 0.62, 0.88].into_iter().enumerate() {
            bar(
                s,
                if i == 2 { C(0x5a2f25) } else { IRON },
                f,
                [-half, top(a) + h],
                [half, top(b) + h],
                0.06,
                [-0.03, 0.03],
            );
        }
    }
    // The gate stands open, turned in against the western rail of the walk.
    let f = SITE.right(WALK[0] + 0.02);
    let (y, near) = (top(GATE), line(GATE) + 0.2);
    let long = 1.55;
    for h in [0.12, 1.35] {
        slab(s, IRON, f, [near, near + long], [y + h, y + h + 0.04], [0.0, 0.04]);
    }
    for i in 0..=11 {
        let v = near + long * i as f32 / 11.0;
        slab(s, IRON, f, [v - 0.012, v + 0.012], [y + 0.12, y + 1.42], [0.008, 0.032]);
    }
    let walk = |u: f32, to: f32| [[u, street_ground(0.0), line(0.0) + 0.15], [u, FLOOR, to]];
    iron_rail(s, &SITE, &walk(WALK[0] - 0.02, PORCH[1]));
    iron_rail(s, &SITE, &walk(WALK[1], -1.8));
}

fn covered_way(s: &mut Scene) {
    let metal = C(0xd9dcda);
    let [u0, v0, u1, v1] = COVER;
    SITE.cuboid(s, metal, [u0 - 0.5, u1], [COVER_TOP - 0.06, COVER_TOP], [v0, v1]);
    let count = 24;
    for i in 0..=count {
        let v = v0 + 0.05 + (v1 - v0 - 0.1) * i as f32 / count as f32;
        SITE.cuboid(
            s,
            metal,
            [u0 - 0.5, u1],
            [COVER_TOP, COVER_TOP + 0.035],
            [v - 0.02, v + 0.02],
        );
    }
    SITE.cuboid(
        s,
        metal,
        [u1 - 0.12, u1 - 0.04],
        [COVER_TOP - 0.16, COVER_TOP - 0.06],
        [v0, v1],
    );
    for p in MACHINES {
        yard::cooler(s, p, map::ground(p), -SITE.0.u);
    }
}
