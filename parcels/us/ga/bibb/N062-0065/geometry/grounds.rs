//! The grounds: the drive and the carport, the sunken entry court, the two patios, the deck of the 1980s, the lawns, the
//! creek with its bridge, and the small house on stilts. Places `[x, y]` are pixels of the plan unless they are on the map.

use super::{
    plan::{DRIVE, PATIO, WALK},
    *,
};
use outdoors::{boulder, shrub, steps};

/// The surveyed ground every five metres from here.
const CORNER: Vec2 = Vec2::new(-6010.0, 545.0);
#[rustfmt::skip]
const HEIGHTS: [[f32; 14]; 14] = [
    [55.80, 55.75, 55.58, 55.82, 55.36, 55.29, 55.30, 55.49, 55.37, 55.22, 55.13, 55.05, 54.88, 54.75],
    [55.60, 55.50, 55.42, 54.89, 54.84, 54.78, 54.70, 54.67, 54.45, 54.61, 54.96, 54.76, 54.75, 54.73],
    [55.34, 54.99, 54.85, 53.95, 54.29, 54.00, 53.40, 53.30, 53.30, 53.30, 53.39, 53.34, 53.73, 54.29],
    [54.05, 54.32, 54.00, 53.30, 53.10, 52.95, 53.00, 53.00, 53.00, 53.01, 52.99, 53.10, 53.42, 53.77],
    [52.64, 53.13, 53.13, 53.16, 52.45, 52.95, 52.98, 52.90, 52.67, 52.59, 52.41, 52.48, 52.61, 52.90],
    [51.44, 51.95, 52.08, 52.04, 52.04, 52.23, 52.00, 51.85, 52.01, 51.80, 51.72, 51.84, 52.06, 52.27],
    [50.22, 50.67, 51.65, 52.00, 52.00, 52.25, 52.00, 51.77, 51.33, 51.10, 51.17, 51.38, 51.57, 51.87],
    [49.14, 49.70, 50.08, 50.68, 50.60, 50.60, 50.60, 50.35, 50.55, 50.50, 50.57, 50.91, 51.21, 51.52],
    [48.93, 49.30, 49.18, 49.40, 49.40, 49.60, 49.90, 50.10, 49.75, 49.69, 49.72, 50.22, 50.81, 51.15],
    [49.53, 49.11, 48.76, 48.90, 48.90, 48.91, 48.78, 48.80, 48.84, 48.82, 48.80, 49.31, 49.92, 50.32],
    [50.07, 49.23, 48.64, 48.50, 48.49, 48.47, 48.35, 48.34, 48.16, 48.13, 48.07, 48.23, 48.62, 49.26],
    [51.85, 50.83, 49.62, 47.81, 47.58, 47.57, 47.34, 47.20, 47.53, 47.50, 47.57, 47.65, 47.91, 48.11],
    [53.21, 52.13, 51.36, 49.74, 48.09, 47.97, 47.85, 47.81, 47.65, 47.50, 47.23, 47.38, 47.23, 47.16],
    [53.18, 52.20, 51.33, 49.93, 48.40, 47.91, 47.84, 47.76, 47.53, 47.34, 47.16, 47.13, 47.09, 47.27],
];

/// The height of a point of the ground grid, which is `natural` away from here.
pub fn level(p: Vec2, natural: f32) -> f32 {
    outdoors::surveyed(&HEIGHTS, CORNER, p, natural)
}

/// The concrete patio by the kitchen, and the two levels of the deck.
const YARD: f32 = 52.5;
const DECK: f32 = MID - 0.05;
const STAGE: f32 = 51.15;

fn drive() -> Vec<[f32; 2]> {
    vec![
        [-5985.25, 558.0],
        [-5984.0, 557.3],
        [-5971.5, 557.0],
        [-5966.0, 559.0],
        [-5957.0, 558.6],
        [-5948.0, 557.2],
        [-5943.4, 554.2],
        [-5938.8, 557.6],
        [-5944.0, 559.6],
        [-5953.0, 561.0],
        [-5963.0, 562.0],
        [-5969.0, 563.6],
        [-5971.0, 567.0],
        [-5972.6, 567.6],
        [-5985.25, 567.6],
    ]
}

fn creek() -> Vec<Vec2> {
    [
        [-6012.0, 586.5],
        [-6007.5, 589.0],
        [-6003.0, 594.5],
        [-5996.0, 598.6],
        [-5992.0, 599.2],
        [-5988.0, 600.6],
        [-5984.0, 600.9],
        [-5980.0, 599.6],
        [-5976.0, 600.0],
        [-5972.0, 601.7],
        [-5964.0, 602.8],
        [-5952.0, 603.7],
    ]
    .map(Vec2::from)
    .to_vec()
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // Fallen leaves under the trees and round the house, ivy on the bank, and grass in front and behind.
    s.lay(
        tile,
        Mat::Mulch,
        &[
            [-6012.0, 552.0],
            [-5996.0, 542.0],
            [-5946.0, 555.5],
            [-5949.0, 562.0],
            [-5971.0, 569.0],
            [-5971.0, 589.0],
            [-6012.0, 589.0],
        ],
        1,
    );
    s.lay(
        tile,
        Mat::Ivy,
        &[
            [-6004.0, 549.0],
            [-5988.0, 546.0],
            [-5984.0, 555.0],
            [-5993.5, 556.5],
            [-5998.0, 566.0],
            [-6004.0, 566.0],
        ],
        2,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[
            [-5969.5, 566.5],
            [-5966.0, 564.5],
            [-5952.0, 562.2],
            [-5948.0, 570.0],
            [-5953.0, 581.0],
            [-5968.0, 584.0],
            [-5970.0, 575.0],
        ],
        2,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[
            [-6000.0, 590.5],
            [-5984.0, 588.4],
            [-5967.0, 588.0],
            [-5955.0, 592.0],
            [-5957.0, 600.5],
            [-5976.0, 598.6],
            [-5988.0, 599.0],
            [-6000.0, 595.5],
        ],
        2,
    );
    s.lay(
        tile,
        Mat::Lawn,
        &[
            [-5992.0, 601.6],
            [-5984.0, 602.4],
            [-5976.0, 601.8],
            [-5976.0, 607.0],
            [-5990.0, 606.5],
        ],
        2,
    );
    let line = creek();
    for (wide, mat, order) in [(2.6, Mat::Dirt, 3), (1.0, Mat::Water, 4)] {
        for w in line.windows(2) {
            s.lay(tile, mat, &Model::band(w[0], w[1], wide), order);
        }
        for p in &line[1..line.len() - 1] {
            s.lay(tile, mat, &outdoors::round(*p, wide / 2.0, 10), order);
        }
    }
    s.lay(tile, Mat::Asphalt, &drive(), 3);
}

