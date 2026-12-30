//! 987 High Street: a large house of red brick of about 1900, its front with two round bows behind a porch of white
//! columns on stone piers that swells out in the middle. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-987.md`.

use std::{f32::consts::PI, sync::LazyLock};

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
            house::{Paint, Sash, Site, balusters, flight, leaf, siding, window},
            kit::Model,
            outdoors::shrub,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0512"],
    address: "987 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs, bows, bay, porch and low parts behind, the garage, the shed, the hedge and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "The western half of the front and the side door: brick, windows, columns, piers, balusters, the steps at the west",
            known: Known::Seen,
            from: "Google Street View, June 2023, from before the house and from the southwest",
        },
        Evidence {
            what: "Walk, steps and stepping stones",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The eastern half of the front, which mirrors the western one, and the windows of the other sides",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The walls and doors of the garage and the shed",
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
    at: Vec2::new(-668.0, 496.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        let mut all = vec![
            (SITE.plan(MAIN), 47.2),
            (SITE.plan(WING), 45.1),
            (SITE.outline(&BAY), 45.2),
            (SITE.plan(PORCH_ROOF), 39.5),
        ];
        all.extend([
            (SITE.plan(REAR), 41.4),
            (SITE.plan(LOW), 38.95),
            (SITE.plan(GARAGE), 40.7),
            (SITE.plan(SHED), 38.4),
        ]);
        all
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Concrete, &SITE.outline(&WALK), 1);
        for i in 0..STONES {
            let v = 21.8 + 0.76 * i as f32;
            s.lay(tile, Mat::Paver, &SITE.plan([4.1, v, 4.7, v + 0.6]), 1);
        }
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-670.4, 507.4, -24.0));

const TRIM: Ink = C(0xece8dc);
const SHADE: Ink = C(0xc9c4b6);
const STONE: Ink = C(0xa9a598);
const ROOF: Ink = C(0x676b6d);
const FLAT: Ink = C(0xc6c6c0);
const BRICK: Ink = M(Mat::RedBrick);
const BOARDS: [Ink; 4] = [C(0xd9d6cc), C(0xb9b6ac), TRIM, SHADE];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const PLAIN: Sash = Sash {
    panes: [1, 1],
    shutters: false,
    cornice: false,
};
const DARK: [Ink; 2] = [C(0x2b2522), C(0x1c1816)];

const MAIN: [f32; 4] = [0.55, 1.85, 12.7, 16.2];
/// The wing to the west, and the bay with slanting sides to the east.
const WING: [f32; 4] = [-0.65, 7.4, 0.56, 13.1];
const BAY: [[f32; 2]; 4] = [[12.69, 7.5], [13.85, 8.6], [13.85, 11.6], [12.69, 12.6]];
/// The low parts behind.
const REAR: [f32; 4] = [7.7, 16.19, 12.4, 20.9];
const LOW: [f32; 4] = [4.9, 16.19, 7.71, 20.0];
const GARAGE: [f32; 4] = [7.7, 39.6, 12.9, 49.0];
const SHED: [f32; 4] = [13.4, 30.6, 16.0, 35.0];
/// The middles of the two bows of the front, the radius of their walls, and how far in the middle of that circle is.
const BOWS: [f32; 2] = [2.9, 10.2];
const BOW: f32 = 2.81;
const BOW_IN: f32 = 3.66;
/// The corners of a bow, in degrees from its middle: the windows are in the second and the fourth part.
const TURNS: [f32; 6] = [-50.0, -36.0, -11.0, 11.0, 36.0, 50.0];

