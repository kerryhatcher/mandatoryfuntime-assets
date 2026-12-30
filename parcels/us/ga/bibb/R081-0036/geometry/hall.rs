//! The tall front, and the hall behind it: the desk, the timeline of the city, the brochures and the shop.

use super::*;

/// The recess of the entrance, the glass bay beside it, and the room for the film's doors.
const PORCH: [f32; 2] = [13.1, 15.3];
const BAY: [f32; 2] = [16.3, 18.4];
const FILM: [f32; 2] = [6.4, 8.2];
const OFFICE: [f32; 2] = [17.2, 5.2];
/// Where the hall ends and the back begins.
pub const END: f32 = 25.4;
const ENTRY: f32 = 1.3;
const BLUE: Mat = Mat::PaleBlue;

pub fn doors() -> Vec<Door> {
    let (south, east) = (SITE.0.u, SITE.0.v);
    let door = |id, label, hinge: [f32; 2], along: Vec2, into: Vec2, width: f32, mat, panes| Door {
        id,
        label,
        hinge: SITE.p3(hinge[0], FLOOR, hinge[1]),
        along,
        into,
        width,
        height: 2.12,
        mat,
        panes,
        open: false,
    };
    vec![
        door(
            "visitors_front_l",
            "Visitors Center",
            [PORCH[0] + 0.1, ENTRY],
            south,
            east,
            1.0,
            Mat::Charcoal,
            1,
        ),
        door(
            "visitors_front_r",
            "Visitors Center",
            [PORCH[1] - 0.1, ENTRY],
            -south,
            east,
            1.0,
            Mat::Charcoal,
            1,
        ),
        door(
            "visitors_film_l",
            "Film",
            [11.06, FILM[0] + 0.05],
            east,
            -south,
            0.85,
            Mat::Pine,
            0,
        ),
        door(
            "visitors_film_r",
            "Film",
            [11.06, FILM[1] - 0.05],
            -east,
            -south,
            0.85,
            Mat::Pine,
            0,
        ),
        door(
            "visitors_office",
            "Office",
            [OFFICE[0], 3.4],
            east,
            south,
            1.0,
            Mat::Pine,
            0,
        ),
        door(
            "visitors_back",
            "Visitors Center",
            [10.45, 59.65],
            east,
            south,
            1.0,
            Mat::Steel,
            1,
        ),
    ]
}

pub fn build(m: &mut Model) {
    for door in doors() {
        m.stops(&door, !door.id.starts_with("visitors_f"));
    }
    m.floor(
        SITE.plan([IN[0] - 0.1, 0.05, IN[1] + 0.1, END]),
        FLOOR,
        0.3,
        Mat::PaintGrey,
        Mat::Concrete,
    );
    front(m);
    // The long walls: brick outside and blue inside. The one on the south is the tire store's as well.
    let film = [FILM[0], FILM[1], FLOOR, FLOOR + 2.18];
    wall(
        m,
        Mat::RedBrick,
        [[11.0, 0.0], [11.0, TALL]],
        0.2,
        [FOOT, 5.55],
        &[[film[0], film[1], FLOOR - 0.06, film[3]]],
    );
    wall(
        m,
        BLUE,
        [[11.15, 0.9], [11.15, END]],
        0.1,
        [FLOOR, CEILING],
        &[[film[0] - 0.9, film[1] - 0.9, FLOOR, film[3]]],
    );
    wall(m, Mat::RedBrick, [[11.0, TALL], [11.0, MID]], 0.2, [FOOT, 1.45], &[]);
    wall(
        m,
        Mat::RedBrick,
        [[SOUTH - 0.4, 0.0], [SOUTH - 0.4, TALL]],
        0.8,
        [FOOT, 5.55],
        &[],
    );
    wall(m, BLUE, [[20.4, 0.9], [20.4, END]], 0.2, [FLOOR, CEILING], &[]);
    // The back of the tall part, over the roof behind it.
    wall(
        m,
        Mat::RedBrick,
        [[11.1, TALL - 0.15], [SOUTH - 0.8, TALL - 0.15]],
        0.3,
        [0.7, 5.55],
        &[],
    );
}

