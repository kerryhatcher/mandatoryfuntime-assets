//! The amphitheater on the slope east of the church: ten curved rows of brick with grass between them, which look down on a lawn
//! with a cross. A brick stair and a small plaza lead there from the car park.
//!
//! The rows are parts of circles round one middle. Heights are above the lab's floor.

use super::*;

/// The middle of all the circles.
pub const CENTRE: [[f32; 2]; 1] = [[-1413.5, -2485.5]];
/// The foot and the head of the stair from the car park.
pub const STAIR: [[f32; 2]; 2] = [[-1463.5, -2470.5], [-1467.6, -2469.4]];
const STAIR_WIDE: f32 = 2.0;
const PLAZA: f32 = 24.14;
const PAVEMENT: f32 = 26.3;

/// Each row: how far its edge is from the middle, and how high its seat is.
const ROWS: [[f32; 2]; 10] = [
    [27.6, 18.66],
    [29.43, 19.22],
    [31.26, 19.75],
    [33.08, 20.27],
    [34.91, 20.82],
    [36.74, 21.32],
    [38.57, 21.85],
    [40.4, 22.37],
    [42.22, 22.88],
    [44.05, 23.42],
];
/// Where the grass behind the last row ends.
const LAST: f32 = 45.9;
const LAWN: f32 = 18.28;
/// How wide the brick on top of each edge is.
const SEAT: f32 = 0.45;

/// The walks at both ends: the turn of each from the west, in degrees, how wide they are, and where they begin and end.
const NORTH: f32 = -0.35;
const SOUTH: f32 = 33.5;
const WALK: f32 = 1.5;
const REACH: [f32; 2] = [27.2, 46.8];
/// The thickness of the low wall between the rows and the southern walk.
const SIDE: f32 = 0.35;

const CROSS: Vec2 = Vec2::new(-1418.6, -2485.3);

fn centre() -> Vec2 {
    CENTRE[0].into()
}

/// A place at a turn from the west, and this far from the middle.
fn spot(turn: f32, r: f32) -> Vec2 {
    let (sin, cos) = turn.to_radians().sin_cos();
    centre() + Vec2::new(-cos, sin) * r
}

/// The turns at which a row begins and ends, between the two walks.
fn ends(r: f32) -> [f32; 2] {
    [
        NORTH + (WALK / 2.0 / r).asin().to_degrees(),
        SOUTH - ((WALK / 2.0 + SIDE) / r).asin().to_degrees(),
    ]
}

/// The plan of a curved strip between the walks.
fn strip(from: f32, to: f32) -> Vec<[f32; 2]> {
    const PARTS: usize = 11;
    let edge = |r: f32, i: usize| {
        let [a, b] = ends(r);
        spot(a + (b - a) * i as f32 / PARTS as f32, r).into()
    };
    (0..=PARTS)
        .map(|i| edge(from, i))
        .chain((0..=PARTS).rev().map(|i| edge(to, i)))
        .collect()
}

/// How high the walks are this far from the middle.
fn walk_height(r: f32) -> f32 {
    LAWN + (23.68 - LAWN) * (r - REACH[0]) / (REACH[1] - REACH[0])
}

/// The brick of the plaza, of the walk to the northern end, and of the landing by the car park.
const PAVED: [&[[f32; 2]]; 2] = [
    &[
        [-1463.0, -2486.5],
        [-1463.0, -2483.0],
        [-1461.93, -2482.0],
        [-1461.79, -2480.0],
        [-1462.71, -2479.29],
        [-1462.5, -2477.79],
        [-1464.14, -2475.71],
        [-1465.0, -2474.71],
        [-1465.33, -2473.14],
        [-1465.14, -2471.43],
        [-1463.6, -2471.6],
        [-1463.4, -2468.8],
        [-1462.6, -2468.4],
        [-1459.3, -2468.4],
        [-1458.7, -2469.4],
        [-1459.86, -2474.29],
        [-1460.57, -2478.86],
        [-1460.86, -2482.29],
        [-1460.3, -2484.9],
        [-1460.3, -2486.5],
    ],
    &[
        [-1471.29, -2472.43],
        [-1469.71, -2472.43],
        [-1468.86, -2470.36],
        [-1467.5, -2470.45],
        [-1467.3, -2468.35],
        [-1468.0, -2468.0],
        [-1467.4, -2466.0],
        [-1469.57, -2466.0],
    ],
];

/// The low walls round the plaza, each with a pale stone on top: their lines, how thick and how tall.
const WALLS: [(&[[f32; 2]], f32, f32); 4] = [
    (
        &[
            [-1463.14, -2477.79],
            [-1462.6, -2477.3],
            [-1464.24, -2475.81],
            [-1465.12, -2474.76],
            [-1465.46, -2473.14],
            [-1465.3, -2471.85],
        ],
        0.24,
        0.45,
    ),
    (
        &[[-1465.2, -2471.3], [-1467.43, -2470.75], [-1468.7, -2470.4]],
        0.24,
        0.45,
    ),
    (
        &[[-1463.9, -2469.05], [-1466.29, -2468.4], [-1467.9, -2467.97]],
        0.24,
        0.45,
    ),
    // A seat.
    (
        &[
            [-1461.71, -2475.36],
            [-1462.71, -2474.86],
            [-1463.4, -2473.86],
            [-1463.55, -2472.95],
        ],
        0.42,
        0.45,
    ),
];
/// A black bench at the plaza, half a metre from where the photo has it, so that there is room at the foot of the stair.
const BENCH: (Vec2, Vec2) = (Vec2::new(-1461.9, -2471.3), Vec2::new(0.98, -0.21));

