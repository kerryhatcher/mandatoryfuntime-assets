//! 650 Poplar Street Lane: old brick workshops on the lane behind Poplar Street, one with a stepped gable and one painted
//! pink, with a round chimney of brick that can be seen from far away.
//!
//! Its own axes have `u` to the east along the lane, from the western corner, and `v` in from the lane to the north. Heights
//! are above the lab's floor, 103.0 m above sea level. It is closed. Sources are in `docs/research/poplar-street-ln-650.md`.

use std::sync::LazyLock;

use glam::Vec2;

use super::st_joseph_church::shapes::{
    Ink::{self, C},
    *,
};
use crate::city::{
    world::{facade::*, house::Site, kit::Model, outdoors, parcel::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    numbers: &["Q074-0723"],
    address: "650 Poplar Street Ln",
    evidence: &[
        Evidence {
            what: "Outline, the roofs with their skylights, and the place, height and width of the chimney",
            known: Known::Measured,
            from: "Lidar survey GA_Central_5_2018 and the county aerial photo of 2025, to about 0.3 m",
        },
        Evidence {
            what: "Front on the lane: gable in steps, barred recess under its canopy, pink wall with its door and sign, arch filled with brown brick, landings with rails",
            known: Known::Seen,
            from: "Bibb County tax assessor's photo, 2 October 2024, with sizes scaled from the lidar heights",
        },
        Evidence {
            what: "The other sides, which no photo shows. The inside is left out: no photo was found",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-50.0, 407.0),
    open_ground: false,

    cellars: Vec::new,
    doors: Vec::new,

    tops: || vec![(SITE.plan([0.0, 0.0, WIDE, REAR]), 10.2)],

    contents: |s| {
        MODEL.draw(s);
        draw(s);
    },
    ground: |_, _| {},
};

const WIDE: f32 = 26.2;
const REAR: f32 = 21.9;
const FOOT: f32 = 0.8;
/// The recess with its bars, between the workshop with the gable and the pink one.
const GATE: [f32; 2] = [12.6, 16.0];
/// Where the pink paint ends.
const PINK: f32 = 21.9;
const TOP: f32 = 8.05;
const STACK: [f32; 2] = [21.9, 13.7];
/// The landings along the wall, before the bars and before the pink wall's door, and their floors.
const HIGH: ([f32; 2], f32) = ([8.6, 14.3], 2.9);
const LOW: ([f32; 2], f32) = ([18.9, 21.7], 2.2);
const EDGE: f32 = -1.25;

static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-59.9, 417.9, 0.0));

fn rails() -> Vec<([[f32; 2]; 2], [f32; 2])> {
    let (([a, b], y), ([c, d], z)) = (HIGH, LOW);
    vec![
        ([[a, EDGE], [b, EDGE]], [1.0, y + 0.95]),
        ([[a, EDGE], [a, 0.0]], [1.0, y + 0.95]),
        ([[c, EDGE], [d, EDGE]], [1.0, z + 0.95]),
        ([[d, EDGE], [d, 0.0]], [1.0, z + 0.95]),
        ([[c - 2.0, EDGE], [c, EDGE]], [1.0, z + 0.75]),
        // The open side of the steps.
        ([[b, EDGE], [b + 1.7, EDGE]], [1.0, y + 0.95]),
    ]
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let (([a, b], y), ([c, d], z)) = (HIGH, LOW);
    let mat = Mat::Concrete;
    m.floor(SITE.plan([a, EDGE, b, 0.0]), y, 2.0, mat, mat);
    m.floor(SITE.plan([c, EDGE, d, 0.0]), z, 1.4, mat, mat);
    outdoors::steps(
        &mut m,
        SITE.at(b + 1.7, EDGE / 2.0),
        SITE.at(b - 0.01, EDGE / 2.0),
        -EDGE,
        [1.9, y],
        mat,
    );
    let (foot, head) = (SITE.at(c - 2.0, EDGE / 2.0), SITE.at(c + 0.01, EDGE / 2.0));
    m.ramp(foot, head, -EDGE, 1.82, z, 0.5, mat, mat);
    m
});

