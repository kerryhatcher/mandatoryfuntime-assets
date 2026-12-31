//! The grounds: the canopy over the drive before the door, the loop of the drive, the car parks, the walks, the
//! playground behind its fence, the patio with its umbrellas, the retaining wall by the stream, and the lamps and plants.

use super::*;
use outdoors::{fence, shrub, up};

/// The graded ground every five metres from here.
const CORNER: Vec2 = Vec2::new(-1505.0, 1140.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 29]; 24] = [
    [20.14, 20.94, 21.40, 21.47, 21.47, 21.39, 21.20, 20.84, 20.79, 20.28, 19.88, 19.68, 19.61, 19.45, 19.40, 19.28, 19.22, 19.23, 19.15, 19.18, 19.21, 18.36, 18.42, 18.39, 19.20, 19.25, 19.33, 19.40, 19.44],
    [19.97, 20.58, 21.03, 21.25, 21.06, 21.12, 20.53, 20.48, 20.50, 19.92, 19.72, 19.56, 19.48, 19.39, 19.27, 19.22, 19.25, 19.26, 19.24, 18.06, 18.37, 18.76, 18.62, 19.29, 19.26, 19.32, 19.37, 19.53, 19.63],
    [19.95, 20.21, 20.57, 20.93, 20.72, 20.73, 20.30, 20.18, 20.21, 19.85, 19.59, 19.42, 19.36, 19.28, 19.39, 19.22, 19.25, 19.30, 19.19, 18.00, 18.96, 19.10, 19.26, 19.66, 19.48, 19.45, 19.52, 19.66, 19.83],
    [19.89, 19.89, 20.15, 20.37, 20.30, 20.34, 20.09, 19.90, 20.02, 19.78, 19.50, 19.42, 19.39, 19.27, 19.38, 19.31, 19.34, 18.79, 18.32, 18.87, 19.03, 19.27, 21.08, 20.69, 19.51, 19.50, 19.64, 19.79, 19.90],
    [19.90, 19.73, 19.74, 20.14, 20.07, 20.12, 19.90, 19.86, 19.86, 19.57, 19.54, 19.49, 19.47, 19.35, 19.42, 19.46, 19.27, 18.19, 19.12, 19.11, 19.14, 21.48, 21.08, 20.69, 19.63, 19.71, 19.80, 19.97, 20.00],
    [19.88, 19.56, 19.32, 19.96, 20.02, 19.91, 19.77, 19.78, 19.66, 19.59, 19.65, 19.64, 19.60, 19.36, 19.50, 19.49, 18.83, 19.38, 19.22, 19.19, 21.91, 21.51, 21.10, 20.71, 19.81, 19.86, 19.91, 20.02, 20.13],
    [19.85, 18.90, 18.76, 18.56, 18.41, 19.74, 19.52, 18.44, 19.42, 18.45, 19.14, 19.73, 19.34, 19.35, 18.38, 18.70, 19.38, 19.46, 19.87, 22.29, 21.80, 21.42, 21.12, 20.77, 20.02, 20.09, 20.15, 20.22, 20.34],
    [20.35, 19.68, 18.93, 19.94, 20.59, 20.36, 20.45, 20.44, 20.58, 20.21, 20.20, 19.94, 19.28, 18.95, 18.84, 19.43, 19.38, 19.52, 22.71, 22.51, 22.14, 21.66, 21.16, 20.84, 20.84, 21.04, 21.49, 21.29, 20.85],
    [20.82, 19.72, 20.70, 20.79, 20.77, 20.71, 20.71, 20.66, 20.51, 20.36, 20.31, 20.17, 20.12, 20.14, 19.87, 19.42, 19.40, 23.10, 22.99, 22.85, 22.67, 22.19, 21.72, 21.13, 20.85, 21.21, 21.25, 21.19, 21.10],
    [20.85, 20.02, 20.94, 20.89, 20.88, 20.82, 20.77, 20.75, 20.64, 20.51, 20.47, 20.38, 20.32, 20.25, 23.62, 23.56, 23.48, 23.27, 23.16, 23.06, 22.95, 22.80, 22.25, 21.66, 21.00, 21.40, 21.36, 21.32, 21.26],
    [20.88, 20.10, 21.00, 20.97, 20.93, 23.76, 23.76, 23.75, 23.62, 23.50, 23.66, 23.78, 23.89, 23.80, 23.73, 23.67, 23.61, 23.45, 23.34, 23.26, 23.16, 23.02, 22.75, 22.16, 21.14, 21.88, 21.69, 21.56, 21.54],
    [20.80, 20.16, 21.23, 21.18, 23.78, 23.77, 23.77, 23.75, 23.74, 23.74, 23.74, 23.79, 23.92, 23.90, 23.85, 23.79, 23.73, 23.66, 23.52, 23.45, 23.37, 23.18, 22.92, 22.66, 21.53, 22.33, 22.25, 22.25, 22.05],
    [20.88, 20.18, 21.46, 21.28, 23.85, 23.84, 23.81, 23.68, 23.70, 23.74, 23.74, 23.79, 23.92, 23.91, 23.89, 23.88, 23.85, 23.86, 23.70, 23.64, 23.58, 23.35, 23.04, 22.84, 21.75, 23.12, 23.13, 23.06, 22.47],
    [21.00, 20.40, 21.63, 21.37, 23.91, 23.87, 23.74, 23.61, 23.63, 23.72, 23.74, 23.78, 23.92, 23.92, 23.90, 23.88, 23.82, 23.89, 23.84, 23.78, 23.66, 23.55, 23.16, 22.75, 21.92, 23.22, 23.14, 23.09, 22.90],
    [21.14, 20.38, 21.54, 21.55, 23.86, 23.81, 23.68, 23.54, 23.56, 23.65, 23.74, 23.78, 23.92, 23.93, 23.91, 23.84, 23.77, 23.86, 23.81, 23.77, 23.71, 23.60, 23.23, 22.82, 22.36, 23.55, 23.58, 23.51, 23.20],
    [21.34, 20.66, 21.59, 21.56, 23.66, 23.72, 23.61, 23.48, 23.49, 23.58, 23.67, 23.75, 23.88, 23.93, 23.86, 23.79, 23.72, 23.95, 23.84, 23.82, 23.80, 23.77, 23.59, 23.57, 23.06, 24.57, 24.63, 24.54, 23.76],
    [21.43, 20.87, 21.67, 21.62, 23.41, 23.38, 23.41, 23.41, 23.42, 23.45, 23.46, 23.49, 23.81, 23.92, 23.86, 23.77, 23.69, 24.12, 24.08, 24.03, 24.04, 24.09, 23.98, 24.03, 23.77, 24.65, 24.71, 24.64, 24.17],
    [21.69, 21.26, 21.60, 21.53, 23.40, 23.37, 23.26, 23.29, 23.37, 23.45, 23.50, 23.57, 23.89, 23.90, 23.83, 23.75, 23.68, 24.07, 24.26, 24.28, 24.34, 24.41, 24.45, 24.50, 24.24, 24.40, 24.53, 24.56, 24.44],
    [21.92, 21.66, 21.67, 21.65, 23.45, 23.55, 23.48, 23.30, 23.32, 23.41, 23.51, 23.64, 23.92, 23.84, 23.77, 23.70, 23.80, 24.24, 24.45, 24.50, 24.56, 24.58, 24.61, 24.63, 24.85, 24.61, 24.72, 24.90, 24.88],
    [22.06, 21.99, 21.72, 21.62, 23.50, 23.61, 23.69, 23.36, 23.38, 23.47, 23.56, 23.68, 23.88, 23.81, 23.75, 23.68, 24.05, 24.59, 24.63, 24.66, 24.68, 24.71, 24.82, 26.10, 26.40, 26.68, 27.23, 26.93, 25.45],
    [22.26, 22.46, 22.57, 22.50, 22.51, 23.59, 23.60, 23.44, 23.46, 23.52, 23.63, 23.69, 23.81, 23.89, 23.79, 23.68, 24.31, 24.81, 24.93, 25.04, 25.62, 26.10, 26.17, 26.48, 26.86, 27.11, 27.35, 27.17, 26.04],
    [22.43, 23.09, 23.81, 23.62, 22.93, 23.36, 22.90, 23.52, 23.52, 23.59, 23.64, 23.69, 23.89, 23.87, 23.92, 24.78, 25.26, 25.29, 25.45, 25.98, 26.01, 26.24, 26.45, 26.86, 27.20, 27.41, 27.48, 27.32, 26.54],
    [22.56, 22.71, 22.86, 22.96, 23.11, 23.39, 23.63, 23.12, 23.40, 24.17, 24.01, 24.08, 24.56, 24.92, 25.20, 25.58, 25.48, 25.80, 26.26, 26.28, 26.59, 26.60, 27.13, 27.43, 27.47, 27.57, 27.65, 27.55, 27.07],
    [22.65, 22.72, 22.89, 23.08, 23.45, 23.64, 23.87, 24.17, 24.41, 24.74, 24.98, 25.23, 25.47, 25.77, 26.04, 26.30, 26.50, 26.74, 26.95, 27.20, 27.33, 27.42, 27.71, 27.79, 27.88, 27.92, 27.87, 27.71, 27.57],
];
/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
}

