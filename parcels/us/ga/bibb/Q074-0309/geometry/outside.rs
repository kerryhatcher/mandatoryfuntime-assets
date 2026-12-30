//! The boards, the porch, the roofs and the yard.

use super::*;
use crate::city::world::{
    furniture::{chair, table},
    yard,
};

const POSTS: [f32; 4] = [0.2, 2.6, 5.0, WIDE - 0.2];

pub fn build(m: &mut Model) {
    m.floor(
        SITE.plan([0.0, PORCH, WIDE, 0.0]),
        STOOP,
        1.2,
        Mat::Concrete,
        Mat::Concrete,
    );
    m.floor(
        SITE.plan([-0.05, PORCH - 0.24, WIDE + 0.05, PORCH]),
        STOOP - 0.03,
        1.2,
        Mat::RedPaver,
        Mat::RedPaver,
    );
    for u in POSTS {
        m.parts.push(crate::city::world::kit::Part {
            mat: Mat::Cream,
            plan: square(u, PORCH + 0.2, 0.09),
            low: STOOP + 0.12,
            high: 33.75,
            solid: true,
        });
    }
    // A small table and chairs under the front windows.
    let at = |u: f32, v: f32| SITE.at(u, v);
    table(
        m,
        at(1.3, -0.65),
        SITE.0.u,
        Vec2::new(0.55, 0.55),
        STOOP,
        Mat::Charcoal,
        Mat::Charcoal,
    );
    for (u, ahead) in [(0.7, SITE.0.u), (1.9, -SITE.0.u)] {
        chair(m, at(u, -0.65), ahead, STOOP, Mat::Charcoal, Mat::Charcoal);
    }
    m.light(SITE.at(DOOR - 0.75, -0.3), STOOP + 1.8, 7_000.0, 4.0);
}

fn square(u: f32, v: f32, half: f32) -> Vec<[f32; 2]> {
    SITE.plan([u - half, v - half, u + half, v + half])
}

/// A window with a pale frame, whose sashes are dark.
pub fn window(s: &mut Scene, f: Face, u: f32, half: f32, [low, high]: [f32; 2], panes: usize) {
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.13, u + half + 0.13],
        [low - 0.08, high + 0.13],
        [0.0, 0.04],
    );
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.18, u + half + 0.18],
        [high + 0.13, high + 0.19],
        [0.0, 0.07],
    );
    slab(
        s,
        TRIM,
        f,
        [u - half - 0.17, u + half + 0.17],
        [low - 0.13, low - 0.07],
        [0.0, 0.08],
    );
    slab(s, DARK, f, [u - half, u + half], [low, high], [0.0, 0.05]);
    let middle = (low + high) / 2.0;
    slab(
        s,
        GLASS,
        f,
        [u - half + 0.05, u + half - 0.05],
        [low + 0.05, middle - 0.025],
        [0.0, 0.056],
    );
    slab(
        s,
        GLASS,
        f,
        [u - half + 0.05, u + half - 0.05],
        [middle + 0.025, high - 0.05],
        [0.0, 0.056],
    );
    for i in 1..panes {
        let x = u - half + 2.0 * half * i as f32 / panes as f32;
        slab(s, DARK, f, [x - 0.012, x + 0.012], [middle, high], [0.0, 0.062]);
    }
    let y = (middle + high) / 2.0;
    slab(s, DARK, f, [u - half, u + half], [y - 0.012, y + 0.012], [0.0, 0.061]);
}

