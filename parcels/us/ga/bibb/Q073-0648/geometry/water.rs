// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The artificial stream, its falls and fountain, and the reflecting pool.

use std::sync::LazyLock;

use super::{
    from_line, seed,
    stonework::{self, Rubble},
    up,
};
use crate::*;

/// Something that holds water: places on its two banks, in pairs from one end to the other, and the heights of its bed and its
/// water. The four corners of two pairs must make a convex outline, as the ground is cut away between them.
pub struct Basin {
    banks: &'static [[[f32; 2]; 2]],
    pub bed: f32,
    pub water: f32,
    /// Whether its sides are bare concrete, and no wall of rubble stands on them.
    lined: bool,
}

impl Basin {
    /// One bank, then the other one back.
    pub fn outline(&self) -> Vec<[f32; 2]> {
        wound(
            self.banks
                .iter()
                .map(|pair| pair[0])
                .chain(self.banks.iter().rev().map(|pair| pair[1]))
                .collect(),
        )
    }

    pub fn holds(&self, p: Vec2) -> bool {
        contains(&self.outline(), p)
    }

    pub fn parts(&self) -> impl Iterator<Item = Vec<[f32; 2]>> {
        self.banks
            .windows(2)
            .map(|w| wound(vec![w[0][0], w[1][0], w[1][1], w[0][1]]))
    }
}

/// From the top of the slope down: the tank, the trough, the basin up to the stair, the one beyond it, the channel, the pool
/// under the falls, and the reflecting pool at the foot of the lawn.
pub static BASINS: [Basin; 7] = [
    Basin {
        banks: &[
            [[-808.4, 421.7], [-809.0, 423.55]],
            [[-814.3, 421.7], [-814.3, 423.55]],
        ],
        bed: 29.4,
        water: 30.3,
        lined: false,
    },
    Basin {
        banks: &[
            [[-808.4, 420.0], [-808.4, 421.7]],
            [[-821.4, 420.0], [-821.4, 421.7]],
        ],
        bed: 29.1,
        water: 29.35,
        lined: false,
    },
    Basin {
        banks: &[
            [[-821.4, 420.0], [-821.4, 421.7]],
            [[-821.9, 419.55], [-822.0, 421.75]],
            [[-827.1, 419.55], [-827.1, 421.85]],
        ],
        bed: 28.3,
        water: 28.7,
        lined: false,
    },
    Basin {
        banks: &[
            [[-829.15, 419.6], [-829.15, 421.8]],
            [[-833.9, 419.6], [-833.9, 421.6]],
            [[-835.8, 419.25], [-837.4, 420.8]],
        ],
        bed: 28.3,
        water: 28.55,
        lined: false,
    },
    Basin {
        banks: &[
            [[-834.0, 418.45], [-834.1, 419.5]],
            [[-835.4, 418.15], [-835.75, 419.25]],
            [[-837.7, 418.5], [-837.45, 420.8]],
            [[-840.0, 418.3], [-840.0, 420.2]],
            [[-843.5, 417.9], [-845.3, 418.8]],
            [[-846.0, 416.4], [-848.9, 416.9]],
            [[-846.1, 416.2], [-848.8, 415.0]],
        ],
        bed: 27.15,
        water: 27.38,
        lined: false,
    },
    Basin {
        banks: &[
            [[-846.0, 416.0], [-848.5, 414.7]],
            [[-844.2, 413.1], [-847.3, 412.9]],
            [[-843.3, 412.3], [-846.0, 411.2]],
            [[-841.7, 411.7], [-846.6, 410.3]],
            [[-840.5, 410.7], [-846.4, 409.5]],
            [[-840.3, 409.4], [-846.2, 408.6]],
            [[-840.9, 407.8], [-846.1, 407.6]],
            [[-842.2, 406.7], [-846.2, 406.7]],
            [[-843.6, 406.2], [-846.5, 405.9]],
            [[-845.3, 404.5], [-847.0, 405.3]],
        ],
        bed: 25.5,
        water: 25.85,
        lined: true,
    },
    Basin {
        banks: &[
            [[-818.4, 381.8], [-815.2, 378.0]],
            [[-816.6, 384.0], [-813.5, 380.3]],
            [[-815.0, 386.0], [-811.8, 382.3]],
            [[-812.7, 388.3], [-810.0, 384.6]],
            [[-811.2, 390.3], [-807.5, 386.7]],
            [[-809.0, 392.0], [-806.0, 389.0]],
            [[-807.4, 393.9], [-803.8, 391.4]],
            [[-806.6, 394.2], [-804.2, 393.6]],
        ],
        bed: 22.5,
        water: 22.95,
        lined: true,
    },
];
pub const PLUNGE: &Basin = &BASINS[5];
pub const POOL: &Basin = &BASINS[6];