/// A row of dry stones as wide as a wall, from one place on the map to another.
fn stones(s: &mut Scene, a: Vec2, b: Vec2, thick: f32, y: [f32; 2]) {
    let side = runs::Side {
        wall: STONES[1],
        trim: DUSK,
        kind: runs::Kind::Stone(STONES),
        floor: None,
    };
    let by = (b - a).normalize().perp() * thick / 2.0;
    let run = |a: Vec2, b: Vec2| runs::Run {
        a,
        b,
        sides: [side, side],
        thick: [thick / 2.0, thick / 2.0],
        foot: y[0],
        high: y[1],
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes: Vec::new(),
    };
    run(a + by, b + by).draw(s);
    // Its ends, and the flat stones on top.
    let along = (b - a).normalize() * 0.03;
    for (p, q) in [(b + by + along, b - by + along), (a - by - along, a + by - along)] {
        runs::Run {
            thick: [0.02, 0.02],
            ..run(p, q)
        }
        .draw(s);
    }
    let d = (b - a).normalize();
    let middle = (a + b) / 2.0;
    block(
        s,
        STONES[2],
        Vec3::new(middle.x, y[1] + 0.03, middle.y),
        Vec3::new(d.x, 0.0, d.y),
        Vec3::new(a.distance(b) + 0.12, 0.06, thick + 0.12),
    );
}

/// Low walls and piers of stone out of doors: the ends of the middle line on the map, how thick, and the foot and top.
fn masonry() -> Vec<(Vec2, Vec2, f32, [f32; 2])> {
    let low = |x: f32, y0: f32, y1: f32| (at(x, y0), at(x, y1), 0.36, [51.4, 52.98]);
    let mut all = vec![
        low(680.0, 886.0, 912.0),
        low(681.0, 1023.0, 1071.0),
        low(682.0, 1180.0, 1228.0),
        low(684.0, 1326.0, 1368.0),
        (at(700.0, 1398.0), at(716.0, 1420.0), 0.36, [51.4, 52.9]),
        (at(692.0, 890.0), at(738.0, 890.0), 0.3, [52.0, 53.45]),
        // The planter by the patio, the piers along the patio's edge, and what holds it up.
        (at(630.0, 350.0), at(630.0, 533.0), 0.24, [51.6, 52.9]),
        (at(630.0, 353.0), at(676.0, 353.0), 0.24, [51.6, 52.9]),
        // The base of the carport's north side.
        (at(1127.0, 620.0), at(1127.0, 886.0), 0.24, [52.4, DRIVE + 0.34]),
    ];
    for x in [392.0, 470.0, 548.0, 622.0] {
        all.push((at(x - 8.0, 292.0), at(x + 8.0, 292.0), 0.4, [PATIO - 0.4, PATIO + 0.85]));
    }
    let curve = [
        [-5985.2, 557.85],
        [-5984.9, 556.9],
        [-5984.0, 556.35],
        [-5982.8, 556.25],
        [-5981.6, 555.7],
    ]
    .map(Vec2::from);
    for w in curve.windows(2) {
        all.push((w[0], w[1], 0.3, [52.6, 53.75]));
    }
    all
}

/// The stone under the edges of the entry's slate and of the patio, which one steps over.
fn edges() -> [(Vec2, Vec2, f32, [f32; 2]); 3] {
    [
        (at(386.0, 886.0), at(672.0, 886.0), 0.16, [51.3, WALK - 0.09]),
        (at(388.0, 286.0), at(628.0, 286.0), 0.22, [49.0, PATIO - 0.09]),
        (at(387.5, 288.0), at(387.5, 350.0), 0.2, [49.0, PATIO - 0.09]),
    ]
}

/// Pipes between the piers: their ends, and their height.
fn pipes() -> Vec<([f32; 2], [f32; 2], f32)> {
    let mut all = vec![
        ([680.0, 912.0], [681.0, 1023.0], 52.78),
        ([681.0, 1071.0], [682.0, 1180.0], 52.78),
        ([682.0, 1228.0], [684.0, 1326.0], 52.78),
        ([684.0, 1368.0], [700.0, 1398.0], 52.74),
    ];
    for y in [PATIO + 0.4, PATIO + 0.78] {
        all.extend([
            ([400.0, 292.0], [462.0, 292.0], y),
            ([478.0, 292.0], [540.0, 292.0], y),
            ([556.0, 292.0], [614.0, 292.0], y),
            ([388.0, 296.0], [388.0, 350.0], y),
        ]);
    }
    all
}