/// Below the lowest ground at the house.
const FOOT: f32 = 33.9;
const FLOOR: f32 = 35.1;
const EAVES: f32 = 42.75;
/// The porch: its straight part, its roof, and the circle that its middle follows.
const PORCH: [f32; 4] = [0.35, -1.4, 13.05, 1.86];
const PORCH_ROOF: [f32; 4] = [0.0, -1.75, 13.4, 1.86];
const MIDDLE: f32 = 6.7;
const CIRCLE_IN: f32 = 0.93;
const BEAM: f32 = 38.5;
/// The tops of the stone piers, on which the columns stand.
const PIER: f32 = 36.05;
const PIERS: [f32; 6] = [0.85, 3.05, 4.62, 8.78, 10.35, 12.55];
/// The front steps, and those at the west with the landing before the side door.
const STEPS: [f32; 2] = [5.12, 8.28];
const FAR: [f32; 2] = [-4.05, -2.72];
const LANDING: [f32; 4] = [-0.95, -0.6, 0.35, 7.4];
const WEST: [f32; 2] = [-1.9, -0.6];
const STAIR: f32 = 6.55;
const CLIMB: [[f32; 2]; 2] = [[-13.5, 32.85], [-11.3, 33.85]];
const WALK: [[f32; 2]; 4] = [[4.9, -11.3], [8.2, -11.3], [8.28, -4.05], [5.1, -4.05]];
const HEDGE: [f32; 4] = [-0.75, 17.2, 0.45, 35.6];
const STONES: usize = 19;

/// The front of the porch at `u`, on a circle of radius `r` where that is before the straight part at `v`.
fn swell(u: f32, r: f32, v: f32) -> f32 {
    let out = r * r - (u - MIDDLE).powi(2);
    if out > 0.0 { v.min(CIRCLE_IN - out.sqrt()) } else { v }
}

/// The line of the porch's front from west to east, with radius `r` in its middle and `v` beside it.
fn front_line(r: f32, v: f32, [from, to]: [f32; 2]) -> Vec<[f32; 2]> {
    let half = (r * r - (v - CIRCLE_IN).powi(2)).sqrt();
    let mut line = vec![[from, v]];
    line.extend(
        (0..=12)
            .map(|i| MIDDLE - half + half * 2.0 * i as f32 / 12.0)
            .map(|u| [u, swell(u, r, v)]),
    );
    line.push([to, v]);
    line
}

/// The corners of a bow from west to east, `more` out from its wall.
fn bow(middle: f32, more: f32) -> Vec<[f32; 2]> {
    TURNS
        .iter()
        .map(|a| a.to_radians())
        .map(|a| [middle + (BOW + more) * a.sin(), BOW_IN - (BOW + more) * a.cos()])
        .collect()
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for part in [MAIN, WING] {
        m.solid(Mat::RedBrick, SITE.plan(part), FOOT, EAVES - 0.05);
    }
    m.solid(Mat::RedBrick, SITE.outline(&BAY), FOOT, EAVES - 0.05);
    for middle in BOWS {
        m.solid(Mat::RedBrick, SITE.outline(&bow(middle, 0.0)), FOOT, EAVES - 0.05);
    }
    m.solid(Mat::RedBrick, SITE.plan(REAR), FOOT, 39.35);
    m.solid(Mat::Trim, SITE.plan(LOW), FOOT, 38.7);
    // The porch: its straight part, and what swells out before it.
    let swollen = |r: f32, v: f32| -> Vec<[f32; 2]> {
        let line = front_line(r, v, [0.0, 0.0]);
        line[1..line.len() - 1]
            .iter()
            .map(|&[u, v]| [u, v.max(FAR[1])])
            .collect()
    };
    let [u0, v0, u1, v1] = PORCH;
    for (floor, under) in [
        (SITE.plan(PORCH), SITE.plan([u0 + 0.06, v0 + 0.06, u1 - 0.06, v1])),
        (SITE.outline(&swollen(4.0, v0)), SITE.outline(&swollen(3.94, v0 + 0.06))),
    ] {
        m.floor(floor, FLOOR, 0.14, Mat::Concrete, Mat::Concrete);
        m.solid(Mat::Stone, under, FOOT, FLOOR - 0.13);
    }
    let middle = (STEPS[0] + STEPS[1]) / 2.0;
    let (foot, head) = (SITE.at(middle, FAR[0]), SITE.at(middle, FAR[1]));
    flight(
        &mut m,
        foot,
        head,
        STEPS[1] - STEPS[0],
        [map::ground(foot), FLOOR],
        Mat::Concrete,
    );
    // The landing at the west, its wall, and the steps to it.
    let [a, b, c, d] = LANDING;
    for part in [[a, b, c, v1], [a, v1, MAIN[0], d]] {
        m.floor(SITE.plan(part), FLOOR, 0.14, Mat::Concrete, Mat::Concrete);
        m.solid(
            Mat::Stone,
            SITE.plan([part[0] + 0.04, part[1] + 0.04, part[2], part[3]]),
            FOOT,
            FLOOR - 0.13,
        );
    }
    m.solid(Mat::Stone, SITE.plan([a - 0.2, b, a, d]), FOOT, FLOOR + 0.12);
    for v in [b + 0.2, 3.3, d - 0.21] {
        m.solid(
            Mat::Stone,
            SITE.plan([a - 0.26, v - 0.2, a + 0.06, v + 0.2]),
            FOOT,
            FLOOR + 1.0,
        );
    }
    let u = (a + c) / 2.0;
    let (foot, head) = (SITE.at(u, WEST[0]), SITE.at(u, WEST[1]));
    flight(&mut m, foot, head, c - a, [map::ground(foot), FLOOR], Mat::Concrete);
    m.solid(
        Mat::Stone,
        SITE.plan([a - 0.35, WEST[0] + 0.1, a - 0.001, b - 0.001]),
        FOOT,
        FLOOR + 0.05,
    );
    // The piers.
    for u in PIERS {
        m.solid(Mat::Stone, pier(u, [0.49, 0.29]), FOOT, PIER - 0.12);
        m.solid(Mat::Stone, pier(u, [0.55, 0.34]), PIER - 0.12, PIER);
    }
    climb(&mut m, &SITE, STAIR, 3.1, CLIMB, Mat::Concrete);
    m.solid(Mat::Trim, SITE.plan(GARAGE), 34.6, 38.2);
    m.solid(Mat::Trim, SITE.plan(SHED), 34.6, 37.2);
    m
});

