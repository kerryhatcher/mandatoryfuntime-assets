//! The brick, the windows, the roofs, the tower and the porch.

use super::*;

const GLASS: Ink = C(0x9b9a86);
const LEADS: Ink = C(0x6d6c5e);
const BOARDS: Ink = C(0x8d979c);
/// The stone over the windows of the basement.
const STONE: Ink = C(0xcabfa6);
/// The places of the windows along the eastern side of the sanctuary, which are not known.
pub const BAYS: [f32; 5] = [5.0, 8.9, 12.8, 16.7, 20.6];
/// Those along the western side, half their width, and from the sill to the point.
pub const WEST: [f32; 5] = [3.0, 6.7, 10.9, 15.1, 19.7];
pub const WEST_HALF: f32 = 0.55;
pub const WEST_TALL: [f32; 2] = [28.16, 31.4];
/// The windows of the basement on that side: the place, half the width, the sill and the top.
const WEST_LOW: [(f32, f32, [f32; 2]); 4] = [
    (6.6, 0.45, [25.5, 26.4]),
    (10.75, 0.45, [25.05, 26.4]),
    (14.75, 0.32, [24.3, 26.0]),
    (19.8, 0.45, [23.9, 26.5]),
];
/// The two windows behind the pulpit, on each side of the middle.
pub const BESIDE: f32 = 2.5;
/// From the sill to the point of the windows of the sanctuary.
pub const TALL: [f32; 2] = [28.5, 32.1];
/// The two pairs of piers: from and to along the front.
const PIERS: [[f32; 2]; 4] = [[-0.92, -0.3], [-0.1, 0.52], [4.68, 5.3], [5.5, 6.12]];
const BEAM: [f32; 2] = [30.35, 30.95];
/// The course of pale brick along the west, from its foot to its top.
const BELT: [f32; 2] = [26.85, 27.13];
/// The top of the bricks under the piers.
const BASE: f32 = FLOOR + 0.75;

pub fn build(m: &mut Model) {
    let brick = Mat::RedBrick;
    let half = THICK / 2.0;
    let mut wall = |a: [f32; 2], b: [f32; 2], high: f32, openings: &[[f32; 4]]| {
        m.wall(
            brick,
            SITE.at(a[0], a[1]),
            SITE.at(b[0], b[1]),
            THICK,
            FOOT,
            high,
            openings,
        )
    };
    let top = EAVES - 0.05;
    let door = MIDDLE - TOWER[2];
    wall(
        [TOWER[2], V0 + half],
        [U1 - THICK, V0 + half],
        top,
        &[[door - DOORWAY[0], door + DOORWAY[0], FLOOR - 0.06, FLOOR + DOORWAY[1]]],
    );
    wall([U0 + THICK, V1 - half], [U1 - THICK, V1 - half], top, &[]);
    wall([U1 - half, V0], [U1 - half, V1], top, &[]);
    wall([U0 + half, TOWER[3]], [U0 + half, V1], top, &[]);
    // The tower.
    let [u0, v0, u1, v1] = TOWER;
    wall([u0, v0 + half], [u1, v0 + half], TOWER_TOP, &[]);
    wall([u0 + half, v0 + THICK], [u0 + half, v1], TOWER_TOP, &[]);
    wall([u0 + THICK, v1 - half], [u1 - THICK, v1 - half], TOWER_TOP, &[]);
    let from = TOWER_DOOR - v0 - THICK;
    wall(
        [u1 - half, v0 + THICK],
        [u1 - half, v1],
        TOWER_TOP,
        &[[from - 0.5, from + 0.5, FLOOR - 0.06, FLOOR + 2.12]],
    );
    // The porch.
    m.floor(
        SITE.plan([PORCH[0], PORCH[1], PORCH[2], V0 + 0.02]),
        FLOOR,
        0.9,
        Mat::Concrete,
        Mat::Concrete,
    );
    for base in BASES {
        m.solid(brick, SITE.plan(base), 25.5, BASE - 0.08);
        let [a, b, c, d] = base;
        m.show(
            Mat::Concrete,
            SITE.plan([a - 0.04, b - 0.04, c + 0.04, d + 0.02]),
            BASE - 0.08,
            BASE,
        );
    }
    let (foot, head) = (SITE.at(MIDDLE + 0.05, -3.95), SITE.at(MIDDLE + 0.05, PORCH[1]));
    let rise = [map::ground(foot), FLOOR];
    steps(m, foot, head, 3.9, rise, Mat::Concrete);
    for side in [-1.85, 1.85] {
        let aside = SITE.0.u * side;
        handrail(m, foot + aside, head + aside, rise, Mat::Metal);
    }
}

