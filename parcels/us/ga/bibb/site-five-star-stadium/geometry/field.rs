//! The turf with its lines, numbers and words, the goal posts, and the board over the bank.

use super::stands::{runs, words};
use super::*;

const TURF: Mat = Mat::Ivy;
const WHITE: Mat = Mat::WhitePaint;
const YARD: f32 = 0.9144;
/// Half the length of the field with its end zones, and half its width.
const LONG: f32 = 60.0 * YARD;
const WIDE: f32 = 24.384;
/// The corners of the turf at both ends. Between them it goes up to the walls of the stands.
const EDGE: [[f32; 2]; 12] = [
    [-59.6, -28.2],
    [-55.3, -33.8],
    [-47.6, -35.3],
    [-24.0, -38.4],
    [0.0, -39.1],
    [24.0, -38.4],
    [47.6, -35.3],
    [55.3, -33.8],
    [57.9, -30.8],
    [57.9, 30.3],
    [55.3, 33.4],
    [47.6, 35.1],
];
const REST: [[f32; 2]; 5] = [[24.0, 38.0], [0.0, 38.9], [-24.0, 38.0], [-47.6, 35.1], [-55.3, 33.4]];
const LAST: [f32; 2] = [-59.6, 28.2];

fn turf() -> Vec<[f32; 2]> {
    plan(&EDGE.into_iter().chain(REST).chain([LAST]).collect::<Vec<_>>())
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    let mut lay = |mat: Mat, r: [f32; 4], layer: i32| s.lay(tile, mat, &rect(r), layer);
    // Strips where the players stand, the end zones, and the border.
    for side in [-1.0, 1.0] {
        let [near, far] = if side < 0.0 { [-26.3, -24.5] } else { [24.5, 26.3] };
        lay(Mat::TowerWall, [-22.9, near, 22.9, far], 4);
        let [near, far] = if side < 0.0 {
            [-LONG, -50.0 * YARD]
        } else {
            [50.0 * YARD, LONG]
        };
        lay(Mat::Coral, [near, -WIDE, far, WIDE], 4);
        lay(
            WHITE,
            [-LONG - 0.12, side * WIDE - 0.12, LONG + 0.12, side * WIDE + 0.12],
            5,
        );
        lay(WHITE, [side * LONG - 0.12, -WIDE, side * LONG + 0.12, WIDE], 5);
        for k in -45..=45 {
            // Every yard has a mark, those of five yards lie on a line.
            if k % 5 != 0 {
                let a = k as f32 * YARD;
                lay(WHITE, [a - 0.05, side * 6.1 - 0.3, a + 0.05, side * 6.1 + 0.3], 5);
                lay(WHITE, [a - 0.05, side * 23.7 - 0.3, a + 0.05, side * 23.7 + 0.3], 5);
            }
        }
    }
    for k in -10..=10 {
        let a = k as f32 * 5.0 * YARD;
        lay(WHITE, [a - 0.06, -WIDE, a + 0.06, WIDE], 5);
    }
    s.lay(tile, TURF, &turf(), 3);
    for k in -4..=4_i32 {
        let number = (50 - k.abs() * 10).to_string();
        for side in [-1.0, 1.0] {
            flat(
                s,
                tile,
                WHITE,
                &number,
                [k as f32 * 10.0 * YARD, side * 16.9],
                ALONG * -side,
                [0.27, 0.28],
                6,
            );
        }
    }
    flat(
        s,
        tile,
        Mat::PaintGrey,
        "MERCER",
        [-50.4, -0.4],
        ACROSS,
        [0.97, 0.88],
        5,
    );
    flat(s, tile, WHITE, "MERCER", [-50.55, -0.4], ACROSS, [0.93, 0.8], 6);
    flat(s, tile, Mat::PaintGrey, "BEARS", [50.4, -0.2], -ACROSS, [0.95, 0.88], 5);
    flat(s, tile, WHITE, "BEARS", [50.55, -0.2], -ACROSS, [0.91, 0.8], 6);
    for side in [-1.0, 1.0] {
        flat(
            s,
            tile,
            WHITE,
            "SOCON",
            [side * 23.0, side * -11.3],
            ALONG * side,
            [0.24, 0.45],
            6,
        );
    }
    s.artwork(|s| {
        // The M in the middle, with a plain bear's head on it.
        for (mat, grow, layer) in [(WHITE, 0.25, 5), (Mat::Coral, 0.0, 6)] {
            for r in [[-4.3, -3.2, -1.5, 3.2], [1.5, -3.2, 4.3, 3.2]] {
                s.lay(
                    tile,
                    mat,
                    &rect([r[0] - grow, r[1] - grow, r[2] + grow, r[3] + grow]),
                    layer,
                );
            }
            let v = [
                [-1.6, 3.2 + grow],
                [1.6, 3.2 + grow],
                [0.5, -1.2 - grow],
                [-0.5, -1.2 - grow],
            ];
            s.lay(tile, mat, &plan(&v), layer);
        }
        let disc = |a: f32, b: f32, r: f32| outdoors::round(at(a, b), r, 16);
        for (mat, a, b, r, layer) in [
            (Mat::Charcoal, 0.0, 0.2, 2.1, 7),
            (Mat::Charcoal, -1.7, 1.9, 0.75, 7),
            (Mat::Charcoal, 1.7, 1.9, 0.75, 7),
            (WHITE, 0.0, -0.75, 0.95, 8),
            (WHITE, -0.8, 0.8, 0.28, 8),
            (WHITE, 0.8, 0.8, 0.28, 8),
            (Mat::Charcoal, 0.0, -0.4, 0.38, 9),
        ] {
            s.lay(tile, mat, &disc(a, b, r), layer);
        }
    });
}

