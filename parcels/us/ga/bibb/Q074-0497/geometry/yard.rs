//! The yard with its artificial lawn and things to play on, the walks and walls on both streets, and the car park of
//! 904 to 922 Washington Avenue.

use super::*;
use crate::city::world::{
    lot,
    outdoors::{self, up},
};

/// What lies on the ground, each over the ones before it, and whether trees are left out there.
const GROUNDS: &[(Mat, &[[f32; 2]], bool)] = &[
    (
        Mat::Concrete,
        &[
            [13.6, 18.3],
            [61.3, 18.3],
            [61.3, 32.2],
            [53.5, 32.2],
            [53.5, 38.6],
            [56.8, 38.6],
            [56.8, 53.4],
            [43.0, 53.4],
            [43.0, 56.4],
            [-4.0, 56.4],
            [-4.9, 52.3],
            [-0.9, 52.3],
            [-0.9, 48.9],
            [5.4, 48.9],
            [5.4, 42.3],
            [13.6, 42.3],
        ],
        true,
    ),
    // The end of the drive beside the school, and the asphalt from there along the wing.
    (
        Mat::Concrete,
        &[[-4.9, 42.3], [5.4, 42.3], [5.4, 48.6], [-4.9, 48.6]],
        true,
    ),
    (
        Mat::Asphalt,
        &[[0.0, 2.4], [WEST_WALL, 2.4], [WEST_WALL, 42.3], [0.0, 42.3]],
        true,
    ),
    (
        Mat::Green,
        &[
            [26.0, 49.5],
            [23.4, 48.6],
            [22.2, 46.2],
            [22.0, 31.5],
            [23.0, 29.6],
            [25.6, 27.8],
            [27.2, 25.2],
            [28.0, 21.5],
            [47.5, 21.5],
            [47.5, 29.5],
            [43.8, 29.5],
            [43.8, 49.5],
        ],
        true,
    ),
    (
        Mat::Slate,
        &[
            [47.7, 21.5],
            [57.0, 21.5],
            [57.0, 29.6],
            [54.0, 29.7],
            [54.0, 32.1],
            [53.4, 32.2],
            [53.4, 35.5],
            [44.0, 35.5],
            [44.0, 29.7],
            [47.7, 29.7],
        ],
        true,
    ),
    (
        Mat::Slate,
        &[[44.0, 41.8], [52.0, 41.8], [52.0, 50.0], [44.0, 50.0]],
        true,
    ),
    (
        Mat::Mulch,
        &[
            [18.6, 52.6],
            [18.9, 51.6],
            [20.2, 51.1],
            [22.1, 51.1],
            [23.4, 51.6],
            [23.7, 52.6],
        ],
        true,
    ),
    (Mat::Mulch, &[[1.4, 52.7], [1.8, 51.7], [6.4, 51.7], [6.8, 52.7]], true),
    (
        Mat::Mulch,
        &[[34.9, 52.6], [35.3, 51.6], [40.0, 51.6], [40.4, 52.6]],
        true,
    ),
    // High Street: lawns, mulch round the main stair, the walk along the wing with its beds of red paving, and the terrace.
    (
        Mat::Lawn,
        &[
            [-0.5, -8.2],
            [43.0, -8.5],
            [43.0, -3.0],
            [20.3, -3.0],
            [20.3, -2.4],
            [0.2, -2.4],
            [-0.5, -1.0],
        ],
        false,
    ),
    (
        Mat::Mulch,
        &[[10.5, -8.1], [15.7, -8.1], [15.7, -3.0], [10.5, -4.2]],
        false,
    ),
    (
        Mat::Mulch,
        &[[18.9, -8.1], [25.5, -8.1], [28.0, -5.2], [25.5, -3.0], [18.9, -3.0]],
        false,
    ),
    (
        Mat::Lawn,
        &[[45.9, -8.7], [70.2, -9.5], [70.2, -3.0], [45.9, -3.0]],
        false,
    ),
    (
        Mat::Lawn,
        &[[73.2, -10.0], [85.3, -10.0], [85.3, -8.0], [73.2, -8.0]],
        false,
    ),
    (
        Mat::Concrete,
        &[[20.2, -3.0], [69.7, -3.0], [69.7, -0.3], [20.2, -0.3]],
        true,
    ),
    (
        Mat::Concrete,
        &[[15.8, -5.9], [18.8, -5.9], [18.8, -2.4], [15.8, -2.4]],
        true,
    ),
    (
        Mat::RedPaver,
        &[[35.0, -2.95], [39.0, -2.95], [39.0, -0.35], [35.0, -0.35]],
        true,
    ),
    (
        Mat::RedPaver,
        &[[39.8, -2.95], [44.0, -2.95], [44.0, -0.35], [39.8, -0.35]],
        true,
    ),
    (
        Mat::RedPaver,
        &[[45.0, -2.95], [49.0, -2.95], [49.0, -0.35], [45.0, -0.35]],
        true,
    ),
    (
        Mat::RedPaver,
        &[[49.7, -2.95], [53.8, -2.95], [53.8, -0.35], [49.7, -0.35]],
        true,
    ),
    (
        Mat::Concrete,
        &[[43.1, -9.0], [45.7, -9.0], [45.7, -3.0], [43.1, -3.0]],
        true,
    ),
    (
        Mat::Concrete,
        &[
            [70.3, -10.4],
            [73.1, -10.4],
            [73.1, -7.9],
            [85.3, -7.9],
            [85.3, -3.3],
            [70.3, -3.3],
        ],
        true,
    ),
    // Washington Avenue: the strip before the gym, the walk at its western end, and the car park.
    (
        Mat::Lawn,
        &[
            [-13.5, 90.1],
            [-13.5, 67.5],
            [-7.0, 67.5],
            [-7.0, 88.1],
            [6.4, 88.1],
            [6.4, 85.4],
            [36.8, 85.4],
            [36.8, 87.3],
            [47.1, 87.3],
            [47.8, 88.4],
            [86.0, 88.3],
            [62.0, 89.6],
            [57.0, 90.1],
        ],
        false,
    ),
    (
        Mat::Concrete,
        &[[-13.5, 75.4], [-7.0, 75.4], [-7.0, 78.0], [-13.5, 78.0]],
        true,
    ),
    (
        Mat::Asphalt,
        &[
            [47.9, 53.6],
            [57.6, 53.6],
            [57.6, 47.0],
            [82.4, 47.0],
            [86.0, 51.0],
            [86.0, 88.2],
            [47.9, 88.2],
        ],
        true,
    ),
];

