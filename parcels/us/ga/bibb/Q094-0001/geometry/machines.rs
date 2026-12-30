//! What is inside the two plants: the columns, the kilns with their cars and tracks, the machines that press and cut the clay, and
//! pallets of bricks. That they are there is seen in photos of 2001; where each stands is a guess.

use super::*;

const A: usize = 0;
const B: usize = 1;

/// Columns: whose, along `u`, along `v`, and how high.
const COLUMNS: [(usize, &[f32], &[f32], f32); 10] = [
    (A, &[-4.0, 10.0, 22.0, 48.0, 60.5, 72.5, 84.5, 96.5], &[64.0], 6.3),
    (A, &[48.0, 60.5, 72.5, 84.5, 96.5], &[30.0], 6.4),
    (A, &[-4.0, 10.0, 22.0], &[106.0], 5.4),
    (A, &[48.0, 60.5, 72.5, 84.5, 96.5], &[106.0], 5.5),
    (A, &[108.5], &[5.6, 18.0, 30.0, 42.0, 53.0, 64.0, 80.0], 6.4),
    (B, &[12.0, 24.0, 36.0], &[19.5, 33.5], 5.8),
    (B, &[48.0], &[3.0, 19.5, 33.5, 49.0], 4.8),
    (B, &[74.0], &[10.0, 24.0, 38.0, 51.5], 6.4),
    (B, &[97.0], &[10.0, 24.0, 38.0], 4.6),
    (
        B,
        &[74.0, 85.5],
        &[60.0, 69.0, 78.0, 87.0, 96.0, 105.0, 114.0, 123.0],
        5.3,
    ),
];

/// The kilns, long tunnels of brick in steel: whose, where, how high, what is on the door, and whether the door is at the far end.
const KILNS: [(usize, [f32; 4], f32, &str, bool); 5] = [
    (A, [52.0, 36.0, 57.4, 92.0], 4.2, "Kiln 1", true),
    (A, [64.0, 36.0, 69.4, 92.0], 4.2, "Kiln 2", true),
    (A, [76.0, 36.0, 81.4, 92.0], 4.2, "Dryer", true),
    (B, [66.0, 51.0, 71.6, 128.0], 3.9, "Kiln 1", false),
    (B, [79.0, 51.0, 84.6, 128.0], 3.9, "Kiln 2", false),
];

/// The tracks that the cars are moved along, between the kilns: whose, from and to along `u`, and the middle.
const TRACKS: [(usize, [f32; 2], f32); 2] = [(A, [-14.3, 108.3], 98.0), (B, [52.0, 96.6], 46.0)];

/// The cars, loaded with bricks: whose, and the corner; each is 3.0 by 2.6 m.
const CARS: [(usize, [f32; 2]); 22] = [
    (A, [53.2, 101.4]),
    (A, [58.0, 101.4]),
    (A, [62.8, 101.4]),
    (A, [67.6, 101.4]),
    (A, [72.4, 101.4]),
    (A, [77.2, 101.4]),
    (A, [86.0, 92.4]),
    (A, [90.0, 92.4]),
    (A, [94.0, 92.4]),
    (A, [98.0, 92.4]),
    (A, [86.0, 88.6]),
    (A, [90.0, 88.6]),
    (A, [94.0, 88.6]),
    (A, [98.0, 88.6]),
    (B, [53.4, 54.0]),
    (B, [53.4, 57.6]),
    (B, [53.4, 61.2]),
    (B, [53.4, 64.8]),
    (B, [58.4, 54.0]),
    (B, [58.4, 57.6]),
    (B, [58.4, 61.2]),
    (B, [58.4, 64.8]),
];

/// Pallets of bricks that wait inside: whose and where, with how many metres high.
const PACKS: [(usize, [f32; 4], f32); 18] = [
    (A, [44.0, 21.0, 54.0, 23.5], 2.4),
    (A, [58.0, 21.0, 68.0, 23.5], 2.4),
    (A, [72.0, 21.0, 79.0, 23.5], 1.2),
    (A, [44.0, 11.0, 54.0, 13.5], 2.4),
    (A, [58.0, 11.0, 68.0, 13.5], 1.2),
    (A, [90.0, 11.0, 100.0, 13.5], 2.4),
    (A, [114.0, 20.0, 136.0, 22.5], 2.4),
    (A, [114.0, 24.0, 136.0, 26.5], 2.4),
    (A, [114.0, 36.0, 132.0, 38.5], 2.4),
    (A, [114.0, 57.0, 134.0, 59.5], 2.4),
    (A, [114.0, 61.0, 134.0, 63.5], 2.4),
    (A, [114.0, 74.0, 119.0, 76.5], 1.2),
    (A, [2.0, 5.0, 4.5, 7.5], 1.2),
    (A, [6.0, 4.0, 8.5, 6.5], 0.7),
    (A, [26.0, 3.0, 31.0, 5.5], 1.2),
    (B, [101.0, 12.0, 113.0, 14.5], 2.4),
    (B, [101.0, 17.0, 113.0, 19.5], 2.4),
    (B, [101.0, 36.0, 113.0, 38.5], 2.4),
];

