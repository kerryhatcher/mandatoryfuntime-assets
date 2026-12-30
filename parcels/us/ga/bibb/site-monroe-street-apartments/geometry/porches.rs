//! The long front porch with its square posts and single rails, and the six back porches with a boarded closet beside each.

use super::*;

const POSTS: usize = 13;
const LINE_V: f32 = PORCH[1] + 0.12;
const BEAM: f32 = 22.9;
/// The far edge of the back porches.
const FAR: f32 = BACK[3] - 0.08;
const CLOSET: f32 = 1.35;

fn post(i: usize) -> f32 {
    PORCH[0] + 0.08 + (PORCH[2] - PORCH[0] - 0.16) * i as f32 / (POSTS - 1) as f32
}

/// The left end of each home.
fn start(i: usize) -> f32 {
    HOUSE[0] + HOME * i as f32
}

/// The middle of the steps down from each back porch.
pub fn back_steps(i: usize) -> f32 {
    start(i) + 0.9
}

/// How far out the back steps come, and the ground there.
pub const STEPS_END: f32 = 17.0;
fn ground_behind(i: usize) -> f32 {
    map::ground(SITE.at(back_steps(i), STEPS_END))
}

/// The boarded closet of each home, at the right end of its porch as seen from the front.
fn closet(i: usize) -> [f32; 4] {
    [start(i) + HOME - CLOSET, BACK[1], start(i) + HOME, BACK[3] - 0.02]
}

fn front_rails() -> impl Iterator<Item = [[f32; 2]; 2]> {
    let ends = [PORCH[0] + 0.08, PORCH[2] - 0.08].map(|u| [[u, LINE_V], [u, HOUSE[1]]]);
    (0..POSTS - 1)
        .filter(|&i| i != 6)
        .map(|i| [[post(i), LINE_V], [post(i + 1), LINE_V]])
        .chain(ends)
}

/// A rail closes the part of each back porch that has no steps.
fn back_rails() -> impl Iterator<Item = [[f32; 2]; 2]> {
    (0..6)
        .map(|i| [[start(i) + 1.78, FAR], [start(i) + HOME - CLOSET, FAR]])
        .chain([[[BACK[0] + 0.05, FAR], [BACK[0] + 0.05, BACK[1]]]])
}

pub fn draw(s: &mut Scene) {
    for i in 0..POSTS {
        let u = post(i);
        SITE.cuboid(
            s,
            WHITE,
            [u - 0.065, u + 0.065],
            [FLOOR, BEAM],
            [LINE_V - 0.065, LINE_V + 0.065],
        );
        if i % 2 == 0 {
            pier(
                s,
                u.clamp(PORCH[0] + 0.21, PORCH[2] - 0.21),
                [PORCH[1] + 0.02, PORCH[1] + 0.24],
            );
        }
    }
    SITE.cuboid(
        s,
        WHITE,
        [PORCH[0] - 0.1, PORCH[2] + 0.1],
        [BEAM, BEAM + 0.17],
        [LINE_V - 0.07, LINE_V + 0.07],
    );
    SITE.cuboid(
        s,
        WHITE,
        [PORCH[0], PORCH[2]],
        [FLOOR - 0.3, FLOOR - 0.142],
        [PORCH[1] + 0.03, PORCH[1] + 0.1],
    );
    SITE.cuboid(
        s,
        WHITE,
        [BACK[0], BACK[2]],
        [FLOOR - 0.32, FLOOR - 0.142],
        [FAR - 0.06, FAR + 0.04],
    );
    for [a, b] in front_rails().chain(back_rails()) {
        rail(s, a, b);
    }
    for i in 0..6 {
        back_porch(s, i);
    }
    SITE.cuboid(
        s,
        WHITE,
        [BACK[0], BACK[2]],
        [BEAM, BEAM + 0.15],
        [FAR - 0.06, FAR + 0.06],
    );
    SITE.level(
        s,
        C(0xcfd3cb),
        &[
            [PORCH[0], PORCH[1] + 0.2],
            [PORCH[2], PORCH[1] + 0.2],
            [PORCH[2], PORCH[3]],
            [PORCH[0], PORCH[3]],
        ],
        BEAM + 0.1,
        false,
    );
    SITE.level(
        s,
        C(0xcfd3cb),
        &[
            [BACK[0], BACK[1]],
            [BACK[2], BACK[1]],
            [BACK[2], BACK[3] - 0.15],
            [BACK[0], BACK[3] - 0.15],
        ],
        BEAM + 0.1,
        false,
    );
}

fn pier(s: &mut Scene, u: f32, v: [f32; 2]) {
    SITE.cuboid(s, M(Mat::RedBrick), [u - 0.2, u + 0.2], [FOOT, FLOOR - 0.31], v);
}

/// One flat board at the height of the hand, on a short post in the middle.
fn rail(s: &mut Scene, a: [f32; 2], b: [f32; 2]) {
    let (f, half) = SITE.between(a, b);
    slab(s, WHITE, f, [-half, half], [FLOOR + 0.74, FLOOR + 0.83], [-0.03, 0.03]);
    slab(s, WHITE, f, [-0.035, 0.035], [FLOOR, FLOOR + 0.74], [-0.03, 0.03]);
}

fn back_porch(s: &mut Scene, i: usize) {
    let [u0, v0, u1, v1] = closet(i);
    SITE.cuboid(s, WHITE, [u0, u1 + 0.015], [FLOOR - 0.3, BEAM + 0.1], [v0, v1]);
    let f = SITE.behind(v1);
    clapboards(s, SHADE, f, [-u1, -u0], [FLOOR - 0.3, BEAM], 0.16);
    clapboards(s, SHADE, SITE.left(u0), [-v1, -v0], [FLOOR, BEAM], 0.16);
    window(
        s,
        &PAINT,
        f,
        [-(u0 + u1) / 2.0, 0.27],
        [21.75, 22.55],
        Sash {
            panes: [2, 1],
            shutters: false,
            cornice: false,
        },
    );
    let u = start(i) + 1.78;
    SITE.cuboid(
        s,
        WHITE,
        [u - 0.055, u + 0.055],
        [FLOOR, BEAM],
        [FAR - 0.055, FAR + 0.055],
    );
    for u in [start(i) + 0.22, u + 0.1, u0 + 0.22] {
        pier(s, u, [BACK[3] - 0.34, BACK[3] - 0.13]);
    }
    let low = ground_behind(i);
    for u in [back_steps(i) - 0.74, back_steps(i) + 0.74] {
        let f = SITE.right(u);
        let shape = [
            [BACK[3] + 0.05, FLOOR - 0.4],
            [STEPS_END, low - 0.1],
            [STEPS_END, low + 0.2],
            [BACK[3] + 0.05, FLOOR + 0.03],
        ];
        prism(s, WHITE, f, &shape, [-0.035, 0.035]);
        poly(
            s,
            WHITE,
            Face {
                right: -f.right,
                out: -f.out,
                ..f
            },
            &shape.map(|[u, v]| [-u, v]),
            0.035,
        );
    }
    let wall = SITE.behind(HOUSE[3]);
    leaf(
        s,
        wall,
        [-(start(i) + 0.95), 0.45],
        [FLOOR, 22.6],
        [C(0x5d5547), C(0x494236)],
    );
    window(
        s,
        &PAINT,
        wall,
        [-(start(i) + 2.4), 0.45],
        [21.0, 22.7],
        Sash {
            panes: [3, 2],
            shutters: false,
            cornice: false,
        },
    );
}
