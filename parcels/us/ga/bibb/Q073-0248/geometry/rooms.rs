// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
//! The library's floors, inner walls, stairs, doors and lamps. Which rooms join, and about where they are, comes from the
//! owner's photos of December 2026; the brick core and the skylight were measured on the roof. The first floor behind the
//! lobby, the rooms in the core and the offices are made up.

use super::*;

/// The undersides of the hung ceilings.
pub(super) const CEILINGS: [f32; 3] = [37.35, 41.45, 45.2];
/// The floor plan of the block of 1979, as three rectangles.
const BLOCK_FLOOR: [[f32; 4]; 3] = [
    [-944.08, 227.02, -924.12, 230.42],
    [-949.78, 230.42, -924.12, 246.52],
    [-957.68, 246.52, -924.12, 267.18],
];
const OLD_FLOOR: [[f32; 4]; 3] = [
    [-976.68, 225.92, -949.78, 240.38],
    [-949.78, 225.92, -949.02, 230.42],
    [-968.98, 222.92, -956.82, 225.92],
];
/// The wing, and the link between it and the block.
const WING_FLOOR: [[f32; 4]; 2] = [
    [-976.08, 240.38, -957.7, 251.18],
    [-957.7, 240.38, -949.78, 246.52],
];

/// The brick core of the block, whose top stands on the roof: lift, restrooms and closed rooms.
pub(super) const RISERS: [f32; 4] = MACHINES;
/// The hall under the skylight, open from the second floor to the roof, and the skylight itself.
pub(super) const ATRIUM: [f32; 4] = [-950.4, 249.4, -940.9, 256.6];
pub(super) const SKYLIGHT: [f32; 4] = [-948.5, 249.4, -942.5, 254.0];
/// The well of the stair, behind the north-west bay. One lane goes up from the landing before the door, and the other
/// comes back from a landing half way, by the window.
pub(super) const WELL: [f32; 4] = [-941.3, 227.02, -937.075, 232.0];
/// Where the landing half way ends and the lanes begin.
pub(super) const TURN: f32 = 228.5;
/// The wall with the stair's doors, and the hall behind it, before the lift.
pub(super) const STAIR_WALL: f32 = 233.375;
pub(super) const STAIR_DOOR: f32 = -939.2;
/// The wall between the stair and the lobby, with Teens and the children's play corner over it.
pub(super) const LOBBY_WEST: f32 = -937.0;
/// The west wall of the closet beside the stair.
const CLOSET: f32 = -943.775;
/// How far west the core reaches on the first floor, where a hall passes it, and where that hall ends.
const CORE_WEST: f32 = -947.125;
const HALL_END: f32 = 244.0;
/// The meeting room's west and south walls.
const MEETING: [f32; 2] = [-932.9, 250.0];
/// The short hall to the restrooms, from the core's east face.
pub(super) const RESTROOMS: [f32; 4] = [-937.0, 243.75, -933.0, 245.25];
/// The wall at the end of the back hall, with the screen and door to the genealogy room.
pub(super) const SCREEN: f32 = -961.6;
pub(super) const SCREEN_DOOR: f32 = 243.4;
/// The computer lab in the wing: its east wall and the middle of its doors.
pub(super) const LAB_EAST: f32 = -957.9;
pub(super) const LAB_DOOR: f32 = 243.5;
/// The study rooms along the lab's back: where they start, and the walls between them.
pub(super) const STUDIES: f32 = 246.4;
pub(super) const STUDY_ENDS: [f32; 4] = [-975.7, -972.65, -968.9, -965.0];
/// The memory lab, in the corner of the wing.
pub(super) const MEMORY: [f32; 2] = [-965.0, STUDIES];
/// The glass wall between the reference area and the hall under the skylight: its middle and width.
pub(super) const VESTIBULE: [f32; 2] = [-953.9, 5.4];
/// The south wall of the corner for stories.
pub(super) const STORY_WALL: f32 = 256.675;
/// The closed room at the end of the genealogy stacks: its west and north walls, and the middle of its door.
pub(super) const CLOSED: [f32; 2] = [-954.05, 234.2];
pub(super) const CLOSED_DOOR: f32 = -951.9;
/// The curve of the reading room's ceiling: where it starts, and its top.
pub(super) const SPRING: f32 = 41.6;
pub(super) const CROWN: f32 = 44.1;

fn rect(plan: [f32; 4]) -> Vec<[f32; 2]> {
    FRAME.rect(plan)
}

