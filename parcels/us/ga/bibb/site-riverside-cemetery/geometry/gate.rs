//! The gate house of 1897: two brick wings with timber work over the brick, their gables to the cemetery, and between them the
//! old drive, which has been a glazed hall since. A brick terrace lies before it, with steps and a ramp.
//!
//! Places are `[u, v]` from the corner of `GATE`: `u` to the right as one looks at the front from the cemetery, `v` in from it.

use super::*;

pub static GATE: LazyLock<Site> = LazyLock::new(|| Site::new(-1330.1, -388.4, 138.2));

/// The walls of the wing at the left, of the one at the right and of the hall between them: `[u0, v0, u1, v1]`.
pub const LEFT: [f32; 4] = [1.9, 0.3, 7.1, 8.4];
pub const RIGHT: [f32; 4] = [12.5, 1.3, 17.7, 8.6];
pub const HALL: [f32; 4] = [7.1, 3.0, 12.5, 7.0];
/// The small room that was added at the side.
const ADDED: [f32; 4] = [-2.3, 4.3, 1.95, 7.3];
const TERRACE: [f32; 4] = [5.4, -2.9, 18.2, 3.0];
/// The floor inside, and the terrace before it.
pub const FLOOR: f32 = 21.32;
const OUT: f32 = 21.27;
const CEILING: f32 = 24.2;
const EAVES: f32 = 24.7;
const RIDGE: f32 = 27.35;
/// Where the wall of the left wing between its two rooms is.
const PARTED: f32 = 4.7;

const BRICK: Ink = M(Mat::RedBrick);
const TIMBER: Ink = C(0xa98458);
const SHINGLES: Ink = C(0x6e6153);
const PLASTER: Ink = C(0xe4dcc8);
const BOARDS: Ink = C(0xcdbf9f);
const DARK: Ink = C(0x2a2826);

const OUTSIDE: Side = Side {
    wall: BRICK,
    trim: TIMBER,
    kind: Kind::Plain,
    floor: None,
};
const INSIDE: Side = Side {
    wall: PLASTER,
    trim: C(0xf0ece0),
    kind: Kind::Plain,
    floor: Some(FLOOR),
};
/// The brick walls that the hall is between.
const BARE: Side = Side {
    wall: BRICK,
    trim: TIMBER,
    kind: Kind::Plain,
    floor: Some(FLOOR),
};

/// The windows in the front of a wing, three side by side, and one in a side.
const FRONT_WINDOWS: [f32; 2] = [0.72, 2.32];

fn leaf(id: &'static str, label: &'static str, mat: Mat, panes: usize) -> Fill {
    Fill::Door(Leaf {
        id,
        label,
        mat,
        panes,
        back: true,
        left: true,
        open: false,
    })
}

pub fn runs() -> Vec<Run> {
    let mut all = vec![];
    for (r, name) in [(LEFT, 0), (RIGHT, 1)] {
        let [u0, v0, u1, v1] = r;
        let middle = (u1 - u0) / 2.0;
        let three = || {
            [-0.95, 0.0, 0.95]
                .map(|d| (middle + d, 0.78, FRONT_WINDOWS, Fill::Blinds(1)))
                .to_vec()
        };
        let side = |at: f32| (at, 0.85, FRONT_WINDOWS, Fill::Blinds(1));
        all.push(wall(
            &GATE,
            [u0, v0],
            [u1, v0],
            [OUTSIDE, INSIDE],
            0.36,
            [19.6, EAVES],
            three(),
        ));
        all.push(wall(
            &GATE,
            [u1, v1],
            [u0, v1],
            [OUTSIDE, INSIDE],
            0.36,
            [19.6, EAVES],
            three(),
        ));
        let door = |at: f32| {
            (
                at,
                1.12,
                [0.0, 2.1],
                if name == 0 {
                    leaf("riverside_gate_office", "Gate house", Mat::Pine, 0)
                } else {
                    leaf("riverside_gate_reception", "Reception room", Mat::Pine, 0)
                },
            )
        };
        // The side to the hall and the side away from it.
        if name == 0 {
            all.push(wall(
                &GATE,
                [u1, v0 + 0.36],
                [u1, v1 - 0.36],
                [BARE, INSIDE],
                0.36,
                [19.6, EAVES],
                vec![door(5.0 - v0 - 0.36 + 0.55)],
            ));
            all.push(wall(
                &GATE,
                [u0, v1 - 0.36],
                [u0, v0 + 0.36],
                [OUTSIDE, INSIDE],
                0.36,
                [19.6, EAVES],
                vec![side(5.8)],
            ));
        } else {
            all.push(wall(
                &GATE,
                [u1, v0 + 0.36],
                [u1, v1 - 0.36],
                [OUTSIDE, INSIDE],
                0.36,
                [19.6, EAVES],
                vec![side(2.0), side(4.6)],
            ));
            all.push(wall(
                &GATE,
                [u0, v1 - 0.36],
                [u0, v0 + 0.36],
                [BARE, INSIDE],
                0.36,
                [19.6, EAVES],
                vec![door(v1 - 0.36 - 5.0)],
            ));
        }
    }
    // The wall between the office and the room behind it.
    all.push(wall(
        &GATE,
        [LEFT[0] + 0.36, PARTED - 0.35],
        [LEFT[2] - 0.36, PARTED - 0.35],
        [INSIDE; 2],
        0.14,
        [FLOOR - 0.04, CEILING + 0.03],
        vec![(
            1.0,
            1.12,
            [0.0, 2.1],
            leaf("riverside_gate_back", "Meeting room", Mat::Pine, 0),
        )],
    ));
    all
}

