//! What stands at street level: the corner entrance, the shop fronts, the portico of the stair, and their doors.

use super::walls::{BRICK, STONE};
use super::*;

const CREAM: Ink = C(0xb5ae9f);
const WHITE: Ink = C(0xa9a99f);
const WORN: Ink = C(0x5b4a3f);
const GREEN: Ink = C(0x3f5a4c);
const GLASS: Ink = M(Mat::ClearGlass);
/// The recess of the eastern shop, and how far back its doors are.
const EAST_WAY: [f32; 2] = [3.1, 5.3];
pub const EAST_DOOR: f32 = 1.4;
/// The recess of the shop at the back: its sides at the street and at the door, and where the door is.
const REAR_WAY: ([f32; 2], [f32; 2]) = ([25.53, 28.24], [25.8, 27.95]);
const REAR_DOOR: f32 = 14.86;
/// The doors of the stair.
const STAIR: [f32; 2] = [20.44, 22.3];

/// The wall across the corner, seen from the street, and half its length.
fn corner() -> (Face, f32) {
    SITE.between(CUT[0], CUT[1])
}

pub fn doors() -> [Door; 6] {
    let (f, _) = corner();
    let level = |v: Vec3| Vec2::new(v.x, v.z);
    let hinge = f.p(-0.46, FIRST, -0.12);
    let shop = |id, u: f32, way: f32| Door {
        id,
        label: "690 Poplar",
        hinge: SITE.p3(u, EASTERN, EAST_DOOR),
        along: SITE.0.u * way,
        into: SITE.0.v,
        width: 0.92,
        height: 2.3,
        mat: Mat::BrownShingle,
        panes: 1,
        open: false,
    };
    let stair = |id, v: f32, way: f32| Door {
        id,
        label: "Upstairs",
        hinge: SITE.p3(WIDE - 0.14, FIRST, v),
        along: SITE.0.v * way,
        into: SITE.0.u,
        width: 0.88,
        height: 2.25,
        mat: Mat::BrownShingle,
        panes: 1,
        open: false,
    };
    [
        Door {
            id: "poplar_690_corner",
            label: "500 First",
            hinge,
            along: level(f.right),
            into: -level(f.out),
            width: 0.92,
            height: 2.15,
            mat: Mat::Steel,
            panes: 1,
            open: false,
        },
        shop("poplar_690_east_l", EAST_WAY[0] + 0.16, 1.0),
        shop("poplar_690_east_r", EAST_WAY[1] - 0.16, -1.0),
        stair("poplar_690_stair_l", STAIR[0] + 0.03, 1.0),
        stair("poplar_690_stair_r", STAIR[1] - 0.03, -1.0),
        Door {
            id: "poplar_690_rear",
            label: "First Street shop",
            hinge: SITE.p3(REAR_DOOR, FIRST, 26.4),
            along: SITE.0.v,
            into: -SITE.0.u,
            width: 0.92,
            height: 2.2,
            mat: Mat::BrownShingle,
            panes: 1,
            open: false,
        },
    ]
}

/// A pane in a frame.
fn pane(s: &mut Scene, paint: Ink, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], glass: Ink) {
    let w = 0.06;
    slab(s, glass, f, [a + w, b - w], [low + w, high - w], [-0.012, 0.012]);
    for u in [[a, a + w], [b - w, b]] {
        slab(s, paint, f, u, [low, high], [-0.05, 0.05]);
    }
    for y in [[low, low + w], [high - w, high]] {
        slab(s, paint, f, [a + w, b - w], y, [-0.05, 0.05]);
    }
}

pub fn draw(s: &mut Scene) {
    entrance(s);
    poplar(s);
    first(s);
    portico(s);
}

