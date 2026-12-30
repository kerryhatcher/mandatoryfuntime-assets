//! 953 High Street: a white wooden house of about 1841, made Italianate later, with a porch of fluted columns over its whole
//! front, low wings behind, a pool and a garage. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, and `v` in from it.
//! Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-953.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::{
    high_st_996::fan_palm,
    st_joseph_church::shapes::{
        Ink::{self, C, M},
        *,
    },
    washington_ave_1004::house::climb,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, doric, flight, leaf, siding, urn, window},
            kit::Model,
            outdoors::{handrail, shrub},
            parcel::*,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0515"],
    address: "953 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs, porch, wings and garage, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "The front: columns, windows, door, brackets, chimney, brick steps with rails, pedestals with urns",
            known: Known::Seen,
            from: "Photo of 2023 by Brian Brown, Vanishing Georgia",
        },
        Evidence {
            what: "Pool and its paving, court, drive, walks, pale roofs of the porches, four chimneys",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "The right end of the upper front, which a tree hides, the windows of the sides and the back, the walls of the wings and the garage, and what kind of fence stands at the west",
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
    at: Vec2::new(-617.0, 474.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        let mut all = vec![
            (SITE.plan(MAIN), 46.75),
            (SITE.plan(PORCH_ROOF), 39.3),
            (SITE.plan(BACK), 39.7),
            (SITE.plan(WING), 38.7),
        ];
        all.extend([
            (SITE.plan(BROAD), 37.2),
            (SITE.plan(LINK), 37.0),
            (SITE.plan(GARAGE), 39.2),
        ]);
        all
    },

    contents: draw,
    ground: |s, tile: IVec2| {
        for (i, (mat, outline)) in GROUND.iter().enumerate() {
            s.lay(tile, *mat, &SITE.outline(outline), 1 + i as i32);
        }
        for bed in [[1.0, -14.2, 5.6, -11.9], [9.0, -14.2, 14.6, -11.9]] {
            s.lay(tile, Mat::Mulch, &SITE.plan(bed), 1);
        }
    },
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-621.35, 484.99, -24.5));

const TRIM: Ink = C(0xf3f3f0);
const SHADE: Ink = C(0xcbcbc6);
const ROOF: Ink = C(0x5a5e62);
const FLAT: Ink = C(0xdedbd2);
const BRICK: Ink = M(Mat::RedBrick);
const PEDESTAL: Ink = C(0x9c6a5a);
const BOARDS: [Ink; 4] = [C(0xefefec), C(0xcfcfca), TRIM, SHADE];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const TALL: Sash = Sash {
    panes: [3, 3],
    shutters: false,
    cornice: true,
};
const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: false,
};
const DARK: [Ink; 2] = [C(0x3a2218), C(0x28170f)];

const MAIN: [f32; 4] = [-0.1, 1.9, 15.2, 14.8];
/// The closed porch behind, the wing after it, its broader end, the passage to the garage, and the garage.
const BACK: [f32; 4] = [-0.55, 14.79, 15.75, 20.4];
const WING: [f32; 4] = [10.6, 20.39, 15.1, 27.0];
const BROAD: [f32; 4] = [10.6, 26.99, 16.1, 30.9];
const LINK: [f32; 4] = [12.15, 30.89, 14.65, 36.4];
const GARAGE: [f32; 4] = [7.9, 36.39, 16.8, 43.3];
/// The porch, the part of it before the door, and its roof.
const PORCH: [f32; 4] = [0.2, -2.05, 14.65, 1.91];
const BEFORE: [f32; 4] = [5.0, -2.6, 9.85, -2.049];
const PORCH_ROOF: [f32; 4] = [-0.1, -2.35, 14.9, 1.91];
const FOOT: f32 = 33.1;
const FLOOR: f32 = 34.7;
const EAVES: f32 = 43.5;
const BEAM: f32 = 37.95;
/// The columns: those at the sides, and those before the door.
const COLUMNS: [[f32; 2]; 6] = [
    [0.6, -1.7],
    [4.72, -1.7],
    [5.42, -2.25],
    [9.43, -2.25],
    [10.13, -1.7],
    [14.25, -1.7],
];
const THICK: f32 = 0.25;
const DOOR: f32 = 7.42;
const STEPS: [f32; 2] = [-4.15, -2.6];
const STAIR: f32 = 7.35;
const CLIMB: [[f32; 2]; 2] = [[-14.3, 31.9], [-11.6, 33.15]];
const POOL: [f32; 4] = [1.4, 23.5, 5.2, 31.4];
const PALMS: [([f32; 2], f32); 2] = [([1.6, 34.2], 4.7), ([6.0, 34.4], 5.4)];
/// The fence at the west: from, to.
const FENCE: [[f32; 2]; 2] = [[-2.0, 14.0], [-2.0, 34.8]];
const PICKETS: [[f32; 2]; 2] = [[-2.25, -3.7], [-2.25, 1.4]];