pub fn build(m: &mut Model) {
    let site = &*GATE;
    for (r, mat) in [(LEFT, Mat::OakFloor), (RIGHT, Mat::OakFloor)] {
        m.floor(
            site.plan([r[0] + 0.02, r[1] + 0.02, r[2] - 0.02, r[3] - 0.02]),
            FLOOR,
            0.3,
            mat,
            Mat::Concrete,
        );
    }
    m.floor(
        site.plan([HALL[0] - 0.02, HALL[1] - 0.06, HALL[2] + 0.02, HALL[3] + 0.06]),
        FLOOR,
        0.3,
        Mat::RedPaver,
        Mat::Concrete,
    );
    // The terrace, up to the wings and the hall, and the landing at the back.
    let [u0, v0, u1, _] = TERRACE;
    m.floor(site.plan([u0, v0, u1, LEFT[1]]), OUT, 0.5, Mat::RedPaver, Mat::RedBrick);
    m.floor(
        site.plan([LEFT[2], LEFT[1], u1, RIGHT[1]]),
        OUT,
        0.5,
        Mat::RedPaver,
        Mat::RedBrick,
    );
    m.floor(
        site.plan([LEFT[2], RIGHT[1], RIGHT[0], HALL[1] - 0.06]),
        OUT,
        0.5,
        Mat::RedPaver,
        Mat::RedBrick,
    );
    m.floor(
        site.plan([LEFT[2], HALL[3] + 0.06, RIGHT[0], HALL[3] + 1.5]),
        21.2,
        0.5,
        Mat::RedPaver,
        Mat::RedBrick,
    );
    // The steps up to it, between two cheeks with stone on them, and the ramp at the right.
    let foot = map::ground(site.at(9.8, -5.0));
    outdoors::steps(
        m,
        site.at(9.8, -4.75),
        site.at(9.8, v0),
        1.9,
        [foot, OUT],
        Mat::RedBrick,
    );
    for u in [8.68, 10.92] {
        m.solid(
            Mat::RedBrick,
            site.plan([u - 0.16, -4.6, u + 0.16, v0 + 0.02]),
            foot - 0.4,
            foot + 0.5,
        );
        m.solid(
            Mat::RedBrick,
            site.plan([u - 0.16, -3.7, u + 0.16, v0 + 0.02]),
            foot + 0.5,
            OUT + 0.14,
        );
        m.show(
            Mat::Stone,
            site.plan([u - 0.2, -4.66, u + 0.2, -3.7]),
            foot + 0.5,
            foot + 0.58,
        );
        m.show(
            Mat::Stone,
            site.plan([u - 0.2, -3.74, u + 0.2, v0 - 0.05]),
            OUT + 0.14,
            OUT + 0.22,
        );
    }
    m.ramp(
        site.at(RAMP[0], RAMP[1]),
        site.at(RAMP[0], v0),
        RAMP[2],
        map::ground(site.at(RAMP[0], RAMP[1])) + 0.02,
        OUT,
        0.5,
        Mat::Concrete,
        Mat::Concrete,
    );
    // The low wall round the terrace, with stone on it, open at the steps, at the ramp and at the walk.
    for (r, stone) in LOW_WALLS.map(|r| (r, [r[0] - 0.05, r[1] - 0.05, r[2] + 0.05, r[3] + 0.05])) {
        m.solid(Mat::RedBrick, site.plan(r), 19.6, OUT + 0.42);
        m.show(Mat::Stone, site.plan(stone), OUT + 0.42, OUT + 0.5);
    }
    m.solid(Mat::RedBrick, site.plan(ADDED), 19.4, 22.5);
}

