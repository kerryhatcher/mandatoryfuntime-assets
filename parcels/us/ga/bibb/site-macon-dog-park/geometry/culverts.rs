//! Where the creek comes from and goes to: out of a square opening in concrete under the road's edge, and into a brick arch in the railroad's bank.

use super::*;
use crate::city::world::graves::arch;

/// The concrete one: its face looks along +x. Where it stands, and from where to where along z its wall, its beam and its opening go.
const FACE: f32 = -1355.7;
const BACK: f32 = -1357.3;
const LONG: [f32; 2] = [1069.7, 1079.0];
const BEAM: [f32; 2] = [1072.4, 1078.2];
const OPENING: [f32; 2] = [1072.8, 1074.9];
const PIER: [f32; 2] = [1074.9, 1075.5];
const BEAM_HIGH: f32 = 0.6;

/// The brick one: the middle of its mouth, which looks down the creek, half as wide as its wall, and how far that goes back into the bank.
pub const MOUTH: Vec2 = vec2(-1268.3, 949.7);
const OUT: Vec2 = vec2(0.2, 0.98);
const HALF: f32 = 2.3;
const DEEP: f32 = 3.2;
const ARCH: f32 = 1.1;
/// The heights over the bed of where the arch begins, of its crown, and of the top of the wall.
const HEIGHTS: [f32; 3] = [1.3, 2.4, 3.3];

/// The height of the road's edge over the concrete one, and of the bed before it.
fn road() -> [f32; 2] {
    [
        map::ground(vec2(FACE + 0.5, 1074.0)) - 0.1,
        map::ground(vec2(-1358.4, 1075.0)) + 0.04,
    ]
}

fn mouth() -> Face {
    let out = OUT.normalize();
    Face::new(up(MOUTH, 0.0), Vec3::new(out.x, 0.0, out.y))
}

pub fn draw(s: &mut Scene) {
    concrete(s);
    brick(s);
}

fn concrete(s: &mut Scene) {
    let [bed, top] = road();
    let (grey, rust, dark) = (C(0x9a958a), C(0x8a5a44), M(Mat::Charcoal));
    let under = top - BEAM_HIGH;
    // The wall on both sides of the opening, the beam that carries the road's edge, and the pier under it.
    cube(s, grey, [BACK, FACE], [bed - 0.6, top], [LONG[0], OPENING[0]]);
    cube(s, grey, [BACK, FACE - 0.12], [bed - 0.6, under], [PIER[1], LONG[1]]);
    cube(s, grey, [BACK, FACE - 0.12], [under, top], [BEAM[1], LONG[1]]);
    cube(s, rust, [BACK, FACE + 0.1], [under, top - 0.12], [OPENING[0], BEAM[1]]);
    cube(s, grey, [BACK, FACE + 0.14], [top - 0.12, top], [OPENING[0], BEAM[1]]);
    cube(s, C(0x7a4a38), [BACK, FACE + 0.02], [bed - 0.6, under], PIER);
    // Inside it is dark.
    cube(s, dark, [BACK, FACE - 0.3], [bed - 0.6, under], OPENING);
    // The pipe rail along the edge.
    for z in [BEAM[0] + 0.3, (BEAM[0] + BEAM[1]) / 2.0, BEAM[1] - 0.3] {
        cube(
            s,
            M(Mat::Steel),
            [FACE - 0.23, FACE - 0.17],
            [top, top + 1.0],
            [z - 0.03, z + 0.03],
        );
    }
    for y in [0.5, 0.97] {
        cube(
            s,
            M(Mat::Steel),
            [FACE - 0.225, FACE - 0.175],
            [top + y - 0.025, top + y + 0.025],
            [BEAM[0] + 0.3, BEAM[1] - 0.3],
        );
    }
}

fn brick(s: &mut Scene) {
    let (f, wall) = (mouth(), M(Mat::RedBrick));
    let [spring, crown, top] = HEIGHTS;
    for side in [-1.0f32, 1.0] {
        let (a, b) = (side * ARCH, side * HALF);
        slab(s, wall, f, [a.min(b), a.max(b)], [-0.8, top], [-DEEP, 0.0]);
    }
    arch(s, wall, f, [-ARCH, ARCH], [spring, crown, top], [-DEEP, 0.0], 12);
    // Two rings of bricks on edge round the opening, and a course of stone on the wall.
    for (i, rgb) in [0x7c3626, 0x93452f].into_iter().enumerate() {
        let r = ARCH + 0.22 * i as f32;
        let edge = |r: f32| super::super::st_joseph_church::shapes::arch(0.0, r, spring, crown - spring + r - ARCH, 12);
        band(s, C(rgb), f, &edge(r), &edge(r + 0.21), [0.0, 0.03 - 0.01 * i as f32]);
    }
    slab(
        s,
        C(0x8f877a),
        f,
        [-HALF - 0.08, HALF + 0.08],
        [top, top + 0.16],
        [-DEEP, 0.08],
    );
    // Inside it is dark.
    slab(s, M(Mat::Charcoal), f, [-ARCH, ARCH], [-0.8, crown], [-DEEP, -0.7]);
}