fn floor(k: usize) -> f32 {
    if k == A { LOW } else { THIRD }
}

/// A solid block, its heights above the floor.
fn put(m: &mut Model, k: usize, mat: Mat, r: [f32; 4], [low, high]: [f32; 2]) {
    m.solid(mat, area(&SITES[k], r), floor(k) + low, floor(k) + high);
}

/// The line where clay is pressed and cut, from `u` on along a row: a hopper on a stand, the mill, the press, the table and the reels
/// of wire, with a platform for those who watch it.
fn line(m: &mut Model, k: usize, u: f32, v: f32) {
    put(m, k, Mat::Concrete, [u, v, u + 6.0, v + 3.0], [0.0, 1.1]);
    put(m, k, Mat::PaintGrey, [u + 0.4, v + 0.4, u + 2.8, v + 2.6], [1.1, 3.1]);
    put(m, k, Mat::Metal, [u + 0.2, v + 0.2, u + 3.0, v + 2.8], [3.1, 3.5]);
    put(m, k, Mat::Green, [u + 3.0, v + 0.8, u + 5.8, v + 2.2], [1.1, 2.3]);
    put(m, k, Mat::PaintGrey, [u + 6.0, v + 0.9, u + 7.6, v + 2.1], [0.0, 1.9]);
    // The column of clay on its table, and the cutter.
    put(m, k, Mat::Metal, [u + 7.6, v + 1.1, u + 12.0, v + 1.9], [0.0, 0.9]);
    put(
        m,
        k,
        Mat::Terracotta,
        [u + 7.6, v + 1.35, u + 11.9, v + 1.65],
        [0.9, 1.12],
    );
    put(m, k, Mat::Metal, [u + 12.0, v + 0.4, u + 13.0, v + 2.6], [0.0, 1.2]);
    put(m, k, Mat::Metal, [u + 13.0, v + 1.0, u + 20.0, v + 2.0], [0.0, 0.85]);
    for i in 0..9 {
        let a = u + 13.3 + 0.72 * i as f32;
        put(m, k, Mat::Terracotta, [a, v + 1.1, a + 0.5, v + 1.9], [0.85, 1.05]);
    }
    // The platform beside it, on legs.
    put(m, k, Mat::Metal, [u + 7.4, v + 3.2, u + 13.4, v + 4.6], [0.0, 0.95]);
    put(
        m,
        k,
        Mat::YellowPaint,
        [u + 7.4, v + 4.52, u + 13.4, v + 4.6],
        [0.95, 1.95],
    );
}

