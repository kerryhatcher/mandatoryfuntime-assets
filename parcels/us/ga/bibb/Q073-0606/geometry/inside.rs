// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The two public rooms along the south side: the post office boxes to the west, and the room with the staffed counter
//! to the east. The owner marked both on the aerial, and says that the counter is opposite the outer wall with the
//! windows and as long as the room. All else in them is made up.

use super::{FRAME, LOW, SOUTH_DOORS, SOUTH_WING};
use crate::{
    civic::{Door, Model},
    masonry::Front,
    *,
};

/// The floor of both rooms, and their ceiling.
pub const FLOOR: f32 = 33.0;
pub const CEILING: f32 = 37.4;
/// The north end of the strip that the rooms are in, and the wall between them.
pub const NORTH: f32 = 149.6;
pub const BETWEEN: f32 = -1045.2;
/// The outer walls' faces.
const SOUTH: f32 = LOW[3];
const WEST: f32 = LOW[0];
const EAST: f32 = SOUTH_WING[0];
/// The lobby in the wing, behind the east door.
pub const LOBBY: [f32; 4] = [EAST, 158.0, -1010.5, SOUTH_WING[3]];
/// The front of the staffed counter, which is also as long as its room, and the wall behind the clerks.
const COUNTER: f32 = 159.4;
const BEHIND: f32 = 154.0;
/// The feet and tops of the windows in the outer wall.
pub const GLASS: (f32, f32) = (34.6, 37.25);
const WINDOW: f32 = 1.2;
/// The window of the lobby is closed with a white panel up to here.
const PANEL: f32 = 35.3;
const THICK: f32 = 0.4;
/// How wide and high a pair of doors is.
const DOORWAY: (f32, f32) = (1.9, 2.4);
/// The blocks of boxes that stand out from the back of their room: the west and east side of each.
const BANKS: [[f32; 2]; 3] = [[-1067.6, -1064.4], [-1059.6, -1056.4], [-1051.6, -1048.4]];
const BANK_END: f32 = 160.0;
const BANK_TOP: f32 = FLOOR + 2.1;

/// The racks of things for sale, the ends and place of the line for the counter, and the middles of the machines in the lobby.
const RACKS: [[f32; 4]; 2] = [
    [BETWEEN + 0.1, 159.9, BETWEEN + 0.5, 161.8],
    [EAST - 0.5, 164.1, EAST - 0.1, 165.8],
];
const QUEUE: [f32; 3] = [-1040.4, -1028.4, 161.6];
pub const KIOSK: f32 = -1022.6;
pub const DROP: f32 = -1019.8;
pub const COPIER: f32 = -1017.0;

/// The windows of the two rooms and of the lobby.
pub fn windows() -> impl Iterator<Item = f32> {
    [
        -1069.05, -1066.55, -1064.0, -1061.45, -1058.9, -1049.3, -1046.6, -1043.85, -1041.1,
        -1038.35, -1031.85, -1029.05, -1026.3,
    ]
    .into_iter()
}

pub fn lobby_windows() -> [f32; 1] {
    [-1022.0]
}

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    [
        [WEST + 0.05, NORTH, EAST, SOUTH - 0.05],
        [EAST, LOBBY[1], LOBBY[2], LOBBY[3] - 0.05],
    ]
    .map(|plan| (FRAME.rect(plan), FLOOR))
    .to_vec()
}

pub fn lights() -> Vec<(Vec3, f32, f32)> {
    let at = |u: f32, v: f32| {
        let p = FRAME.at(u, v);
        (Vec3::new(p.x, CEILING - 0.4, p.y), 90_000.0, 13.0)
    };
    vec![
        at(-1069.7, 156.0),
        at(-1062.0, 163.0),
        at(-1062.0, 154.5),
        at(-1054.0, 163.0),
        at(-1054.0, 154.5),
        at(BETWEEN - 1.5, 158.0),
        at(-1038.5, 162.5),
        at(-1030.0, 162.5),
        at(-1034.0, 156.8),
        at(-1017.0, 162.0),
    ]
}

