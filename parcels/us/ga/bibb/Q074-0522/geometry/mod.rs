//! 962 High Street: a dark blue wooden house of about 1875 with white trim, a gable to the street and a porch over its whole
//! front that is round at its eastern end. Nothing shows its inside, so it stays shut.
//!
//! Places are along the axes of `SITE`: `u` to the right along the front as seen from High Street, which is to the west, and
//! `v` in from it. Heights are above the lab's floor, 103.0 m above sea level. Sources are in `docs/research/high-st-962.md`.

use std::sync::LazyLock;

use glam::IVec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C, M},
    *,
};
use crate::{
    city::{
        world::{
            house::{Paint, Sash, Site, balusters, flight, siding, window},
            kit::Model,
            parcel::*,
            yard,
        },
        *,
    },
    map,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0522"],
    address: "962 High St",
    evidence: &[
        Evidence {
            what: "Size, place and heights of the house, its roofs and porches, and the ground",
            known: Known::Measured,
            from: "Lidar survey of the winter of 2019-20, to about 0.4 m",
        },
        Evidence {
            what: "The whole front: colours, windows, gable, porch with its columns and rails, steps, lamp, walk",
            known: Known::Seen,
            from: "Google Street View, June 2023",
        },
        Evidence {
            what: "Pale chimneys, ribbed metal roof behind, machines at the east side, brick walk",
            known: Known::Seen,
            from: "County aerial photo of 2025",
        },
        Evidence {
            what: "Windows and doors of the sides and the back, and that the low part behind is closed",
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
    at: Vec2::new(-627.8, 544.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || {
        vec![
            (SITE.plan(GABLED), 42.5),
            (SITE.plan(LONG), 42.5),
            (SITE.plan(METAL), 40.45),
            (SITE.plan(LOW), 36.55),
            (SITE.plan(PORCH_ROOF), 36.6),
        ]
    },

    contents: draw,
    ground: |s, tile: IVec2| s.lay(tile, Mat::RedPaver, &SITE.outline(&WALK), 1),
};

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-622.83, 535.96, 170.2));

const TRIM: Ink = C(0xf1f0ec);
const SHADE: Ink = C(0xc9c9c6);
const ROOF: Ink = C(0x7c7c79);
const METALLIC: Ink = C(0xa9aba9);
const CHIMNEY: Ink = C(0xdcdad3);
const BOARDS: [Ink; 4] = [C(0x2f3b50), C(0x232d3f), TRIM, C(0x2a3447)];
const PAINT: Paint = Paint {
    trim: TRIM,
    shade: SHADE,
    shutter: SHADE,
};
const SIX: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: true,
};
const FOUR: Sash = Sash {
    panes: [2, 2],
    shutters: false,
    cornice: false,
};

/// The part with its gable to the street, and the longer part that crosses behind it to the west.
const GABLED: [f32; 4] = [-0.45, 2.4, 5.35, 15.5];
const LONG: [f32; 4] = [5.34, 4.4, 12.5, 10.85];
/// The part behind under a metal roof, and the low one after it.
const METAL: [f32; 4] = [5.34, 10.84, 11.7, 15.6];
const LOW: [f32; 4] = [5.34, 15.59, 11.2, 19.6];
/// The ground falls by more than two metres to the back.
const FOOT: f32 = 28.9;
const FLOOR: f32 = 32.8;
const EAVES: f32 = 40.35;
const BEAM: f32 = 35.8;
/// The straight part of the porch, its roof, and the circle of its eastern end: middle and radius of the roof's edge.
const PORCH: [f32; 4] = [-0.05, 0.3, 11.85, 2.41];
const PORCH_ROOF: [f32; 4] = [-0.35, 0.0, 12.1, 4.4];
const ROUND: ([f32; 2], f32) = ([2.4, 0.75], 2.85);
/// The columns: three on the round end, two beside the steps, and the corner.
const COLUMNS: [[f32; 2]; 6] = [
    [-0.02, 0.62],
    [0.95, -1.18],
    [2.95, -1.62],
    [4.95, 0.55],
    [7.35, 0.55],
    [11.6, 0.55],
];
const MIDDLE: f32 = 6.15;
const STEPS: [f32; 2] = [-0.85, 0.3];
const WALK: [[f32; 2]; 4] = [[5.35, -16.4], [7.05, -16.2], [7.0, -0.85], [5.3, -0.85]];
const LAMP: [f32; 2] = [7.3, -1.0];
/// The machines at the east side.
const COOLERS: [[f32; 2]; 2] = [[-1.35, 3.4], [-1.35, 5.1]];