/// The rectangles that are left when `hole` is cut from them.
fn without(plans: &[[f32; 4]], hole: [f32; 4]) -> Vec<[f32; 4]> {
    plans
        .iter()
        .flat_map(|&[u0, v0, u1, v1]| {
            let [a, b, c, d] = [
                hole[0].max(u0),
                hole[1].max(v0),
                hole[2].min(u1),
                hole[3].min(v1),
            ];
            if a >= c || b >= d {
                return vec![[u0, v0, u1, v1]];
            }
            [
                [u0, v0, a, v1],
                [c, v0, u1, v1],
                [a, v0, c, b],
                [a, d, c, v1],
            ]
            .into_iter()
            .filter(|r| r[2] - r[0] > 0.001 && r[3] - r[1] > 0.001)
            .collect()
        })
        .collect()
}

/// The ground is higher than the first floor nearly everywhere, and is cut away.
pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    BLOCK_FLOOR
        .iter()
        .chain(&OLD_FLOOR)
        .chain(&WING_FLOOR)
        .map(|&plan| (rect(plan), FIRST))
        .collect()
}

/// An inner wall along `v` at one `u`, with ways through it: the middle and width of each.
fn along_v(m: &mut Model, u: f32, [from, to]: [f32; 2], [low, high]: [f32; 2], ways: &[[f32; 2]]) {
    let holes: Vec<[f32; 4]> = ways
        .iter()
        .map(|&[v, wide]| {
            [
                v - wide / 2.0 - from,
                v + wide / 2.0 - from,
                low,
                low + HEAD,
            ]
        })
        .collect();
    m.wall(
        Mat::Putty,
        FRAME.at(u, from),
        FRAME.at(u, to),
        0.15,
        low,
        high,
        &holes,
    );
}

/// As `along_v`, for a wall along `u`.
fn along_u(m: &mut Model, v: f32, [from, to]: [f32; 2], [low, high]: [f32; 2], ways: &[[f32; 2]]) {
    let holes: Vec<[f32; 4]> = ways
        .iter()
        .map(|&[u, wide]| {
            [
                u - wide / 2.0 - from,
                u + wide / 2.0 - from,
                low,
                low + HEAD,
            ]
        })
        .collect();
    m.wall(
        Mat::Putty,
        FRAME.at(from, v),
        FRAME.at(to, v),
        0.15,
        low,
        high,
        &holes,
    );
}

/// The height of a way through an inner wall.
const HEAD: f32 = 2.2;

/// A hung ceiling, with glowing panels in it and a lamp under every other one.
fn ceiling(m: &mut Model, [u0, v0, u1, v1]: [f32; 4], y: f32) {
    m.show(Mat::Trim, rect([u0, v0, u1, v1]), y, y + 0.03);
    let count = |length: f32| (length / 3.4).round().max(1.0) as usize;
    let (across, along) = (count(u1 - u0), count(v1 - v0));
    for i in 0..across {
        for k in 0..along {
            let u = u0 + (u1 - u0) * (i as f32 + 0.5) / across as f32;
            let v = v0 + (v1 - v0) * (k as f32 + 0.5) / along as f32;
            m.show(
                Mat::SignGlow,
                rect([u - 0.6, v - 0.28, u + 0.6, v + 0.28]),
                y - 0.03,
                y,
            );
            if (i + k) % 2 == 0 {
                m.light(FRAME.at(u, v), y - 0.5, 42_000.0, 9.0);
            }
        }
    }
}

/// A wall of the core: brick that is painted inside too.
fn brick(m: &mut Model, a: [f32; 2], b: [f32; 2], [low, high]: [f32; 2], hole: Option<[f32; 2]>) {
    let holes: Vec<[f32; 4]> = hole
        .map(|[x0, x1]| [x0, x1, low, low + HEAD])
        .into_iter()
        .collect();
    m.wall(
        Mat::GreyBrick,
        FRAME.at(a[0], a[1]),
        FRAME.at(b[0], b[1]),
        0.2,
        low,
        high,
        &holes,
    );
}