/// The outline of a pointed opening, from its sill up.
pub fn pointed(u: f32, half: f32, [sill, top]: [f32; 2]) -> Vec<[f32; 2]> {
    let mut line = head(u, half, top, half * 1.75);
    line.extend([[u + half, sill], [u - half, sill]]);
    line
}

/// The line of its pointed head. `rise` is from where the sides end to the point.
pub fn head(u: f32, half: f32, top: f32, rise: f32) -> Vec<[f32; 2]> {
    arch(u, half, top - rise, rise, 8)
}

/// A pointed window as seen from the street: pale glass in a cream frame, under a hood of brick.
fn lancet(s: &mut Scene, f: Face, u: f32, half: f32, [sill, top]: [f32; 2]) {
    let rise = half * 1.75;
    let spring = top - rise;
    poly(s, GLASS, f, &pointed(u, half, [sill, top]), 0.015);
    band(
        s,
        CREAM,
        f,
        &head(u, half - 0.08, top - 0.1, rise - 0.1),
        &head(u, half, top, rise),
        [0.0, 0.06],
    );
    for side in [-1.0, 1.0] {
        let at = u + side * (half - 0.04);
        slab(s, CREAM, f, [at - 0.04, at + 0.04], [sill, spring], [0.0, 0.06]);
    }
    slab(
        s,
        CREAM,
        f,
        [u - half + 0.08, u + half - 0.08],
        [spring - 0.03, spring + 0.03],
        [0.0, 0.05],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.08, u + half + 0.08],
        [sill - 0.12, sill],
        [0.0, 0.08],
    );
    slab(s, LEADS, f, [u - 0.015, u + 0.015], [sill, top - 0.2], [0.015, 0.035]);
    if half > 0.4 {
        ring(s, LEADS, f, [u, sill + 0.75], 0.17, 0.2, [0.015, 0.032]);
    }
    band(
        s,
        BRICK_RED,
        f,
        &head(u, half + 0.05, top + 0.06, rise + 0.06),
        &head(u, half + 0.22, top + 0.32, rise + 0.32),
        [0.0, 0.07],
    );
}

/// The raised bricks of a corner, long and short by turns. `way` is where the wall goes on from there.
fn corner(s: &mut Scene, f: Face, u: f32, way: f32, [low, high]: [f32; 2]) {
    let every = 0.3;
    for i in 0..((high - low) / every) as usize {
        let long = if i % 2 == 0 { 0.5 } else { 0.32 };
        let y = low + i as f32 * every;
        let (a, b) = (u - way * 0.035, u + way * long);
        slab(s, TAN, f, [a.min(b), a.max(b)], [y, y + 0.17], [0.0, 0.035]);
    }
}

pub fn draw(s: &mut Scene) {
    front(s);
    sides(s);
    tower(s);
    porch(s);
    basement(s);
    let ends = [U0 - 0.35, V0 - 0.35, U1 + 0.35, V1 + 0.35];
    SITE.gable(s, [SHINGLE, CREAM, BRICK_RED], ends, true, [EAVES, RIDGE], 0.35);
    // A red patch lies flat in the eastern slope of the roof.
    let on = |u: f32| RIDGE + 0.05 - (u - MIDDLE) * (RIDGE - EAVES) / (U1 + 0.35 - MIDDLE);
    SITE.slope(
        s,
        [C(0x7a4334), C(0x7a4334)],
        &[
            [4.75, on(4.75), 4.65],
            [5.7, on(5.7), 4.65],
            [5.7, on(5.7), 5.6],
            [4.75, on(4.75), 5.6],
        ],
    );
    SITE.chimney(s, BRICK_RED, [3.7, V1 + 0.31], [0.36, 0.3], [FOOT, RIDGE + 1.0]);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(V0);
    lancet(s, f, 7.6, 0.5, [28.0, 31.3]);
    corner(s, f, U1, -1.0, [26.6, 32.8]);
    corner(s, SITE.right(U1), V0, 1.0, [26.6, 32.8]);
    // The round window, of nine panes.
    let (at, r) = ([MIDDLE, 34.2], 0.62);
    disc(s, M(Mat::Glass), f, at, r, 0.02);
    ring(s, CREAM, f, at, r, r + 0.1, [0.0, 0.08]);
    ring(s, TAN, f, at, r + 0.1, r + 0.26, [0.0, 0.05]);
    let long = (r * r - 0.21 * 0.21).sqrt();
    for by in [-0.21, 0.21] {
        slab(
            s,
            CREAM,
            f,
            [at[0] + by - 0.018, at[0] + by + 0.018],
            [at[1] - long, at[1] + long],
            [0.02, 0.045],
        );
        slab(
            s,
            CREAM,
            f,
            [at[0] - long, at[0] + long],
            [at[1] + by - 0.018, at[1] + by + 0.018],
            [0.02, 0.043],
        );
    }
    // The wide cornice up the gable, and its short returns.
    let slope = (RIDGE - EAVES) / (MIDDLE - U0 + 0.35);
    let under = |u: f32| RIDGE - 0.24 - (u - MIDDLE).abs() * slope;
    for (a, b) in [(TOWER[2], MIDDLE), (MIDDLE, U1 + 0.33)] {
        bar(s, CREAM, f, [a, under(a)], [b, under(b)], 0.3, [0.0, 0.33]);
        bar(
            s,
            CREAM,
            f,
            [a, under(a) - 0.22],
            [b, under(b) - 0.22],
            0.16,
            [0.0, 0.16],
        );
    }
    SITE.cuboid(
        s,
        CREAM,
        [U1 - 0.75, U1 + 0.33],
        [EAVES - 0.5, EAVES - 0.22],
        [V0 - 0.33, V0 + 0.3],
    );
}

