//! The junior high of 1950: a long wing of two floors with classrooms on both sides of a corridor, the bridge to the building with
//! the library, and the walls that are left of its gymnasium, which burned in August 2015. Rooms and stairs are those of the
//! plans of 2014. The classrooms are apartments here. Places are `[u, v]`: `u` from the west side, `v` from the south end.

use super::*;

pub static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-2035.41, 2064.7, 324.45));

pub const WIDE: f32 = 20.05;
pub const DEEP: f32 = 99.8;
pub const FLOORS: [f32; 2] = [47.3, 50.7];
/// The landing over the way in at the west, and the library.
const LANDING: f32 = 49.8;
pub const LIBRARY: f32 = 49.75;
const FOOT: f32 = 45.6;
const TOP: f32 = 54.5;
const BOOKS_TOP: f32 = 53.25;
/// The corridor.
pub const HALLWAY: [f32; 2] = [7.35, 11.7];
/// The wing north of here is only as wide as this: the gymnasium stood beside it.
pub const NORTH: f32 = 77.8;
const NARROW: f32 = 12.05;

const OUTER: f32 = 0.34;
const INNER: f32 = 0.16;

const OUT: Side = Side {
    wall: BRICK,
    trim: WHITE,
    kind: Kind::Plain,
    floor: None,
};
const PALE_OUT: Side = Side { wall: PALE, ..OUT };
const BLOCK: Ink = C(0xdedacb);
const ROOMS: [Ink; 2] = [C(0xd8d2bd), C(0xd3d7cc)];

fn inside(ink: Ink, y: f32) -> Side {
    Side {
        wall: ink,
        trim: C(0xcfc6ac),
        kind: Kind::Plain,
        floor: Some(y),
    }
}

const IDS: [&str; 48] = [
    "miller_wing_0",
    "miller_wing_1",
    "miller_wing_2",
    "miller_wing_3",
    "miller_wing_4",
    "miller_wing_5",
    "miller_wing_6",
    "miller_wing_7",
    "miller_wing_8",
    "miller_wing_9",
    "miller_wing_10",
    "miller_wing_11",
    "miller_wing_12",
    "miller_wing_13",
    "miller_wing_14",
    "miller_wing_15",
    "miller_wing_16",
    "miller_wing_17",
    "miller_wing_18",
    "miller_wing_19",
    "miller_wing_20",
    "miller_wing_21",
    "miller_wing_22",
    "miller_wing_23",
    "miller_wing_24",
    "miller_wing_25",
    "miller_wing_26",
    "miller_wing_27",
    "miller_wing_28",
    "miller_wing_29",
    "miller_wing_30",
    "miller_wing_31",
    "miller_wing_32",
    "miller_wing_33",
    "miller_wing_34",
    "miller_wing_35",
    "miller_wing_36",
    "miller_wing_37",
    "miller_wing_38",
    "miller_wing_39",
    "miller_wing_40",
    "miller_wing_41",
    "miller_wing_42",
    "miller_wing_43",
    "miller_wing_44",
    "miller_wing_45",
    "miller_wing_46",
    "miller_wing_47",
];

/// Where the walls between the rooms are, for the west and the east side of each floor.
const WEST: [&[[f32; 2]]; 2] = [
    &[
        [0.0, 9.5],
        [9.5, 18.8],
        [18.8, 28.0],
        [28.0, 37.4],
        [41.3, 50.4],
        [50.4, 59.6],
        [59.6, 68.9],
        [68.9, 77.8],
        [85.9, 90.8],
        [90.8, 99.8],
    ],
    &[
        [0.0, 9.4],
        [9.4, 18.6],
        [18.6, 27.8],
        [27.8, 36.6],
        [41.2, 53.2],
        [53.2, 56.4],
        [56.4, 68.9],
        [68.9, 77.8],
        [85.9, 90.8],
        [90.8, 99.8],
    ],
];
const EAST: [&[[f32; 2]]; 2] = [
    &[
        [0.0, 9.5],
        [9.5, 18.9],
        [18.9, 28.0],
        [28.0, 37.3],
        [41.2, 50.4],
        [50.4, 59.6],
        [59.6, 68.9],
        [68.9, 77.8],
    ],
    &[
        [0.0, 9.4],
        [9.4, 18.6],
        [18.6, 27.8],
        [27.8, 37.3],
        [41.2, 53.0],
        [53.0, 65.5],
        [65.5, 77.8],
    ],
];
/// The middle stair, at the east, and the one at the west over the way in: from and to along `v`.
const MIDDLE: [f32; 2] = [37.3, 41.2];
const BAY: [f32; 2] = [77.8, 85.9];
/// Its flights at the sides, and the way between them.
const FLIGHTS: [f32; 2] = [79.9, 83.8];
/// The hall at the south end, and the stair beside it.
const HALL: [f32; 4] = [5.2, -5.6, 13.4, 0.0];
const TOWER: [f32; 4] = [13.4, -4.65, WIDE, 0.0];
/// The bridge and the building with the library.
const BRIDGE: [f32; 4] = [-13.2, 35.9, 0.0, 41.5];
pub const BOOKS: [f32; 4] = [-42.4, 28.9, -13.2, 48.6];
const PORTICO: [f32; 2] = [-32.2, -23.8];
const CROSS: [f32; 2] = [-29.6, -26.4];
/// What is left of the gymnasium.
pub const SHELL: [f32; 4] = [NARROW, NORTH, 44.4, 99.4];

