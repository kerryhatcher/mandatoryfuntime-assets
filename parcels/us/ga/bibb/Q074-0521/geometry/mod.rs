//! 956 High Street: a pale yellow wooden house of about 1875 with dark shutters, gables on all sides, a low bay in front and a
//! porch round its eastern corner. It is let as flats: four meters hang on the bay. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, which is to the west, and
//! `v` in from it. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-956.md`.

use std::{f32::consts::FRAC_PI_2, sync::LazyLock};

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, flight, iron_rail, leaf, siding, window},
            kit::Model,
            outdoors::shrub,
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0521"],
    address: "956 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs, bay, porch and low wing, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "The front and the western side: colours, windows with their shutters, bay with meters, porch, steps, lattice screen and machine",
            known: Known::Seen,
            from: "Google Street View, June 2023, from before 962",
        },
        Evidence {
            what: "Round corner of the porch, chimney, walk, drive",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The door, the windows of the eastern side and the back, and the low wing's walls",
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
    at: Vec2::new(-611.5, 542.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(LONG), 42.35),
            (SITE.plan(CROSS), 42.35),
            (SITE.plan(WING), 42.2),
            (SITE.plan(FLAT), 40.6),
            (SITE.plan(LOW), 37.4),
            (SITE.plan(BAY), 36.9),
            (SITE.plan(PORCH), 36.9),
            (SITE.plan(ENTRY), 37.2),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        s.lay(tile, Mat::Concrete, &SITE.outline(&WALK), 1);
        s.lay(tile, Mat::Concrete, &SITE.outline(&DRIVE), 1);
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-604.5, 532.6, 170.0));

const TRIM: Ink = C(0xecebe2);
const SHADE: Ink = C(0xc8c7bd);
const SHUTTER: Ink = C(0x343f4b);
const ROOF: Ink = C(0x5b6063);
const BRICK: Ink = M(Mat::RedBrick);
const LATTICE: Ink = C(0x6b5a3c);
const METER: Ink = C(0x8b9092);
const BOARDS: [Ink; 4] = [C(0xe6d898), C(0xc2b57a), TRIM, SHADE];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHUTTER,
};
const SHUTTERED: Sash = Sash {
    panes: [2, 1],
    shutters: true,
    cornice: true,
};
const PLAIN: Sash = Sash {
    panes: [2, 1],
    shutters: false,
    cornice: true,
};
const SMALL: Sash = Sash {
    panes: [1, 1],
    shutters: false,
    cornice: false,
};

/// The long part with its gable to the street, the one that crosses it to the east, the wing behind that, and what lies
/// between the two under a flat roof.
const LONG: [f32; 4] = [6.95, 2.65, 12.55, 16.05];
const CROSS: [f32; 4] = [0.25, 5.5, 6.96, 10.6];
const WING: [f32; 4] = [0.45, 10.59, 5.45, 16.9];
const FLAT: [f32; 4] = [5.44, 10.59, 6.96, 16.0];
/// The low wing at the end, and the low bay in front.
const LOW: [f32; 4] = [1.25, 16.89, 5.35, 23.3];
const BAY: [f32; 4] = [7.25, -0.4, 12.35, 2.66];
/// The porch round the eastern corner, and the part with the steps.
const PORCH: [f32; 4] = [-0.45, 1.3, 5.2, 5.51];
const ENTRY: [f32; 4] = [5.19, -0.45, 7.26, 5.51];
/// The radius of the porch's round corner.
const ROUND: f32 = 1.5;
const FOOT: f32 = 28.9;
const FLOOR: f32 = 32.7;
const EAVES: f32 = 40.35;
const BEAM: f32 = 35.65;
/// The tops of the brick piers.
const PIER: f32 = 33.65;
const PIERS: [[f32; 2]; 4] = [[-0.1, 5.1], [0.35, 2.05], [5.45, 1.65], [5.45, -0.17]];
const STEPS: ([f32; 2], f32) = ([-1.65, -0.45], 6.42);
const DOOR: f32 = 6.0;
const WALK: [[f32; 2]; 4] = [[5.5, -20.6], [7.3, -20.4], [7.2, -1.65], [5.6, -1.65]];
const DRIVE: [[f32; 2]; 6] = [
    [9.5, -20.6],
    [16.0, -19.8],
    [17.3, -14.5],
    [17.8, -8.2],
    [13.2, -8.4],
    [12.3, -14.0],
];
const COOLER: [f32; 2] = [14.1, 4.6];
/// The lattice screens before and behind the machine.
const SCREENS: [[[f32; 2]; 2]; 2] = [[[12.7, 3.5], [14.7, 3.5]], [[13.4, 8.0], [15.0, 8.0]]];