const PAINT: Ink = C(0xc98a9c);
const PAINT_LOW: Ink = C(0xb87a8c);
const RED: Ink = C(0x9a5a44);
const WHITE: Ink = C(0xc4b8ac);
const BROWN: Ink = C(0x7a5a48);
const JOINT: Ink = C(0x8f8175);
const IRON: Ink = C(0x26272a);
const PANE: Ink = C(0x6f7f88);

/// Old white paint that is half gone: patches of brick, and the joints.
fn worn(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], clear: impl Fn(f32, f32) -> bool) {
    let mut i = 0u32;
    let mut y = low + 0.1;
    while y < high - 0.1 {
        let mut u = a + 0.1;
        while u < b - 0.55 {
            i = i.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let chance = (i >> 16) % 7;
            let wide = 0.22 + 0.11 * ((i >> 20) % 3) as f32;
            if chance < 2 && [u, u + wide].iter().all(|&u| clear(u, y - 0.04) && clear(u, y + 0.04)) {
                panel(
                    s,
                    if chance == 0 { RED } else { JOINT },
                    f,
                    [u, u + wide],
                    [y - 0.035, y + 0.035],
                    0.004,
                );
            }
            u += 0.46;
        }
        y += 0.16;
    }
}

fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    gable(s, f);
    recess(s, f);
    pink(s, f);
    arch_wall(s, f);
    rest(s);
    for ([a, b], [_, top]) in rails() {
        balusters(s, a, b, top);
    }
}