/// The ramp: its middle, its foot and its width.
const RAMP: [f32; 3] = [15.0, -12.6, 1.5];
const LOW_WALLS: [[f32; 4]; 5] = [
    [5.42, -1.36, 5.7, 0.28],
    [5.42, -2.9, 8.52, -2.62],
    [11.08, -2.9, 13.83, -2.62],
    [15.9, -2.9, 18.2, -2.62],
    [17.92, -2.62, 18.2, 1.2],
];

/// The glass before and behind the hall: panes from the floor up between dark bars, with a door in the middle.
pub fn glass() -> Vec<Run> {
    let dark = Side {
        wall: DARK,
        trim: DARK,
        kind: Kind::Plain,
        floor: None,
    };
    let long = HALL[2] - HALL[0];
    let front = [(0.56, 0.96), (1.6, 0.92), (long - 1.6, 0.92), (long - 0.56, 0.96)];
    let make = |a: [f32; 2], b: [f32; 2], id: &'static str| {
        let mut holes: Vec<_> = front
            .iter()
            .flat_map(|&(at, wide)| {
                [
                    (at, wide, [0.06, 2.1], Fill::Glass(1)),
                    (at, wide, [2.2, 2.82], Fill::Glass(1)),
                ]
            })
            .collect();
        holes.push((
            long / 2.0,
            1.12,
            [0.0, 2.1],
            Fill::Door(Leaf {
                id,
                label: "Riverside Cemetery gate house",
                mat: Mat::Metal,
                panes: 1,
                back: true,
                left: true,
                open: false,
            }),
        ));
        holes.push((long / 2.0, 1.12, [2.2, 2.82], Fill::Glass(1)));
        wall(&GATE, a, b, [dark; 2], 0.1, [FLOOR - 0.04, CEILING + 0.03], holes)
    };
    vec![
        make([HALL[0], HALL[1]], [HALL[2], HALL[1]], "riverside_gate_front"),
        make([HALL[2], HALL[3]], [HALL[0], HALL[3]], "riverside_gate_rear"),
    ]
}

pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    [(LEFT, 26.4), (RIGHT, 26.4), (HALL, 26.0)]
        .map(|(r, top)| (GATE.plan(r), 19.8, top))
        .to_vec()
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    let site = &*GATE;
    // The drive to the terrace with its strip of brick, the walk round the left wing and the beds.
    s.lay(tile, Mat::Concrete, &site.plan([5.6, -12.5, 14.0, -4.4]), 3);
    s.lay(tile, Mat::RedPaver, &site.plan([9.4, -9.2, 11.1, -4.5]), 4);
    s.lay(tile, Mat::Mulch, &site.plan([11.2, -4.35, 14.1, -2.95]), 4);
    s.lay(tile, Mat::Mulch, &site.plan([6.2, -4.35, 8.4, -2.95]), 4);
    s.lay(
        tile,
        Mat::Mulch,
        &site.outline(&[
            [16.0, -10.5],
            [19.0, -9.0],
            [20.4, -3.0],
            [18.4, 0.8],
            [18.4, -3.1],
            [16.0, -3.1],
        ]),
        3,
    );
    s.lay(
        tile,
        Mat::Mulch,
        &site.outline(&[[-3.2, 4.0], [1.8, 0.3], [1.8, -0.6], [-2.2, 1.2], [-4.4, 4.0]]),
        3,
    );
    s.lay(
        tile,
        Mat::RedPaver,
        &wound(vec![
            [-1326.4, -391.0],
            [-1324.2, -390.4],
            [-1323.6, -393.8],
            [-1325.9, -393.9],
        ]),
        4,
    );
}