fn sides(s: &mut Scene) {
    for v in BAYS {
        lancet(s, SITE.right(U1), v, 0.6, TALL);
    }
    let west = SITE.left(U0);
    for v in WEST {
        lancet(s, west, -v, WEST_HALF, WEST_TALL);
    }
    // The course of pale brick over the basement, and the pipe from the gutter in the corner by the tower.
    slab(s, TAN, west, [-V1, -TOWER[3]], BELT, [0.0, 0.05]);
    slab(
        s,
        C(0x35322e),
        west,
        [-TOWER[3] - 0.17, -TOWER[3] - 0.06],
        [24.6, EAVES - 0.2],
        [0.02, 0.13],
    );
    let back = SITE.behind(V1);
    for side in [-BESIDE, BESIDE] {
        lancet(s, back, -MIDDLE + side, 0.72, TALL);
    }
    // The boards under the eaves.
    SITE.cuboid(
        s,
        CREAM,
        [U1, U1 + 0.3],
        [EAVES - 0.22, EAVES - 0.06],
        [V0 + 0.3, V1 + 0.3],
    );
    SITE.cuboid(
        s,
        CREAM,
        [U0 - 0.3, U0],
        [EAVES - 0.22, EAVES - 0.06],
        [TOWER[3], V1 + 0.3],
    );
}

/// Low windows and a door where the ground falls away. Those in the west are from the photo, the others are made up.
fn basement(s: &mut Scene) {
    let low = |s: &mut Scene, f: Face, u: f32| {
        slab(s, CREAM, f, [u - 0.5, u + 0.5], [25.0, 26.4], [0.0, 0.05]);
        panel(s, M(Mat::Glass), f, [u - 0.42, u + 0.42], [25.08, 26.32], 0.056);
        slab(s, CREAM, f, [u - 0.42, u + 0.42], [25.67, 25.73], [0.05, 0.07]);
        slab(s, CREAM, f, [u - 0.56, u + 0.56], [24.9, 25.0], [0.0, 0.08]);
    };
    for v in [12.8, 16.7, 20.6] {
        low(s, SITE.right(U1), v);
    }
    // Barred windows under heavy stones.
    let west = SITE.left(U0);
    for (v, half, [sill, top]) in WEST_LOW {
        panel(s, M(Mat::Glass), west, [-v - half, -v + half], [sill, top], 0.01);
        for side in [-1.0, 1.0] {
            let at = -v + side * (half - 0.035);
            slab(s, CREAM, west, [at - 0.035, at + 0.035], [sill, top], [0.0, 0.04]);
        }
        slab(
            s,
            STONE,
            west,
            [-v - half - 0.18, -v + half + 0.18],
            [top, top + 0.25],
            [0.0, 0.06],
        );
        slab(
            s,
            STONE,
            west,
            [-v - half - 0.08, -v + half + 0.08],
            [sill - 0.12, sill],
            [0.0, 0.08],
        );
        let bars = (half * 2.0 / 0.14) as usize;
        for i in 1..bars {
            let at = -v - half + half * 2.0 * i as f32 / bars as f32;
            slab(
                s,
                C(0x25231f),
                west,
                [at - 0.009, at + 0.009],
                [sill, top],
                [0.045, 0.063],
            );
        }
    }
    let back = SITE.behind(V1);
    for u in [-7.0, -0.5, 2.4] {
        low(s, back, u);
    }
    let ground = map::ground(SITE.at(5.6, V1 + 0.4));
    slab(
        s,
        CREAM,
        back,
        [-6.15, -5.05],
        [ground - 0.2, ground + 2.2],
        [0.0, 0.05],
    );
    slab(
        s,
        C(0x4a3024),
        back,
        [-6.05, -5.15],
        [ground - 0.2, ground + 2.1],
        [0.05, 0.07],
    );
}

