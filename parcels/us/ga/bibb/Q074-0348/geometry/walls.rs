//! The pink brick walls, windows under stone lintels that step up in the middle, and the doors.

use super::*;

pub const UPSTAIRS: [f32; 2] = [27.65, 29.5];
pub const DOWNSTAIRS: [f32; 2] = [23.45, 25.55];
pub const ROW: [f32; 4] = [-406.15, -403.05, -396.65, -393.55];
/// The windows in the eastern and in the western side.
pub const SIDES: [f32; 4] = [296.2, 292.5, 289.5, 286.6];
pub const WESTERN: [f32; 4] = [296.6, 292.8, 290.3, 286.6];
/// The small windows of the basement in the west: from and to along the wall, foot and top.
const LOW: [[f32; 4]; 4] = [
    [296.75, 297.45, 21.63, 22.0],
    [292.6, 293.4, 21.36, 21.81],
    [289.25, 290.15, 21.25, 21.86],
    [286.9, 287.7, 20.8, 21.2],
];

/// Six panes over six, with a stone lintel in one piece.
fn window(s: &mut Scene, f: Face, u: f32, [foot, top]: [f32; 2]) {
    let half = 0.5;
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.06, u + half + 0.06],
        [foot, top + 0.04],
        [0.0, 0.035],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.12, u + half + 0.12],
        [foot - 0.1, foot],
        [0.0, 0.075],
    );
    lintel(s, f, u, half, top + 0.04);
    let middle = (foot + top) / 2.0;
    for v in [[foot + 0.06, middle - 0.025], [middle + 0.025, top - 0.03]] {
        panel(s, M(Mat::Glass), f, [u - half + 0.03, u + half - 0.03], v, 0.04);
        for i in 1..3 {
            let at = u - half + i as f32 * half * 2.0 / 3.0;
            slab(s, CREAM, f, [at - 0.012, at + 0.012], v, [0.04, 0.05]);
        }
        let at = (v[0] + v[1]) / 2.0;
        slab(
            s,
            CREAM,
            f,
            [u - half + 0.03, u + half - 0.03],
            [at - 0.012, at + 0.012],
            [0.04, 0.049],
        );
    }
}

fn lintel(s: &mut Scene, f: Face, u: f32, half: f32, low: f32) {
    slab(
        s,
        CREAM,
        f,
        [u - half - 0.24, u + half + 0.24],
        [low, low + 0.17],
        [0.0, 0.045],
    );
    slab(
        s,
        CREAM,
        f,
        [u - half * 0.6, u + half * 0.6],
        [low + 0.17, low + 0.24],
        [0.0, 0.045],
    );
}

pub fn draw(s: &mut Scene) {
    courses(s);
    let f = south(FRONT);
    for x in ROW {
        window(s, f, x, DOWNSTAIRS);
        window(s, f, x, UPSTAIRS);
        // A wooden panel under each window of the balcony.
        slab(
            s,
            CREAM,
            f,
            [x - 0.52, x + 0.52],
            [UPPER, UPSTAIRS[0] - 0.1],
            [0.0, 0.03],
        );
        slab(
            s,
            SHADE,
            f,
            [x - 0.4, x + 0.4],
            [UPPER + 0.15, UPSTAIRS[0] - 0.22],
            [0.03, 0.04],
        );
    }
    entrance(s, f);
    upper_door(s, f);
    for storey in [UPSTAIRS, DOWNSTAIRS] {
        for z in WESTERN {
            window(s, west(WEST), z, storey);
        }
    }
    basement(s, f);
    for storey in [UPSTAIRS, DOWNSTAIRS, [20.1, 21.6]] {
        for z in SIDES {
            window(s, east(EAST), -z, storey);
        }
        for x in ROW {
            window(s, north(BACK), -x, storey);
        }
    }
    back(s);
}

/// The openings of the basement in the west and in the front, and the pipes from the roof in the west.
fn basement(s: &mut Scene, front: Face) {
    let side = west(WEST);
    let small = |s: &mut Scene, f: Face, [a, b, foot, top]: [f32; 4]| {
        slab(s, CREAM, f, [a, b], [foot, top], [0.0, 0.05]);
        panel(
            s,
            M(Mat::Glass),
            f,
            [a + 0.06, b - 0.06],
            [foot + 0.05, top - 0.05],
            0.056,
        );
        let middle = (a + b) / 2.0;
        slab(
            s,
            CREAM,
            f,
            [middle - 0.015, middle + 0.015],
            [foot + 0.05, top - 0.05],
            [0.05, 0.064],
        );
    };
    for at in LOW {
        small(s, side, at);
    }
    small(s, front, [-394.36, -393.44, 20.95, 21.9]);
    let door = -396.24;
    slab(s, CREAM, front, [door - 0.47, door + 0.47], [19.7, 21.92], [0.0, 0.045]);
    slab(
        s,
        C(0x5a4a42),
        front,
        [door - 0.38, door + 0.38],
        [19.7, 21.84],
        [0.045, 0.06],
    );
    for z in [297.75, 288.7] {
        slab(
            s,
            CREAM,
            side,
            [z - 0.045, z + 0.045],
            [FOOT + 0.5, EAVES - 0.42],
            [0.06, 0.14],
        );
    }
}