/// A wall of glass in black frames along `u` or `v`, with a post about every `every` metres.
pub(super) fn glazed(
    m: &mut Model,
    along_u: bool,
    at: f32,
    [from, to]: [f32; 2],
    [low, high]: [f32; 2],
    every: f32,
) {
    let part = |x0: f32, x1: f32, half: f32| {
        rect(if along_u {
            [x0, at - half, x1, at + half]
        } else {
            [at - half, x0, at + half, x1]
        })
    };
    m.solid(
        Mat::ClearGlass,
        part(from + 0.01, to - 0.01, 0.01),
        low + 0.01,
        high - 0.01,
    );
    let count = ((to - from) / every).round().max(1.0) as usize;
    for i in 0..=count {
        let x = from + 0.035 + (to - from - 0.07) * i as f32 / count as f32;
        m.solid(Mat::Metal, part(x - 0.035, x + 0.035, 0.05), low, high);
    }
    for y in [low, high - 0.07] {
        m.show(Mat::Metal, part(from, to, 0.045), y, y + 0.07);
    }
}

pub(super) fn build(m: &mut Model) {
    floors(m);
    m.indoors(partitions);
    entrance(m);
    // A continuous head across the pair closes the meeting gap above the leaves.
    m.show(
        Mat::PaintGrey,
        rect([BACK_DOORS - 0.96, 250.93, BACK_DOORS + 0.96, 251.07]),
        FIRST + DOOR_HIGH - 0.01,
        FIRST + 2.16,
    );
    for door in doors() {
        if door.id.starts_with("library_main_") || door.id.starts_with("library_back_") {
            m.closed_entry(&door);
        }
    }
    for door in doors().iter().filter(|d| {
        ["library_back", "library_reading"]
            .iter()
            .any(|name| d.id.starts_with(name))
    }) {
        m.stops(door, false);
    }
}

