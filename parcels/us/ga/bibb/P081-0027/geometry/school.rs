//! The school of 1930: its walls, floors, stairs and roofs. Both halves are alike, and all three floors have nearly the same
//! rooms, so a half of a floor is given once. Places are `[u, v]`.

use super::*;

pub static SITE: LazyLock<Site> = LazyLock::new(|| Site::new(-1976.0, 2023.25, 324.5));

/// How long the front is. A place in the east half is as far from its end as one in the west half from 0.
pub const LONG: f32 = 69.3;
pub const DEEP: f32 = 19.5;
/// The tower, and the wing behind with the lunchroom and the old auditorium.
pub const TOWER: [f32; 4] = [28.5, -5.7, 40.8, 6.6];
pub const HALL: [f32; 4] = [26.5, DEEP, 42.8, 48.2];

/// The floors, and the roofs.
pub const FLOORS: [f32; 3] = [46.75, 50.4, 54.9];
pub const THIRD: f32 = 59.9;
pub const ROOF: f32 = 59.8;
pub const PARAPET: f32 = 60.8;
pub const TOWER_ROOF: f32 = 64.0;
pub const CROWN: f32 = 65.9;
const FOOT: f32 = 45.4;
/// The way in at each end, between two floors, and the landing over it.
pub const ENTRY: f32 = 48.15;
pub const LANDING: f32 = 52.65;

/// The corridor is between these, and the wells of the stairs at the ends go in to `WELL` from the outer wall.
pub const HALLWAY: [f32; 2] = [7.45, 11.9];
const WELL: f32 = 6.9;
const LOBBY: [f32; 4] = [29.2, 7.45, 40.1, 13.2];
/// The vaulted way from the steps to the front doors.
const PORCH: [f32; 2] = [31.9, 37.4];

const OUTER: f32 = 0.45;
const INNER: f32 = 0.18;

const OUT: Side = Side {
    wall: BRICK,
    trim: STEEL,
    kind: Kind::Plain,
    floor: None,
};
const LOW: Side = Side { wall: PALE, ..OUT };
/// Walls of the corridors, with their old rail, and of the apartments.
const PASSAGE: [Ink; 3] = [C(0xd8d3c4), C(0xe2ddcf), C(0xd9dcd4)];
const FLATS: [Ink; 3] = [C(0xd6cdb8), C(0xdad6ca), C(0xcfd4cf)];

fn within(ink: Ink, level: usize) -> Side {
    Side {
        wall: ink,
        trim: WHITE,
        kind: Kind::Plain,
        floor: Some(FLOORS[level]),
    }
}

const IDS: [[&str; 8]; 6] = [
    [
        "miller_lw_0",
        "miller_lw_1",
        "miller_lw_2",
        "miller_lw_3",
        "miller_lw_4",
        "miller_lw_5",
        "miller_lw_6",
        "miller_lw_7",
    ],
    [
        "miller_le_0",
        "miller_le_1",
        "miller_le_2",
        "miller_le_3",
        "miller_le_4",
        "miller_le_5",
        "miller_le_6",
        "miller_le_7",
    ],
    [
        "miller_gw_0",
        "miller_gw_1",
        "miller_gw_2",
        "miller_gw_3",
        "miller_gw_4",
        "miller_gw_5",
        "miller_gw_6",
        "miller_gw_7",
    ],
    [
        "miller_ge_0",
        "miller_ge_1",
        "miller_ge_2",
        "miller_ge_3",
        "miller_ge_4",
        "miller_ge_5",
        "miller_ge_6",
        "miller_ge_7",
    ],
    [
        "miller_uw_0",
        "miller_uw_1",
        "miller_uw_2",
        "miller_uw_3",
        "miller_uw_4",
        "miller_uw_5",
        "miller_uw_6",
        "miller_uw_7",
    ],
    [
        "miller_ue_0",
        "miller_ue_1",
        "miller_ue_2",
        "miller_ue_3",
        "miller_ue_4",
        "miller_ue_5",
        "miller_ue_6",
        "miller_ue_7",
    ],
];

/// The bays between the piers of the front, in the west half.
pub const BAYS: [[f32; 2]; 3] = [[2.3, 9.2], [11.3, 18.7], [20.7, 28.0]];
/// How wide the single and the threefold windows are, and how far apart their middles.
const SINGLE: f32 = 1.05;
const THREE: f32 = 3.5;
const APART: f32 = 2.75;

/// Foot and head of the windows over the floor, for each floor.
pub const LIGHT: [[f32; 2]; 3] = [[0.75, 2.75], [0.85, 3.55], [0.8, 3.5]];

fn bay_windows([a, b]: [f32; 2], level: usize) -> [([f32; 2], [f32; 2], Fill); 3] {
    let c = (a + b) / 2.0;
    [(c - APART, SINGLE, 2), (c, THREE, 6), (c + APART, SINGLE, 2)]
        .map(|(u, wide, panes)| ([u - wide / 2.0, u + wide / 2.0], LIGHT[level], Fill::Glass(panes)))
}

/// The windows in the back of the west half: the third bay is taken up by the smaller stair.
pub const REAR: [[f32; 2]; 2] = [[2.3, 9.2], [11.0, 18.4]];