/// The outline of the porch without its steps' part, `more` out from its floor.
fn corner(more: f32) -> Vec<[f32; 2]> {
    let [u0, v0, u1, v1] = PORCH;
    let (r, middle) = (ROUND + more, [u0 + ROUND, v0 + ROUND]);
    let mut line = vec![[u0 - more, v1]];
    line.extend(
        (0..=8)
            .map(|i| FRAC_PI_2 * i as f32 / 8.0)
            .map(|a| [middle[0] - r * a.cos(), middle[1] - r * a.sin()]),
    );
    line.push([u1, v0 - more]);
    line
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (part, top) in [
        (LONG, EAVES - 0.05),
        (CROSS, EAVES - 0.05),
        (WING, EAVES - 0.05),
        (FLAT, 40.3),
        (LOW, 36.05),
        (BAY, 36.3),
    ] {
        let [u0, v0, u1, v1] = part;
        m.solid(
            Mat::RedBrick,
            SITE.plan([u0 + 0.03, v0 + 0.03, u1 - 0.03, v1 - 0.03]),
            FOOT,
            FLOOR - 0.3,
        );
        m.solid(Mat::Butter, SITE.plan(part), FLOOR - 0.3, top);
    }
    let closed = |more: f32| {
        let mut line = corner(more);
        line.push([PORCH[2], PORCH[3]]);
        line
    };
    let [u0, v0, u1, v1] = ENTRY;
    for (floor, under) in [
        (SITE.outline(&closed(0.0)), SITE.outline(&closed(-0.08))),
        (SITE.plan(ENTRY), SITE.plan([u0 + 0.08, v0 + 0.08, u1, v1])),
    ] {
        m.floor(floor, FLOOR, 0.18, Mat::PaintGrey, Mat::Pine);
        m.solid(Mat::RedBrick, under, FOOT, FLOOR - 0.17);
    }
    let ([low, high], u) = STEPS;
    let (foot, head) = (SITE.at(u, low), SITE.at(u, high));
    flight(&mut m, foot, head, 1.6, [map::ground(foot), FLOOR], Mat::Maroon);
    for [u, v] in PIERS {
        m.solid(
            Mat::RedBrick,
            SITE.plan([u - 0.33, v - 0.3, u + 0.33, v + 0.3]),
            FOOT,
            PIER - 0.08,
        );
        m.solid(
            Mat::Stone,
            SITE.plan([u - 0.37, v - 0.34, u + 0.37, v + 0.34]),
            PIER - 0.08,
            PIER,
        );
    }
    m
});

/// `[u, v, size]` of each shrub.
const SHRUBS: [[f32; 3]; 6] = [
    [8.0, -0.95, 0.35],
    [9.2, -1.0, 0.4],
    [13.9, 6.3, 0.44],
    [1.5, 0.75, 0.4],
    [3.0, 0.8, 0.4],
    [4.3, 0.8, 0.35],
];

fn rails() -> [[[f32; 2]; 2]; 3] {
    [
        [[-0.1, 4.8], [0.05, 2.35]],
        [[0.68, 1.95], [5.12, 1.65]],
        [[5.45, 1.35], [5.45, 0.15]],
    ]
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    around(s);
}

