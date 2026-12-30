//! 996 Washington Avenue: a large white wooden house on a bank over the street, with a wing that stands forward over a
//! three-sided bay, and a porch beside it. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from the avenue, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/washington-ave-996.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::world,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, flight, iron_rail, leaf, siding, window},
            kit::Model,
            lot,
            outdoors::shrub,
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0503"],
    address: "996 Washington Ave",
    evidence: &[
        Evidence {
            what: "Size, place and height of the house and its parts and roofs, to about 0.3 m, and the front part to about 0.6 m, as trees hid it",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20",
        },
        Evidence {
            what: "Front: boards, bay, pair of windows, porch with its posts and green rail, long windows, glazed doors, brick steps, lamp with three globes, wall at the pavement, two gateposts; windows of the western side near the front",
            known: Known::Seen,
            from: "Google Street View of 996 and 1004, June 2023",
        },
        Evidence {
            what: "Skylight and vents on the roof, and the paving behind",
            known: Known::Seen,
            from: "County aerial photo of 2025, to about 0.8 m",
        },
        Evidence {
            what: "Eastern end of the wall at the pavement, the eastern side, the back and its door, and the windows of the upper floor over the porch",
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
    at: Vec2::new(-641.0, 421.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(WEST), 42.6),
            (SITE.plan(FORE), 42.0),
            (SITE.plan(EAST), 41.9),
            (SITE.plan(BEHIND), 39.0),
            (SITE.plan(REAR), 37.9),
            (SITE.plan(PORCH), 36.6),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| s.lay(tile, Mat::Concrete, &yard_behind(), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-638.11, 407.51, 156.0));

const WHITE: Ink = C(0xe8e8e3);
const LINE: Ink = C(0xcdcec9);
const TRIM: Ink = C(0xf0efea);
const GREEN: Ink = C(0x27463c);
const ROOF: Ink = C(0x67645f);
const BRICK: Ink = M(Mat::RedBrick);
const WALLS: [Ink; 4] = [WHITE, LINE, TRIM, BRICK];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: C(0xc4c4bd),
    shutter: WHITE,
};
const SIX: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};

/// The wing that stands forward at the west, and the wider part behind it.
const FORE: [f32; 4] = [8.0, 2.4, 14.2, 8.0];
const WEST: [f32; 4] = [6.5, 8.0, 14.2, 17.0];
const EAST: [f32; 4] = [0.0, 4.6, 8.0, 11.8];
/// The lower parts behind: that under the long slope, and that with the flat roof.
const BEHIND: [f32; 4] = [0.1, 11.8, 6.5, 17.0];
const REAR: [f32; 4] = [2.1, 17.0, 13.7, 22.6];
const PORCH: [f32; 4] = [-0.6, 2.5, 8.0, 4.6];
/// Below the lowest ground at the house.
const FOOT: f32 = 30.5;
const FLOOR: f32 = 32.3;
const EAVES: f32 = 40.1;
const BAY: (f32, f32, f32) = (11.1, 1.55, 1.1);
const BAY_TOP: f32 = 36.0;
const POSTS: [f32; 4] = [-0.5, 2.4, 5.2, 7.9];
const DOOR: f32 = 6.65;
/// The wall at the pavement, from the line to 1004 eastwards.
const WALL: &[[f32; 2]] = &[[10.5, -5.95], [-0.55, -5.9], [-13.5, -5.7]];
const LAMP: [f32; 2] = [-4.6, 3.6];
const GATE: [[f32; 2]; 2] = [[15.75, 2.0], [17.4, 2.0]];
const SHRUBS: [([f32; 2], f32); 7] = [
    ([0.6, 1.8], 0.55),
    ([1.8, 1.8], 0.55),
    ([3.0, 1.8], 0.55),
    ([4.2, 1.8], 0.5),
    ([8.9, 1.5], 0.7),
    ([14.0, 1.2], 0.85),
    ([-0.6, 1.8], 0.5),
];