const GROUND: &[(Mat, &[[f32; 2]])] = &[
    (
        Mat::Concrete,
        &[
            [-5.2, -14.6],
            [-2.4, -14.6],
            [-2.4, 1.5],
            [-2.25, 36.0],
            [0.5, 37.6],
            [5.4, 37.6],
            [3.8, 41.6],
            [0.9, 45.0],
            [-3.9, 46.0],
            [-4.0, 38.0],
            [-5.2, 34.0],
        ],
    ),
    (
        Mat::RedPaver,
        &[[6.55, -11.6], [8.15, -11.6], [8.95, -4.15], [5.9, -4.15]],
    ),
    (
        Mat::RedPaver,
        &[
            [14.9, -0.6],
            [16.3, 1.2],
            [16.9, 3.6],
            [16.8, 7.6],
            [15.9, 7.6],
            [15.9, 3.8],
            [15.3, 1.9],
            [14.7, 0.6],
        ],
    ),
    (
        Mat::Paver,
        &[
            [0.95, 22.6],
            [7.6, 22.6],
            [7.6, 20.4],
            [10.6, 20.4],
            [10.6, 31.0],
            [10.0, 31.0],
            [10.0, 36.3],
            [7.9, 36.3],
            [7.4, 31.8],
            [0.95, 31.8],
        ],
    ),
];

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.solid(Mat::Trim, SITE.plan(MAIN), FOOT, EAVES);
    for (part, top) in [(BACK, 39.0), (WING, 37.1), (BROAD, 36.3), (LINK, 36.3), (GARAGE, 36.8)] {
        m.solid(Mat::Trim, SITE.plan(part), FOOT, top);
    }
    for [u0, v0, u1, v1] in [PORCH, BEFORE] {
        m.floor(SITE.plan([u0, v0, u1, v1]), FLOOR, 0.2, Mat::PaintGrey, Mat::Pine);
        m.solid(
            Mat::RedBrick,
            SITE.plan([u0 + 0.03, v0 + 0.03, u1 - 0.03, v1]),
            FOOT,
            FLOOR - 0.19,
        );
    }
    let (foot, head) = (SITE.at(DOOR, STEPS[0]), SITE.at(DOOR, STEPS[1]));
    flight(&mut m, foot, head, 3.0, [map::ground(foot), FLOOR], Mat::RedBrick);
    for u in [DOOR - 1.78, DOOR + 1.78] {
        m.solid(
            Mat::RedBrick,
            SITE.plan([u - 0.27, -3.4, u + 0.27, STEPS[1] - 0.001]),
            FOOT,
            FLOOR - 0.35,
        );
        m.solid(
            Mat::Stone,
            SITE.plan([u - 0.31, -3.45, u + 0.31, STEPS[1] - 0.001]),
            FLOOR - 0.35,
            FLOOR - 0.26,
        );
    }
    climb(&mut m, &SITE, STAIR, 1.5, CLIMB, Mat::RedBrick);
    for way in [-1.0, 1.0] {
        let u = STAIR + way * 0.68;
        handrail(
            &mut m,
            SITE.at(u, CLIMB[0][0]),
            SITE.at(u, CLIMB[1][0]),
            [CLIMB[0][1], CLIMB[1][1]],
            Mat::PaintGrey,
        );
    }
    m
});

