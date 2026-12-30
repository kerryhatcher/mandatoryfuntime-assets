//! What is all over the course: greens with their pins, tees with their markers and benches, bunkers, the practice range and the
//! ways of bare earth. It reaches further than one model may, so six parcels share it, and each has the tiles that `owner` gives it.

use std::sync::LazyLock;

use glam::{IVec2, Vec2, Vec3, vec2, vec3};

use super::holes::{BUNKERS, HOLES, Hole};
use crate::{
    batch::contains,
    city::{
        world::{
            kit::Model,
            outdoors,
            parcels::st_joseph_church::shapes::{
                Ink::{self, C},
                *,
            },
        },
        *,
    },
    map,
};

pub const CLUB: usize = 0;
pub const NORTH: usize = 1;
pub const NORTH_EAST: usize = 2;
pub const EAST: usize = 3;
pub const SOUTH: usize = 4;
pub const FAR_SOUTH: usize = 5;
/// The tile that each part is in. It has those round it too.
const HOMES: [IVec2; 6] = [
    IVec2::new(11, -22),
    IVec2::new(12, -24),
    IVec2::new(14, -24),
    IVec2::new(14, -22),
    IVec2::new(12, -20),
    IVec2::new(12, -18),
];

/// The part that draws what is in a tile.
pub fn owner(tile: IVec2) -> Option<usize> {
    HOMES.iter().position(|home| (tile - *home).abs().max_element() <= 1)
}
fn has(part: usize, p: Vec2) -> bool {
    owner(map::tile_of(p)) == Some(part)
}

fn middle(outline: &[[f32; 2]]) -> Vec2 {
    outline.iter().map(|&p| Vec2::from(p)).sum::<Vec2>() / outline.len() as f32
}
/// An outline moved out by a distance from its middle.
fn wider(outline: &[[f32; 2]], by: f32) -> Vec<[f32; 2]> {
    let m = middle(outline);
    outline
        .iter()
        .map(|&p| {
            let d = Vec2::from(p) - m;
            (m + d * (1.0 + by / d.length())).into()
        })
        .collect()
}

/// The greens to practise on beside the clubhouse: middle, half their length and width, and the pins.
const PRACTICE: [(Vec2, Vec2, &[[f32; 2]]); 2] = [
    (
        Vec2::new(2879.0, -5427.5),
        Vec2::new(7.4, 9.6),
        &[
            [2876.5, -5432.0],
            [2881.5, -5429.5],
            [2877.0, -5424.0],
            [2881.0, -5421.8],
        ],
    ),
    (
        Vec2::new(2904.5, -5401.0),
        Vec2::new(14.0, 5.6),
        &[
            [2894.0, -5402.0],
            [2899.5, -5398.6],
            [2904.5, -5403.6],
            [2909.5, -5399.2],
            [2914.0, -5402.4],
        ],
    ),
];
fn oval(at: Vec2, half: Vec2) -> Vec<[f32; 2]> {
    (0..20)
        .map(|i| (at + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 20.0) * half).into())
        .collect()
}
/// What one aims at on the range: rings of red clay, each with a pin.
const TARGETS: [(Vec2, f32); 5] = [
    (Vec2::new(2942.0, -5212.0), 9.0),
    (Vec2::new(2974.0, -5226.0), 4.6),
    (Vec2::new(2919.0, -5178.0), 5.4),
    (Vec2::new(2958.0, -5148.0), 9.0),
    (Vec2::new(2936.0, -5116.0), 9.0),
];

