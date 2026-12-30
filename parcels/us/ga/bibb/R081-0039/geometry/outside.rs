//! What stands on and round the walls: piers, awnings, the sign, the mast, machines, dishes, parking and hedge.

use super::*;

const NAVY: Ink = C(0x24344f);
const PALE: Ink = C(0x9cc4dc);
/// The foot of the mast, and its top.
const MAST: [f32; 2] = [11.8, 27.6];
const MAST_TOP: f32 = 20.2;
/// The awnings: the middle, half the width, the height of its edge and of its spring, its rise, and how far out it goes.
const AWNINGS: [[f32; 6]; 2] = [[3.38, 1.35, -5.0, -4.6, 1.0, 1.7], [-6.79, 1.0, -5.0, -4.35, 0.35, 2.5]];
/// The dishes beside the west side: `u`, `v`, radius.
const DISHES: [[f32; 3]; 3] = [[7.95, 38.1, 1.6], [8.95, 34.8, 1.15], [5.05, 35.4, 1.45]];
/// Shrubs of the hedge: `u`, `v`, radius.
const HEDGE: [[f32; 3]; 15] = [
    [16.7, -6.5, 0.7],
    [16.6, -4.6, 0.75],
    [16.8, -2.8, 0.7],
    [16.7, -0.9, 0.8],
    [16.6, 1.0, 0.75],
    [16.8, 2.9, 0.8],
    [16.7, 4.8, 0.85],
    [16.6, 6.7, 0.8],
    [16.8, 8.6, 0.85],
    [16.7, 10.5, 0.8],
    [16.8, 12.4, 0.9],
    [16.6, 14.3, 0.85],
    [16.8, 16.2, 0.9],
    [16.7, 18.1, 0.85],
    [16.8, 20.0, 0.9],
];
const BUSH: [f32; 3] = [14.4, 26.4, 2.2];

pub const PAVED: [(Mat, [f32; 4]); 3] = [
    (Mat::Concrete, [SOUTH, -11.6, 13.2, 0.0]),
    (Mat::Concrete, [-16.8, 0.0, SOUTH, WEST]),
    (Mat::Asphalt, [-9.0, WEST, 6.85, 40.0]),
];

/// The lines between the parking places, as plans.
fn lines() -> impl Iterator<Item = [f32; 4]> {
    [10.2, 7.4, 1.9, -1.0, -3.7]
        .into_iter()
        .map(|u| [u - 0.05, -7.8, u + 0.05, -2.6])
        .chain(
            [4.2, 1.8, -2.0, -4.7, -7.4]
                .into_iter()
                .map(|u| [u - 0.05, 33.2, u + 0.05, 38.6]),
        )
}

pub fn ground(s: &mut Scene, tile: IVec2) {
    for (mat, plan) in PAVED {
        s.lay(tile, mat, &SITE.plan(plan), 2);
    }
    for plan in lines() {
        s.lay(tile, Mat::WhitePaint, &SITE.plan(plan), 3);
    }
    s.lay(tile, Mat::Mulch, &SITE.plan([13.6, -8.0, 17.9, 29.5]), 1);
}

pub fn build(m: &mut Model) {
    // The downpipe on the corner.
    firm(m, Mat::Cream, [11.78, -0.24, 12.08, -0.02], [FOOT, 0.55]);
    firm(m, Mat::Cream, [11.66, -0.34, 12.2, -0.02], [0.55, 0.92]);
    // The posts of the awning over the smaller door, and a step at each.
    let [u, half, edge, .., out] = AWNINGS[1];
    for u in [u - half + 0.04, u + half - 0.04] {
        firm(
            m,
            Mat::Metal,
            [u - 0.03, -out + 0.04, u + 0.03, -out + 0.1],
            [FOOT, edge],
        );
    }
    for [u, half, _] in windows::DOORS {
        m.floor(
            SITE.plan([u - half - 0.3, -0.9, u + half + 0.3, 0.08]),
            FLOOR - 0.01,
            0.6,
            Mat::Concrete,
            Mat::Concrete,
        );
    }
    // The base behind the building, with the outer parts of its air conditioners.
    firm(m, Mat::Concrete, [NORTH + 0.02, 6.2, 13.7, 22.4], [FOOT, -5.4]);
    for i in 0..8 {
        let v = 7.4 + i as f32 * 1.95;
        firm(m, Mat::PaintGrey, [12.6, v - 0.42, 13.44, v + 0.42], [-5.4, -4.5]);
        show(m, Mat::Charcoal, [12.7, v - 0.32, 13.34, v + 0.32], [-4.5, -4.47]);
    }
    for [u, v, _] in DISHES {
        firm(
            m,
            Mat::PaintGrey,
            [u - 0.09, v - 0.09, u + 0.09, v + 0.09],
            [FOOT, -4.7],
        );
    }
}

