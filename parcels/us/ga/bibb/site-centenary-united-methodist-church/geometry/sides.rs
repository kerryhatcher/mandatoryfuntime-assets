//! The body of the church, its roof, and its sides. No photo shows the sides: their windows are made up to go with
//! the front.

use super::{
    front::{entablature, window},
    *,
};

/// Where the windows of the long sides are.
pub const BAYS: [f32; 5] = [-977.4, -972.6, -967.8, -963.0, -958.2];

pub fn draw(s: &mut Scene) {
    // `inside` has the brick walls themselves, and the deck over them.
    let [x0, z0, x1, z1] = BODY;
    // The low walls round the roof, with their coping. They stop where the eight-sided end begins.
    let line = [
        [x0, z0],
        [x1, z0],
        [BACK[3][0], BACK[3][1]],
        [BACK[2][0], BACK[2][1]],
        [x1, z1],
        [x0, z1],
    ];
    for pair in line.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        let along = (b - a).normalize();
        let inside = along.perp();
        let top = if a.x < -960.0 || b.x < -960.0 {
            PARAPET
        } else {
            DECK + 0.4
        };
        let mid = (a + b) / 2.0 + inside * 0.18;
        let level = Vec3::new(along.x, 0.0, along.y);
        s.mat(Mat::RedBrick).block(
            Vec3::new(mid.x, (DECK + top - 0.1) / 2.0, mid.y),
            level,
            Vec3::new(a.distance(b), top - 0.1 - DECK, 0.35),
        );
        block(
            s,
            WHITE,
            Vec3::new(mid.x, top - 0.05, mid.y),
            level,
            Vec3::new(a.distance(b) + 0.1, 0.1, 0.47),
        );
    }
    // The low wall under the eaves, and the slates with their red caps.
    let edge: Vec<[f32; 2]> = EDGE.iter().rev().map(|&[x, z]| [x, z]).collect();
    s.mat(Mat::RedBrick)
        .walls(&crate::city::world::kit::wound(edge), DECK, EAVES);
    for sheet in sheets() {
        sheet3(s, M(Mat::Shingle), &sheet, Vec3::new(-966.0, 200.0, MIDDLE));
    }
    let [front, back] = RIDGE_ENDS.map(|x| Vec3::new(x, RIDGE, MIDDLE));
    let low = |i: usize| Vec3::new(EDGE[i][0], EAVES, EDGE[i][1]);
    let hips = [(front, back), (low(0), front), (low(7), front)]
        .into_iter()
        .chain((2..6).map(|i| (low(i), back)));
    for (a, b) in hips {
        let along = (b - a).normalize();
        let side = along.cross(Vec3::Y).normalize();
        ink(s, RED_TILE, |batch| {
            batch.tilted_block(
                (a + b) / 2.0 + Vec3::Y * 0.03,
                along,
                side.cross(along).normalize(),
                Vec3::new(a.distance(b), 0.12, 0.26),
            )
        });
    }
    for (z, out) in [(z0, Vec3::NEG_Z), (z1, Vec3::Z)] {
        let f = Face::new(Vec3::new(0.0, 0.0, z), out);
        let sign = f.right.x;
        let span = |a: f32, b: f32| {
            if sign > 0.0 {
                [a * sign, b * sign]
            } else {
                [b * sign, a * sign]
            }
        };
        entablature(s, f, span(PORCHES[0][0], -961.4));
        slab(s, STONE, f, span(x0, x1), [28.4, 28.65], [0.0, 0.1]);
        for x in BAYS {
            let u = x * sign;
            window(s, f, u, [29.4, 31.3], 1.5);
            // The great windows upstairs have round heads and coloured glass.
            let (r, low, spring) = (0.95, 32.0, 33.7);
            let mut opening = circle(u, spring, r, 0.0, std::f32::consts::PI, 14);
            opening.extend([[u - r, low], [u + r, low]]);
            poly(s, C(0x5b6b86), f, &opening, 0.04);
            for (k, glass) in [0x8a6a3a, 0x6d4a55, 0x4f7560].into_iter().enumerate() {
                let v = low + 0.3 + k as f32 * 0.6;
                panel(s, C(glass), f, [u - r + 0.2, u + r - 0.2], [v, v + 0.4], 0.05);
            }
            band(
                s,
                WHITE,
                f,
                &circle(u, spring, r - 0.08, 0.0, std::f32::consts::PI, 14),
                &circle(u, spring, r + 0.1, 0.0, std::f32::consts::PI, 14),
                [0.0, 0.1],
            );
            for v in [-r, 0.0, r] {
                let top = if v == 0.0 { spring + r } else { spring };
                slab(s, WHITE, f, [u + v - 0.05, u + v + 0.05], [low, top], [0.04, 0.09]);
            }
            slab(
                s,
                STONE,
                f,
                [u - r - 0.15, u + r + 0.15],
                [low - 0.16, low],
                [0.0, 0.16],
            );
        }
    }
    // The back, with a plain door to the alley.
    for i in [0, 1, 2] {
        let (a, b) = [([x1, z1], BACK[2]), (BACK[2], BACK[3]), (BACK[3], [x1, z0])][i];
        let (a, b) = (Vec2::from(a), Vec2::from(b));
        let mid = (a + b) / 2.0;
        let out = mid - Vec2::new(-960.0, MIDDLE);
        let across = (b - a).normalize();
        let mut n = across.perp();
        if n.dot(out) < 0.0 {
            n = -n;
        }
        let f = Face::new(Vec3::new(mid.x, 0.0, mid.y), Vec3::new(n.x, 0.0, n.y));
        for u in if i == 1 {
            &[-3.0, 0.0, 3.0][..]
        } else {
            &[-1.6, 1.6][..]
        } {
            window(s, f, *u, [32.0, 34.4], 1.1);
            if i != 1 || *u != 0.0 {
                window(s, f, *u, [28.0, 30.0], 1.1);
            }
        }
        if i == 1 {
            slab(s, WHITE, f, [-0.65, 0.65], [24.5, 27.5], [0.0, 0.06]);
            slab(s, C(0x57301f), f, [-0.5, 0.5], [24.5, 27.35], [0.06, 0.09]);
        }
    }
    for i in 0..15 {
        shrub(s, Vec2::new(-984.6 + i as f32 * 1.55, 1569.0), 0.55, Mat::DarkLeaf);
    }
}
