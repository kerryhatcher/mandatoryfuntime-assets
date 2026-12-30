//! The floors, inner walls, stairs and lift, and the doors of the clubhouse.

use super::*;

pub fn doors() -> Vec<Door> {
    let door = |id, label, [u, v]: [f32; 2], along: Vec2, into: Vec2, width, height, mat| {
        let turn = |d: Vec2| SITE.0.u * d.x + SITE.0.v * d.y;
        Door {
            id,
            label,
            hinge: SITE.p3(u, FLOORS[0], v),
            along: turn(along),
            into: turn(into),
            width,
            height,
            mat,
            panes: 1,
            open: false,
        }
    };
    let ([a, b], [c, d]) = (outside::ENTRANCE, outside::TO_POOL);
    let high = outside::HEAD - FLOORS[0] - 0.08;
    let half = |x: [f32; 2]| (x[1] - x[0]) / 2.0 - 0.06;
    let (e, f) = (half([a, b]), half([c, d]));
    vec![
        door(
            "lofts_entrance_left",
            "Clubhouse",
            [a + 0.05, 1.02],
            Vec2::X,
            Vec2::Y,
            e,
            high,
            Mat::Steel,
        ),
        door(
            "lofts_entrance_right",
            "Clubhouse",
            [b - 0.05, 1.02],
            -Vec2::X,
            Vec2::Y,
            e,
            high,
            Mat::Steel,
        ),
        door(
            "lofts_pool_left",
            "Door to the pool",
            [c + 0.05, 18.38],
            Vec2::X,
            -Vec2::Y,
            f,
            high,
            Mat::Steel,
        ),
        door(
            "lofts_pool_right",
            "Door to the pool",
            [d - 0.05, 18.38],
            -Vec2::X,
            -Vec2::Y,
            f,
            high,
            Mat::Steel,
        ),
        door(
            "lofts_gym",
            "Fitness center",
            [16.5, 8.48],
            Vec2::X,
            -Vec2::Y,
            1.0,
            2.15,
            Mat::Steel,
        ),
        door(
            "lofts_office",
            "Leasing office",
            [4.98, 6.45],
            -Vec2::Y,
            -Vec2::X,
            1.0,
            2.05,
            Mat::PaintGrey,
        ),
    ]
}