/// The two pedestals with urns at the head of the steps in the bank.
fn pedestals() -> [[f32; 2]; 2] {
    [[STAIR - 1.5, -12.2], [STAIR + 1.5, -12.2]]
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    grounds(s);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(MAIN[1]);
    siding(s, BOARDS, f, [MAIN[0], MAIN[2]], [FLOOR - 0.1, FLOOR, 42.55]);
    let upper = [39.7, 41.9];
    for u in [1.7, 4.2, 10.6, 13.1] {
        window(s, &PAINT, f, [u, 0.47], upper, TALL);
    }
    // The middle one is lower, with a panel over it in the same frame.
    slab(s, TRIM, f, [DOOR - 0.68, DOOR + 0.68], [39.6, 42.0], [0.0, 0.04]);
    slab(s, TRIM, f, [DOOR - 0.76, DOOR + 0.76], [42.0, 42.12], [0.0, 0.14]);
    slab(s, SHADE, f, [DOOR - 0.46, DOOR + 0.46], [41.42, 41.86], [0.04, 0.046]);
    window(s, &PAINT, f.moved(0.0, 0.0, 0.042), [DOOR, 0.42], [39.75, 41.25], PLAIN);
    // Below: glass doors of two leaves with a light over each.
    for u in [1.6, 4.1, 10.75, 13.2] {
        let top = 37.6;
        slab(s, TRIM, f, [u - 0.64, u + 0.64], [FLOOR + 0.1, top + 0.14], [0.0, 0.05]);
        slab(s, TRIM, f, [u - 0.72, u + 0.72], [top + 0.14, top + 0.24], [0.0, 0.12]);
        panel(s, M(Mat::Glass), f, [u - 0.5, u + 0.5], [top - 0.62, top], 0.056);
        for i in 1..5 {
            let at = u - 0.5 + 0.2 * i as f32;
            slab(s, TRIM, f, [at - 0.013, at + 0.013], [top - 0.62, top], [0.056, 0.066]);
        }
        for way in [-1.0, 1.0] {
            let middle = u + way * 0.26;
            panel(
                s,
                M(Mat::Glass),
                f,
                [middle - 0.2, middle + 0.2],
                [FLOOR + 0.42, top - 0.92],
                0.056,
            );
            slab(
                s,
                TRIM,
                f,
                [middle - 0.012, middle + 0.012],
                [FLOOR + 0.42, top - 0.92],
                [0.056, 0.066],
            );
            for i in 1..4 {
                let y = FLOOR + 0.42 + (top - 1.34 - FLOOR) * i as f32 / 4.0;
                slab(
                    s,
                    TRIM,
                    f,
                    [middle - 0.2, middle + 0.2],
                    [y - 0.012, y + 0.012],
                    [0.056, 0.066],
                );
            }
        }
    }
    // The entrance: a dark door with glass between narrow lights, a light over it, and a pilaster and a lantern at each side.
    let u = DOOR;
    slab(s, TRIM, f, [u - 1.3, u + 1.3], [FLOOR, 37.72], [0.0, 0.05]);
    slab(
        s,
        DARK[0],
        f,
        [u - 0.54, u + 0.54],
        [FLOOR + 0.02, FLOOR + 2.32],
        [0.05, 0.1],
    );
    for way in [-1.0, 1.0] {
        panel(
            s,
            M(Mat::Glass),
            f,
            [u + way * 0.25 - 0.17, u + way * 0.25 + 0.17],
            [FLOOR + 0.85, FLOOR + 2.16],
            0.106,
        );
        slab(
            s,
            DARK[1],
            f,
            [u + way * 0.25 - 0.17, u + way * 0.25 + 0.17],
            [FLOOR + 0.18, FLOOR + 0.7],
            [0.1, 0.106],
        );
        panel(
            s,
            M(Mat::Glass),
            f,
            [u + way * 0.93 - 0.13, u + way * 0.93 + 0.13],
            [FLOOR + 0.7, 37.55],
            0.056,
        );
        let at = u + way * 1.52;
        slab(s, TRIM, f, [at - 0.17, at + 0.17], [FLOOR, 37.75], [0.0, 0.1]);
        slab(s, TRIM, f, [at - 0.23, at + 0.23], [37.75, 37.92], [0.0, 0.16]);
        slab(
            s,
            C(0x5d4a2a),
            f,
            [at - 0.06, at + 0.06],
            [FLOOR + 1.83, FLOOR + 2.15],
            [0.1, 0.22],
        );
    }
    panel(s, M(Mat::Glass), f, [u - 0.54, u + 0.54], [FLOOR + 2.45, 37.55], 0.056);
    // The frieze: small vents between pairs of brackets.
    for u in [1.7, 4.2, DOOR, 10.6, 13.1] {
        slab(s, SHADE, f, [u - 0.4, u + 0.4], [42.72, 43.04], [0.0, 0.03]);
        for i in 0..4 {
            slab(
                s,
                TRIM,
                f,
                [u - 0.36, u + 0.36],
                [42.755 + 0.07 * i as f32, 42.79 + 0.07 * i as f32],
                [0.03, 0.045],
            );
        }
    }
    brackets(s, f, &[0.12, 2.95, 5.75, 9.1, 11.9, 14.98]);
}

