//! The ramp beside the porch, the name board, the pots and shrubs, and the paved yard behind.

use glam::IVec2;

use super::*;

/// The ramp goes along the front from the porch to a landing, and back towards the street.
const LANDING: f32 = 27.35;
const FAR_END: f32 = 11.4;
const NEAR_END: f32 = 7.2;
const UPPER: f32 = -1.1;
const LOWER: f32 = -2.6;
const WIDE: f32 = 1.2;
/// The brick edges of the ramp: from and to, and their tops.
const EDGES: [([f32; 4], f32); 4] = [
    ([PORCH[2], -1.95, FAR_END, -1.75], FLOOR + 0.1),
    ([U1 + 0.01, -0.5, 13.0, -0.3], LANDING + 0.15),
    ([12.8, -3.4, 13.0, -0.5], LANDING + 0.15),
    ([NEAR_END, -3.4, 12.8, -3.2], LANDING + 0.1),
];
const BOARD: [f32; 2] = [-2.95, -3.15];
const POTS: [f32; 2] = [MIDDLE - 1.45, MIDDLE + 1.45];
const SHRUBS: [([f32; 2], f32); 6] = [
    ([-4.35, -3.2], 0.75),
    ([-1.6, -3.2], 0.75),
    ([-0.2, -3.65], 0.55),
    ([5.2, -3.65], 0.6),
    ([5.9, -3.6], 0.45),
    ([4.95, -4.05], 0.4),
];
/// The white board on a post by the drive, and the stump of a broken lamp beside it.
const DRIVE_BOARD: [f32; 2] = [-9.7, -1.1];
const STUMP: [f32; 2] = [-9.1, -1.2];
/// Three pale slabs in the yard, whose use is not known.
const SLABS: [([f32; 2], f32); 3] = [([-575.9, 328.1], 0.8), ([-574.9, 329.4], 1.2), ([-573.5, 330.9], 1.6)];

const YARD: &[[f32; 2]] = &[
    [-602.3, 322.8],
    [-585.3, 314.6],
    [-582.4, 319.0],
    [-566.3, 308.7],
    [-562.6, 321.0],
    [-563.6, 337.0],
    [-562.2, 341.6],
    [-566.1, 345.3],
    [-566.9, 348.0],
    [-568.2, 348.6],
    [-577.95, 329.0],
    [-590.75, 335.2],
    [-596.4, 334.2],
];

pub fn build(m: &mut Model) {
    let brick = Mat::RedPaver;
    m.ramp(
        SITE.at(PORCH[2], UPPER),
        SITE.at(FAR_END, UPPER),
        WIDE,
        FLOOR,
        LANDING,
        0.3,
        brick,
        brick,
    );
    m.floor(SITE.plan([FAR_END, -3.2, 12.8, -0.5]), LANDING, 0.4, brick, brick);
    let end = SITE.at(NEAR_END, LOWER);
    m.ramp(
        SITE.at(FAR_END, LOWER),
        end,
        WIDE,
        LANDING,
        map::ground(end) + 0.01,
        0.3,
        brick,
        brick,
    );
    for (plan, top) in EDGES {
        m.solid(Mat::RedBrick, SITE.plan(plan), 25.2, top);
    }
    for (at, wide) in SLABS {
        let y = map::ground(at.into());
        m.show(
            Mat::Concrete,
            outdoors::post_plan(at.into(), wide / 2.0),
            y - 0.2,
            y + 0.06,
        );
    }
}

/// The iron rails: from and to, with the heights of their feet.
fn rails() -> [[[f32; 3]; 2]; 4] {
    let low = LANDING + 0.1;
    [
        [
            [PORCH[2] + 0.1, FLOOR + 0.1, -1.85],
            [FAR_END - 0.05, FLOOR + 0.1, -1.85],
        ],
        [[U1 + 0.1, LANDING + 0.15, -0.4], [12.85, LANDING + 0.15, -0.4]],
        [[12.9, LANDING + 0.15, -0.45], [12.9, LANDING + 0.15, -3.25]],
        [[12.85, low, -3.3], [NEAR_END + 0.05, low, -3.3]],
    ]
}