/// The stairs, the walls between the rooms, and the ceilings.
fn partitions(m: &mut Model) {
    stairs(m);
    let first = [FIRST, SECOND - 0.3];
    let second = [SECOND, THIRD - 0.3];
    let third = [THIRD, BLOCK_ROOF - 0.3];

    // The stair, and the closet beside it, are the same on every floor.
    for heights in [first, second, third] {
        along_v(m, WELL[0] - 0.075, [227.4, 233.3], heights, &[]);
        along_v(m, LOBBY_WEST, [227.4, STAIR_WALL + 0.075], heights, &[]);
        along_u(
            m,
            STAIR_WALL,
            [CLOSET - 0.075, LOBBY_WEST - 0.075],
            heights,
            &[[STAIR_DOOR, 1.0]],
        );
        along_v(m, CLOSET, [230.4, 233.3], heights, &[]);
    }
    // The core, from the second floor up.
    let [u0, v0, u1, v1] = RISERS;
    for heights in [second, third] {
        brick(m, [-949.4, v0 + 0.1], [u1, v0 + 0.1], heights, None);
        brick(
            m,
            [u1 - 0.1, v0 + 0.2],
            [u1 - 0.1, v1 - 0.2],
            heights,
            Some([RESTROOMS[1] - v0 - 0.2, RESTROOMS[3] - v0 - 0.2]),
        );
        brick(m, [u0, v1 - 0.1], [u1, v1 - 0.1], heights, None);
        brick(m, [u0 + 0.1, 246.9], [u0 + 0.1, v1 - 0.2], heights, None);
        for v in [RESTROOMS[1] - 0.075, RESTROOMS[3] + 0.075] {
            along_u(m, v, [RESTROOMS[0], u1 - 0.2], heights, &[]);
        }
        along_v(
            m,
            RESTROOMS[0] - 0.075,
            [RESTROOMS[1] - 0.15, RESTROOMS[3] + 0.15],
            heights,
            &[],
        );
    }

    // First floor: the lobby and the hall past the core, a meeting room, and rooms for the staff.
    along_u(
        m,
        v0 + 0.075,
        [CORE_WEST + 0.075, -924.5],
        first,
        &[[-930.0, 1.2]],
    );
    along_v(m, CORE_WEST, [v0, HALL_END + 0.075], first, &[]);
    along_u(m, HALL_END, [-949.4, CORE_WEST - 0.075], first, &[]);
    along_v(m, MEETING[0], [v0 + 0.15, MEETING[1] + 0.075], first, &[]);
    along_u(m, MEETING[1], [MEETING[0] + 0.075, -924.5], first, &[]);
    along_v(m, -936.6, [MEETING[1], 266.8], first, &[]);
    along_u(m, MEETING[1], [-936.525, MEETING[0] - 0.075], first, &[]);
    // The back hall, and the wall with the screen.
    m.wall(
        Mat::Putty,
        FRAME.at(SCREEN, 240.4),
        FRAME.at(SCREEN, 250.8),
        0.15,
        FIRST,
        first[1],
        &[[
            SCREEN_DOOR - 2.0 - 240.4,
            SCREEN_DOOR + 2.0 - 240.4,
            FIRST,
            FIRST + 2.7,
        ]],
    );
    let [low, door, top] = [FIRST, FIRST + 2.15, FIRST + 2.7];
    for side in [-1.0, 1.0] {
        let (a, b) = (SCREEN_DOOR + side * 0.5, SCREEN_DOOR + side * 2.0);
        m.solid(
            Mat::ClearGlass,
            rect([SCREEN - 0.01, a.min(b), SCREEN + 0.01, a.max(b)]),
            low,
            top,
        );
        for v in [a + side * 0.025, a + side * 0.75, b - side * 0.03] {
            m.solid(
                Mat::Metal,
                rect([SCREEN - 0.04, v - 0.03, SCREEN + 0.04, v + 0.03]),
                low,
                top,
            );
        }
        for y in [low, low + 0.9, door, top - 0.06] {
            m.show(
                Mat::Metal,
                rect([SCREEN - 0.04, a.min(b), SCREEN + 0.04, a.max(b)]),
                y,
                y + 0.06,
            );
        }
    }
    m.solid(
        Mat::ClearGlass,
        rect([
            SCREEN - 0.01,
            SCREEN_DOOR - 0.5,
            SCREEN + 0.01,
            SCREEN_DOOR + 0.5,
        ]),
        door,
        top,
    );
    m.show(
        Mat::Metal,
        rect([
            SCREEN - 0.04,
            SCREEN_DOOR - 0.5,
            SCREEN + 0.04,
            SCREEN_DOOR + 0.5,
        ]),
        door,
        door + 0.06,
    );

    // The closed room in the corner under the reading room.
    let [u, v] = CLOSED;
    along_v(m, u, [v - 0.075, 240.0], first, &[]);
    along_u(m, v, [u + 0.075, -949.8], first, &[[CLOSED_DOOR, 1.0]]);

    // Second floor: the lab with its three study rooms, and the memory lab, in the wing.
    let wing = [SECOND, WING_CEILING + 0.1];
    along_v(
        m,
        LAB_EAST,
        [240.4, STUDIES + 0.075],
        wing,
        &[[LAB_DOOR, 1.9]],
    );
    let ways: Vec<[f32; 2]> = studies()
        .map(|u| [u, 1.2])
        .into_iter()
        .chain([[-960.4, 1.0]])
        .collect();
    along_u(m, STUDIES, [-975.7, LAB_EAST - 0.075], wing, &ways);
    for u in &STUDY_ENDS[1..] {
        along_v(m, *u, [STUDIES + 0.075, 250.8], wing, &[]);
    }
    // The way into Teens, and the glass wall before the hall under the skylight, with its two doors.
    along_v(
        m,
        LOBBY_WEST,
        [STAIR_WALL + 0.075, v0],
        second,
        &[[235.6, 3.6]],
    );
    let ([middle, wide], at) = (VESTIBULE, 246.3);
    let [a, b] = [middle - wide / 2.0, middle + wide / 2.0];
    glazed(m, true, at, [a, middle - 0.95], [SECOND, SECOND + 2.7], 1.7);
    glazed(m, true, at, [middle + 0.95, b], [SECOND, SECOND + 2.7], 1.7);
    glazed(
        m,
        true,
        at,
        [middle - 0.95, middle + 0.95],
        [SECOND + DOOR_HIGH + 0.02, SECOND + 2.7],
        1.9,
    );

    // Third floor: the children's room ends at the lift on one side, and at the corner for stories on the other.
    along_v(m, CLOSET, [STAIR_WALL + 0.075, v0], third, &[]);
    along_u(m, STORY_WALL, [ATRIUM[2] + 0.1, u1 + 0.075], third, &[]);
    along_v(m, u1, [STORY_WALL + 0.075, 266.8], third, &[]);

    ceilings(m);
}

/// The middles of the study rooms.
pub(super) fn studies() -> [f32; 3] {
    [0, 1, 2].map(|i| (STUDY_ENDS[i] + STUDY_ENDS[i + 1]) / 2.0)
}

fn floors(m: &mut Model) {
    let stone = Mat::Stone;
    for plan in BLOCK_FLOOR {
        m.floor(rect(plan), FIRST, 0.3, stone, Mat::Concrete);
    }
    for plan in OLD_FLOOR.into_iter().chain(WING_FLOOR) {
        m.floor(rect(plan), FIRST, 0.3, Mat::PaintGrey, Mat::Concrete);
    }
    m.indoors(upper_floors);
    roofs(m);
}