/// The middle of the pier at `u`, and the way of the porch's front there.
fn stand(u: f32) -> (Vec2, Vec2) {
    let at = |u: f32| Vec2::new(u, swell(u, 3.75, -1.12));
    let way = if (at(u).y + 1.12).abs() < 0.01 {
        Vec2::X
    } else {
        (at(u + 0.05) - at(u - 0.05)).normalize()
    };
    (at(u), way)
}

fn pier(u: f32, [long, deep]: [f32; 2]) -> Vec<[f32; 2]> {
    let (p, way) = stand(u);
    let (a, b) = (way * long, way.perp() * deep);
    SITE.outline(&[p - a - b, p + a - b, p + a + b, p - a + b].map(|c| [c.x, c.y]))
}

/// The lines of white balusters between the piers, at the porch's eastern end, and along the landing.
fn rails() -> Vec<Vec<[f32; 2]>> {
    let ends = |u: f32, side: f32| {
        let (p, way) = stand(u);
        let q = p + way * 0.5 * side;
        [q.x, q.y]
    };
    let mut all: Vec<Vec<[f32; 2]>> = [(0, 1), (1, 2), (3, 4), (4, 5)]
        .map(|(i, j)| vec![ends(PIERS[i], 1.0), ends(PIERS[j], -1.0)])
        .to_vec();
    all.push(vec![[12.95, -0.83], [12.95, MAIN[1]]]);
    all
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    behind(s);
    for (at, size) in [
        ([3.9, -3.6], 0.6),
        ([9.6, -3.6], 0.6),
        ([1.6, -2.3], 0.35),
        ([2.6, -2.4], 0.35),
        ([11.0, -2.4], 0.35),
        ([12.2, -2.3], 0.35),
    ] {
        shrub(s, SITE.at(at[0], at[1]), size, Mat::DarkLeaf);
    }
}

/// A tall window with a light over it.
fn tall(s: &mut Scene, f: Face, [u, half]: [f32; 2], [foot, top]: [f32; 2]) {
    let bar = top - 0.68;
    window(s, &PAINT, f, [u, half], [foot, bar], PLAIN);
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.1, u + half + 0.1],
        [bar, top + 0.1],
        [0.0, 0.045],
    );
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - half + 0.03, u + half - 0.03],
        [bar + 0.12, top - 0.03],
        0.05,
    );
}