pub fn draw(s: &mut Scene) {
    for line in rails() {
        iron_rail(s, &SITE, &line);
    }
    iron_rail(
        s,
        &SITE,
        &[[PORCH[2] + 0.02, FLOOR, -2.47], [PORCH[2] + 0.02, FLOOR, -1.95]],
    );
    for ([u, v], size) in SHRUBS {
        outdoors::shrub(s, SITE.at(u, v), size, Mat::DarkLeaf);
    }
    for u in POTS {
        let p = SITE.at(u, -0.75);
        lathe(
            s,
            C(0xe4e2da),
            [p.x, p.y],
            &[
                (FLOOR, 0.13),
                (FLOOR + 0.42, 0.21),
                (FLOOR + 0.46, 0.23),
                (FLOOR + 0.5, 0.2),
            ],
            12,
            0.0,
        );
        lathe(
            s,
            M(Mat::DarkLeaf),
            [p.x, p.y],
            &[(FLOOR + 0.48, 0.12), (FLOOR + 0.75, 0.22), (FLOOR + 1.9, 0.02)],
            9,
            0.0,
        );
    }
    by_the_drive(s);
    // The name board, black on two pointed posts.
    let ground = map::ground(SITE.at(BOARD[0], BOARD[1]));
    let f = SITE.facing(BOARD[1]);
    let black = C(0x1b1b1d);
    for side in [-0.62, 0.62] {
        let p = SITE.at(BOARD[0] + side, BOARD[1]);
        SITE.cuboid(
            s,
            black,
            [BOARD[0] + side - 0.04, BOARD[0] + side + 0.04],
            [ground - 0.3, ground + 1.5],
            [BOARD[1] - 0.04, BOARD[1] + 0.04],
        );
        lathe(
            s,
            black,
            [p.x, p.y],
            &[(ground + 1.5, 0.06), (ground + 1.6, 0.005)],
            4,
            0.0,
        );
    }
    slab(
        s,
        black,
        f,
        [BOARD[0] - 0.58, BOARD[0] + 0.58],
        [ground + 0.62, ground + 1.35],
        [-0.03, 0.03],
    );
    for (i, (word, pixel)) in [
        ("WASHINGTON AVENUE", 0.0095),
        ("PRESBYTERIAN", 0.0105),
        ("CHURCH", 0.0105),
    ]
    .into_iter()
    .enumerate()
    {
        s.letters(
            Mat::Trim,
            word,
            f.p(BOARD[0], ground + 1.2 - i as f32 * 0.17, 0.034),
            f.right,
            f.out,
            pixel,
        );
    }
}

/// The board and the stump, where the drive to the yard begins.
fn by_the_drive(s: &mut Scene) {
    let white = C(0xe9e8e2);
    let [u, v] = DRIVE_BOARD;
    let ground = map::ground(SITE.at(u, v));
    SITE.cuboid(
        s,
        white,
        [u - 0.045, u + 0.045],
        [ground - 0.3, ground + 1.7],
        [v - 0.045, v + 0.045],
    );
    let f = SITE.facing(v - 0.05);
    slab(
        s,
        white,
        f,
        [u - 0.38, u + 0.38],
        [ground + 0.95, ground + 1.6],
        [0.0, 0.03],
    );
    for (i, word) in ["939", "PRIVATE DRIVE", "NO PARKING"].into_iter().enumerate() {
        s.letters(
            Mat::Charcoal,
            word,
            f.p(u, ground + 1.45 - i as f32 * 0.18, 0.034),
            f.right,
            f.out,
            if i == 0 { 0.012 } else { 0.0075 },
        );
    }
    let p = SITE.at(STUMP[0], STUMP[1]);
    let ground = map::ground(p);
    lathe(
        s,
        C(0x1b1b1d),
        [p.x, p.y],
        &[
            (ground - 0.1, 0.11),
            (ground + 0.12, 0.1),
            (ground + 0.16, 0.05),
            (ground + 0.75, 0.04),
            (ground + 0.76, 0.0),
        ],
        8,
        0.0,
    );
}

pub fn lay(s: &mut Scene, tile: IVec2) {
    s.lay(tile, Mat::Asphalt, YARD, 1);
    s.lay(tile, Mat::Mulch, &SITE.plan([-5.0, -3.8, 0.7, -2.4]), 1);
    s.lay(tile, Mat::Mulch, &SITE.plan([4.5, -4.3, 7.0, -2.9]), 1);
}