fn turned(holes: &[([f32; 2], [f32; 2], Fill)]) -> Vec<([f32; 2], [f32; 2], Fill)> {
    holes
        .iter()
        .map(|&([a, b], y, f)| ([LONG - b, LONG - a], y, f))
        .collect()
}

/// The top of the wall round a floor.
fn head(level: usize) -> f32 {
    [FLOORS[1] - 0.02, FLOORS[2] - 0.02, PARAPET][level]
}

pub fn outer() -> Vec<Run> {
    let mut all = Vec::new();
    for level in 0..3 {
        let out = if level == 0 { LOW } else { OUT };
        let foot = if level == 0 { FOOT } else { FLOORS[level] - 0.02 };
        let (room, y) = ([out, within(FLATS[level], level)], [foot, head(level), FLOORS[level]]);
        let front: Vec<_> = BAYS.iter().flat_map(|&b| bay_windows(b, level)).collect();
        let mut rear: Vec<_> = REAR.iter().flat_map(|&b| bay_windows(b, level)).collect();
        rear.push(([21.9, 22.9], LIGHT[level], Fill::Glass(2)));
        let t = |line, sides, holes: &[_]| wall(&SITE, line, sides, OUTER, y, holes);
        let [u0, v0, u1, _] = TOWER;
        let upper = [y[0], if level == 2 { THIRD - 0.02 } else { y[1] }, y[2]];
        let side = [([-3.4, -1.8], LIGHT[level], Fill::Glass(3))];
        all.extend([
            t([[0.0, 0.0], [u0, 0.0]], room, &front),
            t([[u1, 0.0], [LONG, 0.0]], room, &turned(&front)),
            wall(&SITE, [[u0, 0.0], [u0, v0]], room, OUTER, upper, &side),
            wall(&SITE, [[u1, v0], [u1, 0.0]], room, OUTER, upper, &side),
            t([[LONG, DEEP], [HALL[2], DEEP]], room, &turned(&rear)),
            t([[HALL[0], DEEP], [0.0, DEEP]], room, &rear),
        ]);
        // The front of the tower: closed below, the great arch over that, and windows between stone bars above.
        let holes: &[_] = match level {
            0 => &[],
            1 => &[(PORCH, [0.0, 3.35], Fill::Open)],
            _ => &[
                ([31.75, 32.95], [0.9, 3.4], Fill::Glass(2)),
                ([33.35, 35.95], [0.9, 3.4], Fill::Glass(4)),
                ([36.35, 37.55], [0.9, 3.4], Fill::Glass(2)),
            ],
        };
        all.push(wall(&SITE, [[u0, v0], [u1, v0]], room, OUTER, upper, holes));
        // The ends, with a door from the terrace half way up between the two lower floors.
        for (u, line) in [(0.0, [[0.0, DEEP], [0.0, 0.0]]), (LONG, [[LONG, 0.0], [LONG, DEEP]])] {
            let id = if u == 0.0 {
                ["miller_west_a", "miller_west_b"]
            } else {
                ["miller_east_a", "miller_east_b"]
            };
            let stair = [out, within(PASSAGE[level], level)];
            let middle = [HALLWAY[0] + 0.02, HALLWAY[1] - 0.02];
            let [p, q] = if u == 0.0 { [middle[1], middle[0]] } else { middle };
            let ends = [[line[0], [u, p]], [[u, q], line[1]]];
            let small: Vec<_> = if level == 0 {
                [2.6, 4.6, 14.3, 16.3]
                    .iter()
                    .map(|&v| ([v - 0.55, v + 0.55], [1.55, 3.0], Fill::Glass(2)))
                    .collect()
            } else {
                Vec::new()
            };
            for end in ends {
                let low = end[0][1].min(end[1][1]);
                let high = end[0][1].max(end[1][1]);
                let holes: Vec<_> = small
                    .iter()
                    .copied()
                    .filter(|h| h.0[0] > low && h.0[1] < high)
                    .collect();
                all.push(t(end, room, &holes));
            }
            let door = (
                [8.8, 10.55],
                [ENTRY - FLOORS[0], ENTRY - FLOORS[0] + 2.3],
                Fill::Pair(
                    Leaf {
                        id: id[0],
                        label: "Door",
                        mat: Mat::Maroon,
                        panes: 2,
                        ..LEAF
                    },
                    id[1],
                ),
            );
            let tall = ([8.7, 10.65], [5.1, 9.0], Fill::Glass(6));
            match level {
                0 => all.push(wall(
                    &SITE,
                    [[u, p], [u, q]],
                    stair,
                    OUTER,
                    [FOOT, 51.6, FLOORS[0]],
                    &[door],
                )),
                1 => all.push(wall(
                    &SITE,
                    [[u, p], [u, q]],
                    stair,
                    OUTER,
                    [51.6, PARAPET, FLOORS[1]],
                    &[([tall.0[0], tall.0[1]], [3.05, 7.4], tall.2)],
                )),
                _ => {}
            }
        }
    }
    // The room at the top of the tower.
    let [u0, v0, u1, v1] = TOWER;
    let top = [
        OUT,
        Side {
            wall: C(0xc9d6cf),
            trim: WHITE,
            kind: Kind::Plain,
            floor: Some(THIRD),
        },
    ];
    let y = [THIRD - 0.02, CROWN, THIRD];
    let side = [
        ([-3.4, -1.8], [0.8, 3.2], Fill::Glass(3)),
        ([2.2, 3.8], [1.2, 3.2], Fill::Glass(3)),
    ];
    all.extend([
        wall(
            &SITE,
            [[u0, v0], [u1, v0]],
            top,
            OUTER,
            y,
            &[
                ([31.75, 32.95], [0.75, 3.1], Fill::Glass(2)),
                ([33.35, 35.95], [0.75, 3.1], Fill::Glass(4)),
                ([36.35, 37.55], [0.75, 3.1], Fill::Glass(2)),
            ],
        ),
        wall(&SITE, [[u1, v0], [u1, v1]], top, OUTER, y, &side),
        wall(&SITE, [[u1, v1], [u0, v1]], top, OUTER, y, &[]),
        wall(&SITE, [[u0, v1], [u0, v0]], top, OUTER, y, &side),
    ]);
    // The wing behind: the lunchroom, and the auditorium over it with tall round-headed windows.
    let [a, b, c, d] = HALL;
    let low = [LOW, within(FLATS[0], 0)];
    let hall = [OUT, within(C(0xe4e1d6), 1)];
    let squares: Vec<_> = PANELS
        .iter()
        .map(|&v| ([v - 0.95, v + 0.95], [1.0, 2.8], Fill::Glass(4)))
        .collect();
    let tall: Vec<_> = PANELS
        .iter()
        .map(|&v| ([v - 0.95, v + 0.95], [1.25, 4.3], Fill::Glass(4)))
        .collect();
    let (y0, y1) = (
        [FOOT, FLOORS[1] - 0.02, FLOORS[0]],
        [FLOORS[1] - 0.02, PARAPET, FLOORS[1]],
    );
    let back = |ids: [&'static str; 2]| {
        (
            [33.7, 35.6],
            [0.0, 2.2],
            Fill::Pair(
                Leaf {
                    id: ids[0],
                    label: "Back door",
                    mat: Mat::Maroon,
                    panes: 0,
                    ..LEAF
                },
                ids[1],
            ),
        )
    };
    let windows = [29.4, 34.65, 39.9].map(|u| ([u - 0.95, u + 0.95], [1.6, 4.65], Fill::Glass(4)));
    all.extend([
        wall(&SITE, [[c, b], [c, d]], low, OUTER, y0, &squares),
        wall(
            &SITE,
            [[c, d], [a, d]],
            low,
            OUTER,
            y0,
            &[back(["miller_back_a", "miller_back_b"])],
        ),
        wall(&SITE, [[a, d], [a, b]], low, OUTER, y0, &squares),
        wall(
            &SITE,
            [[c, b], [c, d]],
            hall,
            OUTER,
            y1,
            &tall[..4]
                .iter()
                .copied()
                .chain([(
                    [45.75, 46.75],
                    [0.0, 2.15],
                    Fill::Door(Leaf {
                        id: "miller_way_out",
                        label: "Way out",
                        mat: Mat::Maroon,
                        back: false,
                        ..LEAF
                    }),
                )])
                .collect::<Vec<_>>(),
        ),
        wall(&SITE, [[c, d], [a, d]], hall, OUTER, y1, &windows),
        wall(&SITE, [[a, d], [a, b]], hall, OUTER, y1, &tall),
    ]);
    all
}

