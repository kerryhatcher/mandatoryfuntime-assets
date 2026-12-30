//! The floor plan: every wall with its doors and windows, the piers, and the floors. Places are pixels of the plan: `x` to
//! the north and `y` to the east.

use super::{
    runs::{
        Fill::{self, Blinds, Glass, Pair, Shut},
        Hole, Kind, Leaf, Run, Side,
    },
    *,
};
use crate::city::world::parcel::ALL_GLASS;

const OUT: Side = Side {
    wall: OCHRE,
    trim: RED,
    kind: Kind::Boards,
    floor: None,
};
const STONE_OUT: Side = Side {
    wall: STONES[1],
    kind: Kind::Stone(STONES),
    ..OUT
};

fn plain(wall: Ink, floor: f32) -> Side {
    Side {
        wall,
        trim: DUSK,
        kind: Kind::Plain,
        floor: Some(floor),
    }
}

fn boards(wall: Ink, floor: f32) -> Side {
    Side {
        kind: Kind::Boards,
        ..plain(wall, floor)
    }
}

fn stone(floor: f32) -> Side {
    Side {
        wall: STONES[1],
        kind: Kind::Stone(STONES),
        ..plain(STONES[1], floor)
    }
}

/// A wall that is one line on the plan, from the left to the right end of its front. Its openings are along that line.
fn wall(
    a: [f32; 2],
    b: [f32; 2],
    sides: [Side; 2],
    [foot, high]: [f32; 2],
    holes: &[([f32; 2], [f32; 2], Fill)],
) -> Run {
    let axis = usize::from(a[0] == b[0]);
    let along = |x: f32| (x - a[axis]).abs() * SCALE;
    let holes = holes
        .iter()
        .map(|&(ends, y, fill)| {
            let [p, q] = ends.map(along);
            Hole {
                at: [p.min(q), p.max(q)],
                y,
                fill,
            }
        })
        .collect();
    let base = sides[0].floor.is_none().then_some((MID - 0.2, C(0x57443a)));
    Run {
        a: at(a[0], a[1]),
        b: at(b[0], b[1]),
        sides,
        thick: [0.06, 0.06],
        foot,
        high,
        crown: Vec::new(),
        lights: Vec::new(),
        base,
        holes,
    }
}

/// Lets a wall go up to the roof over it, from the height `high`.
fn crowned(mut run: Run, under: fn(f32, f32) -> f32) -> Run {
    let steps = 24;
    let point = |i: usize| {
        let (t, p) = (
            i as f32 / steps as f32,
            run.a.lerp(run.b, i as f32 / steps as f32) - SITE.at(0.0, 0.0),
        );
        [t * run.length(), under(p.x, -p.y).max(run.high)]
    };
    run.crown = (0..=steps).map(point).collect();
    run
}

const LEAF: Leaf = Leaf {
    id: "",
    label: "",
    mat: Mat::Trim,
    panes: 0,
    back: true,
    left: true,
    open: false,
};
/// The doors to the patios, all glass in dark red frames, and those between the rooms.
const FRENCH: Leaf = Leaf {
    mat: Mat::Maroon,
    panes: 1 + ALL_GLASS,
    ..LEAF
};
const FLUSH: Leaf = Leaf {
    mat: Mat::Bark,
    open: true,
    ..LEAF
};

/// A way through on a floor, and the glass over it.
fn way(y: f32) -> [f32; 2] {
    [y, y + 2.05]
}
fn pane(y: f32) -> [f32; 2] {
    [y + 0.06, y + 2.05]
}
fn over(y: f32) -> [f32; 2] {
    [y + 2.12, y + 2.6]
}