/// Pairs of brackets under the eaves.
fn brackets(s: &mut Scene, f: Face, places: &[f32]) {
    for &u in places {
        for at in [u - 0.13, u + 0.13] {
            slab(s, TRIM, f, [at - 0.055, at + 0.055], [42.95, 43.31], [0.0, 0.5]);
            slab(s, TRIM, f, [at - 0.055, at + 0.055], [42.55, 42.95], [0.0, 0.2]);
        }
    }
}

fn sides(s: &mut Scene) {
    let y = [FOOT, FLOOR - 0.15, 42.55];
    let (upper, lower) = ([39.7, 41.9], [FLOOR + 0.6, 37.5]);
    for (f, way) in [(SITE.left(MAIN[0]), -1.0), (SITE.right(MAIN[2]), 1.0)] {
        let across = |a: f32, b: f32| if way < 0.0 { [-b, -a] } else { [a, b] };
        siding(s, BOARDS, f, across(MAIN[1], MAIN[3]), y);
        for v in [3.4, 6.9, 9.6, 13.0] {
            window(s, &PAINT, f, [v * way, 0.47], upper, TALL);
            window(s, &PAINT, f, [v * way, 0.47], lower, TALL);
        }
        brackets(s, f, &[2.1 * way, 5.2 * way, 8.3 * way, 11.4 * way, 14.55 * way]);
    }
    let back = SITE.behind(MAIN[3]);
    siding(s, BOARDS, back, [-MAIN[2], -MAIN[0]], [39.7, 39.8, 42.55]);
    for u in [2.0, 5.4, 9.7, 13.1] {
        window(s, &PAINT, back, [-u, 0.45], [40.2, 41.9], PLAIN);
    }
    // The closed porch behind: a row of windows on its sides and its back.
    let y = [FOOT, 34.3, 38.95];
    let glass = [35.3, 37.4];
    siding(s, BOARDS, SITE.left(BACK[0]), [-BACK[3], -BACK[1]], y);
    siding(s, BOARDS, SITE.right(BACK[2]), [BACK[1], BACK[3]], y);
    siding(s, BOARDS, SITE.facing(BACK[1]), [BACK[0], MAIN[0]], y);
    siding(s, BOARDS, SITE.facing(BACK[1]), [MAIN[2], BACK[2]], y);
    for v in [16.6, 18.8] {
        window(s, &PAINT, SITE.left(BACK[0]), [-v, 0.45], glass, PLAIN);
        window(s, &PAINT, SITE.right(BACK[2]), [v, 0.45], glass, PLAIN);
    }
    let back = SITE.behind(BACK[3]);
    siding(s, BOARDS, back, [-WING[0], -BACK[0]], y);
    siding(s, BOARDS, back, [-BACK[2], -WING[2]], y);
    for u in [1.0, 2.7, 4.4, 6.1] {
        window(s, &PAINT, back, [-u, 0.55], glass, PLAIN);
    }
    door(s, back, -8.3, SITE.at(8.3, BACK[3] + 0.4), true);
    // The wing, its broader end, the passage and the garage.
    let low = |s: &mut Scene, f: Face, across: [f32; 2], top: f32| siding(s, BOARDS, f, across, [FOOT, 34.0, top]);
    low(s, SITE.left(WING[0]), [-BROAD[3], -WING[1]], 36.3);
    low(s, SITE.right(WING[2]), [WING[1], WING[3]], 37.0);
    low(s, SITE.facing(BROAD[1]), [WING[2], BROAD[2]], 36.25);
    low(s, SITE.right(BROAD[2]), [BROAD[1], BROAD[3]], 36.25);
    low(s, SITE.behind(BROAD[3]), [-BROAD[2], -LINK[2]], 36.25);
    low(s, SITE.behind(BROAD[3]), [-LINK[0], -BROAD[0]], 36.25);
    low(s, SITE.left(LINK[0]), [-LINK[3], -LINK[1]], 36.25);
    low(s, SITE.right(LINK[2]), [LINK[1], LINK[3]], 36.25);
    low(s, SITE.facing(GARAGE[1]), [GARAGE[0], LINK[0]], 36.75);
    low(s, SITE.facing(GARAGE[1]), [LINK[2], GARAGE[2]], 36.75);
    low(s, SITE.behind(GARAGE[3]), [-GARAGE[2], -GARAGE[0]], 36.75);
    low(s, SITE.left(GARAGE[0]), [-GARAGE[3], -GARAGE[1]], 36.75);
    low(s, SITE.right(GARAGE[2]), [GARAGE[1], GARAGE[3]], 36.75);
    let glass = [34.8, 36.0];
    for v in [22.0, 24.0] {
        window(s, &PAINT, SITE.left(WING[0]), [-v, 0.5], glass, PLAIN);
        window(s, &PAINT, SITE.right(WING[2]), [v, 0.5], glass, PLAIN);
    }
    door(s, SITE.left(WING[0]), -28.0, SITE.at(WING[0] - 0.4, 28.0), true);
    window(s, &PAINT, SITE.right(BROAD[2]), [29.0, 0.5], glass, PLAIN);
    window(s, &PAINT, SITE.behind(GARAGE[3]), [-12.3, 0.5], glass, PLAIN);
    window(s, &PAINT, SITE.facing(GARAGE[1]), [15.8, 0.4], glass, PLAIN);
    door(s, SITE.facing(GARAGE[1]), 9.2, SITE.at(9.2, GARAGE[1] - 0.4), false);
    // The garage opens to the court.
    let west = SITE.left(GARAGE[0]);
    for v in [38.1, 41.4] {
        let ground = map::ground(SITE.at(GARAGE[0] - 0.3, v));
        slab(
            s,
            TRIM,
            west,
            [-v - 1.38, -v + 1.38],
            [ground - 0.1, ground + 2.3],
            [0.0, 0.055],
        );
        for i in 0..4 {
            slab(
                s,
                SHADE,
                west,
                [-v - 1.26, -v + 1.26],
                [ground + 0.04 + 0.54 * i as f32, ground + 0.54 + 0.54 * i as f32],
                [0.055, 0.075],
            );
        }
    }
}

