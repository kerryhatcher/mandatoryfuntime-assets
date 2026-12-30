//! The bar on the roof, the hall under its gable, and the roofs.

use super::*;

/// The hall: from and to along the front, its eaves and its ridge. The opening in its front, and that in its back.
const SIDES: [f32; 2] = [0.75, 4.75];
const ROOF: [f32; 2] = [7.2, 8.35];
const OPEN: [f32; 2] = [1.3, 4.2];
const THROUGH: [f32; 2] = [2.8, 4.1];
/// The bar: its long side and the short one towards the street.
const BAR: [[f32; 4]; 2] = [[4.85, 4.4, 5.45, HALL - 0.02], [5.45, 4.4, 7.4, 5.0]];
const BLUE: Mat = Mat::PaleBlue;
const WOOD: Mat = Mat::Paver;

/// Stools: where, and whether red or green.
const STOOLS: [[f32; 2]; 9] = [
    [4.5, 5.0],
    [4.5, 5.75],
    [4.5, 6.5],
    [4.5, 7.25],
    [4.5, 8.0],
    [4.5, 8.75],
    [5.5, 4.0],
    [6.2, 4.0],
    [6.9, 4.0],
];
/// Armchairs with striped cushions: where, and which way they look.
const CHAIRS: [([f32; 2], [f32; 2]); 5] = [
    ([1.0, 1.1], [0.0, 1.0]),
    ([2.1, 1.1], [0.0, 1.0]),
    ([0.65, 2.9], [1.0, 0.0]),
    ([5.6, 1.1], [0.0, 1.0]),
    ([6.9, 2.0], [-1.0, 0.0]),
];

