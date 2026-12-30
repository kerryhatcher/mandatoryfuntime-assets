//! The front of the main hospital, the canopies' posts, the signs and the helipad.

use super::{blocks::CREAM, *};

const SHADE: Ink = C(0x1a1b1e);
const PIER: Ink = C(0xd9cfb8);
/// The middle of the helipad, on the map.
const PAD: Vec2 = Vec2::new(246.0, -1403.5);

/// The front of the hospital, `v` metres out, with `u` as its own.
fn front(v: f32) -> Face {
    let at = FRAME.at(0.0, v);
    Face::new(Vec3::new(at.x, 0.0, at.y), Vec3::new(FRAME.v.x, 0.0, FRAME.v.y))
}

/// The posts of the canopies, with the height of the roof over each.
fn posts() -> Vec<(Vec2, f32)> {
    [
        (76.6, 21.8, 12.2),
        (86.0, 21.8, 12.2),
        (86.0, 9.0, 12.2),
        (99.4, 23.8, 11.2),
        (105.0, 30.0, 11.2),
        (94.0, 39.6, 11.2),
        (-43.8, 68.0, 9.2),
        (-39.2, 61.6, 9.2),
        (-99.4, 40.4, 7.4),
        (-91.0, 40.4, 7.4),
        (-87.4, 74.6, 5.2),
        (-74.0, 82.4, 5.2),
        (-60.6, 90.0, 5.2),
        (-47.2, 97.8, 5.2),
        (-35.4, 104.6, 5.2),
    ]
    .map(|(u, v, y)| (FRAME.at(u, v), y))
    .to_vec()
}

pub fn paint(s: &mut Scene, tile: IVec2) {
    let pad = Frame { origin: PAD, ..FRAME };
    s.lay(tile, Mat::Lawn, &pad.rect([-18.0, -18.0, 18.0, 18.0]), 2);
    s.lay(tile, Mat::Concrete, &pad.rect([-7.6, -7.6, 7.6, 7.6]), 3);
    s.lay(tile, Mat::Concrete, &pad.rect([-18.0, -1.2, -7.6, 1.2]), 3);
    for plan in [[-4.4, -1.5, 4.4, 1.5], [-1.5, -4.4, 1.5, -1.5], [-1.5, 1.5, 1.5, 4.4]] {
        s.lay(tile, Mat::WhitePaint, &pad.rect(plan), 4);
    }
    for plan in [[-0.9, -0.9, -0.5, 0.9], [0.5, -0.9, 0.9, 0.9], [-0.5, -0.2, 0.5, 0.2]] {
        s.lay(tile, Mat::RedCloth, &pad.rect(plan), 5);
    }
    for i in 0..9 {
        let a = -16.0 + i as f32 * 4.0;
        for plan in [
            [a - 0.9, -16.6, a + 0.9, -16.3],
            [a - 0.9, 16.3, a + 0.9, 16.6],
            [-16.6, a - 0.9, -16.3, a + 0.9],
            [16.3, a - 0.9, 16.6, a + 0.9],
        ] {
            s.lay(tile, Mat::WhitePaint, &pad.rect(plan), 3);
        }
    }
}

