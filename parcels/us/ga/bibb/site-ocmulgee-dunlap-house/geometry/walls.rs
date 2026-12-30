//! The walls with their doors and windows, the roofs, the chimneys and the two porches.

use super::*;

const OUTER: Side = Side {
    wall: WHITE,
    trim: WHITE,
    kind: Kind::Plain,
    floor: None,
};
const INNER: Side = Side {
    wall: PLASTER,
    trim: WHITE,
    kind: Kind::Plain,
    floor: Some(FLOOR),
};
const ROOF: Ink = C(0x8b8e8e);
const EAVE: f32 = FLOOR + 4.05;
const PORCH: f32 = FLOOR - 0.03;
/// The boxed columns of the front porch, along its edge.
const COLUMNS: [f32; 6] = [-6.34, -3.8, -1.24, 1.22, 3.78, 6.32];
const EDGE: f32 = -2.02;
const BACK: [f32; 2] = [10.96, 13.72];

/// A wall between two places, the left and the right end of its front, with its holes by their middles along the line it is on.
struct Line {
    a: [f32; 2],
    b: [f32; 2],
    outer: bool,
    holes: Vec<([f32; 2], [f32; 2], Fill)>,
}

impl Line {
    fn new(a: [f32; 2], b: [f32; 2], outer: bool) -> Self {
        Self {
            a,
            b,
            outer,
            holes: vec![],
        }
    }
    fn hole(mut self, middle: f32, wide: f32, y: [f32; 2], fill: Fill) -> Self {
        self.holes.push(([middle, wide], y.map(|y| FLOOR + y), fill));
        self
    }
    fn door(self, middle: f32, wide: f32, id: &'static str, label: &'static str, panes: usize) -> Self {
        self.hole(
            middle,
            wide,
            [0.0, 2.1],
            Fill::Door(Leaf {
                id,
                label,
                mat: Mat::Trim,
                panes,
                back: true,
                left: true,
                open: false,
            }),
        )
    }
    fn open(self, middle: f32, wide: f32) -> Self {
        self.hole(middle, wide, [0.0, 2.15], Fill::Open)
    }
    fn windows(self, middles: &[f32], wide: f32, y: [f32; 2]) -> Self {
        middles
            .iter()
            .fold(self, |line, m| line.hole(*m, wide, y, Fill::Glass(1)))
    }
    fn run(self) -> Run {
        let axis = usize::from((self.a[0] - self.b[0]).abs() < 0.01);
        let holes = self
            .holes
            .iter()
            .map(|([m, w], y, fill)| {
                let at = (m - self.a[axis]).abs();
                Hole {
                    at: [at - w / 2.0, at + w / 2.0],
                    y: *y,
                    fill: *fill,
                }
            })
            .collect();
        let (sides, thick, foot, high) = if self.outer {
            ([OUTER, INNER], [0.0875, 0.0875], FOOT, CEIL + 0.35)
        } else {
            ([INNER; 2], [0.07; 2], FLOOR - 0.05, CEIL + 0.05)
        };
        // An outer wall is drawn on its outer face, one between two rooms on its middle.
        let (a, b) = (Vec2::from(self.a), Vec2::from(self.b));
        let along = (b - a).normalize() * if self.outer { 0.0 } else { 0.07 };
        let [a, b] = [a, b].map(|p| p + vec2(along.y, -along.x));
        Run {
            a: SITE.at(a.x, a.y),
            b: SITE.at(b.x, b.y),
            sides,
            thick,
            foot,
            high,
            crown: vec![],
            lights: vec![],
            base: None,
            holes,
        }
    }
}

const TALL: [f32; 2] = [0.72, 2.7];