pub fn build(m: &mut Model) {
    let w = WIDE - 0.28;
    let floor = |m: &mut Model, plan| m.floor(SITE.plan(plan), DECK, 0.3, Mat::Slate, Mat::Charcoal);
    floor(m, [0.0, 0.1, w, 19.6]);
    floor(m, [STAIR[1] + 0.02, 19.6, w, UPPER[1]]);
    floor(m, [0.28, UPPER[1], w, REAR]);
    // Joints between the boards.
    for i in 0..48 {
        let v = 0.3 + 0.2 * i as f32;
        show(
            m,
            Mat::Charcoal,
            [0.02, v - 0.008, w - 0.01, v + 0.008],
            [DECK - 0.01, DECK + 0.013],
        );
    }
    rail(m, [0.02, w], 0.3, DECK);
    // The neighbour's old brick on the west, and board walls round the hall and the bar.
    firm(m, Mat::TanBrick, [w, 0.12, WIDE, HALL], [3.06, 7.0]);
    firm(m, Mat::TanBrick, [w, HALL, WIDE, REAR], [3.06, 6.2]);
    let high = ROOF[0];
    firm(m, BLUE, [0.0, HALL, OPEN[0], HALL + 0.12], [DECK, high]);
    firm(m, BLUE, [OPEN[1], HALL, SIDES[1] + 0.12, HALL + 0.12], [DECK, high]);
    firm(m, BLUE, [SIDES[1] + 0.12, HALL, w, HALL + 0.12], [DECK, 6.6]);
    firm(
        m,
        WOOD,
        [OPEN[0], HALL + 0.01, OPEN[1], HALL + 0.11],
        [high - 0.22, high],
    );
    firm(
        m,
        Mat::PaintGrey,
        [SIDES[0] - 0.1, HALL + 0.12, SIDES[0], BACK],
        [DECK, high],
    );
    firm(
        m,
        Mat::PaintGrey,
        [SIDES[1], HALL + 0.12, SIDES[1] + 0.1, BACK],
        [DECK, high],
    );
    let (a, b) = (SITE.at(0.0, BACK + 0.06), SITE.at(w, BACK + 0.06));
    m.wall(
        Mat::Plum,
        a,
        b,
        0.12,
        DECK,
        high,
        &[[THROUGH[0], THROUGH[1], DECK - 0.06, DECK + 2.2]],
    );
    // The room at the head of the stair.
    firm(m, Mat::PaintGrey, [4.6, BACK + 0.12, 4.7, REAR], [DECK, 5.75]);
    firm(m, Mat::PaintGrey, [0.0, BACK + 0.12, 0.28, REAR], [3.06, 5.9]);
    firm(m, Mat::PaintGrey, [0.0, REAR, WIDE, REAR + 0.2], [FOOT, 5.55]);
    firm(
        m,
        Mat::Charcoal,
        [STAIR[1] + 0.04, 19.62, STAIR[1] + 0.12, UPPER[1] - 0.02],
        [DECK, DECK + 1.0],
    );
    firm(
        m,
        Mat::Charcoal,
        [0.28, 19.54, STAIR[1] + 0.12, 19.62],
        [DECK, DECK + 1.0],
    );
    // The bar.
    for [u0, v0, u1, v1] in BAR {
        firm(m, Mat::Bark, [u0, v0, u1, v1], [DECK, DECK + 1.02]);
    }
    firm(
        m,
        Mat::Slate,
        [4.72, 4.27, 5.55, HALL - 0.02],
        [DECK + 1.02, DECK + 1.09],
    );
    firm(m, Mat::Slate, [5.55, 4.27, 7.41, 5.1], [DECK + 1.02, DECK + 1.09]);
    firm(m, Mat::Steel, [6.95, 5.6, 7.41, 9.6], [DECK, DECK + 0.95]);
    for y in [1.4, 1.8] {
        firm(m, WOOD, [7.15, 5.8, 7.41, 9.4], [DECK + y, DECK + y + 0.04]);
    }
    // Posts and beams of the canopy.
    for v in [4.0, 9.75] {
        firm(m, WOOD, [4.62, v - 0.08, 4.78, v + 0.08], [DECK, 6.7]);
    }
    firm(m, WOOD, [4.6, 3.75, 4.8, 9.88], [6.7, 6.9]);
    for (i, &at) in STOOLS.iter().enumerate() {
        stool(m, at, if i % 2 == 0 { Mat::RedCloth } else { Mat::Sage });
    }
    for (at, ahead) in CHAIRS {
        armchair(m, at, ahead);
    }
    // A long table with benches, and a barrel and small tables.
    let (u, v) = (1.75, 6.4);
    firm(
        m,
        Mat::Maroon,
        [u - 0.45, v - 1.1, u + 0.45, v + 1.1],
        [DECK + 0.72, DECK + 0.78],
    );
    for z in [-0.8, 0.8] {
        firm(
            m,
            Mat::Maroon,
            [u - 0.35, v + z - 0.05, u + 0.35, v + z + 0.05],
            [DECK, DECK + 0.72],
        );
    }
    for x in [-0.7, 0.7] {
        firm(
            m,
            Mat::Maroon,
            [u + x - 0.15, v - 1.0, u + x + 0.15, v + 1.0],
            [DECK + 0.42, DECK + 0.47],
        );
        for z in [-0.75, 0.75] {
            firm(
                m,
                Mat::Maroon,
                [u + x - 0.12, v + z - 0.04, u + x + 0.12, v + z + 0.04],
                [DECK, DECK + 0.42],
            );
        }
    }
    for [u, v] in [[1.55, 1.3], [6.4, 1.1]] {
        firm(m, WOOD, [u - 0.2, v - 0.2, u + 0.2, v + 0.2], [DECK, DECK + 0.5]);
    }
    m.solid(
        Mat::Bark,
        outdoors::round(SITE.at(3.5, 1.0), 0.28, 12),
        DECK,
        DECK + 0.95,
    );
    m.solid(
        WOOD,
        outdoors::round(SITE.at(3.5, 1.0), 0.36, 14),
        DECK + 0.95,
        DECK + 1.0,
    );
    // In the hall: small tables along both sides, and barrels.
    for (u, v) in [(1.25, 12.2), (1.25, 14.6), (1.25, 17.0), (4.3, 13.4), (4.3, 15.8)] {
        let at = SITE.at(u, v);
        m.solid(Mat::Bark, outdoors::round(at, 0.24, 12), DECK, DECK + 0.98);
        m.solid(Mat::Bark, outdoors::round(at, 0.34, 14), DECK + 0.98, DECK + 1.03);
        for z in [-0.62, 0.62] {
            stool(m, [u, v + z], if z > 0.0 { Mat::RedCloth } else { Mat::Sage });
        }
    }
    for (u, v, lumens) in [
        (2.2, 3.0, 20_000.0),
        (2.2, 7.6, 20_000.0),
        (6.1, 7.0, 24_000.0),
        (2.75, 12.5, 16_000.0),
        (2.75, 16.8, 16_000.0),
    ] {
        m.light(SITE.at(u, v), DECK + 2.9, lumens, 7.0);
    }
    m.light(SITE.at(3.0, 22.4), DECK + 1.95, 12_000.0, 5.0);
}