fn front(s: &mut Scene) {
    let y = [FLOOR - 0.29, FLOOR, EAVES - 0.2];
    let upper = [37.4, 39.4];
    // Upstairs: a pair of windows between shutters in the gabled part, and two single ones at the left.
    let f = SITE.facing(LONG[1]);
    siding(s, BOARDS, f, [LONG[0], LONG[2]], [36.6, 36.62, y[2]]);
    let u = 9.75;
    for way in [-1.0, 1.0] {
        window(s, &PAINT, f, [u + way * 0.46, 0.38], upper, PLAIN);
        shutter(s, f, u + way * 1.2, upper);
    }
    let f = SITE.facing(CROSS[1]);
    siding(s, BOARDS, f, [CROSS[0], CROSS[2]], y);
    for u in [2.0, 4.95] {
        window(s, &PAINT, f, [u, 0.42], upper, SHUTTERED);
    }
    siding(s, BOARDS, SITE.left(LONG[0]), [-CROSS[1], -LONG[1]], y);
    // The door in the corner, and a tall window on the porch.
    slab(
        s,
        TRIM,
        f,
        [DOOR - 0.66, DOOR + 0.66],
        [FLOOR, FLOOR + 2.8],
        [0.0, 0.05],
    );
    leaf(s, f, [DOOR, 0.46], [FLOOR, FLOOR + 2.12], [C(0x4b3226), C(0x33211a)]);
    panel(
        s,
        M(Mat::Glass),
        f,
        [DOOR - 0.46, DOOR + 0.46],
        [FLOOR + 2.24, FLOOR + 2.68],
        0.056,
    );
    window(s, &PAINT, f, [2.6, 0.45], [FLOOR + 0.4, FLOOR + 2.6], SHUTTERED);
    // The bay: three windows in one frame between shutters, with panels below.
    let f = SITE.facing(BAY[1]);
    siding(s, BOARDS, f, [BAY[0], BAY[2]], [FLOOR - 0.29, FLOOR - 0.1, 35.85]);
    let u = 9.7;
    let (foot, top) = (FLOOR + 0.8, FLOOR + 2.85);
    slab(s, TRIM, f, [u - 1.55, u + 1.55], [foot - 0.12, top + 0.14], [0.0, 0.04]);
    for i in [-1.0, 0.0, 1.0] {
        window(
            s,
            &PAINT,
            f.moved(0.0, 0.0, 0.03),
            [u + i * 1.0, 0.41],
            [foot, top],
            SMALL,
        );
        slab(
            s,
            SHADE,
            f,
            [u + i * 1.0 - 0.38, u + i * 1.0 + 0.38],
            [foot - 0.5, foot - 0.22],
            [0.02, 0.032],
        );
    }
    for way in [-1.0, 1.0] {
        shutter(s, f, u + way * 1.82, [foot, top]);
    }
    let side = SITE.right(BAY[2]);
    siding(s, BOARDS, side, [BAY[1], BAY[3]], [FLOOR - 0.29, FLOOR - 0.1, 35.85]);
    siding(
        s,
        BOARDS,
        SITE.left(BAY[0]),
        [-BAY[3], -BAY[1]],
        [FLOOR - 0.29, FLOOR, 35.85],
    );
    // Four meters with their pipes on its western side.
    for i in 0..4 {
        let v = 0.45 + 0.3 * i as f32;
        slab(s, METER, side, [v - 0.1, v + 0.1], [32.75, 33.2], [0.02, 0.16]);
        slab(s, METER, side, [v - 0.025, v + 0.025], [33.2, 33.75], [0.03, 0.08]);
    }
    slab(s, METER, side, [0.3, 1.5], [33.75, 33.85], [0.03, 0.1]);
    slab(s, METER, side, [0.86, 0.92], [33.85, 36.5], [0.03, 0.09]);
}

fn shutter(s: &mut Scene, f: Face, u: f32, y: [f32; 2]) {
    slab(s, SHUTTER, f, [u - 0.2, u + 0.2], y, [0.0, 0.05]);
}