/// The roof over the drive, and its four posts of brick.
pub const CANOPY: [f32; 4] = [1412.0, 530.0, 1612.0, 673.0];
const POSTS: [[f32; 2]; 4] = [[1421.0, 543.0], [1421.0, 661.0], [1601.0, 543.0], [1601.0, 661.0]];

/// The playground, which lies a little under the floor of the school.
const PLAY: [f32; 4] = [481.0, 752.0, 1017.0, 991.0];

/// The asphalt: the loop before the door with the car park beside it, and the yard behind the kitchen.
fn asphalt() -> [Vec<[f32; 2]>; 2] {
    let front = [
        [1455.0, 420.0],
        [1470.0, 330.0],
        [1500.0, 260.0],
        [1560.0, 180.0],
        [1640.0, 90.0],
        [1720.0, 0.0],
        [1800.0, -60.0],
        [1900.0, -150.0],
        [2020.0, -290.0],
        [2160.0, -330.0],
        [2160.0, -230.0],
        [2060.0, -200.0],
        [1960.0, -90.0],
        [1880.0, 10.0],
        [1850.0, 130.0],
        [1930.0, 200.0],
        [1930.0, 470.0],
        [1850.0, 640.0],
        [1830.0, 760.0],
        [1850.0, 880.0],
        [2180.0, 880.0],
        [2180.0, 1000.0],
        [1800.0, 1010.0],
        [1700.0, 1000.0],
        [1600.0, 960.0],
        [1520.0, 870.0],
        [1470.0, 760.0],
        [1455.0, 680.0],
    ];
    let back = [
        [232.0, 1450.0],
        [318.0, 1330.0],
        [324.0, 880.0],
        [408.0, 880.0],
        [412.0, 960.0],
        [440.0, 1040.0],
        [510.0, 1120.0],
        [590.0, 1165.0],
        [612.0, 1145.0],
        [614.0, 1072.0],
        [940.0, 1072.0],
        [944.0, 1130.0],
        [965.0, 1158.0],
        [965.0, 1290.0],
        [760.0, 1290.0],
        [620.0, 1312.0],
        [540.0, 1350.0],
        [512.0, 1400.0],
        [520.0, 1440.0],
        [568.0, 1450.0],
    ];
    [
        wound(front.map(|p| at(p[0], p[1]).into()).to_vec()),
        wound(back.map(|p| at(p[0], p[1]).into()).to_vec()),
    ]
}