/// The slatted screens: the ends, and the foot and top.
const SCREENS: [([f32; 2], [f32; 2], [f32; 2]); 2] = [
    ([678.0, 350.0], [678.0, 535.0], [52.6, 54.35]),
    ([871.0, 645.0], [871.0, 766.0], [DRIVE, DRIVE + 1.75]),
];

/// Posts of steel under the edges of the roofs: places, and the heights of their feet and tops.
fn posts() -> Vec<([f32; 2], [f32; 2])> {
    let walk = [400.0, 500.0, 600.0].map(|x| ([x, 876.0], [WALK, 55.5]));
    let mut all = walk.to_vec();
    for x in [876.0, 998.0, 1116.0] {
        all.extend([([x, 874.0], [DRIVE, 55.42]), ([x, 629.0], [DRIVE, 55.75])]);
    }
    all.extend([([1116.0, 702.0], [DRIVE, 56.15]), ([1116.0, 790.0], [DRIVE, 56.05])]);
    all
}

/// Railings of the deck, with the height of the floor that each stands on.
const RAILS: [([f32; 2], [f32; 2], f32); 6] = [
    ([152.0, 357.0], [44.0, 357.0], DECK),
    ([42.0, 360.0], [42.0, 497.0], DECK),
    ([-34.0, 722.0], [36.0, 722.0], DECK),
    ([36.0, 722.0], [36.0, 794.0], DECK),
    ([38.0, 374.0], [-34.0, 374.0], STAGE),
    ([-34.0, 726.5], [-62.0, 726.5], STAGE),
];
const TUB: [f32; 4] = [48.0, 612.0, 126.0, 698.0];
/// The lower deck: its outline, and the three flights down from it to the lawn, by the middles of their heads and feet.
const FLOOR_BELOW: [[f32; 2]; 7] = [
    [-34.0, 372.0],
    [40.0, 372.0],
    [40.0, 497.0],
    [-34.0, 557.0],
    [-34.0, 728.0],
    [-62.0, 728.0],
    [-120.0, 640.0],
];

/// The steps from the lower deck to the lawn: how deep each is, in pixels, how high, and how many.
const TREAD: f32 = 9.0;
const RISE: f32 = 0.165;
const TREADS: usize = 13;

/// The lower deck with its long sides moved out by so many pixels.
fn outward(by: f32) -> Vec<[f32; 2]> {
    let [first, bend, turn, last] = [FLOOR_BELOW[0], [-120.0, 470.0], FLOOR_BELOW[6], FLOOR_BELOW[5]].map(Vec2::from);
    let out = [(bend, first), (turn, bend), (last, turn)].map(|(a, b): (Vec2, Vec2)| {
        let d = (b - a).normalize();
        Vec2::new(-d.y, d.x) * if (-d.y) < 0.0 { 1.0 } else { -1.0 }
    });
    let miter = |a: Vec2, b: Vec2| (a + b) / (1.0 + a.dot(b)) * by;
    let points = [
        first,
        first + out[0] * by,
        bend + miter(out[0], out[1]),
        turn + miter(out[1], out[2]),
        last + out[2] * by,
        last,
    ];
    let mut plan: Vec<_> = points.into_iter().map(|p| at(p.x, p.y).to_array()).collect();
    plan.dedup();
    if by == 0.0 {
        plan = [first, bend, turn, last].map(|p| at(p.x, p.y).to_array()).to_vec();
    }
    wound(plan)
}

/// The boards that close the decks underneath: their ends, and their top.
const SKIRTS: [([f32; 2], [f32; 2], f32); 9] = [
    ([155.0, 357.5], [43.5, 357.5], DECK),
    ([43.5, 357.5], [43.5, 497.0], DECK),
    ([43.5, 497.0], [-32.5, 558.5], STAGE),
    ([-32.5, 558.5], [-32.5, 720.5], STAGE),
    ([-32.5, 720.5], [37.5, 720.5], DECK),
    ([37.5, 720.5], [37.5, 798.5], DECK),
    ([37.5, 798.5], [155.0, 798.5], DECK),
    ([42.0, 373.5], [-34.0, 373.5], STAGE),
    ([-34.0, 726.5], [-62.0, 726.5], STAGE),
];

/// The round bed with a tree in it, by the kitchen's patio.
const PLANTER: [f32; 2] = [-5995.6, 563.6];

/// Plants in red pots: places, what they stand on, and their size.
const POTS: [(f32, f32, f32, f32, Mat); 7] = [
    (440.0, 870.0, WALK, 0.22, Mat::FreshLeaf),
    (618.0, 868.0, WALK, 0.2, Mat::FreshLeaf),
    (-100.0, 480.0, STAGE, 0.24, Mat::Plum),
    (-100.0, 630.0, STAGE, 0.24, Mat::Plum),
    (470.0, 292.0, PATIO + 0.91, 0.24, Mat::DarkLeaf),
    (548.0, 292.0, PATIO + 0.91, 0.24, Mat::DarkLeaf),
    (622.0, 292.0, PATIO + 0.91, 0.24, Mat::DarkLeaf),
];
/// The cannas and bananas by the low wall, and how tall they are.
const CANNAS: [(f32, f32, f32); 4] = [
    (662.0, 960.0, 1.3),
    (662.0, 1130.0, 1.2),
    (664.0, 1290.0, 1.6),
    (560.0, 1010.0, 0.8),
];
/// The garden tables under their umbrellas, and the grill.
const TABLES: [([f32; 2], f32, Ink); 2] = [
    ([520.0, 420.0], PATIO, C(0x9db56a)),
    ([800.0, 705.0], YARD, C(0xb3202c)),
];
const GRILL: [f32; 2] = [402.0, 325.0];
const FOOTING: [f32; 4] = [112.0, 802.0, 156.0, 1041.0];

