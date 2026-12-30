//! The way in at the north door with the broad stair up to the hall, and the curved stair in the turret.

use super::porches::WAY;
use super::rooms::{MAIN, UPPER, YELLOW};
use super::*;
use crate::city::world::{
    kit::wound,
    runs::{Fill, Hole, Kind, Leaf, Run, Side},
};

const PLASTER: Ink = C(0xefe9d8);
const TRIM: Ink = C(0xf3f0e6);
const RAIL: Ink = C(0x3a2216);
const CEILING: f32 = CELLAR + 13.85;

/// The middle of the turret, and how far its inner walls and the edge of the well are from there.
const MIDDLE: [f32; 2] = [-0.6, 18.4];
const INNER: f32 = 2.6;
const WELL: f32 = 1.15;
/// How far one goes from the middle of the well, on the stairs.
const LINE: f32 = 1.9;
/// The place before the turret: its walls at the sides, the wall of the hall, and where the turret's own walls begin.
const EAST: f32 = -3.45;
const WEST: f32 = 2.25;
const BACK: f32 = 15.6;
const OUT: f32 = 18.7;

/// Up along the east side, round the south, and back along the west side. `leg` is how long it goes straight at each end.
struct Flight {
    leg: f32,
    y: [f32; 2],
    risers: usize,
}
const FLIGHTS: [Flight; 2] = [
    Flight {
        leg: 0.1,
        y: [CELLAR, MAIN],
        risers: 22,
    },
    Flight {
        leg: 1.07,
        y: [MAIN, UPPER],
        risers: 30,
    },
];

fn at(u: f32, v: f32) -> Vec2 {
    vec2(porches::DOOR - u, NORTH_BAY[1] + v)
}
fn p3([u, v]: [f32; 2], y: f32) -> Vec3 {
    let p = at(u, v);
    Vec3::new(p.x, y, p.y)
}
fn outline(corners: &[[f32; 2]]) -> Vec<[f32; 2]> {
    wound(corners.iter().map(|&[u, v]| at(u, v).into()).collect())
}
fn plan([u0, v0, u1, v1]: [f32; 4]) -> Vec<[f32; 2]> {
    outline(&[[u0, v0], [u1, v0], [u1, v1], [u0, v1]])
}

impl Flight {
    fn long(&self) -> f32 {
        LINE * PI + self.leg * 2.0
    }
    fn rise(&self) -> f32 {
        (self.y[1] - self.y[0]) / self.risers as f32
    }
    /// The place so far along, and so far from the middle of the well.
    fn place(&self, along: f32, r: f32) -> [f32; 2] {
        let [u, v] = MIDDLE;
        let round = (along - self.leg).clamp(0.0, LINE * PI) / LINE;
        let straight = (self.leg - along).max(along - self.leg - LINE * PI).max(0.0);
        [u - r * round.cos(), v + r * round.sin() - straight]
    }
    /// The place so far along at the outer wall.
    fn edge(&self, along: f32) -> [f32; 2] {
        let round = (along - self.leg).clamp(0.0, LINE * PI) / LINE;
        if self.place(along, WEST - MIDDLE[0])[1] < OUT {
            return self.place(along, WEST - MIDDLE[0] - 0.012);
        }
        let off = (round + FRAC_PI_8).rem_euclid(FRAC_PI_4) - FRAC_PI_8;
        self.place(along, INNER / off.cos())
    }
    /// From and to along the way, and the height, of each tread.
    fn treads(&self) -> impl Iterator<Item = ([f32; 2], f32)> + '_ {
        let n = self.risers - 1;
        let each = self.long() / n as f32;
        (0..n).map(move |k| {
            (
                [k as f32 * each, (k + 1) as f32 * each],
                self.y[0] + self.rise() * (k + 1) as f32,
            )
        })
    }
    fn piece(&self, [a, b]: [f32; 2]) -> Vec<[f32; 2]> {
        outline(&[self.place(a, WELL), self.edge(a), self.edge(b), self.place(b, WELL)])
    }
}

