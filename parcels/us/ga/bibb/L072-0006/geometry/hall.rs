//! Mumford Memorial Hall of about 1906: two floors of red brick under a hipped roof, a white front behind six columns, the kitchen wing
//! and the stair that were added behind, and the covered way to Geico Cottage. Rooms carry the numbers of the sketch plans.

use super::{house::INNER, *};
use runs::Kind::Plain;

pub const FLOORS: [f32; 2] = [19.4, 23.6];
/// The floors of the cellar under the dining room and of the lower room of the kitchen wing.
pub const LOW: f32 = 16.2;
pub const WING: f32 = 16.75;
pub const CELLARS: [([f32; 4], f32); 2] = [
    ([-12.15, 25.15, 4.85, 34.15], LOW),
    ([-22.35, 26.35, -12.55, 33.55], WING),
];

const LEFT: f32 = -12.4;
const RIGHT: f32 = 5.1;
const BAY: [f32; 4] = [-13.3, 10.9, 6.0, 24.9];
const FRONT: f32 = 6.2;
const BACK: f32 = 34.4;
/// The hall that runs from front to back, and the wall between it and the dining room.
const HALL: [f32; 2] = [-5.05, -2.35];
const CENTER: f32 = -3.7;
const DINING: f32 = 24.72;
const CEIL: [f32; 2] = [22.95, 27.2];
const THICK: f32 = 0.4;
/// The addition with the stair, and the kitchen wing.
const STAIR: [f32; 4] = [-8.1, BACK, -1.2, 37.1];
const KITCHEN: [f32; 4] = [-22.6, 26.1, LEFT, 33.8];
pub const PORCH: f32 = 19.38;
/// The opening over the hall upstairs, with the skylight.
const WELL: [f32; 4] = [-4.65, 13.0, -2.75, 22.4];

const COLUMNS: [f32; 6] = [-12.05, -8.71, -5.37, -2.03, 1.31, 4.65];

const OUT: Side = Side {
    wall: BRICK,
    trim: WHITE,
    kind: Plain,
    floor: None,
};
const PAINTED: Side = Side {
    wall: C(0xe9e8e3),
    ..OUT
};
const PARGED: Side = Side {
    wall: C(0xb9b6ad),
    ..OUT
};
const TAUPE: Ink = C(0xb3a79f);
const MAROON: Ink = C(0x6b2f33);
const PINE: Ink = C(0xa8652f);
const BURLAP: Ink = C(0xc4a678);

const fn inside(ink: Ink, y: f32) -> Side {
    Side {
        wall: ink,
        trim: C(0xefece3),
        kind: Plain,
        floor: Some(y),
    }
}

const DOOR: [f32; 2] = [0.0, 2.15];
fn way(u: f32) -> [f32; 2] {
    [u - 0.5, u + 0.5]
}

pub fn house() -> House {
    let mut h = House::new(-7064.0, 3893.0, 224.7, 15.3);
    outer(&mut h);
    first(&mut h);
    second(&mut h);
    wing(&mut h);
    let [low, high] = FLOORS;
    h.floors.extend([
        ([LEFT + 0.1, FRONT + 0.1, RIGHT - 0.1, 11.0], low, Mat::Buff),
        ([BAY[0] + 0.1, 11.0, BAY[2] - 0.1, 24.75], low, Mat::PaintGrey),
        ([LEFT + 0.1, 24.75, RIGHT - 0.1, BACK - 0.1], low, Mat::OakFloor),
        // Upstairs, with the opening for the stair at the front.
        ([LEFT + 0.1, FRONT + 0.1, RIGHT - 0.1, 9.72], high, Mat::Pine),
        ([LEFT + 0.1, 9.72, -1.3, 11.0], high, Mat::Pine),
        ([BAY[0] + 0.1, 11.0, BAY[2] - 0.1, 24.75], high, Mat::Pine),
        ([LEFT + 0.1, 24.75, RIGHT - 0.1, BACK - 0.1], high, Mat::Pine),
    ]);
    let (a, b) = (CEIL[0], CEIL[1]);
    h.ceilings.extend([
        ([LEFT + 0.3, FRONT + 0.3, -2.3, 24.85], a),
        ([-2.3, FRONT + 0.3, RIGHT - 0.3, 9.66], a),
        ([-2.3, 9.66, -1.36, 11.0], a),
        ([-2.3, 11.0, BAY[2] - 0.3, 24.85], a),
        ([BAY[0] + 0.3, 11.0, LEFT + 0.3, 24.85], a),
        ([LEFT + 0.3, 24.85, RIGHT - 0.3, BACK - 0.3], a),
        ([LEFT + 0.3, FRONT + 0.3, RIGHT - 0.3, 11.0], b),
        ([BAY[0] + 0.3, 11.0, WELL[0], 24.85], b),
        ([WELL[2], 11.0, BAY[2] - 0.3, 24.85], b),
        ([WELL[0], 11.0, WELL[2], WELL[1]], b),
        ([WELL[0], WELL[3], WELL[2], 24.85], b),
        ([LEFT + 0.3, 24.85, RIGHT - 0.3, BACK - 0.3], b),
    ]);
    roofs(&mut h);
    h
}