/// Words flat on the turf: their middle, which way they run, and the size of a dot along and up.
#[allow(clippy::too_many_arguments)]
fn flat(s: &mut Scene, tile: IVec2, mat: Mat, text: &str, [a, b]: [f32; 2], right: Vec2, dot: [f32; 2], layer: i32) {
    s.signage(|s| {
        // Up is to the left of the way that they run, as seen from above.
        let up = Vec2::new(right.y, -right.x);
        let start = -(text.len() as f32 * 6.0 - 1.0) / 2.0;
        for (i, c) in text.chars().enumerate() {
            for (row, [from, to]) in runs(c) {
                let x = |v: usize| (start + i as f32 * 6.0 + v as f32) * dot[0];
                let y = (3.5 - row as f32) * dot[1];
                let corner = |x: f32, y: f32| <[f32; 2]>::from(at(a, b) + right * x + up * y);
                s.lay(
                    tile,
                    mat,
                    &wound(vec![
                        corner(x(from), y),
                        corner(x(to), y),
                        corner(x(to), y - dot[1]),
                        corner(x(from), y - dot[1]),
                    ]),
                    layer,
                );
            }
        }
    });
}

/// Where each goal post stands, and where its bar is.
const GOALS: [[f32; 2]; 2] = [[-57.6, -LONG], [57.2, LONG]];
/// The board: its face looks to the field.
const FACE: f32 = -71.0;
const BOARD: [f32; 4] = [-11.0, 9.8, 6.0, 15.0];

pub fn build(m: &mut Model) {
    for [foot, _] in GOALS {
        m.solid(
            Mat::Yellow,
            outdoors::round(at(foot, 0.0), 0.12, 8),
            FIELD - 0.3,
            FIELD + 2.2,
        );
    }
    for b in [-9.0, -4.6, 0.0, 4.4, 8.6] {
        m.solid(
            Mat::Metal,
            rect([-73.4, b - 0.2, -73.0, b + 0.2]),
            FIELD - 0.8,
            FIELD + 14.8,
        );
        m.solid(
            Mat::Metal,
            rect([-75.2, b - 0.15, -74.9, b + 0.15]),
            FIELD - 0.8,
            FIELD + 9.0,
        );
    }
    // Two piers of brick at the ends of its words.
    for b in [-9.3, 8.6] {
        m.solid(
            Mat::RedBrick,
            rect([-71.1, b - 0.6, -69.9, b + 0.6]),
            FIELD - 0.8,
            FIELD + 5.2,
        );
        m.solid(
            Mat::Stone,
            rect([-71.2, b - 0.7, -69.8, b + 0.7]),
            FIELD + 5.2,
            FIELD + 5.4,
        );
    }
}