/// The rubble walls round them: places with the height of the top there, and the height of the foot.
pub const WALLS: &[Rubble] = &[
    // On the side of the lawn: the trough, the basin, and the one beyond the stair.
    Rubble(
        &[
            [-808.2, 420.0, 30.0],
            [-821.4, 420.0, 29.8],
            [-821.9, 419.55, 29.5],
            [-827.1, 419.6, 29.4],
        ],
        26.8,
    ),
    Rubble(
        &[
            [-829.15, 419.6, 29.3],
            [-833.9, 419.55, 29.1],
            [-835.8, 419.2, 29.0],
        ],
        26.2,
    ),
    // On the side of the avenue.
    Rubble(
        &[
            [-827.1, 421.85, 30.1],
            [-822.0, 421.75, 30.0],
            [-814.5, 421.7, 30.2],
        ],
        28.1,
    ),
    Rubble(
        &[
            [-832.3, 421.85, 29.9],
            [-836.0, 421.05, 29.3],
            [-840.0, 420.05, 29.0],
            [-845.3, 418.85, 28.8],
            [-848.95, 416.95, 28.4],
            [-849.0, 414.9, 27.6],
        ],
        26.6,
    ),
    // The tank: east wing, east wall, south avenue wall, and west wall.
    // The north gap between the rubble end-walls holds the lower rounded concrete overflow weir.
    Rubble(
        &[
            [-808.2, 420.0, 30.1],
            [-808.3, 421.7, 30.7],
            [-809.0, 423.6, 31.1],
            [-814.35, 423.6, 31.1],
            [-814.35, 421.7, 30.7],
        ],
        28.7,
    ),
    // The low row of single stones on the north side of the channel.
    Rubble(
        &[
            [-833.75, 419.5, 28.6],
            [-833.8, 418.3, 27.9],
            [-835.4, 417.95, 27.9],
            [-837.7, 418.35, 27.85],
            [-840.0, 418.35, 27.75],
            [-843.5, 417.85, 27.75],
            [-845.95, 416.3, 27.7],
        ],
        26.0,
    ),
];

/// The pool with the fountain, where the stream turns.
/// On the flat: the pool with the fountain, whose arm ends at the footbridge, and the hole between the deck and the slab under the magnolias.
pub static LOWER: [Basin; 2] = [
    Basin {
        banks: &[
            [[-863.5, 387.6], [-863.4, 389.1]],
            [[-862.6, 386.8], [-861.4, 390.4]],
            [[-860.7, 386.6], [-859.6, 389.7]],
            [[-859.3, 387.7], [-858.4, 389.4]],
            [[-857.6, 388.1], [-857.0, 389.6]],
            [[-856.1, 388.6], [-854.95, 389.7]],
        ],
        bed: 25.1,
        water: 25.5,
        lined: true,
    },
    Basin {
        banks: &[
            [[-823.35, 377.75], [-823.1, 378.95]],
            [[-818.8, 378.4], [-819.6, 379.35]],
        ],
        bed: 22.9,
        water: 23.15,
        lined: true,
    },
];

pub fn all() -> impl Iterator<Item = &'static Basin> {
    BASINS.iter().chain(&LOWER)
}

/// Magnolia bend, the pond under the falls, then three on the long pool's axis.
pub(super) const FOUNTAINS: [(Vec2, &Basin); 5] = [
    (vec2(-861.2, 388.4), &LOWER[0]),
    (vec2(-843.4, 408.9), PLUNGE),
    (vec2(-815.2, 381.5), POOL),
    (vec2(-811.2, 386.2), POOL),
    (vec2(-807.1, 390.5), POOL),
];
/// The stretches of the stream, from its source down, and how wide each is.
const STREAM: &[(&[Vec2], f32)] = &[
    (
        &[
            vec2(-848.2, 402.6),
            vec2(-850.5, 400.3),
            vec2(-852.6, 398.8),
            vec2(-854.6, 397.6),
            vec2(-857.3, 397.9),
            vec2(-859.1, 397.7),
            vec2(-859.9, 396.0),
            vec2(-860.5, 394.0),
            vec2(-860.6, 392.0),
            vec2(-860.5, 390.1),
        ],
        1.2,
    ),
    (
        &[
            vec2(-853.9, 387.6),
            vec2(-852.8, 386.5),
            vec2(-851.2, 385.0),
            vec2(-849.3, 383.5),
            vec2(-846.6, 382.3),
            vec2(-844.3, 381.3),
            vec2(-841.5, 380.2),
            vec2(-838.0, 378.9),
            vec2(-833.0, 378.3),
            vec2(-825.8, 378.2),
        ],
        1.7,
    ),
];

/// A stretch of the stream in short pieces: places along its middle with the height of the water, and how wide it is.
type Run = (Vec<(Vec2, f32)>, f32);

/// The channel of the stream, sunk into the lawn. The water never climbs.
static CHANNEL: LazyLock<Vec<Run>> = LazyLock::new(|| {
    let run = |line: &[Vec2], wide: f32| {
        let pieces = outdoors::pieces(line, 1.2);
        let mut level = f32::MAX;
        let mut at = |p: Vec2| {
            level = level.min(map::ground(p) - 0.15);
            (p, level)
        };
        let mut places = vec![at(pieces[0].0)];
        places.extend(pieces.iter().map(|piece| at(piece.1)));
        (places, wide)
    };
    STREAM.iter().map(|(line, wide)| run(line, *wide)).collect()
});

/// The pieces of a stretch: the outline, the bed, and the water at both ends.
fn dug((places, wide): &Run) -> Vec<(Vec<[f32; 2]>, f32, [f32; 2])> {
    let line: Vec<Vec2> = places.iter().map(|place| place.0).collect();
    let levels = places.windows(2).map(|w| [w[0].1, w[1].1]);
    rough::ribbon(&line, *wide)
        .into_iter()
        .zip(levels)
        .map(|((_, plan), ends)| (plan, ends[1] - 0.2, ends))
        .collect()
}

/// Lower rounded concrete overflow weir closing the north gap of the upper tank (`basin-01`).
const WEIR_X: [f32; 2] = [-814.35, -808.3];
const WEIR_Z: f32 = 421.7;
const WEIR_HALF_THICK: f32 = 0.20;
const WEIR_CREST_Y: f32 = 30.28;

/// The falls: the ends of the lip, the way the water goes, and the heights of the lip and of the water below.
const FALLS: [(Vec2, Vec2, Vec2, [f32; 2]); 4] = [
    (
        vec2(-848.5, 414.85),
        vec2(-846.2, 416.05),
        vec2(0.46, -0.89),
        [27.4, 25.85],
    ),
    (
        vec2(-835.9, 419.4),
        vec2(-837.25, 420.7),
        vec2(-0.69, -0.72),
        [28.58, 27.38],
    ),
    (
        vec2(-821.45, 420.3),
        vec2(-821.45, 421.4),
        vec2(-1.0, 0.0),
        [29.36, 28.7],
    ),
    (
        vec2(-814.12, WEIR_Z),
        vec2(-808.52, WEIR_Z),
        vec2(0.0, -1.0),
        [30.3, 29.35],
    ),
];