fn outer(h: &mut House) {
    let [b0, v0, b1, v1] = BAY;
    for (level, floor) in FLOORS.into_iter().enumerate() {
        let y = [[17.7, 23.58, floor], [23.58, 28.6, floor]][level];
        let back = [[19.38, 23.58, floor], [23.58, 28.6, floor]][level];
        let tall = [[0.55, 3.0], [0.75, 3.15]][level];
        let room = inside([CREAM, CREAM][level], floor);
        let glass = |at: &[f32]| {
            at.iter()
                .map(|&u| ([u - 0.48, u + 0.48], tall, Fill::Blinds(1)))
                .collect::<Vec<_>>()
        };
        let mut front = glass(&[-10.1, -7.1, -0.3, 2.7]);
        if level == 0 {
            let door = h.pair("Mumford Memorial Hall", Mat::Trim, 1);
            front.extend([
                ([CENTER - 0.88, CENTER + 0.88], [0.0, 2.2], door),
                ([CENTER - 0.85, CENTER + 0.85], [2.4, 3.05], Fill::Glass(1)),
            ]);
        } else {
            front.extend(glass(&[CENTER]));
        }
        h.wall([[LEFT, FRONT], [RIGHT, FRONT]], [PAINTED, room], THICK, y, &front);
        let four = glass(&[12.7, 16.2, 19.85, 23.1]);
        h.wall(
            [[RIGHT, FRONT], [RIGHT, v0 + 0.02]],
            [OUT, room],
            THICK,
            y,
            &glass(&[8.4]),
        );
        h.wall([[RIGHT - THICK, v0], [b1, v0]], [OUT, room], THICK, y, &[]);
        h.wall([[b1, v0], [b1, v1]], [OUT, room], THICK, y, &four);
        h.wall([[b1, v1], [RIGHT - THICK, v1]], [OUT, room], THICK, y, &[]);
        let mut side = glass(&[29.7, 32.5]);
        if level == 0 {
            let door = h.door("Breezeway", Mat::Trim, 2, true);
            side.push((way(26.05), DOOR, door));
        }
        h.wall([[RIGHT, v1 - 0.02], [RIGHT, BACK]], [OUT, room], THICK, back, &side);
        let mut rear = glass(&[3.0, -0.2, -10.3]);
        rear.push(if level == 0 {
            (way(-7.4), [0.0, 2.2], Fill::Open)
        } else {
            (way(-3.05), [0.0, 2.2], Fill::Open)
        });
        h.wall([[RIGHT, BACK], [LEFT, BACK]], [OUT, room], THICK, back, &rear);
        let kitchen = h.door("Kitchen", Mat::Trim, 0, true);
        let kitchen = [(way(30.4), DOOR, kitchen)];
        h.wall(
            [[LEFT, BACK], [LEFT, v1 - 0.02]],
            [OUT, room],
            THICK,
            back,
            if level == 0 { &kitchen } else { &[] },
        );
        h.wall([[LEFT + THICK, v1], [b0, v1]], [OUT, room], THICK, y, &[]);
        h.wall([[b0, v1], [b0, v0]], [OUT, room], THICK, y, &four);
        h.wall([[b0, v0], [LEFT + THICK, v0]], [OUT, room], THICK, y, &[]);
        h.wall(
            [[LEFT, v0 + 0.02], [LEFT, FRONT]],
            [OUT, room],
            THICK,
            y,
            &glass(&[8.4]),
        );
    }
    // The cellar under the dining room, plastered outside, with its door at the back.
    let y = [15.3, 19.38, LOW];
    let block = inside(C(0xbfbab0), LOW);
    h.wall([[RIGHT, v1 - 0.02], [RIGHT, BACK]], [PARGED, block], THICK, y, &[]);
    let door = h.door("Cellar", Mat::Trim, 0, true);
    h.wall(
        [[RIGHT, BACK], [LEFT, BACK]],
        [PARGED, block],
        THICK,
        y,
        &[(way(-9.9), [0.0, 2.1], door)],
    );
    h.wall([[LEFT, BACK], [LEFT, v1 - 0.02]], [PARGED, block], THICK, y, &[]);
    h.wall(
        [[RIGHT - 0.2, 25.1], [LEFT + 0.2, 25.1]],
        [block, block],
        0.2,
        [LOW - 0.1, 19.15, LOW],
        &[],
    );
    h.floors
        .push(([LEFT + 0.2, 25.0, RIGHT - 0.2, BACK - 0.02], LOW, Mat::Concrete));
    h.ceilings
        .push(([LEFT + 0.35, 25.05, RIGHT - 0.35, BACK - 0.35], 19.16));
    h.lights.extend([([-8.0, 29.6], 18.7, 7.0), ([0.0, 29.6], 18.7, 7.0)]);
    // The addition with the stair.
    let [u0, v0, u1, v1] = STAIR;
    let y = [15.3, 26.62, FLOORS[0]];
    let plain = inside(C(0xd9d6cb), FLOORS[0]);
    h.wall([[u1, v0 + 0.02], [u1, v1]], [OUT, plain], 0.3, y, &[]);
    h.wall(
        [[u1, v1], [u0, v1]],
        [OUT, plain],
        0.3,
        y,
        &[
            ([-2.3, -1.65], [-2.4, -1.1], Fill::Blinds(1)),
            ([-2.4, -1.65], [5.1, 6.4], Fill::Blinds(1)),
            ([-7.7, -6.95], [0.9, 2.2], Fill::Blinds(1)),
        ],
    );
    h.wall([[u0, v1], [u0, v0 + 0.02]], [OUT, plain], 0.3, y, &[]);
    let inner = [FLOORS[0] - 0.1, 26.5, FLOORS[0]];
    h.wall([[-3.65, 35.74], [-6.86, 35.74]], [plain, plain], INNER, inner, &[]);
    h.wall(
        [[-2.56, 35.74], [-3.6, 35.74]],
        [plain, plain],
        INNER,
        [inner[0], FLOORS[1] - 0.22, FLOORS[0]],
        &[],
    );
    h.wall([[-6.86, 35.7], [-6.86, v0 - 0.05]], [plain, plain], INNER, inner, &[]);
    let upper = inside(C(0xd9d6cb), FLOORS[1]);
    h.wall(
        [[-3.79, 35.7], [-3.79, v0 - 0.05]],
        [upper, upper],
        INNER,
        [FLOORS[1] - 0.1, 26.5, FLOORS[1]],
        &[],
    );
    h.floors.extend([
        ([u0 + 0.1, v0 - 0.1, -6.8, v1 - 0.1], FLOORS[0], Mat::Concrete),
        ([-2.55, v0 - 0.1, u1 - 0.1, v1 - 0.1], FLOORS[1], Mat::Concrete),
        ([-3.72, v0 - 0.1, -2.55, 35.66], FLOORS[1], Mat::Concrete),
    ]);
    h.ceilings.push(([u0 + 0.25, v0 + 0.02, u1 - 0.25, v1 - 0.25], 26.45));
    h.lights.extend([([-7.4, 35.8], 22.4, 5.0), ([-2.0, 35.8], 26.0, 5.0)]);
}

