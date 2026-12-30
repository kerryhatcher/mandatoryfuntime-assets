//! The boards and stucco of the walls, the windows, the lower doors with small pediments, and the cornice.

use super::*;

const TALL: Sash = Sash {
    panes: [3, 2],
    shutters: true,
    cornice: true,
};
const PLAIN: Sash = Sash {
    panes: [3, 2],
    shutters: false,
    cornice: true,
};
const SMALL: Sash = Sash {
    panes: [2, 2],
    shutters: false,
    cornice: false,
};

/// The doors at the back of 939, 937 and 931.
pub const BACK_DOORS: [f32; 3] = [HOUSE[0] + 4.5 * BAY, HOUSE[0] + 7.5 * BAY, HOUSE[0] + 10.5 * BAY];

pub fn draw(s: &mut Scene) {
    // The walls of 945 come with its rooms.
    let ([_, v0, u1, v1], far) = (HOUSE, LOW[3]);
    let faces = [
        (SITE.facing(v0), [PARTY, u1], 12.35),
        (SITE.right(u1), [v0, v1], EAVES),
        (SITE.right(u1), [v1, far], 12.45),
        (SITE.behind(far), [-u1, -PARTY], 12.45),
    ];
    for (f, line, top) in faces {
        slab(s, STUCCO, f, line, [FOOT, BOARDS], [0.0, 0.03]);
        slab(s, SHADE, f, line, [BOARDS, BOARDS + 0.07], [0.0, 0.05]);
        clapboards(s, LINE, f, line, [BOARDS + 0.07, top], 0.16);
    }
    for (f, u) in [(SITE.facing(v0), u1 - 0.18), (SITE.right(u1), v0)] {
        slab(s, WHITE, f, [u, u + 0.18], [BOARDS + 0.07, 12.35], [0.0, 0.035]);
    }
    front(s);
    for v in [3.4, 8.9] {
        window(s, &PAINT, SITE.right(u1), [v, 0.46], [9.85, 11.75], PLAIN);
        window(s, &PAINT, SITE.right(u1), [v, 0.44], [13.45, 15.2], PLAIN);
    }
    for v in [3.0, 5.2, 7.6] {
        window(s, &PAINT, SITE.right(u1), [v, 0.3], [7.35, 8.3], SMALL);
    }
    let back = SITE.behind(far);
    for i in 3..BAYS {
        let u = -bay(i);
        if i % 3 == 1 {
            leaf(
                s,
                back,
                [u, 0.45],
                [FLOOR + 0.01, FLOOR + 2.1],
                [C(0x4d5a55), C(0x3a4541)],
            );
            continue;
        }
        window(
            s,
            &PAINT,
            back,
            [u, 0.42],
            [10.0, 11.6],
            Sash {
                cornice: false,
                ..PLAIN
            },
        );
    }
    cornice(s);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(HOUSE[1]);
    for i in [3, 4, 7, 8, 9, 10] {
        window(s, &PAINT, f, [bay(i), 0.46], [9.75, 11.75], TALL);
    }
    // Under each house: a door with a small pediment nearer its porch, and a window.
    for i in [1, 4, 7, 10] {
        let u = bay(i);
        slab(s, WHITE, f, [u - 0.55, u + 0.55], [6.5, 8.55], [0.03, 0.07]);
        leaf(
            s,
            f.moved(0.0, 0.0, 0.07),
            [u, 0.43],
            [6.55, 8.45],
            [C(0x2a302e), C(0x1b201e)],
        );
        slab(s, WHITE, f, [u - 0.72, u + 0.72], [8.55, 8.63], [0.03, 0.3]);
        prism(
            s,
            WHITE,
            f,
            &[[u - 0.72, 8.63], [u + 0.72, 8.63], [u, 8.93]],
            [0.03, 0.3],
        );
    }
    for i in [2, 3, 8, 9] {
        window(
            s,
            &PAINT,
            f.moved(0.0, 0.0, 0.03),
            [bay(i), 0.45],
            [7.1, 8.45],
            Sash {
                cornice: false,
                ..PLAIN
            },
        );
    }
    // Pipes from the gutter between the houses.
    for u in [HOUSE[0] + 3.0 * BAY, HOUSE[2] - 3.0 * BAY] {
        slab(s, WHITE, f, [u - 0.045, u + 0.045], [6.6, 12.35], [0.03, 0.12]);
    }
}

/// The wide cornice that hides the gutter. Diamonds of small holes in its underside let air into the roof.
fn cornice(s: &mut Scene) {
    let [u0, v0, u1, v1] = HOUSE;
    let (l, r) = (u0 - 0.12, u1 + 0.12);
    for (out, y, paint) in [
        (0.04, [12.35, 12.6], WHITE),
        (0.14, [12.6, 12.68], SHADE),
        (0.5, [12.68, 12.84], WHITE),
        (0.58, [12.84, 12.95], WHITE),
    ] {
        SITE.cuboid(s, paint, [l, r], y, [v0 - out, v0 - 0.001]);
    }
    SITE.level(
        s,
        WHITE,
        &[[l, v0 - 0.58], [r, v0 - 0.58], [r, v0 + 0.3], [l, v0 + 0.3]],
        12.952,
        true,
    );
    for i in 0..BAYS {
        let (u, v) = (bay(i), v0 - 0.32);
        SITE.level(
            s,
            C(0x6f6b62),
            &[[u - 0.16, v], [u, v - 0.1], [u + 0.16, v], [u, v + 0.1]],
            12.675,
            false,
        );
    }
    // The back has a shallow one over the roof of the low part.
    SITE.cuboid(s, WHITE, [l, r], [13.3, 13.45], [v1 - 0.3, v1 + 0.3]);
}