/// Boards that lie over one another, with a gap where `free` says so.
pub fn boards(
    s: &mut Scene,
    ink: Ink,
    f: Face,
    [low, high]: [f32; 2],
    ends: impl Fn(f32) -> [f32; 2],
    free: Option<([f32; 2], f32)>,
) {
    let mut y = low + 0.12;
    while y < high - 0.03 {
        let [a, b] = ends(y);
        let parts = match free {
            Some(([c, d], top)) if y < top => vec![[a, c], [d, b]],
            _ => vec![[a, b]],
        };
        for [a, b] in parts {
            if b - a > 0.05 {
                panel(s, ink, f, [a, b], [y - 0.009, y + 0.009], 0.004);
            }
        }
        y += 0.115;
    }
}

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(0.0);
    let eave = slope(0.0);
    let gap = Gap::new(DOOR, rooms::HALF, [STOOP, FLOOR + rooms::HIGH], 0.0);
    brickwork(s, BOARDS, f, [0.0, WIDE], [FOOT, eave], THICK, &[gap]);
    prism(
        s,
        BOARDS,
        f,
        &[[0.0, eave], [WIDE, eave], [MIDDLE, slope(MIDDLE)]],
        [-THICK, 0.0],
    );
    boards(
        s,
        LINE,
        f,
        [STOOP, slope(MIDDLE)],
        |y| {
            let cut = ((y - eave) / PITCH).max(0.0);
            [cut, WIDE - cut]
        },
        Some(([DOOR - 0.62, DOOR + 0.62], FLOOR + 2.75)),
    );
    for u in FRONTS {
        window(s, f, u, 0.42, [FLOOR + 0.55, FLOOR + 2.4], 3);
    }
    for x in [-0.42, 0.42] {
        window(s, f, MIDDLE + x, 0.36, [35.25, 36.5], 3);
    }
    // A small opening for air right under the ridge.
    prism(
        s,
        TRIM,
        f,
        &[
            [MIDDLE - 0.5, RIDGE - 1.02],
            [MIDDLE + 0.5, RIDGE - 1.02],
            [MIDDLE, RIDGE - 0.6],
        ],
        [0.0, 0.03],
    );
    prism(
        s,
        C(0x6e6e70),
        f,
        &[
            [MIDDLE - 0.38, RIDGE - 0.98],
            [MIDDLE + 0.38, RIDGE - 0.98],
            [MIDDLE, RIDGE - 0.67],
        ],
        [0.0, 0.036],
    );
    // The frame of the door with a light over it, and the number down its side.
    for u in [[DOOR - 0.62, DOOR - rooms::HALF], [DOOR + rooms::HALF, DOOR + 0.62]] {
        slab(s, TRIM, f, u, [STOOP, FLOOR + 2.62], [0.0, 0.04]);
    }
    slab(
        s,
        TRIM,
        f,
        [DOOR - 0.62, DOOR + 0.62],
        [FLOOR + rooms::HIGH, FLOOR + 2.72],
        [0.0, 0.045],
    );
    slab(
        s,
        GLASS,
        f,
        [DOOR - 0.42, DOOR + 0.42],
        [FLOOR + rooms::HIGH + 0.08, FLOOR + 2.58],
        [0.0, 0.052],
    );
    for (i, n) in ["1", "0", "6", "7"].into_iter().enumerate() {
        s.letters(
            Mat::Charcoal,
            n,
            f.p(DOOR - 0.75, FLOOR + 1.95 - 0.17 * i as f32, 0.012),
            f.right,
            f.out,
            0.018,
        );
    }
    slab(
        s,
        C(0x24211f),
        f,
        [DOOR - 1.35, DOOR - 1.0],
        [FLOOR + 1.3, FLOOR + 1.42],
        [0.0, 0.1],
    );
    for u in [0.06, WIDE - 0.06] {
        slab(s, TRIM, f, [u - 0.06, u + 0.06], [STOOP, eave], [0.0, 0.03]);
    }
    sides(s, eave);
    porch(s);
    roofs(s);
    yard(s);
}