/// The rows of stalls in the car park: from and to along `u`. The lines are 2.7 m apart.
const ROWS: [[f32; 2]; 4] = [[48.5, 54.0], [61.3, 66.7], [66.9, 72.4], [80.4, 85.6]];

/// Low brick walls that hold the ground over the pavements.
const WALLS: &[&[[f32; 2]]] = &[
    &[[-0.6, -8.4], [15.6, -8.3]],
    &[[19.0, -8.3], [42.9, -8.7]],
    &[[45.9, -8.9], [70.2, -9.7]],
    &[[73.3, -10.2], [85.5, -10.2], [85.5, -3.4]],
    &[[-13.6, 90.35], [57.0, 90.3], [62.0, 89.8], [86.0, 88.5]],
];
/// The iron fence on the wall along the car park, and the one behind the wall before the gym.
const FENCES: &[[[f32; 2]; 2]] = &[
    [[62.0, 89.4], [86.0, 88.1]],
    [[26.5, 88.6], [46.5, 88.6]],
    [[8.0, 88.6], [18.0, 88.6]],
];
/// The end of the drive: the brick wall that holds it up, 0.6 m over the yard, and the dark fence from there to the wing.
const END: [[f32; 2]; 2] = [[-0.9, 48.75], [5.3, 48.75]];
const DARK_FENCE: [[f32; 2]; 2] = [[5.4, 48.75], [5.4, 42.35]];
/// The high brick wall along the western side of the drive's end: its line, how thick it is, and its top.
const HIGH_WALL: [[f32; 2]; 2] = [[-5.8, 39.8], [-5.6, 48.3]];
const HIGH_THICK: f32 = 0.4;
const HIGH_TOP: f32 = 34.4;
/// Square grates in the concrete.
const GRATES: [[f32; 2]; 2] = [[-2.3, 54.5], [1.5, 51.1]];