fn shrubs() -> Vec<([f32; 2], f32, Mat)> {
    let (dark, fresh) = (Mat::DarkLeaf, Mat::FreshLeaf);
    vec![
        // At the ends of the bedrooms, along the back, on the bank over the drive, and by the lawn.
        ([-5970.6, 584.2], 0.6, dark),
        ([-5970.7, 582.6], 0.55, dark),
        ([-5970.9, 581.0], 0.5, dark),
        ([-5972.0, 574.0], 0.5, fresh),
        ([-5972.0, 572.6], 0.45, dark),
        ([-5976.0, 585.0], 0.4, dark),
        ([-5979.5, 585.3], 0.4, fresh),
        ([-5984.0, 587.4], 0.45, dark),
        ([-5970.0, 554.6], 1.1, fresh),
        ([-5974.5, 554.3], 0.6, dark),
        ([-5966.5, 556.0], 0.7, dark),
        ([-5962.0, 555.8], 0.5, fresh),
        ([-5957.5, 556.0], 0.55, dark),
        ([-5984.6, 554.0], 0.6, dark),
        ([-5988.8, 554.2], 0.7, dark),
        ([-5992.6, 555.4], 0.6, fresh),
        ([-5993.8, 603.4], 0.6, dark),
        ([-5987.4, 598.6], 0.5, dark),
        ([-5968.0, 599.4], 0.6, dark),
        ([-5975.0, 604.6], 1.0, fresh),
        ([-5990.6, 607.0], 1.2, fresh),
        ([-6000.5, 575.6], 0.7, fresh),
        ([-6001.0, 578.4], 0.8, dark),
        // On the bank behind the carport.
        ([at_x(590.0), at_z(1160.0)], 0.5, dark),
        ([at_x(572.0), at_z(1105.0)], 0.45, dark),
        ([at_x(655.0), at_z(1158.0)], 0.45, fresh),
        ([at_x(725.0), at_z(1162.0)], 0.5, dark),
        ([at_x(800.0), at_z(1158.0)], 0.45, dark),
        ([at_x(880.0), at_z(1160.0)], 0.5, fresh),
        // In the patio's planter.
        ([at_x(395.0), at_z(652.0)], 0.35, dark),
        ([at_x(440.0), at_z(652.0)], 0.33, dark),
        ([at_x(490.0), at_z(653.0)], 0.3, fresh),
    ]
}

const fn at_x(y: f32) -> f32 {
    -5999.0 + (y - 324.9) * SCALE
}
const fn at_z(x: f32) -> f32 {
    585.0 - (x - 29.6) * SCALE
}

static STILTS: LazyLock<Site> = LazyLock::new(|| Site::new(-5982.6, 604.6, 12.0));
const STILT_FLOOR: f32 = 49.5;

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(r), y, 0.12, mat, Mat::Bark);
    for r in [
        [678.0, 531.0, 868.0, 767.0],
        [868.0, 560.0, 906.0, 623.0],
        [650.0, 292.0, 682.0, 350.0],
        [682.0, 292.0, 800.0, 531.0],
    ] {
        floor(m, r, YARD, Mat::Concrete);
    }
    steps(m, at(625.0, 321.0), at(650.5, 321.0), 1.4, [PATIO, YARD], Mat::Slate);
    steps(m, at(888.0, 589.0), at(888.0, 624.0), 0.9, [YARD, DRIVE], Mat::Concrete);
    // The deck, in two levels.
    for r in [
        [42.0, 356.0, 156.0, 558.0],
        [-34.0, 558.0, 156.0, 722.0],
        [36.0, 722.0, 156.0, 800.0],
    ] {
        floor(m, r, DECK, Mat::Maroon);
    }
    let corner = [[42.0, 497.0], [42.0, 558.0], [-34.0, 558.0]]
        .map(|[x, y]| at(x, y).to_array())
        .to_vec();
    m.floor(wound(corner), DECK, 0.12, Mat::Maroon, Mat::Bark);
    m.floor(outward(0.0), STAGE, 0.12, Mat::Maroon, Mat::Bark);
    let rest = [
        FLOOR_BELOW[0],
        FLOOR_BELOW[1],
        FLOOR_BELOW[2],
        FLOOR_BELOW[3],
        FLOOR_BELOW[4],
        FLOOR_BELOW[5],
    ];
    for piece in [&rest[..4], &[rest[0], rest[3], rest[4], rest[5]]] {
        m.floor(
            wound(piece.iter().map(|&[x, y]| at(x, y).to_array()).collect()),
            STAGE,
            0.12,
            Mat::Maroon,
            Mat::Bark,
        );
    }
    // The steps between them follow the upper one's edge.
    for i in 1..5 {
        let d = 11.0 * i as f32;
        let plan = [
            [40.0, 725.0],
            [40.0, 497.0 - 1.287 * d],
            [-34.0 - d, 557.0 - 0.477 * d],
            [-34.0 - d, 725.0],
        ];
        m.floor(
            wound(plan.map(|[x, y]| at(x, y).to_array()).to_vec()),
            DECK - 0.18 * i as f32,
            0.178,
            Mat::Maroon,
            Mat::Bark,
        );
    }
    // Each step down to the lawn goes round three sides.
    for i in 1..TREADS {
        m.floor(
            outward(i as f32 * TREAD),
            STAGE - RISE * i as f32,
            RISE - 0.002,
            Mat::Maroon,
            Mat::Bark,
        );
    }
    let [head, foot] = [0.0, TREAD * (TREADS - 1) as f32].map(|by| {
        let p = Vec2::from(FLOOR_BELOW[5]) + Vec2::new(-0.835, 0.55) * by + Vec2::new(0.55, 0.835) * -4.0;
        at(p.x, p.y)
    });
    outdoors::handrail(m, foot, head, [STAGE - RISE * (TREADS - 1) as f32, STAGE], Mat::Maroon);
    m.solid(Mat::Maroon, area(TUB), DECK, DECK + 0.78);
    m.solid(
        Mat::Charcoal,
        area([TUB[0] - 1.0, TUB[1] - 1.0, TUB[2] + 1.0, TUB[3] + 1.0]),
        DECK + 0.78,
        DECK + 0.9,
    );
    for [x, y] in [[28.0, 604.0], [28.0, 716.0]] {
        m.solid(Mat::Maroon, post_plan(at(x, y), 0.07), DECK, 54.3);
    }
    // The bridge of planks over the creek.
    let (a, b) = (Vec2::new(-5991.4, 596.9), Vec2::new(-5990.6, 601.9));
    let y = [a, b].map(|p| map::ground(p) + 0.06);
    m.ramp(
        a,
        b,
        1.35,
        y[0].max(48.0),
        y[1].max(47.95),
        0.12,
        Mat::Maroon,
        Mat::Bark,
    );
    // Garden chairs round the tables.
    for ([x, y], floor, _) in TABLES {
        for way in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            crate::city::world::furniture::chair(m, at(x, y) - way * 0.85, way, floor, Mat::Charcoal, Mat::Rubber);
        }
    }
    m.light(at(520.0, 850.0), 54.6, 16_000.0, 6.0);
    m.light(at(1000.0, 750.0), 55.2, 20_000.0, 7.0);
}