fn sides(s: &mut Scene) {
    let y = [FLOOR - 0.29, FLOOR - 0.1, EAVES - 0.2];
    let (upper, lower) = ([37.4, 39.4], [FLOOR + 0.5, FLOOR + 2.7]);
    let west = SITE.right(LONG[2]);
    siding(s, BOARDS, west, [LONG[1], LONG[3]], y);
    for v in [3.9, 6.9, 9.6, 14.2] {
        window(s, &PAINT, west, [v, 0.36], upper, PLAIN);
    }
    for v in [3.9, 6.9, 12.2] {
        window(s, &PAINT, west, [v, 0.36], lower, PLAIN);
    }
    window(s, &PAINT, west, [9.6, 0.32], [FLOOR + 0.6, FLOOR + 1.9], PLAIN);
    let east = SITE.left(CROSS[0]);
    siding(s, BOARDS, east, [-CROSS[3], -CROSS[1]], y);
    for v in [6.8, 9.3] {
        window(s, &PAINT, east, [-v, 0.4], upper, SHUTTERED);
        window(s, &PAINT, east, [-v, 0.4], lower, SHUTTERED);
    }
    let east = SITE.left(WING[0]);
    siding(s, BOARDS, east, [-WING[3], -WING[1]], y);
    for v in [12.2, 15.0] {
        window(s, &PAINT, east, [-v, 0.4], upper, PLAIN);
        window(s, &PAINT, east, [-v, 0.4], lower, PLAIN);
    }
    let back = SITE.behind(LONG[3]);
    siding(s, BOARDS, back, [-LONG[2], -LONG[0]], y);
    for y in [upper, lower] {
        window(s, &PAINT, back, [-9.7, 0.4], y, PLAIN);
    }
    siding(
        s,
        BOARDS,
        SITE.behind(FLAT[3]),
        [-FLAT[2], -FLAT[0]],
        [y[0], y[1], 40.2],
    );
    siding(s, BOARDS, SITE.right(WING[2]), [FLAT[3], WING[3]], y);
    let back = SITE.behind(WING[3]);
    siding(s, BOARDS, back, [-WING[2], -WING[0]], y);
    window(s, &PAINT, back, [-2.95, 0.4], [37.9, 39.5], PLAIN);
    // The low wing at the end.
    let y = [FLOOR - 0.29, FLOOR - 0.1, 35.95];
    siding(s, BOARDS, SITE.left(LOW[0]), [-LOW[3], -LOW[1]], y);
    siding(s, BOARDS, SITE.right(LOW[2]), [LOW[1], LOW[3]], y);
    let back = SITE.behind(LOW[3]);
    siding(s, BOARDS, back, [-LOW[2], -LOW[0]], y);
    for v in [18.6, 21.4] {
        window(
            s,
            &PAINT,
            SITE.left(LOW[0]),
            [-v, 0.4],
            [FLOOR + 0.8, FLOOR + 2.4],
            SMALL,
        );
        window(
            s,
            &PAINT,
            SITE.right(LOW[2]),
            [v, 0.4],
            [FLOOR + 0.8, FLOOR + 2.4],
            SMALL,
        );
    }
    window(s, &PAINT, back, [-3.3, 0.4], [FLOOR + 0.8, FLOOR + 2.4], SMALL);
}