/// A door at the ground before it, with glass in it or not.
fn door(s: &mut Scene, f: Face, u: f32, before: Vec2, glass: bool) {
    let y = map::ground(before);
    slab(s, TRIM, f, [u - 0.55, u + 0.55], [y - 0.1, y + 2.16], [0.0, 0.055]);
    if glass {
        panel(s, M(Mat::Glass), f, [u - 0.36, u + 0.36], [y + 0.25, y + 1.95], 0.06);
    } else {
        leaf(s, f, [u, 0.44], [y, y + 2.05], [TRIM, SHADE]);
    }
}

fn porch(s: &mut Scene) {
    for at in COLUMNS {
        doric(s, &PAINT, &SITE, at, [FLOOR, BEAM], THICK);
        // The scrolls of the head, to the street and to the house.
        for f in [SITE.facing(at[1] - THICK * 1.05), SITE.behind(at[1] + THICK * 1.05)] {
            let u = if f.right.dot(SITE.facing(0.0).right) > 0.0 {
                at[0]
            } else {
                -at[0]
            };
            for way in [-1.0, 1.0] {
                disc(s, TRIM, f, [u + way * THICK * 1.12, BEAM - 0.17], 0.1, 0.03);
                disc(s, SHADE, f, [u + way * THICK * 1.12, BEAM - 0.17], 0.045, 0.036);
            }
        }
    }
    // The beam, which steps forward and up before the door.
    let (left, right) = (COLUMNS[0], COLUMNS[5]);
    let sides = |s: &mut Scene, ink: Ink, d: [f32; 2], y: [f32; 2]| {
        SITE.run(s, ink, &[[left[0], MAIN[1]], left, [4.98, left[1]]], d, y);
        SITE.run(s, ink, &[[9.87, left[1]], right, [right[0], MAIN[1]]], d, y);
    };
    sides(s, TRIM, [-0.2, 0.2], [BEAM, 38.62]);
    sides(s, TRIM, [-0.2, 0.26], [38.62, 38.7]);
    sides(s, TRIM, [0.0, 0.64], [38.7, 38.95]);
    let middle = [[5.2, left[1]], [5.2, -2.25], [9.65, -2.25], [9.65, left[1]]];
    SITE.run(s, TRIM, &middle, [-0.2, 0.2], [BEAM, 38.68]);
    SITE.run(s, TRIM, &middle, [-0.2, 0.26], [38.68, 38.76]);
    SITE.run(s, TRIM, &middle, [0.0, 0.62], [38.76, 39.06]);
    let f = SITE.facing(-2.45);
    slab(s, SHADE, f, [5.6, 9.25], [38.1, 38.55], [0.0, 0.006]);
    slab(s, TRIM, f, [5.64, 9.21], [38.14, 38.51], [0.006, 0.01]);
    s.letters(Mat::Charcoal, "953", f.p(DOOR, 38.32, 0.014), f.right, f.out, 0.02);
    SITE.level(
        s,
        TRIM,
        &[
            [left[0], left[1]],
            [right[0], right[1]],
            [right[0], MAIN[1]],
            [left[0], MAIN[1]],
        ],
        38.6,
        false,
    );
    SITE.level(
        s,
        TRIM,
        &[[5.2, -2.25], [9.65, -2.25], [9.65, left[1]], [5.2, left[1]]],
        38.6,
        false,
    );
    let [u0, v0, u1, v1] = PORCH_ROOF;
    SITE.slope(
        s,
        [FLAT, TRIM],
        &[[u0, 38.96, v0], [u1, 38.96, v0], [u1, 39.28, v1], [u0, 39.28, v1]],
    );
    SITE.slope(
        s,
        [FLAT, TRIM],
        &[
            [4.58, 39.07, -2.87],
            [10.27, 39.07, -2.87],
            [10.27, 39.3, v1],
            [4.58, 39.3, v1],
        ],
    );
    // The floor's white edge, and small openings in the brick under it.
    for (a, b, v) in [(PORCH[0], BEFORE[0], PORCH[1]), (BEFORE[2], PORCH[2], PORCH[1])] {
        slab(
            s,
            TRIM,
            SITE.facing(v),
            [a, b],
            [FLOOR - 0.2, FLOOR - 0.02],
            [0.0, 0.03],
        );
        let wall = SITE.facing(v + 0.07);
        for part in [0.3, 0.75] {
            let u = a + (b - a) * part;
            for i in 0..5 {
                let (row, step) = ((i % 2) as f32, i as f32 * 0.13);
                panel(
                    s,
                    C(0x1d1412),
                    wall,
                    [u + step - 0.3, u + step - 0.2],
                    [34.12 + row * 0.12, 34.2 + row * 0.12],
                    0.003,
                );
            }
        }
    }
    // The white lattice at the western end.
    let f = SITE.left(0.3);
    for i in 0..13 {
        let v = -1.35 + 0.265 * i as f32;
        slab(s, TRIM, f, [-v - 0.02, -v + 0.02], [FLOOR, 37.6], [-0.02, 0.02]);
    }
    for i in 0..11 {
        let y = FLOOR + 0.1 + 0.28 * i as f32;
        slab(s, TRIM, f, [-MAIN[1], 1.4], [y - 0.02, y + 0.02], [0.021, 0.035]);
    }
    // The lantern on its chain before the door.
    let p = SITE.at(DOOR, -0.6);
    drum(s, C(0x3a352c), [p.x, p.y], (37.6, 0.012), (38.6, 0.012), 6, 0.0);
    drum(s, C(0xe9dcb4), [p.x, p.y], (37.15, 0.11), (37.5, 0.14), 6, 0.0);
    drum(s, C(0x3a352c), [p.x, p.y], (37.5, 0.16), (37.62, 0.03), 6, 0.0);
}