/// Where carts and tractors have worn the grass away, and how wide.
#[rustfmt::skip]
const WORN: &[(&[[f32; 2]], f32)] = &[
    (&[[3000.0, -5854.0], [3010.0, -5859.0], [3024.0, -5862.0], [3044.0, -5863.0], [3064.0, -5862.0], [3100.0, -5860.0], [3118.0, -5857.0]], 3.0),
    (&[[3000.0, -5854.0], [2996.0, -5840.0], [2992.0, -5820.0], [2984.0, -5794.0], [2981.0, -5770.0], [2979.0, -5744.0], [2976.0, -5720.0], [2973.0, -5694.0], [2971.0, -5670.0], [2966.0, -5642.0]], 3.4),
    (&[[3040.0, -5571.0], [3060.0, -5578.0], [3090.0, -5581.0], [3130.0, -5582.0], [3170.0, -5576.0], [3230.0, -5565.0], [3300.0, -5559.0], [3328.7, -5555.8], [3360.6, -5550.4], [3398.9, -5550.4], [3435.0, -5552.6], [3477.5, -5551.9], [3520.0, -5548.3]], 4.0),
    (&[[3540.0, -5768.0], [3528.0, -5760.0], [3520.0, -5752.0], [3514.0, -5740.0], [3528.0, -5726.0], [3540.0, -5710.0], [3551.0, -5690.0], [3558.0, -5668.0], [3564.0, -5648.0], [3572.0, -5634.0], [3582.0, -5626.0], [3600.0, -5628.0], [3618.0, -5629.0], [3630.0, -5624.0], [3638.0, -5616.0]], 3.4),
    (&[[3514.0, -5736.0], [3490.0, -5735.0], [3468.0, -5736.0], [3463.0, -5728.0], [3466.0, -5716.0], [3480.0, -5711.0], [3500.0, -5706.0], [3530.0, -5694.0], [3552.0, -5680.0]], 2.8),
    (&[[3552.0, -5650.0], [3530.0, -5624.0], [3500.0, -5593.0], [3478.0, -5575.0], [3450.0, -5561.0], [3420.0, -5555.0]], 3.0),
    (&[[3173.0, -4441.0], [3181.0, -4456.5], [3190.6, -4479.7], [3200.0, -4505.0], [3212.0, -4524.0]], 2.4),
    (&[[3176.0, -4627.0], [3173.0, -4662.0], [3172.0, -4691.0], [3170.8, -4735.0]], 2.4),
    (&[[2905.0, -5378.0], [2922.0, -5371.0], [2946.0, -5370.0], [2972.0, -5362.0], [2992.0, -5344.0], [3002.0, -5318.0], [3004.0, -5296.0]], 2.4),
    (&[[2893.0, -5352.0], [2885.0, -5344.0], [2874.0, -5335.0], [2862.0, -5322.0]], 2.4),
    (&[[3726.0, -5549.0], [3724.0, -5530.0], [3721.0, -5514.0], [3719.0, -5500.0]], 3.0),
];

/// Paints what is in a tile, for the part that it belongs to.
pub fn paint(s: &mut Scene, tile: IVec2, part: usize) {
    if owner(tile) != Some(part) {
        return;
    }
    for (line, wide) in WORN {
        let line: Vec<Vec2> = line.iter().map(|&p| p.into()).collect();
        s.lay_path(tile, Mat::Dirt, &line, *wide, 1);
    }
    for hole in &HOLES {
        s.lay(tile, Mat::DarkLeaf, &wider(hole.green, 2.2), 3);
        s.lay(tile, Mat::FreshLeaf, hole.green, 4);
        for tee in hole.tees {
            s.lay(tile, Mat::DarkLeaf, tee, 3);
        }
    }
    for (at, half, _) in PRACTICE {
        s.lay(tile, Mat::DarkLeaf, &oval(at, half + 3.0), 3);
        s.lay(tile, Mat::FreshLeaf, &oval(at, half), 4);
    }
    for (outline, red) in BUNKERS {
        s.lay(tile, if *red { Mat::Terracotta } else { Mat::Butter }, outline, 5);
    }
    for (at, r) in TARGETS {
        s.lay(tile, Mat::Terracotta, &outdoors::round(at, r, 16), 3);
    }
}