fn balusters(s: &mut Scene, a: [f32; 2], b: [f32; 2], top: f32) {
    // The rail of the ramp slopes with it.
    let ramp = (a[0] - (LOW.0[0] - 2.0)).abs() < 0.01;
    let steps = (a[0] - HIGH.0[1]).abs() < 0.01;
    let height = |t: f32| {
        if steps {
            HIGH.1 + (1.9 - HIGH.1) * t
        } else if ramp {
            1.82 + (LOW.1 - 1.82) * t
        } else {
            top - 0.95
        }
    };
    let long = Vec2::from(a).distance(Vec2::from(b));
    let count = (long / 0.13).round().max(1.0) as usize;
    let at = |t: f32| (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
    for i in 0..=count {
        let t = i as f32 / count as f32;
        let ((u, v), y) = (at(t), height(t));
        let half = if i % 12 == 0 || i == count { 0.022 } else { 0.008 };
        SITE.cuboid(
            s,
            IRON,
            [u - half, u + half],
            [y - if half > 0.01 { 0.3 } else { -0.1 }, y + 0.92],
            [v - half, v + half],
        );
        if i < count {
            let next = (i + 1) as f32 / count as f32;
            let (u1, v1) = at(next);
            for h in [0.1, 0.92] {
                SITE.cuboid(
                    s,
                    IRON,
                    [u.min(u1) - 0.015, u.max(u1) + 0.015],
                    [y + h - 0.018, y + h + 0.018],
                    [v.min(v1) - 0.015, v.max(v1) + 0.015],
                );
            }
        }
    }
}

/// The workshop at the west: its gable goes up in steps.
fn gable(s: &mut Scene, f: Face) {
    let wide = GATE[0];
    let middle = wide / 2.0;
    let gaps = [
        Gap::new(1.6, 0.42, [3.2, 4.7], 0.0),
        Gap::new(4.3, 0.5, [5.7, 7.5], 0.0),
        Gap::new(7.6, 0.62, [3.2, 5.1], 0.0),
    ];
    brickwork(s, WHITE, f, [0.0, wide], [FOOT, 7.7], 0.35, &gaps);
    let clear = |u: f32, y: f32| {
        gaps.iter()
            .all(|g| (u - g.u).abs() > g.half + 0.12 || y < g.foot - 0.12 || y > g.top() + 0.12)
            && !((4.7..6.7).contains(&u) && (3.7..5.0).contains(&y))
    };
    worn(s, f, [0.0, wide], [1.9, 7.7], clear);
    for i in 0..6 {
        let (low, high) = (7.7 + 0.4 * i as f32, 8.1 + 0.4 * i as f32);
        let half = middle - 0.35 - 0.85 * i as f32;
        let half = if i == 0 { middle } else { half };
        slab(s, WHITE, f, [middle - half, middle + half], [low, high], [-0.35, 0.0]);
        worn(s, f, [middle - half, middle + half], [low, high], |_, _| true);
        // White caps on each step.
        for way in [-1.0, 1.0] {
            let (p, q) = (middle + way * half, middle + way * (half - 0.9));
            SITE.cuboid(
                s,
                C(0xdad5cc),
                [p.min(q) - 0.03, p.max(q) + 0.03],
                [high, high + 0.06],
                [-0.03, 0.38],
            );
        }
        slab(
            s,
            WHITE,
            SITE.behind(0.35),
            [-middle - half, -middle + half],
            [low, high],
            [-0.01, 0.0],
        );
    }
    for (k, g) in gaps.iter().enumerate() {
        glazed(
            s,
            f,
            g,
            0.16,
            Sash {
                frame: if k == 1 { IRON } else { WHITE },
                glass: if k == 1 { PANE } else { C(0xb9bdbd) },
                panes: [3, 5],
                blind: None,
            },
        );
        sill(s, WHITE, f, g);
    }
    // Slots for air in the wall.
    for i in 0..6 {
        slab(
            s,
            IRON,
            f,
            [4.95 + 0.27 * i as f32, 5.05 + 0.27 * i as f32],
            [3.9, 4.8],
            [0.0, 0.008],
        );
    }
    slab(s, IRON, f, [3.05, 3.2], [6.5, 6.65], [0.0, 0.2]);
}

/// Bars from side to side, with a gate in them, under a canopy that hangs on rods.
fn recess(s: &mut Scene, f: Face) {
    let [a, b] = GATE;
    slab(s, C(0x2c2a28), f, [a, b], [FOOT, 6.4], [-0.6, -0.4]);
    for (own, span) in [(SITE.right(a), [0.0, 0.4]), (SITE.left(b), [-0.4, 0.0])] {
        slab(
            s,
            if span[0] < 0.0 { PAINT } else { WHITE },
            own,
            span,
            [FOOT, 6.4],
            [-0.1, 0.0],
        );
    }
    let floor = HIGH.1;
    let count = 26;
    for i in 0..=count {
        let u = a + 0.02 + (b - a - 0.04) * i as f32 / count as f32;
        let half = if i % 13 == 0 { 0.035 } else { 0.012 };
        slab(s, IRON, f, [u - half, u + half], [floor, 5.75], [-0.1, -0.07 + half]);
    }
    for y in [floor + 0.1, floor + 1.1, floor + 2.1, 5.7] {
        slab(s, IRON, f, [a, b], [y - 0.025, y + 0.025], [-0.1, -0.06]);
    }
    slab(
        s,
        C(0x8f959a),
        f,
        [a + 1.55, a + 1.65],
        [floor + 1.0, floor + 1.2],
        [-0.06, -0.01],
    );
    slab(s, WHITE, f, [a, b], [5.75, 6.6], [-0.35, 0.0]);
    SITE.slope(
        s,
        [C(0xa4aaa6), C(0x8b908c)],
        &[
            [a - 1.5, 6.05, 0.0],
            [b, 6.05, 0.0],
            [b, 5.85, -1.15],
            [a - 1.5, 5.85, -1.15],
        ],
    );
    slab(
        s,
        C(0x7d837f),
        SITE.facing(-1.15),
        [a - 1.5, b],
        [5.72, 5.86],
        [-0.03, 0.0],
    );
    for u in [a + 0.1, b - 0.1] {
        bar(s, IRON, SITE.right(u), [0.0, 6.55], [-1.1, 5.9], 0.03, [-0.015, 0.015]);
    }
}

fn pink(s: &mut Scene, f: Face) {
    let (a, b) = (GATE[1], PINK);
    let window = Gap::new(17.4, 0.26, [3.1, 4.05], 0.1);
    let door = Gap::new(20.45, 1.0, [LOW.1, 4.55], 0.0);
    brickwork(s, PAINT, f, [a, b], [FOOT, TOP], 0.35, &[window, door]);
    for i in 0..42 {
        let y = 1.95 + 0.145 * i as f32;
        let edge = |u: [f32; 2], s: &mut Scene| panel(s, PAINT_LOW, f, u, [y - 0.006, y + 0.006], 0.004);
        let near = |g: &Gap| y > g.foot - 0.1 && y < g.top() + 0.1;
        edge(
            [
                a,
                if near(&window) {
                    window.u - window.half - 0.05
                } else {
                    18.4
                },
            ],
            s,
        );
        if near(&window) {
            edge([window.u + window.half + 0.05, 18.4], s);
        }
        edge([18.8, if near(&door) { door.u - door.half } else { b }], s);
        if near(&door) {
            edge([door.u + door.half, b], s);
        }
    }
    for u in [a + 0.2, 18.6] {
        slab(s, PAINT, f, [u - 0.2, u + 0.2], [FOOT, 7.05], [0.0, 0.1]);
    }
    for (y, out) in [([7.05, 7.2], 0.12), ([7.2, 7.3], 0.17), ([TOP - 0.12, TOP], 0.08)] {
        slab(s, PAINT, f, [a, b], y, [0.0, out]);
    }
    // The window with its slats.
    glazed(
        s,
        f,
        &window,
        0.2,
        Sash {
            frame: IRON,
            glass: C(0x30363a),
            panes: [1, 1],
            blind: None,
        },
    );
    for i in 0..8 {
        let y = window.foot + 0.06 + 0.12 * i as f32;
        slab(
            s,
            C(0x4d5357),
            f,
            [window.u - window.half, window.u + window.half],
            [y, y + 0.05],
            [-0.19, -0.12],
        );
    }
    sill(s, PAINT, f, &window);
    // The door behind bars.
    let (l, r) = (door.u - door.half, door.u + door.half);
    slab(s, BROWN, f, [l, r], [door.foot, door.spring], [-0.35, -0.25]);
    slab(
        s,
        IRON,
        f,
        [door.u - 0.5, door.u + 0.5],
        [door.foot, door.foot + 2.2],
        [-0.25, -0.2],
    );
    slab(
        s,
        C(0x59656c),
        f,
        [door.u - 0.38, door.u + 0.38],
        [door.foot + 0.25, door.foot + 2.05],
        [-0.25, -0.19],
    );

    s.letters(
        Mat::Trim,
        "SBC",
        f.p(door.u, door.foot + 1.55, -0.185),
        f.right,
        f.out,
        0.026,
    );
    for i in 0..=18 {
        let u = l + 0.02 + (r - l - 0.04) * i as f32 / 18.0;
        slab(
            s,
            IRON,
            f,
            [u - 0.008, u + 0.008],
            [door.foot, door.spring],
            [-0.05, -0.03],
        );
    }
    for y in [door.foot + 0.05, door.foot + 1.1, door.spring - 0.03] {
        slab(s, IRON, f, [l, r], [y - 0.02, y + 0.02], [-0.055, -0.025]);
    }
    // The sign hangs from an arm.
    let u = 19.25;
    slab(s, IRON, f, [u - 0.02, u + 0.02], [5.85, 5.9], [0.0, 1.05]);
    for own in [SITE.right(u + 0.025), SITE.left(u - 0.025)] {
        let middle = if own.out == f.right { -0.55 } else { 0.55 };
        slab(
            s,
            C(0x15161a),
            own,
            [middle - 0.45, middle + 0.45],
            [5.2, 5.75],
            [-0.025, 0.0],
        );

        s.letters(
            Mat::Trim,
            "SYCAMORE BELL",
            own.p(middle, 5.55, 0.006),
            own.right,
            own.out,
            0.0105,
        );
        s.letters(
            Mat::Trim,
            "CAPITAL",
            own.p(middle, 5.32, 0.006),
            own.right,
            own.out,
            0.018,
        );
    }
    for d in [0.2, 0.9] {
        slab(s, IRON, f, [u - 0.008, u + 0.008], [5.75, 5.86], [d - 0.008, d + 0.008]);
    }
}

/// White brick with a wide arch, which is filled with brown brick around a black door.
fn arch_wall(s: &mut Scene, f: Face) {
    let g = Gap::new(24.0, 1.55, [1.75, 4.3], 0.65);
    brickwork(s, WHITE, f, [PINK, WIDE], [FOOT, TOP - 0.25], 0.35, &[g]);
    worn(s, f, [PINK, WIDE], [1.8, TOP - 0.25], |u, y| {
        (u - g.u).abs() > g.half + 0.35 || y > g.top() + 0.4
    });
    hood(s, C(0xb39f92), f, &g, 0.32, 0.0, 0.02);
    slab(
        s,
        BROWN,
        f,
        [g.u - g.half, g.u + g.half],
        [FOOT, g.top()],
        [-0.35, -0.12],
    );
    for i in 0..21 {
        let y = 1.8 + 0.12 * i as f32;
        panel(
            s,
            JOINT,
            f,
            [g.u - g.half, g.u + g.half],
            [y - 0.006, y + 0.006],
            -0.116,
        );
    }
    slab(s, C(0x1d1f24), f, [24.3, 25.35], [1.95, 4.05], [-0.12, -0.06]);
    slab(s, C(0xc9cbc9), f, [24.4, 24.48], [2.9, 3.0], [-0.06, 0.0]);
    for i in 0..3 {
        let p = SITE.at(24.4 + 0.42 * i as f32, 0.12);
        lathe(
            s,
            C(0x3a2c26),
            [p.x, p.y],
            &[(TOP - 0.55, 0.09), (TOP - 0.45, 0.09)],
            8,
            0.0,
        );
    }
    SITE.cuboid(s, WHITE, [PINK, WIDE], [TOP - 0.25, TOP - 0.15], [-0.03, 0.34]);
}

fn rest(s: &mut Scene) {
    let (edge, ridge) = (7.55, 9.25);
    let wide = GATE[0];
    // The other walls.
    slab(s, WHITE, SITE.left(0.0), [-REAR, 0.0], [FOOT, 7.7], [-0.35, 0.0]);
    slab(s, RED, SITE.right(wide), [0.35, REAR], [7.0, 8.0], [-0.35, 0.0]);
    let back = SITE.behind(REAR);
    slab(s, RED, back, [-WIDE, -wide], [FOOT, 8.25], [-0.35, 0.0]);
    slab(s, RED, back, [-wide, 0.0], [FOOT, 7.7], [-0.35, 0.0]);
    prism(
        s,
        RED,
        back,
        &[[-wide, 7.7], [0.0, 7.7], [-wide / 2.0, 9.6]],
        [-0.35, 0.0],
    );
    slab(s, RED, SITE.right(WIDE), [0.35, REAR], [FOOT, TOP - 0.2], [-0.35, 0.0]);
    // The roof with a ridge, a lantern on it and a skylight.
    let pale = [C(0xd6d4cc), C(0xb0aea6)];
    for u in [0.3, wide - 0.3] {
        SITE.slope(
            s,
            pale,
            &[
                [u, edge, 0.35],
                [wide / 2.0, ridge, 0.35],
                [wide / 2.0, ridge, REAR - 0.35],
                [u, edge, REAR - 0.35],
            ],
        );
    }
    SITE.cuboid(s, pale[0], [4.6, 8.0], [8.6, 10.0], [10.0, 13.0]);
    SITE.cuboid(s, C(0x565d60), [4.6, 8.0], [8.6, 9.5], [4.6, 7.2]);
    // The flat roofs behind the recess and the pink wall.
    SITE.level(
        s,
        pale[0],
        &[[wide, 0.35], [GATE[1], 0.35], [GATE[1], 8.0], [wide, 8.0]],
        6.45,
        true,
    );
    SITE.level(
        s,
        pale[0],
        &[
            [GATE[1], 0.35],
            [WIDE - 0.35, 0.35],
            [WIDE - 0.35, 11.0],
            [GATE[1], 11.0],
        ],
        7.55,
        true,
    );
    SITE.level(
        s,
        pale[0],
        &[[wide, 8.0], [GATE[1], 8.0], [GATE[1], 11.0], [wide, 11.0]],
        7.5,
        true,
    );
    slab(s, WHITE, SITE.facing(8.0), [wide, GATE[1]], [6.45, 7.5], [-0.1, 0.0]);
    slab(s, WHITE, SITE.left(GATE[1]), [-8.0, -0.35], [6.45, 7.55], [-0.1, 0.0]);
    SITE.level(
        s,
        C(0xc3c1b8),
        &[
            [wide, 11.0],
            [WIDE - 0.35, 11.0],
            [WIDE - 0.35, REAR - 0.35],
            [wide, REAR - 0.35],
        ],
        7.62,
        true,
    );
    SITE.slope(
        s,
        pale,
        &[
            [wide + 0.3, 8.9, 11.0],
            [WIDE - 2.6, 8.9, 11.0],
            [WIDE - 2.6, 8.7, 15.0],
            [wide + 0.3, 8.7, 15.0],
        ],
    );
    slab(
        s,
        WHITE,
        SITE.facing(11.0),
        [wide + 0.3, WIDE - 2.6],
        [7.55, 8.88],
        [-0.1, 0.0],
    );
    slab(
        s,
        WHITE,
        SITE.behind(15.0),
        [-WIDE + 2.6, -wide - 0.3],
        [7.62, 8.68],
        [-0.1, 0.0],
    );
    slab(
        s,
        WHITE,
        SITE.right(WIDE - 2.6),
        [11.0, 15.0],
        [7.55, 8.68],
        [-0.1, 0.0],
    );
    for u in [[15.6, 18.4], [20.8, 23.6]] {
        SITE.cuboid(s, C(0x5b6266), u, [7.62, 9.9], [16.9, 19.9]);
        SITE.cuboid(s, pale[0], [u[0] - 0.1, u[1] + 0.1], [9.9, 10.05], [16.8, 20.0]);
    }
    for u in [18.2, 19.6, 21.0] {
        SITE.cuboid(s, C(0x8f938f), [u - 0.5, u + 0.5], [7.55, 8.4], [8.9, 9.9]);
    }
    for v in [2.0, 4.4] {
        SITE.cuboid(s, C(0x4a5156), [21.6, 22.9], [7.55, 7.75], [v - 0.6, v + 0.6]);
    }
    // The chimney, with rings of brick at its head.
    let p = SITE.at(STACK[0], STACK[1]);
    lathe(
        s,
        C(0x8c4f3c),
        [p.x, p.y],
        &[
            (7.5, 1.3),
            (31.0, 0.86),
            (31.05, 0.96),
            (31.5, 0.96),
            (31.55, 0.88),
            (32.2, 0.88),
            (32.25, 0.98),
            (32.6, 0.98),
            (32.6, 0.6),
        ],
        24,
        0.0,
    );
    lathe(
        s,
        C(0x1b1816),
        [p.x, p.y],
        &[(32.58, 0.62), (32.61, 0.62), (32.61, 0.0)],
        24,
        0.0,
    );
    for i in 0..5 {
        let y = 11.5 + 4.2 * i as f32;
        let r = 1.3 - 0.44 * (y - 7.5) / 23.5;
        lathe(
            s,
            IRON,
            [p.x, p.y],
            &[(y, r), (y, r + 0.02), (y + 0.09, r + 0.02), (y + 0.09, r - 0.01)],
            24,
            0.0,
        );
    }
}