pub fn near(p: Vec2, margin: f32) -> bool {
    all().any(|basin| basin.holds(p))
        || STREAM
            .iter()
            .any(|(line, wide)| from_line(p, line) < wide / 2.0 + margin)
}

/// The ground that is cut away.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let stream = CHANNEL
        .iter()
        .flat_map(dug)
        .map(|(plan, bed, _)| (wound(plan), bed));
    all()
        .flat_map(|basin| basin.parts().map(|part| (part, basin.bed)))
        .chain(stream)
        .collect()
}

pub fn build(m: &mut Model) {
    // The stream's channel of concrete: its bed, and a low side along each bank.
    for (plan, bed, _) in CHANNEL.iter().flat_map(dug) {
        let [a, b, c, d] = [0, 1, 2, 3].map(|i| Vec2::from(plan[i]));
        for (from, to) in [(a, b), (d, c)] {
            m.show(
                Mat::RealConcrete,
                Model::band(from, to, 0.16),
                bed - 0.1,
                map::ground(from).min(map::ground(to)) - 0.01,
            );
        }
        m.floor(plan, bed, 0.1, Mat::RealConcrete, Mat::RealConcrete);
    }
    for (i, basin) in all().enumerate() {
        m.group(basin_id(i));
        m.floor(
            basin.outline(),
            basin.bed,
            0.1,
            Mat::RealConcrete,
            Mat::RealConcrete,
        );
        if i == 0 {
            // Solid lower body of the concrete overflow weir between the rubble tank end-walls.
            m.show(
                Mat::RealConcrete,
                Model::band(
                    vec2(WEIR_X[0], WEIR_Z),
                    vec2(WEIR_X[1], WEIR_Z),
                    WEIR_HALF_THICK * 2.0,
                ),
                29.0,
                WEIR_CREST_Y - WEIR_HALF_THICK + 0.02,
            );
        }
        if !basin.lined {
            continue;
        }
        let banks = [0, 1].map(|side| {
            basin
                .banks
                .iter()
                .map(|pair| Vec2::from(pair[side]))
                .collect::<Vec<_>>()
        });
        let ends = [basin.banks[0], basin.banks[basin.banks.len() - 1]]
            .map(|pair| pair.map(Vec2::from).to_vec());
        let is_reflecting_pool = i == 6;
        let rim_mat = if is_reflecting_pool {
            Mat::RealRubble
        } else {
            Mat::RealConcrete
        };
        let rim_wide = if is_reflecting_pool { 0.34 } else { 0.24 };
        for (a, b) in banks
            .iter()
            .chain(&ends)
            .flat_map(|line| outdoors::pieces(line, 0.8))
        {
            let ground = map::ground(a).min(map::ground(b));
            let rim_top = if is_reflecting_pool {
                (ground + 0.16).max(basin.water + 0.22)
            } else {
                (ground - 0.02).max(basin.water + 0.06)
            };
            m.show(
                rim_mat,
                Model::band(a, b, rim_wide),
                basin.bed - 0.1,
                rim_top,
            );
        }
    }
}

/// The pale concrete walk along the west side of the reflecting pool.
pub(super) const WEST_POOL_WALK: &[Vec2] = &[
    vec2(-820.2, 382.4),
    vec2(-811.6, 392.4),
    vec2(-809.8, 395.0),
];
pub(super) const WEST_POOL_WIDE: f32 = 2.5;
const EAST_POOL_WALK: &[Vec2] = &[
    vec2(-813.6, 377.3),
    vec2(-801.9, 390.8),
    vec2(-801.7, 392.4),
    vec2(-802.7, 394.3),
    vec2(-805.5, 395.6),
    vec2(-811.0, 395.8),
];
const EAST_POOL_WIDE: f32 = 2.3;

static POOL_WALK_OUTLINE: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| {
    let west = rough::ribbon(WEST_POOL_WALK, WEST_POOL_WIDE);
    let east = rough::ribbon(EAST_POOL_WALK, EAST_POOL_WIDE);
    vec![
        west[0].1[3],
        west[0].1[2],
        west[1].1[2],
        east[4].1[1],
        east[4].1[0],
        east[3].1[0],
        east[2].1[0],
        east[1].1[0],
        east[0].1[0],
        [-813.0, 376.6],
        [-815.5, 377.85],
        POOL.banks[0][1],
        POOL.banks[0][0],
        [-819.05, 381.85],
        west[0].1[0],
    ]
});