/// Where a pin stands on its green.
pub fn pin(hole: &Hole) -> Vec2 {
    let turn = Vec2::from_angle(hole.number as f32 * 2.4) * 2.6;
    middle(hole.green) + turn
}
/// The way that a hole is played from a tee, and what is left of it.
fn aim(hole: &Hole, tee: &[[f32; 2]]) -> (Vec2, Vec2) {
    let way = (middle(hole.green) - middle(tee)).normalize();
    (way, vec2(way.y, -way.x))
}
/// How far a tee reaches one way from its middle.
fn reach(tee: &[[f32; 2]], way: Vec2) -> f32 {
    let m = middle(tee);
    tee.iter().map(|&p| (Vec2::from(p) - m).dot(way)).fold(0.0, f32::max)
}
/// The stone with a hole's number, beside its first tee, and the bench a little behind it.
pub fn stone(hole: &Hole) -> (Vec2, Vec2) {
    let (way, left) = aim(hole, hole.tees[0]);
    let clear = |at: Vec2| [at, at - way * 4.0].iter().all(|&p| !map::on_way(p, 0.9) && !paved(p));
    let places = [1.6, 3.0, 5.0, 7.0, 9.0].into_iter().flat_map(|far| {
        [left, -left].map(|side| {
            (
                middle(hole.tees[0]) + side * (reach(hole.tees[0], side) + far) + way * 1.5,
                -side,
            )
        })
    });
    places
        .clone()
        .find(|(at, _)| clear(*at))
        .unwrap_or_else(|| places.clone().next().unwrap())
}
pub fn bench(hole: &Hole) -> (Vec2, Vec2) {
    let (at, look) = stone(hole);
    let (way, _) = aim(hole, hole.tees[0]);
    (at - way * 4.0, look)
}

/// The old stone pump house by the pond, which has lost its roof.
const PUMP: Vec2 = Vec2::new(3793.2, -5690.1);
/// The round spillway of brick at the pond's edge.
const SPILLWAY: Vec2 = Vec2::new(3863.6, -5606.2);
/// The stone that tells about the oak named for the man who laid out the course, and that of the Works Progress Administration.
const STONES: [(Vec2, Vec2); 2] = [
    (Vec2::new(3004.0, -5120.0), Vec2::new(0.0, -1.0)),
    (Vec2::new(2903.0, -5333.0), Vec2::new(0.3, -1.0)),
];
/// The steps of railroad ties up to the tee of the 15th: their foot and their head.
const TIES: [Vec2; 2] = [Vec2::new(3823.2, -5511.0), Vec2::new(3818.6, -5514.6)];

fn pump_walls() -> Vec<[f32; 2]> {
    let (a, b) = (Vec2::from_angle(-0.35) * 1.75, Vec2::from_angle(1.22) * 1.75);
    [PUMP + a + b, PUMP - a + b, PUMP - a - b, PUMP + a - b]
        .map(Into::into)
        .to_vec()
}

fn cloth(s: &mut Scene, ink: Ink, at: Vec3, way: Vec2, [long, tall]: [f32; 2]) {
    let d = vec3(way.x, -0.18, way.y) * long;
    let side = vec3(-way.y, 0.0, way.x) * 1e4;
    for n in [side, -side] {
        quad(s, ink, [at, at + d, at + d - Vec3::Y * tall, at - Vec3::Y * tall], n);
    }
}

/// A pin in its hole.
fn flagstick(s: &mut Scene, p: Vec2, high: f32, ink: Ink, size: [f32; 2]) {
    let y = map::ground(p);
    let at = [p.x, p.y];
    drum(s, C(0xe8e6dc), at, (y - 0.05, 0.012), (y + high, 0.009), 6, 0.0);
    cloth(s, ink, vec3(p.x, y + high - 0.02, p.y), vec2(0.86, 0.5), size);
    let ring = outdoors::round(p, 0.054, 10)
        .iter()
        .map(|&[x, z]| vec3(x, y + 0.045, z))
        .collect::<Vec<_>>();
    sheet3(s, C(0x1b1d18), &ring, vec3(p.x, 1e4, p.y));
}

