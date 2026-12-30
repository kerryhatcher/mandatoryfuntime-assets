//! What the museum's plans show on the west side: the bay with three sides on the main part and Ruth's room on its piers. Also the brick walls
//! that hold the lawns back from the ground floor, with the steps on the east.

use super::super::st_joseph_church::shapes::block as cuboid;
use super::{
    walls::{low, window},
    *,
};
use crate::city::world::outdoors::steps;

/// The bay on the main part, from its foot at the front to its foot at the back. The lidar has its top at 27.7.
pub const BAY3: [[f32; 2]; 4] = [[-575.7, 51.8], [-577.35, 53.4], [-577.35, 55.4], [-575.7, 57.0]];
pub static BAY3_PLAN: [[f32; 2]; 6] = [[-575.2, 51.8], BAY3[0], BAY3[1], BAY3[2], BAY3[3], [-575.2, 57.0]];
pub const BAY3_TOP: f32 = 27.3;
/// Ruth's room, one floor up on piers.
pub const RUTH: [f32; 4] = [-576.0, 69.2, -572.3, 72.0];
const RUTH_FOOT: f32 = 22.3;
const RUTH_TOP: f32 = 27.3;

/// How wide the stone on top of the walls is.
const COPING: f32 = 0.52;
/// The walls that hold the lawns back.
const HELD: [&[[f32; 2]]; 3] = [
    &[
        [-588.6, 70.9],
        [-589.5, 69.9],
        [-589.7, 68.2],
        [-590.3, 66.6],
        [-590.7, 64.5],
        [-590.9, 62.0],
        [-590.6, 59.4],
        [-590.1, 56.9],
        [-589.3, 54.7],
        [-588.0, 52.8],
        [-586.4, 51.2],
        [-584.6, 49.6],
        [-583.2, 48.4],
        [-581.4, 47.8],
        [-576.3, 47.7],
    ],
    &[[-590.3, 81.0], [-590.5, 78.0], [-590.9, 73.0], [-591.0, 69.0]],
    &[[-556.6, 58.6], [-549.4, 58.6], [-549.2, 59.0]],
];
/// The wall round the dining room's end, whose high side is the lawn on the east.
const EAST_HELD: &[[f32; 2]] = &[
    [-547.7, 60.9],
    [-547.3, 62.6],
    [-547.1, 64.6],
    [-547.2, 66.6],
    [-547.8, 68.4],
];

/// A straight piece of brick or stone: its colour, its ends, how thick it is, its foot and its top.
type Piece = (Ink, Vec2, Vec2, f32, [f32; 2]);

static PIECES: LazyLock<Vec<Piece>> = LazyLock::new(|| {
    let across = |[x0, z0, x1, z1]: [f32; 4], ink: Ink, y: [f32; 2]| {
        (ink, vec2(x0, (z0 + z1) / 2.0), vec2(x1, (z0 + z1) / 2.0), z1 - z0, y)
    };
    let grown = |by: f32| [RUTH[0] - by, RUTH[1], RUTH[2] - 0.01, RUTH[3] + by];
    let mut all = vec![
        across(grown(0.06), WHITE, [RUTH_FOOT - 0.28, RUTH_FOOT + 0.02]),
        across(grown(0.35), WHITE, [RUTH_TOP - 0.01, RUTH_TOP + 0.22]),
        across(grown(0.25), COPPER, [RUTH_TOP + 0.2, RUTH_TOP + 0.3]),
    ];
    for x in [RUTH[0] + 0.32, -573.9] {
        all.push(across(
            [x - 0.3, RUTH[3] - 0.62, x + 0.3, RUTH[3] - 0.02],
            BRICK,
            [FOOT, RUTH_FOOT - 0.2],
        ));
    }
    for line in HELD.iter().chain([&EAST_HELD]) {
        let points: Vec<Vec2> = line.iter().map(|p| Vec2::from(*p)).collect();
        for w in points.windows(2) {
            let (a, b) = (w[0], w[1]);
            let along = (b - a).normalize();
            let more = along * 0.12;
            // The ground on both sides, a little way off: the wall stands on the lower and rises over the higher.
            let round: Vec<f32> = [a, (a + b) / 2.0, b]
                .into_iter()
                .flat_map(|p| [-1.0, 1.0].map(|way| map::ground(p + along.perp() * way * 1.1)))
                .collect();
            let (under, over) = (
                round.iter().copied().fold(f32::MAX, f32::min),
                round.iter().copied().fold(f32::MIN, f32::max),
            );
            all.push((BRICK, a - more, b + more, 0.42, [under - 0.6, over + 0.42]));
            all.push((STONE, a - more, b + more, COPING, [over + 0.41, over + 0.5]));
        }
    }
    all
});