pub(super) fn on_pool_walk(p: Vec2) -> bool {
    contains(&POOL_WALK_OUTLINE, p) && !POOL.holds(p)
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    // The pale walks along both sides of the pool, and round its south end.
    s.lay_real(
        tile,
        Mat::RealConcrete,
        super::PLAIN,
        WEST_POOL_WALK,
        WEST_POOL_WIDE,
        2,
    );
    s.lay_real(
        tile,
        Mat::RealConcrete,
        super::PLAIN,
        EAST_POOL_WALK,
        EAST_POOL_WIDE,
        2,
    );
    let west = rough::ribbon(WEST_POOL_WALK, WEST_POOL_WIDE);
    let east = rough::ribbon(EAST_POOL_WALK, EAST_POOL_WIDE);
    let mut put = |way: Vec2, pts: &[[f32; 2]]| {
        let plan = wound(pts.to_vec());
        s.lay(tile, Mat::RealConcrete, &plan, 2);
        s.real(Mat::RealConcrete, super::PLAIN, way, |_| {});
    };
    let proj = |p: [f32; 2], a: Vec2, b: Vec2| -> [f32; 2] {
        let u = (b - a).normalize();
        let t = (Vec2::from(p) - a).dot(u).clamp(0.0, a.distance(b));
        (a + u * t).into()
    };
    // Close the north joins under the two concrete courts and extend all sides flush to the pool rim.
    let (e0_out, e0_in, w0_in) = (east[0].1[0], east[0].1[3], west[0].1[0]);
    put(
        east[0].0,
        &[[-813.0, 376.6], e0_out, e0_in, [-815.5, 377.85]],
    );
    put(
        east[0].0,
        &[[-815.5, 377.85], e0_in, POOL.banks[0][1], [-815.4, 378.05]],
    );
    put(
        east[0].0,
        &[POOL.banks[0][1], e0_in, EAST_POOL_WALK[0].into()],
    );
    for w in POOL.banks.windows(2) {
        let (b0, b1) = (w[0][1], w[1][1]);
        let p0 = proj(b0, EAST_POOL_WALK[0], EAST_POOL_WALK[1]);
        let p1 = proj(b1, EAST_POOL_WALK[0], EAST_POOL_WALK[1]);
        put(east[0].0, &[b0, p0, p1, b1]);
    }
    put(
        east[1].0,
        &[
            POOL.banks[6][1],
            EAST_POOL_WALK[1].into(),
            EAST_POOL_WALK[2].into(),
            POOL.banks[7][1],
        ],
    );
    put(
        east[2].0,
        &[
            POOL.banks[7][1],
            EAST_POOL_WALK[2].into(),
            EAST_POOL_WALK[3].into(),
        ],
    );
    put(
        east[3].0,
        &[
            POOL.banks[7][1],
            EAST_POOL_WALK[3].into(),
            EAST_POOL_WALK[4].into(),
        ],
    );
    put(
        east[3].0,
        &[POOL.banks[7][1], EAST_POOL_WALK[4].into(), POOL.banks[7][0]],
    );
    put(
        east[4].0,
        &[
            POOL.banks[7][0],
            EAST_POOL_WALK[4].into(),
            EAST_POOL_WALK[5].into(),
        ],
    );
    put(
        east[4].0,
        &[
            POOL.banks[7][0],
            EAST_POOL_WALK[5].into(),
            WEST_POOL_WALK[2].into(),
        ],
    );
    put(
        west[1].0,
        &[POOL.banks[7][0], WEST_POOL_WALK[2].into(), POOL.banks[6][0]],
    );
    put(
        west[0].0,
        &[w0_in, POOL.banks[0][0], WEST_POOL_WALK[0].into()],
    );
    put(
        west[0].0,
        &[
            POOL.banks[0][0],
            proj(POOL.banks[0][0], WEST_POOL_WALK[0], WEST_POOL_WALK[1]),
            WEST_POOL_WALK[0].into(),
        ],
    );
    for (i, w) in POOL.banks.windows(2).enumerate() {
        let (b0, b1) = (w[0][0], w[1][0]);
        let (seg, a, b) = if i < 5 {
            (west[0].0, WEST_POOL_WALK[0], WEST_POOL_WALK[1])
        } else {
            (west[1].0, WEST_POOL_WALK[1], WEST_POOL_WALK[2])
        };
        put(seg, &[b0, b1, proj(b1, a, b), proj(b0, a, b)]);
    }
    put(
        west[1].0,
        &[
            POOL.banks[5][0],
            proj(POOL.banks[5][0], WEST_POOL_WALK[1], WEST_POOL_WALK[2]),
            WEST_POOL_WALK[1].into(),
        ],
    );
    // The lip of the channel is concrete, and shows along both sides.
    for (line, wide) in STREAM {
        s.lay_real(tile, Mat::RealConcrete, WET, line, wide + 0.4, 4);
    }
}

/// Concrete that is always wet: dark, with moss.
const WET: [f32; 3] = [0.5, 0.52, 0.42];

/// What the shader has to know at a corner of the water: how far down the stream it is and how far across, and how lively the water is there.
fn flow([along, across]: [f32; 2], swift: f32) -> LinearRgba {
    LinearRgba::new(along, across, swift, 1.0)
}

/// The surface of a basin, which is lively under the falls and calm at the other end.
fn surface(s: &mut Scene, basin: &Basin) {
    let middle: Vec<Vec2> = basin
        .banks
        .iter()
        .map(|[a, b]| (Vec2::from(*a) + Vec2::from(*b)) / 2.0)
        .collect();
    s.gameplay
        .motions
        .push(json!({"kind":"water","fallback":"static","group":s.name,
        "banks":basin.banks,"height":basin.water,"speed":0.55,
        "flow":middle.iter().map(|v|v.to_array()).collect::<Vec<_>>(),
        "falls":FALLS.iter().filter(|f|(f.3[1]-basin.water).abs()<0.05)
            .map(|f|((f.0+f.1)/2.0).to_array()).collect::<Vec<_>>(),
        "fall_radius":2.6,"fall_boost":1.7}));
    let batch = s.mat(Mat::RealWater);
    batch.tint(LinearRgba::WHITE);
    // In small pieces, as each corner says how lively it is.
    for w in basin.banks.windows(2) {
        let [[a, b], [c, d]] = [w[0].map(Vec2::from), w[1].map(Vec2::from)];
        let steps = (a.distance(c).max(b.distance(d)) / 0.8).ceil() as usize;
        for (i, k) in (0..steps).flat_map(|i| (0..3).map(move |k| (i, k))) {
            let at = |i: usize, k: usize| {
                let p = a
                    .lerp(c, i as f32 / steps as f32)
                    .lerp(b.lerp(d, i as f32 / steps as f32), k as f32 / 3.0);
                Vec3::new(p.x, basin.water, p.y)
            };
            batch.quad(
                [at(i, k), at(i + 1, k), at(i + 1, k + 1), at(i, k + 1)],
                Vec3::Y,
            );
        }
    }
    batch.tint_by(|p| {
        let at = Vec2::new(p.x, p.z);
        let fall = FALLS
            .iter()
            .filter(|fall| (fall.3[1] - basin.water).abs() < 0.05)
            .map(|fall| map::distance_to_line(at, fall.0, fall.1))
            .fold(f32::MAX, f32::min);
        flow(
            rough::along(&middle, at),
            0.55 + 1.7 * (1.0 - fall / 2.6).max(0.0),
        )
    });
}

