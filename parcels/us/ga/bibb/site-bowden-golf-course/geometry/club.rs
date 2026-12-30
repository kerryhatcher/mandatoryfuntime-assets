//! The clubhouse from outside: two halves under low roofs, each with a raised part in its middle, and the entrance between them.

use super::*;

/// The walls of the half by the greens, of the half by the cart shed, and of the entrance between them: `[u0, v0, u1, v1]`.
pub const EAST: [f32; 4] = [0.6, 0.6, 13.4, 17.5];
pub const WEST: [f32; 4] = [16.6, 4.95, 31.4, 17.65];
pub const LINK: [f32; 4] = [13.4, 6.5, 16.6, 15.5];
/// The edges of the roofs.
const EAST_ROOF: [f32; 4] = [0.0, 0.0, 14.0, 18.1];
const WEST_ROOF: [f32; 4] = [16.0, 4.35, 32.0, 18.25];
/// The raised parts, and how high their roofs are.
pub const EAST_BOX: [f32; 4] = [7.0, 6.1, 12.4, 15.4];
pub const WEST_BOX: [f32; 4] = [18.5, 7.8, 24.7, 14.3];
const EAST_HIGH: f32 = 44.4;
const WEST_HIGH: f32 = 44.75;
/// Where the ridges are.
pub const EAST_RIDGE: f32 = 7.0;
pub const WEST_RIDGE: f32 = 11.3;
/// How thick a roof is, from its top to the ceiling.
const DEEP: f32 = 0.22;
/// The flat roof over the entrance: its underside and its top.
const FLAT: [f32; 2] = [41.86, 42.0];

/// How high the top of a roof is.
fn east(u: f32) -> f32 {
    43.75 - (u - EAST_RIDGE).abs() * 1.5 / 7.0
}
fn west(v: f32) -> f32 {
    44.1 - (v - WEST_RIDGE).abs() * 1.3 / 6.95
}
/// The ceilings under them, and where a wall below ends.
pub fn east_ceiling(u: f32) -> f32 {
    east(u) - DEEP
}
pub fn west_ceiling(v: f32) -> f32 {
    west(v) - DEEP
}
pub fn east_top([u, _]: [f32; 2]) -> f32 {
    east_ceiling(u) + 0.02
}
pub fn west_top([_, v]: [f32; 2]) -> f32 {
    west_ceiling(v) + 0.02
}
fn link_top(_: [f32; 2]) -> f32 {
    FLAT[0] + 0.02
}

/// The high windows with their white louvres.
const HIGH: [f32; 2] = [1.35, 2.2];
const WINDOW: [f32; 2] = [0.95, 2.15];