/// The bay on the ground, `more` out from its walls.
fn bay(more: f32) -> [[f32; 2]; 4] {
    let (u, half, deep) = BAY;
    let v = FORE[1];
    [
        [u - half - more, v],
        [u - half * 0.55 - more * 0.6, v - deep - more],
        [u + half * 0.55 + more * 0.6, v - deep - more],
        [u + half + more, v],
    ]
}

/// The old concrete that this house and 1004 share for parking.
fn yard_behind() -> Vec<[f32; 2]> {
    vec![
        [-654.5, 438.8],
        [-650.5, 447.5],
        [-644.0, 446.0],
        [-640.0, 447.5],
        [-633.0, 443.0],
        [-629.0, 436.8],
        [-632.5, 432.5],
        [-645.0, 437.6],
    ]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (part, top) in [
        (WEST, EAVES - 0.06),
        (FORE, EAVES - 0.05),
        (EAST, EAVES - 0.07),
        (BEHIND, 36.6),
        (REAR, 35.35),
    ] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, top);
    }
    m.solid(Mat::RedBrick, SITE.outline(&bay(0.03)), FOOT, FLOOR - 0.05);
    m.solid(Mat::Trim, SITE.outline(&bay(0.0)), FLOOR - 0.05, BAY_TOP);
    m.floor(SITE.plan(PORCH), FLOOR, 0.15, Mat::Slate, Mat::Pine);
    m.solid(
        Mat::RedBrick,
        SITE.plan([PORCH[0] + 0.1, PORCH[1] + 0.1, PORCH[2] - 0.01, PORCH[3]]),
        FOOT,
        FLOOR - 0.14,
    );
    let (foot, head) = (SITE.at(DOOR, PORCH[1] - 1.5), SITE.at(DOOR, PORCH[1]));
    flight(&mut m, foot, head, 1.7, [map::ground(foot), FLOOR], Mat::RedBrick);
    for [u, v] in GATE {
        let y = map::ground(SITE.at(u, v));
        m.solid(
            Mat::Stone,
            SITE.plan([u - 0.24, v - 0.24, u + 0.24, v + 0.24]),
            y - 0.4,
            y + 1.75,
        );
        m.solid(
            Mat::Stone,
            SITE.plan([u - 0.31, v - 0.31, u + 0.31, v + 0.31]),
            y + 1.75,
            y + 1.88,
        );
    }
    m
});

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    fore(s);
    east(s);
    sides(s);
    porch(s);
    roofs(s);
    grounds(s);
}

fn fore(s: &mut Scene) {
    let f = SITE.facing(FORE[1]);
    siding(s, WALLS, f, [FORE[0], FORE[2]], [FOOT, FLOOR, EAVES - 0.1]);
    for u in [BAY.0 - 0.5, BAY.0 + 0.5] {
        window(s, &PAINT, f, [u, 0.43], [37.2, 39.4], SIX);
    }
    // The gable over it. Trees hid it from above.
    let middle = (FORE[0] + FORE[2]) / 2.0;
    for i in 0..13 {
        let y = EAVES + i as f32 * 0.13;
        let half = (42.0 - y) / (42.0 - EAVES) * 3.0;
        slab(
            s,
            LINE,
            f,
            [middle - half, middle + half],
            [y - 0.012, y],
            [0.004, 0.02],
        );
    }
    let corners = bay(0.0);
    for w in corners.windows(2) {
        let (f, half) = SITE.between(w[0], w[1]);
        slab(s, TRIM, f, [-half, half], [FLOOR - 0.05, FLOOR + 0.08], [0.0, 0.06]);
        slab(s, TRIM, f, [-half, half], [35.55, 35.65], [0.0, 0.05]);
        let wide = half - 0.16;
        slab(
            s,
            C(0xd6d6d0),
            f,
            [-wide, wide],
            [FLOOR + 0.2, FLOOR + 0.62],
            [0.0, 0.012],
        );
        slab(s, C(0xd6d6d0), f, [-wide, wide], [35.7, 35.9], [0.0, 0.012]);
        window(s, &PAINT, f, [0.0, (half - 0.26).min(0.48)], [FLOOR + 0.8, 35.35], SIX);
    }
    let (low, high) = (bay(0.32), bay(-0.5));
    SITE.level(s, TRIM, &low, BAY_TOP + 0.02, false);
    for i in 0..3 {
        let [a, b] = [low[i], low[i + 1]];
        let (f, half) = SITE.between(a, b);
        slab(s, TRIM, f, [-half, half], [BAY_TOP, BAY_TOP + 0.13], [-0.05, 0.0]);
        let y = BAY_TOP + 0.13;
        SITE.slope(
            s,
            [ROOF, TRIM],
            &[
                [a[0], y, a[1]],
                [b[0], y, b[1]],
                [high[i + 1][0], 36.6, high[i + 1][1]],
                [high[i][0], 36.6, high[i][1]],
            ],
        );
    }
    SITE.level(s, ROOF, &high, 36.602, true);
}

