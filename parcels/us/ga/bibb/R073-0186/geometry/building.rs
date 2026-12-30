//! Draws the brick parking deck.

use super::*;

/// The height of a level, and of the white bands round it.
const LEVEL: f32 = 3.3;
const BAND: f32 = 2.0;
/// The roof, on which cars park too, and the floors under it.
const FLOORS: [f32; 3] = [11.0, 11.0 - LEVEL, 11.0 - 2.0 * LEVEL];
/// The middles of the openings in the front, in five groups of three.
const OPENINGS: [f32; 15] = [
    82.5, 85.0, 87.8, 91.3, 94.2, 97.0, 100.5, 103.3, 106.1, 109.6, 112.4, 115.2, 119.0, 121.5, 124.1,
];
const OPENING: f32 = 1.8;
/// The sill and the head of each row of openings, from the ground up.
const ROWS: [(f32, f32); 3] = [(-0.3, 2.2), (4.9, 7.1), (8.2, 10.3)];
/// Where the brick of the front ends and the white cornice begins.
const CORNICE: f32 = 10.7;

fn foot() -> f32 {
    outline(DECK).iter().map(|&p| map::ground(p.into())).fold(0.0, f32::min) - 1.0
}

/// Its large parts, which are also what is seen from afar.
pub(super) fn shell(s: &mut Scene) {
    let [x0, z0, x1, z1] = DECK;
    let foot = foot();
    for y in FLOORS {
        s.fill(Mat::Concrete, [x0 + 0.3, z0 + 0.3, x1 - 0.3, z1 - 0.4], y - 0.6, y);
    }
    s.fill(Mat::Stone, [x0, z0, x0 + 0.3, z1 - 0.4], foot, PARAPET);
    for column in columns() {
        s.fill(Mat::Trim, column, foot, FLOORS[0] - 0.3);
    }
    // White bands along the back and the open part of the east side.
    for n in 0..3 {
        let top = PARAPET - LEVEL * n as f32;
        s.fill(Mat::Trim, [x0, z0, x1, z0 + 0.35], top - BAND, top);
        s.fill(Mat::Trim, [x1 - 0.35, z0 + 0.35, x1, BRICK_END], top - BAND, top);
    }
    for (x, z) in [(80.05, z0), (91.5, z0), (103.4, z0), (115.3, z0)] {
        s.fill(Mat::Trim, [x - 0.45, z - 0.1, x + 0.45, z + 0.3], foot, PARAPET);
    }
    for z in [z0 + 0.45, -95.5, BRICK_END] {
        s.fill(Mat::Trim, [x1 - 0.3, z - 0.45, x1 + 0.1, z + 0.45], foot, PARAPET);
    }

    // The brick front: bands between the rows of openings, and piers between the openings.
    let mut low = foot;
    for (sill, head) in ROWS {
        s.fill(Mat::RedBrick, [x0, z1 - 0.4, x1, z1], low, sill);
        low = head;
        let mut left = x0;
        for x in OPENINGS {
            s.fill(Mat::RedBrick, [left, z1 - 0.4, x - OPENING / 2.0, z1], sill, head);
            left = x + OPENING / 2.0;
        }
        s.fill(Mat::RedBrick, [left, z1 - 0.4, x1, z1], sill, head);
    }
    s.fill(Mat::RedBrick, [x0, z1 - 0.4, x1, z1], low, CORNICE);
    s.fill(Mat::RedBrick, [x1 - 0.4, BRICK_END + 0.45, x1, z1 - 0.4], foot, CORNICE);
    // The cornice, with a raised middle.
    s.fill(Mat::Trim, [x0, z1 - 0.4, x1 + 0.1, z1 + 0.1], CORNICE, PARAPET - 0.25);
    s.fill(Mat::Trim, [x0, z1 - 0.5, x1 + 0.35, z1 + 0.35], PARAPET - 0.25, PARAPET);
    s.fill(
        Mat::Trim,
        [x1 - 0.4, BRICK_END + 0.45, x1 + 0.1, z1 - 0.4],
        CORNICE,
        PARAPET,
    );
    s.fill(Mat::Trim, [99.0, z1 - 0.45, 108.5, z1 + 0.15], PARAPET, CREST);

    // The stair tower: a brick foot, pale walls and a brown roof.
    let [sx0, sz0, sx1, sz1] = STAIRS;
    s.fill(Mat::RedBrick, STAIRS, foot, 0.4);
    s.fill(Mat::Putty, STAIRS, 0.4, STAIRS_TOP - 0.2);
    s.fill(
        Mat::BrownShingle,
        [sx0 - 0.15, sz0 - 0.15, sx1 + 0.15, sz1 + 0.15],
        STAIRS_TOP - 0.2,
        STAIRS_TOP,
    );
}