pub fn build(m: &mut Model) {
    for (k, us, vs, high) in COLUMNS {
        for &u in us {
            for &v in vs {
                m.solid(
                    Mat::Steel,
                    area(&SITES[k], [u - 0.14, v - 0.14, u + 0.14, v + 0.14]),
                    floor(k),
                    high,
                );
                m.solid(
                    Mat::Concrete,
                    area(&SITES[k], [u - 0.26, v - 0.26, u + 0.26, v + 0.26]),
                    floor(k),
                    floor(k) + 0.25,
                );
            }
        }
    }
    for (k, r @ [u0, v0, u1, v1], high, name, far) in KILNS {
        put(m, k, Mat::Buff, r, [0.0, high]);
        put(
            m,
            k,
            Mat::PaintGrey,
            [u0 + 0.7, v0 + 0.4, u1 - 0.7, v1 - 0.4],
            [high, high + 0.5],
        );
        let (v, way) = if far { (v1, 1.0) } else { (v0, -1.0) };
        let site = &SITES[k];
        let mid = (u0 + u1) / 2.0;
        put(
            m,
            k,
            Mat::WhitePaint,
            [mid - 1.6, v.min(v + way * 0.08), mid + 1.6, v.max(v + way * 0.08)],
            [0.05, 2.9],
        );
        m.sign(
            name,
            Mat::Charcoal,
            site.at(mid, v + way * 0.1),
            floor(k) + 1.9,
            site.at(0.0, way) - site.at(0.0, 0.0),
            0.05,
        );
    }
    for (k, [u, v]) in CARS {
        put(m, k, Mat::Steel, [u, v, u + 3.0, v + 2.6], [0.0, 0.75]);
        put(
            m,
            k,
            Mat::OrangeBrick,
            [u + 0.15, v + 0.12, u + 1.42, v + 2.48],
            [0.75, 2.5],
        );
        put(
            m,
            k,
            Mat::RedBrick,
            [u + 1.58, v + 0.12, u + 2.85, v + 2.48],
            [0.75, 2.5],
        );
    }
    line(m, A, 38.0, 112.0);
    line(m, A, 62.0, 124.0);
    line(m, A, -8.0, 70.0);
    line(m, B, 10.0, 24.0);
    // The mill in Plant 3, on its block of concrete.
    put(m, B, Mat::Concrete, [30.0, 6.0, 37.0, 11.0], [0.0, 1.2]);
    put(m, B, Mat::PaintGrey, [31.0, 7.0, 34.0, 10.0], [1.2, 3.4]);
    put(m, B, Mat::Green, [34.4, 7.4, 36.4, 9.6], [1.2, 2.6]);
    put(m, B, Mat::Concrete, [26.0, 7.0, 28.4, 8.4], [0.0, 0.9]);
    // Tubs for clay that broke, workbenches and the small office of the foreman.
    for (k, [u, v]) in [
        (A, [30.0, 104.0]),
        (A, [12.0, 88.0]),
        (A, [17.0, 88.0]),
        (A, [58.0, 118.0]),
        (B, [27.0, 38.0]),
        (B, [15.0, 40.0]),
    ] {
        put(m, k, Mat::Metal, [u, v, u + 2.2, v + 1.3], [0.12, 1.0]);
    }
    put(m, A, Mat::Pine, [12.0, 25.6, 15.0, 26.6], [0.0, 0.9]);
    put(m, A, Mat::Pine, [16.0, 25.6, 19.0, 26.6], [0.0, 0.9]);
    put(m, A, Mat::Steel, [28.2, 22.0, 30.4, 24.0], [0.0, 1.3]);
    put(m, B, Mat::Cream, [40.0, 5.0, 45.0, 9.0], [0.0, 2.5]);
    put(m, A, Mat::Cream, [98.0, 124.0, 103.0, 129.0], [0.0, 2.5]);
    // Old walls of brick that stand inside the steel.
    put(m, A, Mat::RedBrick, [-6.75, 14.0, 6.0, 14.5], [0.0, 4.6]);
    put(m, A, Mat::RedBrick, [9.0, 14.0, 20.0, 14.5], [0.0, 4.6]);
    // What the garage is for.
    for (k, r, low, high) in [
        (3, [-42.0, 19.2, -38.0, 20.1], YARD, YARD + 0.9),
        (3, [-26.0, 19.2, -23.0, 20.1], YARD, YARD + 1.8),
    ] {
        m.solid(Mat::Pine, area(&SITES[k], r), low, high);
    }
    for (k, us, vs, y) in [
        (A, &[3.0, 21.0][..], &[22.0][..], 9.0),
        (A, &[0.0, 25.0], &[7.0, 47.0, 82.0], 5.6),
        (A, &[47.0, 71.0, 95.0], &[17.5, 47.0, 98.0, 120.0], 5.4),
        (A, &[125.0], &[14.0, 32.0, 50.0, 70.0], 7.2),
        (A, &[45.0, 68.0], &[-10.0], 3.8),
        (B, &[14.0, 36.0], &[10.0, 27.0, 42.0], 4.4),
        (B, &[60.0, 85.0], &[12.0, 30.0, 47.0], 4.2),
        (B, &[108.0], &[26.0], 2.4),
        (B, &[60.0, 75.3, 91.0], &[62.0, 82.0, 102.0, 124.0], 3.2),
    ] {
        for &u in us {
            for &v in vs {
                m.light(SITES[k].at(u, v), y, 90_000.0, 26.0);
            }
        }
    }
    m.light(SITES[3].at(-27.0, 17.0), 0.8, 20_000.0, 16.0);
}