/// The round end of the porch from east to west, `less` inside the edge of its roof, down to `v`.
fn round(less: f32, v: f32) -> Vec<[f32; 2]> {
    let ([u, middle], r) = (ROUND.0, ROUND.1 - less);
    let half = ((middle - v) / r).acos();
    (0..=14)
        .map(|i| -half + half * 2.0 * i as f32 / 14.0)
        .map(|a| [u + r * a.sin(), middle - r * a.cos()])
        .collect()
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for (part, top) in [
        (GABLED, EAVES - 0.05),
        (LONG, EAVES - 0.05),
        (METAL, 40.05),
        (LOW, 36.1),
    ] {
        let [u0, v0, u1, v1] = part;
        m.solid(
            Mat::RedBrick,
            SITE.plan([u0 + 0.03, v0 + 0.03, u1 - 0.03, v1 - 0.03]),
            FOOT,
            FLOOR - 0.25,
        );
        m.solid(Mat::Navy, SITE.plan(part), FLOOR - 0.25, top);
    }
    let [u0, v0, u1, v1] = PORCH;
    for (floor, under) in [
        (SITE.plan(PORCH), SITE.plan([u0 + 0.04, v0 + 0.04, u1 - 0.04, v1])),
        (
            SITE.plan([GABLED[2], v1, u1, LONG[1]]),
            SITE.plan([GABLED[2], v1, u1 - 0.04, LONG[1]]),
        ),
        (SITE.outline(&round(0.3, v0)), SITE.outline(&round(0.45, v0 + 0.15))),
    ] {
        m.floor(floor, FLOOR, 0.2, Mat::PaintGrey, Mat::Pine);
        m.solid(Mat::RedBrick, under, 31.0, FLOOR - 0.19);
    }
    let (foot, head) = (SITE.at(MIDDLE, STEPS[0]), SITE.at(MIDDLE, STEPS[1]));
    flight(&mut m, foot, head, 1.75, [map::ground(foot), FLOOR], Mat::PaintGrey);
    m
});

/// The white rails: round the eastern end, from the steps to the corner, and at the western end.
fn rails() -> Vec<Vec<[f32; 2]>> {
    let mut end: Vec<_> = vec![[-0.02, GABLED[1]], [-0.02, 0.75]];
    end.extend(round(0.43, 0.55).into_iter().skip(1));
    end.push([4.85, 0.55]);
    vec![end, vec![[7.45, 0.55], [11.6, 0.55], [11.6, LONG[1]]]]
}

fn draw(s: &mut Scene) {
    MODEL.draw(s);
    front(s);
    sides(s);
    porch(s);
    roofs(s);
    for [u, v] in COOLERS {
        let at = SITE.at(u, v);
        yard::cooler(s, at, map::ground(at), SITE.0.u);
    }
    // The lamp beside the steps.
    let p = SITE.at(LAMP[0], LAMP[1]);
    let y = map::ground(p);
    drum(s, C(0x18191b), [p.x, p.y], (y - 0.3, 0.035), (y + 1.7, 0.03), 8, 0.0);
    drum(s, C(0xe9dfc0), [p.x, p.y], (y + 1.7, 0.08), (y + 1.95, 0.11), 6, 0.0);
    drum(s, C(0x18191b), [p.x, p.y], (y + 1.95, 0.13), (y + 2.05, 0.02), 6, 0.0);
}