pub fn draw(s: &mut Scene) {
    for (i, basin) in all().enumerate() {
        s.group(basin_id(i));
        surface(s, basin);
        if i == 6 {
            // Flat weathered fieldstone coping capping the reflecting pool's curved stone curb (IMG_6975, IMG_6978).
            let outline = basin.outline();
            for k in 0..outline.len() {
                let (a, b) = (
                    Vec2::from(outline[k]),
                    Vec2::from(outline[(k + 1) % outline.len()]),
                );
                for (p0, p1) in outdoors::pieces(&[a, b], 0.42) {
                    let mid = p0.lerp(p1, 0.5);
                    let along = (p1 - p0).normalize();
                    let top_y =
                        (map::ground(p0).min(map::ground(p1)) + 0.17).max(basin.water + 0.23);
                    let rgb = stonework::STONES[(s.random() * 5.0) as usize % 5];
                    let sd = seed(s);
                    let len = p0.distance(p1);
                    s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
                        let mut one = crate::batch::Batch::default();
                        rough::stone(&mut one, Vec3::ZERO, Vec3::new(len * 0.56, 0.048, 0.21), sd);
                        batch.append_at(
                            one,
                            Transform::from_translation(Vec3::new(mid.x, top_y, mid.y))
                                .with_rotation(Quat::from_rotation_y(-along.to_angle())),
                        );
                    });
                }
            }
        }
    }
    s.group("stream");
    for (run, (line, width)) in CHANNEL.iter().zip(STREAM) {
        s.gameplay.motions.push(json!({"kind":"water","fallback":"static","group":s.name,
            "flow":line.iter().map(|v|v.to_array()).collect::<Vec<_>>(),"width":width,
            "segments":dug(run).into_iter().map(|(plan,_,heights)|(plan,heights)).collect::<Vec<_>>(),"speed":1.25}));
        let batch = s.mat(Mat::RealWater);
        batch.tint(LinearRgba::WHITE);
        for (plan, _, [from, to]) in dug(run) {
            let at = |i: usize, y: f32| Vec3::new(plan[i][0], y, plan[i][1]);
            let normal = (at(1, to) - at(0, from))
                .cross(at(3, from) - at(0, from))
                .normalize();
            batch.quad(
                [at(3, from), at(2, to), at(1, to), at(0, from)],
                if normal.y < 0.0 { -normal } else { normal },
            );
        }
        batch.tint_by(|p| flow(rough::along(line, Vec2::new(p.x, p.z)), 1.25));
    }
    s.group("bank-rocks");
    // Rocks along the banks. There is a gap at the bridge, whose walls stand there.
    for (line, wide) in STREAM {
        for w in line.windows(2) {
            let (along, length) = ((w[1] - w[0]).normalize(), w[0].distance(w[1]));
            let count = (length / 0.75).ceil() as usize;
            for (i, side) in (0..count).flat_map(|i| [(i, -1.0), (i, 1.0)]) {
                let p = w[0]
                    + along * (i as f32 + s.random()) * length / count as f32
                    + along.perp() * side * (wide / 2.0 + 0.12);
                let size = 0.24 + 0.18 * s.random();
                stonework::rock(s, p, size);
            }
        }
    }
    for pool in [LOWER[0].outline(), PLUNGE.outline()] {
        for i in 0..pool.len() {
            let (a, b) = (Vec2::from(pool[i]), Vec2::from(pool[(i + 1) % pool.len()]));
            let count = (a.distance(b) / 0.7).ceil() as usize;
            for k in 0..count {
                let p = a.lerp(b, (k as f32 + 0.5) / count as f32);
                if STREAM
                    .iter()
                    .all(|(line, wide)| from_line(p, line) > wide / 2.0)
                {
                    let size = 0.28 + 0.16 * s.random();
                    stonework::rock(s, p, size);
                }
            }
        }
    }

    for (i, (a, b, way, [lip, foot])) in FALLS.into_iter().enumerate() {
        s.group(format!("waterfall-{:02}", i + 1));
        let (right, long, drop) = ((b - a).normalize(), a.distance(b), lip - foot);
        let middle = (a + b) / 2.0;
        let place = |p: Vec2, y: f32| Vec3::new(p.x, foot + y, p.y);
        let level = Vec3::new(right.x, 0.0, right.y);
        if i == 3 {
            // Smooth rounded concrete bullnose crest spanning the gap between the east and west rubble tank walls.
            const ARC: usize = 10;
            let cy = WEIR_CREST_Y - WEIR_HALF_THICK;
            let r = WEIR_HALF_THICK;
            let pt =
                |x: f32, theta: f32| Vec3::new(x, cy + r * theta.sin(), WEIR_Z + r * theta.cos());
            s.real(Mat::RealConcrete, [0.72, 0.73, 0.69], Vec2::X, |batch| {
                let corners = (0..=ARC).flat_map(|k| {
                    let theta = std::f32::consts::PI * k as f32 / ARC as f32;
                    let n = Vec3::new(0.0, theta.sin(), theta.cos()).normalize();
                    [WEIR_X[0], WEIR_X[1]].map(move |x| (pt(x, theta), n))
                });
                let faces = (0..ARC as u32).flat_map(|k| [0, 1, 2, 1, 3, 2].map(|j| k * 2 + j));
                batch.net(corners, faces);
                for (x, n) in [(WEIR_X[0], Vec3::NEG_X), (WEIR_X[1], Vec3::X)] {
                    let hub = Vec3::new(x, cy, WEIR_Z);
                    for k in 0..ARC {
                        let a0 = std::f32::consts::PI * k as f32 / ARC as f32;
                        let a1 = std::f32::consts::PI * (k + 1) as f32 / ARC as f32;
                        batch.triangle([hub, pt(x, a0), pt(x, a1)], n);
                    }
                }
            });
            // Double-layered water curtain rolling seamlessly over the rounded concrete crest from basin-01 into basin-02.
            for (clear, wide, reach) in [(0.028_f32, 1.0_f32, 0.34_f32), (0.014, 0.96, 0.30)] {
                const CREST_PARTS: usize = 5;
                const DROP_PARTS: usize = 8;
                const TOTAL: usize = CREST_PARTS + DROP_PARTS;
                let rw = WEIR_HALF_THICK + clear;
                let phi0 = -0.20_f32;
                let phi1 = 1.05_f32;
                let out0 = rw * phi1.sin();
                let y0 = cy + rw * phi1.cos();
                let drop_h = y0 - foot;
                let edge = |k: usize, end: f32| {
                    let (out, y) = if k <= CREST_PARTS {
                        let phi = phi0 + (phi1 - phi0) * (k as f32 / CREST_PARTS as f32);
                        (rw * phi.sin(), cy + rw * phi.cos())
                    } else {
                        let u = (k - CREST_PARTS) as f32 / DROP_PARTS as f32;
                        (out0 + reach * u, y0 - drop_h * (0.65 * u + 0.35 * u * u))
                    };
                    let p = middle + right * end * long / 2.0 * wide + way * out;
                    Vec3::new(p.x, y, p.y)
                };
                let normal = |k: usize| {
                    let down = edge((k + 1).min(TOTAL), 0.0) - edge(k.saturating_sub(1), 0.0);
                    let n = level.cross(down).normalize();
                    if n.dot(Vec3::new(way.x, 0.4, way.y)) < 0.0 {
                        -n
                    } else {
                        n
                    }
                };
                let corners =
                    (0..=TOTAL).flat_map(|k| [-1.0, 1.0].map(|end| (edge(k, end), normal(k))));
                let faces = (0..TOTAL as u32)
                    .flat_map(|k| [0, 1, 2, 1, 3, 2, 0, 2, 1, 1, 2, 3].map(|j| k * 2 + j));
                s.mat(Mat::RealFall).net(corners, faces);
            }
        } else {
            // The dark wall with a ledge that stands out, water over it in streaks, and foam at its foot.
            s.real(Mat::RealRock, [0.45, 0.45, 0.4], Vec2::X, |batch| {
                batch.block(
                    place(middle, drop / 2.0 - 0.3),
                    level,
                    Vec3::new(long + 0.3, drop + 0.56, 0.4),
                )
            });
            if i < 2 {
                let seed = seed(s);
                s.real(Mat::RealRock, stonework::STONES[4], Vec2::X, |batch| {
                    batch.block(
                        place(middle + way * 0.06, drop - 0.08),
                        level,
                        Vec3::new(long + 0.4, 0.1, 0.44),
                    )
                });
                stonework::boulder(
                    s,
                    place(a - right * 0.2, drop - 0.1),
                    0.26 + (seed % 7) as f32 * 0.01,
                );
            }
            // The water bends over the lip and falls away from it in a curve. Two sheets, one behind the other.
            for (behind, wide) in [(0.0, 1.0), (0.05, 0.88)] {
                const PARTS: usize = 8;
                let edge = |k: usize, end: f32| {
                    let t = k as f32 / PARTS as f32;
                    let out = 0.2 - behind + (0.1 + 0.16 * drop.sqrt()) * t.sqrt();
                    let p = middle + right * end * long / 2.0 * wide + way * out;
                    place(p, drop * (1.0 - t * t) + 0.012)
                };
                let normal = |k: usize| {
                    let down = edge((k + 1).min(PARTS), 0.0) - edge(k.saturating_sub(1), 0.0);
                    let n = level.cross(down).normalize();
                    if n.dot(Vec3::new(way.x, 0.3, way.y)) < 0.0 {
                        -n
                    } else {
                        n
                    }
                };
                let corners =
                    (0..=PARTS).flat_map(|k| [-1.0, 1.0].map(|end| (edge(k, end), normal(k))));
                // Seen from both sides.
                let faces = (0..PARTS as u32)
                    .flat_map(|k| [0, 1, 2, 1, 3, 2, 0, 2, 1, 1, 2, 3].map(|i| k * 2 + i));
                s.mat(Mat::RealFall).net(corners, faces);
            }
        }
        // Foam where it lands.
        for _ in 0..(long * 14.0) as usize {
            let p = a.lerp(b, s.random()) + way * (0.36 + 0.16 * drop.sqrt() + 0.24 * s.random());
            let size = 0.03 + 0.07 * s.random();
            s.tinted(0xDDE5E8, |batch| {
                batch.tuft(place(p, 0.0), Vec3::new(size * 1.5, size * 0.6, size * 1.5))
            });
        }
        if i < 2 {
            for end in [a - right * 0.3, b + right * 0.3] {
                for k in 0..4 {
                    stonework::boulder(
                        s,
                        place(end - way * (k as f32 * 0.14 - 0.35), 0.1 + k as f32 * 0.3),
                        0.34,
                    );
                }
            }
        }
    }
    s.group("pool-rocks");
    // Boulders in the pool under the falls, and a stone in the channel.
    for (x, z, size) in [
        (-845.3, 407.6, 0.4),
        (-844.6, 410.4, 0.34),
        (-846.0, 412.9, 0.42),
    ] {
        stonework::boulder(s, Vec3::new(x, PLUNGE.bed + 0.25, z), size);
    }
    stonework::boulder(s, Vec3::new(-842.4, 27.3, 419.0), 0.3);
    // The great flat stone at the corner of the tank.
    s.real(Mat::RealRock, stonework::STONES[1], Vec2::X, |batch| {
        rough::stone(
            batch,
            Vec3::new(-809.4, 31.2, 423.4),
            Vec3::new(0.95, 0.15, 0.62),
            11,
        )
    });
    s.group("pipe");
    // The feed pipe resting along the floor of the upper tank (submerged when filled).
    s.mat(Mat::Steel).block(
        Vec3::new(-811.6, 29.52, 422.7),
        Vec3::X,
        Vec3::new(5.0, 0.07, 0.07),
    );

    s.group("reflecting-pool");
    // The stones of the rim of the reflecting pool, which waves on both sides.
    let rim = |pair: usize| {
        POOL.banks
            .iter()
            .map(|banks| Vec2::from(banks[pair]))
            .collect::<Vec<_>>()
    };
    let ends =
        [POOL.banks[0], POOL.banks[POOL.banks.len() - 1]].map(|pair| pair.map(Vec2::from).to_vec());
    for (a, b) in [rim(0), rim(1)]
        .iter()
        .chain(&ends)
        .flat_map(|line| outdoors::pieces(line, 0.6))
    {
        let (along, middle) = ((b - a).normalize(), (a + b) / 2.0);
        let light = 1.35 + 0.5 * s.random();
        let half = along * (a.distance(b) * 0.48);
        let side = along.perp() * 0.21;
        let mut local_ground = POOL.water + 0.235;
        for u in [-1.0, 0.0, 1.0] {
            for v in [-1.0, 0.0, 1.0] {
                local_ground = local_ground.max(map::ground(middle + half * u + side * v));
            }
        }
        let top = local_ground + 0.065 + 0.035 * s.random();
        let bottom = POOL.water - 0.15;
        s.real(
            Mat::RealRock,
            [light * 1.2, light, light * 0.78],
            Vec2::X,
            |batch| {
                batch.block(
                    Vec3::new(middle.x, (top + bottom) / 2.0, middle.y),
                    Vec3::new(along.x, 0.0, along.y),
                    Vec3::new(a.distance(b) * 0.96, top - bottom, 0.42),
                )
            },
        );
    }
    s.group("east-kerb");
    // The low kerb along the walk east of it.
    for (a, b) in outdoors::pieces(
        &[
            vec2(-813.2, 376.2),
            vec2(-807.4, 382.9),
            vec2(-801.6, 389.6),
        ],
        1.2,
    ) {
        let (from, to) = (up(a, 0.06), up(b, 0.06));
        let slope = (to - from).normalize();
        s.mat(Mat::Stone).tilted_block(
            (from + to) / 2.0,
            slope,
            (Vec3::Y - slope * slope.y).normalize(),
            Vec3::new(from.distance(to), 0.22, 0.2),
        );
    }

    s.group("fountain");
    for (i, (at, basin)) in FOUNTAINS.into_iter().enumerate() {
        if i > 0 {
            s.group(format!("fountain-{:02}", i + 1));
        }
        fountain(s, at, basin.water, i as u32);
    }
}

