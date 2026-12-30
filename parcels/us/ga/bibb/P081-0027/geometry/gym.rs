//! The gymnasium of 1930, beside the west terrace: one great room under a low round roof on steel trusses, with rooms for changing
//! before it and two more over those, each with its own stair. Rooms are those of the plan of 2014. Places are `[u, v]`.

use super::{
    front::{emblem, portal, right_to_left, shield},
    *,
};

pub static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-2007.1, 2030.27, 325.0));

pub const WIDE: f32 = 19.9;
pub const DEEP: f32 = 35.35;
pub const FLOOR: f32 = 48.3;
pub const UPPER: f32 = 51.5;
const FOOT: f32 = 45.6;
const TOP: f32 = 58.0;
/// How high the roof is at its sides and in the middle.
const ROOF: [f32; 2] = [56.7, 58.3];
/// The wall between the rooms at the front and the great room.
const FRONT: f32 = 7.4;
const OUTER: f32 = 0.45;

const OUT: Side = Side {
    wall: BRICK,
    trim: STEEL,
    kind: Kind::Plain,
    floor: None,
};

fn side(ink: Ink, y: f32) -> Side {
    Side {
        wall: ink,
        trim: C(0x3c4a63),
        kind: Kind::Plain,
        floor: Some(y),
    }
}

/// The middles of the windows along the sides.
const BAYS: [f32; 6] = [3.9, 9.4, 15.1, 20.6, 26.2, 31.9];
const BLIND: Ink = C(0xc9bc9a);

pub fn outer() -> Vec<Run> {
    let white = side(C(0xe6e3da), FLOOR);
    let y = [FOOT, TOP, FLOOR];
    let tall = |v: f32| ([v - 1.05, v + 1.05], [2.15, 5.5], Fill::Glass(5));
    let door = |id| {
        (
            [33.5, 34.6],
            [0.0, 2.15],
            Fill::Door(Leaf {
                id,
                label: "Way out",
                mat: Mat::Navy,
                ..LEAF
            }),
        )
    };
    let bays = |id| {
        let mut all: Vec<_> = BAYS[1..].iter().map(|&v| tall(v)).collect();
        all.push(([2.85, 4.95], [4.1, 6.3], Fill::Glass(5)));
        all.push(door(id));
        all
    };
    let front = [
        ([2.9, 5.1], [4.1, 6.4], Fill::Glass(5)),
        ([14.8, 17.0], [4.1, 6.4], Fill::Glass(5)),
        (
            [9.0, 10.9],
            [0.0, 2.25],
            Fill::Pair(
                Leaf {
                    id: "miller_gym_a",
                    label: "Gymnasium",
                    mat: Mat::Cream,
                    ..LEAF
                },
                "miller_gym_b",
            ),
        ),
    ];
    vec![
        wall(&SITE, [[0.0, 0.0], [WIDE, 0.0]], [OUT, white], OUTER, y, &front),
        wall(
            &SITE,
            [[WIDE, 0.0], [WIDE, DEEP]],
            [OUT, white],
            OUTER,
            y,
            &bays("miller_gym_east"),
        ),
        wall(&SITE, [[WIDE, DEEP], [0.0, DEEP]], [OUT, white], OUTER, y, &[]),
        wall(
            &SITE,
            [[0.0, DEEP], [0.0, 0.0]],
            [OUT, white],
            OUTER,
            y,
            &bays("miller_gym_west"),
        ),
    ]
}

