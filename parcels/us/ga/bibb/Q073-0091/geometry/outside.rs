//! The roofs and the chimneys, the stone shelf over the front door, and the windows of what has no rooms.

use super::*;

const SASH: Sash = Sash {
    panes: [2, 1],
    shutters: false,
    cornice: true,
};

pub fn draw(s: &mut Scene) {
    front(s);
    sides(s);
    roofs(s);
}

fn front(s: &mut Scene) {
    let f = SITE.facing(HOUSE[1]);
    // The shelf under the round-headed window over the door, on brackets.
    let u = DOOR + 0.1;
    slab(s, WHITE, f, [u - 0.95, u + 0.95], [47.8, 47.95], [0.0, 0.42]);
    for way in [-1.0, 1.0] {
        slab(
            s,
            SHADE,
            f,
            [u + way * 0.7 - 0.08, u + way * 0.7 + 0.08],
            [47.5, 47.8],
            [0.0, 0.3],
        );
    }
    let lamp = f.p(DOOR, 48.6, -1.6 + HOUSE[1] - 0.6);
    lantern(s, lamp, CAPS + 0.42);
}

fn sides(s: &mut Scene) {
    let tower = SITE.behind(STAIR[3]);
    // Between the two floors, so that no room has it.
    window(s, &PAINT, tower, [2.7, 0.5], [46.3, 47.4], SASH);
    let shed = SITE.behind(SHED[3]);
    slab(s, WHITE, shed, [6.6, 7.8], [41.7, 44.1], [0.0, 0.05]);
    leaf(s, shed, [7.2, 0.46], [41.75, 43.95], [C(0x59605c), C(0x434946)]);
    window(s, &PAINT, shed, [9.6, 0.5], [42.8, 44.3], SASH);
    window(s, &PAINT, SITE.left(SHED[0]), [-31.0, 0.5], [42.8, 44.3], SASH);
}

fn roofs(s: &mut Scene) {
    let (tin, slate) = (C(0xdedcd5), C(0x5f6063));
    let (l, r) = (-11.5, 12.3);
    // The flat roof behind the cornice, and the old hipped roof that rises in its middle.
    SITE.level(
        s,
        tin,
        &[
            [l, 0.0],
            [r, 0.0],
            [r, 19.9],
            [HOUSE[2] + 0.1, 19.9],
            [HOUSE[2] + 0.1, 20.3],
            [l, 20.3],
        ],
        TOP + 0.006,
        true,
    );
    SITE.hip(
        s,
        slate,
        [-7.3, 4.5, 7.3, 15.6],
        [-1.9, 9.6, 1.9, 10.3],
        [TOP + 0.012, 54.85],
    );
    let wall = SITE.behind(HOUSE[3]);
    slab(s, WHITE, wall, [-HOUSE[2], 11.0], [51.6, TOP], [-0.2, 0.0]);
    let [u0, v0, u1, v1] = REAR;
    let edge = [u0 - 0.5, v0 + 0.02, u1 + 0.5, v1 + 0.5];
    SITE.cuboid(
        s,
        WHITE,
        [edge[0], edge[2]],
        [REAR_EAVES - 0.14, REAR_EAVES],
        [edge[1], edge[3]],
    );
    SITE.hip(s, slate, edge, [-7.6, 24.5, 3.4, 24.8], [REAR_EAVES + 0.008, 54.4]);
    for ([u0, v0, u1, v1], y) in [(BACK, REAR_EAVES + 0.01), (STAIR, 52.2), (SHED, 45.4)] {
        let near = if y > 52.0 { v0 } else { v0 + 0.02 };
        SITE.cuboid(s, WHITE, [u0 - 0.2, u1 + 0.2], [y - 0.16, y + 0.06], [near, v1 + 0.2]);
        SITE.level(
            s,
            tin,
            &[
                [u0 - 0.1, near + 0.1],
                [u1 + 0.1, near + 0.1],
                [u1 + 0.1, v1 + 0.1],
                [u0 - 0.1, v1 + 0.1],
            ],
            y + 0.066,
            true,
        );
    }
    let brick = C(0x8a5a48);
    for (at, half, foot, top) in [
        ([4.2, 4.3], [0.55, 0.3], TOP, 55.2),
        ([7.3, 12.5], [0.3, 0.75], TOP, 56.2),
        ([-7.2, 6.6], [0.3, 0.75], TOP, 56.2),
        ([-7.2, 12.6], [0.3, 0.75], TOP, 56.2),
        ([4.6, 26.6], [0.85, 0.35], 52.4, 55.3),
    ] {
        SITE.chimney(s, brick, at, half, [foot, top]);
    }
}