/// The walk from the terrace round the left wing to the pavement of Madison Street.
const WALK: [[f32; 2]; 7] = [
    [5.4, -2.15],
    [2.85, -2.1],
    [0.3, -0.95],
    [-1.85, 0.85],
    [-3.35, 3.35],
    [-4.05, 6.2],
    [-4.15, 8.9],
];

const HALF: f32 = 0.72;

/// The two edges of that walk, the one with the fence first, and its height at each place.
fn walk_edges() -> Vec<([[f32; 2]; 2], f32)> {
    let line = WALK.map(Vec2::from);
    let long: Vec<f32> = line
        .iter()
        .scan((0.0, line[0]), |(sum, from), &p| {
            *sum += from.distance(p);
            *from = p;
            Some(*sum)
        })
        .collect();
    let foot = map::ground(GATE.at(WALK[6][0], WALK[6][1])) + 0.02;
    let edge = (0..line.len()).map(|i| {
        let (before, after) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let out = if i == 0 {
            Vec2::NEG_Y
        } else {
            (after - before).normalize().perp()
        };
        (
            [(line[i] + out * HALF).into(), (line[i] - out * HALF).into()],
            OUT + (foot - OUT) * long[i] / long[line.len() - 1],
        )
    });
    edge.collect()
}

/// Its concrete, the brick walls that hold it with stone on the outer one, and the fence.
fn walk(s: &mut Scene, site: &Site) {
    let pieces = walk_edges();
    for w in pieces.windows(2) {
        let [(a, y0), (b, y1)] = [w[0], w[1]];
        site.slope(
            s,
            [M(Mat::Concrete), M(Mat::Concrete)],
            &[
                [a[0][0], y0, a[0][1]],
                [b[0][0], y1, b[0][1]],
                [b[1][0], y1, b[1][1]],
                [a[1][0], y0, a[1][1]],
            ],
        );
        for (k, up) in [(0, 0.22), (1, -0.01)] {
            let (p, q) = (site.p3(a[k][0], y0, a[k][1]), site.p3(b[k][0], y1, b[k][1]));
            let deep = 1.3;
            beam(
                s,
                M(Mat::RedBrick),
                p + Vec3::Y * (up - deep / 2.0),
                q + Vec3::Y * (up - deep / 2.0),
                [0.24, deep],
            );
            if k == 0 {
                beam(
                    s,
                    M(Mat::Stone),
                    p + Vec3::Y * (up + 0.04),
                    q + Vec3::Y * (up + 0.04),
                    [0.32, 0.08],
                );
            }
        }
    }
    for k in [0, 1] {
        let line: Vec<[f32; 3]> = pieces.iter().map(|(e, y)| [e[k][0], *y, e[k][1]]).collect();
        graves::iron(s, site, &line);
    }
}

pub fn paved(p: Vec2) -> bool {
    let site = &*GATE;
    let [u, v] = [site.0.u, site.0.v].map(|way| (p - site.0.origin).dot(way));
    (2.0..18.4).contains(&u) && (-12.6..9.0).contains(&v)
}