/// Anchor each mound to the waterline, independent of bed depth. The falling spray uses the
/// existing animated waterfall batch. No particle entities, extra lights or per-frame mesh updates.
fn fountain(s: &mut Scene, at: Vec2, water: f32, index: u32) {
    let point = |p: Vec2, h: f32| Vec3::new(at.x + p.x, water + h, at.y + p.y);
    let phase = index as f32 * 1.37;
    for i in 0..5 {
        let base = i < 4;
        let turn = Vec2::from_angle(phase + i as f32 * 1.57) * if base { 0.4 } else { 0.0 };
        let center = point(turn, if base { 0.08 } else { 0.39 });
        s.real(Mat::RealRock, stonework::STONES[2], Vec2::X, |batch| {
            rough::stone(
                batch,
                center,
                Vec3::new(0.47, 0.39, 0.44),
                60 + 5 * index + i,
            );
        });
    }
    let summit = 1.82 + 0.09 * phase.sin();
    s.tinted(0xE4ECEE, |batch| {
        for k in 0..4 {
            let r = 0.042 + k as f32 * 0.012;
            batch.tuft(
                point(Vec2::ZERO, 0.72 + (summit - 0.82) * k as f32 / 3.0),
                Vec3::new(r, 0.24, r),
            );
        }
    });
    // Narrow ribbons thrown out from the head of the jet, dropping with the square of travel time.
    for k in 0..9 {
        let angle = phase + k as f32 * 0.698;
        let way = Vec2::from_angle(angle);
        let across = way.perp();
        let radius = 0.72 + 0.16 * (angle * 4.0).cos();
        let high = summit - 0.18 * (angle * 3.0).sin().abs();
        let corners = (0..=5).flat_map(|j| {
            let t = j as f32 / 5.0;
            let n = Vec3::new(way.x * 2.0 * high * t, radius, way.y * 2.0 * high * t).normalize();
            [-1.0, 1.0].map(|side| {
                (
                    point(
                        way * radius * t + across * (side * (0.027 - t * 0.018)),
                        high * (1.0 - t * t),
                    ),
                    n,
                )
            })
        });
        let faces = (0..5u32).flat_map(|j| [0, 1, 2, 1, 3, 2, 0, 2, 1, 1, 2, 3].map(|i| j * 2 + i));
        s.mat(Mat::RealFall).net(corners, faces);
    }

    // Stone-arched culvert mouth, sloped concrete bank apron, and single-course fieldstone borders
    // along the upper open drainage flume (IMG_2151, IMG_0045).
    s.group("stream-culvert");
    let mouth = STREAM[0].0[0];
    let flow = (STREAM[0].0[1] - mouth).normalize();
    let across = flow.perp();
    let flow3 = Vec3::new(flow.x, 0.0, flow.y);
    let across3 = Vec3::new(across.x, 0.0, across.y);
    let mouth_y = map::ground(mouth) - 0.12;
    // Dark recessed tunnel interior shadow under the stone crossing.
    s.tinted(0x161719, |batch| {
        batch.block(
            Vec3::new(mouth.x, mouth_y + 0.24, mouth.y) - flow3 * 0.35,
            across3,
            Vec3::new(1.18, 0.56, 0.52),
        );
    });
    // Arched rubble stone culvert voussoirs & low wing cheeks framing the portal.
    const ARCH_STONES: usize = 7;
    for i in 0..ARCH_STONES {
        let a = std::f32::consts::PI * (i as f32 + 0.5) / ARCH_STONES as f32;
        let offset = across * (a.cos() * 0.70);
        let p = mouth + offset - flow * 0.10;
        let y = mouth_y + 0.06 + a.sin() * 0.62;
        let rgb = stonework::STONES[i % stonework::STONES.len()];
        let seed = seed(s);
        s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
            rough::stone(
                batch,
                Vec3::new(p.x, y, p.y),
                Vec3::new(0.24, 0.19, 0.28),
                seed,
            );
        });
    }
    // Sloped flat concrete lawn-lip apron along the left/south bank and single-course fieldstone borders.
    for (idx, w) in STREAM[0].0.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let seg_dir = (b - a).normalize();
        let seg_side = seg_dir.perp();
        let seg_len = a.distance(b);
        let mid = a.lerp(b, 0.5);
        // Flat concrete lip slab bordering the left bank of the shallow flume (IMG_2151).
        let lip = mid + seg_side * 0.88;
        let lip_y = map::ground(lip);
        s.real(Mat::RealConcrete, [0.95, 0.94, 0.90], seg_dir, |batch| {
            batch.block(
                Vec3::new(lip.x, lip_y - 0.02, lip.y),
                Vec3::new(seg_dir.x, 0.0, seg_dir.y),
                Vec3::new(seg_len + 0.08, 0.10, 0.42),
            );
        });
        // Low single-course fieldstone edging tucked along both banks of the flume.
        for side in [-0.66_f32, 0.66] {
            for k in 0..3 {
                let p = a.lerp(b, (k as f32 + 0.5) / 3.0) + seg_side * side;
                let y = map::ground(p) - 0.03;
                let rgb = stonework::STONES[(idx * 3 + k) % stonework::STONES.len()];
                let seed = seed(s);
                s.real(Mat::RealRock, rgb, Vec2::X, |batch| {
                    rough::stone(
                        batch,
                        Vec3::new(p.x, y, p.y),
                        Vec3::new(0.18, 0.11, 0.16),
                        seed,
                    );
                });
            }
        }
    }
}

