//! The ground floor but for the studios: the lobby with its bar, the passages, the green room, five rehearsal rooms.

use super::*;

pub fn doors() -> Vec<Door> {
    let (south, east) = (SITE.0.u, SITE.0.v);
    let door = |id, label, hinge: [f32; 2], along: Vec2, into: Vec2, width: f32, mat| Door {
        id,
        label,
        hinge: SITE.p3(hinge[0], F1, hinge[1]),
        along,
        into,
        width,
        height: 2.12,
        mat,
        panes: 1,
        open: false,
    };
    let [a, b] = front::DOOR_548;
    let [c, d] = front::SIDE_DOOR;
    vec![
        door(
            "capricorn_530",
            "Macon University Sound Loft",
            [5.75, 1.15],
            south,
            east,
            1.1,
            Mat::Steel,
        ),
        door(
            "capricorn_548",
            "Music incubator",
            [a + 0.05, 0.12],
            south,
            east,
            b - a - 0.1,
            Mat::Steel,
        ),
        door(
            "capricorn_side",
            "Macon University Sound Loft",
            [LONG - 0.12, c + 0.05],
            east,
            -south,
            d - c - 0.1,
            Mat::Steel,
        ),
    ]
}