fn front(s: &mut Scene) {
    let y = [FLOOR - 0.24, FLOOR, EAVES - 0.3];
    let upper = [37.3, 39.5];
    // The gabled part: a pair of windows under a shaped white head, and three tall ones on the porch.
    let f = SITE.facing(GABLED[1]);
    siding(s, BOARDS, f, [GABLED[0], GABLED[2]], y);
    let u = 2.45;
    for way in [-1.0, 1.0] {
        window(s, &PAINT, f, [u + way * 0.42, 0.34], upper, FOUR);
    }
    slab(s, TRIM, f, [u - 0.92, u + 0.92], [39.5, 39.72], [0.0, 0.1]);
    prism(
        s,
        TRIM,
        f,
        &[
            [u - 0.98, 39.72],
            [u + 0.98, 39.72],
            [u + 0.55, 39.92],
            [u - 0.55, 39.92],
        ],
        [0.0, 0.13],
    );
    slab(s, TRIM, f, [u - 0.9, u + 0.9], [37.12, 37.24], [0.0, 0.1]);
    for way in [-1.0, 0.0, 1.0] {
        window(s, &PAINT, f, [u + way * 1.02, 0.4], [FLOOR + 0.3, FLOOR + 2.55], FOUR);
    }
    let side = SITE.right(GABLED[2]);
    siding(s, BOARDS, side, [GABLED[1], LONG[1]], y);
    window(s, &PAINT, side, [3.4, 0.4], upper, SIX);
    // The part behind it: three windows upstairs, a door, and two glazed doors.
    let f = SITE.facing(LONG[1]);
    siding(s, BOARDS, f, [LONG[0], LONG[2]], y);
    for u in [6.6, 8.75, 10.95] {
        window(s, &PAINT, f, [u, 0.44], upper, SIX);
    }
    let u = 6.6;
    slab(s, TRIM, f, [u - 0.6, u + 0.6], [FLOOR, FLOOR + 2.75], [0.0, 0.05]);
    slab(
        s,
        C(0x5a4030),
        f,
        [u - 0.44, u + 0.44],
        [FLOOR + 0.02, FLOOR + 2.1],
        [0.05, 0.09],
    );
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - 0.3, u + 0.3],
        [FLOOR + 0.95, FLOOR + 1.95],
        0.096,
    );
    panel(
        s,
        M(Mat::Glass),
        f,
        [u - 0.44, u + 0.44],
        [FLOOR + 2.2, FLOOR + 2.65],
        0.056,
    );
    for u in [8.75, 10.95] {
        slab(s, TRIM, f, [u - 0.72, u + 0.72], [FLOOR, FLOOR + 2.65], [0.0, 0.05]);
        for way in [-1.0, 1.0] {
            let middle = u + way * 0.31;
            panel(
                s,
                M(Mat::Glass),
                f,
                [middle - 0.26, middle + 0.26],
                [FLOOR + 0.2, FLOOR + 2.52],
                0.056,
            );
            slab(
                s,
                TRIM,
                f,
                [middle - 0.012, middle + 0.012],
                [FLOOR + 0.2, FLOOR + 2.52],
                [0.056, 0.066],
            );
            for i in 1..5 {
                let y = FLOOR + 0.2 + 2.32 * i as f32 / 5.0;
                slab(
                    s,
                    TRIM,
                    f,
                    [middle - 0.26, middle + 0.26],
                    [y - 0.012, y + 0.012],
                    [0.056, 0.066],
                );
            }
        }
    }
}