/// A pile of pallets over `r`, each a cube of bricks in a shade of its own.
pub fn pile(s: &mut Scene, site: &Site, [u0, v0, u1, v1]: [f32; 4], [low, high]: [f32; 2], dice: &mut Dice) {
    const SHADES: [Ink; 7] = [
        C(0x9a5a48),
        C(0x87493c),
        C(0xa87c68),
        C(0xb79a84),
        C(0x7a4a40),
        C(0xc3b09c),
        C(0x93705f),
    ];
    let (across, deep) = (((u1 - u0) / 1.25).round().max(1.0), ((v1 - v0) / 1.25).round().max(1.0));
    let shade = (dice.roll() * 7.0) as usize;
    for i in 0..across as usize {
        for j in 0..deep as usize {
            let (u, v) = (u0 + (u1 - u0) * i as f32 / across, v0 + (v1 - v0) * j as f32 / deep);
            let (w, d) = ((u1 - u0) / across, (v1 - v0) / deep);
            let ink = if dice.roll() < 0.8 {
                SHADES[shade % 7]
            } else {
                SHADES[(dice.roll() * 7.0) as usize % 7]
            };
            let drop = dice.roll() * 0.08;
            site.cuboid(
                s,
                ink,
                [u + 0.04, u + w - 0.04],
                [low, high - drop],
                [v + 0.04, v + d - 0.04],
            );
        }
    }
}

pub fn draw(s: &mut Scene) {
    let mut dice = Dice(1904);
    for (k, r, high) in PACKS {
        pile(s, &SITES[k], r, [floor(k), floor(k) + high], &mut dice);
    }
    for (k, [a, b], v) in TRACKS {
        let site = &SITES[k];
        let y = floor(k);
        for side in [-1.2, 1.2] {
            site.cuboid(s, STEEL, [a, b], [y, y + 0.03], [v + side - 0.05, v + side + 0.05]);
        }
        for side in [-1.9, 1.9] {
            site.cuboid(
                s,
                C(0xc9a53a),
                [a + 6.0, b - 6.0],
                [y, y + 0.015],
                [v + side - 0.06, v + side + 0.06],
            );
        }
    }
    for (k, [u0, v0, u1, v1], high, ..) in KILNS {
        let site = &SITES[k];
        let y = floor(k);
        // The steel that holds a kiln together, and the pipes for gas along it.
        let count = ((v1 - v0) / 3.5) as usize;
        for i in 0..=count {
            let v = v0 + 0.3 + (v1 - v0 - 0.6) * i as f32 / count as f32;
            for u in [u0 - 0.03, u1 + 0.03] {
                site.cuboid(s, STEEL, [u - 0.05, u + 0.05], [y, y + high], [v - 0.07, v + 0.07]);
            }
        }
        for u in [u0 - 0.17, u1 + 0.17] {
            for h in [2.5, 3.0] {
                site.cuboid(
                    s,
                    if h < 2.8 { C(0xc9a53a) } else { PIPE },
                    [u - 0.05, u + 0.05],
                    [y + h, y + h + 0.1],
                    [v0 + 1.0, v1 - 1.0],
                );
            }
        }
        let mid = (u0 + u1) / 2.0;
        site.cuboid(
            s,
            PIPE,
            [mid - 0.45, mid + 0.45],
            [y + high + 0.5, y + high + 1.3],
            [v0 + 6.0, v1 - 6.0],
        );
    }
    // The belts that carry clay to the presses, high under the roof.
    let up = |k: usize, [u, y, v]: [f32; 3]| SITES[k].p3(u, y, v);
    for (k, a, b) in [
        (A, [2.0, 6.0, 86.0], [-6.6, 2.6, 71.5]),
        (A, [2.0, 5.8, 86.0], [39.6, 2.6, 113.5]),
        (A, [40.0, 4.4, 116.0], [63.6, 2.6, 125.5]),
        (B, [21.5, 4.2, 4.0], [11.6, 1.6, 25.5]),
        (B, [21.5, 4.3, 4.0], [32.5, 1.6, 8.5]),
    ] {
        let (a, b) = (up(k, a), up(k, b));
        beam(s, C(0x9b9687), a, b, [0.9, 0.35]);
        beam(s, C(0x2f2d2b), a + Vec3::Y * 0.2, b + Vec3::Y * 0.2, [0.6, 0.06]);
    }
}