fn east(s: &mut Scene) {
    let f = SITE.facing(EAST[1]);
    siding(s, WALLS, f, [EAST[0], EAST[2]], [FLOOR - 0.1, FLOOR, EAVES - 0.3]);
    for u in [2.1, 4.4, 6.65] {
        window(s, &PAINT, f, [u, 0.42], [37.2, 39.2], SIX);
    }
    for u in [2.1, 4.4] {
        window(
            s,
            &PAINT,
            f,
            [u, 0.44],
            [FLOOR + 0.12, 34.9],
            Sash { panes: [3, 3], ..SIX },
        );
    }
    // Two narrow glazed doors in a dark frame, under a light.
    slab(
        s,
        GREEN,
        f,
        [DOOR - 0.85, DOOR + 0.85],
        [FLOOR, FLOOR + 2.85],
        [0.0, 0.05],
    );
    for way in [-1.0, 1.0] {
        let u = DOOR + way * 0.37;
        slab(
            s,
            TRIM,
            f,
            [u - 0.35, u + 0.35],
            [FLOOR + 0.02, FLOOR + 2.2],
            [0.05, 0.065],
        );
        panel(
            s,
            M(Mat::Glass),
            f,
            [u - 0.24, u + 0.24],
            [FLOOR + 0.8, FLOOR + 2.05],
            0.07,
        );
        slab(
            s,
            GREEN,
            f,
            [u - 0.24, u + 0.24],
            [FLOOR + 0.18, FLOOR + 0.62],
            [0.065, 0.07],
        );
        slab(
            s,
            C(0xd9d9d2),
            f,
            [u - 0.19, u + 0.19],
            [FLOOR + 0.23, FLOOR + 0.57],
            [0.07, 0.076],
        );
        // A lantern on each side of the doors.
        let u = DOOR + way * 1.08;
        slab(
            s,
            C(0x1d1f20),
            f,
            [u - 0.07, u + 0.07],
            [FLOOR + 1.85, FLOOR + 1.93],
            [0.0, 0.16],
        );
        slab(
            s,
            M(Mat::LitGlass),
            f,
            [u - 0.055, u + 0.055],
            [FLOOR + 1.93, FLOOR + 2.15],
            [0.03, 0.14],
        );
        slab(
            s,
            C(0x1d1f20),
            f,
            [u - 0.08, u + 0.08],
            [FLOOR + 2.15, FLOOR + 2.24],
            [0.0, 0.17],
        );
    }
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.7, DOOR + 0.7],
        [FLOOR + 2.32, FLOOR + 2.72],
        0.056,
    );
    s.letters(
        Mat::Charcoal,
        "996",
        f.p(DOOR - 1.35, FLOOR + 1.4, 0.03),
        f.right,
        f.out,
        0.018,
    );
}