fn basin_id(i: usize) -> String {
    match i {
        6 => "reflecting-pool".into(),
        7 => "fountain-pool".into(),
        _ => format!("basin-{:02}", i + 1),
    }
}

// Public collision recipe from mandatoryfuntime decc4d67 (MIT).
pub fn solids() -> Vec<Vec<[f32; 2]>> {
    let stream = STREAM.iter().flat_map(|(line, wide)| {
        line.windows(2)
            .map(move |w| wound(Model::band(w[0], w[1], wide * 0.8)))
    });
    all().flat_map(Basin::parts).chain(stream).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upper_tank_water_overtops_open_north_weir_into_trough() {
        // Keep WALLS length stable so downstream retaining-wall-* node IDs do not shift.
        assert_eq!(WALLS.len(), 6);
        let tank_wall = &WALLS[4].0;
        assert_eq!(tank_wall.len(), 5);
        // The rubble wall ends at the west north corner without closing across the north gap.
        let east_north = tank_wall[1];
        let west_north = tank_wall[4];
        assert!((east_north[1] - WEIR_Z).abs() < 1e-3);
        assert!((west_north[1] - WEIR_Z).abs() < 1e-3);
        assert!(east_north[2] > BASINS[0].water + 0.25);
        assert!(west_north[2] > BASINS[0].water + 0.25);
        // Basin-01 water sits flush above the concrete weir crest and matches waterfall-04's lip.
        assert!(BASINS[0].water > WEIR_CREST_Y);
        assert!(BASINS[0].water - WEIR_CREST_Y < 0.05);
        let (fall_a, fall_b, way, [lip, foot]) = FALLS[3];
        assert!((lip - BASINS[0].water).abs() < 1e-3);
        assert!((foot - BASINS[1].water).abs() < 1e-3);
        assert!(way.y < -0.99);
        // Waterfall spans cleanly inside the concrete weir between the rubble end-walls.
        assert!(fall_a.x > WEIR_X[0] && fall_b.x < WEIR_X[1]);
        // Parabolic landing stays well inside basin-02 (z in 420.0..421.7).
        let land_z = WEIR_Z - ((WEIR_HALF_THICK + 0.028) * 1.05_f32.sin() + 0.34);
        assert!(land_z > 420.2 && land_z < WEIR_Z - WEIR_HALF_THICK);
    }
}