fn inner() -> Vec<Run> {
    let mut all = Vec::new();
    let (white, plain) = (side(C(0xe6e3da), FLOOR), side(C(0xcfd3cf), FLOOR));
    let w = |line, sides, y: [f32; 3], holes: &[_]| wall(&SITE, line, sides, 0.2, y, holes);
    let low = [FLOOR - 0.1, UPPER - 0.25, FLOOR];
    let leaf = |id, label, left| {
        Fill::Door(Leaf {
            id,
            label,
            mat: Mat::Navy,
            left,
            ..LEAF
        })
    };
    all.push(w(
        [[WIDE - 0.4, FRONT], [0.4, FRONT]],
        [white, plain],
        [FLOOR - 0.1, UPPER - 0.02, FLOOR],
        &[
            ([4.7, 5.7], [0.0, 2.1], leaf("miller_gym_boys", "Changing room", false)),
            (
                [14.2, 15.2],
                [0.0, 2.1],
                leaf("miller_gym_girls", "Changing room", true),
            ),
            ([8.7, 11.2], [0.0, 2.5], Fill::Open),
        ],
    ));
    all.push(w(
        [[WIDE - 0.4, FRONT], [0.4, FRONT]],
        [side(C(0xe6e3da), UPPER), side(C(0xbfd3cd), UPPER)],
        [UPPER - 0.02, 56.6, UPPER],
        &[
            ([4.7, 5.7], [0.0, 2.1], leaf("miller_gym_up_w", "Room", false)),
            ([14.2, 15.2], [0.0, 2.1], leaf("miller_gym_up_e", "Room", true)),
        ],
    ));
    // The way in between the changing rooms, and a wall with showers in each.
    all.push(w([[8.2, 0.4], [8.2, FRONT - 0.2]], [white, plain], low, &[]));
    all.push(w([[11.7, FRONT - 0.2], [11.7, 0.4]], [white, plain], low, &[]));
    all.push(w([[0.4, 2.6], [5.0, 2.6]], [plain, plain], low, &[]));
    all.push(w([[14.9, 2.6], [19.5, 2.6]], [plain, plain], low, &[]));
    // Above: a passage between the two rooms.
    let up = [UPPER - 0.1, 56.5, UPPER];
    let room = side(C(0xbfd3cd), UPPER);
    all.push(w(
        [[8.0, 0.4], [8.0, FRONT - 0.2]],
        [room, room],
        up,
        &[([3.4, 4.4], [0.0, 2.1], Fill::Open)],
    ));
    all.push(w(
        [[11.9, FRONT - 0.2], [11.9, 0.4]],
        [room, room],
        up,
        &[([3.4, 4.4], [0.0, 2.1], Fill::Open)],
    ));
    all
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).collect()
}

/// The place in the east half that mirrors one in the west.
fn over(east: bool, [u0, v0, u1, v1]: [f32; 4]) -> [f32; 4] {
    if east {
        [WIDE - u1, v0, WIDE - u0, v1]
    } else {
        [u0, v0, u1, v1]
    }
}

const TURN: f32 = 50.1;

/// The middles of the piers on the short and on the long sides.
const PIERS_WIDE: [f32; 4] = [1.0, 6.6, 13.3, 18.9];
const PIERS_DEEP: [f32; 7] = [1.0, 6.7, 12.2, 17.8, 23.4, 29.0, 34.35];

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(&SITE, r), y, 0.22, mat, Mat::Trim);
    floor(m, [0.1, 0.1, WIDE - 0.1, FRONT - 0.06], FLOOR, Mat::Concrete);
    floor(m, [0.1, FRONT - 0.06, WIDE - 0.1, DEEP - 0.1], FLOOR, Mat::OakFloor);
    floor(m, [0.1, 0.1, WIDE - 0.1, FRONT - 0.06], UPPER, Mat::Pine);
    m.floor(
        area(&SITE, [0.3, 0.3, WIDE - 0.3, FRONT - 0.06]),
        56.55,
        0.15,
        Mat::Trim,
        Mat::Trim,
    );
    let run = |m: &mut Model, a: [f32; 2], b: [f32; 2], wide: f32, y: [f32; 2], mat: Mat| {
        outdoors::steps_open(m, SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), wide, y, mat)
    };
    for east in [false, true] {
        let o = |u: f32| if east { WIDE - u } else { u };
        run(m, [o(1.12), 12.1], [o(1.12), 9.08], 1.28, [FLOOR, TURN], Mat::Concrete);
        floor(m, over(east, [0.4, FRONT - 0.06, 1.85, 9.1]), TURN, Mat::Concrete);
        run(m, [o(1.83), 8.27], [o(4.1), 8.27], 1.6, [TURN, UPPER], Mat::Concrete);
        floor(m, over(east, [4.08, FRONT - 0.06, 6.22, 9.12]), UPPER, Mat::Concrete);
        // The way out near the back.
        floor(m, over(east, [-1.75, 33.2, 0.12, 35.1]), FLOOR - 0.03, Mat::Concrete);
        let foot = SITE.at(o(-0.85), 30.9);
        outdoors::steps(
            m,
            foot,
            SITE.at(o(-0.85), 33.22),
            1.7,
            [map::ground(foot), FLOOR - 0.03],
            Mat::Concrete,
        );
        m.light(SITE.at(o(4.3), 4.6), FLOOR + 2.7, 16_000.0, 6.0);
        m.light(SITE.at(o(4.3), 3.9), UPPER + 3.6, 24_000.0, 8.0);
        for v in [12.5, 19.5, 26.5, 32.0] {
            m.light(SITE.at(o(5.5), v), 55.2, 60_000.0, 13.0);
        }
    }
    m.light(SITE.at(9.95, 3.6), FLOOR + 2.7, 14_000.0, 6.0);
    outdoors::steps(
        m,
        SITE.at(9.95, -1.3),
        SITE.at(9.95, 0.12),
        3.6,
        [TERRACE, FLOOR],
        Mat::Concrete,
    );
    for run in runs() {
        run.build(m);
    }
}