fn front(s: &mut Scene) {
    for middle in BOWS {
        let line = bow(middle, 0.0);
        for i in [1, 3] {
            let (f, _) = SITE.between(line[i], line[i + 1]);
            tall(s, f, [0.0, 0.44], [FLOOR + 0.35, 38.15]);
            window(s, &PAINT, f, [0.0, 0.44], [39.85, 41.6], PLAIN);
            slab(s, STONE, f, [-0.58, 0.58], [39.68, 39.8], [0.0, 0.09]);
        }
    }
    // The entrance between the bows: a double door under a round light, in an arch of stone.
    let f = SITE.facing(MAIN[1]);
    let u = 6.55;
    let spring = FLOOR + 2.2;
    let arch = |half: f32| -> Vec<[f32; 2]> {
        let mut line = vec![[u + half, FLOOR]];
        line.extend(
            (0..=14)
                .map(|i| PI * i as f32 / 14.0)
                .map(|a| [u + half * a.cos(), spring + half * 0.95 * a.sin()]),
        );
        line.push([u - half, FLOOR]);
        line
    };
    poly(s, STONE, f, &arch(1.02), 0.03);
    poly(s, M(Mat::Glass), f, &arch(0.82), 0.04);
    slab(
        s,
        DARK[0],
        f,
        [u - 0.82, u + 0.82],
        [spring - 0.06, spring + 0.06],
        [0.03, 0.07],
    );
    for way in [-1.0, 1.0] {
        leaf(s, f, [u + way * 0.4, 0.39], [FLOOR, spring - 0.06], DARK);
    }
    for at in [u - 0.5, u + 0.5] {
        window(s, &PAINT, f, [at, 0.32], [39.85, 41.6], PLAIN);
    }
}

