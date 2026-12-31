// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
use super::*;
mod art;
mod college;
mod crossings;
mod east;
mod furniture;
mod planting;
mod stair_wall;
mod stairs;
mod stonework;
mod water;
/// The lawns and slopes that this model plants itself. The map's trees stay on the slope to the north-west.
const PLANTED: &[[f32; 2]] = &[
    [-868.0, 380.0],
    [-834.0, 371.5],
    [-801.0, 362.5],
    [-786.0, 362.5],
    [-783.5, 424.0],
    [-826.0, 430.5],
    [-884.0, 441.0],
    [-889.0, 439.5],
    [-899.0, 399.0],
    [-868.0, 399.0],
];

/// The brick walk from the reflecting pool to the bridge and on to the foot of the west stairs.
const MAIN_WALK: &[Vec2] = &[
    vec2(-820.6, 383.0),
    vec2(-828.5, 387.8),
    vec2(-833.4, 390.8),
    vec2(-838.0, 391.3),
    vec2(-841.5, 396.0),
    vec2(-846.0, 401.6),
    vec2(-852.2, 409.7),
    vec2(-857.0, 415.5),
];
/// From the south end of the pool, up a short flight of steps between its fifth and sixth points, to the foot of the winding stair.
const EAST_WALK: &[Vec2] = &[
    vec2(-810.8, 395.9),
    vec2(-813.4, 397.9),
    vec2(-816.3, 401.2),
    vec2(-817.6, 404.6),
    vec2(-818.4, 408.2),
    vec2(-819.3, 410.5),
    vec2(-821.4, 412.5),
    vec2(-823.5, 414.3),
];
/// The worn ground from the head of the winding stair to the pavement.
const TO_AVENUE: &[Vec2] = &[vec2(-830.75, 426.5), vec2(-830.9, 428.6)];
/// The stairs to the corner of College Street.
const WEST_STAIRS: &[Vec2] = &[
    vec2(-857.0, 415.5),
    vec2(-860.3, 421.5),
    vec2(-865.0, 428.0),
    vec2(-868.4, 432.4),
];
const TO_CORNER: &[Vec2] = &[vec2(-868.4, 432.4), vec2(-871.8, 438.4)];
const WIDE: f32 = 2.3;
/// The steps down the west banks from the corner of College Street toward the pool with the fountain, from the top of each flight to its foot. There is
/// no path before, between or after them, only grass and leaves.
const BANK_STEPS: [[Vec2; 2]; 3] = [
    [vec2(-885.2, 400.1), vec2(-880.7, 399.2)],
    [vec2(-876.1, 399.9), vec2(-871.9, 398.5)],
    [vec2(-866.9, 398.4), vec2(-864.1, 397.7)],
];
/// The ways worn into the grass, as the owner marked them.
const GRASS_WAYS: [&[Vec2]; 9] = [
    // From the walk in the east along the foot of the banks and over the lawn, over the brick walk and the footbridge, and round the pool with the fountain.
    &[
        vec2(-788.6, 393.8),
        vec2(-794.6, 397.3),
        vec2(-797.1, 397.6),
        vec2(-800.4, 399.4),
        vec2(-805.1, 403.7),
        vec2(-809.2, 406.4),
        vec2(-812.3, 406.6),
        vec2(-818.1, 407.1),
        vec2(-821.5, 408.8),
        vec2(-826.5, 411.3),
        vec2(-830.5, 413.3),
        vec2(-835.9, 412.5),
        vec2(-837.9, 408.8),
        vec2(-835.9, 403.1),
        vec2(-843.1, 398.1),
        vec2(-853.2, 389.2),
        vec2(-856.1, 387.1),
        vec2(-859.7, 384.8),
        vec2(-862.0, 383.8),
        vec2(-863.7, 383.8),
        vec2(-866.0, 385.2),
        vec2(-867.3, 388.4),
    ],
    // Back past the lowest flight to the brick walk.
    &[
        vec2(-867.3, 388.4),
        vec2(-865.9, 389.8),
        vec2(-865.2, 392.4),
        vec2(-864.0, 394.6),
        vec2(-862.8, 397.7),
        vec2(-858.5, 401.7),
        vec2(-850.5, 406.3),
    ],
    // From Magnolia Street, over the lowest flight, and over the brick walk to the falls.
    &[
        vec2(-878.3, 384.5),
        vec2(-874.8, 392.5),
        vec2(-870.1, 396.3),
        vec2(-868.1, 399.0),
        vec2(-865.5, 404.1),
        vec2(-864.9, 406.6),
        vec2(-862.7, 410.2),
        vec2(-858.7, 413.1),
        vec2(-855.3, 413.8),
        vec2(-851.7, 417.1),
    ],
    // Along the shelf between the two high banks.
    &[
        vec2(-886.7, 386.4),
        vec2(-878.3, 399.4),
        vec2(-875.8, 404.9),
        vec2(-870.0, 411.6),
        vec2(-863.2, 416.8),
    ],
    // From Magnolia Street to the pool with the fountain.
    &[vec2(-872.1, 383.4), vec2(-867.3, 388.4)],
    // Along the pavement past the stone bench.
    &[
        vec2(-862.0, 383.8),
        vec2(-852.5, 381.8),
        vec2(-848.2, 380.6),
    ],
    // Between the flights.
    &[vec2(-880.7, 399.2), vec2(-876.1, 399.9)],
    // Between the flights.
    &[vec2(-871.9, 398.5), vec2(-866.9, 398.4)],
    // From the lowest flight.
    &[vec2(-864.1, 397.7), vec2(-862.8, 397.7)],
];
/// A surface as it is in the photo.
const PLAIN: [f32; 3] = [1.0; 3];
/// The walks, whose photo is from the shade and so a little too blue.
const WARM: [f32; 3] = [1.12, 0.96, 0.9];