pub const TERRACE: f32 = school::TERRACE[0];

/// The height of the round roof at `u`.
fn round(u: f32) -> f32 {
    let t = (u - WIDE / 2.0) / (WIDE / 2.0);
    ROOF[1] - (ROOF[1] - ROOF[0]) * t * t
}

pub fn draw(s: &mut Scene) {
    for run in runs() {
        run.draw(s);
    }
    // The roof in strips, seen from above and from below.
    let [a, b] = [0.44, WIDE - 0.44];
    for i in 0..12 {
        let (p, q) = (a + (b - a) * i as f32 / 12.0, a + (b - a) * (i + 1) as f32 / 12.0);
        let c = |lift: f32| {
            [
                SITE.p3(p, round(p) + lift, 0.44),
                SITE.p3(q, round(q) + lift, 0.44),
                SITE.p3(q, round(q) + lift, DEEP - 0.44),
                SITE.p3(p, round(p) + lift, DEEP - 0.44),
            ]
        };
        sheet3(s, C(0xdad8d0), &c(0.0), SITE.p3(9.95, 900.0, 18.0));
        sheet3(s, C(0xb7ad97), &c(-0.12), SITE.p3(9.95, -900.0, 18.0));
    }
    trusses(s);
    outside(s);
}

/// The steel that carries the roof: a level bar, a round one, and bars between them.
fn trusses(s: &mut Scene) {
    let steel = C(0x8a857a);
    for v in [12.0, 17.8, 23.4, 29.0] {
        let low = |u: f32| SITE.p3(u, 55.0, v);
        let high = |u: f32| SITE.p3(u, round(u) - 0.3, v);
        beam(s, steel, low(0.5), low(WIDE - 0.5), [0.12, 0.12]);
        for i in 0..12 {
            let (p, q) = (0.5 + 18.9 * i as f32 / 12.0, 0.5 + 18.9 * (i + 1) as f32 / 12.0);
            beam(s, steel, high(p), high(q), [0.14, 0.12]);
            beam(s, steel, low(q), high(q), [0.07, 0.07]);
            if i < 6 {
                beam(s, steel, high(p), low(q), [0.06, 0.06])
            } else {
                beam(s, steel, low(p), high(q), [0.06, 0.06])
            }
        }
    }
    for u in [5.0, 9.95, 14.9] {
        beam(
            s,
            steel,
            SITE.p3(u, 55.0, 7.6),
            SITE.p3(u, 55.0, DEEP - 0.5),
            [0.09, 0.09],
        );
    }
}