fn sides(s: &mut Scene) {
    let (upper, lower) = ([39.9, 41.6], [FLOOR + 0.8, FLOOR + 2.9]);
    // The side door at the landing, with a light over it, and the window above it.
    let f = SITE.facing(WING[1]);
    let u = -0.12;
    slab(s, TRIM, f, [u - 0.5, u + 0.5], [FLOOR, 37.85], [0.0, 0.045]);
    leaf(s, f, [u, 0.4], [FLOOR, FLOOR + 2.08], DARK);
    panel(s, M(Mat::Glass), f, [u - 0.4, u + 0.4], [FLOOR + 2.18, 37.75], 0.05);
    window(s, &PAINT, f, [u, 0.33], [39.95, 41.5], PLAIN);
    // The west: a narrow window at the height of the stairs, and those of the wing.
    let west = SITE.left(MAIN[0]);
    window(s, &PAINT, west, [-6.1, 0.3], [37.5, 39.3], PLAIN);
    window(s, &PAINT, west, [-14.7, 0.44], upper, PLAIN);
    window(s, &PAINT, west, [-14.7, 0.44], lower, PLAIN);
    let west = SITE.left(WING[0]);
    let east = SITE.right(MAIN[2]);
    for v in [8.7, 11.7] {
        window(s, &PAINT, west, [-v, 0.42], upper, PLAIN);
        window(s, &PAINT, west, [-v, 0.42], lower, PLAIN);
    }
    for v in [3.1, 6.3, 14.4] {
        window(s, &PAINT, east, [v, 0.44], upper, PLAIN);
        window(s, &PAINT, east, [v, 0.44], lower, PLAIN);
    }
    for w in BAY.windows(2) {
        let (f, _) = SITE.between(w[0], w[1]);
        window(s, &PAINT, f, [0.0, 0.44], upper, PLAIN);
        window(s, &PAINT, f, [0.0, 0.44], lower, PLAIN);
    }
    let back = SITE.behind(MAIN[3]);
    for u in [2.4, 6.2, 11.4] {
        window(s, &PAINT, back, [-u, 0.42], [40.3, 41.7], PLAIN);
    }
    window(s, &PAINT, back, [-2.4, 0.42], [FLOOR + 1.0, FLOOR + 2.8], PLAIN);
    // The low parts behind.
    let glass = [FLOOR + 1.1, FLOOR + 2.6];
    window(s, &PAINT, SITE.behind(REAR[3]), [-11.4, 0.42], glass, PLAIN);
    window(s, &PAINT, SITE.right(REAR[2]), [18.6, 0.42], glass, PLAIN);
    let y = [34.7, 35.3, 38.7];
    siding(s, BOARDS, SITE.left(LOW[0]), [-LOW[3], -MAIN[3]], y);
    let back = SITE.behind(LOW[3]);
    siding(s, BOARDS, back, [-REAR[0], -LOW[0]], y);
    window(s, &PAINT, back, [-7.0, 0.36], glass, PLAIN);
    let ground = map::ground(SITE.at(5.7, LOW[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-6.22, -5.18],
        [ground - 0.1, ground + 2.2],
        [0.0, 0.055],
    );
    leaf(s, back, [-5.7, 0.43], [ground, ground + 2.08], DARK);
}

fn porch(s: &mut Scene) {
    for u in PIERS {
        let (p, way) = stand(u);
        for at in [p - way * 0.25, p + way * 0.25] {
            let c = SITE.at(at.x, at.y);
            lathe(
                s,
                TRIM,
                [c.x, c.y],
                &[
                    (PIER, 0.19),
                    (PIER + 0.07, 0.19),
                    (PIER + 0.12, 0.15),
                    (PIER + 0.8, 0.145),
                    (BEAM - 0.24, 0.12),
                    (BEAM - 0.2, 0.15),
                    (BEAM - 0.1, 0.19),
                    (BEAM, 0.19),
                ],
                12,
                0.0,
            );
        }
    }
    for line in rails() {
        balusters(s, TRIM, &SITE, &line, FLOOR);
    }
    // The landing's low wall has stone balusters.
    balusters(
        s,
        STONE,
        &SITE,
        &[[LANDING[0] - 0.1, LANDING[1] + 0.4], [LANDING[0] - 0.1, 3.1]],
        FLOOR + 0.08,
    );
    balusters(
        s,
        STONE,
        &SITE,
        &[[LANDING[0] - 0.1, 3.5], [LANDING[0] - 0.1, LANDING[3] - 0.41]],
        FLOOR + 0.08,
    );
    // The beam and the edge of the roof follow the front.
    let line = |r: f32, v: f32, side: f32| {
        let mut all = vec![[MIDDLE - side, MAIN[1]]];
        all.extend(front_line(r, v, [MIDDLE - side, MIDDLE + side]));
        all.push([MIDDLE + side, MAIN[1]]);
        all
    };
    let along = line(3.75, -1.12, 6.2);
    SITE.run(s, TRIM, &along, [-0.17, 0.17], [BEAM, 38.9]);
    SITE.run(s, TRIM, &along, [-0.17, 0.24], [38.9, 38.97]);
    let edge = line(4.33, -1.75, 6.7);
    SITE.run(s, TRIM, &edge, [-0.42, 0.0], [38.97, 39.1]);
    SITE.run(s, TRIM, &edge, [-0.42, 0.05], [39.1, 39.17]);
    // The ceiling and the roof, in strips so that each is convex.
    let across: Vec<[f32; 2]> = front_line(4.33, -1.75, [0.0, 13.4]);
    for w in across.windows(2) {
        let [[a, va], [b, vb]] = [w[0], w[1]];
        SITE.level(
            s,
            FLAT,
            &[[a, va + 0.4], [b, vb + 0.4], [b, MAIN[1]], [a, MAIN[1]]],
            38.85,
            false,
        );
        SITE.slope(
            s,
            [FLAT, TRIM],
            &[[a, 39.18, va], [b, 39.18, vb], [b, 39.5, MAIN[1]], [a, 39.5, MAIN[1]]],
        );
    }
}

fn roofs(s: &mut Scene) {
    let low = EAVES + 0.02;
    let [u0, v0, u1, v1] = [0.02, 1.4, 13.2, 16.7];
    SITE.hip(s, ROOF, [u0, v0, u1, v1], [6.95, 8.6, 7.05, 10.9], [low, 47.15]);
    SITE.hip(s, ROOF, [-1.18, 6.9, 3.9, 13.6], [1.9, 10.2, 3.9, 10.3], [low, 45.1]);
    // The roof of the bay, up to a short ridge that runs into the main roof.
    let [p0, p1, p2, p3] = [
        [13.19, low, 7.0],
        [14.35, low, 8.35],
        [14.35, low, 11.85],
        [13.19, low, 13.1],
    ];
    let (tip, end) = ([11.1, 45.2, 10.1], [9.6, 45.2, 10.1]);
    for face in [
        [p0, p1, tip],
        [p1, p2, tip],
        [p2, p3, tip],
        [end, p0, tip],
        [p3, end, tip],
    ] {
        SITE.slope(s, [ROOF, ROOF], &face);
    }
    // The round roofs of the bows, with a white pin on each.
    for middle in BOWS {
        for w in bow(middle, 0.45).windows(2) {
            let [a, b] = [w[0], w[1]];
            SITE.slope(
                s,
                [ROOF, ROOF],
                &[[a[0], low, a[1]], [b[0], low, b[1]], [middle, 44.75, 4.5]],
            );
            SITE.level(s, TRIM, &[a, b, [middle, 2.4]], EAVES - 0.02, false);
        }
        let p = SITE.at(middle, 4.5);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[(44.6, 0.05), (44.9, 0.05), (45.0, 0.12), (45.14, 0.1), (45.2, 0.0)],
            8,
            0.0,
        );
    }
    SITE.level(s, TRIM, &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], EAVES - 0.024, false);
    SITE.level(
        s,
        TRIM,
        &[[-1.18, 6.9], [1.0, 6.9], [1.0, 13.6], [-1.18, 13.6]],
        EAVES - 0.028,
        false,
    );
    SITE.level(s, TRIM, &[p0, p1, p2, p3].map(|[u, _, v]| [u, v]), EAVES - 0.032, false);
    // The gable between the bows.
    SITE.gable(s, [ROOF, TRIM, TRIM], [6.0, 2.7, 7.8, 5.4], true, [43.62, 45.05], 0.2);
    let f = SITE.facing(2.9);
    slab(s, TRIM, f, [6.2, 7.6], [43.3, 43.7], [-0.2, 0.0]);
    // The cornice along the eaves, with its blocks.
    let mut line = vec![[u0, 6.9], [u0, v0]];
    for middle in BOWS {
        line.extend(bow(middle, 0.45).into_iter().filter(|p| p[1] < v0));
    }
    line.extend([
        [u1, v0],
        [u1, 7.0],
        [14.35, 8.35],
        [14.35, 11.85],
        [u1, 13.1],
        [u1, v1],
        [u0, v1],
        [u0, 13.6],
        [-1.18, 13.6],
        [-1.18, 6.9],
        [u0, 6.9],
    ]);
    SITE.run(s, TRIM, &line, [-0.12, 0.04], [EAVES - 0.16, EAVES + 0.03]);
    for w in line.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        let count = (half * 2.0 / 0.55) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            slab(
                s,
                SHADE,
                f,
                [u - 0.06, u + 0.06],
                [EAVES - 0.2, EAVES - 0.06],
                [-0.4, -0.13],
            );
        }
    }
    for ([u, v], [w, d], foot, top) in [
        ([1.35, 4.9], [0.42, 0.55], 43.2, 47.4),
        ([12.35, 4.7], [0.42, 0.55], 43.2, 47.4),
        ([10.2, 12.3], [0.6, 0.42], 44.5, 47.6),
        ([2.4, 12.3], [0.6, 0.42], 43.6, 46.6),
        ([10.0, 21.15], [0.4, 0.26], 34.8, 43.6),
    ] {
        SITE.chimney(s, BRICK, [u, v], [w, d], [foot, top]);
    }
    // The low roofs behind.
    SITE.gable(
        s,
        [ROOF, TRIM, BRICK],
        [7.35, MAIN[3], 12.75, 21.2],
        true,
        [39.37, 41.4],
        0.35,
    );
    SITE.slope(
        s,
        [FLAT, TRIM],
        &[
            [4.6, 38.78, MAIN[3]],
            [REAR[0], 38.92, MAIN[3]],
            [REAR[0], 38.92, 20.3],
            [4.6, 38.78, 20.3],
        ],
    );
    SITE.run(
        s,
        TRIM,
        &[[REAR[0], 20.28], [4.62, 20.28], [4.62, MAIN[3]]],
        [-0.3, 0.03],
        [38.6, 38.77],
    );
}

