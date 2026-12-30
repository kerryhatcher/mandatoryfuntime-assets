//! The floor plan: every wall with its doors and windows, the stairs, the floors, the ceilings and the roofs. Places are
//! pixels of the plan: `x` to the east of the block and `y` to the south.

use super::{
    runs::{
        Fill::{self, Glass, Open, Pair, Shut},
        Hole, Kind, Leaf, Run, Side,
    },
    *,
};
use crate::city::world::parcel::ALL_GLASS;

/// Which way the front of a wall looks.
#[derive(Clone, Copy, PartialEq)]
enum To {
    North,
    South,
    West,
    East,
}
use To::*;

/// What is in an opening, from and to along the plan.
type Way = ([f32; 2], [f32; 2], Fill);

const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Buff,
    panes: 0,
    back: true,
    left: true,
    open: false,
};
const DOOR: f32 = 2.13;

fn plain(wall: Ink) -> Side {
    Side {
        wall,
        trim: DARK,
        kind: Kind::Plain,
        floor: Some(F),
    }
}

/// A door between two rooms. `low` is whether it hangs at the lower number, `out` whether it swings to the front.
fn door(ends: [f32; 2], id: &'static str, label: &'static str, low: bool, out: bool) -> Way {
    (
        ends,
        [F, F + DOOR],
        Fill::Door(Leaf {
            id,
            label,
            left: low,
            back: !out,
            ..LEAF
        }),
    )
}

/// A door of dark metal and glass to the outside.
fn way_out(ends: [f32; 2], id: &'static str, label: &'static str, low: bool) -> Way {
    (
        ends,
        [F, F + DOOR],
        Fill::Door(Leaf {
            id,
            label,
            left: low,
            back: false,
            mat: Mat::Charcoal,
            panes: 1 + ALL_GLASS,
            ..LEAF
        }),
    )
}