/// The islands of the front: the long one under the canopy, with bark and a crape myrtle, and that in the car park.
const ISLAND: [[f32; 2]; 12] = [
    [1572.0, 880.0],
    [1572.0, 690.0],
    [1584.0, 676.0],
    [1632.0, 676.0],
    [1641.0, 690.0],
    [1641.0, 860.0],
    [1630.0, 878.0],
    [1612.0, 884.0],
    [1600.0, 886.0],
    [1590.0, 886.0],
    [1582.0, 885.0],
    [1576.0, 884.0],
];
const NORTH_ISLAND: [[f32; 2]; 10] = [
    [1572.0, 526.0],
    [1572.0, 260.0],
    [1582.0, 232.0],
    [1600.0, 216.0],
    [1618.0, 214.0],
    [1634.0, 226.0],
    [1641.0, 250.0],
    [1641.0, 526.0],
    [1625.0, 527.0],
    [1590.0, 527.0],
];

/// Concrete walks and slabs, as rectangles of the plan.
const WALKS: [[f32; 4]; 14] = [
    [1392.0, 264.0, 1454.0, 291.0],
    [1034.0, 241.0, 1454.0, 291.0],
    [1034.0, 291.0, 1086.0, 387.0],
    [972.0, 241.0, 1034.0, 314.0],
    [1428.0, 291.0, 1454.0, 796.0],
    [1374.0, 530.0, 1428.0, 662.0],
    [1454.0, 510.0, 1572.0, 690.0],
    [271.0, 534.0, 300.0, 680.0],
    [312.0, 680.0, 361.0, 832.0],
    [361.0, 772.0, 481.0, 805.0],
    [1018.0, 991.0, 1044.0, 1296.0],
    [948.0, 991.0, 1018.0, 1040.0],
    [612.0, 1044.0, 1018.0, 1071.0],
    [1044.0, 1268.5, 1218.0, 1296.0],
];