fn paved(p: Vec2) -> bool {
    [
        MAIN_WALK,
        EAST_WALK,
        TO_AVENUE,
        WEST_STAIRS,
        TO_CORNER,
        east::WALK,
        east::SIDE_WALK,
        east::TO_STAIR,
    ]
    .iter()
    .any(|line| from_line(p, line) < 1.6)
        || contains(
            &[
                [-833.0, 413.5],
                [-821.8, 413.5],
                [-821.8, 427.0],
                [-833.0, 427.0],
            ],
            p,
        )
        || BANK_STEPS.iter().any(|flight| from_line(p, flight) < 1.7)
        || GRASS_WAYS.iter().any(|line| from_line(p, line) < 0.6)
        || crossings::paved(p)
        || contains(east::LANDING, p)
        || art::taken(p)
        || east::on_garden_feature(p)
        || east::on_playground(p)
        || stairs::LONG
            .iter()
            .any(|(foot, head)| map::distance_to_line(p, *foot, *head) < 1.3)
}
/// A number for the shape of a stone or a tree.
fn seed(s: &mut Scene) -> u32 {
    (s.random() * 1e6) as u32
}

/// A place on the ground, or some way above it.
pub(super) fn up(p: Vec2, y: f32) -> Vec3 {
    Vec3::new(p.x, east::graded_ground(p) + y, p.y)
}
/// What is left of a convex piece without the part that is in a convex hole, as convex pieces that wind the same way.
fn cut_out(piece: &[Vec2], hole: &[[f32; 2]]) -> Vec<Vec<Vec2>> {
    let middle = hole.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / hole.len() as f32;
    let (mut rest, mut left) = (piece.to_vec(), Vec::new());
    for (i, &a) in hole.iter().enumerate() {
        let (a, b) = (Vec2::from(a), Vec2::from(hole[(i + 1) % hole.len()]));
        let across = (b - a).perp() * (b - a).perp().dot(middle - a).signum();
        let half = |keep: f32| {
            let depth = |p: Vec2| across.dot(p - a) * keep;
            let mut half = Vec::new();
            for (k, &p) in rest.iter().enumerate() {
                let q = rest[(k + 1) % rest.len()];
                if depth(p) >= 0.0 {
                    half.push(p);
                }
                if depth(p) * depth(q) < 0.0 {
                    half.push(p.lerp(q, depth(p) / (depth(p) - depth(q))));
                }
            }
            half
        };
        let (outer, inner) = (half(-1.0), half(1.0));
        if outer.len() > 2 {
            left.push(outer);
        }
        rest = inner;
        if rest.len() < 3 {
            break;
        }
    }
    left
}