/// The apartments: from and to along `v`, the floor, and whether it is at the east side.
pub fn flats() -> Vec<([f32; 2], f32, bool)> {
    let mut all = Vec::new();
    for (level, y) in FLOORS.into_iter().enumerate() {
        for (rooms, east) in [(WEST[level], false), (EAST[level], true)] {
            all.extend(rooms.iter().filter(|r| r[1] - r[0] > 7.0).map(|&r| (r, y, east)));
        }
    }
    all
}

fn windows([a, b]: [f32; 2], level: usize) -> Vec<([f32; 2], [f32; 2], Fill)> {
    let count = ((b - a) / 3.0).floor().max(1.0);
    let each = (b - a) / count;
    let y = [[0.95, 2.75], [0.95, 2.9]][level];
    (0..count as usize)
        .map(|i| {
            let v = a + each * (i as f32 + 0.5);
            ([v - 1.12, v + 1.12], y, Fill::Glass(2))
        })
        .collect()
}

fn pair(a: &'static str, b: &'static str, label: &'static str, mat: Mat) -> Fill {
    Fill::Pair(
        Leaf {
            id: a,
            label,
            mat,
            panes: 1,
            ..LEAF
        },
        b,
    )
}

pub fn outer() -> Vec<Run> {
    let mut all = Vec::new();
    let w = |line, sides, y: [f32; 3], holes: &[_]| wall(&SITE, line, sides, OUTER, y, holes);
    for (level, floor) in FLOORS.into_iter().enumerate() {
        let y = [[FOOT, FLOORS[1] - 0.02, floor], [FLOORS[1] - 0.02, TOP, floor]][level];
        let flat = [OUT, inside(ROOMS[level], floor)];
        let block = [OUT, inside(BLOCK, floor)];
        // The west side, with the way to the bridge or the door under it, and the bay of the stair.
        let holes = |rooms: &[[f32; 2]], from: f32, to: f32| {
            rooms
                .iter()
                .filter(|r| r[0] > from - 0.01 && r[1] < to + 0.01)
                .flat_map(|&r| windows(r, level))
                .collect::<Vec<_>>()
        };
        let under = [(
            [38.4, 40.2],
            [0.0, 2.15],
            pair("miller_under_a", "miller_under_b", "Door", Mat::Navy),
        )];
        let over = [([37.0, 40.6], [0.0, 2.6], Fill::Open)];
        let mut south = holes(WEST[level], 0.0, 37.5);
        south.extend(holes(WEST[level], 41.0, BAY[0]));
        south.extend(if level == 0 { under } else { over });
        all.push(w([[0.0, BAY[0]], [0.0, 0.0]], flat, y, &south));
        all.push(w(
            [[0.0, DEEP], [0.0, BAY[1]]],
            flat,
            y,
            &holes(WEST[level], BAY[1], DEEP),
        ));
        // The east side.
        let mut east = holes(EAST[level], 0.0, 37.5);
        east.extend(holes(EAST[level], 41.0, NORTH));
        east.push((
            [38.4, 40.1],
            if level == 0 { [1.0, 1.8] } else { [0.95, 2.9] },
            Fill::Glass(2),
        ));
        all.push(w([[WIDE, 0.0], [WIDE, NORTH]], flat, y, &east));
        // The north end, and the wall that the gymnasium leaned on.
        let north = [(
            [8.6, 10.4],
            [0.0, 2.15],
            pair("miller_north_a", "miller_north_b", "Door", Mat::Navy),
        )];
        all.push(w(
            [[NARROW, DEEP], [0.0, DEEP]],
            block,
            y,
            if level == 0 {
                &north
            } else {
                &[([8.6, 10.4], [0.95, 2.7], Fill::Glass(2))]
            },
        ));
        let shut = [(
            [88.0, 89.8],
            [0.0, 2.15],
            pair("miller_court_a", "miller_court_b", "Door", Mat::Navy),
        )];
        all.push(w(
            [[NARROW, NORTH], [NARROW, DEEP]],
            [Side { wall: WHITE, ..OUT }, inside(BLOCK, floor)],
            y,
            if level == 0 { &shut } else { &[] },
        ));
        all.push(w([[WIDE, NORTH], [NARROW, NORTH]], flat, y, &[]));
        // The south end: the rooms at the west, the hall with its door and the window box over it, and the blind tower.
        let [u0, v0, u1, _] = HALL;
        all.push(w([[0.0, 0.0], [u0, 0.0]], flat, y, &[]));
        all.push(w(
            [[u0, 0.0], [u0, v0]],
            block,
            y,
            if level == 0 {
                &[]
            } else {
                &[([-3.6, -2.0], [0.95, 2.9], Fill::Glass(2))]
            },
        ));
        let front: &[_] = if level == 0 {
            &[(
                [8.4, 10.2],
                [0.0, 2.15],
                pair("miller_south_a", "miller_south_b", "Door", Mat::Cream),
            )]
        } else {
            &[([6.3, 12.3], [0.95, 2.95], Fill::Glass(6))]
        };
        all.push(w([[u0, v0], [u1, v0]], block, y, front));
        all.push(w(
            [[u1, TOWER[1]], [WIDE, TOWER[1]]],
            block,
            [y[0], if level == 1 { 55.4 } else { y[1] }, y[2]],
            &[],
        ));
        all.push(w(
            [[WIDE, TOWER[1]], [WIDE, 0.0]],
            block,
            [y[0], if level == 1 { 55.4 } else { y[1] }, y[2]],
            if level == 0 {
                &[]
            } else {
                &[([-3.2, -1.6], [0.95, 2.9], Fill::Glass(2))]
            },
        ));
        // The bay of the stair at the west.
        let bay: &[_] = if level == 0 {
            &[
                (
                    [80.1, 81.75],
                    [0.0, 2.15],
                    pair("miller_bay_a", "miller_bay_b", "Door", Mat::Navy),
                ),
                (
                    [81.95, 83.6],
                    [0.0, 2.15],
                    pair("miller_bay_c", "miller_bay_d", "Door", Mat::Navy),
                ),
            ]
        } else {
            &[
                ([78.5, 80.6], [0.35, 2.9], Fill::Glass(2)),
                ([80.8, 82.9], [0.35, 2.9], Fill::Glass(2)),
                ([83.1, 85.2], [0.35, 2.9], Fill::Glass(2)),
            ]
        };
        all.push(w([[-0.8, BAY[1]], [-0.8, BAY[0]]], block, y, bay));
        all.push(w([[-0.8, BAY[0]], [0.0, BAY[0]]], block, y, &[]));
        all.push(w([[0.0, BAY[1]], [-0.8, BAY[1]]], block, y, &[]));
    }
    // The bridge: a solid foot on the bank, and a band of windows.
    let [u0, v0, u1, v1] = BRIDGE;
    let y = [LIBRARY - 0.43, 53.9, 50.2];
    let span = [PALE_OUT, inside(BLOCK, 50.0)];
    let glass = |a: f32, b: f32| ([a, b], [1.3, 2.9], Fill::Glass(3));
    all.push(w(
        [[u0 + 0.36, v0], [u1 - 0.02, v0]],
        span,
        y,
        &[glass(-5.8, -3.4), glass(-3.0, -0.6)],
    ));
    all.push(w(
        [[u1 - 0.02, v1], [u0 + 0.36, v1]],
        span,
        y,
        &[glass(-5.8, -3.4), glass(-3.0, -0.6)],
    ));
    // The library.
    let [u0, v0, u1, v1] = BOOKS;
    let y = [47.6, BOOKS_TOP, LIBRARY];
    let room = [OUT, inside(C(0xd9dccb), LIBRARY)];
    let three = |list: &[f32]| {
        list.iter()
            .map(|&u| ([u - 1.25, u + 1.25], [0.85, 2.6], Fill::Glass(3)))
            .collect::<Vec<_>>()
    };
    let mut north = three(&[-40.4, -37.3, -34.2, -21.6, -18.7, -15.8]);
    north.push((
        [-28.95, -27.05],
        [0.0, 2.15],
        pair("miller_books_a", "miller_books_b", "Library", Mat::Navy),
    ));
    let mut south = three(&[-40.4, -37.3, -34.2, -21.6, -18.7, -15.8]);
    south.push((
        [-28.95, -27.05],
        [0.0, 2.15],
        pair("miller_books_c", "miller_books_d", "Library", Mat::Navy),
    ));
    let high = |list: &[f32]| {
        list.iter()
            .map(|&v| ([v - 1.25, v + 1.25], [1.8, 2.7], Fill::Glass(3)))
            .collect::<Vec<_>>()
    };
    all.push(w([[u1, v1], [u0, v1]], room, y, &north));
    all.push(w([[u0, v0], [u1, v0]], room, y, &south));
    all.push(w([[u0, v1], [u0, v0]], room, y, &high(&[31.5, 35.0, 38.7, 42.4, 46.0])));
    all.push(w(
        [[u1, v0], [u1, v1]],
        room,
        y,
        &[
            ([32.0, 33.6], [0.85, 2.6], Fill::Glass(2)),
            ([36.9, 40.6], [0.0, 2.6], Fill::Open),
            ([44.2, 45.8], [0.85, 2.6], Fill::Glass(2)),
        ],
    ));
    all
}