fn upper_floors(m: &mut Model) {
    let carpet = Mat::Shingle;
    let upper = without(&BLOCK_FLOOR, WELL);
    for &plan in &upper {
        m.floor(rect(plan), SECOND, 0.3, carpet, Mat::Concrete);
    }
    for plan in without(&upper, ATRIUM) {
        m.floor(rect(plan), THIRD, 0.3, Mat::Shingle, Mat::Concrete);
    }
    for plan in OLD_FLOOR.into_iter().chain(WING_FLOOR) {
        m.floor(rect(plan), SECOND, 0.3, carpet, Mat::Concrete);
    }
}

fn roofs(m: &mut Model) {
    // The roofs. The kerb of the skylight covers the edge of the hole.
    let [a, b, c, d] = SKYLIGHT;
    let hole = [a - 0.1, b - 0.02, c + 0.1, d + 0.1];
    for (plans, y) in [
        (without(&BLOCK_FLOOR, hole), BLOCK_ROOF),
        (OLD_FLOOR.to_vec(), OLD_ROOF),
        (WING_FLOOR.to_vec(), WING_ROOF),
    ] {
        for plan in plans {
            m.show(Mat::Dirt, rect(plan), y - 0.2, y + 0.03);
        }
    }
}

/// The black steel of the stair: a rail with bars and mesh between the lanes, one round the open side of the top, and a
/// handrail on each outer wall.
pub(super) fn rails(s: &mut Scene) {
    let at = |u: f32, v: f32, y: f32| {
        let p = FRAME.at(u, v);
        Vec3::new(p.x, y, p.y)
    };
    let mut bar = |a: Vec3, b: Vec3, size: f32| {
        let along = (b - a).normalize();
        let up = if along.y.abs() > 0.99 {
            Vec3::X
        } else {
            (Vec3::Y - along * along.y).normalize()
        };
        s.mat(Mat::Metal).tilted_block(
            (a + b) / 2.0,
            along,
            up,
            Vec3::new(a.distance(b), size, size),
        );
    };
    let middle = (WELL[0] + WELL[2]) / 2.0;
    let mut guard = |a: Vec3, b: Vec3| {
        let up = |t: f32, y: f32| a.lerp(b, t) + Vec3::Y * y;
        for y in [0.12, 1.0] {
            bar(up(0.0, y), up(1.0, y), 0.05);
        }
        for y in [0.3, 0.48, 0.66, 0.84] {
            bar(up(0.0, y), up(1.0, y), 0.012);
        }
        let posts = (a.distance(b) / 1.2).round() as usize;
        for i in 0..=posts {
            let t = 0.01 + 0.98 * i as f32 / posts as f32;
            bar(up(t, -0.1), up(t, 1.0), 0.045);
        }
        let wires = (a.distance(b) / 0.16).round() as usize;
        for i in 1..wires {
            let t = i as f32 / wires as f32;
            bar(up(t, 0.12), up(t, 1.0), 0.012);
        }
    };
    for (from, to) in [(FIRST, SECOND), (SECOND, THIRD)] {
        let half = (from + to) / 2.0;
        guard(
            at(middle - 0.04, WELL[3], from),
            at(middle - 0.04, TURN, half),
        );
        guard(
            at(middle + 0.04, TURN, half),
            at(middle + 0.04, WELL[3], to),
        );
    }
    guard(at(WELL[0], WELL[3], THIRD), at(middle, WELL[3], THIRD));
    for (from, to) in [(FIRST, SECOND), (SECOND, THIRD)] {
        let half = (from + to) / 2.0;
        bar(
            at(WELL[0] + 0.07, WELL[3], from + 0.9),
            at(WELL[0] + 0.07, TURN, half + 0.9),
            0.045,
        );
        bar(
            at(WELL[2] - 0.07, TURN, half + 0.9),
            at(WELL[2] - 0.07, WELL[3], to + 0.9),
            0.045,
        );
    }
}