/// The middles of the windows along the wing behind.
pub const PANELS: [f32; 5] = [22.0, 27.0, 32.1, 37.2, 42.3];

/// The walls inside, of one half of one floor.
fn half(level: usize, east: bool) -> Vec<Run> {
    let ids = IDS[level * 2 + usize::from(east)];
    let (hall, flat) = (within(PASSAGE[level], level), within(FLATS[level], level));
    let y = [
        FLOORS[level] - 0.1,
        [FLOORS[1], FLOORS[2], ROOF][level] - 0.25,
        FLOORS[level],
    ];
    let put = |[a, b]: [[f32; 2]; 2], sides: [Side; 2], holes: &[([f32; 2], [f32; 2], Fill)]| {
        if !east {
            return wall(&SITE, [a, b], sides, INNER, y, holes);
        }
        let over = |[u, v]: [f32; 2]| [LONG - u, v];
        let along = a[1] == b[1];
        let holes: Vec<_> = holes
            .iter()
            .map(|&(h, y, f)| {
                (
                    if along { h.map(|u| LONG - u) } else { h },
                    y,
                    if let Fill::Door(l) = f {
                        Fill::Door(Leaf { left: !l.left, ..l })
                    } else {
                        f
                    },
                )
            })
            .collect();
        wall(&SITE, [over(b), over(a)], sides, INNER, y, &holes)
    };
    let door = |i: usize, open: bool| {
        Fill::Door(Leaf {
            id: ids[i],
            label: "Apartment",
            open,
            ..LEAF
        })
    };
    let shut = |i: usize, label: &'static str| {
        Fill::Door(Leaf {
            id: ids[i],
            label,
            ..LEAF
        })
    };
    const WAY: [f32; 2] = [0.0, 2.15];
    let [f, r] = HALLWAY;
    vec![
        // The front rooms, along the corridor and the stair.
        put(
            [[29.2, f], [9.55, f]],
            [hall, flat],
            &[
                ([28.4, 27.4], WAY, door(0, true)),
                ([18.9, 17.9], WAY, door(1, level == 1)),
            ],
        ),
        put(
            [[9.37, f], [0.3, f]],
            [hall, flat],
            &[([8.9, 7.9], WAY, door(2, false))],
        ),
        put([[9.55, 7.27], [9.55, 0.4]], [flat, flat], &[]),
        put([[19.7, 7.27], [19.7, 0.4]], [flat, flat], &[]),
        // The back rooms, a bathroom and the smaller stair, which is kept locked.
        put(
            [[0.3, r], [9.37, r]],
            [hall, flat],
            &[([7.9, 8.9], WAY, door(3, false))],
        ),
        put(
            [[9.55, r], [26.5, r]],
            [hall, flat],
            &[
                ([19.2, 20.2], WAY, door(4, true)),
                ([21.9, 22.8], WAY, shut(5, "Laundry")),
                ([24.3, 25.3], WAY, shut(6, "Stair")),
            ],
        ),
        put([[9.55, 19.1], [9.55, 12.08]], [flat, flat], &[]),
        put([[21.4, 19.1], [21.4, 12.08]], [flat, flat], &[]),
        put([[23.4, 19.1], [23.4, 12.08]], [flat, flat], &[]),
        // The doors between the corridor and the stair, which stand open.
        put(
            [[9.55, r], [9.55, f]],
            [hall, hall],
            &[([10.6, 8.7], [0.0, 2.3], Fill::Open)],
        ),
    ]
}