fn tower(s: &mut Scene) {
    let [u0, v0, u1, v1] = TOWER;
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    let (front, west, east) = (SITE.facing(v0), SITE.left(u0), SITE.right(u1));
    let (low, high) = ([28.05, 30.95], [33.1, 35.45]);
    for (f, middle) in [(front, -2.22), (west, 0.42)] {
        for side in [-0.7, 0.7] {
            lancet(s, f, middle + side, 0.45, low);
        }
    }
    slab(s, TAN, west, [-v1, -v0], BELT, [0.0, 0.05]);
    for (f, middle) in [(front, -2.28), (west, 0.33)] {
        for side in [-0.9, 0.0, 0.9] {
            lancet(s, f, middle + side, 0.32, high);
        }
        slab(s, TAN, f, [middle - 1.6, middle + 1.6], [32.78, 32.96], [0.0, 0.07]);
    }
    // On this side, the roof of the church hides all but the one near the street.
    lancet(s, east, v0 + 1.2, 0.32, high);
    for (f, u, way, from) in [
        (front, u0, 1.0, 26.4),
        (front, u1, -1.0, 32.6),
        (west, -v0, -1.0, 26.4),
        (west, -v1, 1.0, 26.4),
        (east, v0, 1.0, 32.6),
        (SITE.behind(v1), -u0, -1.0, 34.2),
    ] {
        corner(s, f, u, way, [from, TOWER_TOP - 0.1]);
    }
    let around = |s: &mut Scene, paint: Ink, half: f32, y: [f32; 2]| {
        SITE.cuboid(s, paint, [u - half, u + half], y, [v - half, v + half])
    };
    around(s, CREAM, 2.5, [TOWER_TOP, TOWER_TOP + 0.22]);
    around(s, CREAM, 2.66, [TOWER_TOP + 0.22, TOWER_TOP + 0.45]);
    let square = |half: f32| [u - half, v - half, u + half, v + half];
    // Two roofs, with a cream band between them.
    SITE.hip(s, SLATES, square(2.72), square(0.95), [TOWER_TOP + 0.45, 40.8]);
    around(s, CREAM, 0.86, [40.8, 41.35]);
    around(s, CREAM, 1.08, [41.35, 41.5]);
    SITE.hip(s, SLATES, square(1.14), square(0.05), [41.5, 43.1]);
    let p = SITE.at(u, v);
    lathe(
        s,
        M(Mat::Metal),
        [p.x, p.y],
        &[
            (43.05, 0.1),
            (43.2, 0.17),
            (43.35, 0.05),
            (43.75, 0.04),
            (43.85, 0.12),
            (43.95, 0.03),
            (44.3, 0.01),
        ],
        8,
        0.0,
    );
}