fn ground(s: &mut Scene, tile: IVec2) {
    s.group("brick-paths");
    let west_pool_tucked = &rough::ribbon(water::WEST_POOL_WALK, water::WEST_POOL_WIDE - 0.06)[0].1;
    for (i, (way, plan)) in rough::ribbon(MAIN_WALK, WIDE).into_iter().enumerate() {
        if i == 0 {
            let mut pieces = vec![plan.into_iter().map(Vec2::from).collect::<Vec<_>>()];
            for hole in [crossings::COURTS[0], west_pool_tucked.as_slice()] {
                pieces = pieces
                    .into_iter()
                    .flat_map(|piece| cut_out(&piece, hole))
                    .collect();
            }
            for piece in pieces {
                let outline: Vec<[f32; 2]> = piece.into_iter().map(Into::into).collect();
                s.lay(tile, Mat::RealWalk, &outline, 3);
                s.real(Mat::RealWalk, WARM, way, |_| {});
            }
        } else {
            s.lay(tile, Mat::RealWalk, &plan, 3);
            s.real(Mat::RealWalk, WARM, way, |_| {});
        }
    }
    s.lay_real(tile, Mat::RealWalk, WARM, EAST_WALK, WIDE, 3);
    s.lay_real(tile, Mat::RealPaving, PLAIN, &stonework::PAD, 1.3, 3);
    s.lay_real(tile, Mat::RealLitter, PLAIN, TO_AVENUE, 1.8, 2);
    s.group("pavement-art");
    art::paint(s, tile);
    s.group("east-paths");
    east::paint(s, tile);
    s.group("crossing-paths");
    crossings::paint(s, tile);
    s.group("west-paths");
    for line in [WEST_STAIRS, TO_CORNER] {
        s.lay_real(tile, Mat::RealWalk, WARM, line, 2.0, 2);
    }
    // A small floor of brick at the head of each of the flights on the banks.
    for [head, foot] in BANK_STEPS {
        s.lay_real(
            tile,
            Mat::RealPaving,
            PLAIN,
            &[head - (foot - head).normalize() * 1.1, head],
            2.15,
            2,
        );
    }
    s.group("pool-paths");
    water::paint(s, tile);
    s.group("planting-beds");
    for (at, size) in planting::beds() {
        let bed: Vec<[f32; 2]> = (0..12)
            .map(|i| (at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 12.0) * size).into())
            .collect();
        s.lay(tile, Mat::RealLitter, &bed, 2);
    }
}

pub fn collect(s: &mut Scene) {
    s.cuts = water::cellars()
        .into_iter()
        .chain(stairs::cellars())
        .chain(crossings::cellars())
        .chain(east::cellars())
        .chain(stonework::cellars())
        .collect();
    s.gameplay.solids = water::solids()
        .into_iter()
        .chain(planting::solids())
        .chain(east::solids())
        .collect();
    for line in [
        MAIN_WALK,
        EAST_WALK,
        TO_AVENUE,
        WEST_STAIRS,
        TO_CORNER,
        east::WALK,
        east::SIDE_WALK,
        east::TO_STAIR,
        &crossings::FOOTBRIDGE,
        &stonework::BRIDGE,
    ] {
        s.gameplay
            .paths
            .push(json!(line.iter().map(|p| p.to_array()).collect::<Vec<_>>()));
    }
    s.grades = east::grades();
    s.house = east::HOUSE;
    s.lawn = planting::LAWN.to_vec();
    s.group("stream");
    water::build(s);
    s.group("magnolia-stairs");
    crossings::build(s);
    s.group("walls");
    stonework::build(s);
    s.group("winding-stairs");
    stairs::build(s);
    s.group("sculpture-bear");
    art::build(s);
    s.group("college-wall");
    college::build(s);
    s.group("stone-house");
    east::build(s);
    s.group("meter");
    furniture::build(s);
    s.felt.extend(stonework::felt());
    s.felt.extend(east::felt());
    s.group("stream");
    water::draw(s);
    s.group("walls");
    stonework::draw(s);
    s.group("winding-stairs");
    stairs::draw(s);
    s.group("magnolia-stairs");
    crossings::draw(s);
    s.group("sculpture-bear");
    art::draw(s);
    s.group("college-sign");
    college::draw(s);
    s.group("stone-house");
    east::draw(s);
    s.group("standing-stone");
    furniture::draw(s);
    s.group("grass-tufts");
    planting::draw(s);
    ground(s, IVec2::ZERO);
}

fn from_line(p: Vec2, line: &[Vec2]) -> f32 {
    line.windows(2)
        .map(|w| map::distance_to_line(p, w[0], w[1]))
        .fold(f32::MAX, f32::min)
}
