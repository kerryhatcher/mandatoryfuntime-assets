//! The roofs, the alley side, and the low rooms with their doors to the yard behind.

use glam::IVec2;

use super::*;

const MEMBRANE: Ink = C(0xc9c4b8);
/// The low rooms behind: where each ends.
const ROOMS: [f32; 8] = [0.05, 7.9, 15.75, 23.9, 31.75, 39.9, 47.9, WING - 0.05];

/// The beds behind, with their mulch.
pub fn beds(s: &mut Scene, tile: IVec2) {
    for i in 0..7 {
        let (a, b) = (ROOMS[i], ROOMS[i + 1]);
        s.lay(tile, Mat::RedPaver, &SITE.plan([a, YARD, b, YARD + 0.9]), 2);
        s.lay(
            tile,
            Mat::Mulch,
            &SITE.outline(&[
                [a + 0.3, YARD + 0.9],
                [b - 0.3, YARD + 0.9],
                [(a + b) / 2.0, YARD + 3.6],
            ]),
            2,
        );
    }
}

pub fn draw(s: &mut Scene) {
    // The side on the alley.
    let f = SITE.left(0.0);
    brickwork(s, BRICK, f, [-REAR, -0.02], [FOOT, 4.6], 0.3, &[]);
    for i in 0..6 {
        let (from, to, top) = (
            0.4 + 3.36 * i as f32,
            0.4 + 3.36 * (i + 1) as f32,
            7.9 - 0.52 * i as f32,
        );
        slab(s, BRICK, f, [-to, -from], [4.6, top], [-0.3, 0.0]);
        slab(s, DARK_BRICK, f, [-to, -from], [top, top + 0.08], [-0.34, 0.05]);
    }

    let f = SITE.behind(REAR);
    let windows: Vec<Gap> = (0..14)
        .map(|i| Gap::new(-(2.0 + 4.0 * i as f32), 0.5, [1.0, 3.0], 0.0))
        .collect();
    brickwork(s, BRICK, f, [-WING, 0.0], [FOOT, 4.75], 0.3, &windows);
    for w in &windows {
        cased(s, f, w, None);
    }
    wing(s);
    roofs(s);
}

/// The wing along Third Street, in two parts.
fn wing(s: &mut Scene) {
    let f = SITE.left(WING);
    brickwork(
        s,
        BRICK,
        f,
        [-FAR, -REAR],
        [FOOT, 4.95],
        0.3,
        &[Gap::new(-28.0, 0.5, [0.9, 2.9], 0.0)],
    );
    cased(s, f, &Gap::new(-28.0, 0.5, [0.9, 2.9], 0.0), None);
    let f = SITE.behind(FAR);
    let mut windows = Vec::new();
    for u in [58.6, 62.6] {
        windows.extend([Gap::new(-u, 0.5, [0.9, 2.9], 0.0), Gap::new(-u, 0.5, [-3.2, -1.2], 0.0)]);
    }
    brickwork(s, BRICK, f, [-END, -WING], [FOOT, 4.95], 0.3, &windows);
    for w in &windows {
        cased(s, f, w, None);
    }
    for (v0, v1, y) in [(REAR + 0.02, 24.3, 4.72), (24.3, FAR - 0.28, 4.84)] {
        SITE.cuboid(s, MEMBRANE, [WING + 0.28, END - 0.28], [y - 0.1, y], [v0, v1]);
    }
    SITE.cuboid(
        s,
        DARK_BRICK,
        [WING - 0.03, END + 0.03],
        [4.95, 5.03],
        [FAR - 0.34, FAR + 0.03],
    );
    SITE.cuboid(
        s,
        DARK_BRICK,
        [WING - 0.03, WING + 0.32],
        [4.95, 5.03],
        [REAR + 0.03, FAR - 0.34],
    );
    SITE.cuboid(
        s,
        DARK_BRICK,
        [END - 0.32, END + 0.03],
        [4.9, 5.02],
        [REAR + 0.03, FAR - 0.34],
    );
}

fn roofs(s: &mut Scene) {
    let roof = |v: f32| 6.85 - 0.102 * v;
    for i in 0..4 {
        let (a, b) = (ENDS[i] + 0.28, ENDS[i + 1] - 0.28);
        SITE.slope(
            s,
            [MEMBRANE; 2],
            &[
                [a, roof(0.28), 0.28],
                [b, roof(0.28), 0.28],
                [b, roof(REAR - 0.05), REAR - 0.05],
                [a, roof(REAR - 0.05), REAR - 0.05],
            ],
        );
        if i > 0 {
            // The wall between two roofs shows over both.
            for k in 0..6 {
                let (from, to, top) = (
                    0.32 + 3.36 * k as f32,
                    0.32 + 3.36 * (k + 1) as f32,
                    7.6 - 0.42 * k as f32,
                );
                SITE.cuboid(s, BRICK, [ENDS[i] - 0.25, ENDS[i] + 0.25], [4.4, top], [from, to]);
            }
        }
        for [u, v] in [[4.0, 7.2], [11.6, 7.0], [4.2, 14.7], [11.9, 14.7]] {
            let (u, y) = (a + u, roof(v));
            SITE.cuboid(
                s,
                C(0xa5a9a8),
                [u - 0.45, u + 0.45],
                [y - 0.1, y + 0.85],
                [v - 0.6, v + 0.6],
            );
            let p = SITE.at(u, v);
            drum(s, C(0x3a3f42), [p.x, p.y], (y + 0.85, 0.35), (y + 0.88, 0.35), 10, 0.0);
        }
        for [u, v] in [
            [7.6, 3.4],
            [7.9, 5.2],
            [7.4, 18.6],
            [8.3, 18.2],
            [0.8, 11.0],
            [14.6, 10.4],
        ] {
            let (p, y) = (SITE.at(a + u, v), roof(v));
            lathe(
                s,
                C(0xb8bcbb),
                [p.x, p.y],
                &[
                    (y - 0.1, 0.09),
                    (y + 0.4, 0.09),
                    (y + 0.45, 0.2),
                    (y + 0.55, 0.2),
                    (y + 0.65, 0.05),
                ],
                8,
                0.0,
            );
        }
        SITE.cuboid(
            s,
            C(0x5a4540),
            [a + 7.4, a + 8.3],
            [roof(10.6) - 0.1, roof(10.6) + 0.35],
            [10.2, 11.0],
        );
    }
    // The air conditioners on a frame, from the second building to the third.
    for v in [13.2, 14.1] {
        SITE.cuboid(
            s,
            C(0x6d7272),
            [24.0, 40.6],
            [roof(v) + 0.95, roof(v) + 1.02],
            [v - 0.04, v + 0.04],
        );
    }
    for i in 0..15 {
        let (u, y) = (24.3 + 1.1 * i as f32, roof(13.65));
        SITE.cuboid(s, C(0xa5a9a8), [u, u + 0.75], [y + 1.0, y + 1.75], [13.3, 14.0]);
        SITE.cuboid(s, C(0x6d7272), [u - 0.04, u + 0.04], [y - 0.1, y + 0.98], [13.62, 13.7]);
    }
}
