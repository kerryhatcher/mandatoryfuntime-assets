// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The ways over the lower stream: the footbridge by the standing stone, the stair from Magnolia Street with its deck under the magnolias, and
//! the slab where the water runs into the reflecting pool. The brick walk's own bridge is in `stonework`, and the winding stair crosses the
//! water by itself.

use super::{
    stonework::{self, Rubble},
    *,
};
use crate::outdoors::steps;

/// The footbridge by the standing stone: the middle of its walk from end to end.
pub const FOOTBRIDGE: [Vec2; 2] = [vec2(-855.45, 387.85), vec2(-854.0, 389.05)];
/// The concrete walk that leads over it.
pub const CONCRETE: &[Vec2] = &[
    vec2(-862.0, 383.8),
    vec2(-859.7, 384.8),
    vec2(-856.1, 387.1),
    vec2(-853.4, 389.3),
];

/// The middle of the way in from Magnolia Street: the foot of the brick stair, its head, the step in the deck, the end of the deck, and the foot
/// of the steps down to the court.
const WAY_IN: [Vec2; 5] = [
    vec2(-826.18, 371.2),
    vec2(-825.34, 374.6),
    vec2(-824.88, 376.45),
    vec2(-824.16, 379.36),
    vec2(-823.95, 380.23),
];
const ENTRY_WIDTH: f32 = 1.8;
const LAWN_WIDTH: f32 = 1.8;
const SLAB: f32 = 23.68;
const DECK: f32 = 23.95;
/// The slab at the end of the pool: where its steps begin and end on both sides.
const LAST: [Vec2; 4] = [
    vec2(-819.45, 380.9),
    vec2(-818.93, 380.29),
    vec2(-816.77, 377.76),
    vec2(-816.25, 377.15),
];
const LAST_SLAB: f32 = 23.65;
/// Two steps of brick from the court up to the lawn.
const TO_LAWN: [Vec2; 2] = [vec2(-813.55, 375.8), vec2(-813.0, 375.35)];
/// The concrete courts on both sides of the slab.
pub(super) const COURTS: [&[[f32; 2]]; 2] = [
    &[
        [-825.0, 380.5],
        [-822.9, 380.0],
        [-820.5, 380.2],
        [-818.9, 381.9],
        [-820.6, 383.4],
        [-823.5, 383.6],
    ],
    &[
        [-817.1, 376.4],
        [-814.2, 375.0],
        [-812.8, 376.7],
        [-815.4, 378.0],
    ],
];
/// An iron grate lies flat in each court.
const GRATES: [Vec2; 2] = [vec2(-822.3, 381.9), vec2(-814.9, 376.7)];

/// The rubble walls beside them.
pub const WALLS: &[Rubble] = &[
    Rubble(
        &[
            [-827.25, 371.46, 22.75],
            [-826.41, 374.86, 24.05],
            [-825.95, 376.71, 24.3],
            [-825.23, 379.62, 24.45],
            [-825.02, 380.49, 24.1],
        ],
        22.0,
    ),
    Rubble(
        &[
            [-825.11, 370.94, 22.7],
            [-824.27, 374.34, 24.05],
            [-823.81, 376.19, 24.3],
            [-823.09, 379.1, 24.45],
            [-822.88, 379.97, 24.1],
        ],
        22.0,
    ),
    Rubble(
        &[
            [-820.29, 380.19, 24.0],
            [-819.77, 379.58, 24.2],
            [-817.61, 377.05, 24.2],
            [-817.09, 376.44, 24.0],
        ],
        22.6,
    ),
    Rubble(
        &[
            [-818.61, 381.61, 23.8],
            [-818.09, 381.0, 23.95],
            [-815.93, 378.47, 23.95],
            [-815.41, 377.86, 23.8],
        ],
        22.4,
    ),
];

/// Where a player stands on the way over them, and how high.

pub fn paved(p: Vec2) -> bool {
    from_line(p, CONCRETE) < 1.2
        || from_line(p, &WAY_IN) < 1.5
        || from_line(p, &LAST) < 1.5
        || from_line(p, &TO_LAWN) < 1.2
        || COURTS.iter().any(|court| contains(court, p))
}

/// The ground that is cut away under the stairs.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let cut = |foot: Vec2, head: Vec2, wide: f32| {
        (
            wound(Model::band(foot, head, wide)),
            map::ground(foot) - 0.35,
        )
    };
    vec![
        cut(WAY_IN[0], WAY_IN[1], ENTRY_WIDTH),
        cut(TO_LAWN[0], TO_LAWN[1], LAWN_WIDTH),
    ]
}

