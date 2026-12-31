//! The walls with their windows, the roofs and what stands on them.

use super::*;

pub const CROWN: [f32; 4] = [11.15, 9.45, 17.35, 16.75];
pub const CROWN_TOP: f32 = 48.0;

/// One face: its two ends, and how far along it the middles of its windows are, with half their width.
struct Side {
    ends: [[f32; 2]; 2],
    windows: &'static [(f32, f32)],
}
const fn side(a: [f32; 2], b: [f32; 2], windows: &'static [(f32, f32)]) -> Side {
    Side { ends: [a, b], windows }
}

const PAIR: f32 = 0.95;
#[rustfmt::skip]
static TOWER_SIDES: [Side; 20] = [
    side([8.15, 0.75], [20.75, 0.75], &[(2.6, PAIR), (6.35, PAIR), (10.25, PAIR)]),
    side([20.75, 0.75], [20.75, 2.6], &[]),
    side([20.75, 2.6], [24.35, 2.6], &[(1.6, 0.5)]),
    side([24.35, 2.6], [24.35, 7.75], &[(3.4, PAIR)]),
    side([24.35, 7.75], [25.66, 7.75], &[]),
    side([25.66, 7.75], [25.66, 17.9], &[(1.95, PAIR), (4.95, PAIR), (8.1, PAIR)]),
    side([24.35, 17.9], [25.66, 17.9], &[]),
    side([24.35, 17.9], [24.35, 22.6], &[(1.4, PAIR)]),
    side([20.7, 22.6], [24.35, 22.6], &[(1.6, 0.5)]),
    side([20.7, 22.6], [20.7, 24.5], &[]),
    side([8.15, 24.5], [20.7, 24.5], &[(2.6, PAIR), (6.35, PAIR), (10.25, PAIR)]),
    side([8.15, 22.6], [8.15, 24.5], &[]),
    side([4.3, 22.6], [8.15, 22.6], &[(2.3, 0.5)]),
    side([4.3, 17.9], [4.3, 22.6], &[(1.4, PAIR)]),
    side([2.95, 17.9], [4.3, 17.9], &[]),
    side([2.95, 7.75], [2.95, 17.9], &[(1.95, PAIR), (4.95, PAIR), (8.1, PAIR)]),
    side([2.95, 7.75], [4.3, 7.75], &[]),
    side([4.3, 2.6], [4.3, 7.75], &[(3.4, PAIR)]),
    side([4.3, 2.6], [8.15, 2.6], &[(1.7, 0.5)]),
    side([8.15, 0.75], [8.15, 2.6], &[]),
];
#[rustfmt::skip]
static LOW_SIDES: [Side; 7] = [
    side([0.0, 1.9], [2.8, 1.9], &[(1.2, 0.5)]),
    side([2.8, 0.54], [2.8, 1.9], &[]),
    side([2.8, 0.54], [25.66, 0.54], &[(2.5, PAIR), (7.5, PAIR), (15.35, PAIR), (20.5, PAIR)]),
    side([25.66, 0.54], [25.66, 24.5], &[(1.9, 0.8), (7.6, PAIR), (10.9, PAIR), (14.2, PAIR), (17.4, 0.8), (20.4, PAIR)]),
    side([0.9, 20.6], [3.4, 24.5], &[]),
    side([0.0, 18.5], [0.9, 20.6], &[]),
    side([0.0, 1.9], [0.0, 18.5], &[(2.4, PAIR), (6.2, PAIR), (9.8, PAIR), (13.4, PAIR)]),
];
#[rustfmt::skip]
static WEDGE_SIDES: [Side; 4] = [
    side([4.4, 26.5], [11.0, 36.1], &[(1.9, 0.7), (4.5, 0.7), (7.1, 0.7), (9.7, 0.7)]),
    side([11.0, 36.1], [25.6, 36.1], &[(2.0, 0.7), (4.6, 0.7), (7.2, 0.7), (9.8, 0.7), (12.4, 0.7)]),
    side([25.6, 24.5], [25.6, 36.1], &[(2.0, 0.7), (4.6, 0.7), (7.2, 0.7), (9.7, 0.7)]),
    side([7.5, 24.5], [4.4, 26.5], &[]),
];