/// The retaining wall by the stream, from the back of the school round to the drive. The ground outside is some 2.5 m lower.
const RETAINING: [[f32; 2]; 9] = [
    [226.0, 893.0],
    [226.0, 330.0],
    [252.0, 278.0],
    [330.0, 240.0],
    [1390.0, 238.0],
    [1545.0, 50.0],
    [1775.0, -240.0],
    [1905.0, -328.0],
    [2060.0, -360.0],
];

fn retaining() -> Vec<Vec2> {
    RETAINING.map(|[x, y]| at(x, y)).to_vec()
}

/// The fence of the playground, with a gate to the walk by the wing and one to the car park.
fn play_fence() -> Vec<Vec<Vec2>> {
    let [x0, _, x1, y1] = PLAY;
    let line = |list: &[[f32; 2]]| list.iter().map(|&[x, y]| at(x, y)).collect::<Vec<_>>();
    vec![
        line(&[[x0, 805.0], [x0, y1], [952.0, y1]]),
        line(&[[974.0, y1], [x1, y1], [x1, 870.0]]),
    ]
}

fn umbrellas() -> [Vec2; 3] {
    [[1053.0, 787.0], [1106.0, 812.0], [1056.0, 845.0]].map(|[x, y]| at(x, y))
}

const TREES_FRONT: [[f32; 2]; 2] = [[1607.0, 730.0], [1607.0, 330.0]];
const LAMPS: [[f32; 2]; 4] = [[1607.0, 860.0], [1607.0, 245.0], [1862.0, 560.0], [600.0, 1058.0]];

pub fn build(m: &mut Model) {
    // The canopy: a deep flat roof of grey panels on posts of brick.
    let [x0, y0, x1, y1] = CANOPY;
    m.show(Mat::GreyBrick, area([x0, y0, x1, y1]), F + 3.3, F + 4.25);
    m.show(
        Mat::Charcoal,
        area([x0 - 1.5, y0 - 1.5, x1 + 1.5, y1 + 1.5]),
        F + 4.25,
        F + 4.4,
    );
    m.show(Mat::GreyBrick, area([1374.0, 556.0, x0, 646.0]), F + 3.0, F + 3.3);
    for [x, y] in POSTS {
        m.show(Mat::RedBrick, post_plan(at(x, y), 0.4), F - 1.2, F + 2.2);
        m.show(Mat::Cream, post_plan(at(x, y), 0.45), F + 2.2, F + 2.3);
        m.show(Mat::Charcoal, post_plan(at(x, y), 0.14), F + 2.3, F + 3.32);
    }
    m.sign("1027", Mat::Charcoal, at(x1 + 1.7, 600.0), F + 3.65, Vec2::X, 0.035);

    m.sign(
        "Roberts Academy",
        Mat::Charcoal,
        at(1317.6, 1017.0),
        F + 2.75,
        Vec2::X,
        0.032,
    );
    m.sign(
        "at Macon University",
        Mat::Charcoal,
        at(1317.6, 1017.0),
        F + 2.3,
        Vec2::X,
        0.016,
    );
    m.light(at(1512.0, 602.0), F + 3.1, 30_000.0, 9.0);
    // The walk before the doors, the patio and the yard before the cafeteria are level with the floor.
    for r in [
        [1373.6, 530.0, 1428.0, 662.0],
        [1031.0, 749.6, 1158.0, 869.4],
        [1018.0, 991.0, 1044.4, 1040.0],
        [271.0, 540.0, 300.2, 600.0],
        [1034.0, 364.0, 1086.0, 387.6],
        [1034.0, 1184.0, 1074.4, 1210.0],
        [1050.0, 731.6, 1066.4, 749.6],
    ] {
        m.floor(area(r), F - 0.02, 0.35, Mat::Concrete, Mat::Concrete);
    }
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    for plan in asphalt() {
        s.lay(tile, Mat::Asphalt, &plan, 2);
    }
    for r in WALKS {
        s.lay(tile, Mat::Concrete, &area(r), 3);
    }
    s.lay(tile, Mat::TanBrick, &area(PLAY), 3);
    for island in [&ISLAND[..], &NORTH_ISLAND[..]] {
        let plan: Vec<[f32; 2]> = island.iter().map(|&[x, y]| at(x, y).into()).collect();
        s.lay(tile, Mat::Mulch, &wound(plan), 4);
    }
}