pub fn doors() -> Vec<Door> {
    let leaf = |id, label, u: f32, v: f32, way: f32| {
        let hinge = FRAME.at(u + way * (DOORWAY.0 / 2.0 - 0.05), v - 0.2);
        Door {
            id,
            label,
            hinge: Vec3::new(hinge.x, FLOOR, hinge.y),
            along: FRAME.u * -way,
            into: -FRAME.v,
            width: DOORWAY.0 / 2.0 - 0.06,
            height: DOORWAY.1,
            mat: Mat::Metal,
            panes: 1,
            open: false,
        }
    };
    let (boxes, lobby) = (SOUTH_DOORS[0], SOUTH_DOORS[1]);
    vec![
        leaf("po_boxes_west", "PO box room door", boxes, SOUTH, -1.0),
        leaf("po_boxes_east", "PO box room door", boxes, SOUTH, 1.0),
        leaf("po_lobby_west", "Post office door", lobby, LOBBY[3], -1.0),
        leaf("po_lobby_east", "Post office door", lobby, LOBBY[3], 1.0),
    ]
}

pub fn build(m: &mut Model) {
    let rect = |plan: [f32; 4]| FRAME.rect(plan);
    let at = |u: f32, v: f32| FRAME.at(u, v);
    let foot = super::FOOT;
    // The outer walls, brick outside and plaster inside, with the same openings.
    let opening = |from: f32, u: f32| {
        [
            u - from - WINDOW / 2.0,
            u - from + WINDOW / 2.0,
            GLASS.0,
            GLASS.1,
        ]
    };
    let doorway = |from: f32, u: f32| {
        [
            u - from - DOORWAY.0 / 2.0,
            u - from + DOORWAY.0 / 2.0,
            FLOOR - 0.02,
            FLOOR + DOORWAY.1,
        ]
    };
    let long: Vec<[f32; 4]> = windows()
        .map(|u| opening(WEST, u))
        .chain([doorway(WEST, SOUTH_DOORS[0])])
        .collect();
    let short: Vec<[f32; 4]> = lobby_windows()
        .into_iter()
        .map(|u| opening(EAST, u))
        .chain([doorway(EAST, SOUTH_DOORS[1])])
        .collect();
    for (a, b, v, openings) in [
        (WEST, EAST, SOUTH, &long),
        (EAST, LOBBY[2], LOBBY[3], &short),
    ] {
        m.wall(
            Mat::RedBrick,
            at(a, v - 0.125),
            at(b, v - 0.125),
            0.25,
            foot,
            CEILING,
            openings,
        );
        // The plaster starts behind the bricks of the corner.
        let within: Vec<[f32; 4]> = openings
            .iter()
            .map(|&[from, to, low, high]| [from - 0.25, to - 0.25, low, high])
            .collect();
        m.wall(
            Mat::Cream,
            at(a + 0.25, v - 0.325),
            at(b, v - 0.325),
            0.15,
            FLOOR - 0.3,
            CEILING,
            &within,
        );
    }
    // The wing stands out half a metre further than the low part. This closes the corner between them.
    m.solid(
        Mat::RedBrick,
        rect([EAST, SOUTH - 0.25, EAST + 0.25, LOBBY[3] - 0.25]),
        foot,
        CEILING,
    );
    m.solid(
        Mat::Cream,
        rect([EAST, SOUTH - THICK, EAST + THICK, SOUTH - 0.25]),
        FLOOR - 0.3,
        CEILING,
    );
    m.solid(
        Mat::Cream,
        rect([EAST + 0.25, SOUTH - 0.25, EAST + THICK, LOBBY[3] - 0.25]),
        FLOOR - 0.3,
        CEILING,
    );
    for door in doors() {
        m.stops(&door, false);
        m.closed_entry(&door);
    }
    for u in windows() {
        m.solid(
            Mat::ClearGlass,
            rect([
                u - WINDOW / 2.0,
                SOUTH - 0.2,
                u + WINDOW / 2.0,
                SOUTH - 0.17,
            ]),
            GLASS.0,
            GLASS.1,
        );
    }
    for u in lobby_windows() {
        m.solid(
            Mat::ClearGlass,
            rect([
                u - WINDOW / 2.0,
                LOBBY[3] - 0.2,
                u + WINDOW / 2.0,
                LOBBY[3] - 0.17,
            ]),
            GLASS.0,
            GLASS.1,
        );
        m.solid(
            Mat::Trim,
            rect([
                u - WINDOW / 2.0,
                LOBBY[3] - 0.25,
                u + WINDOW / 2.0,
                LOBBY[3] - 0.08,
            ]),
            GLASS.0,
            PANEL,
        );
    }
    m.solid(
        Mat::RedBrick,
        rect([WEST, NORTH, WEST + 0.25, SOUTH - 0.25]),
        foot,
        CEILING,
    );
    m.solid(
        Mat::Cream,
        rect([WEST + 0.25, NORTH, WEST + THICK, SOUTH - THICK]),
        FLOOR - 0.3,
        CEILING,
    );

    // Floors and ceilings.
    m.floor(
        rect([WEST + 0.01, NORTH, EAST, SOUTH - 0.01]),
        FLOOR,
        0.3,
        Mat::Stone,
        Mat::Concrete,
    );
    m.floor(
        rect([EAST, LOBBY[1], LOBBY[2], LOBBY[3] - 0.01]),
        FLOOR,
        0.3,
        Mat::Stone,
        Mat::Concrete,
    );
    m.show(
        Mat::Trim,
        rect([WEST + THICK, NORTH, EAST, SOUTH - THICK]),
        CEILING - 0.05,
        CEILING - 0.01,
    );
    m.show(
        Mat::Trim,
        rect([EAST, LOBBY[1], LOBBY[2], LOBBY[3] - THICK]),
        CEILING - 0.05,
        CEILING - 0.01,
    );
    m.indoors(furnish);
}