fn rail(s: &mut Scene, a: Vec2, b: Vec2, floor: f32, ink: Ink) {
    let d = (b - a).normalize();
    let along = Vec3::new(d.x, 0.0, d.y);
    let long = a.distance(b);
    let mid = Vec3::new((a.x + b.x) / 2.0, 0.0, (a.y + b.y) / 2.0);
    for (y, tall, thick) in [(0.9, 0.05, 0.11), (0.12, 0.05, 0.05)] {
        block(s, ink, mid + Vec3::Y * (floor + y), along, Vec3::new(long, tall, thick));
    }
    let count = (long / 0.14).round().max(1.0) as usize;
    for i in 0..=count {
        let p = a.lerp(b, i as f32 / count as f32);
        let post = i == 0 || i == count || i % 12 == 0;
        block(
            s,
            ink,
            Vec3::new(p.x, floor + 0.44, p.y),
            along,
            if post {
                Vec3::new(0.09, 0.88, 0.09)
            } else {
                Vec3::new(0.035, 0.76, 0.035)
            },
        );
    }
}

pub fn draw(s: &mut Scene) {
    for (p, size, leaf) in shrubs() {
        shrub(s, p.into(), size, leaf);
    }
    for (a, b, thick, y) in masonry().into_iter().chain(edges()) {
        stones(s, a, b, thick, y);
    }
    let pipe = |s: &mut Scene, a: Vec2, b: Vec2, y: f32| {
        let d = (b - a).normalize();
        block(
            s,
            RED,
            Vec3::new((a.x + b.x) / 2.0, y, (a.y + b.y) / 2.0),
            Vec3::new(d.x, 0.0, d.y),
            Vec3::new(a.distance(b), 0.055, 0.055),
        );
    };
    for (a, b, y) in pipes() {
        pipe(s, at(a[0], a[1]), at(b[0], b[1]), y);
    }
    for (p, [low, high]) in posts() {
        drum(s, RED, at(p[0], p[1]).to_array(), (low, 0.045), (high, 0.045), 10, 0.0);
    }
    // Beams on the posts, with the ends of the rafters.
    for (a, b, y) in [
        ([390.0, 876.0], [690.0, 876.0], 55.48),
        ([690.0, 876.0], [1124.0, 876.0], 55.4),
        ([868.0, 629.0], [1124.0, 629.0], 55.7),
    ] {
        let (p, q) = (at(a[0], a[1]), at(b[0], b[1]));
        block(
            s,
            BEAM,
            Vec3::new((p.x + q.x) / 2.0, y - 0.04, (p.y + q.y) / 2.0),
            -Vec3::Z,
            Vec3::new(p.distance(q), 0.2, 0.1),
        );
    }
    for (a, b, [low, high]) in SCREENS {
        let (a, b) = (at(a[0], a[1]), at(b[0], b[1]));
        let d = (b - a).normalize();
        let along = Vec3::new(d.x, 0.0, d.y);
        let mid = Vec3::new((a.x + b.x) / 2.0, 0.0, (a.y + b.y) / 2.0);
        let rows = ((high - low) / 0.23) as usize;
        for i in 0..rows {
            block(
                s,
                RED,
                mid + Vec3::Y * (low + 0.12 + 0.23 * i as f32),
                along,
                Vec3::new(a.distance(b), 0.15, 0.04),
            );
        }
        for i in 0..=3 {
            let p = a.lerp(b, i as f32 / 3.0);
            block(
                s,
                RED,
                Vec3::new(p.x, (low + high) / 2.0, p.y),
                along,
                Vec3::new(0.14, high - low, 0.075),
            );
        }
    }
    lattice(s);
    deck(s);
    court(s);
    mural(s);
    backyard(s);
}