fn sides(s: &mut Scene) {
    let y = [FLOOR - 0.24, FLOOR, EAVES - 0.3];
    let (upper, lower) = ([37.4, 39.4], [FLOOR + 0.6, FLOOR + 2.6]);
    let east = SITE.left(GABLED[0]);
    siding(s, BOARDS, east, [-GABLED[3], -GABLED[1]], y);
    for v in [4.2, 7.4, 10.6, 13.8] {
        window(s, &PAINT, east, [-v, 0.42], upper, SIX);
        window(s, &PAINT, east, [-v, 0.42], lower, SIX);
    }
    let west = SITE.right(LONG[2]);
    siding(s, BOARDS, west, [LONG[1], LONG[3]], y);
    for v in [6.0, 9.2] {
        window(s, &PAINT, west, [v, 0.42], upper, SIX);
        window(s, &PAINT, west, [v, 0.42], lower, SIX);
    }
    let back = SITE.behind(GABLED[3]);
    siding(s, BOARDS, back, [-GABLED[2], -GABLED[0]], y);
    window(s, &PAINT, back, [-2.45, 0.42], upper, SIX);
    window(s, &PAINT, back, [-2.45, 0.42], lower, SIX);
    siding(s, BOARDS, SITE.behind(LONG[3]), [-LONG[2], -METAL[2]], y);
    let y = [FLOOR - 0.24, FLOOR, 40.0];
    let west = SITE.right(METAL[2]);
    siding(s, BOARDS, west, [METAL[1], METAL[3]], y);
    window(s, &PAINT, west, [13.2, 0.42], upper, SIX);
    window(s, &PAINT, west, [13.2, 0.42], lower, SIX);
    let back = SITE.behind(METAL[3]);
    siding(s, BOARDS, back, [-METAL[2], -METAL[0]], y);
    for u in [7.0, 9.9] {
        window(s, &PAINT, back, [-u, 0.42], [37.5, 39.3], SIX);
    }
    let y = [FLOOR - 0.24, FLOOR, 36.05];
    siding(s, BOARDS, SITE.right(LOW[2]), [LOW[1], LOW[3]], y);
    siding(s, BOARDS, SITE.left(LOW[0]), [-LOW[3], -GABLED[3]], y);
    let back = SITE.behind(LOW[3]);
    siding(s, BOARDS, back, [-LOW[2], -LOW[0]], y);
    for u in [6.6, 8.3, 10.0] {
        window(s, &PAINT, back, [-u, 0.6], [FLOOR + 0.7, FLOOR + 2.4], FOUR);
    }
    // A door to the space under the house, in the brick at the back.
    let ground = map::ground(SITE.at(8.3, LOW[3] + 0.4));
    let brick = SITE.behind(LOW[3] - 0.03);
    slab(
        s,
        TRIM,
        brick,
        [-8.85, -7.75],
        [ground - 0.1, ground + 2.12],
        [0.0, 0.05],
    );
    slab(
        s,
        SHADE,
        brick,
        [-8.72, -7.88],
        [ground + 0.03, ground + 2.02],
        [0.05, 0.08],
    );
}

