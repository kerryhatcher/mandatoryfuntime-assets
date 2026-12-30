//! The hall, both stairs, and the three lofts. The photos show what is in each loft but not how they join: the inner
//! walls are placed to give each its listed area, and the windows and the skylight that its photos show.

use super::*;

const HEAD: f32 = LOFT + 2.1;

pub fn doors() -> Vec<Door> {
    let door = |id, label, [u, v]: [f32; 2], along: Vec2, into: Vec2, width, height, floor, mat, panes| {
        let turn = |d: Vec2| SITE.0.u * d.x + SITE.0.v * d.y;
        Door {
            id,
            label,
            hinge: SITE.p3(u, floor, v),
            along: turn(along),
            into: turn(into),
            width,
            height,
            mat,
            panes,
            open: false,
        }
    };
    let [at, half, head, _] = outside::ENTRANCE;
    let high = HEAD - LOFT - 0.03;
    vec![
        door(
            "warehouse_lofts",
            "Door to the lofts",
            [at - half + 0.05, 0.22],
            Vec2::X,
            Vec2::Y,
            half * 2.0 - 0.1,
            head - FIRST - 0.03,
            FIRST,
            Mat::Green,
            2,
        ),
        door(
            "warehouse_loft_a",
            "Loft A",
            [-5.45, 13.35],
            Vec2::X,
            Vec2::Y,
            1.0,
            high,
            LOFT,
            Mat::Charcoal,
            0,
        ),
        door(
            "warehouse_loft_b",
            "Loft B",
            [-4.65, 9.05],
            Vec2::Y,
            Vec2::X,
            1.0,
            high,
            LOFT,
            Mat::Charcoal,
            0,
        ),
        door(
            "warehouse_loft_c",
            "Loft C",
            [-0.25, 12.2],
            Vec2::Y,
            Vec2::X,
            1.0,
            high,
            LOFT,
            Mat::Charcoal,
            0,
        ),
        door(
            "warehouse_roof",
            "Door to the roof deck",
            [-1.75, 3.2],
            Vec2::Y,
            Vec2::X,
            0.9,
            2.05,
            DECK,
            Mat::Charcoal,
            0,
        ),
    ]
}