/// The timbers over the brick of one gable: `v` of its wall and which way it looks.
fn gable(s: &mut Scene, f: Face, [a, b]: [f32; 2]) {
    let middle = (a + b) / 2.0;
    let half = (b - a) / 2.0;
    let roof = |u: f32| EAVES + (RIDGE - EAVES) * (1.0 - (u - middle).abs() / (half + 0.35)) - 0.1;
    let mut strip = |u: [f32; 2], y: [f32; 2], d: f32| slab(s, TIMBER, f, u, y, [-0.02, d]);
    // Level timbers at the sill, over the windows, at the eaves and twice in the gable.
    let top = FLOOR + FRONT_WINDOWS[1] + 0.18;
    for y in [FLOOR + 0.5, top, EAVES + 0.42, EAVES + 1.3] {
        let reach =
            ((RIDGE - 0.25 - y) / (RIDGE - EAVES) * (half + 0.35)).min(half) - if y > EAVES { 0.05 } else { 0.0 };
        strip([middle - reach, middle + reach], [y - 0.055, y + 0.055], 0.045);
    }
    for u in [a + 0.06, b - 0.06] {
        strip([u - 0.06, u + 0.06], [FLOOR - 0.3, EAVES - 0.1], 0.04);
    }
    for u in [-1.44, -0.48, 0.48, 1.44].map(|d| middle + d) {
        strip([u - 0.055, u + 0.055], [top + 0.05, roof(u)], 0.04);
        strip(
            [u - 0.055, u + 0.055],
            [FLOOR - 0.3, FLOOR + FRONT_WINDOWS[0] - 0.02],
            0.04,
        );
        strip(
            [u - 0.075, u + 0.075],
            [FLOOR + FRONT_WINDOWS[0] - 0.02, top - 0.05],
            0.05,
        );
    }
    // The board under the edge of the roof, cut in bows.
    let slope = ((RIDGE - EAVES) / (half + 0.35)).atan();
    for side in [-1.0, 1.0] {
        let at = |t: f32, down: f32| {
            [
                middle + side * (half + 0.33) * (1.0 - t),
                EAVES + (RIDGE - EAVES) * t - 0.02 - down,
            ]
        };
        prism(
            s,
            TIMBER,
            f,
            &[at(0.0, 0.0), at(0.0, 0.22), at(1.0, 0.22), at(1.0, 0.0)],
            [0.27, 0.33],
        );
        for i in 0..7 {
            let t = 0.07 + 0.135 * i as f32;
            let [u, y] = at(t, 0.215);
            let bow: Vec<[f32; 2]> = circle(0.0, 0.0, 0.15, PI, TAU, 6)
                .into_iter()
                .map(|[x, h]| {
                    let (sin, cos) = (-side * slope).sin_cos();
                    [u + x * cos - h * sin, y + x * sin + h * cos]
                })
                .collect();
            prism(s, TIMBER, f, &bow, [0.275, 0.325]);
            disc(s, DARK, f, [u, y + 0.05], 0.035, 0.334);
        }
    }
}

pub fn draw(s: &mut Scene) {
    let site = &*GATE;
    // The roofs, first of the wings and then between them.
    for r in [LEFT, RIGHT] {
        site.gable(
            s,
            [SHINGLES, TIMBER, BRICK],
            [r[0] - 0.35, r[1] - 0.35, r[2] + 0.35, r[3] + 0.35],
            true,
            [EAVES - 0.02, RIDGE],
            0.35,
        );
        gable(s, site.facing(r[1]), [r[0], r[2]]);
        gable(s, site.behind(r[3]), [-r[2], -r[0]]);
        let (u, under) = ([r[0] + 0.3, r[2] - 0.3], CEILING);
        site.level(
            s,
            BOARDS,
            &[
                [u[0], r[1] + 0.3],
                [u[1], r[1] + 0.3],
                [u[1], r[3] - 0.3],
                [u[0], r[3] - 0.3],
            ],
            under,
            false,
        );
        for side in [r[0], r[2]] {
            // Gutters along the eaves, and their pipes.
            let out = if side == r[0] { -0.4 } else { 0.4 };
            let outer = (side == r[0]) == (r == LEFT);
            if outer {
                site.cuboid(
                    s,
                    C(0x4b5a50),
                    [side + out - 0.06, side + out + 0.06],
                    [EAVES - 0.14, EAVES - 0.03],
                    [r[1] - 0.3, r[3] + 0.3],
                );
            }
        }
    }
    let (near, far, ridge) = (1.9, 8.1, 26.9);
    let (a, b) = (LEFT[2] - 0.05, RIGHT[0] + 0.05);
    let low = EAVES - 0.12;
    // Its slopes run on to where they meet those of the wings.
    let meet = |y: f32, way: f32| {
        if way < 0.0 {
            let half = (LEFT[2] - LEFT[0]) / 2.0 + 0.35;
            (LEFT[0] + LEFT[2]) / 2.0 + half * (1.0 - (y - EAVES) / (RIDGE - EAVES))
        } else {
            let half = (RIGHT[2] - RIGHT[0]) / 2.0 + 0.35;
            (RIGHT[0] + RIGHT[2]) / 2.0 - half * (1.0 - (y - EAVES) / (RIDGE - EAVES))
        }
    };
    for edge in [near, far] {
        let corners = [
            [a.max(meet(low, -1.0) - 0.4), low, edge],
            [b.min(meet(low, 1.0) + 0.4), low, edge],
            [meet(ridge, 1.0) + 0.05, ridge, 5.0],
            [meet(ridge, -1.0) - 0.05, ridge, 5.0],
        ];
        site.slope(s, [SHINGLES, TIMBER], &corners);
        site.cuboid(
            s,
            C(0x4b5a50),
            [a + 0.4, b - 0.4],
            [low - 0.1, low + 0.01],
            [edge - 0.06, edge + 0.06],
        );
    }
    site.level(
        s,
        BOARDS,
        &[
            [HALL[0], near + 0.1],
            [HALL[2], near + 0.1],
            [HALL[2], far - 0.1],
            [HALL[0], far - 0.1],
        ],
        CEILING,
        false,
    );
    // The wide flat arch before the glass, on posts with brackets.
    for (f, v, flip) in [(site.facing(2.35), 2.35, 1.0), (site.behind(7.65), 7.65, -1.0)] {
        let ends = [HALL[0] + 0.22, HALL[2] - 0.22];
        let [u0, u1] = if flip > 0.0 { ends } else { [-ends[1], -ends[0]] };
        house::arch_board(s, [TIMBER, TIMBER], f, [u0, u1], [CEILING - 0.62, 0.42, CEILING + 0.02]);
        for u in ends {
            site.cuboid(
                s,
                TIMBER,
                [u - 0.09, u + 0.09],
                [OUT - 0.1, CEILING + 0.01],
                [v - 0.09, v + 0.09],
            );
        }
        house::lantern(
            s,
            site.p3(9.8, CEILING - 1.0, if flip > 0.0 { 2.6 } else { 7.4 }),
            CEILING,
        );
    }
    added(s, site);
    rails(s, site);
    reception(s, site);
    halls(s, site);
    planting(s, site);
}