pub fn draw(s: &mut Scene) {
    piers(s);
    awnings(s);
    sign(s);
    mast(s);
    for [u, v, r] in DISHES {
        dish(s, SITE.p3(u, -4.6, v), r);
    }
    for [u, v, r] in HEDGE.into_iter().chain([BUSH]) {
        let p = SITE.at(u, v);
        s.mat(Mat::DarkLeaf)
            .tuft(outdoors::up(p, r * 0.75), Vec3::new(r, r * 1.05, r));
    }
}

/// Flat piers between the upper windows, with a course of bricks under the sills.
fn piers(s: &mut Scene) {
    let sides: [(Face, &[f32], f32, [f32; 2]); 3] = [
        (
            SITE.facing(0.0),
            &[-8.49, -5.1, -1.7, 1.69, 5.08, 8.47],
            1.0,
            [SOUTH, NORTH],
        ),
        (
            SITE.right(NORTH),
            &[3.65, 7.55, 11.4, 15.4, 19.25],
            1.0,
            [0.0, CUT[0][1]],
        ),
        (
            SITE.left(SOUTH),
            &[3.55, 6.85, 10.15, MIDDLE, 17.95, 21.85, 25.75],
            -1.0,
            [0.0, WEST],
        ),
    ];
    for (f, middles, way, ends) in sides {
        let mut all: Vec<[f32; 2]> = middles
            .iter()
            .map(|x| [x - 0.24, x + 0.24])
            .chain([[ends[0], ends[0] + 0.4], [ends[1] - 0.4, ends[1]]])
            .collect();
        all.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let turn = |[a, b]: [f32; 2]| if way > 0.0 { [a, b] } else { [-b, -a] };
        for &pier in &all {
            slab(s, BRICK, f, turn(pier), [-3.3, EAVES - 0.03], [0.0, 0.11]);
        }
        for pair in all.windows(2) {
            let line = turn([pair[0][1], pair[1][0]]);
            slab(s, BRICK, f, line, [-2.3, -2.2], [0.0, 0.07]);
            for (i, y) in [0.66, 0.76, 0.86].into_iter().enumerate() {
                slab(s, BRICK, f, line, [y, y + 0.1], [0.0, 0.03 + 0.03 * i as f32]);
            }
        }
    }
    // A course at the height of the lower sills, broken at the doors.
    let f = SITE.facing(0.0);
    for line in [[SOUTH, -7.9], [-5.7, 1.9], [4.85, 11.6]] {
        slab(s, BRICK, f, line, [-6.9, -6.78], [0.0, 0.06]);
    }
}

fn awnings(s: &mut Scene) {
    let f = SITE.facing(0.0);
    for [u, half, edge, spring, rise, out] in AWNINGS {
        let shape: Vec<_> = arch(u, half, spring, rise, 12)
            .into_iter()
            .chain([[u + half, edge], [u - half, edge]])
            .collect();
        prism(s, NAVY, f, &shape, [0.12, out]);
        let front: Vec<_> = arch(u, half, spring, rise, 12);
        poly(s, PALE, f, &front, out + 0.02);
        slab(
            s,
            PALE,
            f,
            [u - half, u + half],
            [edge + 0.22, spring],
            [out, out + 0.02],
        );
        let at = f.p(u, (spring + edge) / 2.0 + 0.22, out + 0.035);

        s.letters(Mat::Navy, "LANTERN NEWS", at, f.right, f.out, 0.021);
        s.letters(Mat::BlueCloth, "CHANNEL 8", at + Vec3::Y * 0.22, f.right, f.out, 0.019);
    }
}

