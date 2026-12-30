//! The building itself and its neon sign.

use super::*;

const STUCCO: Ink = C(0xe3dcc6);
const WHITE: Ink = C(0xe6e8ea);
const SHADE: Ink = C(0xa9aaa8);
const WOOD: Ink = C(0x8d7467);
const GLASS: Ink = C(0x2d3438);
const BLIND: Ink = C(0x8f9184);
const PIPE: Ink = C(0x7f8384);
const DARK: Ink = C(0x1d1f21);
const MEMBRANE: Ink = C(0xdfdfda);
const PLATE: Ink = C(0x4a443b);

/// The floors of the windows upstairs and of the shop windows, and their heads.
const UPPER: [f32; 2] = [20.8, 22.95];
const SHOP: [f32; 2] = [15.65, 17.55];

/// A side from one corner to the next: `u` goes from its left end to its right as seen from outside.
fn side(i: usize) -> (Face, f32) {
    facade::side(CORNERS[i], CORNERS[(i + 1) % 4])
}

fn upstairs(s: &mut Scene, f: Face, w: &Gap) {
    glazed(
        s,
        f,
        w,
        0.18,
        Sash {
            frame: WOOD,
            glass: GLASS,
            panes: [3, 2],
            blind: None,
        },
    );
    slab(
        s,
        WHITE,
        f,
        [w.u - w.half - 0.1, w.u + w.half + 0.1],
        [w.foot - 0.16, w.foot + 0.01],
        [-0.12, 0.08],
    );
}