fn inner() -> Vec<Run> {
    let mut all = Vec::new();
    let mut ids = IDS.iter();
    let mut leaf = |label, mat, left| {
        Fill::Door(Leaf {
            id: ids.next().unwrap(),
            label,
            mat,
            panes: 0,
            left,
            ..LEAF
        })
    };
    let [f, r] = HALLWAY;
    for (level, floor) in FLOORS.into_iter().enumerate() {
        let y = [floor - 0.1, [FLOORS[1] - 0.2, TOP - 0.3][level], floor];
        let (hall, flat) = (inside(BLOCK, floor), inside(ROOMS[level], floor));
        let w = |line, sides, holes: &[_]| wall(&SITE, line, sides, INNER, y, holes);
        // Along the corridor: a door for each room, and gaps where the stairs and the bridge are.
        let west = WEST[level];
        for part in [&west[..4], &west[4..8], &west[8..]] {
            let doors: Vec<_> = part
                .iter()
                .map(|r| {
                    let v = r[0] + 0.75;
                    (
                        [v, v + 1.0],
                        [0.0, 2.1],
                        leaf(if r[1] - r[0] > 7.0 { "Apartment" } else { "Store" }, Mat::Pine, false),
                    )
                })
                .collect();
            all.push(w(
                [[f, part[0][0].max(0.2)], [f, part[part.len() - 1][1].min(DEEP - 0.2)]],
                [hall, flat],
                &doors,
            ));
        }
        let east = EAST[level];
        for part in [&east[..4], &east[4..]] {
            let doors: Vec<_> = part
                .iter()
                .map(|r| {
                    let v = r[0] + 0.75;
                    ([v, v + 1.0], [0.0, 2.1], leaf("Apartment", Mat::Pine, true))
                })
                .collect();
            all.push(w(
                [[r, part[part.len() - 1][1].min(NORTH - 0.2)], [r, part[0][0].max(0.2)]],
                [hall, flat],
                &doors,
            ));
        }
        // Between the south hall with its stair and the rooms.
        all.push(w([[HALL[0], 0.0], [f - 0.06, 0.0]], [hall, flat], &[]));
        all.push(w([[r + 0.06, 0.0], [WIDE - 0.3, 0.0]], [hall, flat], &[]));
        // Between the rooms.
        for (rooms, [a, b]) in [(west, [0.3, f - INNER]), (east, [r + INNER, WIDE - 0.3])] {
            for pair in rooms.windows(2) {
                let (v, next) = (pair[0][1], pair[1][0]);
                if next - v < 0.1 {
                    all.push(w([[a, v - INNER / 2.0], [b, v - INNER / 2.0]], [flat, flat], &[]));
                } else {
                    all.push(w(
                        [[b, v - INNER], [a, v - INNER]].map(|[u, v]| [u, v + INNER]),
                        [hall, flat],
                        &[],
                    ));
                    all.push(w([[a, next], [b, next]], [hall, flat], &[]));
                }
            }
        }
    }
    // The library: a corridor to the bridge, a hall from door to door, the room with the books, and offices.
    let [_, v0, u1, v1] = BOOKS;
    let (hall, room) = (inside(WHITE, LIBRARY), inside(C(0xd9dccb), LIBRARY));
    let y = [LIBRARY - 0.1, BOOKS_TOP - 0.25, LIBRARY];
    let w = |line, sides, holes: &[_]| wall(&SITE, line, sides, INNER, y, holes);
    let way = |a: f32| [a, a + 1.0];
    all.extend([
        w([[u1 - 0.34, 41.0], [CROSS[1], 41.0]], [hall, room], &[]),
        w(
            [[CROSS[1], 36.5], [u1 - 0.34, 36.5]],
            [hall, room],
            &[(way(-20.0), [0.0, 2.1], leaf("Lounge", Mat::Navy, false))],
        ),
        w(
            [[CROSS[1], v1 - 0.34], [CROSS[1], 41.0]],
            [hall, room],
            &[(way(42.2), [0.0, 2.1], leaf("Office", Mat::Navy, false))],
        ),
        w(
            [[CROSS[1], 36.5], [CROSS[1], v0 + 0.34]],
            [hall, room],
            &[(way(33.6), [0.0, 2.1], leaf("Office", Mat::Navy, false))],
        ),
        w(
            [[CROSS[0], v0 + 0.34], [CROSS[0], v1 - 0.34]],
            [hall, room],
            &[
                ([44.0, 45.8], [0.0, 2.1], Fill::Open),
                (way(31.0), [0.0, 2.1], leaf("Work room", Mat::Navy, false)),
            ],
        ),
        w([[CROSS[0] - INNER, 36.4], [-34.2, 36.4]], [room, room], &[]),
        w(
            [[-34.2, 36.4], [-34.2, v0 + 0.34]],
            [room, room],
            &[(way(34.4), [0.0, 2.1], Fill::Open)],
        ),
        w([[-23.6, 36.5 - INNER], [-23.6, v0 + 0.34]], [room, room], &[]),
    ]);
    all
}