fn roofs(s: &mut Scene) {
    let (rim, low) = (0.95, EAVES + 0.2);
    let [u0, v0, u1, v1] = MAIN;
    // The broad flat rim, its moulding, and the roof that rises inside it.
    SITE.level(
        s,
        FLAT,
        &[
            [u0 - rim, v0 - rim],
            [u1 + rim, v0 - rim],
            [u1 + rim, v1 + rim],
            [u0 - rim, v1 + rim],
        ],
        low,
        true,
    );
    SITE.level(
        s,
        TRIM,
        &[
            [u0 - rim, v0 - rim],
            [u1 + rim, v0 - rim],
            [u1 + rim, v1 + rim],
            [u0 - rim, v1 + rim],
        ],
        EAVES - 0.19,
        false,
    );
    let line = [[7.5, v0], [u1, v0], [u1, v1], [u0, v1], [u0, v0], [7.5, v0]];
    SITE.run(s, TRIM, &line, [rim - 0.12, rim], [EAVES - 0.19, low]);
    SITE.run(s, TRIM, &line, [rim, rim + 0.06], [EAVES + 0.08, low]);
    SITE.hip(
        s,
        ROOF,
        [u0 + 0.05, v0, u1 - 0.05, v1 - 0.2],
        [6.1, 8.25, 9.4, 8.35],
        [low + 0.01, 46.72],
    );
    for (u, v) in [(1.0, 5.2), (1.0, 11.0), (14.3, 5.2), (14.3, 11.0)] {
        SITE.chimney(s, BRICK, [u, v], [0.32, 0.52], [low, 47.5]);
        let f = SITE.facing(v - 0.52);
        for at in [u - 0.24, u + 0.24] {
            slab(s, BRICK, f, [at - 0.08, at + 0.08], [45.2, 46.9], [0.0, 0.05]);
        }
    }
    for (u, v) in [(7.5, 9.7), (8.05, 9.7)] {
        let p = SITE.at(u, v);
        drum(s, TRIM, [p.x, p.y], (45.8, 0.06), (46.5, 0.06), 8, 0.0);
    }
    // The pale roof of the closed porch behind.
    let paint = [FLAT, TRIM];
    SITE.slope(
        s,
        paint,
        &[
            [-0.85, 39.62, v1],
            [16.05, 39.62, v1],
            [16.05, 39.08, 20.75],
            [-0.85, 39.08, 20.75],
        ],
    );
    SITE.run(s, TRIM, &[[16.05, 20.75], [-0.85, 20.75]], [-0.4, 0.0], [38.93, 39.07]);
    // The dark roofs after it.
    let paint = [ROOF, TRIM, BOARDS[0]];
    SITE.gable(s, paint, [10.2, 20.41, 15.5, 27.35], true, [36.95, 38.65], 0.35);
    SITE.gable(s, paint, [10.2, 26.2, 16.5, 31.25], true, [36.2, 37.1], 0.35);
    SITE.gable(s, paint, [11.8, 30.6, 15.0, 37.4], true, [36.15, 36.98], 0.3);
    SITE.gable(s, paint, [7.6, 36.05, 17.1, 43.65], false, [36.7, 39.1], 0.35);
}

