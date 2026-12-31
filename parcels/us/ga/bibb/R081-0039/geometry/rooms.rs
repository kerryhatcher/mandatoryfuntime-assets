//! The rooms. The owner says what is on each floor, and an article of 2004 that the newsroom, studio and control room
//! are upstairs. No plan was found, so where each room is, and how large, is made up to fit the windows.

use super::*;

/// How high a doorway is.
const HEAD: f32 = 2.2;

pub fn doors() -> Vec<Door> {
    let door = |id, label, [u, v]: [f32; 2], along: Vec2, into: Vec2, width, height, floor, panes| {
        let turn = |d: Vec2| SITE.0.u * d.x + SITE.0.v * d.y;
        Door {
            id,
            label,
            hinge: SITE.p3(u, floor, v),
            along: turn(along),
            into: turn(into),
            width,
            height,
            mat: Mat::Navy,
            panes,
            open: false,
        }
    };
    let [[main, half, head], [side, small, _]] = windows::DOORS;
    let tall = head - FLOOR - 0.03;
    vec![
        door(
            "wmgt_front_south",
            "Lantern News front door",
            [main - half + 0.05, 0.2],
            Vec2::X,
            Vec2::Y,
            half - 0.06,
            tall,
            FLOOR,
            3,
        ),
        door(
            "wmgt_front_north",
            "Lantern News front door",
            [main + half - 0.05, 0.2],
            -Vec2::X,
            Vec2::Y,
            half - 0.06,
            tall,
            FLOOR,
            3,
        ),
        door(
            "wmgt_side",
            "Lantern News staff door",
            [side - small + 0.05, 0.2],
            Vec2::X,
            Vec2::Y,
            small * 2.0 - 0.1,
            tall,
            FLOOR,
            2,
        ),
        door(
            "wmgt_studio",
            "Studio door",
            [2.5, 14.95],
            Vec2::Y,
            -Vec2::X,
            1.0,
            HEAD - 0.03,
            SECOND,
            0,
        ),
    ]
}
