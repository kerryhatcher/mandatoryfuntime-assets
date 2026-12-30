//! The two long sides, the gables with their small corner turrets, the roof, and the low wing behind.

use super::*;

pub const WING_DOOR: f32 = 21.9;
pub const WING_SILL: f32 = 3.4;
/// The brick sides of the steps to that door: how far out they start and end, and their height.
const CHEEKS: [[f32; 3]; 4] = [
    [1.75, 1.42, 2.95],
    [1.42, 1.13, 3.15],
    [1.13, 0.85, 3.35],
    [0.85, 0.0, 3.46],
];
const SASH: Sash = Sash {
    panes: [2, 2],
    shutters: false,
    cornice: false,
};
/// Where the openings of each side stand, from the front.
const PLACES: [f32; 5] = [2.0, 5.2, 8.2, 11.2, 14.4];

fn cheeks() -> impl Iterator<Item = ([f32; 4], f32)> {
    [WING_DOOR - 0.76, WING_DOOR + 0.76]
        .into_iter()
        .flat_map(|v| CHEEKS.map(|[a, b, top]| ([WING[0] - a, v - 0.07, WING[0] - b, v + 0.07], top)))
}

pub fn draw(s: &mut Scene) {
    for (f, way) in [(SITE.right(HOUSE[2]), 1.0), (SITE.left(HOUSE[0]), -1.0)] {
        // The tower takes the first place on the left.
        let from = if way > 0.0 { HOUSE[1] } else { TOWER[3] };
        let line = if way > 0.0 {
            [from, HOUSE[3]]
        } else {
            [-HOUSE[3], -from]
        };
        slab(s, BRICK, f, line, [FOOT, 3.65], [0.0, 0.07]);
        corbels(s, f, line, BAND);
        corbels(s, f, line, [11.75, EAVES - 0.05]);
        for (i, v) in PLACES.into_iter().enumerate().skip(if way > 0.0 { 0 } else { 1 }) {
            let u = v * way;
            blind_arch(s, f, [u, 0.74], [BAND[1], 10.5]);
            round_window(s, f.moved(0.0, 0.0, 0.022), [u, 0.42], [8.4, 10.35], 2);
            if way > 0.0 && (i == 0 || i == 2) {
                side_door(s, f, u);
            } else {
                window(s, &PAINT, f, [u, 0.46], [4.1, 6.45], SASH);
            }
            hood(s, f, u);
        }
        for v in [0.9, 12.9].into_iter().skip(if way > 0.0 { 0 } else { 1 }) {
            slab(
                s,
                C(0x6d6a63),
                f,
                [v * way - 0.05, v * way + 0.05],
                [3.0, 12.25],
                [0.14, 0.24],
            );
        }
    }
    let rear = SITE.behind(HOUSE[3]);
    gable(s, rear, [-HOUSE[2], -HOUSE[0]], -1.0);
    for (u, half, spring) in [(0.0, 1.1, 10.5), (-2.75, 0.62, 10.4), (2.75, 0.62, 10.4)] {
        blind_arch(s, rear, [u - 0.05, half], [8.2, spring]);
    }
    slab(s, BRICK, rear, [-0.35, 0.35], [14.2, 14.55], [-0.35, 0.0]);
    roof(s);
    wing(s);
}

fn side_door(s: &mut Scene, f: Face, u: f32) {
    slab(s, WHITE, f, [u - 0.55, u + 0.55], [3.2, 6.5], [0.0, 0.05]);
    leaf(s, f.moved(0.0, 0.0, 0.05), [u, 0.44], [3.25, 5.75], [DOOR, C(0x18231d)]);
    panel(s, M(Mat::Glass), f, [u - 0.44, u + 0.44], [5.85, 6.4], 0.056);
}