const HEDGES: [[f32; 2]; 2] = [[28.0, 34.0], [54.6, 68.6]];
/// Benches in the yard and on the eastern terrace, a table for a picnic, bins, and the pole of the flag.
const BENCHES: [([f32; 2], [f32; 2]); 5] = [
    ([57.7, 19.2], [0.0, 1.0]),
    ([30.5, 19.0], [0.0, 1.0]),
    ([78.0, -5.0], [0.0, -1.0]),
    ([75.6, -7.0], [0.0, -1.0]),
    ([80.4, -7.0], [0.0, -1.0]),
];
const TABLE: [f32; 2] = [15.0, 51.0];
const BINS: [[f32; 2]; 2] = [[29.0, 52.4], [82.3, -4.4]];
const FLAG: [f32; 2] = [1.6, -5.4];
const SIGN: [f32; 4] = [25.8, -4.5, 28.2, -3.9];
const HOOP: [f32; 2] = [14.6, 47.0];
/// Blue cloths: two square ones on a pole each, and two three-cornered ones in the corners.
const SHADES: [([f32; 2], f32); 2] = [([17.9, 35.7], 2.2), ([49.2, 38.7], 2.3)];
const SAILS: [[[f32; 3]; 3]; 2] = [
    [[13.8, 34.6, 26.6], [13.8, 34.6, 18.5], [19.2, 33.9, 18.5]],
    [[61.1, 34.6, 30.8], [61.1, 34.6, 21.2], [55.2, 33.9, 31.9]],
];
/// Roofs of ribbed metal over the walks: their plans and undersides, and their posts.
const ROOFS: [([f32; 4], f32); 5] = [
    ([43.0, 50.4, 46.0, 57.0], 34.15),
    ([46.0, 50.3, 57.5, 53.0], 34.15),
    ([55.4, 47.0, 57.5, 50.3], 34.15),
    ([84.95, -1.0, 87.0, 12.0], 34.3),
    ([13.65, 27.0, 15.4, 30.0], 34.4),
];
const POSTS: [[f32; 2]; 9] = [
    [43.2, 50.6],
    [45.8, 50.6],
    [50.0, 50.5],
    [54.5, 50.5],
    [50.0, 52.8],
    [54.5, 52.8],
    [86.8, -0.8],
    [86.8, 5.5],
    [86.8, 11.8],
];
/// The white shed beside the western wing, and the small brick house at the end of the drive, with its eaves and the top of its roof.
const SHED: [f32; 4] = [11.65, 39.2, 13.9, 42.2];
const HOUSE: [f32; 4] = [-5.0, 48.3, -0.9, 52.3];
const HOUSE_TOP: [f32; 2] = [34.65, 35.1];
/// Raised beds beside it.
const BEDS: [[f32; 4]; 2] = [[-0.2, 49.2, 1.3, 50.2], [3.1, 49.2, 4.5, 50.4]];
/// Frames to climb on: the middle of a deck, half its side, and which way its slide goes.
const FRAMES: [([f32; 2], f32, [f32; 2]); 2] = [([54.4, 26.6], 1.1, [-1.0, 0.0]), ([49.6, 46.4], 0.95, [0.0, -1.0])];
const DECK: f32 = 1.5;
const SLIDE: f32 = 2.9;
const ARCH: [f32; 2] = [47.4, 33.3];

fn points(line: &[[f32; 2]]) -> Vec<Vec2> {
    line.iter().map(|&[u, v]| SITE.at(u, v)).collect()
}

fn world(line: &[[f32; 2]]) -> Vec<[f32; 2]> {
    points(line).into_iter().map(Into::into).collect()
}

pub fn ground(s: &mut Scene, tile: IVec2) {
    for (i, (mat, outline, _)) in GROUNDS.iter().enumerate() {
        s.lay(tile, *mat, &SITE.outline(outline), 1 + i as i32);
    }
    let layer = 1 + GROUNDS.len() as i32;
    for [from, to] in ROWS {
        for i in 0..13 {
            let v = 54.6 + 2.7 * i as f32;
            s.lay(tile, Mat::WhitePaint, &SITE.plan([from, v - 0.05, to, v + 0.05]), layer);
        }
    }
    s.lay(tile, Mat::WhitePaint, &SITE.plan([66.75, 54.6, 66.85, 87.0]), layer);
    for [u, v] in GRATES {
        s.lay(
            tile,
            Mat::Slate,
            &SITE.plan([u - 0.28, v - 0.28, u + 0.28, v + 0.28]),
            layer,
        );
    }
    // The white edge between the lawn and the soft tiles.
    s.lay(tile, Mat::WhitePaint, &SITE.plan([43.75, 29.5, 43.95, 49.6]), layer);
}