/// The names on the stones, which are the only words out here.
pub fn signs(part: usize) -> &'static Model {
    static ALL: LazyLock<Vec<Model>> = LazyLock::new(|| {
        (0..HOMES.len())
            .map(|part| {
                let mut m = Model::default();
                for hole in HOLES.iter().filter(|hole| has(part, stone(hole).0)) {
                    let (at, look) = stone(hole);
                    let y = map::ground(at);
                    let front = at + look * 0.105;
                    m.sign(&hole.number.to_string(), Mat::Trim, front, y + 0.72, look, 0.022);
                    m.sign(&format!("PAR {}", hole.par), Mat::Trim, front, y + 0.5, look, 0.009);
                    m.sign(&format!("{} YDS", hole.yards), Mat::Trim, front, y + 0.38, look, 0.009);
                }
                m
            })
            .collect()
    });
    &ALL[part]
}

pub fn draw(s: &mut Scene, part: usize) {
    for hole in &HOLES {
        let p = pin(hole);
        if has(part, p) {
            let ink = [C(0xe9e7dd), C(0x27533a), C(0x26335c)][hole.number % 3];
            flagstick(s, p, 2.13, ink, [0.5, 0.36]);
        }
        let (at, look) = stone(hole);
        if has(part, at) {
            granite(s, at, look, 0.95);
        }
        let (at, look) = bench(hole);
        if has(part, at) {
            cobble_bench(s, at, look);
        }
        for tee in hole.tees {
            let ((way, left), m) = (aim(hole, tee), middle(tee));
            if has(part, m) {
                for (ahead, ink) in [(0.35, C(0xb03328)), (-0.4, C(0xe6e4da))] {
                    for side in [-1.0, 1.0] {
                        let p =
                            m + way * reach(tee, way) * ahead + left * side * (reach(tee, left) - 1.2).clamp(0.8, 2.6);
                        block(
                            s,
                            ink,
                            outdoors::up(p, 0.09),
                            vec3(way.x, 0.0, way.y),
                            vec3(0.1, 0.1, 0.17),
                        );
                    }
                }
            }
        }
    }
    for (at, _, pins) in PRACTICE {
        if has(part, at) {
            for &p in pins {
                flagstick(s, p.into(), 0.95, C(0xf0eee4), [0.24, 0.17]);
            }
        }
    }
    for (at, _) in TARGETS {
        if has(part, at) {
            flagstick(s, at, 2.4, C(0xd8b12c), [0.6, 0.42]);
        }
    }
    if has(part, PUMP) {
        pump_house(s);
    }
    if has(part, SPILLWAY) {
        let y = map::ground(SPILLWAY);
        let at = [SPILLWAY.x, SPILLWAY.y];
        lathe(
            s,
            C(0x8a4a38),
            at,
            &[
                (y - 2.0, 0.9),
                (y + 0.42, 0.9),
                (y + 0.42, 0.66),
                (y - 0.5, 0.66),
                (y - 0.5, 0.0),
            ],
            16,
            0.0,
        );
    }
    for (at, look) in STONES {
        if has(part, at) {
            granite(s, at, look.normalize(), 0.62);
            let f = Face::new(
                outdoors::up(at + look.normalize() * 0.105, 0.0),
                vec3(look.x, 0.0, look.y).normalize(),
            );
            slab(s, C(0x7d5a32), f, [-0.21, 0.21], [0.2, 0.5], [-0.01, 0.012]);
        }
    }
    if has(part, TIES[0]) {
        ties(s);
    }
}

/// A slab of rough granite on end.
fn granite(s: &mut Scene, at: Vec2, look: Vec2, high: f32) {
    let y = map::ground(at);
    let f = Face::new(vec3(at.x, y, at.y), vec3(look.x, 0.0, look.y));
    prism(
        s,
        C(0x86868a),
        f,
        &[
            [-0.3, -0.25],
            [0.3, -0.25],
            [0.29, high * 0.9],
            [0.2, high],
            [-0.17, high * 0.97],
            [-0.3, high * 0.86],
        ],
        [-0.09, 0.09],
    );
    slab(s, C(0x3c3f42), f, [-0.23, 0.23], [0.16, high * 0.84], [0.08, 0.1]);
}