fn grounds(s: &mut Scene) {
    for [u, v] in pedestals() {
        let y = map::ground(SITE.at(u, v));
        SITE.cuboid(
            s,
            PEDESTAL,
            [u - 0.32, u + 0.32],
            [y - 1.2, 33.85],
            [v - 0.32, v + 0.32],
        );
        SITE.cuboid(s, PEDESTAL, [u - 0.37, u + 0.37], [33.85, 33.93], [v - 0.37, v + 0.37]);
        urn(s, C(0x8f8a80), SITE.p3(u, 33.93, v), 0.62);
    }
    // Pots on the blocks beside the upper steps.
    for u in [DOOR - 1.78, DOOR + 1.78] {
        let p = SITE.at(u, -3.05);
        lathe(
            s,
            C(0x5b3b30),
            [p.x, p.y],
            &[(FLOOR - 0.26, 0.15), (FLOOR + 0.06, 0.22), (FLOOR + 0.08, 0.0)],
            10,
            0.0,
        );
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, FLOOR + 0.42, p.y), Vec3::new(0.3, 0.48, 0.3));
    }
    // Clumps in the mulched bank, and shrubs along the brick.
    for i in 0..5 {
        shrub(
            s,
            SITE.at(1.5 + 0.92 * i as f32, -13.0 + 0.5 * (i % 2) as f32),
            0.3,
            Mat::FreshLeaf,
        );
        shrub(
            s,
            SITE.at(9.7 + 1.05 * i as f32, -13.0 + 0.5 * (i % 2) as f32),
            0.3,
            Mat::FreshLeaf,
        );
    }
    for u in [0.9, 1.9, 2.6, 3.4, 4.3, 10.4, 11.3, 13.0, 14.3] {
        shrub(s, SITE.at(u, -2.6), 0.33, Mat::DarkLeaf);
    }
    for (at, tall) in PALMS {
        fan_palm(s, SITE.at(at[0], at[1]), tall);
    }
    let [u0, v0, u1, v1] = POOL;
    let y = map::ground(SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0));
    for r in [
        [u0 - 0.3, v0 - 0.3, u1 + 0.3, v0],
        [u0 - 0.3, v1, u1 + 0.3, v1 + 0.3],
        [u0 - 0.3, v0, u0, v1],
        [u1, v0, u1 + 0.3, v1],
    ] {
        SITE.cuboid(s, C(0xd9d2c8), [r[0], r[2]], [y - 0.4, y + 0.16], [r[1], r[3]]);
    }
    SITE.level(
        s,
        C(0x4a9c98),
        &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
        y + 0.08,
        true,
    );
    fence(s, FENCE, 1.45, 0.14, C(0x8a7a66));
    fence(s, PICKETS, 0.85, 0.16, C(0x7a6248));
}