fn furnish(m: &mut Model) {
    let rect = |plan: [f32; 4]| FRAME.rect(plan);
    let at = |u: f32, v: f32| FRAME.at(u, v);
    for (light, ..) in lights() {
        m.show(
            Mat::LitGlass,
            Model::band(
                vec2(light.x, light.z) - FRAME.u * 0.6,
                vec2(light.x, light.z) + FRAME.u * 0.6,
                0.6,
            ),
            CEILING - 0.1,
            CEILING - 0.05,
        );
    }

    // The walls between the rooms: a wide way through from the boxes to the counter, and on to the lobby.
    let way = |from: f32, a: f32, b: f32| [a - from, b - from, FLOOR - 0.02, FLOOR + 2.6];
    m.wall(
        Mat::Cream,
        at(BETWEEN, NORTH),
        at(BETWEEN, SOUTH - THICK),
        0.2,
        FLOOR - 0.3,
        CEILING,
        &[way(NORTH, 162.2, 164.8)],
    );
    m.wall(
        Mat::Cream,
        at(EAST, NORTH),
        at(EAST, SOUTH - THICK),
        0.2,
        FLOOR - 0.3,
        CEILING,
        &[way(NORTH, 161.2, 163.8)],
    );
    for [a, b, c, d] in [
        [WEST + THICK, NORTH, BETWEEN, NORTH + 0.15],
        [EAST + 0.1, LOBBY[1], LOBBY[2], LOBBY[1] + 0.12],
        [LOBBY[2] - 0.12, LOBBY[1], LOBBY[2], LOBBY[3] - THICK],
    ] {
        m.solid(Mat::Cream, rect([a, b, c, d]), FLOOR - 0.3, CEILING);
    }

    // The staffed counter, the length of its room, with a wall behind the clerks.
    let (from, to) = (BETWEEN + 0.1, EAST - 0.1);
    m.solid(
        Mat::OakFloor,
        rect([from, COUNTER - 0.75, to, COUNTER - 0.05]),
        FLOOR,
        FLOOR + 1.02,
    );
    m.solid(
        Mat::Charcoal,
        rect([from, COUNTER - 0.8, to, COUNTER]),
        FLOOR + 1.02,
        FLOOR + 1.08,
    );
    m.solid(
        Mat::Cream,
        rect([from, BEHIND - 0.15, to, BEHIND]),
        FLOOR - 0.3,
        CEILING,
    );
    m.solid(
        Mat::Navy,
        rect([from, COUNTER - 0.55, to, COUNTER - 0.35]),
        CEILING - 0.9,
        CEILING - 0.05,
    );
    let place = (to - from) / 5.0;
    for i in 0..5 {
        let u = from + (i as f32 + 0.5) * place;
        if i > 0 {
            // A panel between one clerk and the next.
            let edge = u - place / 2.0;
            m.solid(
                Mat::PaintGrey,
                rect([edge - 0.03, COUNTER - 0.75, edge + 0.03, COUNTER - 0.15]),
                FLOOR + 1.08,
                FLOOR + 1.6,
            );
        }
        // A screen and the scales.
        m.show(
            Mat::Charcoal,
            rect([u - 0.9, COUNTER - 0.62, u - 0.5, COUNTER - 0.56]),
            FLOOR + 1.2,
            FLOOR + 1.52,
        );
        m.show(
            Mat::Charcoal,
            rect([u - 0.75, COUNTER - 0.62, u - 0.65, COUNTER - 0.5]),
            FLOOR + 1.08,
            FLOOR + 1.22,
        );
        m.show(
            Mat::Steel,
            rect([u + 0.35, COUNTER - 0.6, u + 0.75, COUNTER - 0.25]),
            FLOOR + 1.08,
            FLOOR + 1.17,
        );
        // Shelves of parcels at the clerks' backs.
        m.solid(
            Mat::Steel,
            rect([u - 1.2, BEHIND, u + 1.2, BEHIND + 0.5]),
            FLOOR,
            FLOOR + 1.9,
        );
    }
    // Tables to write at, under the windows.
    for (u, v) in [(-1039.6, 165.1), (-1033.0, 165.1), (-1061.9, 165.1)] {
        m.solid(
            Mat::OakFloor,
            rect([u - 0.9, v - 0.3, u + 0.9, v + 0.3]),
            FLOOR + 0.98,
            FLOOR + 1.05,
        );
        for side in [-0.8, 0.8] {
            m.solid(
                Mat::Steel,
                rect([u + side - 0.05, v - 0.25, u + side + 0.05, v + 0.25]),
                FLOOR,
                FLOOR + 0.98,
            );
        }
    }
    // Racks of cardboard boxes and envelopes for sale.
    for r in RACKS {
        m.solid(Mat::Steel, rect(r), FLOOR, FLOOR + 1.9);
    }
    // The line for the counter: posts with a belt between them, open at both ends.
    let [a, b, v] = QUEUE;
    for i in 0..=6 {
        let u = a + (b - a) * i as f32 / 6.0;
        m.solid(
            Mat::Charcoal,
            rect([u - 0.03, v - 0.03, u + 0.03, v + 0.03]),
            FLOOR,
            FLOOR + 1.0,
        );
        m.show(
            Mat::Charcoal,
            rect([u - 0.17, v - 0.17, u + 0.17, v + 0.17]),
            FLOOR,
            FLOOR + 0.03,
        );
    }
    m.solid(
        Mat::BlueCloth,
        rect([a, v - 0.01, b, v + 0.01]),
        FLOOR + 0.88,
        FLOOR + 0.95,
    );

    // The lobby in the wing: the stamp machine, the drop for parcels, the copier and a table to pack at.
    let wall = LOBBY[1] + 0.12;
    m.solid(
        Mat::Navy,
        rect([KIOSK - 0.45, wall, KIOSK + 0.45, wall + 0.6]),
        FLOOR,
        FLOOR + 1.0,
    );
    m.solid(
        Mat::Navy,
        rect([KIOSK - 0.45, wall, KIOSK + 0.45, wall + 0.25]),
        FLOOR + 1.0,
        FLOOR + 1.9,
    );
    m.solid(
        Mat::Steel,
        rect([KIOSK - 0.35, wall + 0.28, KIOSK + 0.05, wall + 0.56]),
        FLOOR + 1.0,
        FLOOR + 1.06,
    );
    m.solid(
        Mat::BlueCloth,
        rect([DROP - 0.6, wall, DROP + 0.6, wall + 0.8]),
        FLOOR,
        FLOOR + 1.7,
    );
    m.solid(
        Mat::Putty,
        rect([COPIER - 0.5, wall, COPIER + 0.5, wall + 0.65]),
        FLOOR,
        FLOOR + 0.95,
    );
    m.solid(
        Mat::Charcoal,
        rect([COPIER - 0.45, wall, COPIER + 0.35, wall + 0.6]),
        FLOOR + 0.95,
        FLOOR + 1.1,
    );
    // Bins for paper by the boxes and at the way in.
    for (u, v) in [(-1056.7, 165.5), (-1011.0, 158.6)] {
        m.solid(
            Mat::PaintGrey,
            rect([u - 0.25, v - 0.25, u + 0.25, v + 0.25]),
            FLOOR,
            FLOOR + 0.85,
        );
        m.show(
            Mat::BlueCloth,
            rect([u - 0.27, v - 0.27, u + 0.27, v + 0.27]),
            FLOOR + 0.85,
            FLOOR + 0.92,
        );
    }

    // The blocks of boxes, which the staff fill from behind.
    for [a, b] in BANKS {
        m.solid(
            Mat::PaintGrey,
            rect([a, NORTH + 0.15, b, BANK_END]),
            FLOOR,
            BANK_TOP,
        );
        m.solid(
            Mat::Cream,
            rect([a, NORTH + 0.15, b, BANK_END]),
            BANK_TOP,
            CEILING,
        );
    }
    // Lockers for parcels on the west wall.
    m.solid(
        Mat::PaintGrey,
        rect([WEST + THICK, 152.0, WEST + THICK + 0.6, 160.0]),
        FLOOR,
        BANK_TOP,
    );
}