pub fn runs() -> Vec<Run> {
    let [e, w, l] = [EAST, WEST, LINK];
    let glass = Leaf {
        id: "bowden_front_left",
        label: "Bowden Golf Course",
        mat: Mat::Trim,
        panes: 1,
        back: false,
        left: true,
        open: false,
    };
    let walls = vec![
        Wall2::outer([e[0], e[1]], [e[2], e[1]], east_top, Some(EAST_RIDGE), BRICK)
            .hole(2.4, 1.5, HIGH, Fill::Blinds(2))
            .hole(7.0, 1.5, HIGH, Fill::Blinds(2))
            .hole(11.6, 1.5, HIGH, Fill::Blinds(2)),
        Wall2::outer([e[2], e[1]], [e[2], e[3]], east_top, None, BRICK)
            .hole(3.2, 1.8, WINDOW, Fill::Glass(2))
            .open(10.5, 2.6),
        Wall2::outer([e[2], e[3]], [e[0], e[3]], east_top, Some(EAST_RIDGE), BLOCKS)
            .hole(3.0, 1.6, HIGH, Fill::Blinds(2))
            .door(11.6, "bowden_store_back", "Storage", Mat::PaintGrey),
        Wall2::outer([e[0], e[3]], [e[0], e[1]], east_top, None, BRICK)
            .hole(14.0, 1.8, WINDOW, Fill::Blinds(2))
            .hole(8.2, 1.8, WINDOW, Fill::Blinds(2))
            .door(5.1, "bowden_shop", "Golf shop", Mat::Trim)
            .hole(2.6, 1.8, WINDOW, Fill::Glass(2)),
        Wall2::outer([l[0], l[1]], [l[2], l[1]], link_top, None, BRICK).hole(
            15.0,
            1.9,
            [0.0, 2.08],
            Fill::Pair(glass, "bowden_front_right"),
        ),
        Wall2::outer([l[2], l[3]], [l[0], l[3]], link_top, None, BRICK).door(
            15.0,
            "bowden_back",
            "Bowden Golf Course",
            Mat::Trim,
        ),
        Wall2::outer([w[0], w[1]], [w[2], w[1]], west_top, None, BLOCKS)
            .hole(19.2, 1.8, WINDOW, Fill::Blinds(2))
            .hole(23.6, 1.8, WINDOW, Fill::Blinds(2))
            .hole(28.8, 0.9, HIGH, Fill::Shut(1)),
        Wall2::outer([w[2], w[1]], [w[2], w[3]], west_top, Some(WEST_RIDGE), BLOCKS)
            .door(9.2, "bowden_corridor_back", "Clubhouse", Mat::PaintGrey)
            .hole(15.6, 1.0, HIGH, Fill::Shut(1)),
        Wall2::outer([w[2], w[3]], [w[0], w[3]], west_top, None, BLOCKS)
            .door(27.3, "bowden_kitchen", "Kitchen", Mat::PaintGrey)
            .hole(18.0, 1.4, WINDOW, Fill::Blinds(2)),
        Wall2::outer([w[0], w[3]], [w[0], w[1]], west_top, Some(WEST_RIDGE), BLOCKS).open(10.5, 2.6),
    ];
    walls.into_iter().map(Wall2::run).collect()
}

/// The masses as they look from afar.
pub fn masses() -> Vec<(Vec<[f32; 2]>, f32, f32)> {
    [
        (EAST, 43.2),
        (WEST, 43.6),
        (LINK, 42.0),
        (EAST_BOX, EAST_HIGH),
        (WEST_BOX, WEST_HIGH),
    ]
    .map(|(r, top)| (CLUB.plan(r), 38.7, top))
    .to_vec()
}

pub fn build(m: &mut Model) {
    for r in [EAST, WEST, LINK] {
        let [u0, v0, u1, v1] = r;
        m.floor(
            CLUB.plan([u0 + 0.02, v0 + 0.02, u1 - 0.02, v1 - 0.02]),
            FLOOR,
            0.5,
            Mat::Concrete,
            Mat::Concrete,
        );
    }
    // Steps before the doors, where the ground is lower.
    for (r, y) in [
        ([13.4, 5.0, 16.6, 6.48], FLOOR - 0.02),
        ([13.7, 15.52, 16.3, 17.0], FLOOR - 0.02),
        ([-0.75, 4.4, 0.9, 5.8], FLOOR - 0.02),
        ([31.1, 8.5, 32.6, 9.9], FLOOR - 0.02),
        ([26.6, 17.35, 28.0, 18.9], FLOOR - 0.02),
        ([10.9, 17.2, 12.3, 18.7], FLOOR - 0.02),
    ] {
        m.floor(CLUB.plan(r), y, 0.75, Mat::Concrete, Mat::Concrete);
    }
    // The posts under the canopy.
    for p in [[13.75, 5.15], [16.25, 5.15]] {
        let (plan, low, high) = CLUB.post(p, 0.06, [FLOOR - 0.05, FLAT[0]]);
        m.solid(Mat::Trim, plan, low, high);
    }
    // The machines for the air behind the clubhouse.
    for u in [29.2, 30.5] {
        let (y, plan) = (
            map::ground(CLUB.at(u, 18.75)),
            CLUB.plan([u - 0.42, 18.4, u + 0.42, 19.15]),
        );
        m.solid(
            Mat::Concrete,
            CLUB.plan([u - 0.5, 18.32, u + 0.5, 19.23]),
            y - 0.2,
            y + 0.08,
        );
        m.solid(Mat::PaintGrey, plan, y + 0.08, y + 0.95);
    }
}