/// The corner: cream boards round a door with the number 500, behind an iron column.
fn entrance(s: &mut Scene) {
    let (f, half) = corner();
    let d = [-0.19, -0.05];
    for u in [[-half, -0.48], [0.48, half]] {
        slab(s, CREAM, f, u, [FOOT, 11.4], d);
    }
    slab(s, CREAM, f, [-0.48, 0.48], [10.26, 11.4], d);
    let g = f.moved(0.0, 0.0, -0.12);
    slab(
        s,
        M(Mat::Steel),
        g,
        [-0.48, 0.48],
        [FIRST + 2.17, FIRST + 2.27],
        [-0.05, 0.05],
    );
    pane(s, M(Mat::Steel), g, [-0.48, 0.48], [FIRST + 2.27, 10.26], GLASS);
    s.letters(Mat::Trim, "500", g.p(0.0, 9.85, 0.02), g.right, g.out, 0.03);
    // The soffit over the pavement at the corner.
    SITE.level(s, CREAM, &[CUT[0], [WIDE, 0.0], CUT[1]], 11.375, false);
    let at = SITE.at(WIDE - 0.18, 0.18).into();
    lathe(
        s,
        WORN,
        at,
        &[
            (6.2, 0.2),
            (7.0, 0.2),
            (7.05, 0.14),
            (10.55, 0.12),
            (10.6, 0.17),
            (10.7, 0.13),
        ],
        12,
        0.0,
    );
    lathe(
        s,
        STONE,
        at,
        &[(10.7, 0.13), (11.0, 0.22), (11.1, 0.17), (11.25, 0.27), (11.4, 0.27)],
        12,
        0.0,
    );
}

/// On Poplar Street: a shop front with doors far back between two columns, and one wide window.
fn poplar(s: &mut Scene) {
    let f = SITE.facing(0.12);
    for [a, b] in [[0.95, 2.86], [5.54, 7.41]] {
        slab(s, WHITE, f, [a, b], [FOOT, 7.1], [-0.12, 0.06]);
        pane(s, WHITE, f, [a, b], [7.1, 9.6], GLASS);
        slab(s, WHITE, f, [a, b], [9.6, 10.25], [-0.05, 0.05]);
        pane(s, WHITE, f, [a, b], [10.25, 11.2], GREEN);
    }
    let [a, b] = EAST_WAY;
    for u in [a - 0.12, b + 0.12] {
        let c = SITE.at(u, 0.12).into();
        lathe(
            s,
            CREAM,
            c,
            &[
                (FOOT, 0.17),
                (6.9, 0.17),
                (6.95, 0.12),
                (10.8, 0.11),
                (10.85, 0.16),
                (11.0, 0.12),
                (11.2, 0.2),
            ],
            12,
            0.0,
        );
    }
    // The sides of the recess, the doors with a light over them, and a ceiling of boards.
    for (g, [u0, u1]) in [(SITE.right(a), [0.2, EAST_DOOR]), (SITE.left(b), [-EAST_DOOR, -0.2])] {
        slab(s, WHITE, g, [u0, u1], [FOOT, 7.1], [-0.05, 0.05]);
        pane(s, WHITE, g, [u0, u1], [7.1, 10.25], GLASS);
        slab(s, WHITE, g, [u0, u1], [10.25, 11.25], [-0.05, 0.05]);
    }
    let g = SITE.facing(EAST_DOOR);
    for u in [[a - 0.05, a + 0.14], [b - 0.14, b + 0.05]] {
        slab(s, WHITE, g, u, [EASTERN - 0.3, 11.25], [-0.06, 0.06]);
    }
    slab(
        s,
        WHITE,
        g,
        [a + 0.14, b - 0.14],
        [EASTERN + 2.33, EASTERN + 2.5],
        [-0.06, 0.06],
    );
    pane(s, WHITE, g, [a + 0.14, b - 0.14], [EASTERN + 2.5, 10.3], GLASS);
    slab(s, WHITE, g, [a + 0.14, b - 0.14], [10.3, 11.25], [-0.06, 0.06]);
    s.letters(
        Mat::Charcoal,
        "690",
        g.p((a + b) / 2.0, EASTERN + 2.415, 0.066),
        g.right,
        g.out,
        0.018,
    );
    SITE.level(
        s,
        WHITE,
        &[[a, 0.0], [b, 0.0], [b, EAST_DOOR], [a, EAST_DOOR]],
        11.195,
        false,
    );
    SITE.level(
        s,
        STONE,
        &[[a, 0.0], [b, 0.0], [b, EAST_DOOR - 0.06], [a, EAST_DOOR - 0.06]],
        EASTERN + 0.012,
        true,
    );
    // The wide window of the corner shop.
    let [a, b] = [9.05, 12.85];
    slab(s, CREAM, f, [a, b], [7.5, 7.62], [-0.08, 0.1]);
    for i in 0..3 {
        let u = a + (b - a) * i as f32 / 3.0;
        pane(s, CREAM, f, [u, u + (b - a) / 3.0], [7.62, 10.05], GLASS);
    }
    slab(s, CREAM, f, [a, b], [10.05, 11.2], [-0.05, 0.05]);
    slab(
        s,
        C(0x77736a),
        SITE.facing(0.0),
        [10.65, 11.35],
        [6.95, 7.2],
        [0.0, 0.02],
    );
}