/// The walls in the middle of each floor.
fn middle() -> Vec<Run> {
    let mut all = Vec::new();
    let top = |level: usize| {
        [
            FLOORS[level] - 0.1,
            [FLOORS[1], FLOORS[2], ROOF][level] - 0.25,
            FLOORS[level],
        ]
    };
    let w = |line, sides, level: usize, holes: &[_]| wall(&SITE, line, sides, INNER, top(level), holes);
    let [l0, f, l1, r] = LOBBY;
    for (level, wide) in [(0, 2.4), (1, 3.1)] {
        let hall = within(PASSAGE[level], level);
        // The openings from the corridors to the middle, and the wall towards the wing behind.
        let hole = [([11.5, 7.85], [0.0, wide], Fill::Open)];
        all.push(w([[l0, r], [l0, f]], [hall, hall], level, &hole));
        all.push(w([[l1, f], [l1, r]], [hall, hall], level, &hole));
        let doors = if level == 0 {
            Fill::Pair(
                Leaf {
                    id: "miller_lunch_a",
                    label: "Community room",
                    panes: 2,
                    open: true,
                    back: true,
                    ..LEAF
                },
                "miller_lunch_b",
            )
        } else {
            Fill::Open
        };
        all.push(w(
            [[26.95, r], [42.35, r]],
            [hall, within(FLATS[level], level)],
            level,
            &[([33.6, 35.7], [0.0, 2.3 + 0.3 * level as f32], doors)],
        ));
        for (a, b) in [(26.5, l0 - INNER), (l1 + INNER, 42.8)] {
            let line = if a < 30.0 {
                [[a + 0.2, r - INNER], [a + 0.2, 12.08]]
            } else {
                [[b - 0.2, 12.08], [b - 0.2, r - INNER]]
            };
            all.push(w(line, [hall, hall], level, &[]));
        }
    }
    // Beside the tower, below and above.
    for level in [0, 2] {
        let (hall, flat) = (within(PASSAGE[level], level), within(FLATS[level], level));
        let u = TOWER[0] + 0.27;
        all.push(w([[u, f - INNER], [u, 0.2]], [flat, hall], level, &[]));
        all.push(w([[LONG - u, 0.2], [LONG - u, f - INNER]], [flat, hall], level, &[]));
    }
    // On the first floor: the way in between two small rooms, with the row of doors at its end.
    let hall = within(PASSAGE[1], 1);
    let brick = Side {
        wall: BRICK,
        trim: WOOD,
        kind: Kind::Plain,
        floor: Some(FLOORS[1]),
    };
    let [p0, p1] = PORCH;
    let leaf = |id, label| Leaf {
        id,
        label,
        mat: Mat::Bark,
        panes: 3,
        ..LEAF
    };
    all.extend([
        w([[p0, 5.7], [p0, -5.25]], [hall, brick], 1, &[]),
        w([[p1, -5.25], [p1, 5.7]], [hall, brick], 1, &[]),
        w(
            [[l1, 5.7], [l0, 5.7]],
            [Side { trim: WOOD, ..hall }, brick],
            1,
            &[
                (
                    [36.9, 35.0],
                    [0.0, 2.3],
                    Fill::Pair(leaf("miller_front_a", "Front door"), "miller_front_b"),
                ),
                (
                    [34.3, 32.4],
                    [0.0, 2.3],
                    Fill::Pair(leaf("miller_front_c", "Front door"), "miller_front_d"),
                ),
            ],
        ),
        w([[l0, f], [l0, 0.2]], [within(FLATS[1], 1), hall], 1, &[]),
        w([[l1, 0.2], [l1, f]], [within(FLATS[1], 1), hall], 1, &[]),
    ]);
    // On the second floor: a landing, and two rooms in the tower with a stair in each to the room over them.
    let (hall, flat) = (within(PASSAGE[2], 2), within(FLATS[2], 2));
    all.extend([
        w([[l0, r], [40.1, r]], [hall, hall], 2, &[]),
        w([[26.7, 13.02], [26.7, 12.08]], [hall, hall], 2, &[]),
        w([[42.6, 12.08], [42.6, 13.02]], [hall, hall], 2, &[]),
        w(
            [[40.55, 6.6], [28.75, 6.6]],
            [hall, flat],
            2,
            &[
                (
                    [33.9, 32.9],
                    [0.0, 2.15],
                    Fill::Door(Leaf {
                        id: "miller_tower_w",
                        label: "Tower room",
                        open: true,
                        ..LEAF
                    }),
                ),
                (
                    [36.4, 35.4],
                    [0.0, 2.15],
                    Fill::Door(Leaf {
                        id: "miller_tower_e",
                        label: "Tower room",
                        left: true,
                        open: true,
                        ..LEAF
                    }),
                ),
            ],
        ),
        w([[34.74, 6.42], [34.74, -5.25]], [flat, flat], 2, &[]),
    ]);
    // The wing behind: apartments on both sides of a way to the hall with the stage, which is what is left of the auditorium.
    let (hall, flat) = (within(PASSAGE[1], 1), within(FLATS[1], 1));
    let [a, _, c, d] = HALL;
    let tall = [FLOORS[1] - 0.1, CEILING, FLOORS[1]];
    let t = |line, sides, holes: &[_]| wall(&SITE, line, sides, INNER, tall, holes);
    let door = |id, left| {
        Fill::Door(Leaf {
            id,
            label: "Apartment",
            left,
            ..LEAF
        })
    };
    all.extend([
        t(
            [[33.2, 13.245], [33.2, SPLIT]],
            [hall, flat],
            &[
                ([17.9, 16.9], [0.0, 2.15], door("miller_wing_a", false)),
                ([25.9, 24.9], [0.0, 2.15], door("miller_wing_b", false)),
            ],
        ),
        t(
            [[36.1, SPLIT], [36.1, 13.245]],
            [hall, flat],
            &[
                ([16.9, 17.9], [0.0, 2.15], door("miller_wing_c", true)),
                ([24.9, 25.9], [0.0, 2.15], door("miller_wing_d", true)),
            ],
        ),
        t([[a + 0.4, 21.6], [33.02, 21.6]], [flat, flat], &[]),
        t([[36.28, 21.6], [c - 0.4, 21.6]], [flat, flat], &[]),
        t(
            [[c - 0.4, SPLIT], [a + 0.4, SPLIT]],
            [within(C(0xe4e1d6), 1), flat],
            &[(
                [35.75, 33.55],
                [0.0, 2.4],
                Fill::Pair(
                    Leaf {
                        id: "miller_hall_a",
                        label: "Hall",
                        panes: 2,
                        open: true,
                        back: false,
                        ..LEAF
                    },
                    "miller_hall_b",
                ),
            )],
        ),
        // The walls between those apartments and the locked stairs of the front.
        t([[a + 0.2, 19.54], [a + 0.2, 13.245]], [flat, flat], &[]),
        t([[c - 0.2, 13.245], [c - 0.2, 19.54]], [flat, flat], &[]),
        w([[a + 0.2, 19.54], [a + 0.2, 13.245]], [flat, flat], 0, &[]),
        w([[c - 0.2, 13.245], [c - 0.2, 19.54]], [flat, flat], 0, &[]),
        // The wall round the stage.
        t(
            [[30.3, STAGE], [a + 0.4, STAGE]],
            [within(C(0xe4e1d6), 1), hall],
            &[(
                [29.2, 28.2],
                [0.0, 2.15],
                Fill::Door(Leaf {
                    id: "miller_stage_w",
                    label: "Beside the stage",
                    mat: Mat::Bark,
                    open: true,
                    ..LEAF
                }),
            )],
        ),
        t(
            [[c - 0.4, STAGE], [39.0, STAGE]],
            [within(C(0xe4e1d6), 1), hall],
            &[(
                [41.1, 40.1],
                [0.0, 2.15],
                Fill::Door(Leaf {
                    id: "miller_stage_e",
                    label: "Beside the stage",
                    mat: Mat::Bark,
                    open: true,
                    ..LEAF
                }),
            )],
        ),
        t(
            [[30.3, d - 0.4], [30.3, STAGE + INNER]],
            [
                hall,
                Side {
                    floor: Some(BOARDS),
                    ..within(C(0xd8895f), 1)
                },
            ],
            &[],
        ),
        t(
            [[39.0, STAGE + INNER], [39.0, d - 0.4]],
            [
                hall,
                Side {
                    floor: Some(BOARDS),
                    ..within(C(0xd8895f), 1)
                },
            ],
            &[],
        ),
    ]);
    all
}