fn sides(s: &mut Scene, eave: f32) {
    let low = 34.6;
    for (f, way, at) in [
        (SITE.left(0.0), -1.0, [2.2, 6.2, 10.2]),
        (SITE.right(WIDE), 1.0, [2.9, 7.4, 10.3]),
    ] {
        let span = |a: f32, b: f32| [(a * way).min(b * way), (a * way).max(b * way)];
        slab(s, BOARDS, f, span(0.0, BODY), [FOOT, eave], [-THICK, 0.0]);
        slab(s, BOARDS, f, span(BODY, REAR), [FOOT, low], [-THICK, 0.0]);
        boards(
            s,
            LINE,
            f,
            [FLOOR - 0.35, eave],
            |y| if y < low { span(0.0, REAR) } else { span(0.0, BODY) },
            None,
        );
        slab(s, C(0x8c5a48), f, span(0.0, REAR), [FOOT, FLOOR - 0.35], [0.0, 0.02]);
        for v in at {
            window(s, f, v * way, 0.4, [FLOOR + 0.75, FLOOR + 2.3], 3);
        }
    }
    let back = SITE.behind(REAR);
    slab(s, BOARDS, back, [-WIDE, 0.0], [FOOT, low], [-THICK, 0.0]);
    boards(s, LINE, back, [FLOOR - 0.35, low], |_| [-WIDE, 0.0], None);
    slab(s, C(0x8c5a48), back, [-WIDE, 0.0], [FOOT, FLOOR - 0.35], [0.0, 0.02]);
    window(s, back, -5.0, 0.4, [FLOOR + 1.15, FLOOR + 2.2], 3);
    window(s, back, -1.3, 0.3, [FLOOR + 1.3, FLOOR + 2.2], 2);
    slab(s, TRIM, back, [-7.2, -6.1], [FLOOR - 0.03, FLOOR + 2.15], [0.0, 0.04]);
    slab(s, DARK, back, [-7.1, -6.2], [FLOOR, FLOOR + 2.05], [0.0, 0.05]);
    // The gable at the back, over the lower part.
    let f = SITE.behind(BODY);
    prism(
        s,
        BOARDS,
        f,
        &[[-WIDE, eave], [0.0, eave], [-MIDDLE, slope(MIDDLE)]],
        [-THICK, 0.0],
    );
    slab(s, BOARDS, f, [-WIDE, 0.0], [low, eave], [-THICK, 0.0]);
    boards(
        s,
        LINE,
        f,
        [35.2, slope(MIDDLE)],
        |y| {
            let cut = ((y - eave) / PITCH).max(0.0);
            [cut - WIDE, -cut]
        },
        None,
    );
    for x in [-0.42, 0.42] {
        window(s, f, -MIDDLE + x, 0.36, [35.4, 36.5], 3);
    }
}

fn porch(s: &mut Scene) {
    let high = 34.35;
    for u in POSTS {
        let p = SITE.at(u, PORCH + 0.2);
        lathe(
            s,
            TRIM,
            [p.x, p.y],
            &[
                (STOOP + 0.12, 0.12),
                (STOOP + 1.2, 0.12),
                (33.6, 0.095),
                (33.62, 0.13),
                (33.7, 0.15),
                (33.75, 0.15),
            ],
            14,
            0.0,
        );
        SITE.cuboid(
            s,
            C(0x6a4570),
            [u - 0.15, u + 0.15],
            [STOOP, STOOP + 0.12],
            [PORCH + 0.05, PORCH + 0.35],
        );
    }
    for (u, v) in [
        ([0.0, WIDE], [PORCH + 0.08, PORCH + 0.32]),
        ([0.08, 0.32], [PORCH + 0.32, 0.0]),
        ([WIDE - 0.32, WIDE - 0.08], [PORCH + 0.32, 0.0]),
    ] {
        SITE.cuboid(s, TRIM, u, [33.75, 34.05], v);
    }
    SITE.level(
        s,
        C(0xd9d6ca),
        &[[0.0, PORCH], [WIDE, PORCH], [WIDE, 0.0], [0.0, 0.0]],
        34.05,
        false,
    );
    // Its low roof, which has three sides.
    let (a, b, out) = (-0.35, WIDE + 0.35, PORCH - 0.25);
    let up = 35.0;
    let under = C(0xcac6b8);
    SITE.slope(
        s,
        [SHINGLE, under],
        &[
            [a, high - 0.15, out],
            [b, high - 0.15, out],
            [b - 1.5, up, -0.01],
            [a + 1.5, up, -0.01],
        ],
    );
    SITE.slope(
        s,
        [SHINGLE, under],
        &[[a, high - 0.15, out], [a + 1.5, up, -0.01], [a, high - 0.15, -0.01]],
    );
    SITE.slope(
        s,
        [SHINGLE, under],
        &[[b, high - 0.15, out], [b - 1.5, up, -0.01], [b, high - 0.15, -0.01]],
    );
    SITE.cuboid(s, TRIM, [a, b], [34.05, high - 0.16], [out, out + 0.06]);
    for u in [[a, a + 0.06], [b - 0.06, b]] {
        SITE.cuboid(s, TRIM, u, [34.05, high - 0.16], [out + 0.06, -0.01]);
    }
}

