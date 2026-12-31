//! What stands round the buildings: the tower crane, the fence with its signs, stacks and earth, and the skips beside the deck.

use super::*;

/// The mast stands in the corner of the large courtyard. The tip of the arm, seen from above, and the end of the short arm with the weights.
pub const MAST: Vec2 = vec2(-257.0, 471.0);
const TIP: Vec2 = vec2(-251.6, 397.2);
const BACK: Vec2 = vec2(-258.3, 489.0);
/// The underside of the arm, 40 m above the ground, and the point of the mast above it.
const ARM: f32 = 51.5;
const PEAK: f32 = 58.0;
/// Half the mast's width, and how high each of its pieces is.
const HALF: f32 = 0.9;
const PIECE: f32 = 3.0;
const RED: Mat = Mat::RedCloth;

/// Skips and a toilet on the parking lot beside the deck, and a skip on the lane: the middle, the size and the color.
const BESIDE: [(Vec2, Vec3, u32); 5] = [
    (vec2(-211.2, 477.0), vec3(1.7, 1.35, 1.9), 0x2f6b3c),
    (vec2(-211.2, 479.6), vec3(1.7, 1.35, 1.9), 0x2f6b3c),
    (vec2(-211.2, 482.2), vec3(1.7, 1.35, 1.9), 0x347a40),
    (vec2(-211.3, 484.4), vec3(1.15, 2.3, 1.15), 0x2b5c9a),
    (vec2(-227.0, 423.3), vec3(1.7, 1.0, 0.95), 0x2460a8),
];

fn on(at: Vec2, size: Vec3) -> [f32; 4] {
    [
        at.x - size.x / 2.0,
        at.y - size.z / 2.0,
        at.x + size.x / 2.0,
        at.y + size.z / 2.0,
    ]
}

pub fn draw(s: &mut Scene) {
    crane(s);
    fence(s);
    stacks(s);
    for &(at, size, color) in &BESIDE {
        let ground = map::ground(at);
        let [x0, z0, x1, z1] = on(at, size);
        crate::city::world::parcels::st_joseph_church::shapes::cube(
            s,
            C(color),
            [x0, x1],
            [ground, ground + size.y],
            [z0, z1],
        );
        crate::city::world::parcels::st_joseph_church::shapes::cube(
            s,
            DARK,
            [x0 - 0.03, x1 + 0.03],
            [ground + size.y, ground + size.y + 0.06],
            [z0 - 0.03, z1 + 0.03],
        );
    }
}

/// The two ends of the arms and the way they point, at the height of the arm.
fn arms() -> [(Vec3, f32); 2] {
    [TIP, BACK].map(|end| (up((end - MAST).normalize(), 0.0), MAST.distance(end)))
}

