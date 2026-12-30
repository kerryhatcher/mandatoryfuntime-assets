//! The paving at the door, hedges, urns, the wooden cross, the board, the covered way to the house beside it, two machines,
//! and the paved yard behind.

use glam::IVec2;

use super::*;
use crate::city::world::{
    house::urn,
    lot::{Edge, Lot},
};

/// The step before the door.
const STEP: [f32; 4] = [MIDDLE - 1.25, V0 - 0.55, MIDDLE + 1.25, V0 + 0.02];
/// Clipped hedges: the ends of their middles, their width and height.
const HEDGES: [([[f32; 2]; 2], f32, f32); 4] = [
    ([[-9.1, -6.55], [-7.5, -6.55]], 0.9, 0.85),
    ([[-5.2, -6.55], [-3.8, -6.55]], 0.9, 0.85),
    ([[1.6, -6.0], [3.4, -6.0]], 1.0, 1.0),
    ([[6.3, -6.0], [7.6, -6.0]], 1.0, 0.95),
];
/// The bush with yellow leaves under the board.
const YELLOW: [[f32; 2]; 3] = [[4.6, -7.35], [5.25, -7.45], [5.9, -7.35]];
const URNS: [[f32; 2]; 4] = [[-2.95, -4.5], [-2.0, -4.35], [0.4, -4.35], [1.35, -4.5]];
const CROSS: [f32; 2] = [-6.95, -6.35];
const BOARD: [f32; 2] = [5.25, -6.95];
/// The roof of the covered way, from the house to the church, and its height.
const COVER: [f32; 4] = [-12.6, 8.8, U0 - 0.02, 10.9];
const COVER_TOP: f32 = 30.0;
const COVER_POSTS: [[f32; 2]; 4] = [[-12.4, 8.9], [-12.4, 10.8], [-9.6, 8.9], [-9.6, 10.8]];
/// The machines between the church and the house.
const MACHINES: [Vec2; 2] = [Vec2::new(-687.0, 396.3), Vec2::new(-686.1, 398.0)];

static LOT: Lot = Lot {
    ground: &[
        (
            Mat::Asphalt,
            &[
                [-703.6, 371.4],
                [-693.4, 366.0],
                [-692.6, 361.6],
                [-686.6, 360.6],
                [-684.6, 363.4],
                [-680.4, 372.0],
                [-681.0, 375.0],
                [-693.2, 381.4],
                [-681.2, 403.2],
                [-683.7, 406.0],
                [-697.9, 384.2],
                [-701.0, 379.0],
            ],
            true,
        ),
        (
            Mat::Concrete,
            &[[-680.2, 405.8], [-677.2, 400.4], [-672.2, 397.6], [-669.6, 402.6]],
            true,
        ),
    ],
    lines: &[],
    edges: &[
        Edge {
            mat: Mat::Concrete,
            line: &[[-703.8, 371.2], [-693.6, 365.8], [-692.8, 361.4]],
            thick: 0.25,
            high: 0.3,
        },
        Edge {
            mat: Mat::Concrete,
            line: &[[-687.0, 360.2], [-680.0, 372.6]],
            thick: 0.2,
            high: 0.2,
        },
    ],
    hedges: &[],
    shrubs: &[],
};

pub fn build(m: &mut Model) {
    m.floor(SITE.plan(STEP), FLOOR, 0.6, Mat::Concrete, Mat::Concrete);
    for at in COVER_POSTS {
        let p = SITE.at(at[0], at[1]);
        m.solid(
            Mat::Trim,
            outdoors::post_plan(p, 0.05),
            map::ground(p) - 0.3,
            COVER_TOP - 0.12,
        );
    }
}