/// The burnt gymnasium: brick to the height of its lost floor, with the holes of the windows, open to the car park.
fn shell_walls() -> Vec<Run> {
    let [u0, v0, u1, v1] = SHELL;
    let sooty = Side {
        wall: C(0x8d8478),
        trim: C(0x8d8478),
        kind: Kind::Plain,
        floor: None,
    };
    let y = [FOOT, 50.5, 47.3];
    let hole = |u: f32, half: f32| ([u - half, u + half], [1.15, 2.7], Fill::Open);
    let north: Vec<_> = [15.6, 19.6, 23.6, 27.6, 31.6, 35.2, 38.2, 41.4]
        .iter()
        .map(|&u| hole(u, if u < 33.0 { 1.35 } else { 0.7 }))
        .collect();
    let south: Vec<_> = (0..8).map(|i| hole(23.4 + 2.6 * i as f32, 0.75)).collect();
    let w = |line, holes: &[_]| wall(&SITE, line, [Side { trim: BRICK, ..OUT }, sooty], 0.4, y, holes);
    vec![
        w([[u1, v1], [u0 + 0.02, v1]], &north),
        w([[WIDE + 0.02, v0], [u1, v0]], &south),
        w([[u1, v0 + 0.42], [u1, v0 + 4.6]], &[]),
        w([[u1, v1 - 5.2], [u1, v1 - 0.42]], &[]),
    ]
}