fn outer() -> Vec<Line> {
    vec![
        Line::new([-6.97, 0.0], [6.97, 0.0], true)
            .windows(&[-5.29, -2.9, 2.93, 5.3], 1.05, TALL)
            .door(0.0, 1.12, "dunlap front", "Dunlap House", 0)
            .hole(-0.86, 0.42, [0.72, 2.15], Fill::Glass(1))
            .hole(0.86, 0.42, [0.72, 2.15], Fill::Glass(1))
            .hole(0.0, 2.1, [2.32, 2.72], Fill::Glass(6)),
        Line::new([6.97, 0.0], [6.97, 16.5], true)
            .windows(&[1.56, 3.9], 1.0, TALL)
            .windows(&[7.36, 8.24], 0.76, TALL)
            .windows(&[10.36], 0.76, [1.35, 2.6])
            .windows(&[13.69, 14.55], 0.76, TALL),
        Line::new([6.97, 16.5], [1.5, 16.5], true).windows(&[3.65, 4.6], 0.85, TALL),
        Line::new([1.5, 16.5], [1.5, 10.96], true)
            .windows(&[15.16], 0.95, TALL)
            .door(12.93, 1.12, "dunlap bedroom porch", "bedroom", 4),
        Line::new([1.5, 10.96], [-6.97, 10.96], true)
            .door(0.88, 1.1, "dunlap hall porch", "hall", 4)
            .windows(&[-0.86, -2.3], 0.85, TALL)
            .windows(&[-4.71], 0.95, [1.1, 2.7])
            .door(-6.2, 1.1, "dunlap kitchen porch", "kitchen", 4),
        Line::new([-6.97, 10.96], [-6.97, 0.0], true)
            .windows(&[9.53, 6.53], 0.9, [1.1, 2.7])
            .windows(&[2.75], 1.0, TALL),
    ]
}

fn inner() -> Vec<Line> {
    vec![
        Line::new([-1.43, 5.02], [-1.43, 0.17], false).open(2.57, 1.15),
        Line::new([1.46, 5.02], [1.46, 0.17], false).open(2.57, 1.15),
        Line::new([-6.8, 5.08], [-4.92, 5.08], false).door(-5.5, 1.1, "dunlap dining kitchen", "kitchen", 0),
        Line::new([-3.4, 5.08], [3.38, 5.08], false)
            .door(0.0, 1.1, "dunlap halls", "back hall", 0)
            .open(2.45, 1.1),
        Line::new([4.93, 5.08], [6.8, 5.08], false),
        Line::new([-3.47, 10.79], [-3.47, 6.05], false).door(7.35, 1.1, "dunlap laundry kitchen", "laundry", 0),
        Line::new([-3.4, 7.91], [0.2, 7.91], false).door(-0.26, 0.76, "dunlap bedroom closet", "closet", 0),
        Line::new([0.27, 10.79], [0.27, 7.03], false).door(8.7, 1.1, "dunlap bedroom 3", "bedroom", 0),
        Line::new([-0.79, 7.84], [-0.79, 7.16], false),
        Line::new([-0.86, 7.09], [0.2, 7.09], false),
        Line::new([-0.79, 7.02], [-0.79, 5.15], false)
            .door(6.47, 0.98, "dunlap laundry", "laundry", 0)
            .door(5.52, 0.66, "dunlap hall closet", "closet", 0),
        Line::new([-1.43, 5.92], [-1.43, 5.15], false),
        Line::new([-1.5, 5.985], [-0.86, 5.985], false),
        Line::new([1.46, 9.71], [1.46, 5.15], false),
        Line::new([1.53, 9.64], [6.8, 9.64], false).door(2.15, 1.1, "dunlap bedroom 2", "bedroom", 0),
        Line::new([1.67, 11.12], [2.81, 11.12], false).door(2.22, 1.06, "dunlap bedroom 1", "bedroom", 0),
        Line::new([1.53, 5.96], [3.38, 5.96], false).open(2.45, 1.1),
        Line::new([4.93, 5.96], [6.8, 5.96], false).open(5.87, 1.05),
        Line::new([2.88, 11.97], [2.88, 9.71], false).door(10.47, 1.04, "dunlap bath 1", "bath", 0),
        Line::new([2.95, 11.9], [6.8, 11.9], false).door(5.66, 0.98, "dunlap bath 2", "bath", 0),
        Line::new([5.12, 11.83], [5.12, 9.71], false),
        Line::new([6.03, 16.33], [6.03, 15.16], false).open(15.75, 0.9),
        Line::new([5.96, 15.1], [6.8, 15.1], false),
        Line::new([5.96, 13.16], [6.8, 13.16], false),
        Line::new([6.03, 13.1], [6.03, 11.97], false).open(12.53, 0.9),
    ]
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).map(Line::run).collect()
}