fn crane(s: &mut Scene) {
    let foot = map::ground(MAST);
    let base = [MAST.x - 2.4, MAST.y - 2.4, MAST.x + 2.4, MAST.y + 2.4];
    s.fill(Mat::Concrete, base, foot - 1.0, foot + 0.6);
    let corners = [
        vec2(-HALF, -HALF),
        vec2(HALF, -HALF),
        vec2(HALF, HALF),
        vec2(-HALF, HALF),
    ]
    .map(|c| MAST + c);
    let pieces = ((ARM - foot) / PIECE).ceil() as usize;
    let height = (ARM - foot) / pieces as f32;
    for c in corners {
        beam(s, RED, up(c, foot), up(c, ARM), 0.16);
    }
    for k in 0..pieces {
        let (low, high) = (foot + k as f32 * height, foot + (k + 1) as f32 * height);
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let (a, b) = if k % 2 == 0 { (a, b) } else { (b, a) };
            beam(s, RED, up(a, low), up(b, high), 0.07);
            beam(s, RED, up(a, high), up(b, high), 0.07);
        }
    }
    // The turntable, the cab beside it, and the point that holds the arms.
    let [(ahead, reach), (behind, back)] = arms();
    let side = Vec3::Y.cross(ahead);
    let top = up(MAST, ARM);
    s.mat(Mat::Charcoal)
        .block(top + Vec3::Y * 0.3, ahead, vec3(2.4, 0.6, 2.4));
    s.mat(Mat::Trim)
        .block(top + side * 1.9 + Vec3::Y * 0.1, ahead, vec3(1.8, 2.0, 1.4));
    s.mat(Mat::Glass).block(
        top + side * 1.9 + ahead * 0.92 + Vec3::Y * 0.4,
        ahead,
        vec3(0.05, 1.1, 1.2),
    );
    let peak = up(MAST, PEAK);
    for i in [-0.8, 0.8] {
        beam(s, RED, top + ahead * i + side * 0.6, peak, 0.14);
        beam(s, RED, top + ahead * i - side * 0.6, peak, 0.14);
    }
    s.mat(Mat::RedLight)
        .block(peak + Vec3::Y * 0.2, Vec3::X, Vec3::splat(0.35));
    // The long arm: two beams below and one above, with rods between.
    let steps = (reach / 3.0) as usize;
    let at = |k: usize, aside: f32, y: f32| {
        top + ahead * (1.0 + (reach - 1.0) * k as f32 / steps as f32) + side * aside + Vec3::Y * y
    };
    for aside in [-0.6, 0.6] {
        beam(s, RED, at(0, aside, 0.6), at(steps, aside, 0.6), 0.14);
    }
    beam(s, RED, at(0, 0.0, 1.9), at(steps, 0.0, 1.9), 0.14);
    for k in 0..steps {
        for aside in [-0.6, 0.6] {
            beam(s, RED, at(k, aside, 0.6), at(k + 1, 0.0, 1.9), 0.06);
            beam(s, RED, at(k + 1, aside, 0.6), at(k + 1, 0.0, 1.9), 0.06);
        }
        beam(s, RED, at(k, -0.6, 0.6), at(k + 1, 0.6, 0.6), 0.05);
    }
    // The short arm with its weights, and the bars from the point to both.
    for aside in [-0.6, 0.6] {
        beam(
            s,
            RED,
            top + side * aside + Vec3::Y * 0.6,
            top + behind * back + side * aside + Vec3::Y * 0.6,
            0.18,
        );
    }
    for k in 0..4 {
        s.mat(Mat::Concrete).block(
            top + behind * (back - 0.5 - k as f32 * 0.75) + Vec3::Y * -0.6,
            behind,
            vec3(0.65, 2.6, 1.5),
        );
    }
    for (way, far) in [(ahead, reach * 0.35), (ahead, reach * 0.72), (behind, back - 2.0)] {
        beam(
            s,
            Mat::Metal,
            peak,
            top + way * far + Vec3::Y * if way == ahead { 1.9 } else { 0.7 },
            0.07,
        );
    }
    // The hook with a pack of boards, over the wing on D.T. Walton Sr. Way.
    let hook = top + ahead * 34.0;
    s.mat(Mat::Charcoal)
        .block(hook + Vec3::Y * 0.35, ahead, vec3(1.6, 0.4, 1.3));
    let load = up(vec2(hook.x, hook.z), FLOORS[6] + 5.0);
    for aside in [-0.25, 0.25] {
        beam(
            s,
            Mat::Metal,
            hook + side * aside + Vec3::Y * 0.2,
            load + side * aside + Vec3::Y * 2.4,
            0.04,
        );
    }
    s.mat(Mat::Yellow)
        .block(load + Vec3::Y * 2.2, ahead, vec3(0.5, 0.7, 0.35));
    for end in [-1.0, 1.0] {
        beam(
            s,
            Mat::Metal,
            load + Vec3::Y * 1.9,
            load + side * end + Vec3::Y * 0.6,
            0.03,
        );
    }
    s.mat(Mat::Pine).block(load + Vec3::Y * 0.3, side, vec3(2.4, 0.6, 1.2));
}

