//! The little brick park of 1982 on the north side, with its lawns, steps and benches; the bed along New Street; and the bed
//! with the red bush and the utility box at the crossing. Places are read from the county aerial photo of 2025.

use super::*;
use crate::city::world::outdoors::{bench, fence, shrub, steps};

/// The lawns on the high side, the walk between them, and the square of grass below the steps.
const LAWNS: [[f32; 4]; 2] = [[-324.65, 457.6, -313.9, 459.1], [-324.65, 460.4, -313.9, 462.3]];
const WALK: [f32; 4] = [-324.9, 459.1, -313.6, 460.4];
const SQUARE: [f32; 4] = [-311.0, 459.0, -308.9, 461.1];
const PLAZA: [[f32; 2]; 4] = [[-313.6, 457.1], [-313.6, 462.7], [-307.1, 462.7], [-303.4, 457.1]];
/// From the walk down to the plaza.
const STEPS: [Vec2; 2] = [Vec2::new(-311.6, 459.75), Vec2::new(-313.5, 459.75)];
/// The walls that hold the lawns, and two low ones in the plaza.
const WALLS: [[f32; 4]; 4] = [
    [-313.75, 457.1, -313.45, 459.08],
    [-313.75, 460.42, -313.45, 462.6],
    [-307.8, 457.2, -307.5, 458.6],
    [-307.8, 461.2, -307.5, 462.6],
];
/// The grass between the building and the sidewalk of New Street, and the corner bed.
const STRIP: [f32; 4] = [-323.9, 462.9, -322.7, 482.6];
const BED: [[f32; 2]; 5] = [
    [-323.7, 484.4],
    [-323.3, 489.1],
    [-322.6, 489.1],
    [-321.4, 485.4],
    [-322.6, 484.5],
];
const BENCHES: [(Vec2, Vec2); 2] = [
    (Vec2::new(-305.9, 459.2), Vec2::new(-0.42, 0.9)),
    (Vec2::new(-307.0, 461.0), Vec2::new(0.42, -0.9)),
];
const BOX: [f32; 4] = [-323.2, 487.4, -322.4, 488.2];
const BIN: Vec2 = Vec2::new(-316.9, 481.5);
const BRICK: Ink = C(0x8f4433);

/// The brick edge of the strip and of the bed.
fn edges() -> [Vec<Vec2>; 2] {
    let bed = BED.iter().chain([&BED[0]]).map(|&p| p.into()).collect();
    [
        vec![
            Vec2::new(-322.75, 462.7),
            Vec2::new(-323.95, 462.7),
            Vec2::new(-323.95, 483.2),
            Vec2::new(-320.4, 483.2),
            Vec2::new(-320.2, 482.7),
        ],
        bed,
    ]
}

const FENCES: [[Vec2; 2]; 3] = [
    [Vec2::new(-324.75, 457.2), Vec2::new(-324.75, 459.0)],
    [Vec2::new(-324.75, 460.5), Vec2::new(-324.75, 462.5)],
    [Vec2::new(-324.75, 457.0), Vec2::new(-313.6, 457.0)],
];

pub fn build(m: &mut Model) {
    let [foot, head] = STEPS;
    steps(
        m,
        foot,
        head,
        1.25,
        [map::ground(foot), map::ground(head)],
        Mat::RedBrick,
    );
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::RedPaver, &PLAZA, 1);
    s.lay(tile, Mat::RedPaver, &rect(WALK), 1);
    for lawn in LAWNS {
        s.lay(tile, Mat::Lawn, &rect(lawn), 1);
    }
    s.lay(tile, Mat::Lawn, &rect(SQUARE), 2);
    s.lay(tile, Mat::Lawn, &rect(STRIP), 1);
    s.lay(tile, Mat::Lawn, &rect([-322.7, 482.65, -320.4, 483.15]), 1);
    s.lay(tile, Mat::Mulch, &BED, 1);
}

fn bush(s: &mut Scene, at: Vec2, size: f32) {
    s.tinted(0x6d2329, |batch| {
        batch.tuft(outdoors::up(at, size * 0.7), Vec3::new(size, size * 0.9, size))
    });
}

pub fn draw(s: &mut Scene) {
    for line in edges() {
        for (a, b) in outdoors::pieces(&line, 1.5) {
            let along = (b - a).normalize();
            let y = (map::ground(a) + map::ground(b)) / 2.0;
            let middle = (a + b) / 2.0;
            block(
                s,
                BRICK,
                Vec3::new(middle.x, y + 0.02, middle.y),
                Vec3::new(along.x, 0.0, along.y),
                Vec3::new(a.distance(b) + 0.14, 0.4, 0.15),
            );
        }
    }
    for (i, [x0, z0, x1, z1]) in WALLS.into_iter().enumerate() {
        let high = [x0 - 0.5, x1 + 0.5]
            .map(|x| map::ground(Vec2::new(x, (z0 + z1) / 2.0)))
            .into_iter()
            .fold(f32::MIN, f32::max);
        cube(
            s,
            BRICK,
            [x0, x1],
            [FOOT - 0.5, high + if i < 2 { 0.3 } else { 0.5 }],
            [z0, z1],
        );
    }
    for line in FENCES {
        fence(s, &line, 1.2, (0.13, 0.016), Mat::Metal);
    }
    for (at, out) in BENCHES {
        bench(s, at, out, Mat::Pine);
    }
    // Round shrubs against the wall, a hedge along the north fence, and four in the plaza's bed.
    for i in 0..13 {
        shrub(
            s,
            Vec2::new(-323.3, 467.3 + 1.13 * i as f32),
            0.36 + 0.05 * (i % 3) as f32,
            Mat::DarkLeaf,
        );
    }
    for i in 0..10 {
        shrub(s, Vec2::new(-324.1 + 1.12 * i as f32, 457.6), 0.5, Mat::DarkLeaf);
    }
    for i in 0..4 {
        shrub(s, Vec2::new(-306.9 + 0.85 * i as f32, 457.75), 0.35, Mat::DarkLeaf);
    }
    for z in [458.4, 461.1] {
        bush(s, Vec2::new(-312.8, z), 0.55);
    }
    bush(s, Vec2::new(-322.7, 485.9), 0.85);
    for [x, z] in [[-322.9, 488.7], [-322.6, 487.0]] {
        shrub(s, Vec2::new(x, z), 0.4, Mat::DarkLeaf);
    }
    let y = map::ground(Vec2::new(-322.8, 487.8));
    cube(s, C(0xc9c6b8), [BOX[0], BOX[2]], [y - 0.2, y + 1.45], [BOX[1], BOX[3]]);
    cube(
        s,
        C(0xb5b2a4),
        [BOX[0] - 0.03, BOX[2] + 0.03],
        [y + 1.45, y + 1.5],
        [BOX[1] - 0.03, BOX[3] + 0.03],
    );
    let y = map::ground(BIN);
    lathe(
        s,
        C(0x5a4438),
        BIN.into(),
        &[
            (y - 0.1, 0.27),
            (y + 0.8, 0.29),
            (y + 0.82, 0.32),
            (y + 0.95, 0.32),
            (y + 1.1, 0.2),
        ],
        12,
        0.0,
    );
}