fn roofs(s: &mut Scene) {
    let (front, back) = (-0.45, BODY + 0.3);
    let low = RIDGE - PITCH * (MIDDLE + OVER);
    let f = SITE.facing(0.0);
    for way in [-1.0, 1.0] {
        let u = MIDDLE + way * (MIDDLE + OVER);
        SITE.slope(
            s,
            [SHINGLE, C(0xd6d2c4)],
            &[
                [MIDDLE, RIDGE, front],
                [MIDDLE, RIDGE, back],
                [u, low, back],
                [u, low, front],
            ],
        );
        // The wide pale board along the edge, and the piece it ends on.
        bar(s, TRIM, f, [MIDDLE, RIDGE - 0.2], [u, low - 0.18], 0.3, [0.38, 0.445]);
        let foot = [u.min(u - way * 0.95), u.max(u - way * 0.95)];
        slab(s, TRIM, f, foot, [low - 0.2, low - 0.08], [0.0, 0.4]);
        SITE.cuboid(
            s,
            TRIM,
            [u.min(u - way * 0.05), u.max(u - way * 0.05)],
            [low - 0.17, low - 0.02],
            [0.0, back],
        );
    }
    SITE.slope(
        s,
        [SHINGLE, C(0xd6d2c4)],
        &[
            [-0.3, 35.15, BODY],
            [WIDE + 0.3, 35.15, BODY],
            [WIDE + 0.3, 34.62, REAR + 0.35],
            [-0.3, 34.62, REAR + 0.35],
        ],
    );
    SITE.cuboid(s, TRIM, [-0.3, WIDE + 0.3], [34.46, 34.58], [REAR + 0.29, REAR + 0.34]);
    for (own, way) in [(SITE.left(0.0), -1.0), (SITE.right(WIDE), 1.0)] {
        prism(
            s,
            BOARDS,
            own,
            &[
                [BODY * way, 34.55],
                [REAR * way, 34.55],
                [REAR * way, 34.66],
                [BODY * way, 35.08],
            ],
            [-THICK, 0.0],
        );
    }
}

/// The bins at the road, two and two.
const BINS: [[f32; 2]; 4] = [[0.55, -8.1], [1.25, -8.2], [2.65, -8.5], [3.35, -8.6]];

fn yard(s: &mut Scene) {
    for [u, v] in BINS {
        yard::cart(s, SITE.at(u, v), -SITE.0.v, 0x2f4a3c);
    }
    // Small bulbs on a wire along the edge of the porch.
    let y = STOOP + 2.5;
    SITE.cuboid(
        s,
        DARK,
        [0.3, WIDE - 0.3],
        [y + 0.06, y + 0.075],
        [PORCH + 0.42, PORCH + 0.435],
    );
    for i in 0..12 {
        let u = 0.5 + 0.61 * i as f32;
        SITE.cuboid(
            s,
            Ink::M(Mat::SignGlow),
            [u - 0.03, u + 0.03],
            [y - 0.02, y + 0.05],
            [PORCH + 0.4, PORCH + 0.46],
        );
    }
    // The low hedge round the lawn, and bushes at the porch.
    let line = |a: [f32; 2], b: [f32; 2], count: usize| {
        (0..count).map(move |i| Vec2::from(a).lerp(Vec2::from(b), (i as f32 + 0.5) / count as f32))
    };
    for q in line([0.2, -6.5], [4.7, -6.5], 10)
        .chain(line([0.2, -6.3], [0.2, -2.7], 8))
        .chain(line([7.5, -6.3], [7.5, -2.7], 8))
    {
        let p = SITE.at(q.x, q.y);
        s.mat(Mat::DarkLeaf)
            .tuft(Vec3::new(p.x, map::ground(p) + 0.12, p.y), Vec3::new(0.24, 0.24, 0.24));
    }
}