/// The lowest floor of the turret and of what is before it.
pub fn floor() -> Vec<[f32; 2]> {
    inside(0.0)
}
/// The same, so far from the walls.
fn inside(by: f32) -> Vec<[f32; 2]> {
    let [u, v] = MIDDLE;
    let (far, near) = (WEST - u, (WEST - u) * FRAC_PI_8.tan());
    outline(&[
        [EAST + by, BACK],
        [WEST - by, BACK],
        [WEST - by, v + near],
        [u + near, v + far - by],
        [u - near, v + far - by],
        [EAST + by, v + near],
    ])
}

/// The door in the porch, and the walls of the turret with its windows.
static RUNS: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let side = |ink: Ink| Side {
        wall: ink,
        trim: TRIM,
        kind: Kind::Plain,
        floor: None,
    };
    let run =
        |a: [f32; 2], b: [f32; 2], inks: [Ink; 2], thick: [f32; 2], [foot, high]: [f32; 2], holes: Vec<Hole>| Run {
            a: at(a[0], a[1]),
            b: at(b[0], b[1]),
            sides: inks.map(side),
            thick,
            foot,
            high,
            crown: Vec::new(),
            lights: Vec::new(),
            base: None,
            holes,
        };
    let leaf = Leaf {
        id: "godsey_front_left",
        label: "Front door",
        mat: Mat::Cream,
        panes: 0,
        back: true,
        left: true,
        open: false,
    };
    let door = Hole {
        at: [0.03, WAY * 2.0 - 0.03],
        y: [grounds::SILL, grounds::SILL + 2.36],
        fill: Fill::Pair(leaf, "godsey_front_right"),
    };
    let mut all = vec![run(
        [-WAY, -1.885],
        [WAY, -1.885],
        [WHITE, WHITE],
        [0.04, 0.05],
        [grounds::SILL - 0.05, grounds::SILL + 2.42],
        vec![door],
    )];
    let [u, v] = MIDDLE;
    let (far, near) = (WEST - u, (WEST - u) * FRAC_PI_8.tan());
    let line = [
        [WEST, OUT - 0.02],
        [WEST, v + near],
        [u + near, v + far],
        [u - near, v + far],
        [EAST, v + near],
        [EAST, OUT - 0.02],
    ];
    for (i, w) in line.windows(2).enumerate() {
        // They climb with the stair, so that each side has them at other heights.
        let holes = if i == 0 || i == 4 {
            Vec::new()
        } else {
            let drop = if i == 2 { 0.0 } else { 0.7 };
            [40.95, 45.15]
                .map(|y| Hole {
                    at: [near - 0.42, near + 0.42],
                    y: [y - drop, y - drop + 2.65 - 0.588],
                    fill: Fill::Glass(2),
                })
                .to_vec()
        };
        all.push(run(w[0], w[1], [BRICK, YELLOW], [0.05, 0.2], [FOOT, OVER], holes));
    }
    all
});

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let sill = grounds::SILL;
    // The way in, and the landing behind it.
    m.floor(plan([-WAY, -1.92, WAY, 0.3]), sill, 0.1, Mat::RedPaver, Mat::Trim);
    m.show(Mat::Concrete, plan([-WAY, -1.9, WAY, 0.24]), 34.9, sill - 0.1);
    m.solid(Mat::Trim, plan([-2.62, 0.24, 2.62, 2.2]), CELLAR, sill - 0.1);
    m.floor(plan([-2.62, 0.3, 2.62, 2.2]), sill, 0.1, Mat::Bark, Mat::Trim);
    outdoors::steps(&mut m, at(0.0, 2.2), at(0.0, 6.5), 2.9, [sill, MAIN - 0.003], Mat::Bark);
    m.solid(Mat::Trim, plan([-1.43, 2.21, 1.43, 6.49]), CELLAR, sill - 0.02);
    for u in [-2.04, 2.04] {
        outdoors::steps(
            &mut m,
            at(u, 3.65),
            at(u, 2.2),
            1.12,
            [CELLAR, sill - 0.003],
            Mat::Slate,
        );
    }
    // The floors round the well.
    let [u, v] = MIDDLE;
    let (east, west) = (EAST + 0.01, WEST - 0.01);
    m.floor(floor(), CELLAR, 0.2, Mat::Slate, Mat::Trim);
    m.floor(plan([east, BACK, west, 17.4]), MAIN, 0.35, Mat::Bark, Mat::Trim);
    m.floor(
        plan([u + WELL, 17.4, west, v - FLIGHTS[0].leg]),
        MAIN,
        0.35,
        Mat::Bark,
        Mat::Trim,
    );
    m.floor(
        plan([east, BACK, west, v - FLIGHTS[1].leg]),
        UPPER,
        0.5,
        Mat::Bark,
        Mat::Trim,
    );
    m.floor(inside(0.06), CEILING + 0.05, 0.05, Mat::Trim, Mat::Trim);
    for y in [CELLAR, MAIN, UPPER] {
        m.floor(
            plan([-1.54, BACK - 0.36, 0.64, BACK + 0.02]),
            y + 0.004,
            0.1,
            Mat::Bark,
            Mat::Trim,
        );
    }
    for flight in &FLIGHTS {
        for (p, y) in flight.treads() {
            m.floor(flight.piece(p), y, 0.17, Mat::Bark, Mat::Trim);
        }
    }
    for (y, v) in [(CELLAR + 2.7, 16.4), (MAIN + 3.8, 16.4), (UPPER + 3.8, 17.4)] {
        m.light(at(u, v), y, 30_000.0, 8.0);
    }
    // Beside the broad stair, on the lowest floor.
    for u in [-2.1, 2.1] {
        m.light(at(u, 5.4), CELLAR + 2.9, 12_000.0, 5.0);
    }
    // The roof of the low part.
    for b in LOW.iter() {
        m.show(Mat::Trim, b.plan.to_vec(), 39.301, 39.62);
        m.show(Mat::Concrete, b.plan.to_vec(), 39.62, 39.66);
    }
    for run in RUNS.iter() {
        run.build(&mut m);
    }
    m
});