/// A bench of cobblestones under a slab.
fn cobble_bench(s: &mut Scene, at: Vec2, look: Vec2) {
    let y = map::ground(at);
    let f = Face::new(vec3(at.x, y, at.y), vec3(look.x, 0.0, look.y));
    for u in [-0.52, 0.52] {
        slab(s, C(0x77716a), f, [u - 0.16, u + 0.16], [-0.25, 0.38], [-0.17, 0.17]);
        for i in 0..3 {
            let v = 0.02 + 0.125 * i as f32;
            for (w, d) in [(-0.075, 0.0), (0.075, 0.01)] {
                slab(
                    s,
                    [C(0x8d877d), C(0x68625c), C(0x9a9388)][(i + usize::from(w > 0.0)) % 3],
                    f,
                    [u + w - 0.065, u + w + 0.065],
                    [v, v + 0.105],
                    [-0.19 - d, 0.19 + d],
                );
            }
        }
    }
    slab(s, C(0xa9a59a), f, [-0.75, 0.75], [0.38, 0.46], [-0.22, 0.22]);
}

fn pump_house(s: &mut Scene) {
    let plan: Vec<Vec2> = pump_walls().into_iter().map(Vec2::from).collect();
    let y = map::ground(PUMP);
    for i in 0..4 {
        let (a, b) = (plan[i], plan[(i + 1) % 4]);
        let (along, m) = ((b - a).normalize(), (a + b) / 2.0);
        let inward = (PUMP - m).normalize();
        // The walls have come down unevenly.
        let high = [1.9, 1.5, 1.75, 1.3][i];
        let c = m + inward * 0.17;
        block(
            s,
            C(0x8b857a),
            vec3(c.x, y + (high - 0.8) / 2.0, c.y),
            vec3(along.x, 0.0, along.y),
            vec3(a.distance(b) - 0.02 * i as f32, high + 0.8, 0.34),
        );
        for k in 0..9 {
            let (u, v) = (-1.45 + 0.36 * k as f32, 0.2 + 0.37 * ((k * 5 + i * 3) % 4) as f32);
            let p = m + along * u - inward * 0.005;
            block(
                s,
                [C(0xa09a8c), C(0x746e65), C(0x968a74)][(k + i) % 3],
                vec3(p.x, y + v, p.y),
                vec3(along.x, 0.0, along.y),
                vec3(0.3, 0.2, 0.04),
            );
        }
    }
}

fn ties(s: &mut Scene) {
    let along = (TIES[1] - TIES[0]).normalize();
    let side = along.perp();
    for i in 0..4 {
        let p = TIES[0] - along * (0.25 + 0.27 * i as f32);
        block(
            s,
            C(0x5d554c),
            outdoors::up(p, -0.04),
            vec3(side.x, 0.0, side.y),
            vec3(1.5, 0.14, 0.2),
        );
    }
    for i in 0..7 {
        let p = TIES[0] + along * (0.3 + 0.85 * i as f32);
        block(
            s,
            C(0x3f3831),
            outdoors::up(p, -0.0),
            vec3(side.x, 0.0, side.y),
            vec3(1.5, 0.2, 0.2),
        );
    }
}

/// Whether something of the course that no tree grows on is at a place.
pub fn paved(p: Vec2) -> bool {
    HOLES
        .iter()
        .any(|hole| contains(hole.green, p) || hole.tees.iter().any(|tee| contains(tee, p)))
        || BUNKERS.iter().any(|(outline, _)| contains(outline, p))
}

/// A part of the course with nothing but this on it.
macro_rules! part_of_the_course {
    ($part:ident, $at:expr) => {
        static DETAIL: Detail = Detail {
            at: $at,
            open_ground: true,
            cellars: Vec::new,
            doors: Vec::new,
            tops: Vec::new,
            contents: |s| {
                course::signs(course::$part).draw(s);
                course::draw(s, course::$part);
            },
            ground: |s, tile| course::paint(s, tile, course::$part),
        };
    };
}
pub(crate) use part_of_the_course;