fn added(s: &mut Scene, site: &Site) {
    let [u0, v0, u1, v1] = ADDED;
    site.slope(
        s,
        [C(0x9a9b98), TIMBER],
        &[
            [u0 - 0.2, 22.55, v0 - 0.2],
            [u1, 22.9, v0 - 0.2],
            [u1, 22.9, v1 + 0.2],
            [u0 - 0.2, 22.55, v1 + 0.2],
        ],
    );
    let y = map::ground(site.at(u0 - 0.5, 5.8));
    let f = site.left(u0);
    slab(s, TIMBER, f, [-6.35, -5.25], [y, y + 2.12], [-0.02, 0.03]);
    slab(s, C(0x6b5236), f, [-6.25, -5.35], [y + 0.04, y + 2.03], [0.0, 0.045]);
    slab(s, M(Mat::Metal), f, [-5.52, -5.46], [y + 0.98, y + 1.06], [0.04, 0.09]);
    // The machine that cools the house, seen white beside it on the aerial photo.
    let y = map::ground(site.at(-1.4, 8.2));
    site.cuboid(s, C(0xd5d6d2), [-1.85, -0.95], [y - 0.05, y + 0.85], [7.75, 8.6]);
    drum(
        s,
        C(0x3b3d3e),
        [site.at(-1.4, 8.18).x, site.at(-1.4, 8.18).y],
        (y + 0.85, 0.34),
        (y + 0.87, 0.33),
        14,
        0.0,
    );
}

fn rails(s: &mut Scene, site: &Site) {
    let [at, foot, wide] = RAMP;
    let y = |v: f32| {
        let low = map::ground(site.at(at, foot)) + 0.02;
        low + (OUT - low) * ((v - foot) / (-2.9 - foot)).clamp(0.0, 1.0)
    };
    for u in [at - wide / 2.0, at + wide / 2.0] {
        graves::iron(s, site, &[[u, y(foot), foot], [u, y(-6.0), -6.0], [u, OUT, -2.9]]);
    }
    let foot = map::ground(site.at(9.8, -5.0));
    for u in [8.68, 10.92] {
        let ends = [site.p3(u, foot + 0.95, -4.6), site.p3(u, OUT + 0.9, -2.95)];
        beam(s, DARK, ends[0], ends[1], [0.045, 0.045]);
        for (p, low) in [(ends[0], foot + 0.55), (ends[1], OUT + 0.2)] {
            block(
                s,
                DARK,
                p.with_y((p.y + low) / 2.0),
                Vec3::X,
                vec3(0.04, p.y - low, 0.04),
            );
        }
    }
    // The brick wall that holds the ramp, on the side of the drive, with stone on it, and the one along the walk on the other side.
    let u = at - wide / 2.0 - 0.09;
    let wall = |s: &mut Scene, ink: Ink, d: [f32; 2], over: [f32; 2]| {
        prism(
            s,
            ink,
            site.right(u),
            &[
                [RAMP[1], y(RAMP[1]) + over[0]],
                [-2.92, OUT + over[0]],
                [-2.92, OUT + over[1]],
                [RAMP[1], y(RAMP[1]) + over[1]],
            ],
            d,
        )
    };
    wall(s, M(Mat::RedBrick), [-0.26, 0.0], [-1.3, 0.3]);
    wall(s, M(Mat::Stone), [-0.31, 0.05], [0.3, 0.38]);
    walk(s, site);
}