/// The doors in the outer walls: storey, a place in the wall that it is in, how far along that wall, half its width, foot and top.
const DOORS: [(usize, [[f32; 2]; 2], f32, f32, [f32; 2]); 5] = [
    (
        0,
        [[2.8, 0.54], [25.66, 0.54]],
        11.3,
        0.95,
        [FLOORS[0], FLOORS[0] + 2.3],
    ),
    (
        0,
        [[25.66, 0.54], [25.66, 24.5]],
        4.5,
        0.55,
        [FLOORS[0], FLOORS[0] + 2.2],
    ),
    // The landing is lower than the second floor, so that this door goes through the wall of the first too.
    (0, [[0.9, 20.6], [3.4, 24.5]], 2.3, 0.95, [LANDING, FLOORS[1]]),
    (1, [[0.9, 20.6], [3.4, 24.5]], 2.3, 0.95, [LANDING, LANDING + 2.35]),
    (
        5,
        [[8.15, 24.5], [20.7, 24.5]],
        6.35,
        PAIR,
        [FLOORS[5], FLOORS[5] + 2.3],
    ),
];

/// Foot and top of the windows on each floor of the lower floors, the wedge and the tower.
const LOW_GLASS: [[f32; 2]; 3] = [[0.75, 2.85], [0.8, 2.8], [0.8, 2.7]];
const WEDGE_GLASS: [[f32; 2]; 5] = [[0.9, 2.4], [0.6, 3.05], [0.5, 2.9], [0.5, 2.6], [0.95, 2.45]];
const TOWER_GLASS: [f32; 2] = [0.85, 2.45];

/// Whether one can be inside there: the first two floors, the fifth and the sixth.
fn open(storey: usize) -> bool {
    [0, 1, 4, 5].contains(&storey)
}
fn storey(i: usize) -> [f32; 2] {
    let y = |i: usize| {
        if i < 6 {
            FLOORS[i]
        } else {
            FLOORS[5] + STOREY * (i - 5) as f32
        }
    };
    [y(i), y(i + 1)]
}

impl Side {
    fn ends(&self) -> (Vec2, Vec2) {
        let [a, b] = self.ends;
        (SITE.at(a[0], a[1]), SITE.at(b[0], b[1]))
    }
    /// The way out of the building.
    fn out(&self, middle: [f32; 2]) -> Vec2 {
        let (a, b) = self.ends();
        let out = (b - a).normalize().perp();
        if out.dot((a + b) / 2.0 - SITE.at(middle[0], middle[1])) > 0.0 {
            out
        } else {
            -out
        }
    }
    /// The face with its origin at the middle of the wall's foot, and where along it a place is.
    fn face(&self, middle: [f32; 2]) -> (Face, impl Fn(f32) -> f32 + use<>) {
        let (a, b) = self.ends();
        let (m, out) = ((a + b) / 2.0, self.out(middle));
        let f = Face::new(vec3(m.x, 0.0, m.y), vec3(out.x, 0.0, out.y));
        let turn = (b - a).normalize().dot(vec2(f.right.x, f.right.z));
        let half = a.distance(b) / 2.0;
        (f, move |t| (t - half) * turn)
    }
}