/// Bricks that stand out over an opening and turn down at its ends.
fn hood(s: &mut Scene, f: Face, u: f32) {
    slab(s, BRICK, f, [u - 0.78, u + 0.78], [6.52, 6.82], [0.0, 0.07]);
    for x in [u - 0.7, u + 0.7] {
        slab(s, BRICK, f, [x - 0.08, x + 0.08], [6.2, 6.52], [0.0, 0.07]);
    }
}

/// The top of an end wall over the line `[a, b]` of its face, which is stepped with corbels, and turrets on its free
/// corners. `way` is 1 where the face has the same direction as the front.
pub fn gable(s: &mut Scene, f: Face, [a, b]: [f32; 2], way: f32) {
    let (ridge, peak, low) = (RIDGE[0] * way, 14.2, 12.75);
    let ends = [-HOUSE[0], HOUSE[2]].map(|w| w + if way > 0.0 { 0.0 } else { 0.05 });
    let line = |u: f32| peak - (peak - low) * (u - ridge).abs() / if u < ridge { ends[0] } else { ends[1] };
    let shape = [
        [a, EAVES - 0.02],
        [a, line(a)],
        [ridge, peak],
        [b, line(b)],
        [b, EAVES - 0.02],
    ];
    let shape: Vec<_> = shape.into_iter().collect();
    prism(s, BRICK, f, &shape, [-0.35, 0.02]);
    let back = Face {
        right: -f.right,
        out: -f.out,
        ..f
    };
    poly(
        s,
        BRICK,
        back,
        &shape.iter().map(|&[u, y]| [-u, y]).collect::<Vec<_>>(),
        0.35,
    );
    for (p, q) in [([a, line(a)], [ridge, peak]), ([ridge, peak], [b, line(b)])] {
        bar(
            s,
            BRICK,
            f,
            [p[0], p[1] - 0.09],
            [q[0], q[1] - 0.09],
            0.18,
            [0.02, 0.16],
        );
        bar(
            s,
            BRICK,
            f,
            [p[0], p[1] - 0.29],
            [q[0], q[1] - 0.29],
            0.16,
            [0.02, 0.09],
        );
    }
    let count = ((b - a) / 0.42) as usize;
    for i in 0..count {
        let u = a + (i as f32 + 0.5) * (b - a) / count as f32;
        slab(
            s,
            BRICK,
            f,
            [u - 0.09, u + 0.09],
            [line(u) - 0.72, line(u) - 0.36],
            [0.0, 0.085],
        );
    }
    let corners: &[f32] = if way > 0.0 { &[HOUSE[2]] } else { &[HOUSE[0], HOUSE[2]] };
    for &u in corners {
        let v = if way > 0.0 { HOUSE[1] } else { HOUSE[3] };
        turret(s, [u - u.signum() * 0.4, v + way * 0.4]);
    }
}

/// A square turret that hangs on a corner, wider step by step.
fn turret(s: &mut Scene, [u, v]: [f32; 2]) {
    for (half, y) in [
        (0.46, [10.9, 11.15]),
        (0.52, [11.15, 11.4]),
        (0.6, [11.4, 11.65]),
        (0.56, [11.65, 12.85]),
        (0.63, [12.85, 13.0]),
        (0.7, [13.0, 13.25]),
    ] {
        SITE.cuboid(s, BRICK, [u - half, u + half], y, [v - half, v + half]);
    }
    for f in [
        SITE.facing(v - 0.56),
        SITE.behind(v + 0.56),
        SITE.left(u - 0.56),
        SITE.right(u + 0.56),
    ] {
        let along = (SITE.p3(u, 0.0, v) - f.p(0.0, 0.0, 0.0)).dot(f.right);
        disc(s, RECESS, f, [along, 12.3], 0.17, 0.02);
    }
}