fn outside(s: &mut Scene) {
    let faces = [
        (SITE.facing(0.0), 1.0, WIDE),
        (SITE.right(WIDE), 1.0, DEEP),
        (SITE.behind(DEEP), -1.0, WIDE),
        (SITE.left(0.0), -1.0, DEEP),
    ];
    for (k, (f, turn, long)) in faces.into_iter().enumerate() {
        let piers: &[f32] = if long == WIDE { &PIERS_WIDE } else { &PIERS_DEEP };
        let end = |x: f32| x * turn;
        let whole = [end(0.0).min(end(long)), end(0.0).max(end(long))];
        // The painted foot, broken where the doors are.
        let ways: &[[f32; 2]] = match k {
            0 => &[[8.3, 11.6]],
            2 => &[],
            1 => &[[33.4, 34.7]],
            _ => &[[-34.7, -33.4]],
        };
        for [a, b] in runs::spans(whole, ways.iter().copied()) {
            slab(s, PALE, f, [a, b], [45.7, 50.25], [-0.02, 0.05]);
            slab(s, WORN, f, [a, b], [50.25, 50.38], [-0.02, 0.1]);
        }
        for u in piers {
            let u = end(*u);
            slab(s, BRICK, f, [u - 0.95, u + 0.95], [50.38, 56.5], [-0.02, 0.14]);
            slab(s, PALE, f, [u - 0.95, u + 0.95], [45.7, 50.25], [-0.02, 0.16]);
            slab(s, WORN, f, [u - 0.97, u + 0.97], [50.25, 50.38], [-0.02, 0.2]);
            slab(s, STONE, f, [u - 0.97, u + 0.97], [56.5, 56.75], [-0.02, 0.18]);
        }
        slab(s, STONE, f, whole, [56.5, 56.62], [-0.02, 0.06]);
        slab(s, WORN, f, whole, [TOP, TOP + 0.12], [-0.5, 0.06]);
        // Bricks on end and a round head over the tall windows.
        if long == DEEP {
            for v in BAYS {
                let (u, y) = (end(v), if v < 5.0 { FLOOR + 6.3 } else { FLOOR + 5.5 });
                head(s, f, u, 1.05, y);
                if v < 32.0 {
                    slab(s, BLIND, f, [u - 0.9, u + 0.9], [48.4, 49.9], [0.03, 0.062]);
                }
            }
        }
    }
    // The front: a stepped gable with the arms of the school, the door in an arch of stone and a carved square over it.
    let f = SITE.facing(0.0);
    let gable = [
        [5.0, TOP - 0.01],
        [14.9, TOP - 0.01],
        [14.3, TOP + 0.35],
        [11.2, 59.0],
        [8.7, 59.0],
        [5.6, TOP + 0.35],
    ];
    for f in [f, SITE.behind(DEEP).moved(-WIDE, 0.0, 0.0)] {
        prism(s, BRICK, f, &gable, [-0.45, 0.002]);
        for (p, q) in [
            ([5.6, TOP + 0.4], [8.7, 59.05]),
            ([8.7, 59.05], [11.2, 59.05]),
            ([11.2, 59.05], [14.3, TOP + 0.4]),
        ] {
            bar(s, WORN, f, p, q, 0.12, [-0.5, 0.06]);
        }
    }
    shield(s, f, 9.95, 57.6);
    portal(s, f, 9.95, 1.0, [TERRACE, FLOOR + 2.3], 0.6, 0.42);
    slab(
        s,
        C(0x8f8166),
        f,
        [8.95, 10.95],
        [FLOOR + 2.26, FLOOR + 2.85],
        [-0.05, 0.02],
    );
    emblem(s, f, 9.95, FLOOR + 4.15, 0.55);
    for u in [4.0, 15.9] {
        slab(s, BLIND, f, [u - 1.1, u + 1.1], [48.5, 49.9], [0.03, 0.062]);
        slab(
            s,
            WORN,
            f,
            [u - 1.2, u + 1.2],
            [FLOOR + 3.92, FLOOR + 4.05],
            [-0.02, 0.07],
        );
    }
    for run in outer() {
        let f = run.front();
        for h in run.holes.iter().filter(|h| matches!(h.fill, Fill::Glass(_))) {
            for i in 1..6 {
                let y = h.y[0] + (h.y[1] - h.y[0]) * i as f32 / 6.0;
                slab(
                    s,
                    STEEL,
                    f,
                    [h.at[0] + 0.05, h.at[1] - 0.05],
                    [y - 0.012, y + 0.012],
                    [-0.26, -0.19],
                );
            }
        }
    }
}

fn head(s: &mut Scene, f: Face, u: f32, half: f32, y: f32) {
    band(
        s,
        C(0x7d3a2c),
        f,
        &arch(u, half, y, 0.3, 10),
        &arch(u, half + 0.24, y, 0.54, 10),
        [-0.02, 0.03],
    );
    let mut shape = vec![[u - half, y - 0.01], [u + half, y - 0.01]];
    shape.extend(right_to_left(arch(u, half, y, 0.3, 10)));
    prism(s, C(0x5a6a70), f, &shape, [-0.02, 0.012]);
}