pub fn runs() -> Vec<Run> {
    outer().into_iter().chain(inner()).chain(shell_walls()).collect()
}

/// The walls beside the flights over the way in, to the height of the landing.
fn cheeks() -> [[f32; 4]; 2] {
    FLIGHTS.map(|v| [2.9, v - 0.06, 7.2, v + 0.06])
}

/// The rails: from and to, with the height at each end.
fn rails() -> Vec<[[f32; 3]; 2]> {
    let [low, high] = FLOORS;
    let [f, r] = HALLWAY;
    vec![
        // The stair at the south end.
        [[13.7, low, -2.4], [17.6, 49.0, -2.4]],
        [[17.6, 49.0, -2.32], [13.7, high, -2.32]],
        [[13.55, high, -4.3], [13.55, high, -2.4]],
        // The middle one.
        [[r + 0.9, low, 39.2], [17.0, 49.0, 39.2]],
        [[17.0, 49.0, 39.28], [r + 0.9, high, 39.28]],
        [[r + 0.75, high, 37.4], [r + 0.75, high, 39.2]],
        // The one at the west: along the two wells, and beside the flight in the middle.
        [[f - 0.05, high, BAY[0] + 0.1], [f - 0.05, high, FLIGHTS[0]]],
        [[f - 0.05, high, FLIGHTS[1]], [f - 0.05, high, BAY[1] - 0.1]],
        [[4.6, high, FLIGHTS[0]], [f - 0.05, high, FLIGHTS[0]]],
        [[4.6, high, FLIGHTS[1]], [f - 0.05, high, FLIGHTS[1]]],
        [[2.9, LANDING, FLIGHTS[0]], [4.6, high, FLIGHTS[0]]],
        [[2.9, LANDING, FLIGHTS[1]], [4.6, high, FLIGHTS[1]]],
    ]
}