fn porch(s: &mut Scene) {
    let (front, wall) = (PORCH[1] - 0.35, V0);
    let (a, b) = (-1.3, PORCH[2] + 0.35);
    let brow = 32.45;
    // The roof leans on the wall behind, and slopes at both its ends.
    let paint = [SHINGLE, CREAM];
    SITE.slope(
        s,
        paint,
        &[
            [a, BEAM[1], front],
            [b, BEAM[1], front],
            [b - 1.3, brow, wall],
            [a + 1.3, brow, wall],
        ],
    );
    SITE.slope(
        s,
        paint,
        &[[b, BEAM[1], front], [b, BEAM[1], wall], [b - 1.3, brow, wall]],
    );
    SITE.slope(
        s,
        paint,
        &[[a, BEAM[1], front], [a, BEAM[1], TOWER[1]], [a + 1.3, brow, wall]],
    );
    SITE.cuboid(s, CREAM, [-1.0, 6.2], BEAM, [-3.18, -2.55]);
    SITE.cuboid(s, CREAM, [5.6, 6.2], BEAM, [-2.55, wall]);
    SITE.cuboid(s, CREAM, [-1.15, 6.35], [BEAM[1] - 0.14, BEAM[1] - 0.01], [-3.32, -2.6]);
    SITE.level(
        s,
        PLASTER,
        &[[0.2, -2.55], [5.6, -2.55], [5.6, wall], [0.2, wall]],
        BEAM[0] + 0.06,
        false,
    );
    // The small gable in its middle.
    let (half, rise) = (2.35, 1.2);
    let f = SITE.facing(front - 0.02);
    let (foot, top) = (BEAM[1] + 0.02, BEAM[1] + rise);
    poly(
        s,
        BOARDS,
        f,
        &[[MIDDLE - half, foot], [MIDDLE + half, foot], [MIDDLE, top]],
        0.0,
    );
    for i in 1..22 {
        let u = (i as f32 - 11.0) * 0.2;
        let high = foot + (top - foot) * (1.0 - u.abs() / half) - 0.12;
        if high > foot + 0.05 {
            slab(
                s,
                C(0x737d83),
                f,
                [MIDDLE + u - 0.012, MIDDLE + u + 0.012],
                [foot, high],
                [0.0, 0.008],
            );
        }
    }
    slab(
        s,
        CREAM,
        f,
        [MIDDLE - half - 0.1, MIDDLE + half + 0.1],
        [foot - 0.04, foot + 0.1],
        [0.0, 0.12],
    );
    let back = wall - 0.55;
    for side in [-1.0, 1.0] {
        let end = MIDDLE + side * (half + 0.15);
        bar(s, CREAM, f, [end, foot + 0.08], [MIDDLE, top + 0.08], 0.2, [0.0, 0.17]);
        SITE.slope(
            s,
            paint,
            &[
                [end, foot + 0.16, front - 0.2],
                [MIDDLE, top + 0.2, front - 0.2],
                [MIDDLE, top + 0.2, back],
                [end, foot + 0.16, front + 0.4],
            ],
        );
    }
    let sign = SITE.facing(-3.18);
    s.letters(
        Mat::Charcoal,
        "939",
        sign.p(MIDDLE, BEAM[0] + 0.36, 0.006),
        sign.right,
        sign.out,
        0.024,
    );
    // The piers, with a sunk joint between their courses.
    for [a, b] in PIERS {
        SITE.cuboid(s, C(0x8d6a52), [a + 0.03, b - 0.03], [BASE, BEAM[0]], [-2.99, -2.51]);
        let courses = 10;
        let every = (BEAM[0] - BASE) / courses as f32;
        for i in 0..courses {
            let y = BASE + i as f32 * every;
            SITE.cuboid(s, TAN, [a, b], [y, y + every - 0.045], [-3.02, -2.48]);
        }
    }
    // The pointed light over the doors, with the frame round both.
    let f = SITE.facing(V0);
    let (low, half) = (FLOOR + DOORWAY[1], DOORWAY[0]);
    let top = low + 1.2;
    let rise = 1.15;
    poly(s, C(0x3b4238), f, &pointed(MIDDLE, half, [low + 0.02, top]), 0.015);
    band(
        s,
        CREAM,
        f,
        &head(MIDDLE, half, top, rise),
        &head(MIDDLE, half + 0.12, top + 0.15, rise + 0.15),
        [0.0, 0.08],
    );
    slab(
        s,
        CREAM,
        f,
        [MIDDLE - half, MIDDLE + half],
        [low - 0.02, low + 0.1],
        [0.0, 0.08],
    );
    for side in [-1.0, 1.0] {
        let at = MIDDLE + side * (half + 0.06);
        slab(s, CREAM, f, [at - 0.06, at + 0.06], [FLOOR, low + 0.05], [0.0, 0.08]);
    }
    for (i, word) in ["WASHINGTON", "AVENUE", "PRESBYTERIAN"].into_iter().enumerate() {
        s.letters(
            Mat::Gold,
            word,
            f.p(MIDDLE, low + 0.62 - i as f32 * 0.17, 0.02),
            f.right,
            f.out,
            0.0135,
        );
    }
    slab(
        s,
        C(0x25231f),
        f,
        [MIDDLE + 1.75, MIDDLE + 2.2],
        [FLOOR + 1.45, FLOOR + 1.75],
        [0.0, 0.03],
    );
}