/// A wall of small steel doors, from `from` to `to`: small ones above and larger ones below.
fn boxes(s: &mut Scene, front: Front, from: f32, to: f32) {
    let (length, middle) = (to - from, (from + to) / 2.0);
    s.on_front(
        Mat::Steel,
        front,
        middle,
        (FLOOR + 0.25, BANK_TOP - 0.1),
        length - 0.06,
        0.0,
        0.02,
    );
    let rows = [0.25, 0.55, 0.85, 1.0, 1.15, 1.3, 1.45, 1.6, 1.75, 1.9, 2.0];
    for y in rows {
        s.on_front(
            Mat::Charcoal,
            front,
            middle,
            (FLOOR + y - 0.008, FLOOR + y + 0.008),
            length - 0.06,
            0.02,
            0.006,
        );
    }
    let count = (length / 0.28).round() as usize;
    for i in 0..=count {
        let along = from + 0.03 + (length - 0.06) * i as f32 / count as f32;
        s.on_front(
            Mat::Charcoal,
            front,
            along,
            (FLOOR + 0.25, FLOOR + 2.0),
            0.016,
            0.02,
            0.006,
        );
        if i < count {
            s.on_front(
                Mat::Charcoal,
                front,
                along + length / count as f32 / 2.0,
                (FLOOR + 0.85, FLOOR + 2.0),
                0.012,
                0.02,
                0.006,
            );
        }
    }
}