pub(super) fn contents(s: &mut Scene) {
    shell(s);
    front(s);

    top(s);
}

/// Sills, lintels, railings and awnings on Mulberry Street.
fn front(s: &mut Scene) {
    let z = DECK[3];
    for (row, (sill, head)) in ROWS.into_iter().enumerate() {
        for x in OPENINGS {
            let (left, right) = (x - OPENING / 2.0, x + OPENING / 2.0);
            s.fill(
                Mat::Trim,
                [left - 0.15, z - 0.4, right + 0.15, z + 0.12],
                sill - 0.18,
                sill,
            );
            if row > 0 {
                s.fill(
                    Mat::Trim,
                    [left - 0.2, z - 0.1, right + 0.2, z + 0.08],
                    head,
                    head + 0.3,
                );
                s.fill(Mat::Metal, [left, z - 0.15, right, z - 0.1], sill + 0.95, sill + 1.0);
                for i in 0..12 {
                    let at = left + OPENING * (i as f32 + 0.5) / 12.0;
                    s.fill(
                        Mat::Metal,
                        [at - 0.012, z - 0.14, at + 0.012, z - 0.11],
                        sill,
                        sill + 0.95,
                    );
                }
            }
        }
    }
    // Brackets under the cornice, and a line of white stones over the awnings.
    for i in 0..13 {
        let x = DECK[0] + 0.4 + 3.9 * i as f32;
        s.fill(
            Mat::Trim,
            [x - 0.2, z, x + 0.2, z + 0.25],
            CORNICE - 0.1,
            PARAPET - 0.25,
        );
    }
    for i in 0..36 {
        let (x, large) = (80.3 + 1.3 * i as f32, i % 3 == 1);
        let half = if large { 0.24 } else { 0.12 };
        s.fill(Mat::Trim, [x - half, z, x + half, z + 0.03], 3.7 - half, 3.7 + half);
    }
    // Awnings of white bars over the first and the last openings, and flat ones between.
    for (from, to) in [(81.2, 89.0), (117.8, 125.4)] {
        for i in 0..6 {
            let (out, y) = (0.05 + 0.25 * i as f32, 3.1 - 0.02 * (i * i) as f32);
            s.fill(Mat::Trim, [from, z + out, to, z + out + 0.07], y - 0.04, y + 0.04);
        }
        for i in 0..5 {
            let x = from + (to - from) * i as f32 / 4.0;
            s.fill(Mat::Trim, [x - 0.04, z, x + 0.04, z + 1.35], 2.62, 2.7);
        }
    }
    for (from, to) in [(90.3, 98.0), (99.5, 107.1), (108.6, 116.2)] {
        s.fill(Mat::Putty, [from, z, to, z + 1.3], 2.8, 2.98);
    }
}

/// Stall lines, lamps and a few cars on the roof.
fn top(s: &mut Scene) {
    let y = FLOORS[0];
    let rows = [
        (80.3, 85.5, 90.0),
        (94.6, 99.8, 90.0),
        (99.8, 105.0, 270.0),
        (121.4, 126.6, 270.0),
    ];
    for (row, (x0, x1, heading)) in rows.into_iter().enumerate() {
        for i in 0..18 {
            let z = -108.5 + 2.75 * i as f32;
            s.fill(Mat::WhitePaint, [x0, z - 0.05, x1, z + 0.05], y, y + 0.03);
            if i < 17 && chance(IVec2::new(row as i32, i), 5632) < 0.15 {
                s.car_on(Vec3::new((x0 + x1) / 2.0, y, z + 1.38), Vec3::Y, heading);
            }
        }
    }
    for (x, z) in [91.5, 102.5, 113.0]
        .into_iter()
        .flat_map(|x| [-96.6, -77.6].map(|z| (x, z)))
    {
        s.fill(Mat::Stone, [x - 0.3, z - 0.3, x + 0.3, z + 0.3], y, y + 0.8);
        s.fill(Mat::Metal, [x - 0.07, z - 0.07, x + 0.07, z + 0.07], y + 0.8, y + 6.0);
        s.fill(Mat::Metal, [x - 0.9, z - 0.15, x + 0.9, z + 0.15], y + 6.0, y + 6.15);
        for side in [-0.7, 0.7] {
            s.fill(
                Mat::LampPale,
                [x + side - 0.2, z - 0.13, x + side + 0.2, z + 0.13],
                y + 5.95,
                y + 6.0,
            );
        }
    }
}

pub(super) fn ground(s: &mut Scene, tile: IVec2) {
    s.paint_in(tile, Mat::Asphalt, &outline(DECK), 3);
}