fn porch(s: &mut Scene) {
    // Two slender square columns on each pier.
    for [u, v] in PIERS {
        for way in [-1.0, 1.0] {
            let at = u + way * 0.17;
            SITE.cuboid(s, TRIM, [at - 0.085, at + 0.085], [PIER, BEAM], [v - 0.085, v + 0.085]);
            SITE.cuboid(
                s,
                TRIM,
                [at - 0.115, at + 0.115],
                [PIER, PIER + 0.1],
                [v - 0.115, v + 0.115],
            );
            SITE.cuboid(
                s,
                TRIM,
                [at - 0.115, at + 0.115],
                [BEAM - 0.1, BEAM],
                [v - 0.115, v + 0.115],
            );
        }
    }
    for line in rails() {
        balusters(s, TRIM, &SITE, &line, FLOOR);
    }
    let ground = map::ground(SITE.at(STEPS.1, STEPS.0[0]));
    iron_rail(s, &SITE, &[[5.6, ground + 0.15, STEPS.0[0]], [5.6, FLOOR, STEPS.0[1]]]);
    // The beam follows the round corner, then steps forward to the pediment and goes on over the bay.
    let beam: Vec<[f32; 2]> = {
        let mut line = corner(-0.35);
        *line.last_mut().unwrap() = [5.45, PORCH[1] + 0.35];
        line.extend([[5.45, -0.15], [BAY[0], -0.15]]);
        line
    };
    SITE.run(s, TRIM, &beam, [-0.13, 0.13], [BEAM, 36.2]);
    let edge: Vec<[f32; 2]> = {
        let mut line = corner(0.3);
        *line.last_mut().unwrap() = [5.0, PORCH[1] - 0.3];
        line.extend([[5.0, -0.85], [12.75, -0.85], [12.75, BAY[3]]]);
        line
    };
    SITE.run(s, TRIM, &edge, [-0.44, 0.0], [36.2, 36.34]);
    SITE.run(s, TRIM, &edge, [-0.44, 0.06], [36.34, 36.42]);
    // The frieze of the bay.
    SITE.run(
        s,
        TRIM,
        &[[BAY[0], BAY[1]], [BAY[2], BAY[1]], [BAY[2], BAY[3]]],
        [0.0, 0.05],
        [35.85, 36.2],
    );
    // Ceilings, and the roofs, which rise a little to the walls.
    let mut inner = corner(-0.35);
    inner.push([PORCH[2], PORCH[3]]);
    SITE.level(s, TRIM, &inner, 36.19, false);
    SITE.level(
        s,
        TRIM,
        &[[5.2, -0.15], [BAY[0], -0.15], [BAY[0], ENTRY[3]], [5.2, ENTRY[3]]],
        36.185,
        false,
    );
    let paint = [ROOF, TRIM];
    let rim = corner(0.3);
    for w in rim.windows(2) {
        SITE.slope(
            s,
            paint,
            &[
                [w[0][0], 36.43, w[0][1]],
                [w[1][0], 36.43, w[1][1]],
                [2.2, 36.8, CROSS[1]],
            ],
        );
    }
    SITE.slope(
        s,
        paint,
        &[
            [5.2, 36.43, PORCH[1] - 0.3],
            [5.2, 36.8, CROSS[1]],
            [2.2, 36.8, CROSS[1]],
        ],
    );
    // The small pediment over the steps, its roof running back to the wall.
    SITE.gable(
        s,
        [ROOF, TRIM, BOARDS[0]],
        [4.95, -0.9, 7.35, CROSS[1] + 0.3],
        true,
        [36.44, 37.15],
        0.12,
    );
    let f = SITE.facing(-0.78);
    for way in [-1.0, 1.0] {
        bar(s, TRIM, f, [6.15 + way * 1.18, 36.46], [6.15, 37.08], 0.13, [0.0, 0.08]);
    }
    let (v0, v1) = (-0.9, LONG[1]);
    SITE.slope(
        s,
        paint,
        &[
            [7.3, 36.43, v0],
            [12.8, 36.43, v0],
            [LONG[2], 36.85, v1],
            [7.3, 36.85, v1],
        ],
    );
    SITE.slope(s, paint, &[[12.8, 36.43, v0], [12.8, 36.43, v1], [LONG[2], 36.85, v1]]);
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, TRIM, BOARDS[0]];
    let low = EAVES + 0.02;
    SITE.gable(s, paint, [6.45, 2.15, 13.05, 16.55], true, [low, 42.3], 0.5);
    SITE.gable(s, paint, [-0.25, 5.0, 9.75, 11.1], false, [low + 0.01, 42.27], 0.5);
    SITE.gable(s, paint, [-0.05, 8.05, 5.95, 17.4], true, [low + 0.005, 42.13], 0.5);
    let [u0, v0, u1, v1] = FLAT;
    SITE.level(
        s,
        C(0x5d4a41),
        &[[u0, v0], [u1, v0], [u1, v1 + 0.3], [u0, v1 + 0.3]],
        40.52,
        true,
    );
    slab(s, TRIM, SITE.behind(v1), [-u1, -u0], [40.2, 40.53], [0.0, 0.3]);
    // White boards along the gables, with a frieze under the eaves.
    for (f, middle, half, tip) in [
        (SITE.facing(LONG[1]), 9.75, 3.3, 42.3),
        (SITE.behind(LONG[3]), -9.75, 3.3, 42.3),
        (SITE.left(CROSS[0]), -8.05, 3.05, 42.27),
        (SITE.behind(WING[3]), -2.95, 3.0, 42.13),
    ] {
        for way in [-1.0, 1.0] {
            bar(
                s,
                TRIM,
                f,
                [middle + way * half, low - 0.02],
                [middle, tip - 0.12],
                0.2,
                [0.42, 0.49],
            );
            slab(
                s,
                TRIM,
                f,
                [middle + way * (half - 0.35) - 0.35, middle + way * (half - 0.35) + 0.35],
                [EAVES - 0.2, EAVES - 0.01],
                [0.0, 0.46],
            );
        }
    }
    window(s, &PAINT, SITE.facing(LONG[1]), [9.75, 0.26], [40.7, 41.4], SMALL);
    for (f, across) in [
        (SITE.right(LONG[2]), [LONG[1], LONG[3]]),
        (SITE.facing(CROSS[1]), [CROSS[0], CROSS[2]]),
        (SITE.left(WING[0]), [-WING[3], -CROSS[3]]),
    ] {
        slab(s, TRIM, f, across, [EAVES - 0.24, EAVES - 0.02], [0.0, 0.05]);
    }
    SITE.chimney(s, BRICK, [3.3, 11.0], [0.42, 0.42], [40.8, 43.6]);
    SITE.gable(s, paint, [0.85, WING[3], 5.75, 23.7], true, [36.1, 37.35], 0.4);
}