fn roof(s: &mut Scene) {
    let shingles = C(0x565a57);
    let (near, far) = (HOUSE[1] + 0.34, HOUSE[3] - 0.34);
    let [ru, ry] = RIDGE;
    for u in [HOUSE[0] - 0.28, HOUSE[2] + 0.28] {
        SITE.slope(
            s,
            [shingles, WHITE],
            &[[u, EAVES, near], [u, EAVES, far], [ru, ry, far], [ru, ry, near]],
        );
        let (from, edge) = if u < 0.0 {
            (TOWER[3] + 0.1, [u, u + 0.1])
        } else {
            (near + 0.6, [u - 0.1, u])
        };
        SITE.cuboid(s, C(0x4a4d4a), edge, [EAVES - 0.13, EAVES - 0.012], [from, far - 0.6]);
    }
}

/// The wing of about 1905. Its side walls go down towards the back in steps, and solar panels stand on its roof.
fn wing(s: &mut Scene) {
    let [u0, v0, u1, v1] = WING;
    let light = C(0xd8d2c4);
    for (i, top) in [8.1, 7.75, 7.45].into_iter().enumerate() {
        let (a, b) = (v0 + i as f32 * 1.7, v0 + (i + 1) as f32 * 1.7);
        for u in [[u0, u0 + 0.3], [u1 - 0.3, u1]] {
            SITE.cuboid(s, BRICK, u, [6.99, top - 0.06], [a, b]);
            SITE.cuboid(s, light, [u[0] - 0.03, u[1] + 0.03], [top - 0.06, top], [a, b]);
        }
    }
    let rest = v0 + 5.1;
    for r in [
        [u0, rest, u0 + 0.3, v1],
        [u1 - 0.3, rest, u1, v1],
        [u0 + 0.3, v1 - 0.3, u1 - 0.3, v1],
    ] {
        SITE.cuboid(s, BRICK, [r[0], r[2]], [6.99, 7.2], [r[1], r[3]]);
        SITE.cuboid(s, light, [r[0] - 0.02, r[2] + 0.02], [7.2, 7.26], [r[1], r[3] + 0.02]);
    }
    SITE.level(
        s,
        C(0xe2ded2),
        &[
            [u0 + 0.3, v0],
            [u1 - 0.3, v0],
            [u1 - 0.3, v1 - 0.3],
            [u0 + 0.3, v1 - 0.3],
        ],
        7.015,
        true,
    );
    for (i, j) in (0..3)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .filter(|&(i, j)| j > 0 || i == 2)
    {
        let (u, v) = (-2.6 + i as f32 * 1.95, 18.9 + j as f32 * 1.65);
        let foot = |v: f32| 7.15 + (v - 18.0) * 0.02;
        SITE.slope(
            s,
            [C(0x27313f), C(0x8b8f92)],
            &[
                [u - 0.85, foot(v) + 0.3, v - 0.6],
                [u + 0.85, foot(v) + 0.3, v - 0.6],
                [u + 0.85, foot(v), v + 0.6],
                [u - 0.85, foot(v), v + 0.6],
            ],
        );
    }
    let back = SITE.behind(v1);
    for u in [-1.6, 1.0] {
        window(s, &PAINT, back, [u, 0.42], [4.3, 6.0], SASH);
        slab(s, BRICK, back, [u - 0.6, u + 0.6], [6.05, 6.25], [0.0, 0.03]);
    }
    for ([a, b, c, d], top) in cheeks() {
        SITE.cuboid(s, BRICK, [a, c], [FOOT, top], [b, d]);
    }
    let left = SITE.left(u0);
    slab(
        s,
        WHITE,
        left,
        [-WING_DOOR - 0.52, -WING_DOOR + 0.52],
        [WING_SILL, 6.2],
        [0.0, 0.04],
    );
    leaf(
        s,
        left.moved(0.0, 0.0, 0.04),
        [-WING_DOOR, 0.43],
        [WING_SILL, 5.55],
        [DOOR, C(0x18231d)],
    );
    panel(
        s,
        M(Mat::Glass),
        left,
        [-WING_DOOR - 0.43, -WING_DOOR + 0.43],
        [5.65, 6.1],
        0.046,
    );
}