/// The steps up from each of the first two floors.
fn stairs(m: &mut Model) {
    let middle = (WELL[0] + WELL[2]) / 2.0;
    let wide = (WELL[2] - WELL[0]) / 2.0 - 0.06;
    let (up, back) = (
        (WELL[0] + middle - 0.06) / 2.0,
        (WELL[2] + middle + 0.06) / 2.0,
    );
    for (from, to) in [(FIRST, SECOND), (SECOND, THIRD)] {
        let half = (from + to) / 2.0;
        for (u, [v0, v1], y0, y1) in [
            (up, [WELL[3], TURN], from, half),
            (back, [TURN, WELL[3]], half, to),
        ] {
            m.stairs.push(m.slabs.len());
            m.ramp(
                FRAME.at(u, v0),
                FRAME.at(u, v1),
                wide,
                y0,
                y1,
                0.25,
                Mat::Terracotta,
                Mat::Putty,
            );
            let steps = ((y1 - y0) / 0.17_f32).round() as usize;
            for i in 0..steps {
                let t = (i as f32 + 0.5) / steps as f32;
                let (v, y) = (v0 + (v1 - v0) * t, y0 + (y1 - y0) * t);
                m.show(
                    Mat::Charcoal,
                    rect([u - wide / 2.0, v - 0.03, u + wide / 2.0, v + 0.03]),
                    y - 0.01,
                    y + 0.025,
                );
            }
        }
        m.floor(
            rect([WELL[0], 227.4, WELL[2], TURN]),
            half,
            0.25,
            Mat::Terracotta,
            Mat::Putty,
        );
        m.light(FRAME.at(middle, 229.0), half + 2.4, 30_000.0, 7.0);
    }
    // The red-brown floor before the doors.
    for y in [FIRST, SECOND, THIRD] {
        m.show(
            Mat::Terracotta,
            rect([WELL[0], WELL[3], WELL[2], 233.3]),
            y,
            y + 0.012,
        );
    }
    // The rail between the lanes. Nobody goes under the second lane on the first floor, or falls into the first one on the third.
    m.edge(
        FRAME.at(middle, TURN),
        FRAME.at(middle, WELL[3]),
        0.08,
        FIRST,
        THIRD + 1.0,
    );
    m.solid(
        Mat::Putty,
        rect([middle + 0.06, WELL[3] - 0.1, WELL[2], WELL[3]]),
        FIRST,
        SECOND - 0.3,
    );
    m.edge(
        FRAME.at(WELL[0], WELL[3] - 0.04),
        FRAME.at(middle, WELL[3] - 0.04),
        0.08,
        THIRD - 0.3,
        THIRD + 1.0,
    );
    m.show(
        Mat::Trim,
        rect([WELL[0], 227.4, WELL[2], 233.3]),
        CEILINGS[2],
        CEILINGS[2] + 0.03,
    );
}

/// The ceiling over the lab and the study rooms, which leaves the wing's windows clear.
const WING_CEILING: f32 = 41.85;