fn front(m: &mut Model) {
    // The brick front over the canopy with four tall windows, whose blinds are down.
    let windows: Vec<_> = (0..4)
        .map(|i| 1.55 + 1.95 * i as f32)
        .map(|u| [u, u + 1.1, 0.75, 4.1])
        .collect();
    wall(
        m,
        Mat::RedBrick,
        [[NORTH, 0.15], [SOUTH, 0.15]],
        0.3,
        [SOFFIT_TOP, 5.75],
        &windows,
    );
    for w in &windows {
        firm(m, Mat::Cream, [NORTH + w[0], 0.12, NORTH + w[1], 0.2], [w[2], w[3]]);
    }
    // Below it stand piers, with the entrance set back between two of them.
    let y = [FOOT, SOFFIT_TOP];
    for r in [
        [NORTH + 0.9, 0.0, PORCH[0], 0.9],
        [PORCH[1], 0.0, BAY[0], 0.9],
        [BAY[1], 0.0, SOUTH, 0.9],
    ] {
        firm(m, Mat::RedBrick, r, y);
    }
    firm(m, Mat::RedBrick, [BAY[0], 0.0, BAY[1], 0.9], [FOOT, FLOOR + 0.3]);
    firm(
        m,
        Mat::ClearGlass,
        [BAY[0], 0.44, BAY[1], 0.46],
        [FLOOR + 0.3, SOFFIT_TOP - 0.3],
    );
    for u in [BAY[0], (BAY[0] + BAY[1]) / 2.0 - 0.03, BAY[1] - 0.06] {
        firm(
            m,
            Mat::Charcoal,
            [u, 0.4, u + 0.06, 0.5],
            [FLOOR + 0.3, SOFFIT_TOP - 0.3],
        );
    }
    // The entrance: two glass doors with glass over them.
    let [a, b] = PORCH;
    for u in [[a, a + 0.08], [b - 0.08, b]] {
        firm(
            m,
            Mat::Charcoal,
            [u[0], ENTRY - 0.06, u[1], ENTRY + 0.06],
            [FLOOR - 0.1, SOFFIT_TOP],
        );
    }
    firm(
        m,
        Mat::Charcoal,
        [a + 0.08, ENTRY - 0.06, b - 0.08, ENTRY + 0.06],
        [FLOOR + 2.14, FLOOR + 2.24],
    );
    firm(
        m,
        Mat::ClearGlass,
        [a + 0.08, ENTRY - 0.01, b - 0.08, ENTRY + 0.01],
        [FLOOR + 2.24, SOFFIT_TOP - 0.1],
    );
    for u in [[a - 0.12, a], [b, b + 0.12]] {
        firm(
            m,
            Mat::RedBrick,
            [u[0], 0.9, u[1], ENTRY + 0.06],
            [FLOOR - 0.1, SOFFIT_TOP],
        );
    }
    firm(m, BLUE, [IN[0], 0.92, a - 0.13, 1.0], [FLOOR, CEILING]);
}

const SOFFIT_TOP: f32 = -1.05;

pub fn draw(s: &mut Scene) {
    // Trim on the tall front: pale bands, a coping, and frames round the windows. Its side is painted dark red.
    let f = SITE.facing(0.0);
    for (y, d) in [([4.4, 4.52], 0.05), ([5.0, 5.12], 0.06), ([5.7, 5.86], 0.14)] {
        slab(s, C(0xc8b49a), f, [NORTH, SOUTH], y, [-0.02, d]);
    }
    for i in 0..4 {
        let u = NORTH + 1.55 + 1.95 * i as f32;
        for k in 0..14 {
            slab(
                s,
                C(0xcfc8b6),
                f,
                [u + 0.05, u + 1.05],
                [0.85 + 0.23 * k as f32, 0.865 + 0.23 * k as f32],
                [-0.13, -0.105],
            );
        }
        slab(s, C(0xe4dfd2), f, [u, u + 1.1], [2.95, 3.03], [-0.13, -0.06]);
        slab(s, C(0xe4dfd2), f, [u + 0.52, u + 0.58], [0.75, 4.1], [-0.13, -0.07]);
        slab(s, C(0x7c3b2c), f, [u - 0.1, u + 1.2], [0.6, 0.75], [0.0, 0.08]);
    }
    let side = SITE.left(NORTH);
    slab(s, C(0x7f3a3a), side, [-TALL, -0.35], [0.9, 5.6], [0.0, 0.03]);
    slab(s, C(0x7f3a3a), side, [-TALL, -11.6], [-1.0, 0.9], [0.0, 0.03]);
    // The flat roofs and their red edges.
    for (r, y, top) in [
        ([NORTH + 0.2, 0.3, SOUTH, TALL], 5.2, 5.6),
        ([NORTH + 0.2, TALL, 20.6, MID], 1.05, 1.45),
    ] {
        SITE.cuboid(s, C(0xd9d5ca), [r[0], r[2]], [y - 0.1, y], [r[1], r[3] - 0.02]);
        SITE.cuboid(
            s,
            C(0x8c3b31),
            [NORTH - 0.05, NORTH + 0.25],
            [top - 0.02, top + 0.08],
            [r[1], r[3]],
        );
        SITE.cuboid(
            s,
            C(0x8c3b31),
            [r[2] - 0.3, r[2] + 0.05],
            [y, top + 0.08],
            [r[1], r[3] + 0.008],
        );
        SITE.cuboid(
            s,
            C(0x8c3b31),
            [NORTH + 0.25, r[2] - 0.3],
            [y - 0.8, top + 0.08],
            [r[3] - 0.25, r[3] + 0.012],
        );
    }
    for ([u, v], y) in [
        ([17.4, 7.0], 5.2),
        ([16.6, 18.6], 5.2),
        ([16.8, 26.8], 1.05),
        ([14.6, 38.8], 1.05),
        ([18.8, 43.8], 1.05),
    ] {
        SITE.cuboid(
            s,
            M(Mat::PaintGrey),
            [u - 0.7, u + 0.7],
            [y - 0.02, y + 1.1],
            [v - 1.0, v + 1.0],
        );
        SITE.cuboid(
            s,
            M(Mat::Charcoal),
            [u - 0.4, u + 0.4],
            [y + 1.1, y + 1.13],
            [v - 0.7, v + 0.7],
        );
    }
}