/// The parts of the house as blocks, for when it is far away.
pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    [[-6.97, 0.0, 6.97, 10.96], [1.5, 10.96, 6.97, 16.5]]
        .map(|r| (wound(SITE.plan(r)), FOOT, EAVE))
        .to_vec()
}

/// The two double chimneys, from below the floors.
const CHIMNEYS: [[f32; 4]; 2] = [[-4.92, 5.0, -3.4, 6.05], [3.38, 5.0, 4.93, 6.05]];

pub fn build(m: &mut Model) {
    for r in [[-6.9, 0.06, 6.9, 10.9], [1.56, 10.9, 6.9, 16.43]] {
        m.floor(SITE.plan(r), FLOOR, 0.3, Mat::OakFloor, Mat::Dirt);
    }
    m.floor(
        SITE.plan([-6.5, -2.17, 6.5, 0.06]),
        PORCH,
        0.2,
        Mat::PaintGrey,
        Mat::Dirt,
    );
    m.floor(
        SITE.plan([-6.97, BACK[0] - 0.1, 1.56, 12.72]),
        PORCH,
        0.2,
        Mat::PaintGrey,
        Mat::Dirt,
    );
    m.floor(
        SITE.plan([-5.75, 12.72, 1.56, BACK[1]]),
        PORCH,
        0.2,
        Mat::PaintGrey,
        Mat::Dirt,
    );
    let ground = |u: f32, v: f32| map::ground(SITE.at(u, v)) + 0.01;
    outdoors::steps(
        m,
        SITE.at(0.0, -3.95),
        SITE.at(0.0, -2.18),
        2.14,
        [ground(0.0, -3.95), PORCH],
        Mat::RedBrick,
    );
    outdoors::steps(
        m,
        SITE.at(-6.35, 14.35),
        SITE.at(-6.35, 12.7),
        1.05,
        [ground(-6.35, 14.35), PORCH],
        Mat::PaintGrey,
    );
    m.light(SITE.at(0.0, -1.1), PORCH + 2.6, 16_000.0, 7.0);
    m.light(SITE.at(-2.6, 12.2), PORCH + 2.3, 14_000.0, 7.0);
}

fn rails() -> [[f32; 4]; 3] {
    [
        [-6.9, 11.0, -6.9, 12.66],
        [-5.77, 12.76, -5.77, 13.6],
        [-5.77, 13.6, 1.45, 13.6],
    ]
}

pub fn draw(s: &mut Scene) {
    roofs(s);
    siding(s);
    front(s);
    back(s);
    // The top of the rooms.
    for [u0, v0, u1, v1] in [[-6.85, 0.1, 6.85, 10.9], [1.6, 10.9, 6.85, 16.4]] {
        SITE.level(s, C(0xe6e2d6), &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]], CEIL, false);
    }
}