pub fn doors() -> Vec<Door> {
    RUNS.iter().flat_map(Run::doors).collect()
}

/// The rails that are level: from, to and the floor.
fn rails() -> [([f32; 2], [f32; 2], f32); 3] {
    let u = MIDDLE[0];
    [
        ([u - WELL, 17.35], [u + WELL + 0.05, 17.35], MAIN),
        ([u + WELL + 0.05, 17.35], [u + WELL + 0.05, MIDDLE[1] - 0.12], MAIN),
        ([EAST + 0.02, 17.27], [u + WELL + 0.02, 17.27], UPPER),
    ]
}

/// White balusters under a dark hand rail from one place to another, both at floor height.
fn railing(s: &mut Scene, a: Vec3, b: Vec3, count: usize) {
    let along = (b - a).normalize();
    let level = along.with_y(0.0).normalize();
    let up = level.cross(Vec3::Y).cross(along).normalize();
    let up = if up.y < 0.0 { -up } else { up };
    ink(s, RAIL, |batch| {
        batch.tilted_block(
            (a + b) / 2.0 + Vec3::Y * 0.88,
            along,
            up,
            Vec3::new(a.distance(b) + 0.03, 0.06, 0.09),
        )
    });
    for i in 0..count {
        let p = a.lerp(b, (i as f32 + 0.5) / count as f32);
        for (y, high, wide) in [(0.1, 0.2, 0.05), (0.48, 0.56, 0.032), (0.81, 0.1, 0.05)] {
            s.mat(Mat::Trim)
                .block(p + Vec3::Y * y, level, Vec3::new(wide, high, wide));
        }
    }
}

fn newel(s: &mut Scene, place: [f32; 2], y: f32) {
    let p = p3(place, y);
    lathe(
        s,
        RAIL,
        [p.x, p.z],
        &[
            (y, 0.13),
            (y + 0.3, 0.13),
            (y + 0.34, 0.09),
            (y + 0.85, 0.09),
            (y + 0.9, 0.14),
            (y + 1.0, 0.14),
            (y + 1.06, 0.07),
            (y + 1.14, 0.09),
            (y + 1.2, 0.02),
        ],
        8,
        FRAC_PI_8,
    );
}