fn around(s: &mut Scene) {
    let at = SITE.at(COOLER[0], COOLER[1]);
    yard::cooler(s, at, map::ground(at), SITE.0.u);
    for [a, b] in SCREENS {
        let (f, half) = SITE.between(a, b);
        let y = map::ground(SITE.at(a[0], a[1]));
        for (u, y) in [(-half, [y - 0.3, y + 1.2]), (half, [y - 0.3, y + 1.2])] {
            slab(s, LATTICE, f, [u - 0.045, u + 0.045], y, [-0.045, 0.045]);
        }
        for at in [y + 0.05, y + 1.13] {
            slab(s, LATTICE, f, [-half, half], [at, at + 0.07], [-0.025, 0.025]);
        }
        let count = (half * 2.0 / 0.17) as usize;
        for i in 0..count {
            let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
            let lean = (half - u.abs()).min(0.5);
            bar(
                s,
                LATTICE,
                f,
                [u - lean, y + 0.6 - lean],
                [u + lean, y + 0.6 + lean],
                0.035,
                [0.002, 0.016],
            );
            bar(
                s,
                LATTICE,
                f,
                [u + lean, y + 0.6 - lean],
                [u - lean, y + 0.6 + lean],
                0.035,
                [-0.016, -0.002],
            );
        }
    }
    for [u, v, size] in SHRUBS {
        shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STEPS.1, -13.0],
        [-2.2, -12.4, 15.6, 24.6],
        &[
            ("the door", [DOOR, 4.8], FLOOR),
            ("the round corner of the porch", [1.4, 3.2], FLOOR),
            ("the back", [9.7, 17.2], map::ground(SITE.at(9.7, 17.2))),
        ],
    );
}