fn sides(s: &mut Scene) {
    let y = [FOOT, FLOOR, EAVES - 0.1];
    let west = SITE.right(WEST[2]);
    siding(s, WALLS, west, [FORE[1], WEST[3]], y);
    for v in [5.0, 10.2, 14.6] {
        window(s, &PAINT, west, [v, 0.45], [37.2, 39.2], SIX);
        window(s, &PAINT, west, [v, 0.45], [33.0, 35.1], SIX);
    }
    // A cooler hangs in one of the lower windows.
    slab(
        s,
        C(0xd9d8d2),
        west,
        [10.2 - 0.32, 10.2 + 0.32],
        [33.05, 33.48],
        [0.05, 0.42],
    );
    let f = SITE.left(EAST[0]);
    siding(s, WALLS, f, [-EAST[3], -EAST[1]], y);
    for v in [6.6, 9.8] {
        window(s, &PAINT, f, [-v, 0.42], [37.2, 39.2], SIX);
        window(s, &PAINT, f, [-v, 0.42], [33.0, 35.1], SIX);
    }
    siding(s, WALLS, SITE.left(FORE[0]), [-EAST[1], -FORE[1]], y);
    siding(
        s,
        WALLS,
        SITE.behind(WEST[3]),
        [-WEST[2], -WEST[0]],
        [35.3, 35.4, EAVES - 0.1],
    );
    window(s, &PAINT, SITE.behind(WEST[3]), [-10.3, 0.42], [38.0, 39.4], SIX);
    let f = SITE.left(BEHIND[0]);
    siding(s, WALLS, f, [-BEHIND[3], -BEHIND[1]], [FOOT, FLOOR, 36.5]);
    window(s, &PAINT, f, [-14.4, 0.42], [33.4, 35.2], SIX);
    let y = [FOOT, FLOOR + 0.2, 35.3];
    let back = SITE.behind(REAR[3]);
    siding(s, WALLS, back, [-REAR[2], -REAR[0]], y);
    siding(s, WALLS, SITE.left(REAR[0]), [-REAR[3], -REAR[1]], y);
    siding(s, WALLS, SITE.right(REAR[2]), [REAR[1], REAR[3]], y);
    for u in [-11.6, -5.6, -3.6] {
        window(s, &PAINT, back, [u, 0.42], [33.4, 34.8], SIX);
    }
    let ground = map::ground(SITE.at(8.4, REAR[3] + 0.4));
    slab(
        s,
        TRIM,
        back,
        [-8.95, -7.85],
        [ground - 0.1, ground + 2.15],
        [0.0, 0.055],
    );
    leaf(s, back, [-8.4, 0.45], [ground, ground + 2.05], [GREEN, C(0x1b332b)]);
}

fn porch(s: &mut Scene) {
    let [u0, v0, u1, v1] = PORCH;
    let edge = v0 + 0.12;
    let f = SITE.facing(edge);
    for u in POSTS {
        let p = SITE.at(u, edge);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (FLOOR, 0.09),
                (FLOOR + 0.95, 0.09),
                (FLOOR + 1.0, 0.06),
                (FLOOR + 1.1, 0.085),
                (FLOOR + 1.6, 0.065),
                (FLOOR + 2.4, 0.055),
                (FLOOR + 2.46, 0.09),
                (35.5, 0.09),
            ],
            8,
            0.0,
        );
        for way in [-1.0, 1.0] {
            let end = u + way * 0.34;
            if end > u0 && end < u1 {
                bar(s, TRIM, f, [u + way * 0.07, 35.1], [end, 35.46], 0.07, [-0.025, 0.025]);
            }
        }
    }
    slab(
        s,
        TRIM,
        SITE.facing(v0),
        [u0, u1],
        [FLOOR - 0.3, FLOOR - 0.02],
        [0.0, 0.03],
    );
    SITE.cuboid(s, TRIM, [u0, u1], [35.5, 35.75], [v0 + 0.02, v0 + 0.22]);
    SITE.cuboid(s, TRIM, [u0, u0 + 0.2], [35.5, 35.75], [v0 + 0.22, v1]);
    SITE.cuboid(s, TRIM, [u0 - 0.3, u1], [35.75, 35.86], [v0 - 0.3, v1]);
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [u0 - 0.33, 35.92, v0 - 0.33],
            [u1, 35.92, v0 - 0.33],
            [u1, 36.55, v1],
            [u0 - 0.33, 36.55, v1],
        ],
    );
    // Green rails over white balusters.
    let line = [[u0 + 0.1, v1], [u0 + 0.1, edge + 0.09]];
    balusters(s, GREEN, &SITE, &line, FLOOR);
    for w in POSTS[..3].windows(2) {
        balusters(s, GREEN, &SITE, &[[w[0] + 0.09, edge], [w[1] - 0.09, edge]], FLOOR);
    }
    for u in [DOOR - 0.92, DOOR + 0.92] {
        let foot = v0 - 1.5;
        iron_rail(s, &SITE, &[[u, map::ground(SITE.at(u, foot)), foot], [u, FLOOR, v0]]);
    }
}