/// A piece of the eastern roof or ceiling between two places across it and two along it.
fn sloped(s: &mut Scene, ink: Ink, [u0, u1]: [f32; 2], [v0, v1]: [f32; 2], height: impl Fn(f32, f32) -> f32, up: bool) {
    let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(|[u, v]| CLUB.p3(u, height(u, v), v));
    sheet3(s, ink, &corners, corners[0] + Vec3::Y * if up { 1e4 } else { -1e4 });
}

/// A roof with a hole where its raised part is, seen from above and from below.
fn roof(
    s: &mut Scene,
    r: [f32; 4],
    ridge: f32,
    along_v: bool,
    hole: [f32; 4],
    height: impl Fn(f32, f32) -> f32 + Copy,
    [top, under]: [Ink; 2],
) {
    let [u0, v0, u1, v1] = r;
    let [a0, b0, a1, b1] = hole;
    let cut = |list: [f32; 4], ridge: Option<f32>| {
        let mut l: Vec<f32> = list.into_iter().chain(ridge).collect();
        l.sort_by(f32::total_cmp);
        l.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        l
    };
    let us = cut([u0, a0, a1, u1], along_v.then_some(ridge));
    let vs = cut([v0, b0, b1, v1], (!along_v).then_some(ridge));
    for u in us.windows(2) {
        for v in vs.windows(2) {
            let m = [(u[0] + u[1]) / 2.0, (v[0] + v[1]) / 2.0];
            if m[0] > a0 && m[0] < a1 && m[1] > b0 && m[1] < b1 {
                continue;
            }
            sloped(s, top, [u[0], u[1]], [v[0], v[1]], height, true);
            sloped(s, under, [u[0], u[1]], [v[0], v[1]], |u, v| height(u, v) - DEEP, false);
        }
    }
}