/// Where the hall with the stage begins, and the stage: its front and its floor.
pub const SPLIT: f32 = 29.6;
pub const STAGE: f32 = 41.4;
pub const BOARDS: f32 = FLOORS[1] + 0.9;
pub const CEILING: f32 = 58.6;

pub fn runs() -> Vec<Run> {
    let halves = (0..3).flat_map(|level| [false, true].into_iter().flat_map(move |east| half(level, east)));
    outer().into_iter().chain(halves).chain(middle()).collect()
}

/// Where the flights of the stairs at the ends meet: the middle one is between these.
pub const FLIGHTS: [f32; 2] = [8.95, 10.4];
const FOOT_OF_FLIGHTS: f32 = 3.5;
pub const POSTS: [[f32; 2]; 12] = [
    [31.3, 3.7],
    [38.0, 3.7],
    [31.3, -1.6],
    [38.0, -1.6],
    [31.6, 18.5],
    [37.7, 18.5],
    [31.6, 24.6],
    [37.7, 24.6],
    [31.6, 30.7],
    [37.7, 30.7],
    [31.6, 36.8],
    [37.7, 36.8],
];
/// The stair in the west room of the tower: its middle along `u`, and its foot and head along `v`.
pub const CLIMB: [f32; 3] = [29.62, 5.3, -0.9];