pub fn build(m: &mut Model) {
    for (plan, y) in ROOFS {
        m.show(Mat::Steel, SITE.plan(plan), y, y + 0.14);
        let [u0, v0, u1, v1] = plan;
        // Ribs across the short side.
        let long = v1 - v0 > u1 - u0;
        let count = ((v1 - v0).max(u1 - u0) / 0.45) as usize;
        for i in 0..count {
            let t = (i as f32 + 0.5) * 0.45;
            let rib = if long {
                [u0, v0 + t - 0.05, u1, v0 + t + 0.05]
            } else {
                [u0 + t - 0.05, v0, u0 + t + 0.05, v1]
            };
            m.show(Mat::Roof, SITE.plan(rib), y + 0.14, y + 0.2);
        }
    }
    for [u, v] in POSTS {
        let foot = map::ground(SITE.at(u, v)) - 0.3;
        m.solid(
            Mat::Steel,
            SITE.plan([u - 0.06, v - 0.06, u + 0.06, v + 0.06]),
            foot,
            34.3,
        );
    }
    let base = |plan: [f32; 4]| map::ground(SITE.at((plan[0] + plan[2]) / 2.0, (plan[1] + plan[3]) / 2.0));
    m.solid(Mat::Trim, SITE.plan(SHED), base(SHED) - 0.5, base(SHED) + 2.1);
    m.solid(Mat::RedBrick, SITE.plan(HOUSE), base(HOUSE) - 1.0, HOUSE_TOP[0]);
    m.solid(
        Mat::OrangeBrick,
        Model::band(
            SITE.at(HIGH_WALL[0][0], HIGH_WALL[0][1]),
            SITE.at(HIGH_WALL[1][0], HIGH_WALL[1][1]),
            HIGH_THICK,
        ),
        30.5,
        HIGH_TOP,
    );
    for bed in BEDS {
        m.solid(Mat::Pine, SITE.plan(bed), base(bed) - 0.3, base(bed) + 0.45);
        let [u0, v0, u1, v1] = bed;
        m.show(
            Mat::Mulch,
            SITE.plan([u0 + 0.06, v0 + 0.06, u1 - 0.06, v1 - 0.06]),
            base(bed) + 0.3,
            base(bed) + 0.47,
        );
    }
    m.solid(Mat::OrangeBrick, SITE.plan(SIGN), base(SIGN) - 0.6, base(SIGN) + 1.55);
    let [u0, v0, u1, v1] = SIGN;
    m.show(
        Mat::Cream,
        SITE.plan([u0 - 0.06, v0 - 0.06, u1 + 0.06, v1 + 0.06]),
        base(SIGN) + 1.55,
        base(SIGN) + 1.67,
    );
}

fn shrubs([from, to]: [f32; 2]) -> impl Iterator<Item = Vec2> {
    let count = ((to - from) / 1.3).round() as usize;
    (0..=count).map(move |i| SITE.at(from + (to - from) * i as f32 / count as f32, -3.65))
}