fn post(s: &mut Scene, ink: Ink, p: Vec2, radius: f32, y: [f32; 2]) {
    drum(s, ink, [p.x, p.y], (y[0], radius), (y[1], radius), 8, 0.0);
}

/// A straight bar between two points in the air.
fn beam(s: &mut Scene, ink: Ink, a: Vec3, b: Vec3, thick: f32) {
    let d = b - a;
    let flat = Vec3::new(d.x, 0.0, d.z).normalize_or(Vec3::X);
    let along = d.normalize();
    let above = along.cross(flat.cross(Vec3::Y)).normalize_or(Vec3::Y);
    let above = if above.y < 0.0 { -above } else { above };
    outdoors_block(s, ink, (a + b) / 2.0, along, above, Vec3::new(d.length(), thick, thick));
}

fn outdoors_block(s: &mut Scene, paint: Ink, at: Vec3, along: Vec3, above: Vec3, size: Vec3) {
    ink(s, paint, |b| b.tilted_block(at, along, above, size));
}

pub fn draw(s: &mut Scene) {
    const FRAME: Ink = C(0x4aa04a);
    const BLUE: Ink = C(0x24407c);
    let y = |p: Vec2| map::ground(p) + 0.05;
    // The wall by the stream, its cap, and the fence on it.
    for (a, b) in outdoors::pieces(&retaining(), 2.0) {
        let side = (b - a).normalize().perp() * 2.6;
        let (low, high) = [a, b, a + side, b + side, a - side, b - side]
            .map(map::ground)
            .iter()
            .fold((f32::MAX, f32::MIN), |(low, high), &y| (low.min(y), high.max(y)));
        let (mid, along) = ((a + b) / 2.0, b - a);
        let along3 = Vec3::new(along.x, 0.0, along.y).normalize();
        block(
            s,
            C(0xa39a8a),
            Vec3::new(mid.x, (low - 0.4 + high + 0.12) / 2.0, mid.y),
            along3,
            Vec3::new(along.length() + 0.02, high + 0.52 - low, 0.34),
        );
        block(
            s,
            C(0xb8afa0),
            Vec3::new(mid.x, high + 0.17, mid.y),
            along3,
            Vec3::new(along.length() + 0.02, 0.1, 0.4),
        );
        for h in [0.3, 0.75, 1.2] {
            block(
                s,
                DARK,
                Vec3::new(mid.x, high + h, mid.y),
                along3,
                Vec3::new(along.length(), 0.03, 0.03),
            );
        }
        post(s, DARK, a, 0.03, [high + 0.2, high + 1.25]);
    }
    for line in play_fence() {
        fence(s, &line, 1.2, (0.14, 0.012), Mat::Charcoal);
    }
    // Kerbs round the two islands.
    for island in [&ISLAND[..], &NORTH_ISLAND[..]] {
        let line: Vec<Vec2> = island.iter().chain([&island[0]]).map(|&[x, y]| at(x, y)).collect();
        for (a, b) in outdoors::pieces(&line, 2.0) {
            let (mid, d) = ((a + b) / 2.0, b - a);
            block(
                s,
                C(0xcfcabd),
                Vec3::new(mid.x, map::ground(mid) + 0.03, mid.y),
                Vec3::new(d.x, 0.0, d.y).normalize(),
                Vec3::new(d.length() + 0.05, 0.24, 0.16),
            );
        }
    }
    for [x, z] in LAMPS {
        let p = at(x, z);
        let g = map::ground(p);
        drum(s, DARK, [p.x, p.y], (g - 0.1, 0.2), (g + 0.5, 0.13), 10, 0.0);
        post(s, DARK, p, 0.06, [g + 0.5, g + 4.0]);
        drum(
            s,
            M(Mat::LampPale),
            [p.x, p.y],
            (g + 4.0, 0.12),
            (g + 4.45, 0.2),
            8,
            0.0,
        );
        drum(s, DARK, [p.x, p.y], (g + 4.45, 0.23), (g + 4.75, 0.03), 8, 0.0);
    }
    for [x, z] in TREES_FRONT {
        let p = at(x, z);
        for k in 0..4 {
            let way = Vec2::from_angle(k as f32 * 1.6) * 0.35;
            beam(
                s,
                M(Mat::Bark),
                up(p, 0.0),
                up(p, 2.3) + Vec3::new(way.x, 0.0, way.y),
                0.05,
            );
            s.mat(Mat::FreshLeaf).tuft(up(p + way, 2.75), Vec3::splat(0.65));
        }
    }
    for k in 0..12 {
        let p = at(1376.5, 680.0 + 16.0 * k as f32);
        shrub(s, p, 0.24, if k % 3 == 0 { Mat::FreshLeaf } else { Mat::DarkLeaf });
    }
    // The umbrellas like orange flowers over round tables with grey seats.
    for p in umbrellas() {
        post(s, ORANGE, p, 0.04, [F - 0.02, F + 2.5]);
        drum(s, C(0xa9adaf), [p.x, p.y], (F + 0.7, 0.5), (F + 0.74, 0.5), 16, 0.0);
        drum(s, ORANGE, [p.x, p.y], (F + 2.35, 1.9), (F + 2.62, 0.2), 8, 0.0);
        for k in 0..4 {
            let way = Vec2::from_angle(0.78 + k as f32 * std::f32::consts::FRAC_PI_2);
            let q = p + way * 0.95;
            let along = Vec3::new(way.x, 0.0, way.y);
            block(
                s,
                C(0x8d9092),
                Vec3::new(q.x, F + 0.43, q.y),
                along,
                Vec3::new(0.44, 0.03, 0.46),
            );
            block(
                s,
                C(0x8d9092),
                Vec3::new(q.x, F + 0.68, q.y) + along * 0.22,
                along,
                Vec3::new(0.03, 0.5, 0.46),
            );
        }
    }
    // The swings: green arches at three places and an orange beam, with two belts and a round basket.
    let (a, b) = (at(572.0, 792.0), at(572.0, 949.0));
    let g = y(at(572.0, 870.0));
    for p in [a, at(572.0, 868.0), b] {
        for side in [-0.9, 0.9] {
            beam(
                s,
                FRAME,
                Vec3::new(p.x + side, g - 0.05, p.y),
                Vec3::new(p.x, g + 2.4, p.y),
                0.09,
            );
        }
    }
    beam(
        s,
        ORANGE,
        Vec3::new(a.x, g + 2.42, a.y),
        Vec3::new(b.x, g + 2.42, b.y),
        0.1,
    );
    for (z, basket) in [(815.0, false), (845.0, false), (917.0, true)] {
        let p = at(572.0, z);
        for side in [-0.24, 0.24] {
            beam(
                s,
                C(0x8d9092),
                Vec3::new(p.x, g + 2.38, p.y + side),
                Vec3::new(p.x, g + 0.5, p.y + side),
                0.015,
            );
        }
        if basket {
            drum(s, DARK, [p.x, p.y], (g + 0.42, 0.5), (g + 0.5, 0.55), 14, 0.0);
        } else {
            block(
                s,
                DARK,
                Vec3::new(p.x, g + 0.48, p.y),
                Vec3::Z,
                Vec3::new(0.52, 0.05, 0.16),
            );
        }
    }
    // The disc that turns, and the orange funnel for balls.
    let p = at(722.0, 819.0);
    let g = y(p);
    post(s, FRAME, p, 0.07, [g, g + 2.2]);
    drum(s, FRAME, [p.x, p.y], (g + 2.2, 0.8), (g + 2.26, 0.8), 14, 0.0);
    let p = at(694.0, 948.0);
    let g = y(p);
    post(s, FRAME, p, 0.07, [g, g + 2.3]);
    drum(s, ORANGE, [p.x, p.y], (g + 2.2, 0.3), (g + 2.95, 0.72), 10, 0.0);
    // The large frame: three decks on blue posts, joined by bridges, with a green roof, nets, slides and climbers.
    let decks = [
        ([869.0, 906.0], 1.4, 1.0),
        ([825.0, 921.0], 1.2, 1.0),
        ([907.0, 886.0], 1.9, 0.85),
    ];
    for ([x, z], high, half) in decks {
        let p = at(x, z);
        let g = y(p);
        drum(
            s,
            ORANGE,
            [p.x, p.y],
            (g + high - 0.06, half * 0.9),
            (g + high, half * 0.9),
            6,
            0.0,
        );
        for k in 0..6 {
            let q = p + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 6.0) * half * 0.9;
            post(s, BLUE, q, 0.05, [g, g + high + if half > 0.9 { 1.6 } else { 2.2 }]);
            let r = p + Vec2::from_angle((k + 1) as f32 * std::f32::consts::TAU / 6.0) * half * 0.9;
            if k % 2 == 0 {
                for h in [0.35, 0.65, 0.95] {
                    beam(
                        s,
                        ORANGE,
                        Vec3::new(q.x, g + high + h, q.y),
                        Vec3::new(r.x, g + high + h, r.y),
                        0.035,
                    );
                }
            }
        }
    }
    let p = at(825.0, 921.0);
    let g = y(p);
    drum(s, FRAME, [p.x, p.y], (g + 2.85, 1.25), (g + 3.45, 0.35), 4, 0.6);
    let flat = |x: f32, z: f32, h: f32| {
        let p = at(x, z);
        Vec3::new(p.x, y(p) + h, p.y)
    };
    beam(s, ORANGE, flat(838.0, 916.0, 1.2), flat(856.0, 911.0, 1.4), 0.5);
    beam(s, ORANGE, flat(880.0, 901.0, 1.4), flat(897.0, 891.0, 1.9), 0.5);
    // The high slide to the north and the curved one to the south.
    beam(s, FRAME, flat(912.0, 876.0, 1.85), flat(931.0, 822.0, 0.3), 0.3);
    beam(s, FRAME, flat(916.0, 896.0, 1.2), flat(930.0, 928.0, 0.25), 0.3);
    for ([x, z], radius) in [([838.0, 828.0], 1.0), ([816.0, 876.0], 1.35)] {
        let p = at(x, z);
        let g = y(p);
        for k in 0..12 {
            let (a, b) = (
                p + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.0) * radius,
                p + Vec2::from_angle((k + 1) as f32 * std::f32::consts::TAU / 12.0) * radius,
            );
            beam(
                s,
                ORANGE,
                Vec3::new(a.x, g + 0.75, a.y),
                Vec3::new(b.x, g + 0.75, b.y),
                0.06,
            );
            if k < 6 {
                let c = p + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 12.0 + std::f32::consts::PI) * radius;
                beam(
                    s,
                    DARK,
                    Vec3::new(a.x, g + 0.75, a.y),
                    Vec3::new(c.x, g + 0.75, c.y),
                    0.02,
                );
            }
            if k % 3 == 0 {
                post(s, BLUE, a, 0.05, [g, g + 0.8]);
            }
        }
    }
    // Lines of the car parks.
    let mut line = |a: [f32; 2], b: [f32; 2]| {
        let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
        let (mid, d) = ((p + q) / 2.0, q - p);
        let (g, h) = (map::ground(p) + 0.05, map::ground(q) + 0.05);
        beam(s, C(0xe8e8e2), Vec3::new(p.x, g, p.y), Vec3::new(q.x, h, q.y), 0.02);
        let _ = (mid, d);
    };
    for i in 0..7 {
        let x = 660.0 + 48.0 * i as f32;
        line([x, 1074.0], [x, 1168.0]);
    }
    for i in 0..8 {
        let y = 300.0 + 47.0 * i as f32;
        line([1835.0, y], [1926.0, y - 30.0]);
    }
}