pub fn draw(s: &mut Scene) {
    LOT.draw(s);
    let ground = |[u, v]: [f32; 2]| map::ground(SITE.at(u, v));
    for ([a, b], wide, tall) in HEDGES {
        let y = ground([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
        // Rounded a little at its top.
        for (less, y) in [(0.0, [y - 0.3, y + tall - 0.12]), (0.09, [y + tall - 0.12, y + tall])] {
            SITE.cuboid(
                s,
                M(Mat::DarkLeaf),
                [a[0] + less, b[0] - less],
                y,
                [a[1] - wide / 2.0 + less, a[1] + wide / 2.0 - less],
            );
        }
    }
    for [u, v] in YELLOW {
        outdoors::shrub(s, SITE.at(u, v), 0.5, Mat::FreshLeaf);
    }
    for (i, [u, v]) in URNS.into_iter().enumerate() {
        let y = ground([u, v]);
        urn(
            s,
            C(if i % 3 == 0 { 0x9a5a40 } else { 0x7a6b5c }),
            SITE.p3(u, y, v),
            0.55,
        );
        let p = SITE.at(u, v);
        lathe(
            s,
            M(Mat::FreshLeaf),
            [p.x, p.y],
            &[(y + 0.5, 0.16), (y + 0.65, 0.2), (y + 0.78, 0.06)],
            8,
            0.0,
        );
    }
    // The tall cross of rough old boards.
    let (y, f) = (ground(CROSS), SITE.facing(CROSS[1]));
    let old = C(0x8b8175);
    slab(
        s,
        old,
        f,
        [CROSS[0] - 0.08, CROSS[0] + 0.08],
        [y - 0.3, y + 3.0],
        [-0.04, 0.04],
    );
    slab(
        s,
        old,
        f,
        [CROSS[0] - 0.75, CROSS[0] + 0.75],
        [y + 2.0, y + 2.15],
        [0.04, 0.08],
    );
    board(s, ground(BOARD));
    // The covered way of white metal, open below.
    let metal = C(0xd9dcda);
    let [u0, v0, u1, v1] = COVER;
    SITE.cuboid(s, metal, [u0, u1], [COVER_TOP - 0.06, COVER_TOP], [v0, v1]);
    for i in 0..8 {
        let v = v0 + 0.12 + i as f32 * (v1 - v0 - 0.24) / 7.0;
        SITE.cuboid(s, metal, [u0, u1], [COVER_TOP, COVER_TOP + 0.035], [v - 0.02, v + 0.02]);
    }
    for v in [v0 + 0.1, v1 - 0.1] {
        SITE.cuboid(
            s,
            metal,
            [u0, u1],
            [COVER_TOP - 0.18, COVER_TOP - 0.06],
            [v - 0.04, v + 0.04],
        );
    }
    for p in MACHINES {
        yard::cooler(s, p, map::ground(p), -SITE.0.u);
    }
}

fn board(s: &mut Scene, ground: f32) {
    let [u, v] = BOARD;
    let black = C(0x191a1c);
    let f = SITE.facing(v);
    for side in [-0.93, 0.93] {
        SITE.cuboid(
            s,
            black,
            [u + side - 0.045, u + side + 0.045],
            [ground - 0.3, ground + 2.0],
            [v - 0.045, v + 0.045],
        );
    }
    slab(
        s,
        black,
        f,
        [u - 0.9, u + 0.9],
        [ground + 0.65, ground + 1.8],
        [-0.03, 0.03],
    );
    // A head in a flat arch.
    let mut top = arch(u, 0.9, ground + 1.8, 0.14, 8);
    top.extend([[u + 0.9, ground + 1.8], [u - 0.9, ground + 1.8]]);
    prism(s, black, f, &top, [-0.03, 0.03]);
    let mut line =
        |word: &str, y: f32, pixel: f32| s.letters(Mat::Trim, word, f.p(u, ground + y, 0.034), f.right, f.out, pixel);
    line("HOLSEY TEMPLE", 1.76, 0.0125);
    line("C.M.E. CHURCH", 1.63, 0.0125);
    line("SUNDAY SCHOOL", 1.12, 0.009);
    line("MORNING WORSHIP", 1.0, 0.009);
    line("BIBLE STUDY", 0.88, 0.009);
    slab(
        s,
        WHITE,
        f,
        [u - 0.018, u + 0.018],
        [ground + 1.22, ground + 1.54],
        [0.03, 0.038],
    );
    slab(
        s,
        WHITE,
        f,
        [u - 0.1, u + 0.1],
        [ground + 1.41, ground + 1.445],
        [0.03, 0.038],
    );
}

pub fn lay(s: &mut Scene, tile: IVec2) {
    LOT.lay(s, tile);
}