fn first(h: &mut House) {
    let y = FLOORS[0];
    let hall = inside(TAUPE, y);
    let (office, meeting, dining) = (inside(CREAM, y), inside(BURLAP, y), inside(C(0xa9abb1), y));
    let [l, r] = HALL;
    let far = [LEFT + THICK, RIGHT - THICK];
    let bay = [BAY[0] + THICK, BAY[2] - THICK];
    let wall = [y - 0.1, 23.35, y];
    let high = [y, 23.35];
    // Room 3 with its fireplace, at the left of the way in, and room 9 with the stair at the right.
    let row = |after: bool, far: f32, skins: [Side; 2]| Row {
        deep: true,
        after,
        hall: if after { r } else { l },
        far,
        y: high,
        skins,
        ends: [false; 2],
    };
    let a = h.row(
        &row(false, far[0], [hall, office]),
        &[(6.53, 10.95, Kind::Office, &[8.7])],
    );
    let french = h.pair("Front room", Mat::Trim, 5);
    let b = h.wall(
        [[r, 10.93], [r, 6.55]],
        [hall, office],
        INNER,
        wall,
        &[([7.35, 8.85], DOOR, french)],
    );
    // Rooms 4 and 5, with closets and washrooms between them and the hall.
    let c = h.row(
        &row(false, -6.31, [hall, office]),
        &[
            (10.97, 14.9, Kind::Store, &[]),
            (14.9, 20.4, Kind::Plain, &[17.65]),
            (20.4, 22.6, Kind::Bath, &[]),
            (22.6, 24.8, Kind::Bath, &[]),
        ],
    );
    let (four, five) = (
        h.door("Office", Mat::Trim, 0, true),
        h.door("Office", Mat::Trim, 0, false),
    );
    h.wall(
        [[-6.45, 24.78], [-6.45, 11.0]],
        [office, office],
        INNER,
        wall,
        &[(way(16.35), DOOR, four), (way(19.2), DOOR, five)],
    );
    let join = h.door("Office", Mat::Trim, 0, true);
    h.wall(
        [[bay[0] - 0.04, 17.83], [-6.41, 17.83]],
        [office, office],
        INNER,
        wall,
        &[(way(-11.8), DOOR, join)],
    );
    // Room 10, where they meet, and rooms 11 and 12.
    let d = h.row(
        &row(true, bay[1], [hall, meeting]),
        &[(10.97, 17.9, Kind::Plain, &[15.9])],
    );
    let e = h.row(
        &row(true, bay[1], [hall, office]),
        &[(17.9, 24.8, Kind::Plain, &[23.6])],
    );
    let (ten, twelve) = (
        h.door("Office", Mat::Trim, 0, true),
        h.door("Office", Mat::Trim, 0, false),
    );
    h.wall(
        [[r + 0.1, 17.83], [bay[1] + 0.04, 17.83]],
        [meeting, office],
        INNER,
        wall,
        &[(way(-1.4), DOOR, ten)],
    );
    h.wall(
        [[1.9, 24.78], [1.9, 17.93]],
        [office, office],
        INNER,
        wall,
        &[(way(23.3), DOOR, twelve)],
    );
    // The walls across: before the hall and before the dining room, each with a pair of doors under a light.
    let to_four = h.door("Office", Mat::Trim, 0, true);
    h.wall(
        [[far[0] - 0.04, 10.9], [l - 0.04, 10.9]],
        [office, office],
        INNER,
        wall,
        &[(way(-11.3), DOOR, to_four)],
    );
    let foyer = h.pair("Hall", Mat::Trim, 5);
    let f = h.wall(
        [[l + 0.02, 10.9], [r - 0.02, 10.9]],
        [hall, hall],
        INNER,
        wall,
        &[
            ([CENTER - 0.8, CENTER + 0.8], DOOR, foyer),
            ([CENTER - 0.8, CENTER + 0.8], [2.35, 2.9], Fill::Glass(1)),
        ],
    );
    h.wall(
        [[r + 0.04, 10.9], [far[1] + 0.04, 10.9]],
        [office, meeting],
        INNER,
        wall,
        &[],
    );
    h.wall(
        [[LEFT + 0.2, DINING], [l - 0.04, DINING]],
        [office, dining],
        0.2,
        wall,
        &[],
    );
    let doors = h.pair("Dining room", Mat::Trim, 3);
    let g = h.wall(
        [[l + 0.02, DINING], [r - 0.02, DINING]],
        [hall, dining],
        0.2,
        wall,
        &[
            ([CENTER - 0.82, CENTER + 0.82], DOOR, doors),
            ([CENTER - 0.8, CENTER + 0.8], [2.35, 2.9], Fill::Glass(4)),
        ],
    );
    h.wall(
        [[r + 0.04, DINING], [RIGHT - 0.2, DINING]],
        [office, dining],
        0.2,
        wall,
        &[],
    );
    h.dado.extend(
        [
            (a[0], false),
            (b, false),
            (c[0], false),
            (d[0], false),
            (e[0], false),
            (f, false),
            (f, true),
            (g, false),
        ]
        .map(|(k, back)| (k, back, MAROON, 1.0)),
    );
    h.dado
        .extend([(a[0], true, C(0xe3dfd0), 1.0), (d[0], true, C(0xcfcac0), 1.0)]);
    // The two stubs of the wall that once parted the dining room.
    for ends in [[24.9, 25.8], [33.2, 34.05]] {
        h.wall([[-2.3, ends[1]], [-2.3, ends[0]]], [dining, dining], 0.2, wall, &[]);
    }
    h.rooms.push(house::Room {
        kind: Kind::Office,
        corner: [bay[0], 17.75],
        along: [1.0, 0.0],
        into: [0.0, -1.0],
        wide: 6.3,
        deep: 6.5,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Office,
        corner: [bay[0], 18.1],
        along: [1.0, 0.0],
        into: [0.0, 1.0],
        wide: 6.3,
        deep: 6.5,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Office,
        corner: [r + INNER, 23.0],
        along: [0.0, -1.0],
        into: [1.0, 0.0],
        wide: 3.9,
        deep: 4.0,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Office,
        corner: [2.1, 24.6],
        along: [0.0, -1.0],
        into: [1.0, 0.0],
        wide: 6.6,
        deep: 3.4,
        y,
    });
    h.lights.extend([
        ([CENTER, 8.7], 22.3, 5.5),
        ([1.2, 8.2], 22.3, 5.5),
        ([CENTER, 13.5], 22.5, 6.0),
        ([CENTER, 18.0], 22.5, 6.0),
        ([CENTER, 22.5], 22.5, 6.0),
        ([-9.6, 14.4], 22.5, 6.5),
        ([-9.6, 21.3], 22.5, 6.5),
        ([3.8, 21.4], 22.5, 5.5),
        ([-9.0, 29.6], 22.0, 7.5),
        ([-2.9, 29.6], 22.0, 7.5),
        ([2.0, 29.6], 22.0, 7.5),
    ]);
}