/// Three panels of square lattice at the carport's north end.
fn lattice(s: &mut Scene) {
    let f = SITE.behind(on([1124.0, 0.0])[1]);
    for ([y0, y1], high) in [([636.0, 696.0], 55.3), ([712.0, 780.0], 55.75), ([798.0, 868.0], 55.2)] {
        let [a, b] = [-on([0.0, y1])[0], -on([0.0, y0])[0]];
        for (u, y) in [
            ([a, b], [DRIVE + 0.4, DRIVE + 0.48]),
            ([a, b], [high - 0.08, high]),
            ([a, a + 0.08], [DRIVE + 0.48, high - 0.08]),
            ([b - 0.08, b], [DRIVE + 0.48, high - 0.08]),
        ] {
            slab(s, RED, f, u, y, [-0.04, 0.02]);
        }
        for i in 1..((b - a) / 0.13) as usize {
            let u = a + 0.13 * i as f32;
            slab(
                s,
                RED,
                f,
                [u - 0.02, u + 0.02],
                [DRIVE + 0.48, high - 0.08],
                [-0.01, 0.0],
            );
        }
        for i in 1..((high - DRIVE - 0.5) / 0.13) as usize {
            let y = DRIVE + 0.45 + 0.13 * i as f32;
            slab(s, RED, f, [a + 0.08, b - 0.08], [y - 0.02, y + 0.02], [-0.02, -0.01]);
        }
    }
}

fn deck(s: &mut Scene) {
    let wood = [C(0x7c3a33), C(0x86433a), C(0x71332d)];
    let mut dice = Dice(1980);
    // Its boards, a hand wide.
    for (y0, y1, x0, x1, top) in [
        (358.0, 556.0, 44.0, 155.0, DECK),
        (560.0, 720.0, -32.0, 155.0, DECK),
        (722.0, 798.0, 38.0, 155.0, DECK),
    ] {
        let ([u0, v0], [u1, v1]) = (on([x0, y0]), on([x1, y1]));
        let rows = ((u1 - u0) / 0.14).round();
        let step = (u1 - u0) / rows;
        for i in 0..rows as usize {
            let u = u0 + step * i as f32;
            SITE.level(
                s,
                wood[(dice.roll() * 3.0) as usize % 3],
                &[[u, v0], [u + step - 0.012, v0], [u + step - 0.012, v1], [u, v1]],
                top + 0.006,
                true,
            );
        }
    }
    for (a, b, floor) in RAILS {
        rail(s, at(a[0], a[1]), at(b[0], b[1]), floor, RED);
    }
    // The upright boards under it.
    for (a, b, top) in SKIRTS {
        let (a, b) = (at(a[0], a[1]), at(b[0], b[1]));
        let d = (b - a).normalize();
        let count = (a.distance(b) / 0.14).round();
        for i in 0..count as usize {
            let p = a.lerp(b, (i as f32 + 0.5) / count);
            let y = [48.0, top - 0.125];
            block(
                s,
                wood[i % 3],
                Vec3::new(p.x, (y[0] + y[1]) / 2.0, p.y),
                Vec3::new(d.x, 0.0, d.y),
                Vec3::new(a.distance(b) / count - 0.006, y[1] - y[0], 0.035),
            );
        }
    }
    let ([u0, v0], [u1, v1]) = (on([FOOTING[0], FOOTING[1]]), on([FOOTING[2], FOOTING[3]]));
    SITE.cuboid(s, C(0x57443a), [u0, u1], [48.0, MID - 0.23], [v0, v1 - 0.01]);
    // The slatted roof over the tub.
    let [low, high] = [54.42, 54.9];
    let ([u0, v0], [u1, v1]) = (on([20.0, 594.0]), on([106.0, 726.0]));
    for i in 0..18 {
        let t = i as f32 / 17.0;
        let (v, y) = (v0 + (v1 - v0) * t, low + (high - low) * t);
        SITE.cuboid(s, RED, [u0, u1], [y, y + 0.03], [v - 0.035, v + 0.035]);
    }
    for u in [u0 + 0.25, (u0 + u1) / 2.0, u1 - 0.25] {
        let f = SITE.left(u);
        bar(s, RED, f, [-v0, low - 0.07], [-v1, high - 0.07], 0.12, [-0.03, 0.03]);
    }
    SITE.cuboid(
        s,
        RED,
        [u0, u1],
        [54.22, 54.34],
        [on([26.0, 0.0])[1], on([30.0, 0.0])[1]],
    );
    // The porch's brick posts.
    for [x, y] in [[40.0, 806.0], [40.0, 920.0], [40.0, 1035.0]] {
        let p = at(x, y);
        block(
            s,
            C(0xa58454),
            Vec3::new(p.x, (48.6 + MID - 0.4) / 2.0, p.y),
            Vec3::X,
            Vec3::new(0.32, MID - 0.4 - 48.6, 0.32),
        );
    }
}

fn flowerpot(s: &mut Scene, p: Vec2, floor: f32, size: f32, leaf: Mat) {
    lathe(
        s,
        C(0x6d221f),
        p.to_array(),
        &[
            (floor, size * 0.6),
            (floor + size * 1.4, size),
            (floor + size * 1.55, size * 1.08),
            (floor + size * 1.62, size * 0.8),
        ],
        16,
        0.0,
    );
    s.mat(leaf).tuft(
        Vec3::new(p.x, floor + size * 2.6, p.y),
        Vec3::new(size * 0.9, size * 1.5, size * 0.9),
    );
}