type Mass = (&'static [Side], [f32; 2], std::ops::Range<usize>, fn(usize) -> [f32; 2]);
/// The three masses: their faces, a place inside, their storeys and their windows.
static MASSES: [Mass; 3] = [
    (&LOW_SIDES, [13.0, 12.5], 0..3, |i| LOW_GLASS[i]),
    (&WEDGE_SIDES, [16.0, 30.0], 0..5, |i| WEDGE_GLASS[i]),
    (&TOWER_SIDES, [14.3, 12.6], 3..11, |_| TOWER_GLASS),
];

/// The outlines of the masses, in the same order.
const OUTLINES: [&[[f32; 2]]; 3] = [&LOW, &WEDGE, &TOWER];

pub fn build(m: &mut Model) {
    for (k, (sides, middle, storeys, glass)) in MASSES.iter().cloned().enumerate() {
        for side in sides {
            let (a, b) = side.ends();
            let out = side.out(middle);
            for i in storeys.clone() {
                let [low, high] = storey(i);
                let foot = if i == 0 { 0.6 } else { low };
                // The south wall of the tower's lower floors is inside the wedge.
                if i < 5 && side.ends[0] == [8.15, 24.5] {
                    continue;
                }
                let doors = DOORS.iter().filter(|d| d.0 == i && d.1 == side.ends);
                let mut holes: Vec<[f32; 4]> = doors
                    .map(|&(_, _, at, half, [y0, y1])| [at - half, at + half, y0 - 0.01, y1])
                    .collect();
                if open(i) {
                    let [g0, g1] = glass(i);
                    let free: Vec<_> = side
                        .windows
                        .iter()
                        .filter(|(at, half)| holes.iter().all(|d| at + half < d[0] || at - half > d[1]))
                        .map(|(at, half)| [at - half, at + half, low + g0, low + g1])
                        .collect();
                    holes.extend(free);
                }
                let skin = if i == 0 || (i == 1 && k == 1) {
                    Mat::Stone
                } else {
                    Mat::TanBrick
                };
                m.wall(skin, a - out * 0.12, b - out * 0.12, 0.24, foot, high, &holes);
                if open(i) {
                    // It ends inside the outer wall that it meets, or in the lining round an inner corner.
                    let along = (b - a).normalize();
                    let more = |end: Vec2, way: Vec2| {
                        if contains(&SITE.outline(OUTLINES[k]), end + way * 0.1 - out * 0.1) {
                            0.3
                        } else {
                            -0.13
                        }
                    };
                    let [before, after] = [more(a, -along), more(b, along)];
                    let holes: Vec<_> = holes
                        .iter()
                        .map(|&[from, to, y0, y1]| [from + before, to + before, y0, y1])
                        .collect();
                    m.wall(
                        Mat::Trim,
                        a - along * before - out * 0.3,
                        b + along * after - out * 0.3,
                        0.1,
                        low,
                        high - 0.02,
                        &holes,
                    );
                }
            }
        }
    }
    // The wall of the wedge's upper floors on the tower's side, which is seen from nowhere but keeps out the light.
    m.wall(
        Mat::Trim,
        SITE.at(7.5, 24.62),
        SITE.at(25.45, 24.62),
        0.2,
        FLOORS[0],
        FLOORS[5] - 0.3,
        &[[10.1, 11.3, FLOORS[1] - 0.01, FLOORS[1] + 2.4]],
    );
    // The name on the parapet of the wedge.
    m.sign(
        "HOTEL",
        Mat::Trim,
        SITE.at(14.6, 36.3),
        FLOORS[5] + 0.15,
        SITE.0.v,
        0.05,
    );

    m.sign(
        "COPPER KITE",
        Mat::Trim,
        SITE.at(20.0, 36.3),
        FLOORS[5] + 0.15,
        SITE.0.v,
        0.09,
    );
    roofs(m);
}

fn roofs(m: &mut Model) {
    // Round the stair, which goes on up through it.
    let [w0, v0, w1, v1] = inside::WELL;
    let west = [
        [0.0, 1.9],
        [2.8, 1.9],
        [2.8, 0.54],
        [w0 - 0.1, 0.54],
        [w0 - 0.1, 24.5],
        [3.4, 24.5],
        [0.9, 20.6],
        [0.0, 18.5],
    ];
    let around = [
        [w1 + 0.1, 0.54, 25.66, 24.5],
        [w0 - 0.1, 0.54, w1 + 0.1, v0 - 0.1],
        [w0 - 0.1, v1 + 0.1, w1 + 0.1, 24.5],
    ];
    for plan in around.map(|r| SITE.plan(r)).into_iter().chain([SITE.outline(&west)]) {
        m.show(Mat::Concrete, plan, FLOORS[3] + 0.01, FLOORS[3] + 0.04);
    }
    m.course(
        Mat::Stone,
        &SITE.outline(&LOW),
        0.06,
        0.36,
        FLOORS[3] - 0.3,
        FLOORS[3] + 0.55,
    );
    m.show(Mat::Trim, SITE.outline(&TOWER), ROOF, ROOF + 0.04);
    m.course(Mat::TanBrick, &SITE.outline(&TOWER), 0.03, 0.33, ROOF - 0.1, ROOF + 0.6);
    m.course(Mat::Stone, &SITE.outline(&TOWER), 0.06, 0.38, ROOF + 0.6, ROOF + 0.72);
    // The middle of each face goes on a little higher, and the crown rises in steps.
    let [u0, v0, u1, v1] = CROWN;
    for (r, top) in [
        ([9.4, 7.2, 19.4, 19.0], 41.2),
        ([10.3, 8.4, 18.4, 17.9], 44.0),
        ([u0, v0, u1, v1], CROWN_TOP - 0.6),
        ([u0 + 1.6, v0 - 0.12, u1 - 1.6, v1 + 0.12], CROWN_TOP + 0.4),
    ] {
        show(m, Mat::TanBrick, r, [ROOF + 0.02, top]);
        show(
            m,
            Mat::Stone,
            [r[0] - 0.05, r[1] - 0.05, r[2] + 0.05, r[3] + 0.05],
            [top, top + 0.15],
        );
    }
    for r in [[12.2, 0.6, 16.7, 1.5], [12.2, 23.7, 16.7, 24.6]] {
        show(m, Mat::TanBrick, r, [ROOF + 0.02, ROOF + 1.7]);
        show(
            m,
            Mat::Stone,
            [r[0] - 0.04, r[1] - 0.04, r[2] + 0.04, r[3] + 0.04],
            [ROOF + 1.7, ROOF + 1.82],
        );
    }
    // Condensers in two rows at the north, and more machines to the east and the south.
    for i in 0..8 {
        for v in [2.7, 4.0] {
            let u = 11.6 + i as f32 * 1.02;
            show(m, Mat::PaintGrey, [u, v, u + 0.8, v + 0.8], [ROOF + 0.2, ROOF + 1.1]);
        }
    }
    for r in [[5.5, 6.2, 6.2, 8.4], [5.5, 15.1, 6.2, 17.3], [12.4, 19.6, 16.6, 21.5]] {
        show(m, Mat::PaintGrey, r, [ROOF + 0.2, ROOF + 1.5]);
    }
}

pub fn draw(s: &mut Scene) {
    let (pale, dark) = (C(0xe6d8bd), C(0x2a2c30));
    for (k, (sides, middle, storeys, glass)) in MASSES.iter().cloned().enumerate() {
        for side in sides {
            let (f, along) = side.face(middle);
            for i in storeys.clone() {
                if i < 5 && side.ends[0] == [8.15, 24.5] {
                    continue;
                }
                let [low, high] = storey(i);
                let [g0, g1] = glass(i);
                for &(at, half) in side.windows {
                    if DOORS
                        .iter()
                        .any(|d| d.0 == i && d.1 == side.ends && (at - d.2).abs() < half + d.3)
                    {
                        continue;
                    }
                    let (u, y) = (along(at), [low + g0, low + g1]);
                    window(s, f, u, half, y, open(i), dark);
                    // Pale panels between the windows of the tower and the lower floors, and pale frames on the wedge.
                    if k == 1 {
                        for x in [u - half - 0.2, u + half] {
                            slab(s, pale, f, [x, x + 0.2], [y[0] - 0.1, y[1] + 0.2], [0.0, 0.07]);
                        }
                        slab(s, pale, f, [u - half, u + half], [y[1], y[1] + 0.2], [0.0, 0.07]);
                        slab(
                            s,
                            pale,
                            f,
                            [u - half - 0.25, u + half + 0.25],
                            [y[0] - 0.22, y[0] - 0.1],
                            [0.0, 0.06],
                        );
                    } else if i > 0 {
                        slab(
                            s,
                            pale,
                            f,
                            [u - half - 0.12, u + half + 0.12],
                            [y[1] + 0.02, high + 0.6],
                            [0.0, 0.035],
                        );
                        slab(
                            s,
                            pale,
                            f,
                            [u - half - 0.12, u + half + 0.12],
                            [y[0] - 0.12, y[0]],
                            [0.0, 0.05],
                        );
                    }
                }
            }
        }
    }
    wedge(s, pale);
    canopy(s);
}

/// The sashes of a window. In a wall that one can be behind, the glass is clear.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [y0, y1]: [f32; 2], clear: bool, frame: Ink) {
    let (d, glass) = if clear {
        ([-0.1, -0.05], Mat::ClearGlass)
    } else {
        ([0.0, 0.05], Mat::Glass)
    };
    for x in [[u - half, u - half + 0.06], [u + half - 0.06, u + half]] {
        slab(s, frame, f, x, [y0, y1], d);
    }
    for y in [
        [y0, y0 + 0.06],
        [y1 - 0.06, y1],
        [(y0 + y1) / 2.0 - 0.03, (y0 + y1) / 2.0 + 0.03],
    ] {
        slab(s, frame, f, [u - half + 0.06, u + half - 0.06], y, d);
    }
    if half > 0.8 {
        slab(
            s,
            frame,
            f,
            [u - 0.07, u + 0.07],
            [y0 + 0.06, y1 - 0.06],
            [d[0] - 0.005, d[1] + 0.005],
        );
    }
    let at = (d[0] + d[1]) / 2.0;
    panel(
        s,
        M(glass),
        f,
        [u - half + 0.05, u + half - 0.05],
        [y0 + 0.05, y1 - 0.05],
        at,
    );
    if clear {
        // It is seen from the room too.
        let back = Face::new(f.p(0.0, 0.0, 0.0), -f.out);
        panel(
            s,
            M(glass),
            back,
            [-u - half + 0.05, -u + half - 0.05],
            [y0 + 0.05, y1 - 0.05],
            -at,
        );
    }
}