/// The courses of the brick, the foot that stands out a little, and its white line.
fn courses(s: &mut Scene) {
    for (f, line) in [
        (south(FRONT), [WEST, EAST]),
        (north(BACK), [-EAST, -WEST]),
        (east(EAST), [-FRONT, -BACK]),
        (west(WEST), [BACK, FRONT]),
    ] {
        for i in 0..24 {
            let v = FLOOR + 0.3 + i as f32 * 0.3;
            // The front door is left free.
            let door = MIDDLE - 0.98..MIDDLE + 0.98;
            let parts = if f.out == Vec3::Z && v < 25.45 {
                vec![[line[0], door.start], [door.end, line[1]]]
            } else {
                vec![line]
            };
            for part in parts {
                slab(s, C(0xcf9ca5), f, part, [v - 0.012, v], [0.0, 0.006]);
            }
        }
        slab(s, PINK, f, line, [FOOT, FLOOR - 0.16], [0.0, 0.03]);
        slab(s, CREAM, f, line, [FLOOR - 0.16, FLOOR - 0.02], [0.0, 0.055]);
    }
}

/// The frame of the door, narrow lights of coloured glass at its sides, and a row of panes over it.
fn entrance(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    let [half, high] = rooms::DOOR;
    for u in [[m - 0.98, m - half], [m + half, m + 0.98]] {
        slab(s, CREAM, f, u, [FLOOR, 25.4], [0.0, 0.03]);
    }
    slab(s, CREAM, f, [m - half, m + half], [FLOOR + high, 25.4], [0.0, 0.03]);
    for (own, u) in [
        (east(m - half), [0.004 - FRONT, 0.396 - FRONT]),
        (west(m + half), [FRONT - 0.396, FRONT - 0.004]),
    ] {
        slab(s, CREAM, own, u, [FLOOR + 0.004, FLOOR + high], [0.0, 0.006]);
    }
    lintel(s, f, m, 0.95, 25.4);
    for i in 0..5 {
        let u = m + (i as f32 - 2.0) * 0.34;
        panel(s, M(Mat::Glass), f, [u - 0.15, u + 0.15], [25.03, 25.3], 0.036);
    }
    for way in [-1.0, 1.0] {
        let u = m + way * 0.72;
        slab(s, C(0x23262e), f, [u - 0.12, u + 0.12], [23.6, 24.9], [0.03, 0.036]);
        for (i, paint) in [C(0x6f7f96), C(0x8c5a78), C(0xa3445a), C(0x8c5a78), C(0x6f7f96)]
            .into_iter()
            .enumerate()
        {
            let v = 23.75 + i as f32 * 0.25;
            poly(
                s,
                paint,
                f,
                &[[u - 0.08, v], [u, v - 0.1], [u + 0.08, v], [u, v + 0.1]],
                0.041,
            );
        }
        slab(s, SHADE, f, [u - 0.14, u + 0.14], [FLOOR + 0.12, 23.45], [0.03, 0.04]);
    }
    // A dark plaque beside the door.
    slab(s, C(0x33302c), f, [m + 1.18, m + 1.42], [24.0, 24.3], [0.0, 0.03]);
}

/// The door to the balcony: two leaves of glass, under two small lights.
fn upper_door(s: &mut Scene, f: Face) {
    let m = MIDDLE;
    slab(s, CREAM, f, [m - 0.6, m + 0.6], [UPPER, 29.55], [0.0, 0.035]);
    lintel(s, f, m, 0.55, 29.55);
    for way in [-1.0, 1.0] {
        for i in 0..2 {
            let u = m + way * (0.14 + i as f32 * 0.21);
            panel(s, M(Mat::Glass), f, [u - 0.08, u + 0.08], [29.18, 29.38], 0.04);
        }
        slab(
            s,
            C(0xc9ccd2),
            f,
            [m + way * 0.27 - 0.25, m + way * 0.27 + 0.25],
            [UPPER + 0.03, 28.98],
            [0.035, 0.05],
        );
        for i in 0..4 {
            for u in [-0.075, 0.075] {
                let (u, v) = (m + way * 0.27 + u, 27.25 + i as f32 * 0.42);
                panel(s, M(Mat::Glass), f, [u - 0.065, u + 0.065], [v, v + 0.38], 0.055);
            }
        }
    }
}

/// The wooden deck behind, with a door to it.
fn back(s: &mut Scene) {
    let [x0, z0, x1, z1] = DECK;
    let wood = C(0x8a7a68);
    cube(s, wood, [x0, x1], [FLOOR - 0.2, FLOOR], [z0, z1 - 0.06]);
    for x in [x0 + 0.08, (x0 + x1) / 2.0, x1 - 0.08] {
        cube(
            s,
            wood,
            [x - 0.07, x + 0.07],
            [FOOT - 0.6, FLOOR + 1.0],
            [z0 + 0.01, z0 + 0.15],
        );
    }
    let sides = [
        (north(z0 + 0.08), [-x1, -x0]),
        (west(x0 + 0.08), [z0 + 0.15, z1 - 0.06]),
        (east(x1 - 0.08), [0.06 - z1, -z0 - 0.15]),
    ];
    for (f, line) in sides {
        for v in [0.15, 0.95] {
            slab(s, wood, f, line, [FLOOR + v - 0.08, FLOOR + v], [-0.03, 0.03]);
        }
        let count = ((line[1] - line[0]) / 0.16) as usize;
        for i in 0..count {
            let u = line[0] + (i as f32 + 0.5) * (line[1] - line[0]) / count as f32;
            slab(
                s,
                wood,
                f,
                [u - 0.02, u + 0.02],
                [FLOOR + 0.1, FLOOR + 0.9],
                [-0.02, 0.02],
            );
        }
    }
    let f = north(BACK);
    slab(s, CREAM, f, [394.55, 395.65], [FLOOR, 24.9], [0.0, 0.035]);
    slab(s, C(0x5a4a42), f, [394.65, 395.55], [FLOOR + 0.02, 24.8], [0.035, 0.05]);
}