fn ceilings(m: &mut Model) {
    let [low, middle, high] = CEILINGS;
    let [_, v0, u1, v1] = RISERS;
    // The lobby has one long panel of light, behind a grid of gold squares.
    let lobby = [LOBBY_WEST + 0.075, 227.4, -924.5, v0];
    m.show(Mat::Trim, rect(lobby), low, low + 0.03);
    let [a, b, c, d] = [-935.4, 232.1, -926.2, 235.3];
    m.show(Mat::SignGlow, rect([a, b, c, d]), low - 0.02, low);
    for i in 0..=23 {
        let u = a + (c - a) * i as f32 / 23.0;
        m.show(
            Mat::Gold,
            rect([u - 0.012, b, u + 0.012, d]),
            low - 0.08,
            low - 0.02,
        );
    }
    for i in 0..=8 {
        let v = b + (d - b) * i as f32 / 8.0;
        m.show(
            Mat::Gold,
            rect([a, v - 0.012, c, v + 0.012]),
            low - 0.085,
            low - 0.02,
        );
    }
    for u in [-933.0, -928.4] {
        m.light(FRAME.at(u, 233.7), low - 0.5, 60_000.0, 11.0);
    }
    let west = [-949.4, 230.8, CLOSET - 0.075, STAIR_WALL + 0.075];
    let hall = [-949.4, STAIR_WALL + 0.075, LOBBY_WEST - 0.075, v0];
    let closet = [CLOSET + 0.075, 227.4, WELL[0] - 0.15, 233.3];
    for y in CEILINGS {
        m.show(Mat::Trim, rect(closet), y, y + 0.03);
    }
    // The first floor.
    for plan in [
        west,
        hall,
        [-949.4, v0, CORE_WEST - 0.075, HALL_END - 0.075],
        [MEETING[0] + 0.075, v0 + 0.15, -924.5, MEETING[1] - 0.075],
        [-936.5, MEETING[1] + 0.075, -924.5, 266.8],
        [-957.3, v1, -936.7, 266.8],
    ] {
        ceiling(m, plan, low);
    }
    m.show(
        Mat::Trim,
        rect([-957.3, 246.9, RISERS[0], v1]),
        low,
        low + 0.03,
    );
    // The two floors over it, round the core and the hall under the skylight.
    for (i, y) in [middle, high].into_iter().enumerate() {
        let west_end = if i == 0 { -949.4 } else { CLOSET + 0.075 };
        if i == 0 {
            ceiling(m, west, y);
        }
        let hall = [
            west_end,
            hall[1],
            if i == 0 {
                LOBBY_WEST - 0.075
            } else {
                LOBBY_WEST
            },
            v0,
        ];
        for plan in [
            hall,
            [
                LOBBY_WEST + if i == 0 { 0.075 } else { 0.0 },
                227.4,
                -924.5,
                v0,
            ],
            [u1, v0, -924.5, v1],
            [
                RESTROOMS[0],
                RESTROOMS[1],
                RESTROOMS[2] - 0.01,
                RESTROOMS[3],
            ],
            [ATRIUM[2], v1, -924.5, ATRIUM[3]],
            [-957.3, ATRIUM[3], u1, 266.8],
            [u1, ATRIUM[3], -924.5, 266.8],
            [-957.3, 246.9, ATRIUM[0], ATRIUM[3]],
        ] {
            ceiling(m, plan, y);
        }
    }
    // The wing and the link, and under the reading room.
    ceiling(m, [-975.7, 240.4, SCREEN - 0.075, 250.8], low);
    ceiling(m, [SCREEN + 0.075, 240.4, -949.8, 246.5], low);
    ceiling(m, [SCREEN + 0.075, 246.5, -957.7, 250.8], low);
    ceiling(m, [-976.3, 226.3, -949.8, 240.0], low);
    ceiling(m, [-968.6, 223.3, -957.2, 226.3], low);
    ceiling(
        m,
        [-975.7, 240.4, LAB_EAST - 0.075, STUDIES - 0.075],
        WING_CEILING,
    );
    for pair in STUDY_ENDS.windows(2) {
        ceiling(
            m,
            [pair[0] + 0.075, STUDIES + 0.075, pair[1] - 0.075, 250.8],
            WING_CEILING,
        );
    }
    ceiling(
        m,
        [MEMORY[0] + 0.075, STUDIES + 0.075, -957.7, 250.8],
        middle,
    );
    ceiling(m, [LAB_EAST + 0.075, 240.4, -949.8, 246.5], middle);
    // The alcove over the old front door.
    m.show(Mat::Cream, rect([-968.6, 223.3, -957.2, 225.9]), 43.1, 43.2);
    for u in [-966.0, -959.8] {
        m.light(FRAME.at(u, 224.4), 42.4, 26_000.0, 7.0);
    }
    // The lamps of the reading room, which hang in rows of three.
    for u in BOWLS {
        for v in LAMP_ROWS {
            m.light(FRAME.at(u, v), LAMP - 0.35, 70_000.0, 12.0);
        }
    }
}

/// Where the reading room's bowls of light hang.
pub(super) const BOWLS: [f32; 4] = [-973.0, -966.4, -959.8, -953.2];
pub(super) const LAMP_ROWS: [f32; 3] = [229.0, 233.15, 237.3];
pub(super) const LAMP: f32 = 41.2;

/// The glass wall under the canopy, round the two pairs of main doors.
fn entrance(m: &mut Model) {
    let at = -924.1 - 0.2;
    let (half, head) = (ENTRANCE / 2.0, FIRST + DOOR_HIGH + 0.02);
    let pane = |m: &mut Model, a: f32, b: f32, low: f32, high: f32| {
        m.solid(
            Mat::ClearGlass,
            rect([at - 0.01, a, at + 0.01, b]),
            low,
            high,
        )
    };
    pane(m, DOOR - half, DOOR + half, head, 37.12);
    pane(m, DOOR - half, DOOR - 1.87, FIRST, head);
    pane(m, DOOR + 1.87, DOOR + half, FIRST, head);
    for v in [-half + 0.04, -1.87, 0.0, 1.87, half - 0.04] {
        m.solid(
            Mat::Charcoal,
            rect([at - 0.06, DOOR + v - 0.04, at + 0.06, DOOR + v + 0.04]),
            FIRST,
            37.12,
        );
    }
    for y in [head - 0.02, 37.05] {
        m.show(
            Mat::Charcoal,
            rect([at - 0.06, DOOR - half, at + 0.06, DOOR + half]),
            y - 0.01,
            y + 0.07,
        );
    }
}