/// On First Street: the old wooden shop front at the back.
fn first(s: &mut Scene) {
    let f = SITE.right(WIDE - 0.12);
    let ([a, b], [c, d]) = REAR_WAY;
    for [v0, v1] in [[23.6, a], [b, 30.4]] {
        slab(s, WHITE, f, [v0, v1], [FOOT, 7.5], [-0.1, 0.06]);
        pane(s, WHITE, f, [v0, v1], [7.5, 9.75], GLASS);
        slab(s, WHITE, f, [v0, v1], [9.75, 10.15], [-0.05, 0.05]);
        pane(s, WHITE, f, [v0, v1], [10.15, 11.2], GREEN);
    }
    for v in [a, b] {
        slab(s, WORN, f, [v - 0.11, v + 0.11], [FOOT, 11.2], [-0.06, 0.125]);
    }
    let front = SITE.right(WIDE);
    slab(s, C(0x8a8f8c), front, [23.3, 30.6], [11.2, 11.55], [0.0, 0.1]);
    slab(s, C(0x9ea39f), front, [23.2, 30.7], [11.55, 11.66], [0.0, 0.24]);
    // The recess.
    for (near, far, way) in [(a, c, 1.0), (b, d, -1.0)] {
        let ends = [[WIDE - 0.18, near], [REAR_DOOR, far]];
        let (g, half) = if way > 0.0 {
            SITE.between(ends[0], ends[1])
        } else {
            SITE.between(ends[1], ends[0])
        };
        slab(s, WHITE, g, [-half, half], [FOOT, 7.5], [-0.05, 0.05]);
        pane(s, WHITE, g, [-half, half], [7.5, 9.75], GLASS);
        slab(s, WHITE, g, [-half, half], [9.75, 11.25], [-0.05, 0.05]);
    }
    let g = SITE.right(REAR_DOOR);
    for v in [[c - 0.06, 26.37], [27.35, d + 0.06]] {
        slab(s, WHITE, g, v, [FIRST - 0.1, 11.25], [-0.05, 0.05]);
    }
    slab(s, WHITE, g, [26.37, 27.35], [FIRST + 2.23, FIRST + 2.36], [-0.05, 0.05]);
    pane(s, WHITE, g, [26.37, 27.35], [FIRST + 2.36, 10.15], GLASS);
    slab(s, WHITE, g, [26.37, 27.35], [10.15, 11.25], [-0.05, 0.05]);
    let floor = [[WIDE, a], [WIDE, b], [REAR_DOOR + 0.06, d], [REAR_DOOR + 0.06, c]];
    SITE.level(s, WHITE, &floor, 11.19, false);
    SITE.level(s, STONE, &floor, FIRST + 0.012, true);
}

/// The doors of the stair under a small gable on brackets.
fn portico(s: &mut Scene) {
    let lead = C(0x6d7673);
    let f = SITE.right(WIDE - 0.14);
    let [a, b] = STAIR;
    slab(s, lead, f, [a, b], [FIRST + 2.28, FIRST + 2.4], [-0.06, 0.06]);
    pane(s, lead, f, [a, b], [FIRST + 2.4, 10.55], GLASS);
    let front = SITE.right(WIDE);
    for v in [[a - 0.17, a + 0.003], [b - 0.003, b + 0.17]] {
        slab(s, lead, front, v, [6.6, 10.6], [-0.2, 0.07]);
    }
    for v in [a - 0.2, b + 0.2] {
        slab(s, lead, front, [v - 0.09, v + 0.09], [10.0, 10.65], [0.0, 0.3]);
        slab(s, lead, front, [v - 0.09, v + 0.09], [10.3, 10.65], [0.3, 0.62]);
    }
    slab(s, lead, front, [a - 0.4, b + 0.4], [10.65, 10.93], [0.0, 0.8]);
    SITE.gable(
        s,
        [C(0x55524c), lead, lead],
        [WIDE - 0.02, a - 0.6, WIDE + 1.0, b + 0.6],
        false,
        [10.93, 11.95],
        0.12,
    );
    SITE.level(
        s,
        STONE,
        &[[WIDE, a], [WIDE, b], [WIDE - 0.4, b], [WIDE - 0.4, a]],
        FIRST + 0.012,
        true,
    );
    // A lamp box over the white doors beside it.
    slab(s, BRICK, front, [17.95, 18.12], [9.6, 10.1], [0.0, 0.14]);
}
