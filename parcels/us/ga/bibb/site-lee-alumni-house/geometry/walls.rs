//! The boards, windows and doors.

use super::*;

/// Lines of clapboard, and white boards at the corners.
fn boards(s: &mut Scene, f: Face, [u0, u1]: [f32; 2], [low, high]: [f32; 2]) {
    clapboards(s, LAP, f, [u0, u1], [low, high], 0.22);
    for u in [u0 + 0.08, u1 - 0.08] {
        slab(s, WHITE, f, [u - 0.08, u + 0.08], [low, high], [0.0, 0.03]);
    }
}

/// A tall sash with two panes over two.
fn window(s: &mut Scene, f: Face, u: f32, half: f32, [foot, top]: [f32; 2]) {
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.1, u + half + 0.1],
        [foot - 0.06, top + 0.14],
        [0.0, 0.04],
    );
    let middle = (foot + top) / 2.0;
    for v in [[foot, middle - 0.02], [middle + 0.02, top]] {
        panel(s, M(Mat::Glass), f, [u - half, u + half], v, 0.05);
        slab(s, WHITE, f, [u - 0.015, u + 0.015], v, [0.05, 0.06]);
    }
}

pub fn draw(s: &mut Scene) {
    let [x0, z0, x1, z1] = HOUSE;
    let front = north(z0);
    boards(s, front, [-x1, -x0], [LOWER, EAVES - 0.2]);
    boards(s, east(x1), [-z1, -z0], [LOW_EAVES + 0.2, EAVES - 0.2]);
    boards(s, east(x1), [-1612.0, -z0], [LOWER, LOW_EAVES - 0.1]);
    boards(s, west(x0), [z0, z1], [LOW_EAVES + 0.2, EAVES - 0.2]);
    boards(s, west(x0), [z0, 1617.0], [LOWER, LOW_EAVES - 0.1]);
    boards(s, south(z1), [x0, x1], [LOW_EAVES + 1.4, EAVES - 0.2]);
    boards(s, south(SOUTH), [WEST_END, EAST_END], [LOWER, LOW_EAVES - 0.1]);
    boards(s, east(EAST_END), [-SOUTH, -1612.0], [LOWER, LOW_EAVES - 0.1]);
    boards(s, west(WEST_END), [1617.0, SOUTH], [LOWER, LOW_EAVES - 0.1]);
    boards(s, north(1612.0), [-EAST_END, -x1], [LOWER, LOW_EAVES - 0.1]);
    boards(s, north(1617.0), [-x0, -WEST_END], [LOWER, LOW_EAVES - 0.1]);
    // The front: pairs of windows down to the floor, with a door between them on both floors.
    for way in [-1.0, 1.0] {
        for at in [4.15, 5.35] {
            window(s, front, -MIDDLE + way * at, 0.48, [LOWER + 0.12, LOWER + 2.75]);
            window(s, front, -MIDDLE + way * at, 0.42, [UPPER + 0.15, UPPER + 2.4]);
        }
    }
    entrance(s, front, LOWER, false);
    entrance(s, front, UPPER, true);
    // The other sides.
    for z in [1614.0, 1618.0] {
        window(s, east(x1), -z, 0.45, [35.5, 37.4]);
        window(s, west(x0), z, 0.45, [35.5, 37.4]);
    }
    for z in [1614.4, 1617.8, 1621.2] {
        window(s, east(EAST_END), -z, 0.48, [30.4, 32.4]);
    }
    window(s, west(x0), 1611.0, 0.48, [LOWER + 0.12, LOWER + 2.6]);
    window(s, west(WEST_END), 1620.3, 0.48, [30.4, 32.4]);
    for x in [-1001.4, -997.6, -994.2, -988.6, -985.4, -981.8] {
        window(s, south(SOUTH), x, 0.45, [30.4, 32.4]);
    }
    for x in [-996.5, -991.5, -986.5] {
        window(s, south(z1), x, 0.42, [35.6, 37.4]);
    }
    // A plain door from the porch at the west into the low part.
    let f = north(1617.0);
    slab(s, WHITE, f, [999.95, 1001.05], [LOWER, LOWER + 2.35], [0.0, 0.04]);
    slab(
        s,
        C(0xe3ddc9),
        f,
        [1000.05, 1000.95],
        [LOWER, LOWER + 2.22],
        [0.04, 0.055],
    );
}

/// A door between narrow lights, under a row of small panes. The one upstairs has coloured glass.
fn entrance(s: &mut Scene, f: Face, floor: f32, colour: bool) {
    let u = -MIDDLE;
    let half = if colour { 1.25 } else { 1.45 };
    let top = floor + if colour { 2.6 } else { 2.85 };
    slab(s, WHITE, f, [u - half, u + half], [floor, top], [0.0, 0.05]);
    slab(
        s,
        WHITE,
        f,
        [u - half - 0.08, u + half + 0.08],
        [top, top + 0.12],
        [0.0, 0.08],
    );
    panel(s, M(Mat::Glass), f, [u - 0.6, u + 0.6], [top - 0.4, top - 0.14], 0.055);
    for way in [-1.0, 1.0] {
        disc(s, M(Mat::Glass), f, [u + way * (half - 0.32), top - 0.27], 0.12, 0.055);
        let at = u + way * (half - 0.32);
        panel(
            s,
            M(Mat::Glass),
            f,
            [at - 0.14, at + 0.14],
            [floor + 0.75, top - 0.6],
            0.055,
        );
        slab(
            s,
            C(0xd5d8d8),
            f,
            [at - 0.16, at + 0.16],
            [floor + 0.15, floor + 0.6],
            [0.05, 0.06],
        );
    }
    let high = top - 0.55;
    if colour {
        slab(s, DARK, f, [u - 0.55, u + 0.55], [floor, high], [0.05, 0.06]);
        panel(
            s,
            C(0x3f7a5a),
            f,
            [u - 0.42, u + 0.42],
            [floor + 0.7, high - 0.12],
            0.065,
        );
        let v = (floor + 0.58 + high) / 2.0;
        poly(
            s,
            C(0xc9b04a),
            f,
            &[[u - 0.32, v], [u, v - 0.5], [u + 0.32, v], [u, v + 0.5]],
            0.07,
        );
        disc(s, C(0x3f6fa8), f, [u, v], 0.17, 0.075);
    } else {
        for way in [-1.0, 1.0] {
            let at = u + way * 0.4;
            slab(s, DARK, f, [at - 0.385, at + 0.385], [floor, high], [0.05, 0.06]);
            panel(
                s,
                M(Mat::Glass),
                f,
                [at - 0.26, at + 0.26],
                [floor + 0.95, high - 0.15],
                0.065,
            );
            slab(
                s,
                C(0x5f656b),
                f,
                [at - 0.24, at + 0.24],
                [floor + 0.25, floor + 0.75],
                [0.06, 0.07],
            );
        }
    }
}