fn roofs(s: &mut Scene) {
    let (low, high) = (EAVE, EAVE + 2.55);
    SITE.hip(s, ROOF, [-7.45, -0.45, 7.45, 11.4], [-1.5, 5.45, 1.5, 5.5], [low, high]);
    // The wing: its left slope, its end, and its right one, which goes on from that of the house.
    let top = low + 1.38;
    let ink = [ROOF, C(0xdedcd4)];
    SITE.slope(
        s,
        ink,
        &[
            [1.0, low, 11.4],
            [1.0, low, 16.98],
            [4.22, top, 13.76],
            [4.22, top, 8.18],
        ],
    );
    SITE.slope(s, ink, &[[1.0, low, 16.98], [7.45, low, 16.98], [4.22, top, 13.76]]);
    SITE.slope(
        s,
        ink,
        &[
            [7.45, low, 16.98],
            [7.45, low, 11.4],
            [4.22, top, 8.18],
            [4.22, top, 13.76],
        ],
    );
    // The porches.
    SITE.slope(
        s,
        ink,
        &[
            [-6.95, PORCH + 3.0, -2.6],
            [6.95, PORCH + 3.0, -2.6],
            [6.95, low - 0.12, 0.02],
            [-6.95, low - 0.12, 0.02],
        ],
    );
    SITE.slope(
        s,
        ink,
        &[
            [1.48, PORCH + 2.75, 14.15],
            [-7.4, PORCH + 2.75, 14.15],
            [-7.4, low - 0.15, 10.94],
            [1.48, low - 0.15, 10.94],
        ],
    );
    for u in [-6.72, 6.72] {
        let corners = [
            (PORCH + 2.72, -2.3),
            (PORCH + 2.72, 0.0),
            (low - 0.18, 0.0),
            (PORCH + 3.02, -2.3),
        ]
        .map(|(y, v)| SITE.p3(u, y, v));
        sheet3(s, WHITE, &corners, corners[0] + SITE.turned(Vec2::X) * u * 90.0);
    }
    let corners = [
        (PORCH + 2.45, 13.8),
        (PORCH + 2.45, 10.96),
        (low - 0.2, 10.96),
        (PORCH + 2.82, 13.8),
    ]
    .map(|(y, v)| SITE.p3(-6.97, y, v));
    sheet3(s, WHITE, &corners, corners[0] - SITE.turned(Vec2::X) * 90.0);
    // The boards under the eaves.
    for r in [
        [-7.4, -0.4, 7.4, -0.36],
        [7.36, -0.36, 7.4, 16.94],
        [1.05, 16.9, 7.36, 16.94],
        [1.05, 11.36, 1.09, 16.9],
        [-7.4, 11.32, 1.05, 11.36],
        [-7.4, -0.36, -7.36, 11.32],
    ] {
        SITE.cuboid(s, WHITE, [r[0], r[2]], [low - 0.16, low - 0.005], [r[1], r[3]]);
    }
    for r in [
        [-7.36, -0.36, 7.36, 0.0],
        [6.97, 0.0, 7.36, 16.9],
        [1.09, 16.5, 6.97, 16.9],
        [1.09, 11.36, 1.5, 16.5],
        [-7.36, 10.96, 1.5, 11.32],
        [-7.36, 0.0, -6.97, 10.96],
    ] {
        SITE.level(
            s,
            WHITE,
            &[[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]],
            low - 0.1,
            false,
        );
    }
    for [u0, v0, u1, v1] in CHIMNEYS {
        SITE.cuboid(s, PLASTER, [u0, u1], [FLOOR, CEIL + 0.02], [v0, v1]);
        SITE.chimney(
            s,
            C(0xd9d7cf),
            [(u0 + u1) / 2.0, (v0 + v1) / 2.0 + 0.4],
            [0.42, 0.42],
            [EAVE + 0.3, 26.6],
        );
    }
}

