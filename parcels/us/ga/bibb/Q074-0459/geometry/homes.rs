//! The homes, half done: gray walls below, two floors in white wrap with windows, one where the windows are only cut into it, and above that bare studs.

use super::*;

/// The walls: the left end as one looks at them, the way they look, their length, where the windows are, and whether they stand on the street.
struct Side {
    left: [f32; 2],
    out: Vec2,
    long: f32,
    windows: &'static [f32],
    street: bool,
}

const WALTON_WINDOWS: [f32; 19] = [
    1.8, 4.4, 7.6, 11.1, 14.6, 18.3, 21.8, 25.6, 29.2, 33.0, 36.5, 40.3, 43.8, 47.5, 49.9, 54.0, 57.7, 62.4, 64.4,
];
const PLUM_WINDOWS: [f32; 18] = [
    1.7, 5.1, 8.4, 11.9, 15.1, 18.6, 21.9, 25.4, 28.7, 32.2, 35.4, 38.9, 42.2, 45.7, 49.0, 52.4, 56.2, 60.1,
];

const SIDES: [Side; 15] = [
    Side {
        left: [-257.3, 424.1],
        out: WALTON,
        long: 65.55,
        windows: &WALTON_WINDOWS,
        street: true,
    },
    Side {
        left: [-277.3, 495.6],
        out: Vec2::Y,
        long: 62.2,
        windows: &PLUM_WINDOWS,
        street: true,
    },
    Side {
        left: [-215.1, 495.6],
        out: Vec2::X,
        long: 20.8,
        windows: &[12.5, 15.5, 19.0],
        street: true,
    },
    Side {
        left: [-252.4, 424.1],
        out: Vec2::NEG_Y,
        long: 4.9,
        windows: &[2.4],
        street: false,
    },
    Side {
        left: [-294.6, 478.0],
        out: Vec2::Y,
        long: 17.3,
        windows: &[],
        street: false,
    },
    Side {
        left: [-277.3, 478.0],
        out: Vec2::NEG_X,
        long: 17.6,
        windows: &[],
        street: false,
    },
    Side {
        left: [-259.2, 460.0],
        out: Vec2::Y,
        long: 6.8,
        windows: &[2.0, 5.0],
        street: false,
    },
    Side {
        left: [-259.2, 464.1],
        out: Vec2::X,
        long: 4.1,
        windows: &[],
        street: false,
    },
    Side {
        left: [-271.3, 464.1],
        out: Vec2::Y,
        long: 12.1,
        windows: &[2.0, 6.0, 10.0],
        street: false,
    },
    Side {
        left: [-275.3, 470.0],
        out: vec2(0.8277, 0.5612),
        long: 7.13,
        windows: &[],
        street: false,
    },
    Side {
        left: [-275.3, 477.5],
        out: Vec2::X,
        long: 7.5,
        windows: &[],
        street: false,
    },
    Side {
        left: [-252.3, 477.5],
        out: Vec2::NEG_Y,
        long: 23.0,
        windows: &[4.5, 8.5, 13.5, 17.5],
        street: false,
    },
    Side {
        left: [-246.6, 484.8],
        out: Vec2::X,
        long: 10.0,
        windows: &[5.0],
        street: false,
    },
    Side {
        left: [-234.6, 484.8],
        out: Vec2::NEG_Y,
        long: 12.0,
        windows: &[],
        street: false,
    },
    Side {
        left: [-234.6, 474.8],
        out: Vec2::NEG_X,
        long: 10.0,
        windows: &[3.0, 7.0],
        street: false,
    },
];

pub fn draw(s: &mut Scene) {
    let mut m = Model::default();
    for y in [FLOORS[5], FLOORS[6]] {
        m.floor(HOMES.to_vec(), y, 0.4, Mat::Pine, Mat::Pine);
    }
    m.draw(s);
    for (i, side) in SIDES.iter().enumerate() {
        let f = face(side.left, side.out);
        slab(s, GRAY, f, [0.0, side.long], [FOOT, FLOORS[2]], [-0.2, 0.0]);
        slab(s, WRAP, f, [0.0, side.long], [FLOORS[2], FLOORS[5] - 0.4], [-0.2, 0.06]);
        // The strips of the wrap overlap, one to a floor.
        for y in &FLOORS[3..5] {
            panel(s, C(0xd5dade), f, [0.0, side.long], [y - 0.05, *y], 0.065);
        }
        for floor in 2..5 {
            for (k, &u) in side.windows.iter().enumerate() {
                window(s, f, u, FLOORS[floor], floor == 4, (k * 7 + floor * 3 + i) % 4);
            }
        }
        // Studs on the fifth floor. On the sixth only the wing on Plum Street has them so far.
        studs(s, f, side.long, FLOORS[5], FLOORS[6] - 0.4);
        if matches!(i, 1 | 2 | 5) {
            studs(s, f, side.long, FLOORS[6], FLOORS[7]);
        } else if side.street {
            // A rail where the floor ends.
            for y in [0.55, 1.1] {
                slab(
                    s,
                    M(Mat::Yellow),
                    f,
                    [0.0, side.long],
                    [FLOORS[6] + y - 0.04, FLOORS[6] + y],
                    [-0.1, -0.05],
                );
            }
        }
    }
    walton_front(s);
    plum_front(s);
    corridors(s);
}