/// The stair outside at the back: its sides along `u`, its head and its foot along `v`.
const FIRE_STAIR: [f32; 4] = [43.1, 44.6, 47.2, 53.2];

/// The rails of that stair, each from one height to another.
fn fire_rails() -> Vec<[[f32; 3]; 2]> {
    let [u0, u1, v0, v1] = FIRE_STAIR;
    let (y, foot) = (FLOORS[1] - 0.03, map::ground(SITE.at((u0 + u1) / 2.0, v1)));
    vec![
        [[u1, y, v0 - 1.68], [u1, y, v0]],
        [[HALL[2] + 0.1, y, v0 - 1.66], [u1, y, v0 - 1.66]],
        [[u1, y, v0], [u1, foot, v1]],
        [[u0, y, v0], [u0, foot, v1]],
    ]
}

/// The blocks beside the steps of the front, and how high they are.
pub fn cheeks() -> Vec<([f32; 4], f32)> {
    let [_, v0, ..] = TOWER;
    let [p, q] = [31.4, 37.9];
    vec![
        ([28.9, v0 - 3.0, p, v0], 51.3),
        ([q, v0 - 3.0, 40.4, v0], 51.3),
        ([24.3, v0 - 3.1, 28.9, v0 - 2.8], 48.9),
        ([40.4, v0 - 3.1, 45.0, v0 - 2.8], 48.9),
    ]
}

/// The steps of the front: from the walk to a landing, and from that to the great arch.
pub const STEPS: [[f32; 2]; 2] = [[-14.6, -12.2], [-10.6, -5.9]];
pub const HALFWAY: f32 = 48.1;