/// The lapped boards of the sides and the back, the brick below them with its holes for air, and the frieze.
fn siding(s: &mut Scene) {
    for (i, (line, run)) in outer().into_iter().zip(RUNS.iter()).enumerate() {
        let f = run.front();
        let long = run.length();
        let step = if i == 0 { 0.171 } else { 0.143 };
        let mut y = FLOOR - 0.2;
        while y < CEIL + 0.1 {
            let taken = run
                .holes
                .iter()
                .filter(|h| h.y[0] - 0.12 < y && h.y[1] + 0.12 > y)
                .map(|h| [h.at[0] - 0.1, h.at[1] + 0.1]);
            for u in spans([0.0, long], taken) {
                slab(
                    s,
                    C(0xc9c8c0),
                    f,
                    u,
                    [y, y + 0.012],
                    [0.0, if i == 0 { 0.006 } else { 0.014 }],
                );
            }
            y += step;
        }
        slab(
            s,
            WHITE,
            f,
            [-0.03, long + 0.03],
            [CEIL + 0.12, EAVE - 0.11],
            [0.0, 0.035],
        );
        slab(
            s,
            C(0xdcdad2),
            f,
            [-0.02, long + 0.02],
            [FLOOR - 0.29, FLOOR - 0.25],
            [0.0, 0.05],
        );
        for u in [0.0, long - 0.13] {
            slab(s, WHITE, f, [u, u + 0.13], [FLOOR - 0.25, CEIL + 0.12], [0.0, 0.024]);
        }
        // Six panes over six: the bars between them, and where the sashes meet.
        for h in run
            .holes
            .iter()
            .filter(|h| matches!(h.fill, Fill::Glass(1)) && h.at[1] - h.at[0] > 0.5)
        {
            let ([a, b], [low, top]) = (h.at, h.y);
            let (d, middle) = (-0.0875, (low + top) / 2.0);
            slab(
                s,
                WHITE,
                f,
                [a + 0.05, b - 0.05],
                [middle - 0.025, middle + 0.025],
                [d - 0.03, d + 0.03],
            );
            for (from, to) in [(low + 0.05, middle - 0.025), (middle + 0.025, top - 0.05)] {
                for k in 1..3 {
                    let u = a + (b - a) * k as f32 / 3.0;
                    slab(s, WHITE, f, [u - 0.01, u + 0.01], [from, to], [d - 0.018, d + 0.018]);
                }
                let y = (from + to) / 2.0;
                slab(
                    s,
                    WHITE,
                    f,
                    [a + 0.05, b - 0.05],
                    [y - 0.01, y + 0.01],
                    [d - 0.015, d + 0.015],
                );
            }
        }
        if line.a[0] == line.b[0] {
            for k in 0..(long / 3.4) as usize {
                for (du, dy) in [
                    (0.0, 0.0),
                    (0.22, 0.0),
                    (-0.22, 0.0),
                    (0.11, 0.09),
                    (-0.11, 0.09),
                    (0.0, 0.18),
                    (0.11, -0.09),
                    (-0.11, -0.09),
                    (0.0, -0.18),
                ] {
                    let (u, y) = (1.7 + 3.4 * k as f32 + du, FLOOR - 0.56 + dy);
                    slab(
                        s,
                        C(0x2c2a28),
                        f,
                        [u - 0.045, u + 0.045],
                        [y - 0.03, y + 0.03],
                        [0.0, 0.006],
                    );
                }
            }
        }
    }
}