/// A window in the wrap, or only a cut in it with the flap that hangs out of it.
fn window(s: &mut Scene, f: Face, u: f32, floor: f32, cut: bool, turn: usize) {
    let (low, high) = (floor + 0.55, floor + 2.05);
    if !cut {
        slab(s, C(0x2c3035), f, [u - 0.92, u + 0.92], [low, high], [0.0, 0.09]);
        for side in [-0.45, 0.45] {
            panel(
                s,
                M(Mat::Glass),
                f,
                [u + side - 0.38, u + side + 0.38],
                [low + 0.07, high - 0.07],
                0.1,
            );
        }
        return;
    }
    let (half, tall) = [(0.85, 1.4), (0.7, 0.8), (0.9, 0.6), (0.55, 1.2)][turn];
    panel(s, DARK, f, [u - half, u + half], [high - tall, high], 0.07);
    if turn != 0 {
        slab(
            s,
            WRAP,
            f,
            [u - half, u + half * 0.6],
            [high - tall - 0.35, high - tall + 0.05],
            [0.06, 0.16],
        );
    }
}

fn studs(s: &mut Scene, f: Face, long: f32, low: f32, high: f32) {
    let count = (long / 0.8).round().max(1.0) as usize;
    for i in 0..=count {
        let u = 0.05 + (long - 0.1) * i as f32 / count as f32;
        slab(s, WOOD, f, [u - 0.03, u + 0.03], [low, high - 0.1], [-0.16, -0.02]);
    }
    for y in [low, high - 0.1] {
        slab(s, WOOD, f, [0.0, long], [y, y + 0.08], [-0.16, -0.02]);
    }
}

/// D.T. Walton Sr. Way, on the ground: the way into the deck, shop fronts shut with boards, and at the far end only metal studs.
fn walton_front(s: &mut Scene) {
    let f = face(SIDES[0].left, WALTON);
    let y = FLOORS[1];
    panel(s, DARK, f, [1.0, 10.2], [y - 0.8, y + 3.6], 0.01);
    for u in [0.7, 5.3, 10.5] {
        slab(s, GRAY, f, [u - 0.3, u + 0.3], [y - 1.0, y + 3.7], [0.0, 0.12]);
    }
    for [a, b] in [[12.7, 15.3], [17.6, 22.7], [25.2, 29.6], [32.1, 37.3], [39.4, 43.0]] {
        slab(s, BOARD, f, [a, b], [y, y + 2.45], [0.0, 0.05]);
        for k in 1..((b - a) / 1.22) as usize + 1 {
            panel(
                s,
                C(0x8d6733),
                f,
                [a + k as f32 * 1.22 - 0.012, a + k as f32 * 1.22 + 0.012],
                [y, y + 2.45],
                0.055,
            );
        }
    }
    panel(s, DARK, f, [46.0, 65.2], [y - 0.4, y + 3.4], 0.01);
    for i in 0..=32 {
        let u = 46.0 + i as f32 * 0.6;
        slab(
            s,
            M(Mat::Steel),
            f,
            [u - 0.025, u + 0.025],
            [y - 0.4, y + 3.4],
            [0.01, 0.1],
        );
    }
}

/// Plum Street, below the wrap: two rows of dark windows, the tall ones of the lobby at the left, and the two doors for deliveries at the right.
fn plum_front(s: &mut Scene) {
    let f = face(SIDES[1].left, Vec2::Y);
    for u in [2.6, 8.5, 14.5] {
        for [low, high] in [[12.9, 14.5], [15.1, 17.4]] {
            panel(s, DARK, f, [u - 1.8, u + 1.8], [low, high], 0.02);
        }
    }
    for &u in &PLUM_WINDOWS[5..] {
        slab(s, C(0x2c3035), f, [u - 0.92, u + 0.92], [15.1, 16.6], [0.0, 0.04]);
        panel(s, M(Mat::Glass), f, [u - 0.84, u + 0.84], [15.18, 16.52], 0.05);
    }
    for pair in PLUM_WINDOWS[6..16].chunks(2) {
        let ground = map::ground(vec2(SIDES[1].left[0] + pair[0], 496.5));
        panel(
            s,
            BOARD,
            f,
            [pair[0] - 0.55, pair[0] + 0.55],
            [ground, ground + 2.2],
            0.02,
        );
        panel(
            s,
            DARK,
            f,
            [pair[1] - 0.92, pair[1] + 0.92],
            [ground + 0.9, ground + 2.4],
            0.02,
        );
    }
    for [a, b] in [[54.8, 57.6], [59.2, 61.0]] {
        panel(s, DARK, f, [a, b], [FOOT, 12.6], 0.02);
    }
    // On the end, two rows of three.
    let f = face(SIDES[2].left, Vec2::X);
    for u in [12.5, 15.5, 19.0] {
        for low in [11.9, 15.1] {
            panel(s, DARK, f, [u - 0.92, u + 0.92], [low, low + 1.5], 0.02);
        }
    }
}

/// The walls of the corridors on the floor of bare studs, and packs of boards on the floor above.
fn corridors(s: &mut Scene) {
    for (left, out, long) in [
        ([-275.0, 485.2], Vec2::Y, 59.6),
        ([-275.0, 486.6], Vec2::Y, 59.6),
        ([-260.6, 437.6], WALTON, 46.0),
    ] {
        studs(s, face(left, out), long, FLOORS[5], FLOORS[6] - 0.4);
    }
    for (x, z, turn) in [
        (-262.0, 440.0, WALTON),
        (-268.0, 449.0, WALTON),
        (-283.0, 472.0, WALTON),
        (-256.0, 452.0, Vec2::X),
    ] {
        let f = face([x, z], turn);
        slab(s, WOOD, f, [-1.2, 1.2], [FLOORS[6] + 0.1, FLOORS[6] + 0.9], [-0.6, 0.6]);
        slab(s, GRAY, f, [-1.0, -0.9], [FLOORS[6], FLOORS[6] + 0.1], [-0.6, 0.6]);
        slab(s, GRAY, f, [0.9, 1.0], [FLOORS[6], FLOORS[6] + 0.1], [-0.6, 0.6]);
    }
}