/// The entry court and the patios: benches, pots, pebbles, a boulder and garden chairs.
fn court(s: &mut Scene) {
    for (p, y, size) in [
        (at(560.0, 905.0), 52.0, 0.3),
        (at(400.0, 896.0), 52.0, 0.34),
        (at(600.0, 1050.0), 51.9, 0.26),
    ] {
        boulder(s, p, y - map::ground(p), size);
    }
    for (x, y, floor, size, leaf) in POTS {
        flowerpot(s, at(x, y), floor, size, leaf);
    }
    for (x, y, tall) in CANNAS {
        broad(s, at(x, y), tall);
    }
    super::inside::pebbles(s, [390.0, 292.0, 622.0, 531.0], PATIO + 0.012, 9.0);
    super::inside::pebbles(s, [390.0, 533.0, 454.0, 572.0], PATIO + 0.012, 9.0);
    for ([x, y], floor, cloth) in TABLES {
        let p = at(x, y);
        drum(
            s,
            BLACK,
            p.to_array(),
            (floor + 0.7, 0.62),
            (floor + 0.74, 0.62),
            8,
            0.0,
        );
        drum(s, BLACK, p.to_array(), (floor, 0.28), (floor + 0.06, 0.24), 12, 0.0);
        drum(
            s,
            BLACK,
            p.to_array(),
            (floor + 0.06, 0.03),
            (floor + 2.45, 0.025),
            8,
            0.0,
        );
        drum(s, cloth, p.to_array(), (floor + 2.1, 1.35), (floor + 2.5, 0.04), 8, 0.0);
        drum(s, cloth, p.to_array(), (floor + 2.0, 1.36), (floor + 2.1, 1.35), 8, 0.0);
    }
    let ([u, v], y) = (on(GRILL), PATIO);
    SITE.cuboid(s, BLACK, [u - 0.05, u + 0.05], [y, y + 0.75], [v - 0.05, v + 0.05]);
    SITE.cuboid(s, BLACK, [u - 0.3, u + 0.3], [y, y + 0.05], [v - 0.22, v + 0.22]);
    SITE.cuboid(
        s,
        BLACK,
        [u - 0.32, u + 0.32],
        [y + 0.75, y + 1.0],
        [v - 0.22, v + 0.22],
    );
    SITE.cuboid(
        s,
        C(0x33302e),
        [u - 0.32, u + 0.32],
        [y + 1.0, y + 1.16],
        [v - 0.2, v + 0.14],
    );
    SITE.cuboid(
        s,
        STEEL,
        [u - 0.26, u + 0.26],
        [y + 1.03, y + 1.06],
        [v - 0.25, v - 0.22],
    );
    // The bench by the door, against the stone.
    let ([u, v], y) = (on([400.0, 842.0]), WALK);
    SITE.cuboid(
        s,
        C(0x3a302a),
        [u - 0.6, u + 0.6],
        [y + 0.4, y + 0.45],
        [v - 0.18, v + 0.24],
    );
    for i in 0..9 {
        let u = u - 0.56 + 0.14 * i as f32;
        SITE.cuboid(
            s,
            C(0x3a302a),
            [u - 0.02, u + 0.02],
            [y + 0.45, y + 0.9],
            [v - 0.18, v - 0.15],
        );
    }
    SITE.cuboid(
        s,
        C(0x3a302a),
        [u - 0.6, u + 0.6],
        [y + 0.9, y + 0.96],
        [v - 0.19, v - 0.14],
    );
    for [du, dv] in [[-0.57, -0.16], [0.57, -0.16], [-0.57, 0.2], [0.57, 0.2]] {
        SITE.cuboid(
            s,
            C(0x3a302a),
            [u + du - 0.025, u + du + 0.025],
            [y, y + 0.4],
            [v + dv - 0.025, v + dv + 0.025],
        );
    }
}

/// Long dark leaves, as of the cannas and bananas by the low wall.
fn broad(s: &mut Scene, p: Vec2, tall: f32) {
    let foot = map::ground(p);
    for i in 0..7 {
        let way = Vec2::from_angle(i as f32 * 2.4);
        let at = |t: f32, side: f32| {
            Vec3::new(
                p.x + way.x * 0.28 * t * t - way.y * side,
                foot + tall * t,
                p.y + way.y * 0.28 * t * t + way.x * side,
            )
        };
        let points = [
            at(0.1, 0.0),
            at(0.65, 0.13),
            at(1.0 - 0.06 * i as f32, 0.0),
            at(0.65, -0.13),
        ];
        for flip in [1.0, -1.0] {
            sheet3(
                s,
                C(0x5a3a2e),
                &points,
                points[1] + Vec3::new(way.x, 0.6, way.y) * 40.0 * flip,
            );
        }
    }
}

/// The painting on the closets' doors and beside the kitchen's: leaves, waves and flowers in bright colours, of our own.
fn mural(s: &mut Scene) {
    let doors = [-on([866.0, 0.0])[1], -on([682.0, 0.0])[1]];
    painted(
        s,
        SITE.left(on([0.0, 767.0])[0]),
        doors,
        [YARD + 0.12, 55.35],
        26,
        true,
        39,
    );
    let wall = SITE.behind(on([680.0, 0.0])[1]);
    painted(
        s,
        wall,
        [-on([0.0, 764.0])[0], -on([0.0, 706.0])[0]],
        [YARD + 0.12, 54.6],
        8,
        false,
        7,
    );
    painted(
        s,
        wall,
        [-on([0.0, 628.0])[0], -on([0.0, 576.0])[0]],
        [YARD + 0.12, 54.4],
        6,
        false,
        23,
    );
}