/// A shop window with its blind down, `posts` across it, and the bare pipes of its awning.
fn shop(s: &mut Scene, f: Face, w: &Gap, posts: &[f32]) {
    slab(
        s,
        BLIND,
        f,
        [w.u - w.half, w.u + w.half],
        [w.foot, w.top()],
        [-0.22, -0.18],
    );
    let d = [-0.18, -0.08];
    let ends = [w.u - w.half + 0.05, w.u + w.half - 0.05];
    for &u in posts.iter().chain(&ends) {
        slab(s, WOOD, f, [u - 0.05, u + 0.05], [w.foot, w.top()], d);
    }
    for y in [w.foot + 0.04, w.top() - 0.04] {
        slab(
            s,
            WOOD,
            f,
            [w.u - w.half + 0.1, w.u + w.half - 0.1],
            [y - 0.04, y + 0.04],
            [-0.18, -0.1],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [w.u - w.half - 0.08, w.u + w.half + 0.08],
        [w.foot - 0.16, w.foot + 0.01],
        [-0.12, 0.07],
    );
    awning(s, f, [w.u - w.half - 0.1, w.u + w.half + 0.1], w.top() + 0.55, 0.65);
}

fn rod(s: &mut Scene, paint: Ink, a: Vec3, b: Vec3, thick: f32) {
    let way = (b - a).normalize();
    let side = way.cross(if way.y.abs() > 0.9 { Vec3::X } else { Vec3::Y }).normalize();
    ink(s, paint, |batch| {
        batch.tilted_block(
            (a + b) / 2.0,
            way,
            side.cross(way),
            Vec3::new(a.distance(b), thick, thick),
        )
    });
}

/// The frame of an awning that has lost its cloth.
fn awning(s: &mut Scene, f: Face, [a, b]: [f32; 2], top: f32, drop: f32) {
    const OUT: f32 = 0.75;
    rod(s, PIPE, f.p(a, top, 0.03), f.p(b, top, 0.03), 0.03);
    rod(s, PIPE, f.p(a, top - drop, OUT), f.p(b, top - drop, OUT), 0.03);
    let count = ((b - a) / 1.0).round().max(1.0) as usize;
    for i in 0..=count {
        let u = a + (b - a) * i as f32 / count as f32;
        rod(s, PIPE, f.p(u, top, 0.03), f.p(u, top - drop, OUT), 0.025);
    }
    for u in [a, b] {
        rod(s, PIPE, f.p(u, top - drop, 0.02), f.p(u, top - drop, OUT), 0.025);
    }
}

/// A door between white grooved boards, with a light over it.
fn door(s: &mut Scene, f: Face, u: f32, foot: f32) {
    let top = foot + 3.5;
    slab(s, GLASS, f, [u - 0.6, u + 0.6], [foot + 2.45, top], [-0.24, -0.2]);
    slab(s, WOOD, f, [u - 0.6, u + 0.6], [foot, foot + 2.45], [-0.24, -0.18]);
    for i in 0..4 {
        let at = u - 0.42 + 0.28 * i as f32;
        slab(
            s,
            C(0xcbbcae),
            f,
            [at - 0.06, at + 0.06],
            [foot + 0.3, foot + 2.3],
            [-0.18, -0.165],
        );
    }
    slab(
        s,
        C(0xb39a4e),
        f,
        [u - 0.55, u + 0.55],
        [foot + 0.04, foot + 0.24],
        [-0.18, -0.16],
    );
    slab(s, WOOD, f, [u - 0.6, u + 0.6], [foot + 2.4, foot + 2.5], [-0.2, -0.12]);
    for x in [u - 0.88, u + 0.88] {
        slab(s, WHITE, f, [x - 0.27, x + 0.27], [foot - 0.4, top], [0.0, 0.09]);
        for i in 0..3 {
            let at = x - 0.15 + 0.15 * i as f32;
            slab(s, SHADE, f, [at - 0.015, at + 0.015], [foot, top], [0.09, 0.1]);
        }
    }
    slab(s, WHITE, f, [u - 1.15, u + 1.15], [top, top + 0.5], [0.0, 0.09]);
}

pub fn draw(s: &mut Scene) {
    let sides = [side(0), side(1), side(2), side(3)];
    // New Street.
    let (f, long) = sides[0];
    let upper: Vec<_> = [7.25, 11.55, 15.45].map(|u| Gap::new(u, 0.5, UPPER, 0.0)).to_vec();
    let window = Gap::new(18.15, 1.0, [15.95, 17.75], 0.0);
    let old = Gap::new(1.0, 0.42, [16.75, 18.75], 0.2);
    let back = Gap::new(2.75, 0.5, [16.2, 18.75], 0.2);
    let small = Gap::new(4.3, 0.25, [17.4, 17.95], 0.0);
    let holes: Vec<_> = upper.iter().copied().chain([window, old, back, small]).collect();
    brickwork(s, STUCCO, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
    upper.iter().for_each(|w| upstairs(s, f, w));
    shop(s, f, &window, &[]);
    glazed(
        s,
        f,
        &old,
        0.18,
        Sash {
            frame: WOOD,
            glass: GLASS,
            panes: [2, 2],
            blind: None,
        },
    );
    slab(s, DARK, f, [2.25, 3.25], [16.2, 18.76], [-0.24, -0.2]);
    slab(s, C(0x4d4a45), f, [2.3, 3.2], [16.22, 18.3], [-0.2, -0.15]);
    slab(s, GLASS, f, [4.05, 4.55], [17.4, 17.95], [-0.2, -0.16]);
    // The drain from the roof, and where the power comes in.
    slab(s, STUCCO, f, [10.5, 10.8], [22.75, 23.1], [0.0, 0.24]);
    slab(s, STUCCO, f, [10.59, 10.71], [15.6, 22.75], [0.0, 0.12]);
    slab(s, PIPE, f, [3.62, 3.7], [17.2, 21.0], [0.0, 0.08]);
    slab(s, PIPE, f, [3.45, 3.85], [16.7, 17.3], [0.0, 0.2]);
    // The corner.
    let (f, long) = sides[1];
    let holes = [
        Gap::new(1.45, 0.55, UPPER, 0.0),
        Gap::new(1.45, 0.65, [15.65, 17.75], 0.0),
    ];
    brickwork(s, STUCCO, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
    upstairs(s, f, &holes[0]);
    shop(s, f, &holes[1], &[]);
    slab(s, C(0xb08a55), f, [1.75, 2.05], [18.95, 19.2], [0.0, 0.3]);
    // D.T. Walton Way.
    let (f, long) = sides[2];
    let upper: Vec<_> = [1.4, 4.9, 8.1, 11.4, 14.0, 17.6, 19.2, 20.6, 22.6]
        .map(|u| Gap::new(u, 0.46, UPPER, 0.0))
        .to_vec();
    let shops = [
        Gap::new(3.6, 2.4, SHOP, 0.0),
        Gap::new(13.7, 2.1, SHOP, 0.0),
        Gap::new(21.2, 2.0, SHOP, 0.0),
    ];
    let doors = [(8.05, 15.0), (17.5, 14.95)];
    let holes: Vec<_> = upper
        .iter()
        .chain(&shops)
        .copied()
        .chain(doors.map(|(u, foot)| Gap::new(u, 0.6, [foot - 0.02, foot + 3.5], 0.0)))
        .collect();
    brickwork(s, STUCCO, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
    upper.iter().for_each(|w| upstairs(s, f, w));
    shop(s, f, &shops[0], &[4.75]);
    shop(s, f, &shops[1], &[12.8, 14.6]);
    shop(s, f, &shops[2], &[19.9, 21.2, 22.4]);
    for (u, foot) in doors {
        door(s, f, u, foot);
        awning(s, f, [u - 1.15, u + 1.15], foot + 4.05, 1.2);
    }
    // The plaque of 1982 and the one of the National Register over it.
    slab(s, PLATE, f, [10.25, 10.85], [16.1, 16.6], [0.0, 0.04]);
    slab(s, PLATE, f, [10.37, 10.73], [16.6, 17.0], [0.0, 0.04]);
    disc(s, PLATE, f, [10.55, 17.0], 0.12, 0.04);
    // To the park.
    let (f, long) = sides[3];
    let holes = [4.0, 8.1, 12.2].map(|u| Gap::new(u, 0.46, UPPER, 0.0));
    brickwork(s, STUCCO, f, [0.0, long], [FOOT, TOP], 0.3, &holes);
    holes.iter().for_each(|w| upstairs(s, f, w));

    // The bands and the cornice run round the three sides to the streets, and stop at the park.
    let line = CORNERS.map(|p| [p.x, -p.y]);
    SITE.run(s, WHITE, &line, [0.0, 0.1], [19.25, 19.6]);
    SITE.run(s, WHITE, &line, [0.0, 0.1], [23.55, 23.9]);
    for (i, [low, high]) in [[24.3, 24.5], [24.5, 24.75], [24.75, TOP]].into_iter().enumerate() {
        SITE.run(s, WHITE, &line, [0.0, 0.12 + 0.11 * i as f32], [low, high]);
    }
    SITE.run(s, WHITE, &line, [-0.32, 0.38], [TOP, TOP + 0.09]);
    for (f, long) in &sides[..3] {
        // The teeth under the upper band.
        let count = (long / 0.3) as usize;
        for i in 0..count {
            let u = long * (i as f32 + 0.5) / count as f32;
            slab(s, WHITE, *f, [u - 0.09, u + 0.09], [23.43, 23.55], [0.0, 0.08]);
        }
        // Brackets at each end, under the lower band and under the cornice.
        for u in [0.24, long - 0.24] {
            for (i, [low, high]) in [[18.72, 18.9], [18.9, 19.08], [19.08, 19.25]].into_iter().enumerate() {
                slab(
                    s,
                    WHITE,
                    *f,
                    [u - 0.22, u + 0.22],
                    [low, high],
                    [0.0, 0.03 + 0.03 * i as f32],
                );
            }
            slab(s, WHITE, *f, [u - 0.22, u + 0.22], [23.9, 24.3], [0.0, 0.1]);
        }
    }
    // The coping to the park, and the roof.
    let (f, long) = sides[3];
    slab(s, WHITE, f, [0.6, long - 0.4], [TOP, TOP + 0.09], [-0.32, 0.05]);
    let inner = CORNERS.map(|p| [p.x, -p.y]);
    SITE.level(s, MEMBRANE, &inner, ROOF, true);
    for (i, f) in [sides[0].0, sides[1].0, sides[2].0, sides[3].0].into_iter().enumerate() {
        panel(
            s,
            WHITE,
            Face {
                out: -f.out,
                right: -f.right,
                at: f.p(0.0, 0.0, -0.3),
            },
            [-sides[i].1 + 0.35, -0.35],
            [ROOF, TOP],
            0.0,
        );
    }
    // Each chimney ends in a hood with a hole on two sides.
    for (i, u) in [(0, 8.9), (0, 17.1), (2, 12.3), (2, 16.6), (2, 21.6), (3, 13.2)] {
        let f = sides[i].0;
        slab(s, STUCCO, f, [u - 0.3, u + 0.3], [ROOF, 25.6], [-0.78, -0.33]);
        for v in [u - 0.25, u + 0.25] {
            slab(s, STUCCO, f, [v - 0.05, v + 0.05], [25.6, 25.8], [-0.78, -0.33]);
        }
        slab(s, DARK, f, [u - 0.2, u + 0.2], [25.6, 25.8], [-0.6, -0.5]);
        slab(s, STUCCO, f, [u - 0.33, u + 0.33], [25.8, 25.9], [-0.81, -0.3]);
    }
    for [x, z] in [[-319.6, 469.4], [-312.6, 466.7]] {
        cube(s, SHADE, [x - 0.45, x + 0.45], [ROOF, ROOF + 0.6], [z - 0.4, z + 0.4]);
    }
    neon(s);
}

/// The foot of the post that holds the sign.
pub const POST: Vec2 = Vec2::new(-319.55, 484.0);
/// The way that the sign runs out from the building.
const OUTWARD: Vec2 = Vec2::new(0.43, 0.9);

/// The sign, with the same words on both sides: WALTON down it, and BUILDING along its foot.
fn neon(s: &mut Scene) {
    let along = OUTWARD.normalize();
    let near = POST - along * 0.95;
    let west = Face::new(Vec3::new(near.x, 0.0, near.y), Vec3::new(-along.y, 0.0, along.x));
    let east = Face {
        at: west.at,
        right: -west.right,
        out: -west.out,
    };
    drum(s, DARK, POST.into(), (FOOT + 0.8, 0.09), (22.4, 0.07), 10, 0.0);
    for y in [19.4, 22.2] {
        rod(s, DARK, Vec3::new(-320.05, y, 482.6), west.p(0.1, y, 0.0), 0.05);
    }
    // Its outline from the side nearest to the building, with steps cut in its corners.
    let shape = |by: f32| -> Vec<[f32; 2]> {
        vec![
            [by, 18.4 + by],
            [1.55, 18.4 + by],
            [1.6, 18.5 + by],
            [1.8, 18.52 + by],
            [1.85, 18.63 + by],
            [2.1, 18.66 + by],
            [2.2 - by, 18.8 + by],
            [2.2 - by, 19.65 - by],
            [2.1 - by, 19.75 - by],
            [1.12 - by, 19.75 - by],
            [1.12 - by, 22.45],
            [0.98 - by, 22.5],
            [0.95 - by, 22.65],
            [0.8 - by, 22.7],
            [0.76 - by, 22.85 - by],
            [by, 22.9 - by],
        ]
    };
    for (f, turn) in [(west, 1.0), (east, -1.0)] {
        let points = |by: f32| shape(by).into_iter().map(|[u, y]| [u * turn, y]).collect::<Vec<_>>();
        prism(s, WHITE, f, &points(0.0), [0.0, 0.12]);
        poly(s, DARK, f, &points(0.04), 0.126);
        let strip = |from: f32, to: f32| if turn > 0.0 { [from, to] } else { [-to, -from] };
        slab(s, C(0xb5552e), f, strip(0.05, 1.5), [18.46, 18.58], [0.126, 0.132]);
        slab(s, C(0xd08a4a), f, strip(0.05, 1.75), [18.58, 18.68], [0.126, 0.132]);
        for (i, letter) in ["W", "A", "L", "T", "O", "N"].into_iter().enumerate() {
            s.letters(
                Mat::WhitePaint,
                letter,
                f.p(0.52 * turn, 22.42 - 0.47 * i as f32, 0.134),
                f.right,
                f.out,
                0.056,
            );
        }
        s.letters(
            Mat::WhitePaint,
            "BUILDING",
            f.p(1.1 * turn, 19.3, 0.134),
            f.right,
            f.out,
            0.042,
        );
        slab(s, WHITE, f, strip(0.65, 1.0), [18.86, 18.9], [0.126, 0.134]);
        slab(s, WHITE, f, strip(1.2, 1.55), [18.86, 18.9], [0.126, 0.134]);
        bar(
            s,
            WHITE,
            f,
            [1.0 * turn, 18.95],
            [1.1 * turn, 18.76],
            0.03,
            [0.126, 0.134],
        );
        bar(
            s,
            WHITE,
            f,
            [1.1 * turn, 18.76],
            [1.2 * turn, 18.95],
            0.03,
            [0.126, 0.134],
        );
    }
}