/// A metal stool with a square seat.
fn stool(m: &mut Model, [u, v]: [f32; 2], mat: Mat) {
    firm(
        m,
        mat,
        [u - 0.15, v - 0.15, u + 0.15, v + 0.15],
        [DECK + 0.72, DECK + 0.76],
    );
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
        let (p, q) = (u + x * 0.15, v + z * 0.15);
        show(
            m,
            mat,
            [p - 0.015, q - 0.015, p + 0.015, q + 0.015],
            [DECK, DECK + 0.72],
        );
    }
}

/// An armchair of wooden slats with blue cushions.
fn armchair(m: &mut Model, [u, v]: [f32; 2], ahead: [f32; 2]) {
    let (at, way) = (SITE.at(u, v), turn(ahead.into()));
    m.solid(
        Mat::Pine,
        turned(at, way, [-0.3, -0.3, 0.32, 0.3]),
        DECK + 0.26,
        DECK + 0.34,
    );
    m.solid(
        Mat::Teal,
        turned(at, way, [-0.24, -0.27, 0.32, 0.27]),
        DECK + 0.34,
        DECK + 0.45,
    );
    m.solid(
        Mat::Pine,
        turned(at, way, [-0.38, -0.36, -0.3, 0.36]),
        DECK,
        DECK + 0.92,
    );
    m.show(
        Mat::Teal,
        turned(at, way, [-0.3, -0.27, -0.2, 0.27]),
        DECK + 0.45,
        DECK + 0.88,
    );
    for b in [-0.36, 0.3] {
        m.solid(
            Mat::Pine,
            turned(at, way, [-0.3, b, 0.36, b + 0.06]),
            DECK + 0.58,
            DECK + 0.63,
        );
        m.show(Mat::Pine, turned(at, way, [0.28, b, 0.34, b + 0.06]), DECK, DECK + 0.58);
    }
}