fn painted(s: &mut Scene, f: Face, [a, b]: [f32; 2], [low, high]: [f32; 2], leaves: usize, sky: bool, seed: u32) {
    let mut dice = Dice(seed);
    if sky {
        slab(s, C(0x2f7fa8), f, [a, b], [low, high], [0.0, 0.006]);
    } else {
        // A wave along the foot of the wall.
        let crest: Vec<[f32; 2]> = (0..=10)
            .map(|i| {
                let t = i as f32 / 10.0;
                [a + (b - a) * t, low + 0.12 + 0.3 * (1.0 - t) + 0.07 * (t * 14.0).sin()]
            })
            .collect();
        for w in crest.windows(2) {
            poly(s, C(0x2f7fa8), f, &[[w[0][0], low], [w[1][0], low], w[1], w[0]], 0.005);
        }
    }
    let leaf = |s: &mut Scene, ink: Ink, root: Vec2, angle: f32, long: f32, d: f32| {
        let (along, side) = (Vec2::from_angle(angle), Vec2::from_angle(angle).perp());
        let points: Vec<[f32; 2]> = [
            (0.0, 0.0),
            (0.3, 0.14),
            (0.62, 0.15),
            (1.0, 0.0),
            (0.62, -0.15),
            (0.3, -0.14),
        ]
        .iter()
        .map(|&(t, w)| {
            let p = root + along * long * t + side * long * w;
            [p.x.clamp(a, b), p.y.clamp(low, high)]
        })
        .collect();
        poly(s, ink, f, &points, d);
    };
    let greens = [C(0x3f7a35), C(0x5c9a3c), C(0x2c5a3a), C(0x86a83f)];
    let layer = |i: usize| 0.0085 + 0.002 * i as f32;
    for i in 0..leaves {
        let root = Vec2::new(a + (b - a) * dice.roll(), low + 0.1 + (high - low) * 0.55 * dice.roll());
        leaf(
            s,
            greens[i % 4],
            root,
            0.5 + 2.1 * dice.roll(),
            0.5 + 0.8 * dice.roll(),
            layer(i),
        );
    }
    let flowers = (leaves / 4).max(1);
    for i in 0..flowers {
        let middle = Vec2::new(
            a + (b - a) * (i as f32 + 0.3 + 0.4 * dice.roll()) / flowers as f32,
            low + 0.6 + (high - low - 1.0) * dice.roll(),
        );
        for k in 0..5 {
            leaf(
                s,
                [C(0xb5302a), C(0xd9772f), C(0xa32857)][i % 3],
                middle,
                k as f32 * std::f32::consts::TAU / 5.0,
                0.36,
                layer(leaves + i * 5 + k),
            );
        }
        disc(
            s,
            C(0xe0bd48),
            f,
            [middle.x, middle.y],
            0.06,
            layer(leaves + flowers * 5),
        );
    }
}

/// The round bed by the patio, stones along the creek, and the small house on stilts.
fn backyard(s: &mut Scene) {
    let y = map::ground(PLANTER.into());
    lathe(
        s,
        C(0xa79c89),
        PLANTER,
        &[
            (y - 0.8, 1.95),
            (y + 0.42, 1.95),
            (y + 0.44, 1.8),
            (y + 0.3, 1.78),
            (y + 0.34, 0.1),
        ],
        28,
        0.0,
    );
    drum(s, M(Mat::Mulch), PLANTER, (y + 0.3, 1.79), (y + 0.36, 1.7), 28, 0.0);
    let mut dice = Dice(77);
    for w in creek().windows(2) {
        for _ in 0..5 {
            let p = w[0].lerp(w[1], dice.roll())
                + (w[1] - w[0]).normalize().perp() * if dice.roll() > 0.5 { 0.8 } else { -0.8 };
            if p.distance(Vec2::new(-5991.0, 599.3)) > 1.5 {
                boulder(s, p, 0.02, 0.12 + 0.16 * dice.roll());
            }
        }
    }
    let grey = C(0x6b635a);
    let site = &*STILTS;
    for [u, v] in [[-1.9, -1.9], [1.9, -1.9], [-1.9, 1.9], [1.9, 1.9], [0.0, -1.9]] {
        let low = map::ground(site.at(u, v)) - 0.3;
        site.cuboid(
            s,
            RED,
            [u - 0.06, u + 0.06],
            [low.min(STILT_FLOOR - 0.2), STILT_FLOOR],
            [v - 0.06, v + 0.06],
        );
    }
    site.cuboid(s, RED, [-2.0, 2.0], [STILT_FLOOR - 0.15, STILT_FLOOR], [-2.0, 2.0]);
    for [p, q] in [
        [[-1.95, 1.95], [-1.95, -1.95]],
        [[-1.95, -1.95], [1.95, -1.95]],
        [[1.95, -1.95], [1.95, 1.95]],
    ] {
        rail(s, site.at(p[0], p[1]), site.at(q[0], q[1]), STILT_FLOOR, RED);
    }
    site.cuboid(s, grey, [-1.1, 1.1], [STILT_FLOOR, STILT_FLOOR + 3.3], [-1.1, 1.1]);
    site.gable(
        s,
        [C(0x5d564e), C(0x4a433c), grey],
        [-1.3, -1.3, 1.3, 1.3],
        false,
        [STILT_FLOOR + 3.3, STILT_FLOOR + 3.85],
        0.2,
    );
    let f = site.facing(-1.1);
    for i in 1..11 {
        slab(
            s,
            runs::darker(grey),
            f,
            [-1.1 + 0.2 * i as f32 - 0.006, -1.1 + 0.2 * i as f32 + 0.006],
            [STILT_FLOOR, STILT_FLOOR + 3.28],
            [-0.01, 0.003],
        );
    }
    // Facing the house, on the north side: a window under the roof and a door.
    let f = site.behind(1.1);
    slab(
        s,
        C(0x15181a),
        f,
        [-0.3, 0.25],
        [STILT_FLOOR + 2.3, STILT_FLOOR + 2.8],
        [-0.01, 0.012],
    );
    slab(
        s,
        C(0x57504a),
        f,
        [-0.4, 0.4],
        [STILT_FLOOR, STILT_FLOOR + 1.85],
        [-0.01, 0.02],
    );
}