pub fn draw(s: &mut Scene) {
    fire_connection(s);
    for line in WALLS {
        lot::retaining(s, Mat::OrangeBrick, &world(line), 0.3, 0.2);
    }
    for line in FENCES {
        outdoors::fence(s, &points(line), 1.15, (0.14, 0.018), Mat::Metal);
    }
    lot::retaining(s, Mat::OrangeBrick, &world(&END), 0.4, 0.15);
    outdoors::fence(s, &points(&DARK_FENCE), 1.15, (0.14, 0.018), Mat::Metal);
    for hedge in HEDGES {
        for p in shrubs(hedge) {
            outdoors::shrub(s, p, 0.52, Mat::DarkLeaf);
        }
    }
    for (i, (at, out)) in BENCHES.into_iter().enumerate() {
        outdoors::bench(
            s,
            SITE.at(at[0], at[1]),
            way(out[0], out[1]),
            if i < 2 { Mat::PaintGrey } else { Mat::BrownShingle },
        );
    }
    table(s);
    for [u, v] in BINS {
        let p = SITE.at(u, v);
        let y = map::ground(p);
        lathe(
            s,
            DARK,
            p.into(),
            &[(y - 0.1, 0.27), (y + 0.8, 0.29), (y + 0.86, 0.32), (y + 1.02, 0.2)],
            12,
            0.0,
        );
    }
    let p = SITE.at(FLAG[0], FLAG[1]);
    let y = map::ground(p);
    lathe(s, STEEL, p.into(), &[(y - 0.2, 0.07), (y + 8.5, 0.035)], 8, 0.0);
    lathe(
        s,
        C(0xd8b04a),
        p.into(),
        &[(y + 8.5, 0.02), (y + 8.58, 0.07), (y + 8.66, 0.02)],
        8,
        0.0,
    );
    // The flag of the United States, plain: blue in its corner, red and white stripes.
    let f = SITE.facing(FLAG[1]);
    for i in 0..7 {
        slab(
            s,
            if i % 2 == 0 { C(0xa82a32) } else { C(0xf0eeea) },
            f,
            [FLAG[0] + 0.06, FLAG[0] + 1.5],
            [y + 7.4 + 0.13 * i as f32, y + 7.53 + 0.13 * i as f32],
            [-0.01, 0.01],
        );
    }
    slab(
        s,
        BLUE,
        f,
        [FLAG[0] + 0.05, FLAG[0] + 0.65],
        [y + 7.8, y + 8.32],
        [-0.015, 0.015],
    );
    // The dark board on the sign.
    let [u0, v0, u1, _] = SIGN;
    let foot = map::ground(SITE.at(27.0, -4.2));
    let f = SITE.facing(v0);
    slab(
        s,
        STONE,
        f,
        [u0 + 0.25, u1 - 0.25],
        [foot + 0.45, foot + 1.45],
        [0.0, 0.03],
    );
    slab(
        s,
        DARK,
        f,
        [u0 + 0.32, u1 - 0.32],
        [foot + 0.52, foot + 1.2],
        [0.0, 0.04],
    );
    s.letters(
        Mat::Charcoal,
        "ST JOSEPH'S SCHOOL",
        f.p(27.0, foot + 1.32, 0.045),
        f.right,
        f.out,
        0.013,
    );
    // The roof and the door of the shed.
    let [u0, v0, u1, v1] = SHED;
    let y = map::ground(SITE.at((u0 + u1) / 2.0, (v0 + v1) / 2.0)) + 2.1;
    SITE.gable(s, [M(Mat::Trim); 3], SHED, true, [y, y + 0.6], 0.15);
    slab(
        s,
        C(0xc9ccca),
        SITE.facing(v0),
        [(u0 + u1) / 2.0 - 0.45, (u0 + u1) / 2.0 + 0.45],
        [y - 2.05, y - 0.15],
        [0.0, 0.03],
    );
    // The hipped roof of the small house, and its door on the yard. Where the door is, is a guess.
    let [u0, v0, u1, v1] = HOUSE;
    let (u, v) = ((u0 + u1) / 2.0, (v0 + v1) / 2.0);
    SITE.hip(
        s,
        M(Mat::Shingle),
        [u0 - 0.2, v0 - 0.2, u1 + 0.2, v1 + 0.2],
        [u - 0.15, v - 0.1, u + 0.15, v + 0.1],
        HOUSE_TOP,
    );
    let foot = map::ground(SITE.at(u1 + 0.3, v + 0.6));
    slab(
        s,
        C(0x5b4334),
        SITE.right(u1),
        [v + 0.15, v + 1.05],
        [foot, foot + 2.05],
        [0.0, 0.03],
    );
    shades(s);
    for (i, (at, half, slide)) in FRAMES.into_iter().enumerate() {
        frame(s, at, half, slide, i == 0);
    }
    basket(s);
    // An arch of bars, as a ladder that is bent over.
    let y = map::ground(SITE.at(ARCH[0], ARCH[1]));
    for side in [-0.42, 0.42] {
        let f = SITE.right(ARCH[0] + side);
        let line = circle(ARCH[1], y + 0.6, 1.3, 0.0, std::f32::consts::PI, 12);
        for pair in line.windows(2) {
            bar(s, BLUE, f, pair[0], pair[1], 0.05, [-0.025, 0.025]);
        }
        for v in [ARCH[1] - 1.3, ARCH[1] + 1.3] {
            bar(s, BLUE, f, [v, y - 0.1], [v, y + 0.62], 0.05, [-0.025, 0.025]);
        }
        if side < 0.0 {
            for [v, h] in line {
                SITE.cuboid(
                    s,
                    BLUE,
                    [ARCH[0] - 0.42, ARCH[0] + 0.42],
                    [h - 0.02, h + 0.02],
                    [v - 0.02, v + 0.02],
                );
            }
        }
    }
}

