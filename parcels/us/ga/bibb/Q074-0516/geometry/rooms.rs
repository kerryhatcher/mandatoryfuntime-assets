//! The rooms: the hall with the stair behind it, the parlour and the dining room on the west, the double room on the east with
//! the glazed shop beside it, the room at the back, and four plain rooms upstairs. The furniture is in `furniture`.

use super::house::WEST;
use super::*;

pub const FLOOR: f32 = 34.45;
pub const CEILING: f32 = 37.65;

/// The outer walls, and half of a wall between two rooms.
const OUTER: f32 = 0.16;
const HALF: f32 = 0.07;
/// The lines of the walls beside the hall and across it, behind the dining room, and between the two rooms on the east.
const SIDE: f32 = 1.67;
const ACROSS: f32 = 4.7;
/// Between the parlour and the dining room.
const WEST_SPLIT: f32 = 5.65;
const DINING: f32 = 10.17;
const EAST_SPLIT: f32 = 5.15;
const BACK: f32 = 10.9;
/// A doorway: half its width, and its height.
pub const WAY: f32 = 0.53;
const HIGH: f32 = 2.2;

/// The windows below: their foot and top.
pub const PANES: [f32; 2] = [35.15, 37.0];
pub const PANTRY: [f32; 4] = [5.1, 10.88, 6.6, 12.7];
const LOW_ROOM: f32 = LOW[3] - OUTER;
/// The ceiling of the low part at the back, and its windows.
const LOW_CEILING: f32 = 37.2;
pub const LOW_PANES: [f32; 2] = [34.95, 36.7];
/// The way from the dining room to the room at the back, through a thick wall.
const THROUGH: f32 = -2.5;

/// An opening in a side of a room: which side (west, front, east, back), where along it, half its width, foot and top.
#[derive(Clone, Copy)]
pub struct Hole {
    pub side: usize,
    pub at: f32,
    pub half: f32,
    pub y: [f32; 2],
}

impl Hole {
    /// The same as a gap in a wall whose own `u` runs `turn` times as the room's. A doorway is cut a little below the floor, so that no
    /// sill lies level with the boards.
    pub fn gap(&self, turn: f32) -> Gap {
        let foot = if self.y[0] <= FLOOR { FLOOR - 0.06 } else { self.y[0] };
        Gap::new(self.at * turn, self.half, [foot, self.y[1]], 0.0)
    }
}

const fn way(side: usize, at: f32) -> Hole {
    Hole {
        side,
        at,
        half: WAY,
        y: [FLOOR, FLOOR + HIGH],
    }
}
const fn wide(side: usize, at: f32, half: f32) -> Hole {
    Hole {
        side,
        at,
        half,
        y: [FLOOR, FLOOR + 2.35],
    }
}
const fn window(side: usize, at: f32, half: f32) -> Hole {
    Hole {
        side,
        at,
        half,
        y: PANES,
    }
}
const fn low_window(side: usize, at: f32) -> Hole {
    Hole {
        side,
        at,
        half: 0.42,
        y: LOW_PANES,
    }
}
const fn hearth(side: usize, at: f32) -> Hole {
    Hole {
        side,
        at,
        half: 0.44,
        y: [FLOOR, FLOOR + 0.74],
    }
}

/// A room: its inner faces, its paint, whether a rail runs round it, and its openings.
pub struct Room {
    pub plan: [f32; 4],
    pub ink: u32,
    pub rail: bool,
    pub top: f32,
    pub holes: &'static [Hole],
}

const W: f32 = MAIN[0] + OUTER;
const E: f32 = MAIN[2] - OUTER;
const CREAM: u32 = 0xc9b79c;