pub fn frames(s: &mut Scene) {
    // Frames in the windows, seen from both sides.
    let every = windows()
        .map(|u| (u, SOUTH))
        .chain(lobby_windows().map(|u| (u, LOBBY[3])));
    for (u, wall) in every {
        let front = Front::at_v(&FRAME, wall - 0.215, true);
        let (low, high) = GLASS;
        for (y, tall) in [
            (low, 0.08),
            ((low + high) / 2.0, 0.06),
            (high - 0.08, 0.08),
            (low + (high - low) / 6.0, 0.03),
            (low + (high - low) / 3.0, 0.03),
            (low + (high - low) * 2.0 / 3.0, 0.03),
            (low + (high - low) * 5.0 / 6.0, 0.03),
        ] {
            s.on_front(Mat::PaintGrey, front, u, (y, y + tall), WINDOW, 0.0, 0.07);
        }
        for (side, wide) in [
            (-0.56, 0.08),
            (0.56, 0.08),
            (-0.28, 0.03),
            (0.0, 0.03),
            (0.28, 0.03),
        ] {
            s.on_front(
                Mat::PaintGrey,
                front,
                u + side,
                (low, high),
                wide,
                0.0,
                0.07,
            );
        }
        s.on_front(
            Mat::Trim,
            Front::at_v(&FRAME, wall, true),
            u,
            (low - 0.14, low),
            WINDOW + 0.2,
            -0.2,
            0.36,
        );
        s.on_front(
            Mat::Trim,
            Front::at_v(&FRAME, wall - THICK, false),
            u,
            (low - 0.05, low),
            WINDOW + 0.1,
            0.0,
            0.1,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for [a, b] in BANKS {
        boxes(s, Front::at_u(&FRAME, a, false), NORTH + 0.15, BANK_END);
        boxes(s, Front::at_u(&FRAME, b, true), NORTH + 0.15, BANK_END);
        boxes(s, Front::at_v(&FRAME, BANK_END, true), a, b);
        s.on_front(
            Mat::Navy,
            Front::at_v(&FRAME, BANK_END, true),
            (a + b) / 2.0,
            (FLOOR + 2.25, FLOOR + 2.65),
            b - a - 0.4,
            0.0,
            0.05,
        );
        let front = Front::at_v(&FRAME, BANK_END, true);
        s.letters(
            Mat::WhitePaint,
            "PO BOXES",
            front
                .face
                .at(front.aside((a + b) / 2.0), FLOOR + 2.45, 0.06),
            front.face.right,
            front.face.out,
            0.035,
        );
    }
    let lockers = Front::at_u(&FRAME, WEST + THICK + 0.6, true);
    for i in 0..=13 {
        s.on_front(
            Mat::Charcoal,
            lockers,
            152.0 + i as f32 * 8.0 / 13.0,
            (FLOOR + 0.1, BANK_TOP - 0.05),
            0.02,
            0.0,
            0.01,
        );
    }
    for i in 0..=4 {
        let y = FLOOR + 0.1 + i as f32 * 0.485;
        s.on_front(Mat::Charcoal, lockers, 156.0, (y, y + 0.02), 8.0, 0.0, 0.01);
    }

    // The clerks' places are numbered from the west.
    let front = Front::at_v(&FRAME, COUNTER - 0.35, true);
    let place = (EAST - BETWEEN - 0.2) / 5.0;
    for i in 0..5 {
        let u = BETWEEN + 0.1 + (i as f32 + 0.5) * place;
        s.letters(
            Mat::WhitePaint,
            &(i + 1).to_string(),
            front.face.at(front.aside(u), CEILING - 0.35, 0.01),
            front.face.right,
            front.face.out,
            0.055,
        );
        let service = ["PASSPORTS", "MONEY ORDERS", "STAMPS", "PARCELS", "PICK UP"][i];
        s.letters(
            Mat::WhitePaint,
            service,
            front.face.at(front.aside(u), CEILING - 0.72, 0.01),
            front.face.right,
            front.face.out,
            0.026,
        );
        // A card reader, and a slot to push parcels through under the panel's edge.
        s.on_front(
            Mat::Charcoal,
            Front::at_v(&FRAME, COUNTER - 0.2, true),
            u,
            (FLOOR + 1.08, FLOOR + 1.2),
            0.1,
            0.0,
            0.14,
        );
        for k in 0..6 {
            let p: Vec2 = FRAME.at(u - 1.0 + k as f32 * 0.4, BEHIND + 0.3);
            let mat = if k % 3 == 1 {
                Mat::WhitePaint
            } else {
                Mat::Putty
            };
            s.mat(mat).block(
                Vec3::new(p.x, FLOOR + 2.0, p.y),
                Vec3::new(FRAME.u.x, 0.0, FRAME.u.y),
                Vec3::new(0.32, 0.2, 0.3),
            );
        }
    }

    // What the racks hold.
    for (k, [a, from, b, to]) in RACKS.into_iter().enumerate() {
        let front = Front::at_u(&FRAME, if k == 0 { b } else { a }, k == 0);
        for row in 0..5 {
            let foot = FLOOR + 0.12 + row as f32 * 0.36;
            s.on_front(
                Mat::Trim,
                front,
                (from + to) / 2.0,
                (foot - 0.02, foot),
                to - from,
                0.0,
                0.1,
            );
            for i in 0..5 {
                let along = from + (to - from) * (i as f32 + 0.5) / 5.0;
                let mat = [
                    Mat::WhitePaint,
                    Mat::Putty,
                    Mat::WhitePaint,
                    Mat::BlueCloth,
                    Mat::Putty,
                ][(i + row * 2) % 5];
                let tall = 0.18 + s.random() * 0.12;
                s.on_front(
                    mat,
                    front,
                    along,
                    (foot, foot + tall),
                    (to - from) / 5.0 - 0.05,
                    0.0,
                    0.08,
                );
            }
        }
    }
    let sign = |s: &mut Scene, front: Front, along: f32, y: f32, text: &str, pixel: f32| {
        s.on_front(
            Mat::Navy,
            front,
            along,
            (y - pixel * 6.5, y + pixel * 6.5),
            (text.len() as f32 * 6.0 + 5.0) * pixel,
            0.0,
            0.03,
        );
        s.letters(
            Mat::WhitePaint,
            text,
            front.face.at(front.aside(along), y, 0.04),
            front.face.right,
            front.face.out,
            pixel,
        );
    };
    // The lobby's machines and notices.
    let back = Front::at_v(&FRAME, LOBBY[1] + 0.12, true);
    s.on_front(
        Mat::SignGlow,
        back,
        KIOSK,
        (FLOOR + 1.2, FLOOR + 1.65),
        0.6,
        0.25,
        0.01,
    );
    s.on_front(
        Mat::Charcoal,
        back,
        DROP,
        (FLOOR + 1.1, FLOOR + 1.45),
        0.9,
        0.8,
        0.02,
    );
    s.on_front(
        Mat::Steel,
        back,
        DROP,
        (FLOOR + 1.08, FLOOR + 1.12),
        0.8,
        0.82,
        0.05,
    );
    for (along, text) in [
        (KIOSK, "SELF SERVICE"),
        (DROP, "PARCEL DROP"),
        (COPIER, "COPIES"),
    ] {
        sign(s, back, along, FLOOR + 2.25, text, 0.024);
    }
    s.on_front(
        Mat::Pine,
        back,
        -1013.8,
        (FLOOR + 1.1, FLOOR + 2.2),
        2.2,
        0.0,
        0.04,
    );
    for i in 0..10 {
        let (along, y) = (
            -1014.7 + (i % 5) as f32 * 0.45,
            FLOOR + 1.2 + (i / 5) as f32 * 0.5,
        );
        let mat = [Mat::WhitePaint, Mat::Butter, Mat::PaleBlue][i % 3];
        let tall = 0.36 + s.random() * 0.06;
        s.on_front(mat, back, along, (y, y + tall), 0.3, 0.04, 0.005);
    }
    // Posters of stamps on the wall by the way to the boxes, and a clock over it.
    let west = Front::at_u(&FRAME, BETWEEN + 0.1, true);
    s.on_front(
        Mat::Trim,
        west,
        163.5,
        (FLOOR + 2.95, FLOOR + 3.45),
        0.5,
        0.0,
        0.05,
    );
    for (along, y, wide, tall) in [
        (163.5, FLOOR + 3.2, 0.02, 0.17),
        (163.56, FLOOR + 3.2, 0.13, 0.02),
    ] {
        s.on_front(Mat::Charcoal, west, along, (y, y + tall), wide, 0.05, 0.01);
    }
    let east = Front::at_u(&FRAME, EAST - 0.1, false);
    for (i, along) in [159.95, 160.65].into_iter().enumerate() {
        s.on_front(
            Mat::WhitePaint,
            east,
            along,
            (FLOOR + 1.3, FLOOR + 2.1),
            0.56,
            0.0,
            0.02,
        );
        s.on_front(
            [Mat::Coral, Mat::Teal][i],
            east,
            along,
            (FLOOR + 1.36, FLOOR + 2.04),
            0.44,
            0.02,
            0.005,
        );
        s.on_front(
            [Mat::Butter, Mat::Sunny][i],
            east,
            along,
            (FLOOR + 1.5, FLOOR + 1.8),
            0.24,
            0.025,
            0.005,
        );
    }
    // Which way each room is.
    sign(s, west, 163.5, FLOOR + 2.78, "PO BOXES", 0.026);
    sign(
        s,
        Front::at_u(&FRAME, BETWEEN - 0.1, false),
        163.5,
        FLOOR + 2.8,
        "COUNTER",
        0.026,
    );
    sign(
        s,
        Front::at_u(&FRAME, EAST + 0.1, true),
        162.5,
        FLOOR + 2.8,
        "COUNTER",
        0.026,
    );
}