pub fn paint(s: &mut Scene, tile: IVec2) {
    for plan in PAVED {
        s.paint_in(tile, Mat::RedPaver, plan, -2);
    }
}

/// The clipped shrubs, in a row before the cross.
fn shrubs() -> impl Iterator<Item = Vec2> {
    (0..7).map(|i| CROSS + Vec2::new(-1.55 - 0.12 * (i as f32 - 4.0).abs(), (i as f32 - 4.2) * 1.32))
}

/// The two sides of the brick stubs above the last row, one beside each walk.
fn stubs() -> [[Vec2; 2]; 2] {
    [[1.0, 2.4], [30.9, 32.2]].map(|turns| turns.map(|turn| spot(turn, 46.1)))
}

/// The low wall that runs down beside the southern walk: its ends, and how high its top is there.
fn side_wall() -> ([Vec2; 2], [f32; 2]) {
    let towards_rows = spot(SOUTH - 90.0, 1.0) - centre();
    let aside = towards_rows * (WALK + SIDE) / 2.0;
    (
        [spot(SOUTH, ROWS[0][0] - 0.25) + aside, spot(SOUTH, LAST) + aside],
        [walk_height(ROWS[0][0]) + 0.42, walk_height(LAST) + 0.3],
    )
}

pub fn build(m: &mut Model) {
    for (i, &[r, y]) in ROWS.iter().enumerate() {
        let next = ROWS.get(i + 1).map_or(LAST, |row| row[0]);
        // The brick edge is what one sits on. Its face goes down behind the grass of the row below.
        m.floor(strip(r, r + SEAT), y, 0.75, Mat::RedBrick, Mat::RedBrick);
        m.floor(strip(r + SEAT, next), y - 0.02, 0.4, Mat::Lawn, Mat::Dirt);
    }
    for turn in [NORTH, SOUTH] {
        outdoors::steps(
            m,
            spot(turn, REACH[0]),
            spot(turn, REACH[1]),
            WALK,
            [LAWN, walk_height(REACH[1])],
            Mat::RedPaver,
        );
    }
    let ([low, high], [y0, y1]) = side_wall();
    m.ramp(low, high, SIDE - 0.02, y0, y1, 1.1, Mat::RedBrick, Mat::RedBrick);
    // A rail beside the upper half of the northern walk.
    let rail = |r: f32| spot(NORTH, r) + Vec2::new(0.0, -(WALK / 2.0 - 0.06));
    outdoors::handrail(
        m,
        rail(33.4),
        rail(38.6),
        [walk_height(33.4), walk_height(38.6)],
        Mat::Metal,
    );
    let [foot, head] = STAIR.map(Vec2::from);
    outdoors::steps(m, foot, head, STAIR_WIDE, [PLAZA, PAVEMENT], Mat::RedPaver);
}

pub fn draw(s: &mut Scene) {
    for (points, thick, tall) in WALLS {
        let points = line(points);
        yard::low_wall(s, &points, thick, [0.5, tall - 0.07], Mat::RedBrick);
        for (a, b) in outdoors::pieces(&points, 1.2) {
            let (from, to) = (up(a, tall - 0.035), up(b, tall - 0.035));
            let along = (to - from).normalize();
            s.mat(Mat::Stone).tilted_block(
                (from + to) / 2.0,
                along,
                (Vec3::Y - along * along.y).normalize(),
                Vec3::new(from.distance(to) + 0.03, 0.07, thick + 0.06),
            );
        }
    }
    for ends in stubs() {
        yard::low_wall(s, &ends, 0.45, [0.5, 0.45], Mat::RedBrick);
    }
    outdoors::bench(s, BENCH.0, BENCH.1, Mat::Metal);
    for (i, p) in shrubs().enumerate() {
        s.mat(Mat::DarkLeaf)
            .tuft(up(p, 0.5), Vec3::new(0.66, 0.55 + 0.04 * (i % 3) as f32, 0.66));
    }

    // The cross of dark timbers looks to the middle of the rows. Its foot of brick grows narrower to the top.
    let look = (spot(16.6, 1.0) - centre()).normalize();
    let f = Face::new(up(CROSS, 0.0), Vec3::new(look.x, 0.0, look.y));
    let corner = look.y.atan2(look.x) + std::f32::consts::FRAC_PI_4;
    drum(
        s,
        M(Mat::OrangeBrick),
        CROSS.into(),
        (f.at.y - 0.3, 0.86),
        (f.at.y + 1.25, 0.6),
        4,
        corner,
    );
    let wood = C(0x453c36);
    slab(s, wood, f, [-0.11, 0.11], [1.2, 6.6], [-0.11, 0.11]);
    slab(s, wood, f, [-1.15, 1.15], [5.2, 5.42], [-0.1, 0.115]);
}