pub fn runs() -> Vec<Run> {
    let door = |id, label, leaf: Leaf| Fill::Door(Leaf { id, label, ..leaf });
    let pair = |id, other, label, leaf: Leaf| Pair(Leaf { id, label, ..leaf }, other);
    let (ember, tan) = (plain(C(0x9c3322), MID), plain(GRASS, MID));
    let (den, hall) = (boards(TEAL, MID), plain(HALL, MID));
    let (yellow, kitchen) = (boards(C(0xc99433), TOP), plain(LIME, TOP));
    let (bed, bath) = (plain(OLIVE, MID), plain(C(0x6d655e), MID));
    let (two, three, low) = (boards(C(0xb9852f), LOW), boards(TANGERINE, LOW), plain(HALL, LOW));
    let stair = plain(BRICK_RED, BASE);
    // Of the same colour, but over the basement.
    let upper = Side {
        floor: Some(MID),
        ..stair
    };
    let washing = plain(C(0xb5a78e), MID);
    let deep = |r: Run| Run { thick: [0.1, 0.1], ..r };
    let mut all = vec![
        // The living room: the deck side, the end with the fireplace, and the patio side.
        deep(wall(
            [156.0, 356.0],
            [156.0, 652.0],
            [OUT, ember],
            [FOOT, 55.15],
            &[
                ([362.0, 392.0], pane(MID), Glass(1)),
                (
                    [398.0, 466.0],
                    way(MID),
                    pair("levitt_deck", "levitt_deck_two", "Deck", FRENCH),
                ),
                ([474.0, 505.0], pane(MID), Glass(1)),
                (
                    [511.0, 581.0],
                    way(MID),
                    pair("levitt_deck_east", "levitt_deck_east_two", "Deck", FRENCH),
                ),
                ([362.0, 581.0], over(MID), Glass(5)),
            ],
        )),
        Run {
            lights: vec![[2.05, 3.05], [4.35, 5.65]],
            ..crowned(
                deep(wall([384.0, 356.0], [156.0, 356.0], [OUT, ember], [FOOT, 54.7], &[])),
                roofs::long_under,
            )
        },
        wall(
            [384.0, 577.0],
            [384.0, 364.0],
            [
                Side {
                    wall: RED,
                    kind: Kind::Plain,
                    ..OUT
                },
                plain(DUSK, MID),
            ],
            [FOOT, 55.05],
            &[
                ([478.0, 574.0], [MID + 0.12, MID + 2.05], Glass(2)),
                (
                    [400.0, 461.0],
                    way(MID),
                    pair(
                        "levitt_patio",
                        "levitt_patio_two",
                        "Patio",
                        Leaf { back: false, ..FRENCH },
                    ),
                ),
                ([368.0, 397.0], pane(MID), Glass(1)),
                ([368.0, 461.0], over(MID), Glass(3)),
                ([478.0, 574.0], over(MID), Glass(2)),
            ],
        ),
        // Between the living room and the stair; over the hall this goes on up to the roof.
        crowned(
            wall(
                [384.0, 650.0],
                [212.0, 650.0],
                [tan, upper],
                [UNDER, SOFFIT],
                &[([277.0, 384.0], [MID, SOFFIT - 0.02], Fill::Open)],
            ),
            roofs::long_under,
        ),
        crowned(
            wall(
                [212.0, 650.0],
                [156.0, 650.0],
                [tan, stair],
                [BASE, SOFFIT],
                &[([165.0, 209.0], [BASE, MID - 0.08], Fill::Open)],
            ),
            roofs::long_under,
        ),
        // The stair to the basement, and the half bath.
        deep(wall(
            [156.0, 652.0],
            [156.0, 803.0],
            [OUT, stair],
            [FOOT, 55.15],
            &[([690.0, 745.0], [MID + 1.75, MID + 2.25], Glass(2))],
        )),
        wall(
            [276.0, 803.0],
            [276.0, 650.0],
            [tan, upper],
            [UNDER, SOFFIT],
            &[([760.0, 795.0], way(MID), Fill::Open)],
        ),
        wall(
            [210.0, 757.0],
            [276.0, 757.0],
            [
                Side {
                    floor: Some(MID),
                    ..stair
                },
                washing,
            ],
            [UNDER, SOFFIT],
            &[(
                [239.0, 272.0],
                way(MID),
                door(
                    "levitt_half_bath",
                    "Half bath",
                    Leaf {
                        mat: Mat::Maroon,
                        open: false,
                        ..FLUSH
                    },
                ),
            )],
        ),
        wall([210.0, 650.0], [210.0, 757.0], [stair, washing], [BASE, SOFFIT], &[]),
        crowned(
            wall(
                [156.0, 803.0],
                [345.0, 803.0],
                [den, upper],
                [UNDER, SOFFIT],
                &[([277.0, 345.0], [MID, SOFFIT - 0.02], Fill::Open)],
            ),
            roofs::long_under,
        ),
        // The dining room and the entry.
        deep(wall(
            [548.0, 577.0],
            [384.0, 577.0],
            [
                Side {
                    wall: RED,
                    kind: Kind::Plain,
                    ..OUT
                },
                plain(DUSK, TOP),
            ],
            [FOOT, 55.55],
            &[
                (
                    [506.0, 544.0],
                    way(TOP),
                    door("levitt_dining", "Patio", Leaf { back: false, ..FRENCH }),
                ),
                ([388.0, 500.0], [TOP + 0.35, TOP + 2.05], Glass(1)),
                ([388.0, 500.0], over(TOP), Glass(2)),
                ([506.0, 544.0], over(TOP), Glass(1)),
            ],
        )),
        deep(wall(
            [384.0, 812.0],
            [548.0, 812.0],
            [OUT, yellow],
            [FOOT, 55.9],
            &[
                ([389.0, 436.0], [TOP + 0.06, TOP + 2.08], Glass(1)),
                (
                    [442.0, 483.0],
                    way(TOP),
                    door(
                        "levitt_front",
                        "Front door",
                        Leaf {
                            mat: Mat::Maroon,
                            left: false,
                            ..LEAF
                        },
                    ),
                ),
                ([489.0, 545.0], [TOP + 0.06, TOP + 2.08], Glass(1)),
            ],
        )),
        // The kitchen and the breakfast room.
        deep(wall(
            [548.0, 812.0],
            [680.0, 812.0],
            [OUT, kitchen],
            [FOOT, 55.9],
            &[([593.0, 630.0], [TOP + 0.9, TOP + 2.08], Glass(1))],
        )),
        Run {
            lights: vec![[1.95, 6.55]],
            ..crowned(
                deep(wall(
                    [680.0, 812.0],
                    [680.0, 533.0],
                    [OUT, kitchen],
                    [FOOT, 54.85],
                    &[(
                        [638.0, 700.0],
                        way(TOP),
                        pair("levitt_kitchen", "levitt_kitchen_two", "Kitchen", FRENCH),
                    )],
                )),
                roofs::spine_under,
            )
        },
        deep(wall(
            [680.0, 533.0],
            [548.0, 533.0],
            [OUT, kitchen],
            [FOOT, 55.25],
            &[([570.0, 662.0], [TOP + 1.12, TOP + 1.95], Glass(1))],
        )),
        wall([548.0, 533.0], [548.0, 577.0], [OUT, kitchen], [FOOT, 55.3], &[]),
        crowned(
            wall(
                [548.0, 577.0],
                [548.0, 812.0],
                [yellow, kitchen],
                [FOOT + 1.0, 55.3],
                &[
                    ([663.0, 698.0], way(TOP), Fill::Open),
                    ([751.0, 785.0], way(TOP), Fill::Open),
                ],
            ),
            roofs::spine_under,
        ),
        // The den and its closet; its planter is behind a window to the entry court.
        wall(
            [156.0, 803.0],
            [156.0, 1041.0],
            [
                Side {
                    floor: Some(MID),
                    ..boards(C(0xc99a45), MID)
                },
                den,
            ],
            [FOOT, 55.15],
            &[
                (
                    [838.0, 900.0],
                    way(MID),
                    pair(
                        "levitt_porch",
                        "levitt_porch_two",
                        "Porch",
                        Leaf {
                            back: false,
                            mat: Mat::Bark,
                            open: true,
                            ..FRENCH
                        },
                    ),
                ),
                ([838.0, 900.0], over(MID), Glass(1)),
                ([907.0, 943.0], [MID + 0.75, MID + 2.05], Glass(1)),
                ([949.0, 987.0], [MID + 0.75, MID + 2.05], Glass(1)),
                ([993.0, 1031.0], [MID + 0.75, MID + 2.05], Glass(1)),
            ],
        ),
        crowned(
            wall(
                [384.0, 1037.0],
                [160.0, 1037.0],
                [den, hall],
                [FOOT, 54.6],
                &[([299.0, 339.0], way(MID), Fill::Open)],
            ),
            roofs::long_under,
        ),
        wall(
            [345.0, 815.0],
            [345.0, 926.0],
            [
                Side {
                    kind: Kind::Plain,
                    ..den
                },
                den,
            ],
            [FOOT, SOFFIT],
            &[([820.0, 921.0], way(MID), Shut(2))],
        ),
        deep(wall(
            [384.0, 930.0],
            [384.0, 803.0],
            [STONE_OUT, plain(BLACK, MID)],
            [FOOT, 55.05],
            &[],
        )),
        deep(wall(
            [384.0, 1041.0],
            [384.0, 930.0],
            [STONE_OUT, stone(MID)],
            [FOOT, 55.05],
            &[
                ([938.0, 1032.0], [MID + 0.5, MID + 1.95], Glass(3)),
                ([938.0, 1032.0], [MID + 2.02, MID + 2.5], Glass(3)),
            ],
        )),
        // The hall to the bedrooms.
        deep(wall(
            [384.0, 1152.0],
            [384.0, 1041.0],
            [STONE_OUT, plain(BLACK, MID)],
            [FOOT, 55.05],
            &[],
        )),
        wall(
            [340.0, 1041.0],
            [340.0, 1152.0],
            [hall, hall],
            [FOOT, 54.6],
            &[([1047.0, 1147.0], way(MID), Shut(2))],
        ),
        wall(
            [293.0, 1041.0],
            [293.0, 1180.0],
            [
                plain(BLACK, LOW),
                Side {
                    floor: Some(MID),
                    ..hall
                },
            ],
            [FOOT, 54.6],
            &[],
        ),
        wall(
            [343.0, 1246.0],
            [343.0, 1152.0],
            [hall, hall],
            [FOOT, 54.6],
            &[([1196.0, 1233.0], way(MID), Fill::Open)],
        ),
        wall(
            [346.0, 1181.0],
            [388.0, 1181.0],
            [hall, hall],
            [FOOT, 54.6],
            &[([350.0, 384.0], way(MID), Shut(1))],
        ),
        // The main bedroom and its bath.
        deep(wall(
            [560.0, 1150.0],
            [384.0, 1150.0],
            [OUT, plain(BLACK, MID)],
            [FOOT, 55.0],
            &[],
        )),
        Run {
            ..crowned(
                deep(wall(
                    [560.0, 1376.0],
                    [560.0, 1150.0],
                    [OUT, bed],
                    [FOOT, 54.95],
                    &[([1213.0, 1311.0], [MID + 0.85, MID + 2.2], Blinds(3))],
                )),
                roofs::wing_under,
            )
        },
        deep(wall(
            [392.0, 1376.0],
            [560.0, 1376.0],
            [OUT, plain(GRASS, MID)],
            [FOOT, 54.95],
            &[
                ([420.0, 452.0], [MID + 1.75, MID + 2.15], Blinds(1)),
                ([456.0, 488.0], [MID + 1.75, MID + 2.15], Blinds(1)),
                ([492.0, 524.0], [MID + 1.75, MID + 2.15], Blinds(1)),
            ],
        )),
        wall(
            [389.0, 1154.0],
            [389.0, 1376.0],
            [
                Side {
                    floor: Some(MID),
                    ..bath
                },
                bed,
            ],
            [FOOT, 54.6],
            &[(
                [1196.0, 1233.0],
                way(MID),
                door("levitt_main_bedroom", "Main bedroom", Leaf { left: false, ..FLUSH }),
            )],
        ),
        deep(wall([392.0, 1412.0], [392.0, 1376.0], [OUT, bath], [FOOT, 54.95], &[])),
        wall(
            [393.0, 1185.0],
            [553.0, 1185.0],
            [bed, bed],
            [FOOT, 54.6],
            &[([398.0, 549.0], [MID, MID + 2.0], Shut(4))],
        ),
        wall(
            [293.0, 1246.0],
            [389.0, 1246.0],
            [bath, hall],
            [FOOT, 54.6],
            &[(
                [349.0, 383.0],
                way(MID),
                door(
                    "levitt_main_bath",
                    "Main bath",
                    Leaf {
                        back: false,
                        left: false,
                        ..FLUSH
                    },
                ),
            )],
        ),
        // The end wall, of the two lower rooms and the bath.
        crowned(
            deep(wall(
                [103.0, 1412.0],
                [392.0, 1412.0],
                [OUT, three],
                [FOOT, 54.75],
                &[
                    ([221.0, 256.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
                    ([302.0, 362.0], [MID + 0.95, MID + 2.0], Blinds(2)),
                ],
            )),
            roofs::long_under,
        ),
        // The two bedrooms of the lowest level and their bath.
        deep(wall(
            [103.0, 1037.0],
            [103.0, 1412.0],
            [OUT, two],
            [FOOT, 54.75],
            &[
                ([1072.0, 1104.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
                ([1108.0, 1143.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
                ([1147.0, 1176.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
                ([1190.0, 1218.0], [LOW + 1.5, LOW + 2.25], Blinds(1)),
                ([1290.0, 1321.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
                ([1325.0, 1358.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
                ([1362.0, 1394.0], [LOW + 0.85, LOW + 2.25], Blinds(1)),
            ],
        )),
        deep(wall(
            [160.0, 1041.0],
            [99.0, 1041.0],
            [
                Side {
                    floor: Some(MID),
                    ..boards(C(0xc99a45), MID)
                },
                two,
            ],
            [FOOT, 54.4],
            &[],
        )),
        wall(
            [262.0, 1043.0],
            [262.0, 1177.0],
            [two, two],
            [FOOT, 54.2],
            &[([1047.0, 1173.0], way(LOW), Shut(3))],
        ),
        wall(
            [293.0, 1180.0],
            [105.0, 1180.0],
            [two, low],
            [FOOT, 54.6],
            &[(
                [209.0, 243.0],
                way(LOW),
                door("levitt_bedroom_two", "Bedroom", Leaf { back: false, ..FLUSH }),
            )],
        ),
        wall(
            [205.0, 1249.0],
            [205.0, 1184.0],
            [low, plain(C(0x9aa094), LOW)],
            [FOOT, 54.2],
            &[(
                [1208.0, 1242.0],
                way(LOW),
                door("levitt_low_bath", "Bath", Leaf { left: false, ..FLUSH }),
            )],
        ),
        wall(
            [105.0, 1271.0],
            [205.0, 1271.0],
            [three, plain(C(0x9aa094), LOW)],
            [FOOT, 54.2],
            &[],
        ),
        wall(
            [205.0, 1249.0],
            [205.0, 1275.0],
            [three, plain(C(0x9aa094), LOW)],
            [FOOT, 54.2],
            &[],
        ),
        wall(
            [201.0, 1249.0],
            [296.0, 1249.0],
            [three, low],
            [FOOT, 54.6],
            &[(
                [209.0, 243.0],
                way(LOW),
                door(
                    "levitt_bedroom_three",
                    "Bedroom",
                    Leaf {
                        back: false,
                        left: false,
                        ..FLUSH
                    },
                ),
            )],
        ),
        wall(
            [264.0, 1254.0],
            [264.0, 1404.0],
            [three, three],
            [FOOT, 54.2],
            &[([1258.0, 1400.0], way(LOW), Shut(3))],
        ),
        wall(
            [293.0, 1251.0],
            [293.0, 1404.0],
            [plain(BLACK, LOW), bath],
            [FOOT, 54.6],
            &[],
        ),
        // The glass porch.
        wall(
            [36.0, 800.0],
            [36.0, 1041.0],
            [OUT, plain(DUSK, MID)],
            [MID - 0.4, 54.3],
            &[
                ([806.0, 880.0], PANE, Glass(1)),
                ([885.0, 957.0], PANE, Glass(1)),
                ([962.0, 1035.0], PANE, Glass(1)),
            ],
        ),
        wall(
            [156.0, 800.0],
            [36.0, 800.0],
            [OUT, plain(DUSK, MID)],
            [MID - 0.4, 54.3],
            &[([42.0, 94.0], PANE, Glass(1)), ([99.0, 150.0], PANE, Glass(1))],
        ),
        wall(
            [36.0, 1041.0],
            [99.0, 1041.0],
            [OUT, plain(DUSK, MID)],
            [MID - 0.4, 54.3],
            &[([42.0, 93.0], PANE, Glass(1))],
        ),
        // The three closets by the way to the carport.
        wall([868.0, 767.0], [680.0, 767.0], [OUT, OUT], [FOOT, 55.45], &[]),
        wall([680.0, 812.0], [868.0, 812.0], [OUT, OUT], [FOOT, 55.45], &[]),
        wall([868.0, 812.0], [868.0, 767.0], [OUT, OUT], [FOOT, 55.45], &[]),
    ];
    // The basement has block walls of its own.
    let block = plain(C(0x8d8b84), BASE);
    let under = [BASE - 0.1, MID - 0.23];
    all.extend([
        wall([160.0, 372.0], [160.0, 648.0], [block, block], under, &[]),
        wall([342.0, 372.0], [160.0, 372.0], [block, block], under, &[]),
        wall([342.0, 1032.0], [342.0, 372.0], [block, block], under, &[]),
        wall([160.0, 1032.0], [342.0, 1032.0], [block, block], under, &[]),
        wall([160.0, 806.0], [160.0, 1032.0], [block, block], under, &[]),
        // Round the stair.
        wall(
            [212.0, 757.0],
            [212.0, 806.0],
            [block, block],
            [BASE - 0.1, LANDING - 0.12],
            &[],
        ),
        wall(
            [212.0, 806.0],
            [160.0, 806.0],
            [block, block],
            [BASE - 0.1, LANDING - 0.24],
            &[],
        ),
    ]);
    all
}

/// The large panes of the porch.
const PANE: [f32; 2] = [MID + 0.12, 54.15];

/// The piers of stone that go through the glass: their plans, and their feet and tops.
pub fn piers() -> Vec<([f32; 4], [f32; 2])> {
    vec![
        ([323.0, 350.0, 388.0, 366.0], [FOOT, 55.0]),
        ([347.0, 462.0, 388.0, 477.0], [FOOT, SOFFIT]),
        ([347.0, 576.0, 388.0, 592.0], [FOOT, SOFFIT]),
        ([347.0, 693.0, 384.0, 708.0], [MID - 0.3, SOFFIT]),
        ([343.0, 803.0, 384.0, 815.0], [MID - 0.3, SOFFIT]),
        ([343.0, 924.0, 380.0, 936.0], [MID - 0.3, SOFFIT]),
    ]
}

pub struct Ground {
    pub plan: Vec<[f32; 2]>,
    pub y: f32,
    pub mat: Mat,
}

/// The foot of a wall over the basement.
const UNDER: f32 = MID - 0.24;

/// The slate path along the front, and the concrete floor of the carport.
pub const WALK: f32 = TOP - 0.05;
pub const DRIVE: f32 = 53.02;
pub const PATIO: f32 = 52.08;
/// Where the landing of the basement stair is.
const LANDING: f32 = MID - 0.5;

pub fn floors() -> Vec<Ground> {
    let ground = |r: [f32; 4], y: f32, mat: Mat| Ground { plan: area(r), y, mat };
    vec![
        ground([161.0, 360.0, 382.0, 650.0], MID, Mat::Pine),
        ground([275.0, 650.0, 384.0, 803.0], MID, Mat::Pine),
        ground([212.0, 650.0, 275.0, 758.0], MID, Mat::Stone),
        ground([240.0, 759.0, 275.0, 803.0], MID, Mat::Pine),
        ground([160.0, 803.0, 384.0, 1037.0], MID, Mat::Pine),
        ground([293.0, 1037.0, 382.0, 1152.0], MID, Mat::Pine),
        ground([293.0, 1152.0, 384.0, 1246.0], MID, Mat::Pine),
        ground([384.0, 1152.0, 556.0, 1372.0], MID, Mat::Pine),
        ground([294.5, 1246.0, 383.0, 1408.0], MID, Mat::Stone),
        ground([37.0, 801.0, 160.0, 1040.0], MID, Mat::PaintGrey),
        ground([384.0, 581.0, 548.0, 811.0], TOP, Mat::Slate),
        ground([548.0, 537.0, 679.0, 808.0], TOP, Mat::Slate),
        ground([480.0, 533.0, 548.0, 581.0], TOP, Mat::Slate),
        ground([105.0, 1041.0, 293.0, 1180.0], LOW, Mat::Putty),
        ground([105.0, 1180.0, 258.0, 1249.0], LOW, Mat::Putty),
        ground([105.0, 1249.0, 293.0, 1408.0], LOW, Mat::Putty),
        ground([160.0, 757.0, 207.0, 803.0], LANDING, Mat::Pine),
        ground([162.0, 372.0, 341.0, 648.0], BASE, Mat::Concrete),
        ground([160.0, 648.0, 210.0, 757.0], BASE, Mat::Concrete),
        ground([210.0, 648.0, 341.0, 808.0], BASE, Mat::Concrete),
        ground([162.0, 808.0, 341.0, 1030.0], BASE, Mat::Concrete),
        // Out of doors.
        ground([384.0, 810.0, 692.0, 888.0], WALK, Mat::Slate),
        ground([737.0, 812.0, 868.0, 890.0], DRIVE, Mat::Concrete),
        ground([868.0, 623.0, 1122.0, 890.0], DRIVE, Mat::Concrete),
        ground([381.5, 283.0, 632.0, 533.0], PATIO, Mat::Terracotta),
        ground([381.5, 533.0, 480.0, 577.0], PATIO, Mat::Terracotta),
    ]
}

/// Where the ground is cut away: under every floor, the lowest first, as the basement lies under other rooms.
pub fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut all: Vec<_> = floors().into_iter().map(|f| (f.plan, f.y)).collect();
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all
}

/// A flight between two places of the plan: its foot, its head, how wide it is in metres, and the heights.
fn flight(m: &mut Model, foot: [f32; 2], head: [f32; 2], wide: f32, y: [f32; 2], mat: Mat) {
    outdoors::steps(m, at(foot[0], foot[1]), at(head[0], head[1]), wide, y, mat);
}

pub fn build(m: &mut Model) {
    for run in runs() {
        run.build(m);
    }
    // From the living level up to the entry, and from the hall down to the lowest rooms.
    flight(m, [349.0, 773.0], [385.0, 773.0], 1.5, [MID, TOP], Mat::Slate);
    flight(m, [257.0, 1215.0], [294.0, 1215.0], 1.55, [LOW, MID], Mat::Pine);
    // Down to the basement: three steps to the corner, and the rest to the west.
    let open = |m: &mut Model, foot: [f32; 2], head: [f32; 2], y: [f32; 2]| {
        outdoors::steps_open(m, at(foot[0], foot[1]), at(head[0], head[1]), 1.05, y, Mat::Pine)
    };
    open(m, [206.0, 780.0], [241.0, 780.0], [LANDING, MID]);
    open(m, [184.5, 646.0], [184.5, 758.0], [BASE, LANDING]);
    // The steps between the patios, from the dining room to its patio, and up to the drive and the carport.
    flight(m, [455.0, 555.0], [480.5, 555.0], 1.05, [PATIO, TOP], Mat::Slate);
    flight(m, [690.0, 847.0], [736.0, 847.0], 1.7, [WALK, DRIVE], Mat::Slate);
}

pub fn draw(s: &mut Scene) {
    for run in runs() {
        run.draw(s);
    }
    for ([x0, y0, x1, y1], [low, high]) in piers() {
        // Each side of a pier is a thin wall of stones.
        for (a, b) in [
            ([x0, y0], [x0, y1]),
            ([x0, y1], [x1, y1]),
            ([x1, y1], [x1, y0]),
            ([x1, y0], [x0, y0]),
        ] {
            let side = Side {
                floor: None,
                ..stone(MID)
            };
            Run {
                thick: [0.03, 0.03],
                base: None,
                ..wall(a, b, [side, side], [low, high], &[])
            }
            .draw(s);
        }
    }
    slate(s, [386.0, 585.0, 546.0, 806.0], TOP + 0.012);
    tiles(
        s,
        [386.0, 814.0, 690.0, 889.0],
        0.6,
        [C(0x6d7173), C(0x777b7c), C(0x64686b)],
        WALK + 0.012,
    );
    slate(s, [484.0, 536.0, 546.0, 574.0], TOP + 0.012);
    planks(
        s,
        [162.0, 366.0, 345.0, 649.0],
        0.085,
        [C(0x9d5a28), C(0xaa662f), C(0x8f4f22)],
        MID + 0.012,
    );
    planks(
        s,
        [277.0, 651.0, 346.0, 802.0],
        0.085,
        [C(0x9d5a28), C(0xaa662f), C(0x8f4f22)],
        MID + 0.012,
    );
    planks(
        s,
        [162.0, 806.0, 343.0, 1035.0],
        0.085,
        [C(0x9d5a28), C(0xaa662f), C(0x8f4f22)],
        MID + 0.012,
    );
    planks(
        s,
        [297.0, 1041.0, 338.0, 1243.0],
        0.085,
        [C(0x9d5a28), C(0xaa662f), C(0x8f4f22)],
        MID + 0.012,
    );
    planks(
        s,
        [396.0, 1188.0, 551.0, 1370.0],
        0.085,
        [C(0x9d5a28), C(0xaa662f), C(0x8f4f22)],
        MID + 0.012,
    );
    planks(
        s,
        [40.0, 806.0, 152.0, 1035.0],
        0.1,
        [C(0x77736c), C(0x7f7b74), C(0x716d66)],
        MID + 0.012,
    );
    tiles(
        s,
        [553.0, 540.0, 671.0, 806.0],
        0.33,
        [C(0x55524c), C(0x625c53), C(0x4a4a48)],
        TOP + 0.012,
    );
    tiles(
        s,
        [297.0, 1250.0, 384.0, 1404.0],
        0.12,
        [C(0xb7afa1), C(0xc9c2b4), C(0x857d71)],
        MID + 0.012,
    );
}

/// Narrow boards that run east.
fn planks(s: &mut Scene, [x0, y0, x1, y1]: [f32; 4], wide: f32, inks: [Ink; 3], y: f32) {
    let mut dice = Dice((x0 * 7.0 + y0) as u32);
    let ([u0, v0], [u1, v1]) = (on([x0, y0]), on([x1, y1]));
    let rows = ((v1 - v0) / wide).round();
    let step = (v1 - v0) / rows;
    for i in 0..rows as usize {
        let (mut u, v) = (u0, v0 + step * i as f32);
        while u < u1 - 0.01 {
            let end = if u1 - u < 0.5 {
                u1
            } else {
                (u + 0.7 + 1.9 * dice.roll()).min(u1)
            };
            SITE.level(
                s,
                inks[(dice.roll() * 3.0) as usize % 3],
                &[[u, v], [end, v], [end, v + step - 0.005], [u, v + step - 0.005]],
                y,
                true,
            );
            u = end;
        }
    }
}

fn tiles(s: &mut Scene, [x0, y0, x1, y1]: [f32; 4], size: f32, inks: [Ink; 3], y: f32) {
    let mut dice = Dice((x0 * 5.0 + y0) as u32);
    let ([u0, v0], [u1, v1]) = (on([x0, y0]), on([x1, y1]));
    let (across, up) = (((u1 - u0) / size).round(), ((v1 - v0) / size).round());
    let (a, b) = ((u1 - u0) / across, (v1 - v0) / up);
    for i in 0..across as usize {
        for j in 0..up as usize {
            let (u, v) = (u0 + a * i as f32, v0 + b * j as f32);
            SITE.level(
                s,
                inks[(dice.roll() * 3.0) as usize % 3],
                &[
                    [u, v],
                    [u + a - 0.008, v],
                    [u + a - 0.008, v + b - 0.008],
                    [u, v + b - 0.008],
                ],
                y,
                true,
            );
        }
    }
}

/// Black slate in odd shapes with wide white joints: a grid whose corners are moved about.
pub fn slate(s: &mut Scene, [x0, y0, x1, y1]: [f32; 4], y: f32) {
    let ([u0, v0], [u1, v1]) = (on([x0, y0]), on([x1, y1]));
    SITE.level(
        s,
        C(0xb9b3a4),
        &[[u0, v0], [u1, v0], [u1, v1], [u0, v1]],
        y - 0.005,
        true,
    );
    let (across, up) = (((u1 - u0) / 0.62).ceil() as usize, ((v1 - v0) / 0.55).ceil() as usize);
    let corner = |i: usize, j: usize| {
        let mut dice = Dice((i * 733 + j * 9176 + 11) as u32);
        dice.roll();
        let (a, b) = (dice.roll() - 0.5, dice.roll() - 0.5);
        let inner = |k: usize, n: usize| if k == 0 || k == n { 0.0 } else { 0.72 };
        Vec2::new(
            u0 + (u1 - u0) * (i as f32 + a * inner(i, across)) / across as f32,
            v0 + (v1 - v0) * (j as f32 + b * inner(j, up)) / up as f32,
        )
    };
    for i in 0..across {
        for j in 0..up {
            let corners = [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j + 1)];
            let middle = corners.iter().sum::<Vec2>() / 4.0;
            let corners = corners.map(|c| {
                let c = c + (middle - c).normalize_or_zero() * 0.018;
                [c.x, c.y]
            });
            SITE.level(
                s,
                [C(0x26282b), C(0x2f3134), C(0x222326), C(0x35353a)][(i * 7 + j * 5 + i * j) % 4],
                &corners,
                y,
                true,
            );
        }
    }
}