/// The garage, the shed under the trees, and the hedge along the drive.
fn behind(s: &mut Scene) {
    let paint = [ROOF, TRIM];
    let [u0, v0, u1, v1] = GARAGE;
    let y = [34.9, 35.0, 38.15];
    siding(s, BOARDS, SITE.facing(v0), [u0, u1], y);
    siding(s, BOARDS, SITE.behind(v1), [-u1, -u0], y);
    siding(s, BOARDS, SITE.left(u0), [-v1, -v0], y);
    siding(s, BOARDS, SITE.right(u1), [v0, v1], [34.9, 35.0, 40.45]);
    SITE.slope(
        s,
        paint,
        &[
            [u0 - 0.25, 38.2, v0 - 0.25],
            [9.4, 38.32, v0 - 0.25],
            [9.4, 38.32, v1 + 0.25],
            [u0 - 0.25, 38.2, v1 + 0.25],
        ],
    );
    SITE.slope(
        s,
        paint,
        &[
            [9.4, 38.32, v0 - 0.25],
            [u1 + 0.25, 40.75, v0 - 0.25],
            [u1 + 0.25, 40.75, v1 + 0.25],
            [9.4, 38.32, v1 + 0.25],
        ],
    );
    for (f, way) in [(SITE.facing(v0), 1.0), (SITE.behind(v1), -1.0)] {
        poly(
            s,
            BOARDS[0],
            f,
            &[
                [9.4 * way, 38.1],
                [u1 * way, 38.1],
                [u1 * way, 40.5],
                [9.4 * way, 38.27],
            ],
            0.0,
        );
    }
    poly(
        s,
        BOARDS[0],
        SITE.left(u1),
        &[[-v1, 38.1], [-v0, 38.1], [-v0, 40.5], [-v1, 40.5]],
        0.0,
    );
    let west = SITE.left(u0);
    for v in [42.0, 46.4] {
        let ground = map::ground(SITE.at(u0 - 0.3, v));
        slab(
            s,
            TRIM,
            west,
            [-v - 1.4, -v + 1.4],
            [ground - 0.1, ground + 2.35],
            [0.0, 0.055],
        );
        for i in 0..4 {
            slab(
                s,
                SHADE,
                west,
                [-v - 1.28, -v + 1.28],
                [ground + 0.04 + 0.56 * i as f32, ground + 0.56 + 0.56 * i as f32],
                [0.055, 0.075],
            );
        }
    }
    let [u0, v0, u1, v1] = SHED;
    let y = [34.8, 34.9, 37.15];
    siding(s, BOARDS, SITE.facing(v0), [u0, u1], y);
    siding(s, BOARDS, SITE.behind(v1), [-u1, -u0], y);
    siding(s, BOARDS, SITE.left(u0), [-v1, -v0], y);
    siding(s, BOARDS, SITE.right(u1), [v0, v1], [34.8, 34.9, 38.2]);
    for (f, way) in [(SITE.facing(v0), 1.0), (SITE.behind(v1), -1.0)] {
        poly(
            s,
            BOARDS[0],
            f,
            &[[u0 * way, 37.1], [u1 * way, 37.1], [u1 * way, 38.25], [u0 * way, 37.2]],
            0.0,
        );
    }
    SITE.slope(
        s,
        paint,
        &[
            [u0 - 0.2, 37.15, v0 - 0.2],
            [u1 + 0.2, 38.38, v0 - 0.2],
            [u1 + 0.2, 38.38, v1 + 0.2],
            [u0 - 0.2, 37.15, v1 + 0.2],
        ],
    );
    let f = SITE.facing(v0);
    let ground = map::ground(SITE.at(14.7, v0 - 0.3));
    slab(s, TRIM, f, [14.2, 15.2], [ground - 0.1, ground + 2.1], [0.0, 0.05]);
    leaf(s, f, [14.7, 0.42], [ground, ground + 2.0], DARK);
    let pieces = 16;
    for i in 0..pieces {
        let v = |i: usize| HEDGE[1] + (HEDGE[3] - HEDGE[1]) * i as f32 / pieces as f32;
        SITE.cuboid(
            s,
            M(Mat::DarkLeaf),
            [HEDGE[0] + 0.02 * (i % 3) as f32, HEDGE[2]],
            [34.6, 36.6 + 0.04 * (i % 2) as f32],
            [v(i), v(i + 1)],
        );
    }
}

#[test]
fn a_visitor_can_climb_to_the_door_and_to_the_side_door() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -14.2],
        [-4.6, -13.9, 16.6, 24.0],
        &[
            ("the door", [6.55, 0.9], FLOOR),
            ("the western end of the porch", [2.9, 0.2], FLOOR),
            ("the eastern end of the porch", [10.2, 0.2], FLOOR),
            ("the side door", [-0.2, 6.6], FLOOR),
            ("the back door", [5.7, 20.9], map::ground(SITE.at(5.7, 20.9))),
        ],
    );
}