fn front(s: &mut Scene) {
    let top = PORCH + 2.8;
    SITE.level(
        s,
        C(0xe9e8e0),
        &[[-6.72, -2.3], [6.72, -2.3], [6.72, 0.0], [-6.72, 0.0]],
        top - 0.02,
        false,
    );
    SITE.cuboid(s, WHITE, [-6.74, 6.74], [top - 0.3, top + 0.22], [-2.32, -1.92]);
    for u in COLUMNS {
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.1, u + 0.1],
            [PORCH, top - 0.3],
            [EDGE - 0.1, EDGE + 0.1],
        );
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.125, u + 0.125],
            [PORCH, PORCH + 0.19],
            [EDGE - 0.125, EDGE + 0.125],
        );
        for (more, y) in [(0.12, 0.46), (0.15, 0.4), (0.18, 0.34)] {
            SITE.cuboid(
                s,
                WHITE,
                [u - more, u + more],
                [top - y, top - y + 0.07],
                [EDGE - more, EDGE + more],
            );
        }
    }
    // The frames of the screens.
    let mut frame = |a: [f32; 2], b: [f32; 2], door: bool| {
        let (f, half) = SITE.between(a, b);
        let bars: &[f32] = if door { &[2.12] } else { &[0.0, 0.3, 0.62, 2.0, 2.45] };
        for y in bars {
            slab(
                s,
                WHITE,
                f,
                [-half, half],
                [PORCH + y, PORCH + y + 0.05],
                [-0.025, 0.025],
            );
        }
        let ups = if door {
            vec![-0.62, 0.62]
        } else {
            vec![-half * 0.34, half * 0.34]
        };
        for u in ups {
            slab(
                s,
                WHITE,
                f,
                [u - 0.022, u + 0.022],
                [PORCH, PORCH + 2.5],
                [-0.022, 0.022],
            );
        }
    };
    for (i, w) in COLUMNS.windows(2).enumerate() {
        frame([w[0] + 0.1, EDGE], [w[1] - 0.1, EDGE], i == 2);
    }
    frame([-6.34, -0.02], [-6.34, EDGE + 0.1], false);
    frame([6.32, EDGE + 0.1], [6.32, -0.02], false);
    // The brick below, and the cheeks of the steps.
    for (u, v) in [
        ([-6.5, -1.43], [-2.16, -2.0]),
        ([1.43, 6.5], [-2.16, -2.0]),
        ([-6.5, -6.34], [-2.0, 0.0]),
        ([6.34, 6.5], [-2.0, 0.0]),
    ] {
        SITE.cuboid(s, WHITE, u, [FOOT, PORCH - 0.21], v);
    }
    for u in [[-1.43, -1.08], [1.08, 1.43]] {
        SITE.cuboid(s, C(0xd9d6cd), u, [FOOT, PORCH - 0.02], [-3.95, -2.17]);
        SITE.cuboid(
            s,
            C(0xc4c1b8),
            [u[0] - 0.02, u[1] + 0.02],
            [PORCH - 0.02, PORCH + 0.04],
            [-3.98, -2.17],
        );
    }
}

fn back(s: &mut Scene) {
    let top = PORCH + 2.5;
    SITE.level(
        s,
        C(0xe9e8e0),
        &[[-6.97, 10.96], [1.5, 10.96], [1.5, 13.8], [-6.97, 13.8]],
        top,
        false,
    );
    SITE.cuboid(s, WHITE, [-6.99, 1.5], [top - 0.2, top + 0.3], [13.55, 13.82]);
    for (u, v) in [
        (-6.88, 12.66),
        (-5.77, 12.76),
        (-5.77, 13.6),
        (-3.36, 13.6),
        (-0.9, 13.6),
        (1.4, 13.6),
        (-6.88, 13.66),
    ] {
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.075, u + 0.075],
            [FOOT, top - 0.2],
            [v - 0.075, v + 0.075],
        );
    }
    for r in rails() {
        for y in [0.2, 0.42, 0.64, 0.86] {
            SITE.cuboid(
                s,
                WHITE,
                [r[0] - 0.02, r[2] + 0.02],
                [PORCH + y, PORCH + y + 0.09],
                [r[1] - 0.02, r[3] + 0.02],
            );
        }
    }
    for u in [-6.93, -5.77] {
        let [a, b] = [
            SITE.p3(u, PORCH + 0.8, 12.75),
            SITE.p3(u, map::ground(SITE.at(u, 14.3)) + 0.85, 14.3),
        ];
        crate::city::world::parcels::ellamae_league_house::beam(s, WHITE, a, b, [0.06, 0.08]);
        crate::city::world::parcels::ellamae_league_house::beam(s, WHITE, b - Vec3::Y * 0.95, b, [0.08, 0.08]);
    }
    // The water heater that stands on the porch.
    let p = SITE.at(-4.75 + 1.1, 11.3);
    drum(
        s,
        C(0xd8d2bb),
        [p.x, p.y],
        (PORCH + 0.1, 0.25),
        (PORCH + 1.45, 0.25),
        14,
        0.0,
    );
    drum(s, C(0x8d9092), [p.x, p.y], (PORCH + 1.45, 0.06), (top, 0.06), 8, 0.0);
}