fn second(h: &mut House) {
    let y = FLOORS[1];
    let (pine, plaster, board) = (inside(PINE, y), inside(CREAM, y), inside(C(0xcbc8bd), y));
    let [l, r] = HALL;
    let far = [LEFT + THICK, RIGHT - THICK];
    let bay = [BAY[0] + THICK, BAY[2] - THICK];
    let wall = [y - 0.1, 27.32, y];
    let row = |after: bool, far: f32, skins: [Side; 2], ends: [bool; 2]| Row {
        deep: true,
        after,
        hall: if after { r } else { l },
        far,
        y: [y, 27.32],
        skins,
        ends,
    };
    let no = [false; 2];
    // Rooms 16 and 28 at the front, 17 and 18 at the left, 24 to 27 at the right.
    h.row(
        &row(false, far[0], [board, plaster], no),
        &[(6.53, 10.95, Kind::Bed, &[8.7])],
    );
    h.row(
        &row(true, far[1], [board, plaster], no),
        &[(6.53, 9.62, Kind::Store, &[7.6])],
    );
    h.wall(
        [[far[1] + 0.04, 9.7], [r - 0.004, 9.7]],
        [board, plaster],
        INNER,
        wall,
        &[],
    );
    let a = h.row(
        &row(false, bay[0], [pine, pine], no),
        &[
            (10.97, 17.7, Kind::Office, &[14.2]),
            (17.7, 24.8, Kind::Office, &[20.2]),
        ],
    );
    let b = h.row(
        &row(true, bay[1], [pine, pine], no),
        &[
            (10.97, 14.4, Kind::Bed, &[]),
            (14.4, 18.0, Kind::Bed, &[]),
            (18.0, 21.5, Kind::Bed, &[]),
            (21.5, 24.8, Kind::Bed, &[]),
        ],
    );
    // Behind: room 19, the passage 20 to two washrooms, and the large room 23.
    h.row(
        &row(false, far[0], [board, plaster], [false, true]),
        &[(24.82, 28.2, Kind::Store, &[27.2])],
    );
    let (one, two) = (
        h.door("Washroom", Mat::Trim, 0, true),
        h.door("Washroom", Mat::Trim, 0, false),
    );
    h.wall(
        [[far[0] - 0.04, 30.2], [l, 30.2]],
        [board, plaster],
        INNER,
        wall,
        &[(way(-11.1), DOOR, one), (way(-6.1), DOOR, two)],
    );
    h.wall(
        [[l, 30.22], [l, BACK - THICK + 0.04]],
        [board, plaster],
        INNER,
        wall,
        &[],
    );
    h.wall(
        [[-8.6, BACK - THICK + 0.04], [-8.6, 30.3]],
        [plaster, plaster],
        INNER,
        wall,
        &[],
    );
    h.row(
        &row(true, far[1], [board, plaster], no),
        &[(24.82, 34.07, Kind::Living, &[29.6])],
    );
    for (v, thick, skins) in [(10.9, INNER, [board, pine]), (DINING, 0.2, [pine, board])] {
        h.wall([[far[0] - 0.04, v], [l - 0.04, v]], [plaster, pine], thick, wall, &[]);
        h.wall(
            [[l + 0.02, v], [r - 0.02, v]],
            skins,
            thick,
            wall,
            &[
                ([CENTER - 0.85, CENTER + 0.85], [0.0, 2.2], Fill::Open),
                ([CENTER - 0.85, CENTER + 0.85], [2.36, 2.9], Fill::Glass(3)),
            ],
        );
        h.wall([[r + 0.04, v], [far[1] + 0.04, v]], [plaster, pine], thick, wall, &[]);
    }
    h.dado
        .extend([(a[0], false, C(0xcfc9bb), 1.0), (b[0], false, C(0xcfc9bb), 1.0)]);
    h.rooms.push(house::Room {
        kind: Kind::Bath,
        corner: [far[0], 30.34],
        along: [1.0, 0.0],
        into: [0.0, 1.0],
        wide: 3.3,
        deep: 3.66,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Bath,
        corner: [l - INNER, 30.34],
        along: [-1.0, 0.0],
        into: [0.0, 1.0],
        wide: 3.2,
        deep: 3.66,
        y,
    });
    h.lights.extend([
        ([CENTER, 8.7], 26.7, 5.5),
        ([1.7, 10.3], 26.7, 5.5),
        ([CENTER, 14.5], 29.6, 9.0),
        ([CENTER, 20.5], 29.6, 9.0),
        ([CENTER, 27.0], 26.7, 6.0),
        ([CENTER, 31.6], 26.7, 6.0),
        ([-8.5, 29.2], 26.7, 6.0),
        ([-10.4, 32.2], 26.7, 5.0),
        ([-6.9, 32.2], 26.7, 5.0),
    ]);
}