/// Where the steps on the east begin and end.
const STEPS: [Vec2; 2] = [vec2(-549.7, 60.0), vec2(-547.9, 60.0)];

pub static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    for &(_, a, b, thick, [low, high]) in PIECES.iter() {
        // The walls that hold the lawns are felt higher than they are, so that nobody steps onto them from above.
        m.edge(a, b, thick, low, if thick == COPING { high + 0.35 } else { high });
    }
    let [foot, head] = STEPS;
    steps(
        &mut m,
        foot,
        head,
        1.2,
        [map::ground(foot), map::ground(head + Vec2::X * 0.4)],
        Mat::Stone,
    );
    m
});

pub fn draw(s: &mut Scene) {
    MODEL.draw(s);
    for &(ink, a, b, thick, [low, high]) in PIECES.iter() {
        let (at, along) = ((a + b) / 2.0, b - a);
        cuboid(
            s,
            ink,
            Vec3::new(at.x, (low + high) / 2.0, at.y),
            Vec3::new(along.x, 0.0, along.y).normalize(),
            Vec3::new(along.length(), high - low, thick),
        );
    }
    let middle = vec2(-576.0, 54.4);
    for w in BAY3.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let at = (a + b) / 2.0;
        let mut out = (b - a).normalize().perp();
        if out.dot(at - middle) < 0.0 {
            out = -out;
        }
        let half = (b - a).length() / 2.0;
        let f = Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(out.x, 0.0, out.y));
        window(s, f, 0.0, 0.42, [23.1, 26.1]);
        low(s, f, 0.0, 0.42, [19.6, 21.7]);
        slab(
            s,
            WHITE,
            f,
            [-half - 0.03, half + 0.03],
            [BELT - 0.28, BELT],
            [-0.1, 0.075],
        );
        // The cornice, on small blocks, and the balustrade of the balcony that it carries.
        slab(s, WHITE, f, [-half - 0.05, half + 0.05], [26.78, 27.0], [-0.1, 0.12]);
        for i in 0..6 {
            let u = (i as f32 + 0.5) / 3.0 * half - half;
            slab(s, WHITE, f, [u - 0.08, u + 0.08], [27.0, 27.2], [0.0, 0.34]);
        }
        slab(s, WHITE, f, [-half - 0.17, half + 0.17], [27.2, 27.42], [-0.1, 0.42]);
        slab(s, WHITE, f, [-half - 0.2, half + 0.2], [27.42, 27.56], [-0.1, 0.5]);
        balustrade(s, f.moved(0.0, 0.0, 0.22), [-half - 0.02, half + 0.02], 27.56, true);
    }
    let deck: Vec<Vec3> = [
        [-575.6, 51.5],
        [-576.0, 51.6],
        [-577.6, 53.2],
        [-577.6, 55.6],
        [-576.0, 57.2],
        [-575.6, 57.3],
    ]
    .iter()
    .map(|[x, z]| Vec3::new(*x, 27.57, *z))
    .collect();
    sheet3(s, C(0xd9d4c6), &deck, Vec3::Y);
    let end = Face::new(Vec3::new(RUTH[0], 0.0, 70.7), Vec3::NEG_X);
    window(s, end, 0.0, 0.42, [23.4, 26.2]);
}