fn sign(s: &mut Scene) {
    let f = SITE.right(NORTH);
    slab(s, M(Mat::Charcoal), f, [11.85, 14.95], [-2.0, 0.1], [0.11, 0.2]);
    slab(s, M(Mat::WhitePaint), f, [11.93, 14.87], [-1.92, 0.02], [0.2, 0.22]);
    slab(s, M(Mat::BlueCloth), f, [11.93, 14.87], [-1.92, -1.4], [0.22, 0.235]);

    s.letters(Mat::Navy, "CHANNEL 8", f.p(13.4, -0.65, 0.235), f.right, f.out, 0.048);
    s.letters(
        Mat::WhitePaint,
        "LANTERN NEWS",
        f.p(13.4, -1.66, 0.25),
        f.right,
        f.out,
        0.036,
    );
}

/// A slim mast with three legs, from the ground behind the cut corner.
fn mast(s: &mut Scene) {
    let foot = crate::map::ground(SITE.at(MAST[0], MAST[1])) - 0.2;
    let leg = |i: usize, y: f32| {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 3.0 + 0.3).sin_cos();
        SITE.p3(MAST[0] + cos * 0.34, y, MAST[1] + sin * 0.34)
    };
    let parts = 26;
    let level = |k: usize| foot + (MAST_TOP - 0.8 - foot) * k as f32 / parts as f32;
    for i in 0..3 {
        beam(s, Mat::Steel, leg(i, foot), leg(i, MAST_TOP - 0.8), 0.055);
        for k in 0..parts {
            let (a, b) = if k % 2 == 0 { (i, (i + 1) % 3) } else { ((i + 1) % 3, i) };
            beam(s, Mat::Steel, leg(a, level(k)), leg(b, level(k + 1)), 0.025);
        }
    }
    dish(s, SITE.p3(MAST[0], MAST_TOP - 0.6, MAST[1]), 0.6);
    for (y, long) in [(8.4, 0.9), (11.0, 1.1), (14.5, 0.8)] {
        let at = SITE.p3(MAST[0] - 0.3, y, MAST[1] - 0.3);
        beam(s, Mat::Steel, at, at + Vec3::new(long, 0.0, long * 0.4), 0.05);
        for t in [0.45, 0.7, 0.95] {
            let p = at + Vec3::new(long * t, 0.0, long * 0.4 * t);
            beam(s, Mat::Steel, p - Vec3::Y * 0.35, p + Vec3::Y * 0.35, 0.02);
        }
    }
}

/// A satellite dish that looks up to the south-west, with its horn on three arms.
pub fn dish(s: &mut Scene, at: Vec3, r: f32) {
    let look = Vec3::new(-0.45, 0.75, 0.6).normalize();
    let side = look.cross(Vec3::Y).normalize();
    let up = side.cross(look);
    let rim = |i: usize, t: f32| {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
        at + (side * cos + up * sin) * r * t + look * r * 0.32 * t * t
    };
    for i in 0..16 {
        for (a, b) in [(0.0, 0.5), (0.5, 1.0)] {
            for (paint, way, off) in [(C(0xd5d6d2), look, 0.02), (C(0xa9aba8), -look, 0.0)] {
                let push = look * off;
                let corners = [
                    rim(i, a) + push,
                    rim(i + 1, a) + push,
                    rim(i + 1, b) + push,
                    rim(i, b) + push,
                ];
                if a == 0.0 {
                    tri(s, paint, [corners[0], corners[2], corners[3]], way)
                } else {
                    quad(s, paint, corners, way)
                }
            }
        }
    }
    let horn = at + look * r * 0.95;
    for i in [2, 7, 13] {
        beam(s, Mat::Steel, rim(i, 0.96), horn, 0.03);
    }
    beam(s, Mat::PaintGrey, horn - look * 0.12, horn + look * 0.12, 0.14);
}