/// A fence of upright boards between two places, on rails and posts.
fn fence(s: &mut Scene, [a, b]: [[f32; 2]; 2], high: f32, every: f32, ink: Ink) {
    let (f, half) = SITE.between(a, b);
    let count = (half * 2.0 / every).round() as usize;
    for i in 0..count {
        let u = -half + (i as f32 + 0.5) * half * 2.0 / count as f32;
        let p = f.p(u, 0.0, 0.0);
        let y = map::ground(Vec2::new(p.x, p.z));
        slab(s, ink, f, [u - 0.045, u + 0.045], [y + 0.05, y + high], [0.02, 0.04]);
        if i % 14 == 0 {
            slab(
                s,
                ink,
                f,
                [u - 0.05, u + 0.05],
                [y - 0.4, y + high - 0.03],
                [-0.08, 0.019],
            );
        }
    }
    let pieces = (half * 2.0 / 2.0).ceil() as usize;
    for i in 0..pieces {
        let at = |i: usize| -half + half * 2.0 * i as f32 / pieces as f32;
        let ground = |u: f32| {
            let p = f.p(u, 0.0, 0.0);
            map::ground(Vec2::new(p.x, p.z))
        };
        for part in [0.22, 0.8] {
            bar(
                s,
                ink,
                f,
                [at(i), ground(at(i)) + high * part],
                [at(i + 1), ground(at(i + 1)) + high * part],
                0.07,
                [-0.01, 0.018],
            );
        }
    }
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [STAIR, -15.2],
        [-1.6, -14.9, 17.4, 24.0],
        &[
            ("the door", [DOOR, 1.2], FLOOR),
            ("the western end of the porch", [2.6, 0.4], FLOOR),
            ("the eastern end of the porch", [13.0, 0.4], FLOOR),
            ("the back door", [8.3, 21.0], map::ground(SITE.at(8.3, 21.0))),
        ],
    );
}
