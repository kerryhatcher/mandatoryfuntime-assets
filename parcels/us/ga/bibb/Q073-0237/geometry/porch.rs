//! The porch: flat posts of iron lattice, low arches between them, an iron rail, and the door with two arched panes.

use super::*;

const POSTS: [f32; 5] = [-2.2, -0.55, 1.0, 2.5, 3.95];
const LINE_V: f32 = 0.16;
const CAPS: f32 = 37.1;
const TOP: f32 = 37.62;
/// The foot, the rise and the top of the arched boards.
const ARCH: [f32; 3] = [CAPS + 0.05, 0.3, TOP - 0.02];

pub fn draw(s: &mut Scene) {
    let f = SITE.facing(LINE_V);
    for u in POSTS {
        lattice(s, f, u);
    }
    for w in POSTS.windows(2) {
        arch_board(s, [WHITE, SHADE], f, [w[0], w[1]], ARCH);
    }
    let side = SITE.right(POSTS[4]);
    arch_board(s, [WHITE, SHADE], side, [LINE_V, HOUSE[1]], ARCH);
    iron_rail(
        s,
        &SITE,
        &[
            [POSTS[1] + 0.12, FLOOR, LINE_V],
            [POSTS[4], FLOOR, LINE_V],
            [POSTS[4], FLOOR, HOUSE[1] - 0.02],
        ],
    );
    // The porch has its own thin roof just under the deep frieze of the house.
    let (left, right, near) = (PORCH[0] - 0.05, PORCH[2] + 0.35, -0.3);
    SITE.slope(
        s,
        [ROOF, WHITE],
        &[
            [left, TOP + 0.02, near],
            [right, TOP + 0.02, near],
            [right, TOP + 0.2, 1.25],
            [left, TOP + 0.2, 1.25],
        ],
    );
    SITE.cuboid(s, WHITE, [left, right], [TOP - 0.14, TOP], [near, near + 0.12]);
    SITE.cuboid(s, WHITE, [right - 0.12, right], [TOP - 0.14, TOP], [near + 0.12, 1.25]);
    SITE.cuboid(s, WHITE, [PORCH[0], PORCH[2]], [TOP + 0.2, EAVES - 0.02], [1.25, 1.4]);
    SITE.cuboid(
        s,
        WHITE,
        [PORCH[2] - 0.15, PORCH[2]],
        [TOP - 0.1, EAVES - 0.02],
        [1.4, HOUSE[1]],
    );
    SITE.level(
        s,
        C(0xbfcfcb),
        &[
            [PORCH[0], near + 0.13],
            [PORCH[2], near + 0.13],
            [PORCH[2], HOUSE[1]],
            [PORCH[0], HOUSE[1]],
        ],
        TOP - 0.08,
        false,
    );
    for u in [-0.1, 2.0, 3.85] {
        SITE.cuboid(s, SHADE, [u - 0.05, u + 0.05], [TOP + 0.24, EAVES - 0.08], [1.05, 1.25]);
    }
    door(s);
}

/// A flat post: two thin uprights with crossed bars and small bosses between them.
fn lattice(s: &mut Scene, f: Face, u: f32) {
    for x in [-0.1, 0.1] {
        slab(
            s,
            WHITE,
            f,
            [u + x - 0.018, u + x + 0.018],
            [FLOOR, CAPS],
            [-0.018, 0.018],
        );
    }
    let every = (CAPS - FLOOR) / 8.0;
    for i in 0..8 {
        let y = FLOOR + i as f32 * every;
        for way in [-1.0, 1.0] {
            bar(
                s,
                WHITE,
                f,
                [u - 0.1 * way, y],
                [u + 0.1 * way, y + every],
                0.02,
                [-0.01 + 0.004 * way, 0.01 + 0.004 * way],
            );
        }
        disc(s, WHITE, f, [u, y + every / 2.0], 0.035, 0.018);
    }
    slab(
        s,
        WHITE,
        f,
        [u - 0.14, u + 0.14],
        [CAPS - 0.02, CAPS + 0.05],
        [-0.06, 0.06],
    );
}

fn door(s: &mut Scene) {
    let f = SITE.facing(HOUSE[1]);
    let green = C(0x24302b);
    slab(s, WHITE, f, [DOOR - 0.72, DOOR + 0.72], [FLOOR, 37.5], [0.0, 0.05]);
    slab(s, SHADE, f, [DOOR - 0.8, DOOR + 0.8], [37.4, 37.5], [0.05, 0.14]);
    slab(s, green, f, [DOOR - 0.52, DOOR + 0.52], [FLOOR, 37.3], [0.05, 0.07]);
    for u in [DOOR - 0.25, DOOR + 0.25] {
        poly(
            s,
            M(Mat::LitWindow),
            f,
            &arch(u, 0.14, 36.75, 0.14, 8)
                .into_iter()
                .chain([[u + 0.14, 35.95], [u - 0.14, 35.95]])
                .collect::<Vec<_>>(),
            0.075,
        );
        slab(s, C(0x17201c), f, [u - 0.15, u + 0.15], [35.35, 35.8], [0.07, 0.078]);
    }
    for u in [0.95, 3.0] {
        window(s, &PAINT, f, [u, 0.46], [35.4, 37.3], TALL);
    }
    // The wall behind the porch is of flat panels, not boards.
    for u in [[-0.45, -0.1], [1.92, 2.05]] {
        slab(s, LINE, f, u, [35.35, 37.3], [0.0, 0.015]);
    }
}

pub const TALL: Sash = Sash {
    panes: [3, 2],
    shutters: true,
    cornice: true,
};