pub fn draw(s: &mut Scene) {
    let tin = [C(0xa3a8ab), C(0x6f6155)];
    // The canopy over the bar, up to the west wall.
    SITE.slope(
        s,
        tin,
        &[
            [4.45, 6.93, 3.7],
            [7.68, 7.95, 3.7],
            [7.68, 7.95, HALL + 0.1],
            [4.45, 6.93, HALL + 0.1],
        ],
    );
    let (mid, over) = ((SIDES[0] + SIDES[1]) / 2.0, HALL - 0.45);
    let [low, high] = ROOF;
    for edge in [SIDES[0] - 0.12, SIDES[1] + 0.12] {
        SITE.slope(
            s,
            tin,
            &[
                [edge, low, over],
                [mid, high, over],
                [mid, high, BACK + 0.12],
                [edge, low, BACK + 0.12],
            ],
        );
    }
    // The open gable: its rafters, tie and post; and the closed one behind.
    let f = SITE.facing(HALL - 0.3);
    let wood = C(0x8b7a68);
    for side in [-1.0, 1.0] {
        bar(
            s,
            wood,
            f,
            [mid + side * 2.05, low - 0.02],
            [mid, high - 0.12],
            0.14,
            [-0.06, 0.06],
        );
        bar(
            s,
            wood,
            f,
            [mid + side * 0.95, low + 0.12],
            [mid, low + 0.55],
            0.1,
            [-0.04, 0.04],
        );
    }
    slab(
        s,
        wood,
        f,
        [SIDES[0], SIDES[1]],
        [low - 0.1, low + 0.08],
        [-0.055, 0.055],
    );
    slab(
        s,
        wood,
        f,
        [mid - 0.06, mid + 0.06],
        [low + 0.08, high - 0.15],
        [-0.05, 0.05],
    );
    prism(
        s,
        C(0x5d4a63),
        SITE.facing(BACK),
        &[[SIDES[0], low], [SIDES[1], low], [mid, high - 0.03]],
        [-0.1, 0.0],
    );
    // Flat roofs beside the hall and behind it.
    let grey = C(0x9d9a92);
    for [a, b] in [[0.02, SIDES[0] - 0.12], [SIDES[1] + 0.12, WIDE - 0.28]] {
        SITE.slope(
            s,
            [grey, C(0x4a4a4a)],
            &[
                [a, 6.6, HALL + 0.1],
                [b, 6.6, HALL + 0.1],
                [b, 6.5, BACK + 0.1],
                [a, 6.5, BACK + 0.1],
            ],
        );
    }
    SITE.slope(
        s,
        [C(0xb1b5b6), C(0x7c7a76)],
        &[
            [0.0, 6.4, BACK + 0.13],
            [WIDE, 6.4, BACK + 0.13],
            [WIDE, 5.6, REAR + 0.4],
            [0.0, 5.6, REAR + 0.4],
        ],
    );
    // Battens on the board walls.
    let front = SITE.facing(HALL);
    for i in 0..30 {
        let u = 0.12 + 0.25 * i as f32;
        let clear = u < OPEN[0] - 0.05 || (u > OPEN[1] + 0.05 && u < WIDE - 0.35);
        if clear && !(0.2..1.1).contains(&u) {
            slab(
                s,
                C(0x7d98a5),
                front,
                [u - 0.02, u + 0.02],
                [DECK + 0.02, if u > SIDES[1] + 0.12 { 6.55 } else { low - 0.02 }],
                [0.0, 0.025],
            );
        }
    }
    // A window by the hall, and round signs with rims of bulbs.
    slab(s, C(0x6b5a4c), front, [0.2, 1.1], [DECK + 0.9, DECK + 2.3], [0.0, 0.04]);
    slab(
        s,
        M(Mat::LitWindow),
        front,
        [0.28, 1.02],
        [DECK + 0.98, DECK + 2.22],
        [0.0, 0.05],
    );
    for u in [0.52, 0.78] {
        slab(
            s,
            C(0x6b5a4c),
            front,
            [u - 0.015, u + 0.015],
            [DECK + 0.98, DECK + 2.22],
            [0.05, 0.06],
        );
    }
    for (u, y) in [(0.65, 2.75), (4.5, 2.45)] {
        disc(s, C(0x22262a), front, [u, DECK + y], 0.27, 0.07);
        ring(s, C(0xb08a3c), front, [u, DECK + y], 0.27, 0.32, [0.0, 0.09]);
        ring(s, C(0xb08a3c), front, [u, DECK + y], 0.1, 0.13, [0.06, 0.078]);
    }
    slab(
        s,
        M(Mat::GreenLight),
        SITE.facing(BACK),
        [3.2, 3.7],
        [DECK + 2.35, DECK + 2.55],
        [0.0, 0.05],
    );
    // A white frame, as of an old doorway, on the Napier Building's wall.
    let east = SITE.right(0.02);
    let white = C(0xc4c1b8);
    for v in [2.0, 5.0] {
        slab(
            s,
            white,
            east,
            [v - 0.13, v + 0.13],
            [DECK + 0.01, DECK + 2.75],
            [0.0, 0.05],
        );
    }
    for (y0, y1, d) in [(2.75, 2.98, 0.13), (2.98, 3.12, 0.2), (3.12, 3.2, 0.26)] {
        slab(s, white, east, [1.8, 5.2], [DECK + y0, DECK + y1], [0.0, d]);
    }
    // Old boards on the front of the bar, and bottles behind it.
    let (side, street) = (SITE.left(BAR[0][0]), SITE.facing(BAR[0][1]));
    let boards = [C(0x6d4a34), C(0x7f6a57), C(0x54605f), C(0x8a5a3c)];
    for i in 0..22 {
        let v = BAR[0][1] + 0.02 + 0.245 * i as f32;
        slab(
            s,
            boards[(i * 5 + i / 3) % 4],
            side,
            [-(v + 0.23), -v],
            [DECK + 0.02, DECK + 1.0],
            [0.0, 0.02],
        );
    }
    for i in 0..10 {
        let u = BAR[0][0] + 0.02 + 0.25 * i as f32;
        slab(
            s,
            boards[(i * 3 + 1) % 4],
            street,
            [u, u + 0.235],
            [DECK + 0.02, DECK + 1.0],
            [0.0, 0.02],
        );
    }
    for (row, y) in [1.44, 1.84].into_iter().enumerate() {
        for i in 0..16 {
            let v = 6.0 + 0.21 * i as f32;
            let paint = [C(0x3f6b45), C(0x8a5a2a), C(0x9fb0b5), C(0x6b2a2a)][(i * 3 + row) % 4];
            SITE.cuboid(s, paint, [7.24, 7.31], [DECK + y, DECK + y + 0.24], [v, v + 0.07]);
        }
    }
    for v in [5.6, 8.2] {
        furniture::fan(s, SITE.at(5.9, v), 7.3, Mat::Bark);
    }
    // A sail for shade.
    let sail =
        [[0.3, DECK + 2.75, 7.4], [2.5, DECK + 3.0, 5.4], [2.4, DECK + 2.9, 8.4]].map(|[u, y, v]| SITE.p3(u, y, v));
    tri(s, M(Mat::Teal), sail, Vec3::Y);
    tri(s, M(Mat::Teal), sail, -Vec3::Y);
    // Strings of lamps across the deck and in the hall.
    let ends = [
        ([0.05, 1.2], [7.4, 2.4], 3.1),
        ([0.05, 3.6], [4.6, 4.0], 3.1),
        ([0.05, 6.4], [4.6, 7.0], 3.1),
        ([0.05, 9.0], [4.6, 9.6], 3.15),
        ([0.8, 11.5], [4.7, 13.2], 3.2),
        ([4.7, 14.0], [0.8, 16.0], 3.2),
    ];
    for (a, b, y) in ends {
        let place = |t: f32| {
            [
                a[0] + (b[0] - a[0]) * t,
                DECK + y - 1.6 * t * (1.0 - t),
                a[1] + (b[1] - a[1]) * t,
            ]
            .map(|x: f32| x)
        };
        for i in 0..10 {
            let ([u0, y0, v0], [u1, y1, v1]) = (place(i as f32 / 10.0), place((i + 1) as f32 / 10.0));
            let (p, q) = (SITE.p3(u0, y0, v0), SITE.p3(u1, y1, v1));
            crate::city::world::poplar_parks::beam(s, Mat::Charcoal, p, q, 0.015);
            SITE.cuboid(
                s,
                M(Mat::SignGlow),
                [u1 - 0.03, u1 + 0.03],
                [y1 - 0.12, y1 - 0.03],
                [v1 - 0.03, v1 + 0.03],
            );
        }
    }
    // The lower deck behind, of boards, with a rail.
    let (grey, iron) = (C(0x8a7c70), C(0x3a3d40));
    SITE.cuboid(s, grey, [0.0, WIDE], [1.37, 1.5], [REAR + 0.2, END]);
    for i in 0..5 {
        let y = 1.65 + 0.2 * i as f32;
        SITE.cuboid(s, iron, [0.05, WIDE - 0.05], [y, y + 0.04], [END - 0.12, END - 0.08]);
    }
    for i in 0..6 {
        let u = 0.08 + (WIDE - 0.16) * i as f32 / 5.0;
        SITE.cuboid(s, iron, [u - 0.03, u + 0.03], [1.5, 2.55], [END - 0.13, END - 0.07]);
    }
    slab(
        s,
        C(0x4b5258),
        SITE.behind(REAR + 0.2),
        [-3.4, -2.5],
        [1.5, 3.6],
        [0.0, 0.04],
    );
}