/// The kitchen wing: the kitchen beside the dining room, and a store below it with a door at the end of the wing.
fn wing(h: &mut House) {
    let [u0, v0, u1, v1] = KITCHEN;
    let y = FLOORS[0];
    let (tile, block) = (inside(C(0xe3e2d8), y), inside(C(0xc4c0b5), WING));
    let (upper, lower) = ([19.36, 22.6, y], [15.6, 19.36, WING]);
    let (small, slit) = ([1.0, 2.1], [1.1, 1.8]);
    h.wall(
        [[u0, v0], [u1 + 0.02, v0]],
        [OUT, tile],
        0.3,
        upper,
        &[
            ([-21.4, -20.4], small, Fill::Blinds(1)),
            ([-17.6, -16.6], small, Fill::Blinds(1)),
            ([-14.7, -13.7], small, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[u1 + 0.02, v1], [u0, v1]],
        [OUT, tile],
        0.3,
        upper,
        &[
            ([-21.7, -20.9], small, Fill::Blinds(1)),
            ([-19.7, -18.9], small, Fill::Blinds(1)),
            ([-13.9, -13.2], slit, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[u0, v1], [u0, v0]],
        [OUT, tile],
        0.3,
        upper,
        &[
            ([31.3, 32.3], small, Fill::Blinds(1)),
            ([26.9, 27.9], small, Fill::Blinds(1)),
        ],
    );
    h.wall([[u0, v0], [u1 + 0.02, v0]], [OUT, block], 0.3, lower, &[]);
    h.wall([[u1 + 0.02, v1], [u0, v1]], [OUT, block], 0.3, lower, &[]);
    let end = h.door("Kitchen wing", Mat::Trim, 0, true);
    h.wall(
        [[u0, v1], [u0, v0]],
        [OUT, block],
        0.3,
        lower,
        &[
            (way(32.4), [0.0, 2.1], end),
            ([29.0, 30.0], [0.9, 2.0], Fill::Blinds(1)),
        ],
    );
    let wall = [y - 0.1, 22.5, y];
    let store = h.door("Pantry", Mat::Trim, 0, true);
    h.wall(
        [[-18.5, v1 - 0.26], [-18.5, v0 + 0.26]],
        [tile, tile],
        INNER,
        wall,
        &[(way(28.9), DOOR, store)],
    );
    h.wall([[-18.4, 32.08], [-14.0, 32.08]], [tile, tile], INNER, wall, &[]);
    h.wall(
        [[-18.0, 32.08], [-13.9, 32.08]],
        [block, block],
        INNER,
        [WING - 0.1, 19.2, WING],
        &[],
    );
    h.rooms.push(house::Room {
        kind: Kind::Store,
        corner: [-18.5, 28.1],
        along: [0.0, 1.0],
        into: [-1.0, 0.0],
        wide: 5.3,
        deep: 3.8,
        y,
    });
    h.floors.extend([
        ([u0 + 0.1, v0 + 0.1, -18.3, v1 - 0.1], y, Mat::Cream),
        ([-18.3, v0 + 0.1, -14.0, 32.16], y, Mat::Cream),
        ([-13.98, v0 + 0.1, u1 + 0.1, v1 - 0.1], y, Mat::Cream),
        ([u0 + 0.1, v0 + 0.1, u1 + 0.02, v1 - 0.1], WING, Mat::Concrete),
    ]);
    h.ceilings.extend([
        ([u0 + 0.25, v0 + 0.25, u1 + 0.05, v1 - 0.25], 22.45),
        ([u0 + 0.25, v0 + 0.25, -18.3, v1 - 0.25], 19.17),
        ([-18.3, v0 + 0.25, -14.0, 32.1], 19.17),
        ([-14.0, v0 + 0.25, u1, v1 - 0.25], 19.17),
    ]);
    h.lights.extend([
        ([-15.6, 29.0], 22.0, 6.0),
        ([-20.4, 30.0], 22.0, 5.5),
        ([-16.0, 29.4], 18.8, 6.5),
        ([-20.6, 30.0], 18.8, 5.5),
        ([-15.8, 32.8], 21.9, 5.0),
    ]);
}

fn roofs(h: &mut House) {
    // The hips, with the wider middle part.
    let (e, top) = ([-12.95, 6.0, 5.65, 34.95], 32.55);
    let (v0, v1) = (14.0, 26.0);
    let (a, b) = ([CENTER + 0.05, top, v0], [CENTER + 0.05, top, v1]);
    let c = |u: f32, v: f32| [u, 29.0, v];
    h.slopes.extend([
        (
            [
                c(e[0], e[1]),
                c(e[2], e[1]),
                [a[0] + 0.01, top, v0],
                [a[0] - 0.01, top, v0],
            ],
            [false; 2],
        ),
        (
            [
                c(e[2], e[3]),
                c(e[0], e[3]),
                [a[0] - 0.01, top, v1],
                [a[0] + 0.01, top, v1],
            ],
            [false; 2],
        ),
        ([c(e[2], e[1]), c(e[2], e[3]), b, a], [false; 2]),
        ([c(e[0], e[3]), c(e[0], e[1]), a, b], [false; 2]),
        (
            [
                [-13.85, 29.0, 25.45],
                [-13.85, 29.0, 10.4],
                [-8.0, 30.92, 10.4],
                [-8.0, 30.92, 25.45],
            ],
            [true; 2],
        ),
        (
            [
                [6.55, 29.0, 10.4],
                [6.55, 29.0, 25.45],
                [0.7, 30.92, 25.45],
                [0.7, 30.92, 10.4],
            ],
            [true; 2],
        ),
        // The addition with the stair, the kitchen wing.
        (
            [
                [-1.0, 26.65, 37.4],
                [-8.3, 26.65, 37.4],
                [-8.3, 27.4, 34.38],
                [-1.0, 27.4, 34.38],
            ],
            [true; 2],
        ),
    ]);
    h.ridge(
        [-22.95, -12.42],
        [[25.8, 22.38], [30.55, 24.3], [34.12, 22.92]],
        [true, false],
    );
    h.gables.push((
        End::Left,
        KITCHEN[0],
        C(0xe6e6e0),
        vec![[26.1, 22.6], [33.8, 22.6], [33.8, 22.9], [30.55, 24.18], [26.1, 22.62]],
    ));
    h.tops.extend([
        ([LEFT, FRONT, RIGHT, BACK], 30.6),
        ([BAY[0], BAY[1], BAY[2], BAY[3]], 30.2),
        ([STAIR[0], STAIR[1], STAIR[2], STAIR[3]], 27.0),
        ([KITCHEN[0], KITCHEN[1], KITCHEN[2], KITCHEN[3]], 23.4),
        ([-12.7, 2.0, 5.5, 6.2], 28.9),
    ]);
}

/// The front steps, along `u`, with a block for an urn at each side.
const STEPS: [f32; 2] = [-7.5, 0.2];
const BLOCKS: [[f32; 4]; 2] = [[-8.9, 1.25, -7.5, 2.42], [0.2, 1.25, 1.6, 2.42]];
const DECK_FRONT: [f32; 4] = [-12.75, 2.3, 5.6, 6.32];
/// The wooden platform at the north side with its ramp, the covered way to Geico Cottage, and the iron stair behind that.
const PLATFORM: [f32; 4] = [5.6, 4.6, 10.0, 6.15];
const RAMP: [[f32; 2]; 2] = [[9.2, -1.2], [9.2, 4.65]];
const BREEZE: [f32; 4] = [5.0, 24.93, 11.46, 27.2];
const LANDING: [f32; 4] = [9.9, 27.1, 11.25, 28.3];
const IRON: [[f32; 2]; 2] = [[5.75, 27.75], [9.95, 27.75]];
/// The porch at the end of the kitchen wing.
const STOOP: [f32; 4] = [-25.0, 28.7, -22.5, 33.5];

fn site() -> &'static Site {
    &HOUSES[0].site
}

/// The rails, with what they are made of.
fn rails() -> Vec<([[f32; 3]; 2], Ink)> {
    let [low, high] = FLOORS;
    let p = PORCH;
    let ground = |[u, v]: [f32; 2]| map::ground(site().at(u, v));
    let (g, k) = (ground(RAMP[0]), ground(IRON[0]));
    let [u0, v0, u1, v1] = PLATFORM;
    vec![
        // The stair in room 9, and its well upstairs.
        ([[3.62, low, 8.85], [3.62, low + 0.55, 9.8]], WHITE),
        ([[3.62, low + 0.55, 9.72], [-1.3, high, 9.72]], WHITE),
        ([[-1.33, high, 9.76], [-1.33, high, 9.77]], WHITE),
        // At the top of the stair behind.
        ([[-3.6, high, 35.7], [-2.55, high, 35.7]], BLACK),
        ([[-2.53, high, 35.7], [-2.53, high, 35.8]], BLACK),
        // The platform and the ramp.
        ([[u0 + 0.1, p, v0 + 0.05], [8.45, p, v0 + 0.05]], DECK),
        ([[u1 - 0.05, p, v0], [u1 - 0.05, p, v1]], DECK),
        ([[u0 + 0.1, p, v1 - 0.05], [u1, p, v1 - 0.05]], DECK),
        ([[8.45, g, RAMP[0][1]], [8.45, p, v0]], DECK),
        ([[9.95, g, RAMP[0][1]], [9.95, p, v0]], DECK),
        // The covered way.
        ([[5.15, p, BREEZE[1] + 0.06], [11.25, p, BREEZE[1] + 0.06]], BLACK),
        ([[5.15, p, BREEZE[3] - 0.06], [9.85, p, BREEZE[3] - 0.06]], BLACK),
        ([[9.9, p, LANDING[3] - 0.05], [11.2, p, LANDING[3] - 0.05]], BLACK),
        ([[11.2, p, 27.2], [11.2, p, LANDING[3] - 0.05]], BLACK),
        ([[IRON[0][0], k, 27.28], [IRON[1][0], p, 27.28]], BLACK),
        ([[IRON[0][0], k, 28.22], [IRON[1][0], p, 28.22]], BLACK),
        // The rail of the front steps in the middle, and the end of the kitchen wing.
        (
            [[STOOP[0] + 0.1, WING - 0.02, 28.8], [STOOP[0] + 0.1, WING - 0.02, 32.0]],
            DECK,
        ),
        (
            [[STOOP[0] + 0.1, WING - 0.02, 28.8], [STOOP[2], WING - 0.02, 28.8]],
            DECK,
        ),
    ]
}

/// Posts of the covered way and of the porch at the kitchen: place, half the width, and from and to.
fn posts() -> Vec<([f32; 2], f32, [f32; 2], Ink)> {
    let mut all: Vec<_> = [5.9, 7.6, 9.35, 11.1]
        .iter()
        .flat_map(|&u| {
            [
                ([u, BREEZE[1] + 0.06], 0.07, [PORCH, 22.4], WHITE),
                ([u, BREEZE[3] - 0.06], 0.07, [PORCH, 22.4], WHITE),
            ]
        })
        .collect();
    all.extend([
        ([STOOP[0] + 0.1, 28.8], 0.06, [16.0, 19.2], DECK),
        ([STOOP[0] + 0.1, 33.4], 0.06, [16.0, 19.2], DECK),
    ]);
    all
}

pub fn build(m: &mut Model) {
    let s = site();
    let [low, high] = FLOORS;
    let floor = |m: &mut Model, r: [f32; 4], y: f32, mat: Mat| m.floor(area(s, r), y, 0.2, mat, Mat::Trim);
    let at = |[u, v]: [f32; 2]| s.at(u, v);
    let ground = |p: [f32; 2]| map::ground(at(p));
    floor(m, DECK_FRONT, PORCH, Mat::Concrete);
    for r in BLOCKS {
        floor(m, r, PORCH, Mat::Concrete);
    }
    let foot = [CENTER, 1.05];
    outdoors::steps(
        m,
        at(foot),
        at([CENTER, 2.34]),
        STEPS[1] - STEPS[0],
        [ground(foot), PORCH],
        Mat::Concrete,
    );
    floor(m, PLATFORM, PORCH, Mat::Bark);
    m.ramp(
        at(RAMP[0]),
        at(RAMP[1]),
        1.5,
        ground(RAMP[0]),
        PORCH,
        0.12,
        Mat::Bark,
        Mat::Bark,
    );
    floor(m, BREEZE, PORCH - 0.015, Mat::Concrete);
    floor(m, LANDING, PORCH, Mat::Charcoal);
    outdoors::steps_open(
        m,
        at(IRON[0]),
        at(IRON[1]),
        1.0,
        [ground(IRON[0]), PORCH],
        Mat::Charcoal,
    );
    floor(m, STOOP, WING - 0.02, Mat::Concrete);
    outdoors::steps_open(
        m,
        at([-6.85, 36.29]),
        at([-2.52, 36.29]),
        1.02,
        [low, high],
        Mat::Concrete,
    );
    outdoors::steps_open(
        m,
        at([-18.2, 32.82]),
        at([-13.98, 32.82]),
        1.2,
        [WING, low],
        Mat::Concrete,
    );
    for (u, v, y) in [
        (-10.0, 4.4, 26.6),
        (CENTER, 4.4, 26.6),
        (2.7, 4.4, 26.6),
        (8.0, 26.0, 22.0),
        (-23.8, 31.5, 18.9),
    ] {
        m.light(
            at([u, v]),
            y,
            if y > 24.0 { 60_000.0 } else { 12_000.0 },
            if y > 24.0 { 13.0 } else { 6.0 },
        );
    }
    // White rocking chairs on the porch.
    let out = s.at(0.0, -1.0) - s.at(0.0, 0.0);
    for u in [-10.9, -9.4, -7.9, -0.9, 0.5, 2.0, 3.3] {
        crate::city::world::furniture::chair(m, at([u, 5.35]), out, PORCH, Mat::Trim, Mat::Trim);
    }
}

type Thing = ([f32; 4], [f32; 2], Ink);

pub fn draw(s: &mut Scene) {
    let p = site();
    for (line, ink) in rails() {
        rail(
            s,
            p,
            ink,
            line,
            0.92,
            if matches!(ink, C(0x7d6c58)) { 0.2 } else { 0.15 },
        );
    }
    for ([u, v], half, y, ink) in posts() {
        cube_on(s, p, ink, [u - half, v - half, u + half, v + half], y);
    }
    portico(s);
    trim(s);
    top(s);
    behind(s);
}

fn portico(s: &mut Scene) {
    let p = site();
    let y = PORCH;
    // Six smooth columns on square feet. Their leaves were lost, and rings are left.
    for u in COLUMNS {
        let at = p.at(u, 2.76).to_array();
        cube_on(s, p, WHITE, [u - 0.46, 2.32, u + 0.46, 3.22], [y - 0.5, y + 0.12]);
        lathe(
            s,
            WHITE,
            at,
            &[
                (y + 0.12, 0.45),
                (y + 0.2, 0.46),
                (y + 0.28, 0.42),
                (y + 0.34, 0.39),
                (y + 3.0, 0.385),
                (y + 7.5, 0.33),
                (y + 7.56, 0.38),
                (y + 7.64, 0.38),
                (y + 7.7, 0.33),
                (y + 8.25, 0.33),
                (y + 8.32, 0.4),
                (y + 8.46, 0.43),
            ],
            20,
            0.0,
        );
        cube_on(s, p, WHITE, [u - 0.45, 2.31, u + 0.45, 3.21], [y + 8.46, 28.0]);
    }
    // The beam over them, and back to the wall at both ends, with teeth under the edge of the roof.
    for r in [
        [-12.45, 2.4, 5.05, 3.12],
        [-12.45, 3.12, -11.75, 6.18],
        [4.35, 3.12, 5.05, 6.18],
    ] {
        cube_on(s, p, WHITE, r, [28.0, 28.5]);
    }
    p.level(
        s,
        WHITE,
        &[[-12.4, 2.5], [5.0, 2.5], [5.0, 6.2], [-12.4, 6.2]],
        28.12,
        false,
    );
    cube_on(s, p, WHITE, [-12.6, 2.25, 5.2, 6.18], [28.5, 28.6]);
    cube_on(s, p, WHITE, [-12.95, 1.85, 5.65, 6.18], [28.6, 28.78]);
    p.slope(
        s,
        [C(0xecebe6), WHITE],
        &[
            [5.65, 28.8, 1.83],
            [-12.95, 28.8, 1.83],
            [-12.95, 29.06, 6.1],
            [5.65, 29.06, 6.1],
        ],
    );
    let f = p.facing(2.4);
    for i in 0..58 {
        let u = -12.35 + 0.3 * i as f32;
        slab(s, WHITE, f, [u, u + 0.15], [28.38, 28.5], [0.0, 0.12]);
    }
    for (f, a) in [(p.left(-12.45), -6.0f32), (p.right(5.05), 2.5)] {
        for i in 0..12 {
            let u = a + 0.3 * i as f32;
            slab(s, WHITE, f, [u, u + 0.15], [28.38, 28.5], [0.0, 0.12]);
        }
    }
    // Two pilasters at each end of the wall, with leaves at their heads.
    let f = p.facing(FRONT);
    for u in [LEFT + 0.38, LEFT + 1.2, RIGHT - 1.2, RIGHT - 0.38] {
        slab(s, WHITE, f, [u - 0.24, u + 0.24], [y, 27.1], [-0.01, 0.09]);
        slab(s, WHITE, f, [u - 0.3, u + 0.3], [y, y + 0.35], [-0.01, 0.13]);
        for (row, out) in [(0.0, 0.14), (0.3, 0.18)] {
            for k in -1..=1 {
                let x = u + 0.17 * k as f32;
                slab(
                    s,
                    C(0xf2f1ec),
                    f,
                    [x - 0.07, x + 0.07],
                    [27.12 + row, 27.4 + row],
                    [0.0, out],
                );
            }
        }
        for x in [u - 0.25, u + 0.25] {
            disc(s, C(0xd8d6ce), f, [x, 27.82], 0.1, 0.2);
        }
        slab(s, WHITE, f, [u - 0.22, u + 0.22], [27.1, 27.9], [-0.01, 0.115]);
        slab(s, WHITE, f, [u - 0.36, u + 0.36], [27.9, 28.1], [-0.01, 0.22]);
    }
    // Square pilasters and a heavy board round the door, two lanterns, and a plate.
    for u in [CENTER - 1.2, CENTER + 1.2] {
        slab(s, WHITE, f, [u - 0.17, u + 0.17], [y, y + 3.2], [-0.01, 0.12]);
        slab(s, WHITE, f, [u - 0.22, u + 0.22], [y + 2.95, y + 3.1], [-0.01, 0.17]);
        slab(
            s,
            BLACK,
            f,
            [
                u.mul_add(1.0, (u - CENTER).signum() * 0.42) - 0.09,
                u + (u - CENTER).signum() * 0.42 + 0.09,
            ],
            [y + 1.9, y + 2.35],
            [0.0, 0.2],
        );
    }
    slab(
        s,
        WHITE,
        f,
        [CENTER - 1.45, CENTER + 1.45],
        [y + 3.2, y + 3.48],
        [-0.01, 0.16],
    );
    slab(
        s,
        C(0x5c4a2c),
        f,
        [CENTER + 2.05, CENTER + 2.45],
        [y + 1.4, y + 1.7],
        [0.0, 0.03],
    );
    // The faces of the porch, and black urns on the blocks.
    let grey = C(0x9b9991);
    cube_on(
        s,
        p,
        grey,
        [DECK_FRONT[0] + 0.03, 2.33, DECK_FRONT[2] - 0.03, 6.18],
        [17.6, y - 0.18],
    );
    for [a, b, c, d] in BLOCKS {
        cube_on(s, p, grey, [a + 0.03, b + 0.03, c - 0.03, d], [17.6, y - 0.18]);
        let at = p.at((a + c) / 2.0, 1.85).to_array();
        lathe(
            s,
            BLACK,
            at,
            &[
                (y, 0.2),
                (y + 0.06, 0.2),
                (y + 0.12, 0.08),
                (y + 0.24, 0.08),
                (y + 0.4, 0.22),
                (y + 0.62, 0.28),
                (y + 0.66, 0.32),
            ],
            14,
            0.0,
        );
        outdoors::shrub(s, p.at((a + c) / 2.0, 1.85), 0.01, Mat::DarkLeaf);
        lathe(
            s,
            M(Mat::DarkLeaf),
            at,
            &[(y + 0.6, 0.24), (y + 0.85, 0.3), (y + 1.15, 0.05)],
            9,
            0.3,
        );
    }
    // Two thin rails on the steps.
    let low = map::ground(p.at(CENTER, 1.05));
    for u in [STEPS[0] + 0.05, STEPS[1] - 0.05] {
        let (a, b) = (p.p3(u, low + 0.85, 1.15), p.p3(u, y + 0.85, 2.3));
        beam(s, BLACK, a, b, [0.04, 0.04]);
        for q in [a, b] {
            cube(
                s,
                BLACK,
                [q.x - 0.015, q.x + 0.015],
                [q.y - 0.95, q.y],
                [q.z - 0.015, q.z + 0.015],
            );
        }
    }
}

/// The cornice all round, stones over and under the windows, and pipes for the rain.
fn trim(s: &mut Scene) {
    let p = site();
    let [b0, v0, b1, v1] = BAY;
    let round = [
        [[RIGHT, FRONT], [RIGHT, v0]],
        [[RIGHT, v0], [b1, v0]],
        [[b1, v0], [b1, v1]],
        [[b1, v1], [RIGHT, v1]],
        [[RIGHT, v1], [RIGHT, BACK]],
        [[RIGHT, BACK], [LEFT, BACK]],
        [[LEFT, BACK], [LEFT, v1]],
        [[LEFT, v1], [b0, v1]],
        [[b0, v1], [b0, v0]],
        [[b0, v0], [LEFT, v0]],
        [[LEFT, v0], [LEFT, FRONT]],
    ];
    for (i, [a, b]) in round.into_iter().enumerate() {
        let (f, half) = p.between(a, b);
        let more = 0.0013 * i as f32;
        let short = half < 0.6;
        for (y, out) in [([27.62, 27.72], 0.05), ([27.72, 27.95], 0.09)] {
            slab(s, BRICK, f, [-half, half], y, [-0.01, out + more]);
        }
        for (y, out) in [([27.95, 28.42], 0.05), ([28.42, 28.6], 0.2), ([28.6, 28.8], 0.46)] {
            // The boards go on round the corners that stand out.
            let ends = if short {
                [-half, half]
            } else {
                [-half - out + 0.004, half + out - 0.004]
            };
            slab(s, WHITE, f, ends, [y[0] + more, y[1] - more], [-0.01, out + more]);
        }
    }
    for run in &HOUSES[0].runs {
        if run.sides[0].floor.is_some() || run.thick[0] < 0.19 {
            continue;
        }
        let ink = if matches!(run.sides[0].wall, M(Mat::RedBrick)) {
            STONE
        } else {
            PAINTED.wall
        };
        for h in run.holes.iter().filter(|h| matches!(h.fill, Fill::Blinds(_))) {
            let ([a, b], [low, high]) = (h.at, h.y);
            slab(
                s,
                ink,
                run.front(),
                [a - 0.14, b + 0.14],
                [high + 0.08, high + 0.36],
                [-0.01, 0.035],
            );
            slab(
                s,
                ink,
                run.front(),
                [(a + b) / 2.0 - 0.1, (a + b) / 2.0 + 0.1],
                [high + 0.08, high + 0.42],
                [-0.01, 0.055],
            );
            slab(
                s,
                ink,
                run.front(),
                [a - 0.12, b + 0.12],
                [low - 0.2, low - 0.05],
                [-0.01, 0.07],
            );
        }
    }
    for (u, v) in [
        (RIGHT + 0.07, 10.75),
        (RIGHT + 0.07, 34.2),
        (LEFT - 0.07, 10.75),
        (b1 + 0.07, 24.6),
    ] {
        drum(s, WHITE, p.at(u, v).to_array(), (18.7, 0.05), (28.5, 0.05), 8, 0.0);
    }
}

/// The dormer, the chimneys, the skylight and the vents.
fn top(s: &mut Scene) {
    let p = site();
    let (a, b) = (CENTER - 0.75, CENTER + 1.05);
    cube_on(s, p, WHITE, [a, 7.6, b, 12.6], [29.4, 31.35]);
    let f = p.facing(7.6);
    for k in 0..2 {
        let u = a + 0.12 + 0.82 * k as f32;
        slab(s, C(0x232a2e), f, [u, u + 0.74], [30.35, 31.1], [0.0, 0.012]);
        for i in 1..3 {
            slab(
                s,
                WHITE,
                f,
                [u + 0.25 * i as f32 - 0.015, u + 0.25 * i as f32 + 0.015],
                [30.35, 31.1],
                [0.01, 0.025],
            );
        }
        slab(s, WHITE, f, [u, u + 0.74], [30.71, 30.74], [0.01, 0.026]);
    }
    cube_on(s, p, WHITE, [a - 0.3, 7.25, b + 0.3, 12.7], [31.35, 31.5]);
    p.hip(
        s,
        C(0x5d564f),
        [a - 0.32, 7.22, b + 0.32, 13.2],
        [a + 0.7, 8.4, b - 0.7, 13.1],
        [31.51, 31.95],
    );
    for ([u, v], high) in [
        ([-8.4, 11.0], 33.0),
        ([0.55, 11.7], 33.0),
        ([0.55, 24.4], 33.3),
        ([-3.0, 33.7], 32.2),
    ] {
        p.chimney(s, BRICK, [u, v], [0.5, 0.36], [29.0, high]);
    }
    // The skylight along the ridge.
    cube_on(
        s,
        p,
        C(0x4a4d50),
        [CENTER - 0.8, 16.4, CENTER + 0.9, 22.4],
        [32.0, 32.78],
    );
    for i in 0..5 {
        let v = 16.55 + 1.17 * i as f32;
        cube_on(
            s,
            p,
            C(0x9fb3bf),
            [CENTER - 0.7, v, CENTER + 0.8, v + 1.0],
            [32.78, 32.8],
        );
    }
    for (u, v) in [(-9.4, 21.0), (3.0, 20.0), (-6.8, 31.2)] {
        drum(
            s,
            C(0x6a665f),
            p.at(u, v).to_array(),
            (29.5, 0.05),
            (31.6, 0.05),
            8,
            0.0,
        );
    }
    drum(
        s,
        C(0x8d8a84),
        p.at(-3.2, 30.9).to_array(),
        (30.4, 0.22),
        (31.1, 0.22),
        12,
        0.0,
    );
}

/// The covered way, the kitchen wing with its awnings, and the machines beside it.
fn behind(s: &mut Scene) {
    let p = site();
    p.slope(
        s,
        [C(0x8e8b84), WHITE],
        &[
            [11.28, 22.42, 27.4],
            [5.12, 22.42, 27.4],
            [5.12, 22.66, 24.6],
            [11.28, 22.66, 24.6],
        ],
    );
    for v in [BREEZE[1] + 0.06, BREEZE[3] - 0.06] {
        cube_on(s, p, WHITE, [5.12, v - 0.06, 11.28, v + 0.06], [22.2, 22.44]);
        let f = p.facing(v - 0.05);
        for [a, b] in [[5.97, 7.53], [7.67, 9.28], [9.42, 11.03]] {
            for i in 0..10 {
                let (x, w) = (a + (b - a) * i as f32 / 10.0, (b - a) / 10.0);
                let t = (x + w / 2.0 - (a + b) / 2.0) / ((b - a) / 2.0);
                slab(s, WHITE, f, [x, x + w], [22.2 - 0.3 * t * t, 22.21], [-0.1, 0.0]);
            }
        }
    }
    cube_on(
        s,
        p,
        BROWN,
        [6.03, BREEZE[1] + 0.01, 11.27, BREEZE[1] + 0.2],
        [15.5, PORCH - 0.18],
    );
    // Small striped awnings over the windows of the wing, a white one over the door of the cellar, and two fans.
    let [u0, v0, _, v1] = KITCHEN;
    let mut awning = |f: Face, u: f32, half: f32, y: f32, ink: Ink| {
        let q = |x: f32, y: f32, d: f32| f.p(x, y, d);
        for (up, shade) in [(1.0, 1.0), (-1.0, 0.0)] {
            let c = [
                q(u - half, y, 0.6),
                q(u + half, y, 0.6),
                q(u + half, y + 0.42, 0.02),
                q(u - half, y + 0.42, 0.02),
            ]
            .map(|c| c - Vec3::Y * 0.02 * (1.0 - shade));
            sheet3(s, ink, &c, c[0] + Vec3::Y * 500.0 * up);
        }
        slab(s, ink, f, [u - half, u + half], [y - 0.14, y], [0.59, 0.6]);
        for i in 0..(half * 5.0) as usize {
            let x = u - half + 0.1 + 0.4 * i as f32;
            slab(s, C(0x8f9a94), f, [x, x + 0.2], [y - 0.14, y], [0.6, 0.606]);
        }
    };
    let pale = C(0xe2e3dc);
    for (f, list) in [
        (p.facing(v0), &[-20.9, -17.1, -14.2][..]),
        (p.behind(v1), &[21.3, 19.3]),
        (p.left(u0), &[-31.8, -27.4]),
    ] {
        for &u in list {
            awning(f, u, 0.68, 21.5, pale);
        }
    }
    awning(p.behind(BACK), 9.9, 0.8, 18.65, C(0xeeeeea));
    let f = p.left(u0);
    for u in [-30.6, -28.6] {
        ring(s, C(0xb9bcbc), f, [u, 21.7], 0.18, 0.34, [0.0, 0.2]);
        disc(s, BLACK, f, [u, 21.7], 0.2, 0.05);
    }
    slab(s, WHITE, f, [-29.9, -29.4], [21.4, 21.9], [0.0, 0.05]);
    let vent = p.left(u0 - 0.004);
    for i in 0..5 {
        slab(
            s,
            C(0xbdbdb6),
            vent,
            [-30.85, -30.25],
            [22.95 + 0.16 * i as f32, 23.05 + 0.16 * i as f32],
            [0.0, 0.04],
        );
    }
    // The low roof over the porch at the end.
    p.slope(
        s,
        [C(0x4c3f33), C(0x6f5c48)],
        &[
            [STOOP[0] - 0.3, 19.15, 33.8],
            [STOOP[0] - 0.3, 19.15, 28.4],
            [u0 - 0.02, 19.55, 28.4],
            [u0 - 0.02, 19.55, 33.8],
        ],
    );
    cube_on(s, p, DECK, [STOOP[0], 28.5, STOOP[0] + 0.2, 33.7], [18.95, 19.13]);
    cube_on(
        s,
        p,
        GREY,
        [STOOP[0] + 0.02, STOOP[1] + 0.02, u0, STOOP[3] - 0.02],
        [15.8, WING - 0.2],
    );
    // Machines that cool the house, in their yard at the south side.
    for (k, r) in COOLERS.into_iter().enumerate() {
        let y = map::ground(p.at(r[0], r[1]));
        let high = y + if k == 6 { 1.5 } else { 0.95 };
        cube_on(s, p, C(0x8f948f), r, [y - 0.1, high]);
        let c = p.at((r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0);
        drum(s, BLACK, c.to_array(), (high, 0.26), (high + 0.02, 0.26), 14, 0.0);
    }
}

pub const COOLERS: [[f32; 4]; 7] = [
    [-15.3, 16.0, -14.5, 16.8],
    [-15.3, 17.1, -14.5, 17.9],
    [-15.3, 20.5, -14.5, 21.3],
    [-15.3, 21.6, -14.5, 22.4],
    [-15.3, 22.7, -14.5, 23.5],
    [-16.0, 24.7, -15.3, 25.4],
    [-18.6, 24.3, -17.2, 25.5],
];