fn pair(ends: [f32; 2], ids: [&'static str; 2], label: &'static str, out: bool, glass: bool) -> Way {
    let leaf = if glass {
        Leaf {
            mat: Mat::Charcoal,
            panes: 1 + ALL_GLASS,
            ..LEAF
        }
    } else {
        Leaf {
            panes: 1,
            open: true,
            ..LEAF
        }
    };
    (
        ends,
        [F, F + DOOR],
        Pair(
            Leaf {
                id: ids[0],
                label,
                back: !out,
                ..leaf
            },
            ids[1],
        ),
    )
}

fn open(ends: [f32; 2]) -> Way {
    (ends, [F, F + 2.4], Open)
}

fn pane(ends: [f32; 2], low: f32, high: f32, count: usize) -> Way {
    (ends, [F + low, F + high], Glass(count))
}

/// A wall on the line `at`, which is the middle of it.
fn wall(
    to: To,
    middle: f32,
    [from, end]: [f32; 2],
    sides: [Side; 2],
    half: f32,
    [foot, high]: [f32; 2],
    ways: &[Way],
) -> Run {
    let front = half / SCALE;
    let (flat, line, back) = match to {
        North => (true, middle - front, true),
        South => (true, middle + front, false),
        West => (false, middle - front, false),
        East => (false, middle + front, true),
    };
    let place = |t: f32| if flat { at(t, line) } else { at(line, t) };
    let (a, b) = if back { (end, from) } else { (from, end) };
    let holes = ways.iter().map(|&([p, q], y, fill)| {
        let along = |t: f32| (t - a).abs() * SCALE;
        // Doors are named by the lower end of their place, and hang at the left or the right as seen from the front.
        let fill = match fill {
            Fill::Door(leaf) => Fill::Door(Leaf {
                left: leaf.left != back,
                ..leaf
            }),
            other => other,
        };
        Hole {
            at: [along(p).min(along(q)), along(p).max(along(q))],
            y,
            fill,
        }
    });
    Run {
        a: place(a),
        b: place(b),
        sides,
        thick: [half, half],
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base: None,
        holes: holes.collect(),
    }
}

/// A wall between two rooms, up to just over the ceiling.
fn inner(to: To, at: f32, ends: [f32; 2], front: Ink, back: Ink, ways: &[Way]) -> Run {
    wall(
        to,
        at,
        ends,
        [plain(front), plain(back)],
        0.07,
        [F - 0.1, CEILING + 0.05],
        ways,
    )
}

/// An outer wall. Its front is outside.
fn outer(to: To, at: f32, ends: [f32; 2], skin: Ink, back: Ink, high: f32, ways: &[Way]) -> Run {
    let out = Side {
        wall: skin,
        trim: DARK,
        kind: Kind::Plain,
        floor: None,
    };
    let base = Some((F + if matches!(skin, C(0x96503a)) { 0.05 } else { 0.944 }, BRICK));
    Run {
        base,
        ..wall(to, at, ends, [out, plain(back)], 0.15, [FOOT, high], ways)
    }
}

/// The tops of the outer walls: the two bays of the classrooms, the low part, the cafeteria and the kitchen.
const BAY: f32 = F + 8.9;
const TALL: f32 = F + 9.35;
pub const LOW: f32 = F + 4.75;
const HALL: f32 = F + 5.9;
/// The floor that is not finished yet.
const UPPER: f32 = F + 4.27;

/// A window in the lower storey of the classrooms and the one over it.
fn windows(ends: [f32; 2]) -> [Way; 2] {
    [
        (ends, [F + 0.95, F + 2.55], Glass(2)),
        (ends, [UPPER + 0.95, UPPER + 2.75], Glass(2)),
    ]
}

/// How far the second half of the wing is from the first.
const NEXT: f32 = 373.0;

pub fn runs() -> Vec<Run> {
    let mut all = Vec::new();
    // --- The wing of classrooms: two halves of four rooms each, on both sides of the corridor.
    let ids: [[[&'static str; 12]; 2]; 2] = [
        [
            [
                "ra_music",
                "ra_class_one",
                "ra_music_ante",
                "ra_class_one_ante",
                "ra_office_one",
                "ra_toilet_one",
                "ra_toilet_two",
                "Music classroom",
                "Classroom",
                "",
                "",
                "",
            ],
            [
                "ra_art",
                "ra_class_two",
                "ra_art_ante",
                "ra_class_two_ante",
                "ra_office_two",
                "ra_toilet_three",
                "ra_toilet_four",
                "Art classroom",
                "Classroom",
                "",
                "",
                "",
            ],
        ],
        [
            [
                "ra_class_three",
                "ra_class_four",
                "ra_class_three_ante",
                "ra_class_four_ante",
                "ra_office_three",
                "ra_toilet_five",
                "ra_toilet_six",
                "Classroom",
                "Classroom",
                "",
                "",
                "",
            ],
            [
                "ra_class_five",
                "ra_class_six",
                "ra_class_five_ante",
                "ra_class_six_ante",
                "ra_office_four",
                "ra_toilet_seven",
                "ra_toilet_eight",
                "Classroom",
                "Classroom",
                "",
                "",
                "",
            ],
        ],
    ];
    for (half, ids) in ids.iter().enumerate() {
        let x = |x: f32| x + NEXT * half as f32;
        let span = |a: f32, b: f32| [x(a), x(b)];
        for (side, id) in ids.iter().enumerate() {
            let north = side == 0;
            // The south rooms mirror those to the north about the middle of the corridor.
            let y = |y: f32| if north { y } else { 1126.0 + 2.0 - y };
            let ys = |a: f32, b: f32| if north { [a, b] } else { [y(b), y(a)] };
            let (out, inward) = if north { (North, South) } else { (South, North) };
            let sill = |list: &[[f32; 2]]| list.iter().flat_map(|&w| windows(w)).collect::<Vec<_>>();
            let end = if half == 0 { 660.0 } else { 657.0 };
            all.push(outer(
                out,
                y(381.5),
                span(362.0, 477.0),
                WHITE,
                PLASTER,
                BAY,
                &sill(&[span(389.0, 413.0), span(427.0, 451.0)]),
            ));
            all.push(outer(
                out,
                y(388.0),
                span(477.0, 541.0),
                GREY,
                PLASTER,
                TALL,
                &sill(&[span(500.0, 520.0)]),
            ));
            all.push(outer(
                out,
                y(381.5),
                span(541.0, end),
                WHITE,
                PLASTER,
                BAY,
                &sill(&[span(569.0, 593.0), span(607.0, 632.0)]),
            ));
            // The jogs between the bays.
            all.push(outer(East, x(477.0), ys(378.9, 390.6), WHITE, PLASTER, BAY, &[]));
            all.push(outer(West, x(541.0), ys(378.9, 390.6), WHITE, PLASTER, BAY, &[]));
            // The corridor's wall with the doors of the two rooms.
            all.push(inner(
                inward,
                y(542.0),
                span(362.0, 655.0),
                PLASTER,
                PLASTER,
                &[
                    door(span(456.0, 471.0), id[0], id[7], false, false),
                    door(span(549.0, 564.0), id[1], id[8], true, false),
                ],
            ));
            // The rooms' walls to the small rooms between them, with the doors to the lobby there.
            all.push(inner(
                West,
                x(476.5),
                ys(390.0, 540.8),
                PLASTER,
                PLASTER,
                &[door(ys(465.0, 481.0), id[2], "Small rooms", north, true)],
            ));
            all.push(inner(
                East,
                x(543.5),
                ys(390.0, 540.8),
                PLASTER,
                PLASTER,
                &[door(ys(465.0, 481.0), id[3], "Small rooms", north, true)],
            ));
            all.push(inner(
                inward,
                y(457.0),
                span(477.7, 542.3),
                PLASTER,
                PLASTER,
                &[door(span(502.0, 518.0), id[4], "Office", false, false)],
            ));
            all.push(inner(
                out,
                y(491.0),
                span(477.7, 542.3),
                PLASTER,
                TILE,
                &[
                    door(span(480.0, 495.5), id[5], "Restroom", true, false),
                    door(span(525.0, 540.5), id[6], "Restroom", false, false),
                ],
            ));
            all.push(inner(West, x(510.0), ys(492.2, 540.8), TILE, TILE, &[]));
        }
    }
    let far = [735.5, 1031.0];
    for (x, to) in [(655.5, East), (far[0], West), (far[1], East)] {
        let paint = if x == 655.5 || x == far[0] { ORANGE } else { PLASTER };
        all.push(inner(
            to,
            x,
            [384.0, 540.8],
            PLASTER,
            if x == far[1] { PLASTER } else { paint },
            &[],
        ));
        all.push(inner(
            to,
            x,
            [587.2, 744.0],
            PLASTER,
            if x == far[1] { PLASTER } else { paint },
            &[],
        ));
    }
    // The bay in the middle of the wing: the faculty's two rooms and what lies on the way to them.
    for (y, to) in [(388.0, North), (740.0, South)] {
        all.push(outer(
            to,
            y,
            [660.0, 733.0],
            GREY,
            PLASTER,
            TALL,
            &windows([682.0, 710.0]),
        ));
    }
    for (x, to) in [(660.0, East), (733.0, West)] {
        all.push(outer(to, x, [378.9, 390.6], WHITE, PLASTER, BAY, &[]));
        all.push(outer(to, x, [737.4, 749.1], WHITE, PLASTER, BAY, &[]));
    }
    all.extend([
        inner(
            South,
            443.0,
            [704.2, 734.3],
            PLASTER,
            PLASTER,
            &[door([716.0, 732.0], "ra_faculty", "Faculty resource", false, true)],
        ),
        inner(South, 455.5, [656.7, 701.8], PLASTER, PLASTER, &[]),
        inner(
            East,
            703.0,
            [441.8, 527.2],
            PLASTER,
            PLASTER,
            &[
                door([470.0, 486.0], "ra_custodian", "Custodian", false, true),
                door([495.0, 511.0], "ra_data", "Data", true, true),
            ],
        ),
        inner(North, 490.0, [656.7, 701.8], PLASTER, PLASTER, &[]),
        inner(South, 526.0, [656.7, 701.8], PLASTER, PLASTER, &[]),
        inner(North, 603.0, [686.8, 734.3], PLASTER, TILE, &[]),
        inner(
            West,
            688.0,
            [604.2, 684.2],
            PLASTER,
            TILE,
            &[
                door([617.0, 632.5], "ra_staff_one", "Restroom", false, true),
                door([642.0, 657.5], "ra_staff_two", "Restroom", true, true),
            ],
        ),
        inner(South, 637.0, [689.2, 734.3], TILE, TILE, &[]),
        inner(South, 671.0, [689.2, 734.3], PLASTER, TILE, &[]),
        inner(
            North,
            683.0,
            [656.7, 686.8],
            PLASTER,
            PLASTER,
            &[door([660.0, 675.5], "ra_faculty_work", "Faculty work room", true, true)],
        ),
    ]);
    // --- The west end: the stair, the way out and the sprinkler room.
    let stairs = F + 9.1;
    all.extend([
        outer(West, 362.0, [381.5, 445.0], WHITE, PLASTER, BAY, &[]),
        outer(West, 362.0, [630.0, 746.5], WHITE, PLASTER, BAY, &[]),
        outer(
            West,
            303.0,
            [445.0, 630.0],
            BRICK,
            PLASTER,
            stairs,
            &[pair(
                [548.0, 578.0],
                ["ra_west", "ra_west_two"],
                "West entrance",
                true,
                true,
            )],
        ),
        outer(North, 446.0, [300.4, 362.0], BRICK, PLASTER, stairs, &[]),
        outer(
            South,
            629.0,
            [300.4, 362.0],
            BRICK,
            PLASTER,
            stairs,
            &[door([323.0, 342.0], "ra_riser", "Riser room", false, true)],
        ),
        wall(
            West,
            360.5,
            [448.0, 627.0],
            [plain(PLASTER), plain(PLASTER)],
            0.07,
            [F - 0.1, CEILING + 0.05],
            &[pair([548.0, 578.0], ["ra_wing", "ra_wing_two"], "Stair", true, false)],
        ),
        inner(North, 584.0, [306.0, 359.2], PLASTER, PLASTER, &[]),
    ]);
    // --- The core between the wing and the front: passage, stair, break room, lift and nurse.
    all.extend([
        outer(
            North,
            390.0,
            [1031.0, 1087.0],
            WHITE,
            PLASTER,
            LOW,
            &[door([1042.0, 1058.0], "ra_passage", "Way out", true, true)],
        ),
        inner(
            South,
            541.0,
            [1032.2, 1165.0],
            PLASTER,
            PLASTER,
            &[door([1046.0, 1062.0], "ra_stair", "Stair", false, false)],
        ),
        inner(West, 1069.0, [393.0, 480.0], PLASTER, PLASTER, &[]),
        inner(South, 481.5, [1067.8, 1162.6], PLASTER, PLASTER, &[]),
        inner(East, 1163.8, [394.2, 539.8], PLASTER, PLASTER, &[open([458.0, 475.0])]),
        inner(
            North,
            393.0,
            [1087.0, 1165.0],
            PLASTER,
            PLASTER,
            &[open([1094.0, 1111.0])],
        ),
        // The lift and the two rooms beside it.
        inner(
            South,
            599.0,
            [1032.2, 1078.4],
            PLASTER,
            DARK,
            &[([1045.0, 1067.0], [F, F + DOOR], Shut(2))],
        ),
        inner(West, 1079.6, [586.0, 634.8], PLASTER, PLASTER, &[]),
        inner(
            North,
            586.0,
            [1080.8, 1165.0],
            PLASTER,
            PLASTER,
            &[
                door([1094.0, 1110.0], "ra_electric", "Electrical", false, true),
                door([1118.0, 1134.0], "ra_network", "Data", true, true),
            ],
        ),
        inner(West, 1114.5, [587.2, 634.8], PLASTER, PLASTER, &[]),
        inner(East, 1163.8, [587.2, 650.0], PLASTER, PLASTER, &[]),
        inner(South, 636.0, [1032.2, 1162.6], PLASTER, PLASTER, &[]),
        // The nurse with a restroom of the room's own, and the lift's machine room.
        inner(
            East,
            1081.5,
            [637.2, 726.8],
            PLASTER,
            TILE,
            &[door([641.0, 657.0], "ra_nurse_wc", "Restroom", true, true)],
        ),
        inner(South, 673.0, [1032.2, 1080.3], TILE, TILE, &[]),
        inner(
            East,
            1147.0,
            [637.2, 744.0],
            PLASTER,
            PLASTER,
            &[
                door([726.0, 742.0], "ra_nurse", "Nurse", false, true),
                pane([690.0, 712.0], 1.0, 2.1, 1),
            ],
        ),
        outer(
            South,
            729.0,
            [1031.0, 1069.0],
            WHITE,
            PLASTER,
            LOW,
            &[door([1041.0, 1062.0], "ra_lift_machine", "Lift machine", false, true)],
        ),
        inner(North, 728.0, [1070.0, 1080.3], PLASTER, PLASTER, &[]),
        outer(West, 1069.0, [726.4, 748.0], WHITE, PLASTER, LOW, &[]),
        outer(
            South,
            747.0,
            [1066.4, 1162.0],
            WHITE,
            PLASTER,
            LOW,
            &[pane([1098.0, 1128.0], 0.95, 2.4, 2)],
        ),
    ]);
    // --- The offices along the north side.
    all.extend([
        outer(
            North,
            291.0,
            [1086.0, 1309.0],
            WHITE,
            PLASTER,
            LOW,
            &[
                pane([1119.0, 1139.0], 0.95, 2.4, 2),
                pane([1146.0, 1166.0], 0.95, 2.4, 2),
                pane([1228.0, 1248.0], 0.95, 2.4, 2),
                pane([1258.0, 1278.0], 0.95, 2.4, 2),
            ],
        ),
        outer(
            West,
            1088.0,
            [291.0, 390.0],
            WHITE,
            PLASTER,
            LOW,
            &[way_out([368.0, 384.0], "ra_north", "North door", false)],
        ),
        inner(
            South,
            360.5,
            [1090.6, 1305.0],
            PLASTER,
            PLASTER,
            &[
                door([1124.0, 1139.0], "ra_records", "Record storage", false, false),
                open([1155.0, 1173.0]),
                door([1233.0, 1249.0], "ra_office_five", "Office", false, false),
                door([1257.0, 1272.5], "ra_assistant", "Assistant", true, false),
            ],
        ),
        inner(West, 1143.0, [293.6, 359.3], PLASTER, PLASTER, &[]),
        inner(West, 1198.5, [293.6, 359.3], PLASTER, PLASTER, &[]),
        inner(West, 1253.0, [293.6, 359.3], PLASTER, PLASTER, &[]),
        inner(
            West,
            1307.0,
            [296.6, 391.8],
            PLASTER,
            PLASTER,
            &[door([371.0, 386.0], "ra_headmaster", "Head of school", false, false)],
        ),
        outer(
            North,
            295.0,
            [1306.4, 1389.0],
            WHITE,
            PLASTER,
            LOW,
            &[pane([1338.0, 1358.0], 0.95, 2.4, 2)],
        ),
        outer(
            East,
            1386.4,
            [295.0, 393.0],
            WHITE,
            PLASTER,
            LOW,
            &[pane([316.0, 336.0], 0.95, 2.4, 2), pane([344.0, 364.0], 0.95, 2.4, 2)],
        ),
        // The meeting room.
        inner(
            North,
            393.0,
            [1195.0, 1387.0],
            PLASTER,
            PLASTER,
            &[open([1266.0, 1289.0])],
        ),
        inner(
            West,
            1293.0,
            [394.2, 506.8],
            PLASTER,
            PLASTER,
            &[open([418.0, 436.0]), pane([466.0, 496.0], 0.8, 2.1, 2)],
        ),
        outer(
            East,
            1388.5,
            [393.0, 508.0],
            BRICK,
            PLASTER,
            LOW + 0.45,
            &[pane([420.0, 446.0], 0.95, 2.4, 2), pane([456.0, 482.0], 0.95, 2.4, 2)],
        ),
        inner(
            South,
            508.0,
            [1195.0, 1387.0],
            PLASTER,
            PLASTER,
            &[
                door([1199.5, 1215.5], "ra_hall_wc", "Restroom", true, true),
                door([1270.0, 1286.0], "ra_lobby_north", "Offices", true, true),
            ],
        ),
        // The small rooms between the two halls.
        inner(West, 1196.0, [394.2, 429.0], PLASTER, TILE, &[]),
        inner(West, 1244.5, [394.2, 429.0], TILE, PLASTER, &[]),
        inner(
            South,
            430.0,
            [1194.8, 1260.8],
            PLASTER,
            TILE,
            &[door([1199.5, 1215.5], "ra_staff_three", "Restroom", true, true)],
        ),
        inner(East, 1262.0, [430.0, 506.8], PLASTER, PLASTER, &[]),
        inner(
            West,
            1227.5,
            [431.2, 506.8],
            PLASTER,
            PLASTER,
            &[
                door([448.5, 464.0], "ra_custodian_two", "Custodian", false, true),
                door([473.0, 488.5], "ra_storage", "Storage", true, true),
            ],
        ),
        inner(South, 469.0, [1228.7, 1260.8], PLASTER, PLASTER, &[]),
        inner(West, 1196.0, [509.2, 540.8], PLASTER, TILE, &[]),
        inner(
            East,
            1245.0,
            [509.2, 578.2],
            PLASTER,
            TILE,
            &[pair([548.0, 576.0], ["ra_lobby", "ra_lobby_two"], "Lobby", true, false)],
        ),
        inner(South, 542.0, [1194.8, 1243.8], PLASTER, TILE, &[]),
        inner(
            North,
            527.5,
            [1165.0, 1194.8],
            PLASTER,
            PLASTER,
            &[door([1168.0, 1184.0], "ra_office_hall", "Offices", true, false)],
        ),
        inner(
            West,
            1146.5,
            [542.2, 584.8],
            PLASTER,
            PLASTER,
            &[pair(
                [548.0, 578.0],
                ["ra_core", "ra_core_two"],
                "Classrooms",
                false,
                false,
            )],
        ),
    ]);
    // --- The lobby, the reception and the media center.
    all.extend([
        inner(
            West,
            1316.5,
            [509.2, 542.0],
            PLASTER,
            TILE,
            &[door([511.0, 527.0], "ra_lobby_wc", "Restroom", true, true)],
        ),
        inner(South, 542.0, [1317.7, 1369.0], PLASTER, TILE, &[]),
        outer(South, 508.0, [1368.0, 1391.0], BRICK, PLASTER, LOW + 0.45, &[]),
        outer(
            East,
            1371.5,
            [508.0, 662.0],
            BRICK,
            PLASTER,
            LOW + 0.45,
            &[
                pair(
                    [556.0, 588.0],
                    ["ra_front", "ra_front_two"],
                    "Roberts Academy",
                    true,
                    true,
                ),
                pane([594.0, 646.0], 0.1, 2.9, 4),
            ],
        ),
        inner(
            North,
            586.0,
            [1206.8, 1262.0],
            PLASTER,
            PLASTER,
            &[door([1210.0, 1226.0], "ra_reception", "Reception", true, false)],
        ),
        inner(West, 1208.0, [587.2, 660.8], PLASTER, PLASTER, &[]),
        inner(
            East,
            1261.0,
            [587.2, 660.8],
            PLASTER,
            PLASTER,
            &[(([597.0, 636.0]), [F + 1.1, F + 2.1], Open)],
        ),
        inner(
            South,
            662.0,
            [1206.8, 1369.0],
            PLASTER,
            PLASTER,
            &[
                pane([1291.0, 1303.0], 0.9, 2.1, 1),
                pane([1309.0, 1321.0], 0.9, 2.1, 1),
                pane([1327.0, 1339.0], 0.9, 2.1, 1),
            ],
        ),
        inner(
            West,
            1223.0,
            [663.2, 704.8],
            PLASTER,
            PLASTER,
            &[door([686.0, 702.0], "ra_media", "Media center", false, true)],
        ),
        inner(North, 706.0, [1206.8, 1224.2], PLASTER, PLASTER, &[]),
        inner(West, 1208.0, [707.2, 826.8], PLASTER, PLASTER, &[]),
        inner(South, 828.0, [1206.8, 1224.2], PLASTER, PLASTER, &[]),
        inner(
            West,
            1223.0,
            [829.2, 870.8],
            PLASTER,
            PLASTER,
            &[door([833.0, 849.0], "ra_media_two", "Media center", true, true)],
        ),
        outer(
            East,
            1371.5,
            [662.0, 874.0],
            WHITE,
            PLASTER,
            LOW,
            &[
                pane([690.0, 712.0], 0.95, 2.4, 2),
                pane([724.0, 760.0], 0.95, 2.4, 3),
                pane([768.0, 802.0], 0.95, 2.4, 3),
                pane([830.0, 852.0], 0.95, 2.4, 2),
            ],
        ),
        outer(South, 871.5, [1308.0, 1374.0], WHITE, PLASTER, LOW, &[]),
    ]);
    // --- The hall to the cafeteria, with the patio on one side, and the restrooms at its end.
    all.extend([
        outer(
            West,
            1160.5,
            [747.0, 871.0],
            WHITE,
            PLASTER,
            LOW,
            &[
                way_out([756.0, 772.0], "ra_patio", "Patio", true),
                pane([775.0, 804.0], 0.6, 2.4, 2),
                pane([808.0, 836.0], 0.6, 2.4, 2),
                way_out([846.0, 862.0], "ra_patio_two", "Patio", false),
            ],
        ),
        outer(North, 872.0, [1049.0, 1163.1], WHITE, TILE, LOW, &[]),
        outer(West, 1051.5, [872.0, 926.0], WHITE, TILE, LOW, &[]),
        outer(East, 1307.0, [872.0, 926.0], WHITE, TILE, LOW, &[]),
        inner(South, 872.5, [1206.8, 1304.4], TILE, PLASTER, &[]),
        inner(
            East,
            1163.0,
            [874.6, 926.8],
            PLASTER,
            TILE,
            &[door([885.0, 901.0], "ra_women", "Women", false, false)],
        ),
        inner(
            West,
            1208.0,
            [873.7, 926.8],
            PLASTER,
            TILE,
            &[door([885.0, 901.0], "ra_men", "Men", false, false)],
        ),
        // The cafeteria.
        inner(
            North,
            928.0,
            [1049.0, 1311.0],
            TILE,
            CREAM,
            &[pair(
                [1168.0, 1199.0],
                ["ra_cafeteria", "ra_cafeteria_two"],
                "Cafeteria",
                true,
                false,
            )],
        ),
        outer(
            West,
            1047.0,
            [925.5, 1109.5],
            WHITE,
            CREAM,
            HALL,
            &[
                pane([948.0, 980.0], 0.95, 2.6, 3),
                pair([1002.0, 1032.0], ["ra_yard", "ra_yard_two"], "Playground", true, true),
                pane([1055.0, 1087.0], 0.95, 2.6, 3),
            ],
        ),
        outer(East, 1314.5, [925.5, 1109.5], BRICK, CREAM, HALL, &[]),
        outer(North, 928.0, [1044.4, 1051.5], WHITE, CREAM, HALL, &[]),
        outer(North, 928.0, [1307.0, 1317.1], BRICK, CREAM, HALL, &[]),
        outer(South, 1109.5, [1044.4, 1051.0], WHITE, CREAM, HALL, &[]),
        outer(South, 1109.5, [1278.0, 1317.1], BRICK, CREAM, HALL, &[]),
        wall(
            North,
            1107.0,
            [1050.0, 1312.0],
            [plain(CREAM), plain(TILE)],
            0.07,
            [F - 0.1, CEILING + 0.9],
            &[open([1106.0, 1156.0]), open([1250.5, 1274.0])],
        ),
    ]);
    // --- The kitchen and its store rooms.
    all.extend([
        outer(West, 1053.0, [1109.5, 1182.0], WHITE, TILE, LOW, &[]),
        outer(South, 1181.0, [1050.4, 1077.0], WHITE, TILE, LOW, &[]),
        outer(
            West,
            1077.0,
            [1181.0, 1268.0],
            WHITE,
            TILE,
            LOW,
            &[door([1187.0, 1203.0], "ra_kitchen_yard", "Kitchen", true, true)],
        ),
        outer(
            South,
            1265.5,
            [1074.4, 1251.0],
            WHITE,
            TILE,
            LOW,
            &[door([1188.0, 1207.0], "ra_electric_two", "Electrical", false, true)],
        ),
        outer(East, 1248.5, [1141.0, 1268.0], WHITE, TILE, LOW, &[]),
        outer(South, 1141.0, [1248.5, 1280.0], WHITE, TILE, LOW, &[]),
        outer(East, 1277.5, [1109.5, 1143.6], WHITE, TILE, LOW, &[]),
        inner(
            East,
            1248.5,
            [1108.2, 1138.4],
            TILE,
            TILE,
            &[door([1114.0, 1130.0], "ra_kitchen", "Kitchen", false, true)],
        ),
        inner(
            East,
            1105.0,
            [1108.2, 1180.0],
            TILE,
            TILE,
            &[door([1115.0, 1130.0], "ra_custodian_three", "Custodian", false, true)],
        ),
        inner(North, 1136.5, [1055.6, 1103.8], TILE, TILE, &[]),
        inner(
            North,
            1132.0,
            [1106.2, 1156.8],
            TILE,
            TILE,
            &[([1112.0, 1138.0], [F + 0.95, F + 2.0], Open)],
        ),
        inner(
            West,
            1158.0,
            [1108.2, 1193.0],
            TILE,
            TILE,
            &[door([1115.0, 1130.0], "ra_return", "Kitchen", false, true)],
        ),
        inner(
            South,
            1180.5,
            [1079.6, 1106.2],
            TILE,
            TILE,
            &[door([1083.5, 1099.5], "ra_dry_store", "Dry storage", false, false)],
        ),
        inner(
            North,
            1212.5,
            [1079.6, 1159.2],
            TILE,
            TILE,
            &[
                door([1084.5, 1101.0], "ra_laundry", "Laundry", false, false),
                door([1124.5, 1140.0], "ra_cooler", "Cooler", true, true),
            ],
        ),
        inner(West, 1108.5, [1213.7, 1263.0], TILE, STEEL, &[]),
        inner(North, 1238.0, [1109.7, 1156.8], STEEL, STEEL, &[open([1124.0, 1140.0])]),
        inner(West, 1158.0, [1211.3, 1263.0], STEEL, TILE, &[]),
        inner(North, 1238.0, [1159.2, 1246.0], TILE, TILE, &[]),
    ]);
    all
}

pub struct Ground {
    pub plan: [f32; 4],
    pub y: f32,
    pub mat: Mat,
}

/// The rooms as rectangles with what lies on their floors: carpet, boards of vinyl, tiles and bare concrete.
pub fn floors() -> Vec<Ground> {
    let ground = |plan: [f32; 4], mat: Mat| Ground { plan, y: F, mat };
    vec![
        ground([302.0, 445.0, 362.0, 630.0], Mat::PaintGrey),
        ground([362.0, 379.0, 1031.0, 541.0], Mat::Slate),
        ground([362.0, 541.0, 1165.0, 587.0], Mat::PaintGrey),
        ground([362.0, 587.0, 1031.0, 749.0], Mat::Slate),
        ground([1031.0, 390.0, 1087.0, 541.0], Mat::PaintGrey),
        ground([1087.0, 291.0, 1391.0, 393.0], Mat::Slate),
        ground([1087.0, 393.0, 1165.0, 541.0], Mat::PaintGrey),
        ground([1165.0, 393.0, 1391.0, 508.0], Mat::Slate),
        ground([1165.0, 508.0, 1246.0, 587.0], Mat::PaintGrey),
        ground([1246.0, 508.0, 1373.0, 662.0], Mat::Slate),
        ground([1031.0, 587.0, 1067.0, 729.0], Mat::PaintGrey),
        ground([1067.0, 587.0, 1165.0, 729.0], Mat::PaintGrey),
        ground([1067.0, 729.0, 1165.0, 749.0], Mat::PaintGrey),
        ground([1165.0, 587.0, 1246.0, 662.0], Mat::PaintGrey),
        ground([1160.0, 662.0, 1208.0, 928.0], Mat::PaintGrey),
        ground([1208.0, 662.0, 1373.0, 873.0], Mat::Slate),
        ground([1050.0, 871.0, 1160.0, 928.0], Mat::PaintGrey),
        ground([1208.0, 873.0, 1309.0, 928.0], Mat::PaintGrey),
        ground([1045.0, 926.0, 1316.0, 1110.0], Mat::PaintGrey),
        ground([1051.0, 1110.0, 1279.0, 1143.0], Mat::Terracotta),
        ground([1051.0, 1143.0, 1250.0, 1182.0], Mat::Terracotta),
        ground([1075.0, 1182.0, 1250.0, 1267.0], Mat::Terracotta),
    ]
}

/// The stair by the lift, which goes up through the low roof into a raised part. The aerial photo of 2025 shows its roof.
const WELL: [f32; 4] = [1080.0, 484.5, 1161.5, 537.5];
const RAISED: [[f32; 4]; 2] = [[1031.0, 480.0, 1166.0, 542.0], [1031.0, 542.0, 1086.0, 640.0]];
const PEAK: f32 = UPPER + 3.1;

/// What is left of a rectangle beside another.
fn beside([x0, y0, x1, y1]: [f32; 4], hole: [f32; 4]) -> Vec<[f32; 4]> {
    let [a, b, c, d] = [hole[0].max(x0), hole[1].max(y0), hole[2].min(x1), hole[3].min(y1)];
    if a >= c || b >= d {
        return vec![[x0, y0, x1, y1]];
    }
    [[x0, y0, x1, b], [x0, d, x1, y1], [x0, b, a, d], [c, b, x1, d]]
        .into_iter()
        .filter(|r| r[2] - r[0] > 0.1 && r[3] - r[1] > 0.1)
        .collect()
}

/// What is roofed: the plan, the height of the roof and of the edge round it.
pub fn roofs() -> Vec<([f32; 4], f32, f32)> {
    let mut all: Vec<_> = RAISED.map(|r| (r, PEAK - 0.4, PEAK)).into();
    for x in [0.0, NEXT] {
        let end = if x == 0.0 { 660.0 } else { 657.0 };
        all.extend([
            ([362.0 + x, 379.0, 477.0 + x, 749.0], BAY - 0.4, BAY),
            ([477.0 + x, 385.5, 541.0 + x, 742.5], TALL - 0.6, TALL),
            ([541.0 + x, 379.0, end + x, 749.0], BAY - 0.4, BAY),
        ]);
    }
    all.extend([
        ([660.0, 385.5, 733.0, 742.5], TALL - 0.6, TALL),
        ([300.5, 443.5, 362.0, 631.5], F + 8.7, F + 9.1),
        ([1031.0, 387.5, 1086.0, 731.5], LOW - 0.5, LOW),
        ([1086.0, 288.5, 1389.0, 393.0], LOW - 0.5, LOW),
        ([1086.0, 393.0, 1391.0, 510.5], LOW - 0.5, LOW),
        ([1086.0, 510.5, 1374.0, 662.0], LOW - 0.5, LOW),
        ([1066.5, 662.0, 1374.0, 749.5], LOW - 0.5, LOW),
        ([1158.0, 749.5, 1374.0, 874.0], LOW - 0.5, LOW),
        ([1049.0, 869.5, 1158.0, 925.5], LOW - 0.5, LOW),
        ([1158.0, 874.0, 1309.5, 925.5], LOW - 0.5, LOW),
        ([1044.5, 925.5, 1317.0, 1112.0], HALL - 0.5, HALL),
        ([1050.5, 1112.0, 1280.0, 1143.5], LOW - 0.5, LOW),
        ([1050.5, 1143.5, 1251.0, 1183.5], LOW - 0.5, LOW),
        ([1074.5, 1183.5, 1251.0, 1268.0], LOW - 0.5, LOW),
    ]);
    all
}

/// Ceilings: the plan, the height and the colour. The lobby, the media center and the cafeteria have higher ones.
fn ceilings() -> Vec<([f32; 4], f32, Ink)> {
    let white = C(0xe9e8e3);
    let high = CEILING + 0.6;
    let mut all = Vec::new();
    for x in [0.0, NEXT] {
        for [y0, y1] in [[384.0, 540.0], [588.0, 744.0]] {
            for [x0, x1] in [[364.0, 475.0], [545.0, 654.0]] {
                all.push(([x0 + x, y0, x1 + x, y1], CEILING, white));
            }
        }
        for [y0, y1] in [
            [391.0, 456.0],
            [458.0, 490.0],
            [492.0, 540.0],
            [588.0, 636.0],
            [638.0, 670.0],
            [672.0, 737.0],
        ] {
            all.push(([478.0 + x, y0, 542.0 + x, y1], CEILING, white));
        }
    }
    all.extend([
        ([657.0, 391.0, 734.0, 540.0], CEILING, white),
        ([657.0, 588.0, 734.0, 737.0], CEILING, white),
        ([362.0, 543.0, 1145.0, 585.0], CEILING, white),
        ([1148.0, 543.0, 1244.0, 585.0], CEILING, white),
        ([657.0, 540.0, 734.0, 543.0], CEILING, white),
        ([657.0, 585.0, 734.0, 588.0], CEILING, white),
        ([306.0, 586.0, 359.0, 626.0], CEILING, white),
        ([1070.0, 395.0, 1162.0, 480.0], CEILING, white),
        ([1033.0, 393.0, 1068.0, 480.0], CEILING, white),
        ([1033.0, 588.0, 1163.0, 727.0], CEILING, white),
        ([1071.0, 727.0, 1162.0, 745.0], CEILING, white),
        ([1091.0, 294.0, 1384.0, 392.0], CEILING, white),
        ([1166.0, 392.0, 1386.0, 507.0], CEILING, white),
        ([1166.0, 507.0, 1244.0, 541.0], CEILING, white),
        ([1166.0, 585.0, 1207.0, 870.0], CEILING, white),
        ([1149.0, 745.0, 1166.0, 747.0], CEILING, white),
        ([1209.0, 588.0, 1260.0, 661.0], CEILING, white),
        ([1318.0, 510.0, 1369.0, 541.0], CEILING, white),
        ([1054.0, 875.0, 1162.0, 927.0], CEILING, white),
        ([1163.0, 870.0, 1207.0, 927.0], CEILING, white),
        ([1209.0, 874.0, 1304.0, 927.0], CEILING, white),
        ([1055.0, 1108.0, 1246.0, 1180.0], CEILING, white),
        ([1250.0, 1108.0, 1275.0, 1138.0], CEILING, white),
        ([1080.0, 1180.0, 1246.0, 1263.0], CEILING, white),
        ([1246.0, 509.0, 1316.0, 542.0], high, DARK),
        ([1246.0, 542.0, 1369.0, 661.0], high, DARK),
        ([1224.0, 664.0, 1369.0, 870.0], high, DARK),
        ([1209.0, 707.0, 1224.0, 827.0], high, DARK),
        ([1050.0, 930.0, 1312.0, 1106.0], CEILING + 0.95, white),
    ]);
    all
}

pub fn build(m: &mut Model) {
    for run in runs() {
        run.build(m);
    }
    // The west stair and the one by the lift: a flight up to a landing, and another back to the upper floor.
    let half = F + 2.135;
    let stone = Mat::PaintGrey;
    outdoors::steps(m, at(319.5, 528.0), at(319.5, 474.0), 1.38, [F, half], stone);
    m.solid(stone, area([307.5, 449.5, 358.5, 474.0]), F - 0.1, half);
    m.floor(area([307.5, 449.5, 358.5, 474.0]), half + 0.004, 0.1, stone, stone);
    outdoors::steps(m, at(346.5, 474.0), at(346.5, 528.0), 1.38, [half, UPPER], stone);
    outdoors::steps(m, at(1080.0, 497.5), at(1134.0, 497.5), 1.3, [F, half], stone);
    m.solid(stone, area([1134.0, 484.5, 1161.5, 537.5]), F - 0.1, half);
    m.floor(area([1134.0, 484.5, 1161.5, 537.5]), half + 0.004, 0.1, stone, stone);
    outdoors::steps(m, at(1134.0, 524.5), at(1086.0, 524.5), 1.3, [half, UPPER], stone);
    // The rails between the two flights climb with the second.
    for k in 0..12 {
        let (t, high) = (k as f32 / 12.0, half + (UPPER - half) * (k + 1) as f32 / 12.0 + 0.95);
        m.solid(
            Mat::Charcoal,
            area([333.0, 474.0 + 54.0 * t, 334.4, 478.5 + 54.0 * t]),
            F - 0.1,
            high,
        );
        m.solid(
            Mat::Charcoal,
            area([1129.5 - 54.0 * t, 510.3, 1134.0 - 54.0 * t, 511.7]),
            F - 0.1,
            high,
        );
    }
    // The walls of the stairs go on over the ceilings of the rooms beside them.
    let over = F + 2.83;
    m.solid(Mat::Cream, area([359.3, 449.8, 361.7, 527.9]), over, UPPER + 2.6);
    let [x0, y0, x1, y1] = WELL;
    for r in [
        [x0 - 3.0, y0 - 3.0, x1 + 3.0, y0],
        [x0 - 3.0, y1, x1 + 3.0, y1 + 3.0],
        [x0 - 3.0, y0, x0, y1],
        [x1, y0, x1 + 3.0, y1],
    ] {
        m.solid(Mat::Cream, area(r), over, PEAK - 0.42);
    }
    for r in RAISED
        .into_iter()
        .flat_map(|r| beside(r, [x0 - 3.0, y0 - 3.0, x1 + 3.0, y1 + 3.0]))
    {
        m.show(Mat::Trim, area(r), LOW - 0.3, PEAK - 0.3);
    }
    // The upper floor is one bare room that nobody can get to: the stairs end at a shut door.
    m.solid(Mat::Cream, area([333.0, 528.0, 359.0, 531.0]), F - 0.1, UPPER + 2.6);
    m.solid(Mat::Cream, area([1083.0, 512.0, 1086.0, 537.5]), F - 0.1, UPPER + 2.6);
    for (at, out) in [(at(346.5, 527.8), -Vec2::Y), (at(1086.2, 524.5), Vec2::X)] {
        let side = out.perp();
        m.show(
            Mat::Buff,
            Model::band(at - side * 0.48, at + side * 0.48, 0.04),
            UPPER + 0.02,
            UPPER + DOOR,
        );
    }
    for r in [[363.0, 389.0, 1030.0, 739.0]] {
        m.floor(area(r), UPPER, 0.3, Mat::Concrete, Mat::Concrete);
    }
    for (r, y, _) in roofs() {
        // Their edges are behind the walls'.
        let r = [r[0] + 0.4, r[1] + 0.4, r[2] - 0.4, r[3] - 0.4];
        for r in if y < LOW {
            beside(r, [WELL[0] - 1.5, WELL[1] - 1.5, WELL[2] + 1.5, WELL[3] + 1.5])
        } else {
            vec![r]
        } {
            m.floor(area(r), y, 0.25, Mat::Trim, Mat::Concrete);
        }
    }
}

pub fn draw(s: &mut Scene) {
    for run in runs() {
        run.draw(s);
    }
    for (r, y, ink) in ceilings() {
        sheet(s, ink, r, y, false);
    }
    // The dark edge of metal round the roofs.
    for ([x0, y0, x1, y1], _, edge) in roofs() {
        for r in [
            [x0 - 1.0, y0 - 1.0, x1 + 1.0, y0 + 2.6],
            [x0 - 1.0, y1 - 2.6, x1 + 1.0, y1 + 1.0],
            [x0 - 1.0, y0 + 2.6, x0 + 2.6, y1 - 2.6],
            [x1 - 2.6, y0 + 2.6, x1 + 1.0, y1 - 2.6],
        ] {
            cube(s, DARK, r, [edge - 0.02, edge + 0.16]);
        }
    }
    floor_marks(s);
}

/// The strips and diamonds of other colours in the floors of the corridors and the cafeteria, and the strips in the carpets.
fn floor_marks(s: &mut Scene) {
    let y = F + 0.012;
    for r in [
        [362.0, 548.0, 1246.0, 552.5],
        [362.0, 574.5, 1246.0, 579.0],
        [1171.0, 588.0, 1174.0, 926.0],
        [1196.0, 588.0, 1199.0, 926.0],
    ] {
        sheet(s, DARK, r, y, true);
    }
    let mut diamond = |x: f32, z: f32, half: f32, ink: Ink| {
        SITE.level(
            s,
            ink,
            &[[x - half, z], [x, z + half], [x + half, z], [x, z - half]].map(on),
            y + 0.004,
            true,
        );
    };
    for x in [464.0, 557.0, 837.0, 930.0, 1055.0] {
        diamond(x, 563.5, 6.0, ORANGE);
    }
    diamond(696.0, 563.5, 22.0, ORANGE);
    for z in [684.0, 851.0] {
        diamond(1185.0, z, 6.0, ORANGE);
    }
    for x in [1097.0, 1180.5, 1263.0] {
        diamond(x, 970.0, 24.0, C(0x8f8b85));
    }
    for r in [[1050.0, 1021.0, 1310.0, 1025.0], [1050.0, 1064.0, 1310.0, 1068.0]] {
        sheet(s, ORANGE, r, y, true);
    }
    for r in [
        [1069.0, 932.0, 1073.0, 1104.0],
        [1129.0, 932.0, 1133.0, 1104.0],
        [1211.0, 932.0, 1215.0, 1104.0],
        [1293.0, 932.0, 1297.0, 1104.0],
    ] {
        sheet(s, DARK, r, y - 0.004, true);
    }
}