pub fn draw(s: &mut Scene) {
    let yellow = C(0xf2c230);
    for [foot, bar] in GOALS {
        let turn = (bar - foot).signum();
        beam(
            s,
            yellow,
            p3(foot, 2.1, 0.0),
            p3(foot + turn * 0.7, 2.9, 0.0),
            0.16,
            0.16,
        );
        beam(
            s,
            yellow,
            p3(foot + turn * 0.6, 2.88, 0.0),
            p3(bar, 3.05, 0.0),
            0.16,
            0.16,
        );
        beam(s, yellow, p3(bar, 3.05, -2.87), p3(bar, 3.05, 2.87), 0.16, 0.16);
        for b in [-2.82, 2.82] {
            beam(s, yellow, p3(bar, 3.0, b), p3(bar, 12.2, b), 0.1, 0.1);
            block(
                s,
                C(0xd9662c),
                p3(bar, 12.35, b),
                way(ACROSS),
                Vec3::new(0.02, 0.35, 0.12),
            );
        }
        // The pad round its foot.
        drum(
            s,
            C(0x26292b),
            at(foot, 0.0).into(),
            (FIELD - 0.1, 0.24),
            (FIELD + 1.9, 0.24),
            10,
            0.0,
        );
    }
    let [b0, b1, low, high] = BOARD;
    let black = C(0x1b1e21);
    cuboid(s, black, [FACE - 1.7, FACE], [low, high], [b0, b1]);
    // The picture in it is off: glass, in a frame.
    cuboid(
        s,
        M(Mat::Glass),
        [FACE - 0.05, FACE + 0.03],
        [low + 0.9, high - 0.4],
        [b0 + 0.5, b1 - 0.5],
    );
    for y in [low + 0.45, high - 0.12] {
        cuboid(s, C(0x33383d), [FACE, FACE + 0.06], [y - 0.1, y + 0.1], [b0, b1]);
    }
    // Behind it a frame of steel.
    for i in 0..5 {
        let b = [-9.0, -4.6, 0.0, 4.4, 8.6][i];
        for y in [4.9, 6.9, 8.7] {
            beam(s, M(Mat::Metal), p3(-75.05, y, b), p3(-73.2, y + 2.6, b), 0.1, 0.1);
        }
        if i > 0 {
            let before = [-9.0, -4.6, 0.0, 4.4, 8.6][i - 1];
            for y in [5.0, 6.9, 8.8] {
                beam(s, M(Mat::Metal), p3(-75.05, y, before), p3(-75.05, y, b), 0.12, 0.12);
                beam(s, M(Mat::Metal), p3(-73.2, y, before), p3(-73.2, y, b), 0.12, 0.12);
            }
        }
    }
    // Seen from the field, right is to the stand with the press box.
    let middle = (b0 + b1) / 2.0;
    let arch = |b: f32| 16.45 - 0.9 * ((b - middle) / 5.6).powi(2);
    for i in 0..14 {
        let b = |i: usize| middle - 5.6 + 11.2 * i as f32 / 14.0;
        let (p, q) = (
            p3(FACE - 0.4, arch(b(i)) - 0.35, b(i)),
            p3(FACE - 0.4, arch(b(i + 1)) - 0.35, b(i + 1)),
        );
        beam(s, black, p, q, 1.5, 0.2);
    }
    for (i, c) in "ANDERSON FIELD".chars().enumerate() {
        let b = middle + (i as f32 - 6.5) * 0.76;
        let tilt = -1.8 * (b - middle) / (5.6 * 5.6);
        let right = Vec3::new(ACROSS.x, tilt, ACROSS.y).normalize();
        let up = right.cross(way(ALONG)).normalize();
        let up = if up.y < 0.0 { -up } else { up };
        words(
            s,
            M(Mat::Trim),
            &c.to_string(),
            p3(FACE - 0.27, arch(b) - 0.35, b),
            right,
            up,
            0.115,
        );
    }
    words(
        s,
        M(Mat::Trim),
        "FIVE STAR STADIUM",
        p3(FACE + 0.1, 5.25, middle),
        way(ACROSS),
        Vec3::Y,
        0.13,
    );
    cuboid(
        s,
        black,
        [FACE - 0.1, FACE + 0.05],
        [4.7, 5.8],
        [middle - 7.0, middle + 7.0],
    );
}