/// The bands, the name and the rail of the wedge.
fn wedge(s: &mut Scene, pale: Ink) {
    let middle = MASSES[1].1;
    for (i, side) in WEDGE_SIDES[..3].iter().enumerate() {
        let (f, _) = side.face(middle);
        let (a, b) = side.ends();
        let half = a.distance(b) / 2.0;
        let deep = 0.003 * i as f32;
        for (y, high, d) in [
            (FLOORS[1] - 0.35, 0.35, 0.045),
            (FLOORS[2] - 0.25, 0.25, 0.1),
            (FLOORS[4] + 0.3, 0.3, 0.12),
            (FLOORS[5] - 0.6, 0.35, 0.16),
            (FLOORS[5] + 0.8, 0.2, 0.1),
        ] {
            slab(s, pale, f, [-half - d, half + d], [y, y + high], [0.0, d + deep]);
        }
        // Panels of small balusters under the lowest windows.
        for &(at, wide) in side.windows {
            let u = side.face(middle).1(at);
            slab(
                s,
                C(0xcdbb98),
                f,
                [u - wide, u + wide],
                [FLOORS[1] - 0.95, FLOORS[1] - 0.45],
                [0.0, 0.05],
            );
        }
    }
}

/// The glass canopy over the door on Cotton Avenue, and the plaques beside it.
fn canopy(s: &mut Scene) {
    let side = &LOW_SIDES[4];
    let (f, _) = side.face(MASSES[0].1);
    slab(
        s,
        C(0x6d7276),
        f,
        [-2.2, 2.2],
        [LANDING + 2.75, LANDING + 2.9],
        [0.0, 1.9],
    );
    slab(
        s,
        M(Mat::LitGlass),
        f,
        [-2.0, 2.0],
        [LANDING + 2.7, LANDING + 2.75],
        [0.2, 1.7],
    );
    for u in [-1.8, 1.8] {
        bar(
            s,
            C(0x6d7276),
            Face {
                at: f.p(u, 0.0, 0.0),
                right: f.out,
                out: f.right,
            },
            [1.7, LANDING + 2.9],
            [0.0, LANDING + 4.1],
            0.05,
            [-0.025, 0.025],
        );
    }
    slab(
        s,
        C(0x23252a),
        f,
        [1.25, 1.85],
        [LANDING + 1.1, LANDING + 1.7],
        [0.0, 0.05],
    );
}