pub fn build(m: &mut Model) {
    m.group("bridge-01");
    let [a, b] = FOOTBRIDGE;
    m.ramp(
        a,
        b,
        1.84,
        map::ground(a) + 0.05,
        map::ground(b) + 0.05,
        0.14,
        Mat::RealConcrete,
        Mat::RealConcrete,
    );
    m.gameplay.surfaces.last_mut().unwrap()["kind"] = json!("bridge");
    m.group("magnolia-stairs");
    let [foot, head, step, end, court] = WAY_IN;
    steps(
        m,
        foot,
        head,
        ENTRY_WIDTH,
        [map::ground(foot), SLAB],
        Mat::RealPaving,
    );
    m.floor(
        Model::band(head, step, ENTRY_WIDTH),
        SLAB,
        0.4,
        Mat::RealConcrete,
        Mat::RealConcrete,
    );
    m.floor(
        Model::band(step, end, ENTRY_WIDTH),
        DECK,
        0.6,
        Mat::RealConcrete,
        Mat::RealConcrete,
    );
    steps(
        m,
        court,
        end,
        ENTRY_WIDTH,
        [map::ground(court), DECK],
        Mat::RealConcrete,
    );
    m.group("pool-crossing");
    steps(
        m,
        LAST[0],
        LAST[1],
        1.8,
        [map::ground(LAST[0]), LAST_SLAB],
        Mat::RealConcrete,
    );
    m.floor(
        Model::band(LAST[1], LAST[2], 1.8),
        LAST_SLAB,
        0.5,
        Mat::RealConcrete,
        Mat::RealConcrete,
    );
    steps(
        m,
        LAST[3],
        LAST[2],
        1.8,
        [map::ground(LAST[3]), LAST_SLAB],
        Mat::RealConcrete,
    );
    steps(
        m,
        TO_LAWN[0],
        TO_LAWN[1],
        LAWN_WIDTH,
        [map::ground(TO_LAWN[0]), map::ground(TO_LAWN[1]) + 0.05],
        Mat::RealPaving,
    );
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay_real(tile, Mat::RealConcrete, [0.8; 3], CONCRETE, 1.4, 3);
    for court in COURTS {
        s.lay(tile, Mat::RealConcrete, court, 3);
        s.real(Mat::RealConcrete, PLAIN, Vec2::X, |_| {});
    }
}

pub fn draw(s: &mut Scene) {
    // The noses of the brick steps from the street.
    let (foot, head) = (WAY_IN[0], WAY_IN[1]);
    let low = map::ground(foot);
    let count = ((SLAB - low) / 0.16).round().max(1.0) as usize;
    let (along, deep) = (
        (head - foot).normalize(),
        foot.distance(head) / count as f32,
    );
    for i in 0..count {
        stonework::nose(
            s,
            foot + along * (i as f32 * deep + 0.09),
            low + (SLAB - low) * (i + 1) as f32 / count as f32,
            along,
            along.perp(),
            ENTRY_WIDTH,
        );
    }
    s.group("court-grates");
    for at in GRATES {
        s.mat(Mat::Rubber)
            .block(up(at, 0.045), Vec3::X, Vec3::new(0.6, 0.02, 0.45));
        let iron = s.mat(Mat::BrownShingle);
        for k in 0..9 {
            iron.block(
                up(at + vec2((k as f32 - 4.0) * 0.07, 0.0), 0.058),
                Vec3::X,
                Vec3::new(0.03, 0.02, 0.45),
            );
        }
    }
    // Cast-iron trench drain grate spanning the brick walk between granite curbs (IMG_6932, IMG_6933).
    let trench = vec2(-843.8, 398.9);
    let walk_dir = (MAIN_WALK[5] - MAIN_WALK[4]).normalize();
    let across = walk_dir.perp();
    let across3 = Vec3::new(across.x, 0.0, across.y);
    let trench_base = up(trench, 0.026);
    s.mat(Mat::Rubber)
        .block(trench_base, across3, Vec3::new(2.15, 0.022, 0.34));
    let iron = s.mat(Mat::Metal);
    for side in [-0.15_f32, 0.15] {
        let p = trench + walk_dir * side;
        iron.block(up(p, 0.038), across3, Vec3::new(2.15, 0.018, 0.035));
    }
    for k in -14..=14 {
        let p = trench + across * (k as f32 * 0.072);
        iron.block(up(p, 0.038), across3, Vec3::new(0.026, 0.018, 0.32));
    }
    // Round cast-iron drain cover set in a rough stone collar beside the lowest west brick steps (IMG_6902).
    let lid = vec2(-864.5, 399.0);
    let lid_y = map::ground(lid);
    for i in 0..10 {
        let a = i as f32 * std::f32::consts::TAU / 10.0;
        let p = lid + Vec2::from_angle(a) * 0.46;
        stonework::boulder(s, Vec3::new(p.x, lid_y + 0.02, p.y), 0.13);
    }
    let cover = s.mat(Mat::Metal);
    for i in 0..12 {
        let a0 = i as f32 * std::f32::consts::TAU / 12.0;
        let a1 = (i + 1) as f32 * std::f32::consts::TAU / 12.0;
        let c0 = Vec3::new(lid.x, lid_y + 0.04, lid.y);
        let p0 = Vec3::new(
            lid.x + a0.cos() * 0.32,
            lid_y + 0.04,
            lid.y + a0.sin() * 0.32,
        );
        let p1 = Vec3::new(
            lid.x + a1.cos() * 0.32,
            lid_y + 0.04,
            lid.y + a1.sin() * 0.32,
        );
        cover.triangle([c0, p1, p0], Vec3::Y);
    }
    for a_idx in 0..3 {
        let a = a_idx as f32 * std::f32::consts::FRAC_PI_3;
        let dir3 = Vec3::new(a.cos(), 0.0, a.sin());
        cover.block(
            Vec3::new(lid.x, lid_y + 0.046, lid.y),
            dir3,
            Vec3::new(0.60, 0.014, 0.028),
        );
    }
}

#[test]
fn ground_cuts_match_stair_widths() {
    crate::GRID.get_or_init(|| {
        let mut grid: Vec<_> = [1_i32, -860, 350, 80, 80]
            .into_iter()
            .flat_map(i32::to_le_bytes)
            .collect();
        grid.resize(20 + 2 * 80 * 80, 0);
        grid
    });
    for ((cut, _), [foot, head]) in cellars().into_iter().zip([[WAY_IN[0], WAY_IN[1]], TO_LAWN]) {
        assert_eq!(cut, wound(Model::band(foot, head, 1.8)));
    }
}