fn table(s: &mut Scene) {
    let [u, v] = TABLE;
    let y = map::ground(SITE.at(u, v));
    SITE.cuboid(s, STEEL, [u - 0.9, u + 0.9], [y + 0.71, y + 0.76], [v - 0.37, v + 0.37]);
    for side in [-0.68, 0.68] {
        SITE.cuboid(
            s,
            STEEL,
            [u - 0.9, u + 0.9],
            [y + 0.42, y + 0.46],
            [v + side - 0.13, v + side + 0.13],
        );
    }
    for x in [-0.6, 0.6] {
        SITE.cuboid(
            s,
            DARK,
            [u + x - 0.03, u + x + 0.03],
            [y, y + 0.71],
            [v - 0.03, v + 0.03],
        );
        SITE.cuboid(
            s,
            DARK,
            [u + x - 0.03, u + x + 0.03],
            [y + 0.36, y + 0.42],
            [v - 0.78, v + 0.78],
        );
    }
}

fn shades(s: &mut Scene) {
    let cloth = C(0x2f57b8);
    for ([u, v], half) in SHADES {
        let y = map::ground(SITE.at(u, v));
        lathe(
            s,
            STEEL,
            SITE.at(u, v).into(),
            &[(y - 0.2, 0.08), (y + 3.75, 0.06)],
            10,
            0.0,
        );
        let corners = [
            [u - half, v - half],
            [u + half, v - half],
            [u + half, v + half],
            [u - half, v + half],
        ];
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            SITE.slope(
                s,
                [cloth, cloth],
                &[[a[0], y + 2.7, a[1]], [b[0], y + 2.7, b[1]], [u, y + 3.8, v]],
            );
        }
    }
    for sail in SAILS {
        SITE.slope(s, [cloth, cloth], &sail);
    }
}

/// A frame to climb on: blue posts, a deck with a small roof, and a slide.
fn frame(s: &mut Scene, [u, v]: [f32; 2], half: f32, slide: [f32; 2], tall: bool) {
    let y = map::ground(SITE.at(u, v));
    let yellow = C(0xe3b52a);
    let top = y + if tall { 3.1 } else { 2.8 };
    for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (x, z) = (u + a * half, v + b * half);
        SITE.cuboid(s, BLUE, [x - 0.05, x + 0.05], [y - 0.1, top], [z - 0.05, z + 0.05]);
    }
    SITE.cuboid(
        s,
        C(0x5a5f66),
        [u - half, u + half],
        [y + DECK - 0.08, y + DECK],
        [v - half, v + half],
    );
    // Rails round the deck, open where the slide begins, and a net of ropes under it.
    for (a, b) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
        if [a, b] == slide {
            continue;
        }
        let (f, m) = SITE.between(
            if b == 0.0 {
                [u + a * half, v - half]
            } else {
                [u - half, v + b * half]
            },
            if b == 0.0 {
                [u + a * half, v + half]
            } else {
                [u + half, v + b * half]
            },
        );
        for h in [0.35, 0.85] {
            slab(
                s,
                BLUE,
                f,
                [-m, m],
                [y + DECK + h, y + DECK + h + 0.05],
                [-0.025, 0.025],
            );
        }
        for i in 1..6 {
            let x = -m + 2.0 * m * i as f32 / 6.0;
            slab(
                s,
                DARK,
                f,
                [x - 0.012, x + 0.012],
                [y, y + DECK - 0.08],
                [-0.012, 0.012],
            );
        }
        for i in 1..4 {
            let h = y + (DECK - 0.08) * i as f32 / 4.0;
            slab(s, DARK, f, [-m, m], [h - 0.012, h + 0.012], [-0.014, 0.014]);
        }
    }
    // A small pointed roof.
    for i in 0..4 {
        let corner =
            |i: usize| [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]][i % 4].map(|x: f32| x * (half + 0.12));
        let (a, b) = (corner(i), corner(i + 1));
        SITE.slope(
            s,
            [if tall { yellow } else { BLUE }, yellow],
            &[[u + a[0], top, v + a[1]], [u + b[0], top, v + b[1]], [u, top + 0.75, v]],
        );
    }
    let (out, side) = (Vec2::from(slide), Vec2::from(slide).perp());
    let at = |d: f32, h: f32, x: f32| {
        let p = Vec2::new(u, v) + out * (half + d) + side * x;
        [p.x, y + h, p.y]
    };
    let red = C(0xc4262c);
    let line = [(0.0, DECK), (0.35, DECK - 0.05), (2.2, 0.38), (SLIDE, 0.3)];
    for pair in line.windows(2) {
        let ((a, ya), (b, yb)) = (pair[0], pair[1]);
        SITE.slope(
            s,
            [red, red],
            &[at(a, ya, -0.28), at(b, yb, -0.28), at(b, yb, 0.28), at(a, ya, 0.28)],
        );
        for x in [-0.3, 0.3] {
            for toward in [1.0, -1.0] {
                let corners = [
                    at(a, ya - 0.05, x),
                    at(b, yb - 0.05, x),
                    at(b, yb + 0.17, x),
                    at(a, ya + 0.17, x),
                ]
                .map(|[u, y, v]| SITE.p3(u, y, v));
                sheet3(s, red, &corners, corners[0] + SITE.turned(side) * toward * 50.0);
            }
        }
    }
    let foot = at(SLIDE - 0.2, 0.0, 0.0);
    SITE.cuboid(
        s,
        BLUE,
        [foot[0] - 0.05, foot[0] + 0.05],
        [y - 0.1, y + 0.28],
        [foot[2] - 0.05, foot[2] + 0.05],
    );
}