/// An arch in an opening of the hall: what is between its curve and the top of the opening, and its white edge.
fn archway(s: &mut Scene, v: f32, half: f32, [spring, top]: [f32; 2]) {
    let f = Face::new(p3([0.0, v + 0.09], 0.0), Vec3::Z);
    let curve = |r: f32| arch(0.0, r, spring, r, 8);
    for w in curve(half - 0.1).windows(2) {
        prism(
            s,
            YELLOW,
            f,
            &[w[0], w[1], [w[1][0], top + 0.02], [w[0][0], top + 0.02]],
            [-0.18, 0.0],
        );
    }
    for way in [-1.0, 1.0] {
        let u = [way * (half - 0.1), way * (half + 0.004)];
        slab(
            s,
            TRIM,
            f,
            [u[0].min(u[1]), u[0].max(u[1])],
            [MAIN, spring],
            [-0.19, 0.012],
        );
        slab(
            s,
            TRIM,
            f,
            [u[0].min(way * (half + 0.1)), u[0].max(way * (half + 0.1))],
            [spring - 0.16, spring],
            [-0.23, 0.05],
        );
        prism(
            s,
            YELLOW,
            f,
            &[
                [way * (half - 0.1), spring],
                [way * (half + 0.004), spring],
                [way * (half + 0.004), top + 0.02],
                [way * (half - 0.1), top + 0.02],
            ],
            [-0.18, 0.0],
        );
    }
    band(s, TRIM, f, &curve(half - 0.12), &curve(half + 0.02), [-0.21, 0.03]);
}

pub fn draw(s: &mut Scene) {
    MODEL.draw(s);
    for run in RUNS.iter() {
        run.draw(s);
    }
    for flight in &FLIGHTS {
        let rise = flight.rise();
        for ([a, b], y) in flight.treads() {
            // The smooth underside, and the board that covers the ends of the treads.
            let (low, next) = (y - rise - 0.175, y - 0.175);
            let r = WELL - 0.012;
            let under = [
                p3(flight.place(a, r), low),
                p3(flight.edge(a), low),
                p3(flight.edge(b), next),
                p3(flight.place(b, r), next),
            ];
            sheet3(s, PLASTER, &under, under[0] - Vec3::Y * 900.0);
            let end = [
                p3(flight.place(a, r), low),
                p3(flight.place(b, r), next),
                p3(flight.place(b, r), y + 0.006),
                p3(flight.place(a, r), y + 0.006),
            ];
            sheet3(s, TRIM, &end, p3(flight.place((a + b) / 2.0, 0.0), y));
            railing(
                s,
                p3(flight.place(a, WELL + 0.05), y - rise * 0.5),
                p3(flight.place(b, WELL + 0.05), y + rise * 0.5),
                2,
            );
        }
        newel(s, flight.place(0.0, WELL + 0.05), flight.y[0]);
    }
    for (a, b, y) in rails() {
        railing(
            s,
            p3(a, y),
            p3(b, y),
            (Vec2::from(a).distance(b.into()) / 0.14) as usize,
        );
    }
    for (u, v) in [
        (MIDDLE[0] + WELL + 0.05, 17.35),
        (MIDDLE[0] + WELL + 0.05, MIDDLE[1] - 0.12),
    ] {
        newel(s, [u, v], MAIN);
    }
    newel(s, [MIDDLE[0] + WELL + 0.02, 17.27], UPPER);
    // The broad stair.
    for u in [-1.41, 1.41] {
        railing(s, p3([u, 2.3], grounds::SILL + 0.08), p3([u, 6.45], MAIN - 0.03), 26);
        newel(s, [u, 2.12], grounds::SILL);
        newel(s, [u, 6.55], MAIN);
    }
    archway(s, 7.4, 1.25, [MAIN + 2.3, MAIN + 3.6]);
    archway(s, 11.5, 1.2, [MAIN + 2.3, MAIN + 3.6]);
    // The light over the front door, as one sees it from the hall.
    let f = Face::new(p3([0.0, 0.262], grounds::SILL), Vec3::Z);
    let light = |r: f32| walls::pointed(0.0, r, 2.62, 2.62);
    poly(s, M(Mat::LitWindow), f, &light(1.12)[1..14], 0.004);
    band(s, TRIM, f, &light(1.1)[1..14], &light(1.24)[1..14], [0.0, 0.05]);
    slab(s, TRIM, f, [-1.24, 1.24], [2.52, 2.62], [0.0, 0.06]);
    for (u, v, r) in [(0.0, 3.42, 0.42), (-0.6, 2.95, 0.3), (0.6, 2.95, 0.3)] {
        ring(s, TRIM, f, [u, v], r - 0.07, r + 0.02, [0.004, 0.04]);
        ring(s, TRIM, f, [u, v], 0.07, 0.12, [0.004, 0.04]);
    }
}