fn roofs(s: &mut Scene) {
    let ink = [ROOF, TRIM, WHITE];
    let [u0, v0, u1, v1] = FORE;
    SITE.gable(
        s,
        ink,
        [u0 - 0.4, v0 - 0.4, u1 + 0.4, v1 + 1.6],
        true,
        [EAVES, 42.0],
        0.4,
    );
    let (f, middle) = (SITE.facing(v0), (u0 + u1) / 2.0);
    for (end, way) in [(u0 - 0.4, 1.0), (u1 + 0.4, -1.0)] {
        bar(
            s,
            TRIM,
            f,
            [end + way * 0.02, EAVES - 0.12],
            [middle, 41.88],
            0.22,
            [0.34, 0.4],
        );
    }
    // Over the wide part the ridge stands further east, and the back slopes too.
    let [_, v0, _, v1] = WEST;
    let ridge = 10.35;
    let (a, b) = (6.1, u1 + 0.4);
    let end = v1 + 0.35;
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [b, EAVES + 0.02, v0],
            [b, EAVES + 0.02, end],
            [ridge, 42.5, 13.2],
            [ridge, 42.5, v0],
        ],
    );
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            [a, EAVES + 0.3, v0],
            [a, EAVES + 0.3, end],
            [ridge, 42.5, 13.2],
            [ridge, 42.5, v0],
        ],
    );
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[[a, EAVES + 0.3, end], [b, EAVES + 0.02, end], [ridge, 42.5, 13.2]],
    );
    let front = SITE.facing(v0);
    poly(
        s,
        WHITE,
        front,
        &[[a, EAVES + 0.3], [b, EAVES + 0.02], [ridge, 42.48]],
        0.0,
    );
    slab(
        s,
        TRIM,
        SITE.behind(v1),
        [-WEST[2], -WEST[0]],
        [EAVES - 0.1, EAVES + 0.05],
        [0.0, 0.3],
    );
    slab(
        s,
        TRIM,
        SITE.right(WEST[2]),
        [FORE[1], v1],
        [EAVES - 0.1, EAVES - 0.02],
        [0.05, 0.36],
    );
    let [u0, v0, _, v1] = EAST;
    SITE.gable(
        s,
        ink,
        [u0 - 0.35, v0 - 0.45, ridge, v1 + 0.45],
        false,
        [EAVES - 0.05, 41.9],
        0.35,
    );
    slab(
        s,
        TRIM,
        SITE.facing(v0),
        [u0, FORE[0]],
        [EAVES - 0.3, EAVES - 0.1],
        [0.05, 0.4],
    );
    // The long slope behind, and the flat roof with a low ridge at its west.
    let [u0, v0, u1, v1] = BEHIND;
    let fall = |u: f32, v: f32| 39.0 - 0.36 * (6.5 - u) - 0.1 * (v - v0);
    let corner = |u: f32, v: f32| [u, fall(u, v), v];
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[
            corner(u0 - 0.35, v0),
            corner(u1, v0),
            corner(u1, v1 + 0.2),
            corner(u0 - 0.35, v1 + 0.2),
        ],
    );
    poly(
        s,
        WHITE,
        SITE.behind(v1),
        &[
            [-u1, 35.3],
            [-u0, 35.3],
            [-u0, fall(u0, v1) - 0.05],
            [-u1, fall(u1, v1) - 0.05],
        ],
        0.012,
    );
    let [u0, v0, u1, v1] = REAR;
    SITE.cuboid(s, ROOF, [u0 - 0.25, u1 + 0.25], [35.35, 35.5], [v0 + 0.02, v1 + 0.3]);
    SITE.gable(s, ink, [8.0, v0, u1 + 0.3, v1 + 0.35], true, [35.52, 37.8], 0.3);
    // The pale skylight, and five short pipes.
    let (u, v) = (4.6, 10.0);
    let y = |v: f32| 41.9 - (v - 8.2) * (41.9 - EAVES + 0.05) / 4.05 + 0.05;
    SITE.slope(
        s,
        [C(0xcbb9a4), C(0x8d8174)],
        &[
            [u - 1.2, y(v - 1.2), v - 1.2],
            [u + 1.2, y(v - 1.2), v - 1.2],
            [u + 1.2, y(v + 1.2), v + 1.2],
            [u - 1.2, y(v + 1.2), v + 1.2],
        ],
    );
    for [x, z] in VENTS {
        let base = if z < 416.0 { 40.6 } else { 41.0 };
        lathe(
            s,
            C(0x8e9294),
            [x, z],
            &[
                (base, 0.07),
                (base + 1.4, 0.07),
                (base + 1.41, 0.12),
                (base + 1.5, 0.02),
            ],
            8,
            0.0,
        );
    }
}