/// The boards of the reception room: low on its walls, and overhead round a turned boss in eight parts.
fn reception(s: &mut Scene, site: &Site) {
    for r in [LEFT, RIGHT] {
        let [u0, v0, u1, v1] = [r[0] + 0.36, r[1] + 0.36, r[2] - 0.36, r[3] - 0.36];
        let door = 5.0 + if r == LEFT { 0.55 } else { 0.0 };
        let hall = if r == LEFT { u1 } else { u0 };
        // Boards with beads up to the sills, but not where the door is.
        for (f, a, b) in [
            (site.behind(v0), -u1, -u0),
            (site.facing(v1), u0, u1),
            (site.right(u0), v0, v1),
            (site.left(u1), -v1, -v0),
        ] {
            let to_hall =
                f.out.dot(site.turned(Vec2::X)).abs() > 0.5 && (f.at - site.p3(hall, 0.0, 0.0)).length() < 0.1;
            let parts = if to_hall {
                let d = if a < 0.0 { -door } else { door };
                vec![[a, d - 0.66], [d + 0.66, b]]
            } else {
                vec![[a, b]]
            };
            for [a, b] in parts {
                if r == LEFT && !to_hall && (b - a) > 6.0 {
                    continue;
                }
                slab(s, BOARDS, f, [a, b], [FLOOR + 0.1, FLOOR + 0.62], [-0.01, 0.014]);
                slab(s, C(0xf0ece0), f, [a, b], [FLOOR + 0.62, FLOOR + 0.67], [-0.01, 0.035]);
                let count = ((b - a) / 0.16) as usize;
                for i in 1..count {
                    let u = a + (b - a) * i as f32 / count as f32;
                    slab(
                        s,
                        C(0xa99c7e),
                        f,
                        [u - 0.006, u + 0.006],
                        [FLOOR + 0.11, FLOOR + 0.61],
                        [0.0, 0.017],
                    );
                }
            }
        }
    }
    // Round the door to the hall, blocks with a ring at the two upper corners.
    for (f, at) in [(site.right(RIGHT[0] + 0.36), 5.0), (site.left(LEFT[2] - 0.36), -5.55)] {
        for side in [-0.62, 0.62] {
            slab(
                s,
                C(0xf0ece0),
                f,
                [at + side - 0.07, at + side + 0.07],
                [FLOOR + 2.1, FLOOR + 2.24],
                [-0.01, 0.045],
            );
            disc(s, C(0xc9bfa5), f, [at + side, FLOOR + 2.17], 0.045, 0.05);
            disc(s, C(0xf0ece0), f, [at + side, FLOOR + 2.17], 0.02, 0.056);
        }
    }
    let middle = [(RIGHT[0] + RIGHT[2]) / 2.0, (RIGHT[1] + RIGHT[3]) / 2.0];
    let r = 2.1;
    let ring: Vec<Vec3> = (0..8)
        .map(|i| {
            let a = (i as f32 + 0.5) * TAU / 8.0;
            site.p3(middle[0] + r * a.cos(), CEILING - 0.03, middle[1] + r * a.sin())
        })
        .collect();
    let centre = site.p3(middle[0], CEILING - 0.03, middle[1]);
    for i in 0..8 {
        beam(s, C(0xb8a882), centre, ring[i], [0.09, 0.07]);
        beam(s, C(0xb8a882), ring[i], ring[(i + 1) % 8], [0.09, 0.07]);
    }
    lathe(
        s,
        C(0xb8a882),
        [centre.x, centre.z],
        &[
            (CEILING - 0.34, 0.02),
            (CEILING - 0.27, 0.07),
            (CEILING - 0.2, 0.05),
            (CEILING - 0.12, 0.14),
            (CEILING, 0.17),
        ],
        12,
        0.0,
    );
    for (u, v) in [((LEFT[0] + LEFT[2]) / 2.0, 2.4), ((LEFT[0] + LEFT[2]) / 2.0, 6.4)] {
        site.cuboid(
            s,
            M(Mat::SignGlow),
            [u - 0.6, u + 0.6],
            [CEILING - 0.09, CEILING - 0.005],
            [v - 0.15, v + 0.15],
        );
    }
    for side in [-1.1, 1.1] {
        let p = site.at(middle[0], middle[1] + side);
        drum(
            s,
            M(Mat::SignGlow),
            [p.x, p.y],
            (CEILING - 0.1, 0.12),
            (CEILING - 0.005, 0.18),
            12,
            0.0,
        );
    }
    // Pictures of the cemetery, as plain shapes.
    let f = site.left(RIGHT[2] - 0.36);
    slab(
        s,
        C(0x5a3b28),
        f,
        [-5.35, -4.35],
        [FLOOR + 1.35, FLOOR + 2.05],
        [-0.01, 0.03],
    );
    slab(
        s,
        C(0x8c9a7b),
        f,
        [-5.28, -4.42],
        [FLOOR + 1.42, FLOOR + 1.98],
        [0.0, 0.034],
    );
}

