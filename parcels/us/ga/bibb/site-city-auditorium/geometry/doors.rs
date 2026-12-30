//! The doors that open: from the street to the lobbies, from there to the hall, and to the Green Room.

use super::{
    hall::{self, HALL_DOORS, LOBBIES, Lobby},
    parts::Face,
    *,
};
use crate::city::world::parcel::ALL_GLASS;

type Names = [&'static str; 2];
const STREET: [Names; 6] = [
    ["auditorium-first-north-a", "auditorium-first-north-b"],
    ["auditorium-first-middle-a", "auditorium-first-middle-b"],
    ["auditorium-first-south-a", "auditorium-first-south-b"],
    ["auditorium-cherry-a", "auditorium-cherry-b"],
    ["auditorium-lane-a", "auditorium-lane-b"],
    ["auditorium-corner-a", "auditorium-corner-b"],
];
const HALL: [[Names; 3]; 3] = [
    [
        ["auditorium-hall-east-1a", "auditorium-hall-east-1b"],
        ["auditorium-hall-east-2a", "auditorium-hall-east-2b"],
        ["auditorium-hall-east-3a", "auditorium-hall-east-3b"],
    ],
    [
        ["auditorium-hall-north-1a", "auditorium-hall-north-1b"],
        ["auditorium-hall-north-2a", "auditorium-hall-north-2b"],
        ["auditorium-hall-north-3a", "auditorium-hall-north-3b"],
    ],
    [
        ["auditorium-hall-south-1a", "auditorium-hall-south-1b"],
        ["auditorium-hall-south-2a", "auditorium-hall-south-2b"],
        ["auditorium-hall-south-3a", "auditorium-hall-south-3b"],
    ],
];

fn leaf(
    id: &'static str,
    label: &'static str,
    at: Vec2,
    along: Vec2,
    into: Vec2,
    [width, height]: [f32; 2],
    panes: usize,
    open: bool,
) -> Door {
    Door {
        id,
        label,
        hinge: Vec3::new(at.x, F + 0.015, at.y),
        along,
        into,
        width,
        height,
        mat: Mat::Cream,
        panes,
        open,
    }
}

pub(super) fn doors() -> Vec<Door> {
    let mut all = Vec::new();
    for ((edge, arch), names) in hall::STREET_DOORS.into_iter().zip(STREET) {
        let face = Face::of(&PLAN, edge).0;
        let at = building::door_places(edge)[arch];
        for (side, id) in [-1.0_f32, 1.0].into_iter().zip(names) {
            let hinge = face.at + face.right * (at + side * 0.89) - face.out * 0.26;
            all.push(leaf(
                id,
                "City Auditorium",
                hinge,
                face.right * -side,
                face.out,
                [0.88, 2.6],
                ALL_GLASS + 2,
                false,
            ));
        }
    }
    for (l, sides) in LOBBIES.into_iter().zip(HALL) {
        for (a, names) in HALL_DOORS.into_iter().zip(sides) {
            for (side, id) in [-1.0_f32, 1.0].into_iter().zip(names) {
                all.push(leaf(
                    id,
                    "the hall",
                    in_wall(&l, a + side * (hall::PAIR - 0.02)),
                    l.along * -side,
                    l.out,
                    [hall::PAIR - 0.03, 2.26],
                    0,
                    true,
                ));
            }
        }
    }
    let l = LOBBIES[1];
    all.push(leaf(
        "auditorium-green-room",
        "the Green Room",
        in_wall(&l, -16.88),
        l.along,
        l.out,
        [1.16, 2.16],
        0,
        false,
    ));
    all
}

/// A hinge in the wall between a lobby and the hall.
fn in_wall(l: &Lobby, along: f32) -> Vec2 {
    l.at(along, hall::LOBBY - 0.04)
}