fn basket(s: &mut Scene) {
    let [u, v] = HOOP;
    let p = SITE.at(u, v);
    let y = up(p, 0.0).y;
    let f = SITE.right(u + 0.75);
    SITE.cuboid(s, DARK, [u - 0.06, u + 0.06], [y - 0.1, y + 3.2], [v - 0.06, v + 0.06]);
    SITE.cuboid(s, DARK, [u, u + 0.75], [y + 3.1, y + 3.2], [v - 0.05, v + 0.05]);
    slab(
        s,
        C(0xeef0f0),
        f,
        [v - 0.7, v + 0.7],
        [y + 2.9, y + 3.85],
        [-0.02, 0.02],
    );
    slab(s, C(0xc4262c), f, [v - 0.3, v + 0.3], [y + 3.1, y + 3.5], [0.0, 0.025]);
    let ring = SITE.at(u + 1.15, v);
    lathe(
        s,
        C(0xd9532a),
        ring.into(),
        &[(y + 3.03, 0.21), (y + 3.03, 0.245), (y + 3.05, 0.245), (y + 3.05, 0.21)],
        14,
        0.0,
    );
}

/// Photos 7472–73. On the Washington wall below the small two-by-two window, with the red upright in the yard.
/// The survey gives the wall line. Offset along it and fitting sizes are estimates (notes/walk-030.md).
fn fire_connection(s: &mut Scene) {
    let u = 44.7;
    let [a, b, ..] = WALLS[4] else { unreachable!() };
    let v = a[1] + (b[1] - a[1]) * (u - a[0]) / (b[0] - a[0]);
    let top = map::ground(SITE.at(u, v - 1.3)).max(map::ground(SITE.at(u, v + 1.3))) + 0.2;
    let f = SITE.behind(v).moved(-u, top, 0.15);
    slab(
        s,
        M(Mat::WhitePaint),
        f,
        [-0.19, 0.19],
        [-0.32, -0.08],
        [-0.02, 0.012],
    );
    s.letters(
        Mat::Maroon,
        "FDC",
        f.p(0., -0.2, 0.016),
        f.right,
        f.out,
        0.018,
    );
    let metal = M(Mat::Metal);
    for (x, r, depth) in [
        (0., 0.114, 0.04),
        (-0.069, 0.062, 0.133),
        (0.069, 0.062, 0.133),
    ] {
        let ring = circle(x, -0.475, r, 0., std::f32::consts::TAU, 12);
        prism(s, metal, f, &ring[..12], [-0.01, depth]);
        if x != 0. {
            slab(
                s,
                M(Mat::Charcoal),
                f,
                [x - 0.025, x + 0.025],
                [-0.5, -0.45],
                [depth, depth + 0.022],
            );
        }
    }
    let post = SITE.at(u - 0.55, v - 0.78);
    let y = map::ground(post);
    lathe(
        s,
        C(0xa52d24),
        post.into(),
        &[
            (y - 0.2, 0.06),
            (y + 0.87, 0.06),
            (y + 0.9, 0.092),
            (y + 1.14, 0.092),
            (y + 1.17, 0.04),
        ],
        10,
        0.,
    );
}