pub fn build(m: &mut Model) {
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(&SITE, r), y, 0.2, mat, Mat::Trim);
    let [low, high] = FLOORS;
    let [f, r] = HALLWAY;
    let d = 0.1;
    // Floors end inside the walls.
    let (a0, a1, m0, m1) = (BAY[0] - 0.08, BAY[1] + 0.08, MIDDLE[0] - 0.08, MIDDLE[1] + 0.08);
    floor(m, [d, d, WIDE - d, a0], low, Mat::Cream);
    floor(m, [-0.7, a0, NARROW - d, a1], low, Mat::Cream);
    floor(m, [d, a1, NARROW - d, DEEP - d], low, Mat::Cream);
    for y in FLOORS {
        floor(m, [HALL[0] + d, HALL[1] + d, HALL[2], d], y, Mat::Cream);
    }
    floor(m, [TOWER[0], TOWER[1] + d, WIDE - d, d], low, Mat::Cream);
    // The upper floor, round the wells of the three stairs.
    let edge = r + 0.75;
    floor(m, [d, d, edge, a0], high, Mat::Pine);
    floor(m, [edge, d, WIDE - d, m0], high, Mat::Pine);
    floor(m, [edge, m1, WIDE - d, NORTH - d], high, Mat::Pine);
    floor(m, [f - 0.05, a0, NARROW - d, a1], high, Mat::Pine);
    floor(m, [4.595, FLIGHTS[0], f - 0.05, FLIGHTS[1]], high, Mat::Pine);
    floor(m, [d, a1, NARROW - d, DEEP - d], high, Mat::Pine);
    // The roofs.
    for r in roofs() {
        m.floor(
            area(&SITE, [r.0[0] + d, r.0[1] + d, r.0[2] - d, r.0[3] - d]),
            r.1,
            0.3,
            Mat::Cream,
            Mat::Trim,
        );
    }
    let run = |m: &mut Model, a: [f32; 2], b: [f32; 2], wide: f32, y: [f32; 2]| {
        outdoors::steps_open(m, SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), wide, y, Mat::Concrete)
    };
    let turn = (low + high) / 2.0;
    run(m, [13.7, -3.4], [17.62, -3.4], 1.9, [low, turn]);
    run(m, [17.62, -1.3], [13.405, -1.3], 1.95, [turn, high]);
    floor(m, [17.6, TOWER[1] + d, WIDE - d, d - 0.2], turn, Mat::Concrete);
    run(m, [r + 0.9, 38.3], [17.02, 38.3], 1.75, [low, turn]);
    run(m, [17.02, 40.22], [edge + 0.005, 40.22], 1.8, [turn, high]);
    floor(m, [17.0, m0, WIDE - d, m1], turn, Mat::Concrete);
    let ([p, q], [a, b]) = (FLIGHTS, BAY);
    floor(m, [-0.7, a0, 2.92, a1], LANDING, Mat::Concrete);
    for [v0, v1] in [[a, p], [q, b]] {
        run(
            m,
            [f - 0.1, (v0 + v1) / 2.0],
            [2.9, (v0 + v1) / 2.0],
            v1 - v0 - 0.2,
            [low, LANDING],
        );
    }
    run(
        m,
        [2.9, (p + q) / 2.0],
        [4.6, (p + q) / 2.0],
        q - p - 0.14,
        [LANDING, high],
    );
    // The bridge goes down to the library.
    let [u0, v0, u1, v1] = BRIDGE;
    m.ramp(
        SITE.at(u0 - 0.3, (v0 + v1) / 2.0),
        SITE.at(u1 + 0.12, (v0 + v1) / 2.0),
        v1 - v0 - 0.2,
        LIBRARY,
        high,
        0.22,
        Mat::Cream,
        Mat::Cream,
    );
    let [u0, v0, u1, v1] = BOOKS;
    floor(m, [u0 + d, v0 + d, u1 - 0.28, v1 - d], LIBRARY, Mat::PaintGrey);
    // Outside: steps and the stoop at the south, before the doors of the library, and the roof over the way to the car park.
    outdoors::steps(
        m,
        SITE.at(9.3, -7.6),
        SITE.at(9.3, -6.9),
        3.4,
        [map::ground(SITE.at(9.3, -7.6)), low - 0.02],
        Mat::Concrete,
    );
    floor(m, [7.0, -6.92, 11.6, -5.5], low - 0.02, Mat::Concrete);
    for (v, out) in [(v1, 1.0), (v0, -1.0)] {
        let [a, b] = [v - out * 0.06, v + out * 1.8];
        floor(m, [-29.6, a.min(b), -26.4, a.max(b)], LIBRARY - 0.02, Mat::Concrete);
        let ground = map::ground(SITE.at(-28.0, v + out * 3.0));
        outdoors::steps(
            m,
            SITE.at(-28.0, v + out * 3.0),
            SITE.at(-28.0, v + out * 1.78),
            2.9,
            [ground, LIBRARY - 0.02],
            Mat::Concrete,
        );
    }
    m.show(Mat::Charcoal, area(&SITE, CANOPY), 50.5, 50.68);
    for ([a, b], y, east) in flats() {
        m.light(
            SITE.at(if east { 15.8 } else { 3.6 }, (a + b) / 2.0),
            y + 2.6,
            26_000.0,
            7.5,
        );
    }
    for y in FLOORS {
        for i in 0..9 {
            m.light(SITE.at(9.5, 4.0 + 11.4 * i as f32), y + 2.7, 18_000.0, 7.5);
        }
        m.light(SITE.at(9.3, -2.8), y + 2.7, 18_000.0, 6.0);
    }
    for [u, v] in [[17.0, 39.2], [17.0, -2.3], [1.2, 81.8]] {
        m.light(SITE.at(u, v), 53.6, 16_000.0, 7.0);
    }
    for [u, v] in [
        [-7.0, 38.7],
        [-19.6, 38.7],
        [-28.0, 32.5],
        [-28.0, 44.5],
        [-36.0, 33.0],
        [-36.0, 40.0],
        [-36.0, 45.5],
        [-20.0, 44.5],
        [-18.4, 32.8],
        [-25.0, 32.8],
    ] {
        m.light(SITE.at(u, v), LIBRARY + 2.8, 20_000.0, 8.0);
    }
    for run in runs() {
        run.build(m);
    }
}