/// The raised part of a roof: walls with glass in the two long sides, and its own flat roof.
fn raised(
    s: &mut Scene,
    [u0, v0, u1, v1]: [f32; 4],
    high: f32,
    height: impl Fn(f32, f32) -> f32,
    long_v: bool,
    walls: [Ink; 2],
    ceiling: Ink,
) {
    let corners = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    for i in 0..4 {
        let (a, b) = (corners[i], corners[(i + 1) % 4]);
        let (f, half) = CLUB.between(a, b);
        let mut low: Vec<f32> = [a, b].iter().map(|p| height(p[0], p[1])).collect();
        // A ridge under it stands higher than both ends.
        let middle = height((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
        low.push(middle);
        let foot = low.iter().copied().fold(f32::MAX, f32::min);
        slab(
            s,
            walls[0],
            f,
            [-half, half],
            [foot - DEEP, high - 0.18],
            [-0.12, -0.06],
        );
        slab(
            s,
            walls[1],
            f,
            [0.12 - half, half - 0.12],
            [foot - DEEP + 0.004, high - 0.18],
            [-0.125, -0.121],
        );
        let glazed = ((a[0] - b[0]).abs() < 0.01) == long_v;
        let sill = low.iter().copied().fold(f32::MIN, f32::max) + 0.08;
        if glazed && high - 0.24 - sill > 0.14 {
            let n = (half * 2.0 / 1.5).round();
            for k in 0..n as usize {
                let u = -half + 0.12 + (half * 2.0 - 0.24) * (k as f32 + 0.5) / n;
                let w = half / n - 0.09;
                slab(
                    s,
                    M(Mat::Glass),
                    f,
                    [u - w, u + w],
                    [sill, high - 0.24],
                    [-0.06, -0.045],
                );
                slab(
                    s,
                    M(Mat::Glass),
                    f,
                    [u - w, u + w],
                    [sill, high - 0.24],
                    [-0.14, -0.125],
                );
            }
        }
    }
    let o = 0.32;
    CLUB.cuboid(
        s,
        C(0x5c4a3c),
        [u0 - o, u1 + o],
        [high - 0.18, high - 0.02],
        [v0 - o, v1 + o],
    );
    CLUB.level(
        s,
        FELT,
        &[[u0 - o, v0 - o], [u1 + o, v0 - o], [u1 + o, v1 + o], [u0 - o, v1 + o]],
        high,
        true,
    );
    CLUB.level(
        s,
        ceiling,
        &[
            [u0 + 0.12, v0 + 0.12],
            [u1 - 0.12, v0 + 0.12],
            [u1 - 0.12, v1 - 0.12],
            [u0 + 0.12, v1 - 0.12],
        ],
        high - 0.2,
        false,
    );
}

/// A board along the edge of a roof, from corner to corner.
fn edge(s: &mut Scene, ink: Ink, a: [f32; 3], b: [f32; 3]) {
    let [p, q] = [a, b].map(|[u, y, v]| CLUB.p3(u, y - DEEP / 2.0 + 0.01, v));
    beam(s, ink, p, q, [0.05, DEEP + 0.05]);
}

pub fn draw(s: &mut Scene) {
    let brown = C(0x4b3a30);
    roof(
        s,
        EAST_ROOF,
        EAST_RIDGE,
        true,
        EAST_BOX,
        |u, _| east(u),
        [FELT, C(0xb99a6a)],
    );
    roof(
        s,
        WEST_ROOF,
        WEST_RIDGE,
        false,
        WEST_BOX,
        |_, v| west(v),
        [C(0x6e6a65), C(0xcfc3a2)],
    );
    raised(
        s,
        EAST_BOX,
        EAST_HIGH,
        |u, _| east(u),
        true,
        [CREAM, C(0xb99a6a)],
        C(0xb99a6a),
    );
    raised(
        s,
        WEST_BOX,
        WEST_HIGH,
        |_, v| west(v),
        false,
        [CREAM, BLOCKS],
        C(0xcfc3a2),
    );
    let [u0, v0, u1, v1] = EAST_ROOF;
    for v in [v0, v1] {
        edge(s, WHITE, [u0, east(u0), v], [EAST_RIDGE, east(EAST_RIDGE), v]);
        edge(s, WHITE, [EAST_RIDGE, east(EAST_RIDGE), v], [u1, east(u1), v]);
    }
    for u in [u0, u1] {
        edge(s, WHITE, [u, east(u), v0], [u, east(u), v1]);
    }
    let [u0, v0, u1, v1] = WEST_ROOF;
    for u in [u0, u1] {
        edge(s, brown, [u, west(v0), v0], [u, west(WEST_RIDGE), WEST_RIDGE]);
        edge(s, brown, [u, west(WEST_RIDGE), WEST_RIDGE], [u, west(v1), v1]);
    }
    for v in [v0, v1] {
        edge(s, brown, [u0, west(v), v], [u1, west(v), v]);
    }
    // The flat roof over the entrance, which comes out over the steps.
    CLUB.cuboid(s, WHITE, [13.42, 16.58], [FLAT[0], FLAT[1] - 0.01], [4.95, 16.6]);
    CLUB.level(
        s,
        FELT,
        &[[13.45, 5.0], [16.55, 5.0], [16.55, 16.55], [13.45, 16.55]],
        FLAT[1],
        true,
    );

    // The flat pilasters of the walls, between the windows.
    let front = CLUB.facing(EAST[1]);
    for u in [0.7, 4.05, 5.4, 8.6, 10.0, 13.3] {
        slab(
            s,
            WHITE,
            front,
            [u - 0.12, u + 0.12],
            [38.7, east_ceiling(u) - 0.06],
            [-0.02, 0.09],
        );
    }
    let back = CLUB.behind(EAST[3]);
    for u in [0.7, 4.8, 8.6, 13.3] {
        slab(
            s,
            WHITE,
            back,
            [-u - 0.12, -u + 0.12],
            [38.7, east_ceiling(u) - 0.06],
            [-0.02, 0.09],
        );
    }
    let side = CLUB.left(EAST[0]);
    for v in [0.7, 3.85, 6.6, 10.6, 16.2] {
        slab(
            s,
            WHITE,
            side,
            [-v - 0.12, -v + 0.12],
            [38.7, east_ceiling(EAST[0]) - 0.04],
            [-0.02, 0.09],
        );
    }
    for u in [16.75, 21.4, 26.4, 31.25] {
        slab(
            s,
            CREAM,
            CLUB.facing(WEST[1]),
            [u - 0.14, u + 0.14],
            [38.7, west_ceiling(WEST[1]) - 0.04],
            [-0.02, 0.07],
        );
        slab(
            s,
            CREAM,
            CLUB.behind(WEST[3]),
            [-u - 0.14, -u + 0.14],
            [38.7, west_ceiling(WEST[3]) - 0.04],
            [-0.02, 0.07],
        );
    }
    // Pipes, a fan and boxes on the roofs, as on the aerial photo.
    for ([u, v], r, tall, ink) in [
        ([29.4, 9.6], 0.32, 0.55, C(0xb9bcbd)),
        ([29.8, 14.0], 0.22, 0.5, C(0xb4aca0)),
        ([28.4, 13.9], 0.3, 0.35, C(0x9da7ad)),
        ([5.0, 15.6], 0.17, 0.5, C(0xc3b7a4)),
        ([26.0, 9.0], 0.06, 0.4, C(0x4a4a4a)),
    ] {
        let p = CLUB.at(u, v);
        let y = if u < 14.0 { east(u) } else { west(v) };
        lathe(
            s,
            ink,
            [p.x, p.y],
            &[
                (y - 0.1, r * 0.7),
                (y + tall * 0.6, r * 0.7),
                (y + tall * 0.6, r),
                (y + tall, r * 0.8),
                (y + tall, 0.0),
            ],
            10,
            0.0,
        );
    }
    // The pipes that bring the rain down, and the grilles of the machines.
    for (u, v, y) in [(-0.02, 0.5, 42.1), (0.36, 17.48, 42.1)] {
        CLUB.cuboid(s, WHITE, [u + 0.5, u + 0.59], [38.8, y], [v + 0.02, v + 0.1]);
    }
    for u in [29.2, 30.5] {
        let y = map::ground(CLUB.at(u, 18.75));
        let f = CLUB.behind(19.15);
        for i in 0..6 {
            slab(
                s,
                C(0x5c6062),
                f,
                [-u - 0.36, -u + 0.36],
                [y + 0.2 + 0.12 * i as f32, y + 0.25 + 0.12 * i as f32],
                [-0.01, 0.014],
            );
        }
    }
    // A lamp over each door.
    for (f, u) in [
        (CLUB.left(EAST[0]), -5.1),
        (CLUB.behind(EAST[3]), -11.6),
        (CLUB.behind(WEST[3]), -27.3),
        (CLUB.right(WEST[2]), 9.2),
    ] {
        slab(
            s,
            DARK,
            f,
            [u - 0.12, u + 0.12],
            [FLOOR + 2.2, FLOOR + 2.34],
            [0.0, 0.14],
        );
        slab(
            s,
            M(Mat::SignGlow),
            f,
            [u - 0.09, u + 0.09],
            [FLOOR + 2.18, FLOOR + 2.2],
            [0.03, 0.12],
        );
    }
}