const VENTS: [[f32; 2]; 5] = [
    [-644.6, 418.4],
    [-643.4, 418.5],
    [-642.7, 421.6],
    [-640.0, 414.6],
    [-637.0, 421.1],
];

fn grounds(s: &mut Scene) {
    lot::retaining(s, Mat::Concrete, &world(&SITE, WALL), 0.3, 0.12);
    for ([u, v], size) in SHRUBS {
        shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
    for [u, v] in GATE {
        let p = SITE.at(u, v);
        let y = map::ground(p) + 1.88;
        lathe(
            s,
            C(0x8e4a37),
            [p.x, p.y],
            &[
                (y, 0.1),
                (y + 0.06, 0.07),
                (y + 0.12, 0.17),
                (y + 0.24, 0.22),
                (y + 0.36, 0.17),
                (y + 0.44, 0.03),
            ],
            10,
            0.0,
        );
    }
    // A black lamp that carries three white globes.
    let (p, y) = (SITE.at(LAMP[0], LAMP[1]), map::ground(SITE.at(LAMP[0], LAMP[1])));
    let iron = C(0x1d1f20);
    lathe(
        s,
        iron,
        [p.x, p.y],
        &[(y - 0.1, 0.13), (y + 0.35, 0.1), (y + 0.4, 0.045), (y + 2.5, 0.04)],
        8,
        0.0,
    );
    let f = SITE.facing(LAMP[1]);
    bar(
        s,
        iron,
        f,
        [LAMP[0] - 0.36, y + 2.1],
        [LAMP[0] + 0.36, y + 2.1],
        0.04,
        [-0.02, 0.02],
    );
    for (off, foot) in [(-0.36, 2.1), (0.36, 2.1), (0.0, 2.5)] {
        let q = SITE.at(LAMP[0] + off, LAMP[1]);
        let y = y + foot;
        lathe(
            s,
            M(Mat::Trim),
            [q.x, q.y],
            &[
                (y, 0.05),
                (y + 0.06, 0.13),
                (y + 0.17, 0.17),
                (y + 0.28, 0.13),
                (y + 0.34, 0.02),
            ],
            10,
            0.0,
        );
    }
}

#[test]
fn a_visitor_can_walk_to_the_door_and_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [18.7, -4.0],
        [-4.0, -5.0, 15.6, 24.5],
        &[
            ("the door", [DOOR, 4.0], FLOOR),
            ("the porch", [1.0, 3.8], FLOOR),
            ("the back", [8.4, 23.4], map::ground(SITE.at(8.4, 23.4))),
        ],
    );
}