/// The dark roof over the way to the car park.
pub const CANOPY: [f32; 4] = [20.4, 74.1, 27.2, 77.5];

fn roofs() -> [([f32; 4], f32); 7] {
    [
        ([0.0, 0.0, WIDE, NORTH], TOP),
        ([0.0, NORTH, NARROW, DEEP], TOP),
        ([-0.8, BAY[0], 0.0, BAY[1]], TOP),
        ([HALL[0], HALL[1], HALL[2], 0.0], TOP),
        (TOWER, 54.9),
        (BRIDGE, 53.9),
        (BOOKS, BOOKS_TOP),
    ]
}

pub fn parts() -> Vec<([f32; 4], f32)> {
    roofs().to_vec()
}

pub fn draw(s: &mut Scene) {
    for run in runs() {
        run.draw(s);
    }
    // The edges of the flat roofs stand out over the walls.
    for (k, (r, high)) in roofs().into_iter().enumerate() {
        let [a, b, c, d] = r;
        let out = if k == 4 { 0.06 } else { 0.42 };
        let around = [
            (SITE.facing(b), [a, c]),
            (SITE.right(c), [b, d]),
            (SITE.behind(d), [-c, -a]),
            (SITE.left(a), [-d, -b]),
        ];
        let sides: &[usize] = match k {
            0 => &[1, 3],
            1 => &[1, 2, 3],
            2 => &[3],
            3 => &[0, 3],
            4 => &[0, 1],
            5 => &[0, 2],
            _ => &[0, 1, 2, 3],
        };
        for &i in sides {
            let (f, [p, q]) = around[i];
            slab(
                s,
                C(0xa9a79d),
                f,
                [p, q],
                [high - 0.02 + 0.004 * k as f32, high + 0.17 + 0.006 * k as f32],
                [-0.12, out - 0.004 * k as f32],
            );
        }
    }
    // The stone sills that run along the wing, and the box round the window over the south door.
    for (level, y) in FLOORS.into_iter().enumerate() {
        for (f, rooms, turn) in [
            (SITE.left(0.0), WEST[level], -1.0),
            (SITE.right(WIDE), EAST[level], 1.0),
        ] {
            for r in rooms {
                let e = [r[0] * turn, r[1] * turn];
                slab(
                    s,
                    WORN,
                    f,
                    [e[0].min(e[1]) + 0.25, e[0].max(e[1]) - 0.25],
                    [y + 0.8, y + 0.89],
                    [-0.02, 0.06],
                );
            }
        }
    }
    let f = SITE.facing(HALL[1]);
    for (u, y) in [
        ([5.9, 6.2], [51.2, 53.95]),
        ([12.4, 12.7], [51.2, 53.95]),
        ([5.9, 12.7], [51.2, 51.5]),
        ([5.9, 12.7], [53.75, 53.95]),
    ] {
        slab(s, C(0xc9c5b6), f, u, y, [-0.02, 0.5]);
    }
    let f = SITE.left(-0.8);
    slab(s, PALE, f, [-85.6, -78.1], [49.75, 50.98], [-0.02, 0.06]);
    slab(s, WORN, f, [-85.9, -77.8], [49.55, 49.75], [-0.02, 0.7]);
    // The clock on the tower has only its hands.
    let f = SITE.right(WIDE);
    bar(s, BLACK, f, [-2.4, 54.4], [-2.4, 54.95], 0.06, [0.0, 0.05]);
    bar(s, BLACK, f, [-2.4, 54.4], [-2.05, 54.25], 0.07, [0.0, 0.05]);
    // The grey frames round the doors of the library.
    let [a, b] = PORTICO;
    for (f, turn) in [(SITE.behind(BOOKS[3]), -1.0f32), (SITE.facing(BOOKS[1]), 1.0)] {
        let side = |p: f32, q: f32| [(p * turn).min(q * turn), (p * turn).max(q * turn)];
        for x in [side(a, a + 0.35), side(b - 0.35, b)] {
            slab(s, C(0xb5b3bb), f, x, [48.4, 53.8], [-0.1, 0.55]);
        }
        slab(s, C(0xb5b3bb), f, side(a, b), [53.45, 53.8], [-0.1, 0.56]);
        for x in [side(a + 0.35, -29.1), side(-26.9, b - 0.35)] {
            slab(s, C(0x9c9aa4), f, x, [48.4, 53.45], [-0.02, 0.03]);
        }
        slab(
            s,
            C(0x9c9aa4),
            f,
            side(-29.1, -26.9),
            [LIBRARY + 2.25, 53.45],
            [-0.02, 0.03],
        );
    }
    // The solid foot of the bridge, on the bank.
    let [u0, v0, _, v1] = BRIDGE;
    cube_on(s, &SITE, PALE, [u0, v0 + 0.03, -5.0, v1 - 0.03], [45.8, LIBRARY - 0.42]);
    // The chimney, and the machines that cool the apartments, on their pads.
    cube_on(s, &SITE, BRICK, [6.6, 28.9, 8.0, 30.3], [TOP - 0.1, 56.7]);
    for [u, v] in COOLERS {
        let y = map::ground(SITE.at(u, v));
        cube_on(
            s,
            &SITE,
            C(0x8f928c),
            [u - 0.4, v - 0.4, u + 0.4, v + 0.4],
            [y - 0.1, y + 0.8],
        );
        let c = SITE.at(u, v);
        drum(s, BLACK, c.to_array(), (y + 0.8, 0.32), (y + 0.82, 0.32), 14, 0.0);
    }
    for [u, v] in [[20.7, 74.4], [26.8, 74.4], [26.8, 77.2]] {
        let y = map::ground(SITE.at(u, v));
        cube_on(
            s,
            &SITE,
            WHITE,
            [u - 0.07, v - 0.07, u + 0.07, v + 0.07],
            [y - 0.1, 50.5],
        );
    }
    for r in cheeks() {
        cube_on(s, &SITE, BLOCK, r, [FLOORS[0], LANDING - 0.21]);
    }
    for [a, b] in rails() {
        rail(s, a, b);
    }
    books(s);
}