pub fn draw(s: &mut Scene) {
    // Piers between the windows of the upper floors, and of the two front wings.
    for (v, ranges, [low, high]) in [
        (2.3, [[-38.5, -7.2], [7.4, 38.4]], [16.9, 27.7]),
        (29.5, [[-31.5, -7.2], [0.0, 0.0]], [5.0, 16.3]),
        (31.0, [[7.4, 39.5], [0.0, 0.0]], [5.0, 16.3]),
    ] {
        let f = front(v);
        for [a, b] in ranges.into_iter().filter(|r| r[1] > r[0]) {
            // As many bays as `campus` puts windows in the wall that this is on.
            let whole = if v == 2.3 { [-38.5, 38.4] } else { [a, b] };
            let bays = ((whole[1] - whole[0] - 1.2) / 4.15f32).floor();
            let bay = |i: f32| (whole[0] + whole[1]) / 2.0 + (i - bays / 2.0) * 4.15;
            for u in (0..=bays as usize)
                .map(|i| bay(i as f32))
                .filter(|u| *u > a + 0.3 && *u < b - 0.3)
            {
                slab(s, PIER, f, [u - 0.28, u + 0.28], [low, high], [0.0, 0.24]);
            }
            if v > 3.0 {
                // The ground floor is open between the piers, and in deep shade.
                panel(s, SHADE, f, [a + 0.5, b - 0.5], [5.0, 10.2], 0.06);
                slab(s, PIER, f, [a, b], [15.7, 16.4], [0.0, 0.24]);
                for u in [a + 0.28, b - 0.28] {
                    slab(s, PIER, f, [u - 0.28, u + 0.28], [low, high], [0.0, 0.24]);
                }
            }
        }
    }
    // The middle bay, with a pair of windows to each floor.
    let f = front(14.8);
    for (row, u) in (0..4).flat_map(|row| [-1.3, 1.5].map(|u| (row, u))) {
        let y = 11.4 + row as f32 * 4.2;
        slab(s, C(0x33363a), f, [u - 1.2, u + 1.2], [y, y + 1.9], [0.0, 0.04]);
        panel(s, PANE, f, [u - 1.12, u - 0.03], [y + 0.08, y + 1.82], 0.05);
        panel(s, PANE, f, [u + 0.03, u + 1.12], [y + 0.08, y + 1.82], 0.05);
    }
    panel(s, SHADE, f, [-6.6, 6.8], [5.0, 10.2], 0.06);
    for u in [-6.9, -4.1, 0.1, 4.3, 7.1] {
        slab(s, CREAM, f, [u - 0.3, u + 0.3], [5.0, 28.5], [0.0, 0.16]);
    }
    // The name on the box over the front, by day in dark letters.
    let f = front(-5.0);

    s.letters(
        Mat::Navy,
        "REDBUD BEND HOSPITAL",
        f.p(0.0, 31.6, 0.05),
        f.right,
        f.out,
        0.136,
    );
    slab(s, M(Mat::Navy), f, [-8.6, 8.6], [29.3, 29.6], [0.0, 0.06]);
    // Masts and dishes on the roof.
    for (u, v, high) in [
        (-22.0, -9.0, 5.0),
        (-20.6, -9.0, 4.4),
        (21.6, -9.0, 9.0),
        (10.0, -9.0, 5.4),
    ] {
        let p = FRAME.at(u, v);
        cube(
            s,
            M(Mat::Steel),
            [p.x - 0.08, p.x + 0.08],
            [34.4, 34.4 + high],
            [p.y - 0.08, p.y + 0.08],
        );
    }
    for (p, roof) in posts() {
        let y = map::ground(p);
        cube(s, PIER, [p.x - 0.2, p.x + 0.2], [y - 0.3, roof], [p.y - 0.2, p.y + 0.2]);
    }
    // The flag before the middle bay.
    let p = FRAME.at(0.0, 30.0);
    let y = map::ground(p);
    cube(
        s,
        M(Mat::Steel),
        [p.x - 0.06, p.x + 0.06],
        [y - 0.2, y + 11.0],
        [p.y - 0.06, p.y + 0.06],
    );
    let flag = Face::new(Vec3::new(p.x, y + 9.2, p.y), Vec3::new(FRAME.v.x, 0.0, FRAME.v.y));
    for i in 0..7 {
        let v = i as f32 * 0.23;
        slab(
            s,
            if i % 2 == 0 { C(0xa82f35) } else { C(0xe6e2d8) },
            flag,
            [0.08, 2.4],
            [v, v + 0.23],
            [-0.01, 0.01],
        );
    }
    slab(s, C(0x2a3a66), flag, [0.08, 1.0], [0.8, 1.62], [-0.016, 0.016]);
}