pub fn build(m: &mut Model) {
    let floor =
        |m: &mut Model, r: [f32; 4], y: f32, thick: f32, mat: Mat| m.floor(area(&SITE, r), y, thick, mat, Mat::Trim);
    let [f, r] = HALLWAY;
    let [t0, v0, t1, v1] = TOWER;
    let [h0, _, h1, h3] = HALL;
    let d = 0.1;
    for (level, y) in FLOORS.into_iter().enumerate() {
        let mats = [
            [Mat::Cream, Mat::Concrete],
            [Mat::Pine, Mat::Cream],
            [Mat::Pine, Mat::Cream],
        ][level];
        let near = if level == 0 { d } else { WELL };
        floor(m, [d, d, LONG - d, f - 0.05], y, 0.28, mats[0]);
        floor(m, [near, f - 0.05, LONG - near, r + 0.05], y, 0.28, mats[1]);
        floor(m, [t0 + d, v0 + d, t1 - d, d], y, 0.28, mats[level.min(1)]);
        if level < 2 {
            floor(m, [d, r + 0.05, LONG - d, 13.1], y, 0.28, mats[0]);
            floor(m, [d, 13.1, h0, DEEP - d], y, 0.28, mats[0]);
            floor(m, [h1, 13.1, LONG - d, DEEP - d], y, 0.28, mats[0]);
            floor(m, [h0, 13.1, h1, DEEP - d], y, 0.28, mats[0]);
            floor(m, [h0 + d, DEEP - d, h1 - d, h3 - d], y, 0.28, mats[0]);
        } else {
            floor(m, [d, r + 0.05, h0, DEEP - d], y, 0.28, mats[0]);
            floor(m, [h1, r + 0.05, LONG - d, DEEP - d], y, 0.28, mats[0]);
            floor(m, [h0, r + 0.05, h1, 13.1], y, 0.28, mats[1]);
        }
    }
    // The roofs, which are the ceilings below them too.
    floor(m, [d, 6.55, LONG - d, 13.1], ROOF, 0.4, Mat::Cream);
    floor(m, [d, d, t0, 6.55], ROOF, 0.4, Mat::Cream);
    floor(m, [t1, d, LONG - d, 6.55], ROOF, 0.4, Mat::Cream);
    floor(m, [d, 13.1, h0, DEEP - d], ROOF, 0.4, Mat::Cream);
    floor(m, [h1, 13.1, LONG - d, DEEP - d], ROOF, 0.4, Mat::Cream);
    floor(m, [t0 + d, v0 + d, t1 - d, v1 - d], TOWER_ROOF, 0.35, Mat::Cream);
    floor(m, [h0 + d, 13.1, h1 - d, h3 - d], CEILING + 0.2, 0.2, Mat::Cream);
    // The room at the top of the tower, round the wells of its two stairs.
    let [u, foot, top] = CLIMB;
    let (w0, w1) = (u + 0.63, LONG - u - 0.63);
    floor(m, [w0, v0 + d, w1, v1 - d], THIRD, 0.3, Mat::Pine);
    for [a, b] in [[t0 + d, w0], [w1, t1 - d]] {
        floor(m, [a, v0 + d, b, top], THIRD, 0.3, Mat::Pine);
        floor(m, [a, foot + 0.08, b, v1 - d], THIRD, 0.3, Mat::Pine);
    }
    let run = |m: &mut Model, a: [f32; 2], b: [f32; 2], wide: f32, y: [f32; 2], mat: Mat| {
        outdoors::steps_open(m, SITE.at(a[0], a[1]), SITE.at(b[0], b[1]), wide, y, mat)
    };
    for east in [false, true] {
        let o = |u: f32| if east { LONG - u } else { u };
        // The stair at the end: from the way in down at both sides and up in the middle, then up at both sides to a landing
        // under the tall window, and in the middle again.
        let [p, q] = FLIGHTS;
        let sides = [(f + p) / 2.0, (q + r) / 2.0];
        let wide = p - f - 0.05;
        let deck = |m: &mut Model, y: f32| {
            let [a, b] = [o(d), o(FOOT_OF_FLIGHTS)];
            floor(m, [a.min(b), f, a.max(b), r], y, 0.2, Mat::Concrete)
        };
        deck(m, ENTRY);
        deck(m, LANDING);
        for v in sides {
            run(
                m,
                [o(5.8), v],
                [o(FOOT_OF_FLIGHTS - 0.02), v],
                wide,
                [FLOORS[0], ENTRY],
                Mat::Concrete,
            );
            run(
                m,
                [o(WELL), v],
                [o(FOOT_OF_FLIGHTS - 0.02), v],
                wide,
                [FLOORS[1], LANDING],
                Mat::Concrete,
            );
        }
        let v = (p + q) / 2.0;
        run(
            m,
            [o(FOOT_OF_FLIGHTS - 0.02), v],
            [o(WELL - 0.004), v],
            q - p - 0.05,
            [ENTRY, FLOORS[1]],
            Mat::Concrete,
        );
        run(
            m,
            [o(FOOT_OF_FLIGHTS - 0.02), v],
            [o(WELL - 0.004), v],
            q - p - 0.05,
            [LANDING, FLOORS[2]],
            Mat::Concrete,
        );
        run(m, [o(u), foot], [o(u), top - 0.02], 1.16, [FLOORS[2], THIRD], Mat::Pine);
        // From the terrace to the door.
        let y = TERRACE[usize::from(east)];
        outdoors::steps(
            m,
            SITE.at(o(-1.25), 9.68),
            SITE.at(o(0.12), 9.68),
            3.4,
            [y, ENTRY],
            Mat::Concrete,
        );
    }
    // The stair outside, from beside the stage to the drive behind.
    let [left, right, near, far] = FIRE_STAIR;
    let (u, foot) = ((left + right) / 2.0, map::ground(SITE.at((left + right) / 2.0, far)));
    floor(
        m,
        [HALL[2] - 0.05, near - 1.7, right + 0.05, near],
        FLOORS[1] - 0.03,
        0.2,
        Mat::Concrete,
    );
    outdoors::steps_open(
        m,
        SITE.at(u, far),
        SITE.at(u, near - 0.02),
        right - left,
        [foot, FLOORS[1] - 0.03],
        Mat::Concrete,
    );
    // The steps of the front, and up to the stage.
    let ground = map::ground(SITE.at(34.65, STEPS[0][0]));
    outdoors::steps(
        m,
        SITE.at(34.65, STEPS[0][0]),
        SITE.at(34.65, STEPS[0][1]),
        20.6,
        [ground, HALFWAY],
        Mat::Concrete,
    );
    floor(
        m,
        [24.35, STEPS[0][1] - 0.05, 44.95, v0 - 0.02],
        HALFWAY,
        0.3,
        Mat::Concrete,
    );
    outdoors::steps(
        m,
        SITE.at(34.65, STEPS[1][0]),
        SITE.at(34.65, STEPS[1][1]),
        6.46,
        [HALFWAY, FLOORS[1]],
        Mat::Concrete,
    );
    floor(
        m,
        [31.4, STEPS[1][1] - 0.02, 37.9, v0 + 0.1],
        FLOORS[1],
        0.3,
        Mat::Concrete,
    );
    outdoors::steps(
        m,
        SITE.at(34.65, STAGE - 1.7),
        SITE.at(34.65, STAGE),
        8.5,
        [FLOORS[1], BOARDS],
        Mat::Pine,
    );
    floor(m, [30.39, STAGE - 0.02, 38.91, h3 - 0.3], BOARDS, 0.5, Mat::Pine);
    for run in runs() {
        run.build(m);
    }
    m.sign(
        "A.L. Miller",
        Mat::Charcoal,
        SITE.at(34.65, v0 - 0.075),
        58.98,
        SITE.at(0.0, -1.0) - SITE.at(0.0, 0.0),
        0.034,
    );
    m.sign(
        "High School",
        Mat::Charcoal,
        SITE.at(34.65, v0 - 0.075),
        58.6,
        SITE.at(0.0, -1.0) - SITE.at(0.0, 0.0),
        0.034,
    );
}

/// How high the terrace is at the west and at the east end.
pub const TERRACE: [f32; 2] = [47.7, 47.62];

fn parts() -> [([f32; 4], f32); 3] {
    [([0.0, 0.0, LONG, DEEP], ROOF), (TOWER, TOWER_ROOF), (HALL, 59.6)]
}

pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    parts()
        .iter()
        .map(|&([u0, v0, u1, v1], _)| (area(&SITE, [u0 + 0.2, v0 + 0.2, u1 - 0.2, v1 - 0.2]), FLOORS[0]))
        .collect()
}

pub fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    parts().iter().map(|&(r, high)| (area(&SITE, r), high)).collect()
}

/// The two slopes of the roof over the wing behind: `[u, y, v]` at the eaves and the ridge.
fn slopes() -> [[Vec3; 4]; 2] {
    let [a, _, c, d] = HALL;
    let (m, near) = ((a + c) / 2.0, 13.0);
    [
        [
            SITE.p3(a + 0.4, 59.0, near),
            SITE.p3(a + 0.4, 59.0, d - 0.4),
            SITE.p3(m, 61.0, d - 0.4),
            SITE.p3(m, 61.0, near),
        ],
        [
            SITE.p3(c - 0.4, 59.0, near),
            SITE.p3(c - 0.4, 59.0, d - 0.4),
            SITE.p3(m, 61.0, d - 0.4),
            SITE.p3(m, 61.0, near),
        ],
    ]
}

pub fn draw(s: &mut Scene) {
    for run in runs() {
        run.draw(s);
    }
    for c in slopes() {
        sheet3(s, C(0xd5d3cb), &c, c[0] + Vec3::Y * 500.0);
    }
    // Their ends: over the wall behind, a low gable, and at the front the back of the roof.
    let [a, _, c, d] = HALL;
    let m = (a + c) / 2.0;
    let f = SITE.facing(13.0);
    prism(
        s,
        BRICK,
        f,
        &[
            [a + 0.4, ROOF - 0.1],
            [c - 0.4, ROOF - 0.1],
            [m + 4.6, ROOF + 0.05],
            [m, 60.99],
            [m - 4.6, ROOF + 0.05],
        ],
        [-0.1, 0.0],
    );
    let f = SITE.behind(d);
    prism(
        s,
        BRICK,
        f,
        &[
            [-m - 4.2, PARAPET - 0.02],
            [-m + 4.2, PARAPET - 0.02],
            [-m + 1.6, 61.7],
            [-m - 1.6, 61.7],
        ],
        [-0.4, 0.0],
    );
    // Posts below, and the rails of the stairs.
    for [u, v] in POSTS {
        cube_on(
            s,
            &SITE,
            WHITE,
            [u - 0.18, v - 0.18, u + 0.18, v + 0.18],
            [FLOORS[0], FLOORS[1] - 0.27],
        );
        cube_on(
            s,
            &SITE,
            PASSAGE[0],
            [u - 0.24, v - 0.24, u + 0.24, v + 0.24],
            [FLOORS[0], FLOORS[0] + 0.14],
        );
    }
    for [a, b] in fire_rails() {
        rail(s, [a[0], a[2]], [b[0], b[2]], [a[1], b[1]]);
    }
    for east in [false, true] {
        let o = |u: f32| if east { LONG - u } else { u };
        for v in FLIGHTS {
            for [(ua, ya), (ub, yb)] in [
                [(FOOT_OF_FLIGHTS, ENTRY), (WELL, FLOORS[1])],
                [(5.8, FLOORS[0]), (FOOT_OF_FLIGHTS, ENTRY)],
                [(WELL, FLOORS[1]), (FOOT_OF_FLIGHTS, LANDING)],
                [(FOOT_OF_FLIGHTS, LANDING), (WELL, FLOORS[2])],
            ] {
                rail(s, [o(ua), v], [o(ub), v], [ya, yb]);
            }
        }
        for [v0, v1] in [[HALLWAY[0] + 0.1, FLIGHTS[0]], [FLIGHTS[1], HALLWAY[1] - 0.1]] {
            rail(s, [o(WELL), v0], [o(WELL), v1], [FLOORS[2]; 2]);
        }
        let [u, foot, top] = CLIMB;
        rail(s, [o(u + 0.63), foot], [o(u + 0.63), top], [FLOORS[2], THIRD]);
        rail(s, [o(u + 0.63), foot + 0.08], [o(u + 0.63), top], [THIRD; 2]);
        rail(s, [o(28.98), foot + 0.08], [o(u + 0.63), foot + 0.08], [THIRD; 2]);
    }
}

/// A black iron rail with upright bars, from one height to another.
fn rail(s: &mut Scene, a: [f32; 2], b: [f32; 2], [ya, yb]: [f32; 2]) {
    let (p, q) = (SITE.p3(a[0], ya, a[1]), SITE.p3(b[0], yb, b[1]));
    let up = |h: f32| Vec3::Y * h;
    beam(s, WOOD, p + up(0.92), q + up(0.92), [0.055, 0.05]);
    beam(s, BLACK, p + up(0.12), q + up(0.12), [0.025, 0.025]);
    let count = (p.distance(q) / 0.16).ceil() as usize;
    for i in 0..=count {
        let at = p.lerp(q, i as f32 / count as f32);
        let half = if i == 0 || i == count { 0.028 } else { 0.009 };
        cube(
            s,
            BLACK,
            [at.x - half, at.x + half],
            [at.y, at.y + 0.9],
            [at.z - half, at.z + half],
        );
    }
}