/// Where the machines that cool the apartments stand.
pub const COOLERS: [[f32; 2]; 10] = [
    [21.4, 24.6],
    [21.4, 25.7],
    [21.4, 27.4],
    [21.4, 28.5],
    [21.4, 55.4],
    [21.4, 56.5],
    [21.4, 68.0],
    [21.4, 69.1],
    [-1.2, 29.6],
    [-1.2, 30.7],
];

/// The shelves along the walls of the library, and its long tables.
pub fn shelves() -> Vec<([f32; 4], [f32; 2], Ink)> {
    let [u0, v0, _, v1] = BOOKS;
    let y = LIBRARY;
    vec![
        ([u0 + 0.36, v0 + 0.5, u0 + 0.72, v1 - 0.5], [y, y + 1.5], M(Mat::Pine)),
        ([-40.0, 37.6, -36.2, 38.5], [y + 0.7, y + 0.75], C(0xb9a88c)),
        ([-40.0, 42.0, -36.2, 42.9], [y + 0.7, y + 0.75], C(0xb9a88c)),
        ([-24.6, 42.0, -22.8, 42.8], [y + 0.7, y + 0.75], M(Mat::Pine)),
        ([-18.8, 32.0, -17.0, 32.8], [y + 0.7, y + 0.75], M(Mat::Pine)),
    ]
}

fn books(s: &mut Scene) {
    let colours = [
        C(0x7a3b32),
        C(0x35506e),
        C(0x6d7a4a),
        C(0xb08d4f),
        C(0x4a4a58),
        C(0x8a5f7a),
    ];
    for (k, (r, y, ink)) in shelves().into_iter().enumerate() {
        cube_on(s, &SITE, ink, r, y);
        if k == 0 {
            let mut dice = runs::Dice(77);
            for row in 0..4 {
                let mut v = r[1] + 0.1;
                while v < r[3] - 0.3 {
                    let wide = 0.2 + 0.3 * dice.roll();
                    let foot = y[0] + 0.06 + 0.36 * row as f32;
                    slab(
                        s,
                        colours[(dice.roll() * 6.0) as usize % 6],
                        SITE.right(r[2]),
                        [v, v + wide - 0.03],
                        [foot, foot + 0.2 + 0.08 * dice.roll()],
                        [-0.01, 0.02],
                    );
                    v += wide;
                }
            }
            continue;
        }
        for u in [r[0] + 0.1, r[2] - 0.1] {
            for v in [r[1] + 0.1, r[3] - 0.1] {
                cube_on(
                    s,
                    &SITE,
                    BLACK,
                    [u - 0.03, v - 0.03, u + 0.03, v + 0.03],
                    [LIBRARY, y[0]],
                );
            }
        }
    }
}

fn rail(s: &mut Scene, a: [f32; 3], b: [f32; 3]) {
    let (p, q) = (SITE.p3(a[0], a[1], a[2]), SITE.p3(b[0], b[1], b[2]));
    beam(s, WOOD, p + Vec3::Y * 0.92, q + Vec3::Y * 0.92, [0.055, 0.05]);
    let count = (p.distance(q) / 0.18).ceil() as usize;
    for i in 0..=count {
        let at = p.lerp(q, i as f32 / count as f32);
        cube(
            s,
            BLACK,
            [at.x - 0.01, at.x + 0.01],
            [at.y, at.y + 0.9],
            [at.z - 0.01, at.z + 0.01],
        );
    }
}