fn halls(s: &mut Scene, site: &Site) {
    // The timbers on the brick walls beside the hall.
    for (f, flip) in [(site.right(LEFT[2]), 1.0), (site.left(RIGHT[0]), -1.0)] {
        let door: f32 = if flip > 0.0 { 5.55 } else { -5.0 };
        for v in [2.75, 3.6, 7.25] {
            let u = v * flip;
            if (u - door).abs() > 0.8 {
                slab(s, TIMBER, f, [u - 0.055, u + 0.055], [FLOOR, CEILING], [-0.02, 0.04]);
            }
        }
        let [a, b] = if flip > 0.0 { [3.12, 6.88] } else { [-6.88, -3.12] };
        slab(s, TIMBER, f, [a, b], [FLOOR + 2.36, FLOOR + 2.47], [-0.02, 0.036]);
    }
    house::lantern(s, site.p3(9.8, CEILING - 0.85, 5.0), CEILING);
}

fn planting(s: &mut Scene, site: &Site) {
    for (u, v, half, leaf) in SHRUBS {
        graves::bush(s, site.at(u, v), half, leaf);
    }
    // The clipped hedge that bends round the lawn by the street.
    for (a, b) in outdoors::pieces(&HEDGE.map(Vec2::from), 0.9) {
        graves::bush(s, (a + b) / 2.0, [0.95, 0.55], Mat::Green);
    }
}

#[rustfmt::skip]
const SHRUBS: [(f32, f32, [f32; 2], Mat); 14] = [
    (6.9, -3.6, [0.45, 0.4], Mat::FreshLeaf), (7.8, -3.6, [0.45, 0.4], Mat::FreshLeaf), (11.9, -3.6, [0.5, 0.42], Mat::FreshLeaf), (12.8, -3.6, [0.5, 0.42], Mat::FreshLeaf),
    (13.6, -3.7, [0.42, 0.38], Mat::FreshLeaf), (17.0, -4.2, [0.55, 0.45], Mat::FreshLeaf), (18.2, -4.6, [0.55, 0.45], Mat::FreshLeaf), (19.2, -2.4, [0.6, 0.6], Mat::RedLeaf),
    (17.4, -6.6, [0.3, 0.25], Mat::Sage), (18.6, -7.0, [0.3, 0.25], Mat::Sage), (0.4, 0.3, [0.5, 0.45], Mat::DarkLeaf), (-0.8, 1.5, [0.55, 0.5], Mat::DarkLeaf),
    (-2.0, 3.0, [0.5, 0.5], Mat::OrangeLeaf), (0.9, 1.9, [0.5, 0.55], Mat::DarkLeaf),
];
const HEDGE: [[f32; 2]; 8] = [
    [-1335.8, -370.9],
    [-1334.0, -371.3],
    [-1330.6, -370.6],
    [-1326.0, -370.4],
    [-1322.0, -370.5],
    [-1319.3, -371.8],
    [-1317.7, -373.6],
    [-1317.3, -375.4],
];