pub static ROOMS: [Room; 9] = [
    // The hall, whose paper is drawn over its paint, and the stair hall.
    Room {
        plan: [-SIDE + HALF, OUTER, SIDE - HALF, ACROSS - HALF],
        ink: 0xc9b850,
        rail: false,
        top: CEILING,
        holes: &[
            wide(0, FRONT_HEARTH, 0.75),
            wide(2, FRONT_HEARTH, 0.75),
            way(3, 0.87),
            Hole {
                side: 1,
                at: 0.0,
                half: 0.52,
                y: [FLOOR, 36.75],
            },
            Hole {
                side: 1,
                at: -0.83,
                half: 0.17,
                y: [35.35, 36.75],
            },
            Hole {
                side: 1,
                at: 0.83,
                half: 0.17,
                y: [35.35, 36.75],
            },
        ],
    },
    Room {
        plan: [-SIDE + HALF, ACROSS + HALF, SIDE - HALF, BACK - OUTER],
        ink: CREAM,
        rail: false,
        top: CEILING,
        holes: &[way(1, 0.87), way(0, 9.4), way(2, 8.6), way(3, 0.87)],
    },
    // The parlour and the dining room.
    Room {
        plan: [W, OUTER, -SIDE - HALF, WEST_SPLIT - HALF],
        ink: CREAM,
        rail: false,
        top: CEILING,
        holes: &[
            window(1, -5.25, 0.52),
            window(1, -3.05, 0.52),
            window(0, 1.3, 0.42),
            window(0, 4.5, 0.42),
            hearth(0, FRONT_HEARTH),
            wide(2, FRONT_HEARTH, 0.75),
            way(3, -4.2),
        ],
    },
    Room {
        plan: [W, WEST_SPLIT + HALF, -SIDE - HALF, DINING - HALF],
        ink: 0xc8ac8b,
        rail: true,
        top: CEILING,
        holes: &[
            window(0, 6.42, 0.42),
            window(0, 9.38, 0.42),
            hearth(0, MIDDLE_HEARTH),
            way(1, -4.2),
            way(2, 9.4),
            way(3, THROUGH),
        ],
    },
    // The two on the east that are one.
    Room {
        plan: [SIDE + HALF, OUTER, E, EAST_SPLIT - HALF],
        ink: 0xc4ae8a,
        rail: true,
        top: CEILING,
        holes: &[
            window(1, 3.05, 0.52),
            window(1, 5.25, 0.52),
            hearth(2, FRONT_HEARTH),
            way(2, SHOP_DOOR),
            wide(0, FRONT_HEARTH, 0.75),
            Hole {
                side: 3,
                at: 4.2,
                half: 1.9,
                y: [FLOOR, 37.1],
            },
        ],
    },
    Room {
        plan: [SIDE + HALF, EAST_SPLIT + HALF, E, BACK - OUTER],
        ink: 0xc4ae8a,
        rail: true,
        top: CEILING,
        holes: &[
            Hole {
                side: 1,
                at: 4.2,
                half: 1.9,
                y: [FLOOR, 37.1],
            },
            way(0, 8.6),
            way(3, 5.85),
        ],
    },
    // The room at the back, and the way past it to the back door.
    Room {
        plan: [W, BACK + HALF, -SIDE - HALF, LOW_ROOM],
        ink: 0xc6bda6,
        rail: false,
        top: LOW_CEILING,
        holes: &[
            low_window(0, 11.55),
            low_window(0, 15.1),
            hearth(0, BACK_HEARTH),
            low_window(3, -5.6),
            low_window(3, -2.5),
            way(2, 11.75),
            way(1, THROUGH),
        ],
    },
    Room {
        plan: [-SIDE + HALF, BACK - 0.02, LOW[2] - OUTER, LOW_ROOM],
        ink: 0xc6bda6,
        rail: false,
        top: LOW_CEILING,
        holes: &[way(1, 0.87), way(0, 11.75)],
    },
    Room {
        plan: PANTRY,
        ink: 0xc7b070,
        rail: false,
        top: CEILING,
        holes: &[way(1, 5.85)],
    },
];

const FRONT_HEARTH: f32 = WEST[0].0;
const MIDDLE_HEARTH: f32 = WEST[1].0;
const BACK_HEARTH: f32 = WEST[2].0;
/// The way from the double room to the shop.
const SHOP_DOOR: f32 = 4.42;

/// What is left of a stretch of wall between the openings that reach from below `y` to over it.
fn spans([a, b]: [f32; 2], y: f32, gaps: &[Gap], more: f32) -> Vec<[f32; 2]> {
    let mut cut: Vec<[f32; 2]> = gaps
        .iter()
        .filter(|g| g.foot - more < y && g.top() + more > y)
        .map(|g| [g.u - g.half - more, g.u + g.half + more])
        .collect();
    cut.sort_by(|p, q| p[0].total_cmp(&q[0]));
    let mut from = a;
    let mut left = Vec::new();
    for [p, q] in cut.into_iter().chain([[b, b]]) {
        if p.min(b) - from > 0.02 {
            left.push([from, p.min(b)]);
        }
        from = from.max(q);
    }
    left
}

/// The boards of an outer wall with their shadows, round its openings.
pub fn outside(s: &mut Scene, f: Face, u: [f32; 2], [low, high]: [f32; 2], gaps: &[Gap]) {
    brickwork(s, WHITE, f, u, [FOOT, high], OUTER - HALF, gaps);
    for i in 0..((high - low) / 0.24) as usize {
        let y = low + 0.24 * i as f32;
        for part in spans(u, y + 0.015, gaps, 0.13) {
            slab(s, LINE, f, part, [y, y + 0.03], [0.0, 0.02]);
        }
    }
}

pub fn doors() -> Vec<Door> {
    let inner = |id, label, [u, b]: [f32; 2], along: Vec2, into: Vec2| Door {
        id,
        label,
        hinge: site().p3(u, FLOOR + 0.01, b),
        along,
        into,
        width: WAY * 2.0 - 0.07,
        height: HIGH - 0.03,
        mat: Mat::Trim,
        panes: 0,
        open: true,
    };
    vec![
        inner(
            "lanier_pantry",
            "pantry",
            [5.85 - WAY + 0.045, BACK - OUTER + 0.05],
            HOUSE.u,
            -HOUSE.v,
        ),
        Door {
            panes: 2,
            ..inner(
                "lanier_shop",
                "shop",
                [MAIN[2] - 0.05, SHOP_DOOR + WAY - 0.045],
                -HOUSE.v,
                HOUSE.u,
            )
        },
        Door {
            id: "lanier_front",
            label: "Sidney Lanier Cottage",
            hinge: site().p3(-0.475, FLOOR, 0.05),
            along: HOUSE.u,
            into: HOUSE.v,
            width: 0.95,
            height: 36.75 - FLOOR - 0.01,
            mat: Mat::Trim,
            panes: 0,
            open: false,
        },
    ]
}