const DOOR_HIGH: f32 = 2.12;

pub(super) fn doors() -> Vec<Door> {
    let door = |id,
                label,
                [u, v]: [f32; 2],
                y: f32,
                along: Vec2,
                into: Vec2,
                width: f32,
                mat: Mat,
                panes: usize,
                open: bool| {
        let hinge = FRAME.at(u, v);
        Door {
            id,
            label,
            hinge: Vec3::new(hinge.x, y, hinge.y),
            along,
            into,
            width,
            height: DOOR_HIGH,
            mat,
            panes,
            open,
        }
    };
    let (u, v) = (FRAME.u, FRAME.v);
    let main = |id, aside: f32, way: f32| {
        door(
            id,
            "Library door",
            [-924.3, DOOR + aside],
            FIRST,
            v * way,
            -u,
            0.89,
            Mat::Charcoal,
            1,
            false,
        )
    };
    let back = |id, aside: f32, way: f32| {
        door(
            id,
            "Library back door",
            [BACK_DOORS + aside, 251.0],
            FIRST,
            u * way,
            -v,
            0.895,
            Mat::PaintGrey,
            1,
            false,
        )
    };
    let reading = |id, at: f32, way: f32| {
        door(
            id,
            "Reading room door",
            [at - way * 0.89, 240.2],
            SECOND,
            u * way,
            v,
            0.88,
            Mat::Metal,
            2,
            true,
        )
    };
    let study = |id, at: f32| {
        door(
            id,
            "Study room door",
            [at - 0.58, STUDIES],
            SECOND,
            u,
            v,
            1.16,
            Mat::Pine,
            1,
            true,
        )
    };
    let [one, two, three] = studies();
    let stair = |id, floor: f32| {
        door(
            id,
            "Stair door",
            [STAIR_DOOR - 0.48, STAIR_WALL],
            floor,
            u,
            -v,
            0.96,
            Mat::Charcoal,
            1,
            false,
        )
    };
    let glass = |id, way: f32| {
        door(
            id,
            "Glass door",
            [VESTIBULE[0] - way * 0.94, 246.3],
            SECOND,
            u * way,
            v,
            0.93,
            Mat::Metal,
            2,
            true,
        )
    };
    vec![
        stair("library_stair_1", FIRST),
        stair("library_stair_2", SECOND),
        stair("library_stair_3", THIRD),
        glass("library_skylight_west", 1.0),
        glass("library_skylight_east", -1.0),
        main("library_main_1", -1.83, 1.0),
        main("library_main_2", -0.04, -1.0),
        main("library_main_3", 0.04, 1.0),
        main("library_main_4", 1.83, -1.0),
        back("library_back_west", -0.9, 1.0),
        back("library_back_east", 0.9, -1.0),
        door(
            "library_genealogy",
            "Genealogy and archives door",
            [SCREEN, SCREEN_DOOR - 0.47],
            FIRST,
            v,
            -u,
            0.94,
            Mat::Pine,
            0,
            false,
        ),
        door(
            "library_closed_room",
            "Door without a name",
            [CLOSED_DOOR - 0.48, CLOSED[1]],
            FIRST,
            u,
            v,
            0.96,
            Mat::Pine,
            0,
            false,
        ),
        door(
            "library_meeting",
            "Meeting room door",
            [-930.58, RISERS[1] + 0.075],
            FIRST,
            u,
            v,
            1.16,
            Mat::Pine,
            1,
            false,
        ),
        reading("library_reading_1", READING_BAYS[1], 1.0),
        reading("library_reading_2", READING_BAYS[1], -1.0),
        reading("library_reading_3", READING_BAYS[5], 1.0),
        reading("library_reading_4", READING_BAYS[5], -1.0),
        door(
            "library_lab_west",
            "Computer lab door",
            [LAB_EAST, LAB_DOOR - 0.94],
            SECOND,
            v,
            -u,
            0.93,
            Mat::Pine,
            1,
            true,
        ),
        door(
            "library_lab_east",
            "Computer lab door",
            [LAB_EAST, LAB_DOOR + 0.94],
            SECOND,
            -v,
            -u,
            0.93,
            Mat::Pine,
            1,
            true,
        ),
        study("library_study_1", one),
        study("library_study_2", two),
        study("library_study_3", three),
        door(
            "library_memory",
            "Memory Lab door",
            [-960.88, MEMORY[1]],
            SECOND,
            u,
            v,
            0.96,
            Mat::Pine,
            1,
            false,
        ),
    ]
}