fn porch(s: &mut Scene) {
    for [u, v] in COLUMNS {
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.17, u + 0.17],
            [FLOOR, FLOOR + 0.86],
            [v - 0.17, v + 0.17],
        );
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.2, u + 0.2],
            [FLOOR + 0.86, FLOOR + 0.94],
            [v - 0.2, v + 0.2],
        );
        let p = SITE.at(u, v);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (FLOOR + 0.94, 0.15),
                (FLOOR + 1.0, 0.15),
                (FLOOR + 1.04, 0.115),
                (BEAM - 0.2, 0.1),
                (BEAM - 0.18, 0.13),
                (BEAM - 0.1, 0.15),
            ],
            12,
            0.0,
        );
        SITE.cuboid(s, TRIM, [u - 0.18, u + 0.18], [BEAM - 0.1, BEAM], [v - 0.18, v + 0.18]);
    }
    for line in rails() {
        balusters(s, TRIM, &SITE, &line, FLOOR);
    }
    // The rails of the steps.
    let ground = map::ground(SITE.at(MIDDLE, STEPS[0]));
    for u in [MIDDLE - 0.85, MIDDLE + 0.85] {
        let f = SITE.right(u);
        for up in [0.12, 0.8] {
            bar(
                s,
                TRIM,
                f,
                [STEPS[0], ground + 0.12 + up],
                [STEPS[1] + 0.1, FLOOR + up],
                0.08,
                [-0.035, 0.035],
            );
        }
        for i in 0..7 {
            let part = (i as f32 + 0.5) / 7.0;
            let (v, y) = (
                STEPS[0] + (STEPS[1] + 0.1 - STEPS[0]) * part,
                ground + 0.12 + (FLOOR - ground - 0.12) * part,
            );
            slab(s, TRIM, f, [v - 0.018, v + 0.018], [y + 0.1, y + 0.8], [-0.018, 0.018]);
        }
        SITE.cuboid(
            s,
            TRIM,
            [u - 0.06, u + 0.06],
            [ground - 0.1, ground + 1.05],
            [STEPS[0] - 0.06, STEPS[0] + 0.06],
        );
    }
    // The beam and the edge of the roof follow the front.
    let line = |less: f32, v: f32, ends: [f32; 2]| {
        let mut all = vec![[ends[0], GABLED[1]]];
        all.extend(round(less, v));
        all.extend([[ends[1], v], [ends[1], LONG[1]]]);
        all
    };
    let along = line(0.5, 0.55, [0.06, 11.6]);
    SITE.run(s, TRIM, &along, [-0.13, 0.13], [BEAM, 36.12]);
    let edge = line(0.0, 0.0, [-0.35, 12.1]);
    SITE.run(s, TRIM, &edge, [-0.42, 0.0], [36.12, 36.24]);
    SITE.run(s, TRIM, &edge, [-0.42, 0.05], [36.24, 36.31]);
    let f = SITE.facing(0.42);
    s.letters(Mat::Charcoal, "962", f.p(MIDDLE, 35.96, 0.012), f.right, f.out, 0.016);
    // Ceiling and roof.
    let paint = [ROOF, TRIM];
    let rounded = round(0.0, 0.0);
    SITE.level(s, TRIM, &round(0.4, 0.5), 36.1, false);
    SITE.level(
        s,
        TRIM,
        &[[0.0, 0.5], [11.7, 0.5], [11.7, GABLED[1]], [0.0, GABLED[1]]],
        36.1,
        false,
    );
    SITE.level(
        s,
        TRIM,
        &[
            [GABLED[2], GABLED[1]],
            [11.7, GABLED[1]],
            [11.7, LONG[1]],
            [GABLED[2], LONG[1]],
        ],
        36.1,
        false,
    );
    for w in rounded.windows(2) {
        SITE.slope(
            s,
            paint,
            &[
                [w[0][0], 36.32, w[0][1]],
                [w[1][0], 36.32, w[1][1]],
                [w[1][0], 36.42, 0.0],
                [w[0][0], 36.42, 0.0],
            ],
        );
    }
    SITE.slope(
        s,
        paint,
        &[
            [-0.35, 36.4, 0.0],
            [GABLED[2], 36.4, 0.0],
            [GABLED[2], 36.55, GABLED[1]],
            [-0.35, 36.55, GABLED[1]],
        ],
    );
    SITE.slope(
        s,
        paint,
        &[
            [GABLED[2], 36.33, 0.0],
            [12.1, 36.33, 0.0],
            [12.1, 36.6, LONG[1]],
            [GABLED[2], 36.6, LONG[1]],
        ],
    );
}