/// Panels of wire mesh on feet, with signs. The side along the old corner building needs none.
fn fence(s: &mut Scene) {
    let line = FENCE.map(Vec2::from);
    outdoors::fence(
        s,
        &[line[7], line[8], line[0], line[1], line[2], line[3], line[4]],
        1.85,
        (0.3, 0.018),
        Mat::Steel,
    );
    // Mount the angled board on the mesh, retaining its station along the fence.
    let along = (line[8] - line[7]).normalize();
    let panel = line[7] + along * (vec2(-284.0, 460.3) - line[7]).dot(along);
    let boards = [
        (panel, WALTON, "WALTON GARDEN STEPS", "146 HOMES AND A PARKING DECK"),
        (
            vec2(-262.0, 497.2),
            Vec2::Y,
            "WALTON GARDEN STEPS",
            "146 HOMES AND A PARKING DECK",
        ),
        (vec2(-231.0, 497.2), Vec2::Y, "HARD HAT AREA", "PLEASE KEEP OUT"),
        (vec2(-213.9, 452.0), Vec2::X, "HARD HAT AREA", "PLEASE KEEP OUT"),
    ];
    for (at, out, first, second) in boards {
        let ground = map::ground(at);
        let f = face([at.x, at.y], out).moved(0.0, ground, 0.06);
        slab(s, C(0xf1efe6), f, [-1.2, 1.2], [0.75, 1.75], [0.0, 0.03]);
        slab(s, C(0xd8741f), f, [-1.2, 1.2], [1.68, 1.75], [0.03, 0.035]);
        // Leave 12 cm on either side of the 2.4 m board.
        let dot = (2.16 / (first.len() * 6 - 1) as f32).min(0.026);
        s.letters(Mat::Charcoal, first, f.p(0.0, 1.38, 0.036), f.right, f.out, dot);
        s.letters(Mat::Charcoal, second, f.p(0.0, 1.0, 0.036), f.right, f.out, 0.013);
    }
}

/// Between the fence and the walls: packs of boards, pipes, blocks and barrels, and the heap of earth in the courtyard.
fn stacks(s: &mut Scene) {
    for (k, x) in [-274.0, -267.5, -256.5, -250.5, -244.0, -238.0, -224.5]
        .into_iter()
        .enumerate()
    {
        let at = vec2(x, 496.4);
        let f = face([at.x, at.y], Vec2::Y).moved(0.0, map::ground(at), 0.0);
        let (long, high, paint) = [
            (1.8, 0.7, WOOD),
            (1.5, 0.9, PALE),
            (2.4, 0.5, C(0xd9d4c4)),
            (1.2, 1.0, C(0x8c3a26)),
        ][k % 4];
        slab(s, paint, f, [-long / 2.0, long / 2.0], [0.1, 0.1 + high], [-0.45, 0.45]);
        slab(
            s,
            DARK,
            f,
            [-long / 2.0 + 0.1, long / 2.0 - 0.1],
            [-0.1, 0.1],
            [-0.4, 0.4],
        );
    }
    for at in [
        vec2(-279.6, 496.6),
        vec2(-214.5, 496.6),
        vec2(-259.6, 424.1),
        vec2(-214.5, 430.0),
        vec2(-293.6, 475.2),
    ] {
        let ground = map::ground(at);
        for (low, high, mat) in [
            (0.0, 0.12, Mat::Rubber),
            (0.12, 0.4, Mat::Orange),
            (0.4, 0.55, Mat::Trim),
            (0.55, 0.8, Mat::Orange),
            (0.8, 1.0, Mat::Trim),
        ] {
            s.shaft(mat, at, (ground + low, ground + high), (0.27, 0.25));
        }
    }
    let heap = vec2(-267.5, 471.3);
    let ground = map::ground(heap);
    s.shaft(Mat::Dirt, heap, (ground - 1.0, ground + 1.6), (4.6, 1.3));
    s.shaft(Mat::Dirt, heap, (ground + 1.6, ground + 2.1), (1.3, 0.2));
    s.fill(
        Mat::Dirt,
        [-259.0, 460.2, -252.4, 477.3],
        ground - 3.0,
        map::ground(MAST) + 0.05,
    );
}