fn roofs(s: &mut Scene) {
    let paint = [ROOF, TRIM, BOARDS[0]];
    let low = EAVES + 0.02;
    let tip = 42.46;
    SITE.gable(s, paint, [-0.95, 1.9, 5.85, 16.0], true, [low, tip], 0.5);
    SITE.gable(s, paint, [2.5, 3.9, 13.0, 11.35], false, [low + 0.01, tip - 0.02], 0.5);
    // The gable to the street: white boards along its edges, short returns, and a white diamond.
    let f = SITE.facing(GABLED[1]);
    let middle = 2.45;
    for way in [-1.0, 1.0] {
        bar(
            s,
            TRIM,
            f,
            [middle + way * 3.3, low - 0.02],
            [middle, tip - 0.14],
            0.24,
            [0.42, 0.49],
        );
        bar(
            s,
            TRIM,
            f,
            [middle + way * 2.85, low - 0.06],
            [middle, tip - 0.36],
            0.22,
            [0.0, 0.04],
        );
        slab(
            s,
            TRIM,
            f,
            [(middle + way * 2.95) - 0.45, (middle + way * 2.95) + 0.45],
            [EAVES - 0.32, EAVES],
            [0.0, 0.46],
        );
    }
    prism(
        s,
        TRIM,
        f,
        &[
            [middle - 0.42, 41.1],
            [middle, 40.76],
            [middle + 0.42, 41.1],
            [middle, 41.44],
        ],
        [0.0, 0.05],
    );
    prism(
        s,
        SHADE,
        f,
        &[
            [middle - 0.24, 41.1],
            [middle, 40.91],
            [middle + 0.24, 41.1],
            [middle, 41.29],
        ],
        [0.05, 0.06],
    );
    // The frieze with small brackets, and the mouldings of the eaves.
    for (f, across) in [
        (SITE.facing(LONG[1]), [GABLED[2], LONG[2]]),
        (SITE.right(GABLED[2]), [GABLED[1], LONG[1]]),
        (SITE.right(LONG[2]), [LONG[1], LONG[3]]),
        (SITE.left(GABLED[0]), [-GABLED[3], -GABLED[1]]),
    ] {
        slab(s, TRIM, f, across, [EAVES - 0.34, EAVES - 0.02], [0.0, 0.05]);
        let count = ((across[1] - across[0]) / 0.85) as usize;
        for i in 0..count {
            let u = across[0] + (across[1] - across[0]) * (i as f32 + 0.5) / count as f32;
            slab(
                s,
                TRIM,
                f,
                [u - 0.05, u + 0.05],
                [EAVES - 0.26, EAVES - 0.021],
                [0.05, 0.3],
            );
        }
    }
    SITE.level(
        s,
        TRIM,
        &[[GABLED[2], 3.9], [13.0, 3.9], [13.0, LONG[1]], [GABLED[2], LONG[1]]],
        EAVES,
        false,
    );
    SITE.level(
        s,
        TRIM,
        &[[-0.95, 1.9], [GABLED[0], 1.9], [GABLED[0], 16.0], [-0.95, 16.0]],
        EAVES,
        false,
    );
    SITE.level(
        s,
        TRIM,
        &[[GABLED[2], 1.9], [5.85, 1.9], [5.85, 3.9], [GABLED[2], 3.9]],
        EAVES,
        false,
    );
    SITE.run(s, TRIM, &[[5.85, 3.9], [13.0, 3.9]], [-0.1, 0.02], [EAVES - 0.1, low]);
    SITE.run(
        s,
        TRIM,
        &[[-0.95, 16.0], [-0.95, 1.9]],
        [-0.1, 0.02],
        [EAVES - 0.1, low],
    );
    for (u, v, foot) in [(0.35, 5.3, 41.0), (9.5, 10.2, 40.6)] {
        SITE.cuboid(s, CHIMNEY, [u - 0.42, u + 0.42], [foot, 42.9], [v - 0.42, v + 0.42]);
        SITE.cuboid(s, CHIMNEY, [u - 0.5, u + 0.5], [42.9, 43.05], [v - 0.5, v + 0.5]);
    }
    // The ribbed metal roof, and the low one after it.
    let slope = |v: f32| 40.42 - (v - LONG[3]) * 0.045;
    let (v0, v1) = (LONG[3], 16.0);
    SITE.slope(
        s,
        [METALLIC, TRIM],
        &[
            [5.3, slope(v0), v0],
            [12.05, slope(v0), v0],
            [12.05, slope(v1), v1],
            [5.3, slope(v1), v1],
        ],
    );
    for i in 0..18 {
        let u = 5.9 + 0.36 * i as f32;
        if u < 12.0 {
            let f = SITE.right(u);
            bar(
                s,
                METALLIC,
                f,
                [11.4, slope(11.4) + 0.02],
                [v1, slope(v1) + 0.02],
                0.04,
                [-0.02, 0.02],
            );
        }
    }
    let (v0, v1) = (LOW[1], 20.0);
    SITE.slope(
        s,
        [ROOF, TRIM],
        &[[5.0, 36.5, v0], [11.6, 36.5, v0], [11.6, 36.14, v1], [5.0, 36.14, v1]],
    );
}

#[test]
fn a_visitor_can_climb_to_the_door_and_walk_round_the_house() {
    crate::city::world::house::check_shut(
        draw,
        &SITE,
        [MIDDLE, -14.0],
        [-2.3, -13.6, 13.6, 21.6],
        &[
            ("the door", [6.6, 3.7], FLOOR),
            ("the round end of the porch", [2.4, 0.4], FLOOR),
            ("the western end of the porch", [10.9, 1.6], FLOOR),
            ("the back", [8.3, 20.4], map::ground(SITE.at(8.3, 20.4))),
        ],
    );
}
