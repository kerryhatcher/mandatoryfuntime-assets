//! The five cottages: Lions of about 1937, white, with a raised porch; Geico of about 1958, with a high porch and a cellar that opens
//! to the back; Baldwin of about 1963, with a carport and an addition behind; and the long ones, Anderson of about 1953 and McCommon
//! of about 1955. Their outlines and roofs are measured. The rooms follow the sketch plans, moved a little so that the walls between
//! them miss the windows in the photos.

use super::{house::INNER, *};
use runs::Kind::Plain;

const OUTER: f32 = 0.3;
const OUT: Side = Side {
    wall: BROWN,
    trim: WHITE,
    kind: Plain,
    floor: None,
};
const RED: Side = Side { wall: BRICK, ..OUT };
const PAINTED: Side = Side {
    wall: C(0xe4e3dd),
    trim: C(0xf0efe9),
    ..OUT
};
const VINYL: Side = Side {
    wall: C(0xe9e9e4),
    trim: C(0xf4f3ee),
    ..OUT
};

const fn inside(ink: Ink, y: f32) -> Side {
    Side {
        wall: ink,
        trim: C(0xf0ede2),
        kind: Plain,
        floor: Some(y),
    }
}

/// The floors of the cottages in that order, and of the cellar of Geico Cottage.
pub const LIONS: f32 = 19.95;
pub const GEICO: f32 = 19.4;
pub const BALDWIN: f32 = 18.55;
pub const ANDERSON: f32 = 17.05;
pub const MCCOMMON: f32 = 19.4;
pub const UNDER: f32 = 16.15;
pub const CELLAR: [f32; 4] = [-18.95, 8.22, 22.55, 14.2];

type Opening = ([f32; 2], [f32; 2], Fill);

/// Windows by their middles.
fn windows(at: &[f32], half: f32, y: [f32; 2], cols: usize) -> Vec<Opening> {
    at.iter()
        .map(|&u| ([u - half, u + half], y, Fill::Blinds(cols)))
        .collect()
}

/// Pairs of windows by their middles.
fn pairs(at: &[f32], y: [f32; 2]) -> Vec<Opening> {
    at.iter()
        .flat_map(|&u| {
            [
                ([u - 1.12, u - 0.2], y, Fill::Blinds(1)),
                ([u + 0.2, u + 1.12], y, Fill::Blinds(1)),
            ]
        })
        .collect()
}

const DOOR: [f32; 2] = [0.0, 2.1];
fn way(u: f32) -> [f32; 2] {
    [u - 0.5, u + 0.5]
}

pub fn lions() -> House {
    let mut h = House::new(-7117.0, 3850.0, 224.7, 17.6);
    let y = LIONS;
    let (room, hall) = (inside(CREAM, y), inside(C(0xe9e4d2), y));
    let (tall, low) = ([0.5, 2.7], [0.95, 2.2]);
    let main = [17.6, 24.35, y];
    let lean = [17.6, 22.55, y];
    // The front, with a fan light over its door and a light at each side.

    let front = h.door("Acorn Chime Cottage", Mat::Trim, 0, true);
    let mut holes = windows(&[-8.15, -5.9, 3.6, 6.85], 0.42, tall, 1);
    holes.extend([
        (way(-0.65), DOOR, front),
        ([-1.75, -1.43], [0.9, 2.05], Fill::Glass(1)),
        ([0.13, 0.45], [0.9, 2.05], Fill::Glass(1)),
    ]);
    h.wall([[-9.95, 3.2], [8.65, 3.2]], [PAINTED, room], OUTER, main, &holes);
    h.wall(
        [[8.65, 3.2], [8.65, 14.5]],
        [PAINTED, room],
        OUTER,
        lean,
        &[
            ([4.55, 5.35], [0.5, 2.45], Fill::Blinds(1)),
            ([8.1, 8.9], [0.6, 2.4], Fill::Blinds(1)),
            ([11.6, 12.4], [1.0, 2.1], Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[8.65, 14.5], [1.93, 14.5]],
        [PAINTED, room],
        OUTER,
        lean,
        &windows(&[3.05, 5.2, 7.3], 0.38, low, 1),
    );
    h.wall(
        [[-3.43, 14.5], [-9.95, 14.5]],
        [PAINTED, room],
        OUTER,
        lean,
        &windows(&[-4.3, -6.2], 0.38, low, 1),
    );
    h.wall(
        [[-9.95, 14.5], [-9.95, 3.2]],
        [PAINTED, room],
        OUTER,
        lean,
        &[
            ([12.1, 13.1], low, Fill::Blinds(2)),
            ([7.85, 8.65], [0.5, 2.45], Fill::Blinds(1)),
            ([4.7, 5.5], [0.5, 2.45], Fill::Blinds(1)),
        ],
    );
    // The ell.
    let ell = [17.6, 23.0, y];

    let side = h.door("Acorn Chime Cottage", Mat::Trim, 2, true);
    h.wall(
        [[1.95, 14.48], [1.95, 25.1]],
        [PAINTED, room],
        OUTER,
        ell,
        &windows(&[16.2, 18.6, 22.4], 0.42, low, 1),
    );
    h.wall(
        [[1.95, 25.1], [-3.45, 25.1]],
        [PAINTED, room],
        OUTER,
        ell,
        &windows(&[-2.2, 0.7], 0.42, low, 1),
    );
    h.wall(
        [[-3.45, 25.1], [-3.45, 14.48]],
        [PAINTED, room],
        OUTER,
        ell,
        &[
            (way(16.3), DOOR, side),
            ([18.4, 19.24], low, Fill::Blinds(1)),
            ([22.4, 23.24], low, Fill::Blinds(1)),
        ],
    );
    // The living room goes from the door to the back, with the hall at each side of it.
    let far = [y - 0.1, 22.85, y];
    let open = ([7.75, 9.35], [0.0, 2.2], Fill::Open);
    h.wall([[-3.47, 14.24], [-3.47, 3.46]], [hall, room], INNER, far, &[open]);
    h.wall([[1.83, 14.24], [1.83, 3.46]], [room, hall], INNER, far, &[open]);
    let office = h.door("Office", Mat::Trim, 0, true);
    h.wall(
        [[-3.19, 20.6], [1.69, 20.6]],
        [room, room],
        INNER,
        far,
        &[(way(-1.9), DOOR, office)],
    );
    let corner = h.door("Bedroom", Mat::Trim, 0, false);
    h.wall(
        [[-7.27, 14.24], [-7.27, 3.46]],
        [room, hall],
        INNER,
        far,
        &[(way(8.55), DOOR, corner)],
    );
    let closet = h.door("Closet", Mat::Trim, 0, true);
    h.wall(
        [[-9.69, 9.7], [-7.22, 9.7]],
        [room, room],
        INNER,
        far,
        &[(way(-8.6), DOOR, closet)],
    );
    let skins = [hall, room];
    let ends = [false; 2];
    let (front, back) = ([y, 22.85], [y, 22.4]);
    h.row(
        &Row {
            deep: false,
            after: false,
            hall: 7.4,
            far: 3.5,
            y: front,
            skins,
            ends,
        },
        &[(-7.2, -4.95, Kind::Bed, &[]), (-4.95, -3.4, Kind::Store, &[])],
    );
    h.row(
        &Row {
            deep: false,
            after: false,
            hall: 7.4,
            far: 3.5,
            y: front,
            skins,
            ends,
        },
        &[(1.9, 5.3, Kind::Store, &[]), (5.3, 8.42, Kind::Bed, &[])],
    );
    h.row(
        &Row {
            deep: false,
            after: true,
            hall: 9.7,
            far: 14.2,
            y: back,
            skins,
            ends,
        },
        &[(-7.2, -5.25, Kind::Bed, &[]), (-5.25, -3.4, Kind::Bed, &[])],
    );
    h.row(
        &Row {
            deep: false,
            after: true,
            hall: 9.7,
            far: 14.2,
            y: back,
            skins,
            ends,
        },
        &[
            (1.9, 4.2, Kind::Bed, &[]),
            (4.2, 6.25, Kind::Laundry, &[]),
            (6.25, 8.42, Kind::Bed, &[]),
        ],
    );
    let (x, z) = ([1.0, 0.0], [0.0, 1.0]);
    h.rooms.push(house::Room {
        kind: Kind::Bed,
        corner: [-7.27, 9.7],
        along: [0.0, -1.0],
        into: [-1.0, 0.0],
        wide: 6.2,
        deep: 2.38,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Living,
        corner: [-3.33, 10.2],
        along: x,
        into: z,
        wide: 5.1,
        deep: 10.3,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Office,
        corner: [-3.15, 20.74],
        along: x,
        into: z,
        wide: 4.8,
        deep: 4.06,
        y,
    });
    h.lights.extend([
        ([-8.5, 6.5], 22.4, 6.0),
        ([-8.5, 12.0], 21.9, 4.0),
        ([-0.8, 6.0], 22.4, 7.0),
        ([-0.8, 12.0], 22.4, 7.0),
        ([-0.8, 17.6], 22.4, 7.0),
        ([-0.8, 23.0], 22.4, 5.0),
        ([-5.3, 8.55], 22.0, 5.0),
        ([5.2, 8.55], 22.0, 6.0),
    ]);
    h.floors.extend([
        ([-9.85, 3.3, 8.55, 14.4], y, Mat::OakFloor),
        ([-3.35, 14.4, 1.85, 25.0], y, Mat::OakFloor),
    ]);
    h.ceilings.extend([
        ([-9.7, 3.45, -7.2, 14.25], 22.42),
        ([-7.2, 3.45, -3.4, 7.35], 22.8),
        ([1.9, 3.45, 8.4, 7.35], 22.8),
        ([-7.2, 7.3, -3.4, 14.25], 22.35),
        ([1.9, 7.3, 8.4, 14.25], 22.35),
        ([-3.4, 3.45, 1.9, 14.3], 22.8),
        ([-3.2, 14.25, 1.7, 24.85], 22.8),
    ]);
    // The main roof goes on over the back rooms with less slope, more so at the north side.
    let (u0, u1, peak) = (-10.27, 8.96, [5.86, 27.07]);
    h.slopes.push((
        [
            [u0, 24.31, 2.85],
            [u1, 24.31, 2.85],
            [u1, peak[1], peak[0]],
            [u0, peak[1], peak[0]],
        ],
        [true; 2],
    ));
    for (a, b, bend, eave, ends) in [
        (u0, -0.75, [8.81, 24.46], 23.12, [false, true]),
        (-0.75, u1, [9.65, 23.72], 22.66, [true, false]),
    ] {
        h.slopes.push((
            [
                [b, bend[1], bend[0]],
                [a, bend[1], bend[0]],
                [a, peak[1], peak[0]],
                [b, peak[1], peak[0]],
            ],
            ends,
        ));
        h.slopes.push((
            [
                [b, eave, 14.95],
                [a, eave, 14.95],
                [a, bend[1], bend[0]],
                [b, bend[1], bend[0]],
            ],
            ends,
        ));
    }
    h.slopes.push((
        [
            [-3.75, 23.1, 25.45],
            [-3.75, 23.1, 10.0],
            [-0.75, 26.2, 6.86],
            [-0.75, 26.2, 22.7],
        ],
        [false; 2],
    ));
    h.slopes.push((
        [
            [2.25, 23.1, 10.0],
            [2.25, 23.1, 25.45],
            [-0.75, 26.2, 22.7],
            [-0.75, 26.2, 6.86],
        ],
        [false; 2],
    ));
    h.slopes.push((
        [
            [2.25, 23.1, 25.45],
            [-3.75, 23.1, 25.45],
            [-0.76, 26.2, 22.7],
            [-0.74, 26.2, 22.7],
        ],
        [false; 2],
    ));
    h.jut([-3.4, 2.0], 2.85, [3.0, 5.8], [24.45, 27.05]);
    let side = |bend: [f32; 2], eave: f32| {
        vec![
            [3.2, 22.55],
            [14.5, 22.55],
            [14.5, eave],
            [bend[0], bend[1] - 0.12],
            [5.86, 26.95],
            [3.2, 24.5],
        ]
    };
    h.gables
        .push((End::Left, -9.95, PAINTED.wall, side([8.81, 24.46], 23.1)));
    h.gables
        .push((End::Right, 8.65, PAINTED.wall, side([9.65, 23.72], 22.64)));
    h.gables.push((
        End::Front,
        3.05,
        PAINTED.wall,
        vec![[-3.2, 24.3], [1.8, 24.3], [1.8, 24.5], [-0.7, 26.92], [-3.2, 24.5]],
    ));
    h.tops.extend([
        ([-9.95, 3.2, 8.65, 8.8], 25.7),
        ([-9.95, 8.8, 8.65, 14.5], 23.6),
        ([-3.45, 14.5, 1.95, 25.1], 24.4),
    ]);
    h
}

pub fn geico() -> House {
    let mut h = House::new(-7098.0, 3884.0, 224.7, 15.4);
    let y = GEICO;
    let (room, hall) = (inside(CREAM, y), inside(C(0xece6d0), y));
    let sash = [0.95, 2.25];
    let (front, upper) = ([17.6, 22.6, y], [y - 0.02, 22.6, y]);
    let black = Side {
        trim: C(0x2b2c2e),
        ..OUT
    };
    // Three planes at the front.
    h.wall(
        [[-19.2, 2.5], [-6.6, 2.5]],
        [OUT, room],
        OUTER,
        front,
        &windows(&[-17.4, -14.9, -11.2, -8.4], 0.44, sash, 1),
    );
    h.wall([[-6.6, 2.82], [-6.6, 1.95]], [OUT, room], OUTER, front, &[]);

    let main = h.door("Fern Whistle Cottage", Mat::Trim, 0, true);
    let mut holes = windows(&[-5.0, -1.4, 5.2, 8.6], 0.44, sash, 1);
    holes.push((way(1.9), DOOR, main));
    h.wall([[-6.6, 1.95], [11.3, 1.95]], [OUT, room], OUTER, front, &holes);
    h.wall([[11.3, 1.95], [11.3, 2.82]], [OUT, room], OUTER, front, &[]);
    h.wall(
        [[11.3, 2.5], [22.8, 2.5]],
        [OUT, room],
        OUTER,
        front,
        &windows(&[12.6, 15.0, 18.4, 21.0], 0.44, sash, 1),
    );

    let (north, south) = (
        h.door("Fern Whistle Cottage", Mat::Trim, 2, true),
        h.door("Breezeway", Mat::Trim, 2, true),
    );
    h.wall(
        [[22.8, 2.5], [22.8, 14.4]],
        [black, room],
        OUTER,
        upper,
        &[
            (way(8.6), DOOR, north),
            ([4.4, 5.3], sash, Fill::Blinds(1)),
            ([11.9, 12.8], sash, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[22.8, 14.4], [-19.2, 14.4]],
        [black, room],
        OUTER,
        upper,
        &windows(
            &[
                -16.6, -13.4, -9.6, -6.8, -3.6, 0.2, 2.3, 4.7, 8.4, 11.6, 14.5, 18.8, 21.2,
            ],
            0.42,
            sash,
            1,
        ),
    );
    h.wall(
        [[-19.2, 14.4], [-19.2, 2.5]],
        [black, room],
        OUTER,
        upper,
        &[(way(8.6), DOOR, south)],
    );
    // The cellar opens to the back, where the hill falls away.
    let low = [15.4, y - 0.02, UNDER];
    let block = inside(C(0xc9c5b8), UNDER);
    h.wall([[22.8, 2.5], [22.8, 14.4]], [OUT, block], OUTER, low, &[]);
    h.wall([[-19.2, 14.4], [-19.2, 2.5]], [OUT, block], OUTER, low, &[]);
    let mut holes = windows(&[-13.6, -11.2], 0.44, [0.95, 2.2], 1);
    holes.extend(windows(&[14.0, 16.6, 19.2, 21.6], 0.36, [2.12, 2.8], 1));
    let glass = h.door("Cellar", Mat::Charcoal, 4, true);
    holes.push((way(-17.4), DOOR, glass));
    for u in [-4.0, 1.0, 8.2] {
        let door = h.door("Cellar", Mat::Trim, 0, true);
        holes.push((way(u), DOOR, door));
    }
    h.wall([[22.8, 14.4], [-19.2, 14.4]], [OUT, block], OUTER, low, &holes);
    let under = [UNDER - 0.1, y - 0.22, UNDER];
    h.wall([[22.55, 8.2], [-18.95, 8.2]], [block, block], 0.2, under, &[]);
    for u in [-9.0, 5.0] {
        h.wall(
            [[u, 14.15], [u, 8.15]],
            [block, block],
            INNER,
            under,
            &[([10.4, 11.5], [0.0, 2.1], Fill::Open)],
        );
    }
    // The hall runs from end to end, with the living room open to it at two places.
    let skins = [hall, room];
    let walls = h.row(
        &Row {
            deep: false,
            after: false,
            hall: 7.35,
            far: 2.8,
            y: [y, 22.35],
            skins,
            ends: [false; 2],
        },
        &[
            (-18.97, -13.1, Kind::Bed, &[]),
            (-13.1, -6.5, Kind::Bed, &[]),
            (-6.5, 9.8, Kind::Living, &[-0.6, 7.0]),
            (9.8, 16.8, Kind::Bed, &[]),
            (16.8, 22.57, Kind::Bed, &[]),
        ],
    );
    let others = h.row(
        &Row {
            deep: false,
            after: true,
            hall: 9.85,
            far: 14.1,
            y: [y, 22.35],
            skins,
            ends: [false; 2],
        },
        &[
            (-18.97, -11.2, Kind::Bed, &[]),
            (-11.2, -1.7, Kind::Bed, &[]),
            (-1.7, 1.2, Kind::Bed, &[]),
            (1.2, 3.2, Kind::Bath, &[]),
            (3.2, 6.2, Kind::Office, &[]),
            (6.2, 9.9, Kind::Kitchen, &[]),
            (9.9, 16.8, Kind::Bed, &[]),
            (16.8, 22.57, Kind::Bed, &[]),
        ],
    );
    h.dado.extend([
        (walls[0], false, C(0xd9d0b8), 1.25),
        (others[0], false, C(0xd9d0b8), 1.25),
        (walls[0], true, C(0xe3dcc8), 1.2),
    ]);
    h.lights
        .extend([-15.0, -8.0, -1.0, 6.0, 13.0, 20.0].map(|u| ([u, 8.6], 21.9, 6.5)));
    h.lights
        .extend([-14.0, -4.0, 1.5, 9.0, 17.0].map(|u| ([u, 11.2], 18.7, 6.0)));
    h.floors.extend([
        ([-19.1, 2.6, -6.5, 14.3], y, Mat::OakFloor),
        ([-6.5, 2.05, 11.2, 14.3], y, Mat::OakFloor),
        ([11.2, 2.6, 22.7, 14.3], y, Mat::OakFloor),
        ([-19.05, 8.05, 22.65, 14.3], UNDER, Mat::Concrete),
    ]);
    h.ceilings.extend([
        ([-18.95, 2.75, 22.55, 14.15], 22.3),
        ([-6.35, 2.2, 11.05, 2.8], 22.3),
        ([-18.95, 8.15, 22.55, 14.15], 19.16),
    ]);
    h.ridge(
        [-19.5, -6.6],
        [[2.15, 22.57], [8.33, 25.67], [14.75, 22.51]],
        [true, false],
    );
    h.ridge([-6.9, 11.6], [[1.6, 22.63], [8.03, 25.84], [14.76, 22.53]], [true; 2]);
    h.ridge(
        [11.3, 23.2],
        [[2.15, 22.57], [8.33, 25.67], [14.75, 22.51]],
        [false, true],
    );
    h.jut([-3.3, 7.2], -2.5, [2.3, 6.7], [22.95, 25.13]);
    let end = || vec![[2.5, 22.6], [14.4, 22.6], [8.33, 25.53]];
    h.gables.push((End::Left, -19.2, BROWN, end()));
    h.gables.push((End::Right, 22.8, BROWN, end()));
    h.gables.push((
        End::Front,
        -2.25,
        WHITE,
        vec![
            [-2.95, 22.85],
            [6.85, 22.85],
            [6.85, 22.95],
            [1.95, 24.98],
            [-2.95, 22.95],
        ],
    ));
    h.tops.extend([
        ([-19.2, 2.5, 22.8, 14.4], 24.1),
        ([-3.2, -2.3, 7.1, 2.5], 23.9),
        ([-6.0, 14.4, 10.0, 16.9], 19.6),
    ]);
    h
}

pub fn baldwin() -> House {
    let mut h = House::new(-7053.0, 3922.0, 226.0, 16.2);
    let y = BALDWIN;
    let room = inside(CREAM, y);
    let hall = inside(C(0xe2dcc8), y);
    let sash = [0.9, 2.05];
    let main = [16.2, 20.95, y];
    let front = h.door("Baldwin Cottage", Mat::Trim, 0, true);
    let mut holes = windows(&[-9.9, 4.6], 0.5, sash, 1);
    holes.extend([
        (way(-2.0), DOOR, front),
        ([-5.9, -3.9], [0.75, 2.05], Fill::Glass(3)),
        ([-0.1, 1.9], [0.75, 2.05], Fill::Glass(3)),
    ]);
    h.wall([[-12.4, -5.9], [6.6, -5.9]], [RED, room], OUTER, main, &holes);
    h.wall([[6.6, -5.9], [6.6, -2.2]], [RED, room], OUTER, main, &[]);
    let office = h.door("Office", Mat::Trim, 2, true);
    h.wall(
        [[6.58, -2.2], [10.2, -2.2]],
        [RED, room],
        OUTER,
        main,
        &[(way(8.7), DOOR, office)],
    );
    h.wall(
        [[10.2, -2.2], [10.2, 3.6]],
        [RED, room],
        OUTER,
        main,
        &[([0.4, 1.3], sash, Fill::Blinds(1))],
    );
    h.wall(
        [[10.2, 3.6], [3.3, 3.6]],
        [RED, room],
        OUTER,
        main,
        &[([7.9, 8.8], sash, Fill::Blinds(1)), ([4.6, 5.5], sash, Fill::Blinds(1))],
    );
    h.wall(
        [[3.3, 3.6], [-1.7, 3.6]],
        [room, room],
        OUTER,
        main,
        &[([0.2, 1.6], [0.0, 2.1], Fill::Open)],
    );
    h.wall(
        [[-1.7, 3.6], [-12.4, 3.6]],
        [RED, room],
        OUTER,
        main,
        &[
            ([-3.4, -2.5], sash, Fill::Blinds(1)),
            ([-10.6, -9.7], sash, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[-12.4, 3.6], [-12.4, -5.9]],
        [RED, room],
        OUTER,
        main,
        &[
            ([1.2, 2.1], sash, Fill::Blinds(1)),
            ([-4.6, -3.7], sash, Fill::Blinds(1)),
        ],
    );
    let through = h.door("Office", Mat::Trim, 0, false);
    h.wall(
        [[6.3, 3.35], [6.3, -2.1]],
        [room, room],
        OUTER,
        [y - 0.1, 20.95, y],
        &[(way(0.9), DOOR, through)],
    );
    let skins = [hall, room];
    let inner = [y, 20.95];
    h.row(
        &Row {
            deep: false,
            after: false,
            hall: -2.1,
            far: -5.6,
            y: inner,
            skins,
            ends: [false; 2],
        },
        &[
            (-12.17, -7.9, Kind::Bed, &[]),
            (-7.9, -6.35, Kind::Store, &[]),
            (-6.35, 2.4, Kind::Open, &[]),
            (2.4, 6.37, Kind::Bed, &[]),
        ],
    );
    h.row(
        &Row {
            deep: false,
            after: true,
            hall: -0.55,
            far: 3.3,
            y: inner,
            skins,
            ends: [false; 2],
        },
        &[
            (-12.17, -7.2, Kind::Bed, &[]),
            (-7.2, -5.55, Kind::Bath, &[]),
            (-5.55, -3.9, Kind::Bath, &[]),
            (-3.9, 6.37, Kind::Open, &[]),
        ],
    );
    let (x, z) = ([1.0, 0.0], [0.0, 1.0]);
    h.rooms.push(house::Room {
        kind: Kind::Kitchen,
        corner: [-3.83, 3.3],
        along: x,
        into: [0.0, -1.0],
        wide: 3.6,
        deep: 3.8,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Office,
        corner: [6.6, -0.2],
        along: z,
        into: x,
        wide: 3.4,
        deep: 3.3,
        y,
    });
    // The addition behind, with its own hall. The way to it is the laundry.
    let white = [16.2, 21.0, y];
    let (tv, step) = (
        h.door("Baldwin Cottage", Mat::Trim, 2, true),
        h.door("Baldwin Cottage", Mat::Trim, 0, true),
    );
    h.wall([[3.5, 3.58], [3.5, 5.22]], [VINYL, room], OUTER, white, &[]);
    h.wall([[-1.9, 5.22], [-1.9, 3.58]], [VINYL, room], OUTER, white, &[]);
    h.wall([[3.5, 5.2], [3.9, 5.2]], [VINYL, room], OUTER, white, &[]);
    h.wall(
        [[-12.5, 5.2], [-1.9, 5.2]],
        [VINYL, room],
        OUTER,
        white,
        &windows(&[-9.5, -4.9], 0.42, sash, 1),
    );
    h.wall(
        [[-1.62, 5.2], [3.22, 5.2]],
        [room, room],
        OUTER,
        white,
        &[([0.3, 2.9], [0.0, 2.1], Fill::Open)],
    );
    h.wall(
        [[3.9, 5.2], [3.9, 13.2]],
        [VINYL, room],
        OUTER,
        white,
        &[(way(7.0), DOOR, tv), ([10.6, 11.5], sash, Fill::Blinds(1))],
    );
    h.wall(
        [[3.9, 13.2], [-12.5, 13.2]],
        [VINYL, room],
        OUTER,
        white,
        &[
            ([1.4, 2.3], sash, Fill::Blinds(1)),
            ([-2.4, -1.5], sash, Fill::Blinds(1)),
            (way(-4.6), DOOR, step),
            ([-10.6, -9.7], sash, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[-12.5, 13.2], [-12.5, 5.2]],
        [VINYL, room],
        OUTER,
        white,
        &[
            ([10.9, 11.8], sash, Fill::Blinds(1)),
            ([6.4, 7.3], sash, Fill::Blinds(1)),
        ],
    );
    let inner = [y, 21.0];
    h.row(
        &Row {
            deep: false,
            after: false,
            hall: 8.3,
            far: 5.5,
            y: inner,
            skins,
            ends: [false; 2],
        },
        &[
            (-12.27, -7.0, Kind::Bed, &[]),
            (-7.0, -3.4, Kind::Bed, &[]),
            (-3.4, -0.2, Kind::Bed, &[]),
            (-0.2, 3.67, Kind::Open, &[]),
        ],
    );
    h.row(
        &Row {
            deep: false,
            after: true,
            hall: 9.9,
            far: 12.9,
            y: inner,
            skins,
            ends: [false; 2],
        },
        &[
            (-12.27, -5.7, Kind::Bed, &[]),
            (-5.7, -3.5, Kind::Open, &[]),
            (-3.5, -0.2, Kind::Bed, &[]),
            (-0.2, 3.67, Kind::Open, &[]),
        ],
    );
    h.lights.extend([
        ([-9.0, -1.3], 20.5, 5.0),
        ([-4.5, -1.3], 20.5, 5.0),
        ([8.4, 0.7], 20.5, 5.0),
        ([0.8, 4.4], 20.5, 4.0),
        ([-9.0, 9.1], 20.5, 5.0),
        ([-3.0, 9.1], 20.5, 5.0),
        ([8.4, -4.2], 20.6, 5.0),
    ]);
    h.floors.extend([
        ([-12.3, -5.8, 6.5, 3.5], y, Mat::Cream),
        ([6.5, -2.1, 10.1, 3.5], y, Mat::Cream),
        ([-1.8, 3.5, 3.4, 5.3], y, Mat::Cream),
        ([-12.4, 5.3, 3.8, 13.1], y, Mat::Cream),
    ]);
    h.ceilings.extend([
        ([-12.15, -5.65, 6.35, 3.35], 20.9),
        ([6.5, -1.95, 9.95, 3.35], 20.9),
        ([-1.65, 3.35, 3.25, 5.4], 20.9),
        ([-12.25, 5.4, 3.65, 12.95], 20.9),
    ]);
    h.ridge([-12.8, 10.6], [[-6.3, 20.99], [-1.49, 22.6], [3.95, 20.87]], [true; 2]);
    h.ridge([-12.9, 4.3], [[4.82, 21.04], [9.3, 22.92], [13.6, 21.21]], [true; 2]);
    h.jut([-6.9, 2.85], -7.37, [-5.9, -1.5], [21.12, 22.66]);
    // The roof over the laundry runs into both.
    for (u0, u1) in [(-2.3, 0.8), (3.9, 0.8)] {
        let far = [7.5, -0.06];
        let slope = [
            [u0, 21.1, 5.0],
            [u0, 21.1, 3.5],
            [u1, 22.12, far[1]],
            [u1, 22.12, far[0]],
        ];
        h.slopes.push((
            if u0 < 0.0 {
                slope
            } else {
                [slope[1], slope[0], slope[3], slope[2]]
            },
            [false; 2],
        ));
    }
    let end = |v: [f32; 3], y: [f32; 2]| vec![[v[0], y[0]], [v[2], y[0]], [v[1], y[1]]];
    h.gables
        .push((End::Left, -12.4, BRICK, end([-5.9, -1.49, 3.6], [20.95, 22.46])));
    h.gables
        .push((End::Right, 10.2, WHITE, end([-5.9, -1.49, 3.6], [20.95, 22.46])));
    h.gables
        .push((End::Left, -12.5, VINYL.wall, end([5.2, 9.3, 13.2], [21.0, 22.78])));
    h.gables
        .push((End::Right, 3.9, VINYL.wall, end([5.2, 9.3, 13.2], [21.0, 22.78])));
    h.gables.push((
        End::Front,
        -7.2,
        WHITE,
        vec![[-6.7, 21.0], [2.65, 21.0], [2.65, 21.1], [-2.03, 22.52], [-6.7, 21.1]],
    ));
    h.tops.extend([
        ([-12.4, -5.9, 10.3, 3.6], 21.8),
        ([-6.8, -7.2, 2.7, -5.9], 21.7),
        ([-12.5, 5.2, 3.9, 13.2], 22.0),
        ([-1.9, 3.6, 3.5, 5.2], 21.7),
    ]);
    h
}

pub fn anderson() -> House {
    let mut h = House::new(-7008.0, 3950.0, 213.5, 14.9);
    let y = ANDERSON;
    let (block, wood) = (inside(C(0xddd8c6), y), inside(C(0xb58350), y));
    let sash = [0.85, 2.1];
    let main = [14.9, 19.55, y];
    let mut holes = pairs(&[-16.9, -12.65, -8.35, 3.15, 7.2, 10.95], sash);
    for u in [-4.0, -1.5] {
        let door = h.door("Anderson Cottage", Mat::Trim, 2, true);
        holes.push((way(u), DOOR, door));
    }
    h.wall([[-18.8, 1.6], [13.9, 1.6]], [RED, block], OUTER, main, &holes);
    h.wall([[13.9, 13.7], [-18.8, 13.7]], [RED, block], OUTER, main, &{
        let mut all = pairs(&[-16.3, 1.0], sash);
        all.extend(windows(&[-11.7, -7.3, 7.2, 11.75], 0.46, sash, 1));
        all
    });
    for (u, at) in [(-18.8, [0, 1]), (13.9, [1, 0])] {
        let ends = [[1.6, 4.1], [11.0, 13.7]];
        for v in ends {
            let line = [[u, v[at[1]]], [u, v[at[0]]]];
            h.wall(line, [RED, block], OUTER, main, &[]);
        }
    }
    // A room with boards on its walls at each end.
    let low = [14.9, 19.5, y];
    let (south, north) = (
        h.door("Anderson Cottage", Mat::Trim, 4, true),
        h.door("Anderson Cottage", Mat::Trim, 4, true),
    );
    h.wall(
        [[-24.0, 4.05], [-18.78, 4.05]],
        [RED, wood],
        OUTER,
        low,
        &windows(&[-21.4], 0.46, sash, 1),
    );
    h.wall(
        [[-18.78, 11.2], [-24.0, 11.2]],
        [RED, wood],
        OUTER,
        low,
        &windows(&[-21.4], 0.46, sash, 1),
    );
    h.wall(
        [[-24.0, 11.2], [-24.0, 4.05]],
        [RED, wood],
        OUTER,
        low,
        &[
            ([8.7, 9.6], sash, Fill::Blinds(1)),
            (way(7.6), DOOR, south),
            ([5.6, 6.5], sash, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[13.88, 4.05], [18.7, 4.05]],
        [RED, wood],
        OUTER,
        low,
        &windows(&[16.3], 0.46, sash, 1),
    );
    h.wall(
        [[18.7, 4.05], [18.7, 10.95]],
        [RED, wood],
        OUTER,
        low,
        &[
            ([5.3, 6.2], sash, Fill::Blinds(1)),
            (way(7.5), DOOR, north),
            ([8.8, 9.7], sash, Fill::Blinds(1)),
        ],
    );
    h.wall(
        [[18.7, 10.95], [13.88, 10.95]],
        [RED, wood],
        OUTER,
        low,
        &windows(&[16.3], 0.46, sash, 1),
    );
    let [f, b] = [5.3, 8.3];
    for (u, turn) in [(-18.78, false), (13.88 - INNER, true)] {
        // Those rooms are open to the hall.
        let line = [[u, 11.1], [u, 4.02]];
        h.wall(
            line,
            if turn { [block, wood] } else { [wood, block] },
            INNER,
            [y - 0.1, 19.5, y],
            &[([f + 0.1, b - 0.1], [0.0, 2.2], Fill::Open)],
        );
    }
    let skins = [block, block];
    let inner = [y, 19.5];
    h.row(
        &Row {
            deep: false,
            after: false,
            hall: f,
            far: 1.9,
            y: inner,
            skins,
            ends: [true; 2],
        },
        &[
            (-18.6, -14.8, Kind::Bed, &[]),
            (-14.8, -10.5, Kind::Bed, &[]),
            (-10.5, -5.2, Kind::Bed, &[]),
            (-5.2, 1.6, Kind::Open, &[]),
            (1.6, 9.1, Kind::Bed, &[]),
            (9.1, 13.7, Kind::Bed, &[]),
        ],
    );
    h.row(
        &Row {
            deep: false,
            after: true,
            hall: b,
            far: 13.4,
            y: inner,
            skins,
            ends: [true; 2],
        },
        &[
            (-18.6, -13.8, Kind::Bed, &[]),
            (-13.8, -9.5, Kind::Bed, &[]),
            (-9.5, -5.1, Kind::Bed, &[]),
            (-5.1, -2.8, Kind::Store, &[]),
            (-2.8, 4.8, Kind::Kitchen, &[]),
            (4.8, 9.6, Kind::Bed, &[]),
            (9.6, 13.7, Kind::Bed, &[]),
        ],
    );
    h.rooms.push(house::Room {
        kind: Kind::Living,
        corner: [-23.7, 4.35],
        along: [1.0, 0.0],
        into: [0.0, 1.0],
        wide: 4.9,
        deep: 6.5,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Living,
        corner: [13.95, 4.35],
        along: [1.0, 0.0],
        into: [0.0, 1.0],
        wide: 4.4,
        deep: 6.3,
        y,
    });
    h.lights
        .extend([-15.0, -9.0, -2.0, 4.5, 11.0].map(|u| ([u, 6.8], 19.0, 6.5)));
    h.lights.extend([([-21.3, 7.6], 19.0, 6.0), ([16.3, 7.5], 19.0, 6.0)]);
    h.floors.extend([
        ([-18.7, 1.7, 13.8, 13.6], y, Mat::Cream),
        ([-23.9, 4.15, -18.7, 11.1], y, Mat::Cream),
        ([13.8, 4.15, 18.6, 10.85], y, Mat::Cream),
    ]);
    h.ceilings.extend([
        ([-18.6, 1.85, 13.7, 13.45], 19.45),
        ([-23.75, 4.3, -18.75, 10.95], 19.44),
        ([13.85, 4.3, 18.45, 10.7], 19.44),
    ]);
    h.ridge([-19.25, 14.25], [[1.2, 19.62], [7.52, 22.52], [14.1, 19.51]], [true; 2]);
    h.jut([-5.5, -0.1], -0.75, [1.6, 4.4], [19.78, 21.08]);
    for (out, wall, v) in [(-24.45, -18.8, [3.6, 7.55, 11.65]), (19.1, 13.9, [3.65, 7.5, 11.35])] {
        let (low, high) = (19.6, 21.4);
        let near = if out < wall { out + 4.7 } else { out - 4.4 };
        let c = |u: f32, k: usize| [u, low, v[k]];
        let peak = |u: f32| [u, high, v[1]];
        if out < wall {
            h.slopes.extend([
                ([c(out, 0), c(wall, 0), peak(wall), peak(near)], [false; 2]),
                ([c(wall, 2), c(out, 2), peak(near), peak(wall)], [false; 2]),
                (
                    [
                        c(out, 2),
                        c(out, 0),
                        [near, high, v[1] - 0.01],
                        [near, high, v[1] + 0.01],
                    ],
                    [false; 2],
                ),
            ]);
        } else {
            h.slopes.extend([
                ([c(wall, 0), c(out, 0), peak(near), peak(wall)], [false; 2]),
                ([c(out, 2), c(wall, 2), peak(wall), peak(near)], [false; 2]),
                (
                    [
                        c(out, 0),
                        c(out, 2),
                        [near, high, v[1] + 0.01],
                        [near, high, v[1] - 0.01],
                    ],
                    [false; 2],
                ),
            ]);
        }
    }
    let end = || vec![[1.6, 19.55], [13.7, 19.55], [7.52, 22.38]];
    h.gables.push((End::Left, -18.8, BRICK, end()));
    h.gables.push((End::Right, 13.9, BRICK, end()));
    h.gables.push((
        End::Front,
        -0.6,
        WHITE,
        vec![
            [-5.3, 19.65],
            [-0.3, 19.65],
            [-0.3, 19.75],
            [-2.8, 20.95],
            [-5.3, 19.75],
        ],
    ));
    h.tops.extend([
        ([-18.8, 1.6, 13.9, 13.7], 21.0),
        ([-24.0, 4.05, -18.8, 11.2], 20.3),
        ([13.9, 4.05, 18.7, 10.95], 20.3),
        ([-5.3, -0.6, -0.3, 1.6], 20.3),
    ]);
    h
}

pub fn mccommon() -> House {
    let mut h = House::new(-6886.0, 3947.0, 117.5, 18.3);
    let y = MCCOMMON;
    let room = inside(C(0xe7dfc3), y);
    let sash = [0.85, 2.15];
    let main = [18.3, 21.9, y];
    let front = h.pair("McCommon Cottage", Mat::Trim, 0);
    let mut holes = pairs(&[-13.1, -8.4, -3.5, 1.4, 6.6], sash);
    holes.extend([([10.0, 11.8], DOOR, front), ([13.2, 13.9], [0.7, 2.1], Fill::Blinds(1))]);
    h.wall([[-16.3, -2.5], [14.8, -2.5]], [RED, room], OUTER, main, &holes);
    let rear = h.door("McCommon Cottage", Mat::Trim, 2, true);
    let mut holes = pairs(&[-13.6, -8.55, -3.8], sash);
    holes.extend(windows(&[1.5, 4.5, 13.4], 0.42, sash, 1));
    holes.push((way(11.3), DOOR, rear));
    h.wall([[14.8, 10.0], [-16.3, 10.0]], [RED, room], OUTER, main, &holes);
    for v in [[-2.5, -0.5], [7.4, 10.0]] {
        h.wall([[-16.3, v[1]], [-16.3, v[0]]], [RED, room], OUTER, main, &[]);
        h.wall([[14.8, v[0]], [14.8, v[1]]], [RED, room], OUTER, main, &[]);
    }
    let low = [18.3, 21.88, y];
    h.wall(
        [[-20.9, -0.75], [-16.28, -0.75]],
        [RED, room],
        OUTER,
        low,
        &pairs(&[-18.6], sash),
    );
    h.wall(
        [[-16.28, 7.4], [-20.9, 7.4]],
        [RED, room],
        OUTER,
        low,
        &windows(&[-18.0], 0.42, sash, 1),
    );
    h.wall(
        [[-20.9, 7.4], [-20.9, -0.75]],
        [RED, room],
        OUTER,
        low,
        &pairs(&[2.6], sash),
    );
    h.wall(
        [[14.78, -0.5], [21.2, -0.5]],
        [RED, room],
        OUTER,
        low,
        &pairs(&[18.0], sash),
    );
    h.wall(
        [[21.2, -0.5], [21.2, 7.8]],
        [RED, room],
        OUTER,
        low,
        &pairs(&[1.8, 5.6], sash),
    );
    h.wall(
        [[21.2, 7.8], [14.78, 7.8]],
        [RED, room],
        OUTER,
        low,
        &pairs(&[18.0], sash),
    );
    let [f, b] = [2.5, 5.0];
    let y3 = [y - 0.1, 21.88, y];
    // The hall ends at a bedroom at the left, and at the living room at the right.
    let last = h.door("Bedroom", Mat::Trim, 0, true);
    h.wall(
        [[-16.28, 7.5], [-16.28, -0.65]],
        [room, room],
        INNER,
        y3,
        &[(way(3.75), DOOR, last)],
    );
    h.wall(
        [[14.64, 7.7], [14.64, -0.6]],
        [room, room],
        INNER,
        y3,
        &[([2.8, 4.7], [0.0, 2.2], Fill::Open)],
    );
    let skins = [room, room];
    let inner = [y, 21.88];
    h.row(
        &Row {
            deep: false,
            after: false,
            hall: f,
            far: -2.2,
            y: inner,
            skins,
            ends: [true; 2],
        },
        &[
            (-16.09, -11.0, Kind::Office, &[]),
            (-11.0, -5.9, Kind::Bed, &[]),
            (-5.9, -1.0, Kind::Bed, &[]),
            (-1.0, 3.9, Kind::Bed, &[]),
            (3.9, 9.2, Kind::Office, &[]),
            (9.2, 14.59, Kind::Plain, &[10.9]),
        ],
    );
    h.row(
        &Row {
            deep: false,
            after: true,
            hall: b,
            far: 9.7,
            y: inner,
            skins,
            ends: [true; 2],
        },
        &[
            (-16.09, -10.9, Kind::Bed, &[]),
            (-10.9, -6.2, Kind::Bed, &[]),
            (-6.2, 0.1, Kind::Bed, &[]),
            (0.1, 2.85, Kind::Office, &[]),
            (2.85, 6.1, Kind::Store, &[]),
            (6.1, 9.0, Kind::Store, &[]),
            (9.0, 12.2, Kind::Plain, &[]),
            (12.2, 14.59, Kind::Kitchen, &[]),
        ],
    );
    h.rooms.push(house::Room {
        kind: Kind::Bed,
        corner: [-16.3, -0.45],
        along: [0.0, 1.0],
        into: [-1.0, 0.0],
        wide: 7.5,
        deep: 4.3,
        y,
    });
    h.rooms.push(house::Room {
        kind: Kind::Living,
        corner: [14.8, -0.2],
        along: [1.0, 0.0],
        into: [0.0, 1.0],
        wide: 6.1,
        deep: 7.7,
        y,
    });
    h.lights
        .extend([-13.0, -7.0, -1.0, 5.0, 11.0].map(|u| ([u, 3.75], 21.4, 6.5)));
    h.lights.extend([
        ([-18.5, 3.4], 21.4, 7.0),
        ([18.0, 1.8], 21.4, 6.0),
        ([18.0, 5.6], 21.4, 6.0),
    ]);
    h.floors.extend([
        ([-16.2, -2.4, 14.7, 9.9], y, Mat::Cream),
        ([-20.8, -0.65, -16.2, 7.3], y, Mat::Cream),
        ([14.7, -0.4, 21.1, 7.7], y, Mat::Cream),
    ]);
    h.ceilings.extend([
        ([-16.1, -2.25, 14.6, 9.75], 21.83),
        ([-20.65, -0.5, -16.2, 7.15], 21.82),
        ([14.7, -0.25, 20.95, 7.55], 21.82),
    ]);
    h.ridge(
        [-16.65, 15.15],
        [[-2.95, 21.94], [3.65, 24.70], [10.45, 21.85]],
        [true; 2],
    );
    h.ridge(
        [-21.3, -16.3],
        [[-1.15, 22.0], [3.35, 23.88], [7.85, 22.0]],
        [true, false],
    );
    h.ridge(
        [14.8, 21.62],
        [[-0.87, 21.9], [3.6, 23.75], [8.17, 21.92]],
        [false, true],
    );
    h.jut([8.7, 13.1], -3.3, [-2.4, -0.2], [22.12, 23.08]);
    let end = |v: [f32; 3], y: [f32; 2]| vec![[v[0], y[0]], [v[2], y[0]], [v[1], y[1]]];
    h.gables
        .push((End::Left, -16.3, BRICK, end([-2.5, 3.65, 10.0], [21.9, 24.56])));
    h.gables
        .push((End::Right, 14.8, BRICK, end([-2.5, 3.65, 10.0], [21.9, 24.56])));
    h.gables
        .push((End::Left, -20.9, BRICK, end([-0.75, 3.35, 7.4], [21.88, 23.74])));
    h.gables
        .push((End::Right, 21.2, BRICK, end([-0.5, 3.6, 7.8], [21.88, 23.61])));
    h.gables.push((
        End::Front,
        -3.15,
        WHITE,
        vec![[8.9, 22.0], [12.9, 22.0], [12.9, 22.1], [10.9, 22.95], [8.9, 22.1]],
    ));
    h.tops.extend([
        ([-16.3, -2.5, 14.8, 10.0], 23.3),
        ([-20.9, -0.75, -16.3, 7.4], 22.9),
        ([14.8, -0.5, 21.2, 7.8], 22.9),
    ]);
    h
}

type Porch = (usize, [f32; 4], f32, [f32; 2], [f32; 2]);
type Flight = (usize, [f32; 4], f32, [f32; 2], [f32; 2], f32);
type Posts = (usize, Vec<[f32; 2]>, f32, [f32; 2], Ink);

/// The porches that one goes up to: whose, its outline, its height, and its steps: from and to along `u`, and from and to along `v`.
const PORCHES: [Porch; 4] = [
    (1, [-4.25, 0.25, 2.95, 3.3], LIONS - 0.02, [-1.85, 0.55], [-1.3, 0.3]),
    (2, [-3.2, -2.3, 7.1, 2.05], GEICO - 0.02, [0.5, 3.3], [-3.3, -2.25]),
    (3, [-6.7, -7.25, 2.65, -5.8], BALDWIN - 0.02, [-3.1, -0.9], [-8.2, -7.2]),
    (4, [-5.2, -0.6, -0.4, 1.7], ANDERSON - 0.02, [-4.2, -1.4], [-1.3, -0.55]),
];

/// Small landings with a flight of steps: whose, the landing, its height, and the foot and the head of the steps, with how wide.
const STOOPS: [Flight; 6] = [
    (2, [22.7, 7.9, 24.4, 9.4], GEICO - 0.035, [23.7, 6.3], [23.7, 7.95], 1.2),
    (
        3,
        [-5.4, 13.1, -3.8, 14.4],
        BALDWIN - 0.02,
        [-0.7, 13.85],
        [-3.85, 13.85],
        1.0,
    ),
    (3, [3.8, 6.4, 5.0, 7.6], BALDWIN - 0.02, [7.0, 7.0], [4.95, 7.0], 1.1),
    (
        4,
        [-25.2, 6.9, -23.9, 8.3],
        ANDERSON - 0.02,
        [-24.55, 4.9],
        [-24.55, 6.95],
        1.1,
    ),
    (
        4,
        [18.6, 6.9, 19.7, 8.1],
        ANDERSON - 0.02,
        [20.3, 7.5],
        [19.65, 7.5],
        1.1,
    ),
    (
        5,
        [9.0, 9.9, 12.8, 11.8],
        MCCOMMON - 0.02,
        [13.7, 10.85],
        [12.75, 10.85],
        1.4,
    ),
];

/// The wooden ramps: whose, the deck, its height, the foot and the head of the ramp, and how wide.
const RAMPS: [Flight; 2] = [
    (
        1,
        [-5.4, 14.9, -3.35, 17.3],
        LIONS - 0.02,
        [-12.4, 16.5],
        [-5.35, 16.5],
        1.4,
    ),
    (
        3,
        [-7.9, -7.25, -6.71, -5.95],
        BALDWIN - 0.02,
        [-13.2, -6.6],
        [-7.85, -6.6],
        1.1,
    ),
];

fn site(k: usize) -> &'static Site {
    &HOUSES[k].site
}

/// The rails at the porches, the landings and the ramps: whose, from and to with heights, and whether they are of wood.
fn rails() -> Vec<(usize, [[f32; 3]; 2], bool)> {
    let mut all = Vec::new();
    let g = GEICO - 0.02;
    for u in [[-2.9, 0.4], [3.4, 6.8]] {
        all.push((2, [[u[0], g, -2.15], [u[1], g, -2.15]], false));
    }
    for u in [-3.05, 6.95] {
        all.push((2, [[u, g, -2.15], [u, g, 1.9]], false));
    }
    for (k, r, y, foot, head, wide) in STOOPS {
        let half = wide / 2.0 - 0.03;
        let low = map::ground(site(k).at(foot[0], foot[1]));
        let (along_v, wood) = (foot[0] == head[0], k == 3);
        for side in [-half, half] {
            let p = |q: [f32; 2], y: f32| {
                if along_v {
                    [q[0] + side, y, q[1]]
                } else {
                    [q[0], y, q[1] + side]
                }
            };
            all.push((k, [p(foot, low), p(head, y)], wood));
        }
        // Round the landing, where there is neither the house nor the steps.
        let [u0, v0, u1, v1] = [r[0] + 0.05, r[1] + 0.05, r[2] - 0.05, r[3] - 0.05];
        let edges = [
            [[u0, y, v0], [u1, y, v0]],
            [[u1, y, v0], [u1, y, v1]],
            [[u0, y, v1], [u1, y, v1]],
            [[u0, y, v0], [u0, y, v1]],
        ];
        let keep: &[usize] = match (k, foot[1] > 10.0) {
            (2, _) => &[1, 2],
            (3, true) => &[2, 3],
            (3, false) => &[0, 2],
            (4, _) if foot[0] < 0.0 => &[2, 3],
            (4, _) => &[0, 2],
            _ => &[2, 3],
        };
        all.extend(keep.iter().map(|&i| (k, edges[i], wood)));
    }
    for (k, r, y, foot, head, wide) in RAMPS {
        let low = map::ground(site(k).at(foot[0], foot[1]));
        for side in [-wide / 2.0 + 0.03, wide / 2.0 - 0.03] {
            all.push((k, [[foot[0], low, foot[1] + side], [head[0], y, head[1] + side]], true));
        }
        if k == 1 {
            all.push((k, [[r[0] + 0.05, y, r[3] - 0.05], [r[2] - 0.15, y, r[3] - 0.05]], true));
            all.push((
                k,
                [[r[0] + 0.05, y, r[1] + 0.05], [r[0] + 0.05, y, foot[1] - wide / 2.0]],
                true,
            ));
        } else {
            all.push((k, [[r[0] + 0.05, y, r[1] + 0.05], [r[2], y, r[1] + 0.05]], true));
        }
    }
    all
}

/// The columns and posts: whose, their places, half their width, and from and to.
fn posts() -> Vec<Posts> {
    vec![
        (
            1,
            vec![[-3.95, 0.5], [-1.95, 0.5], [0.65, 0.5], [2.65, 0.5]],
            0.17,
            [LIONS - 0.02, 22.85],
            WHITE,
        ),
        (
            2,
            vec![[-2.9, -2.1], [0.2, -2.1], [3.7, -2.1], [6.8, -2.1]],
            0.15,
            [GEICO - 0.02, 22.4],
            WHITE,
        ),
        (
            3,
            vec![[-6.5, -7.05], [-3.6, -7.05], [-0.4, -7.05], [2.45, -7.05], [10.3, -5.7]],
            0.06,
            [17.6, 20.95],
            WHITE,
        ),
        (
            4,
            vec![[-5.0, -0.45], [-3.75, -0.45], [-1.85, -0.45], [-0.6, -0.45]],
            0.07,
            [16.4, 19.7],
            WHITE,
        ),
        (4, vec![[-23.85, 13.8], [-19.4, 13.8]], 0.06, [15.2, 19.4], WHITE),
        (
            5,
            vec![[9.15, -3.15], [12.65, -3.15], [9.2, 11.7], [12.6, 11.7]],
            0.06,
            [18.8, 22.0],
            WHITE,
        ),
        (
            2,
            vec![[-5.8, 16.6], [-1.9, 16.6], [2.0, 16.6], [5.9, 16.6], [9.8, 16.6]],
            0.22,
            [15.7, 19.32],
            BROWN,
        ),
    ]
}

pub fn build(m: &mut Model) {
    for (k, r, y, [a, b], [foot, head]) in PORCHES {
        let mat = if k == 3 { Mat::RedPaver } else { Mat::Concrete };
        m.floor(area(site(k), r), y, 0.2, mat, Mat::Concrete);
        let u = (a + b) / 2.0;
        let low = map::ground(site(k).at(u, foot));
        outdoors::steps(m, site(k).at(u, foot), site(k).at(u, head), b - a, [low, y], mat);
        m.light(
            site(k).at(r[0] * 0.5 + r[2] * 0.5, (r[1] + r[3]) / 2.0),
            y + 2.3,
            9_000.0,
            7.0,
        );
    }
    for (k, r, y, foot, head, wide) in STOOPS {
        let mat = if k == 3 { Mat::Bark } else { Mat::Concrete };
        m.floor(area(site(k), r), y, 0.15, mat, mat);
        let low = map::ground(site(k).at(foot[0], foot[1]));
        outdoors::steps(
            m,
            site(k).at(foot[0], foot[1]),
            site(k).at(head[0], head[1]),
            wide,
            [low, y],
            mat,
        );
    }
    for (k, r, y, foot, head, wide) in RAMPS {
        m.floor(area(site(k), r), y, 0.12, Mat::Bark, Mat::Bark);
        let low = map::ground(site(k).at(foot[0], foot[1]));
        m.ramp(
            site(k).at(foot[0], foot[1]),
            site(k).at(head[0], head[1]),
            wide,
            low,
            y,
            0.12,
            Mat::Bark,
            Mat::Bark,
        );
    }
    // The names over the porches.

    for (k, name, u, v, y, pixel) in [
        (1, "Acorn Chime Cottage", -0.65, 0.3, 22.95, 0.022),
        (2, "Fern Whistle Cottage", 1.95, -2.27, 22.56, 0.02),
    ] {
        let p = site(k);
        m.sign(
            name,
            Mat::Charcoal,
            p.at(u, v),
            y,
            p.at(0.0, -1.0) - p.at(0.0, 0.0),
            pixel,
        );
    }
}

pub fn draw(s: &mut Scene) {
    for (k, line, wood) in rails() {
        rail(
            s,
            site(k),
            if wood { DECK } else { BLACK },
            line,
            0.92,
            if wood { 0.24 } else { 0.16 },
        );
    }
    for (k, at, half, y, ink) in posts() {
        for [u, v] in at {
            cube_on(s, site(k), ink, [u - half, v - half, u + half, v + half], y);
            if half > 0.1 && half < 0.2 {
                for (more, low, high) in [(0.05, y[0], y[0] + 0.14), (0.05, y[1] - 0.12, y[1])] {
                    cube_on(
                        s,
                        site(k),
                        ink,
                        [u - half - more, v - half - more, u + half + more, v + half + more],
                        [low, high],
                    );
                }
            }
        }
    }
    // The feet of the porches.
    for (k, [u0, v0, u1, v1], y, _, _) in PORCHES {
        let ink = [PAINTED.wall, BROWN, BRICK, C(0xb5b1a6)][k - 1];
        cube_on(
            s,
            site(k),
            ink,
            [u0 + 0.03, v0 + 0.03, u1 - 0.03, v1 - 0.2],
            [15.6, y - 0.12],
        );
    }
    for (k, [u0, v0, u1, v1], y, ..) in STOOPS {
        cube_on(
            s,
            site(k),
            if k == 3 { GREY } else { BRICK },
            [u0 + 0.03, v0 + 0.03, u1 - 0.03, v1 - 0.03],
            [15.0, y - 0.1],
        );
    }
    lions_porch(s);
    geico_porch(s);
    baldwin_front(s);
    long_ones(s);
}

fn lions_porch(s: &mut Scene) {
    let p = site(1);
    // A flat roof on a beam, with half columns at the wall.
    for (r, y) in [
        ([-4.15, 0.32, 2.85, 0.68], [22.85, 23.2]),
        ([-4.15, 0.68, -3.8, 3.22], [22.85, 23.2]),
        ([2.5, 0.68, 2.85, 3.22], [22.85, 23.2]),
    ] {
        cube_on(s, p, WHITE, r, y);
    }
    cube_on(s, p, WHITE, [-4.4, 0.05, 3.1, 3.18], [23.2, 23.3]);
    cube_on(s, p, C(0xb7b9b8), [-4.36, 0.09, 3.06, 3.18], [23.3, 23.34]);
    for u in [-3.95, 2.65] {
        cube_on(s, p, WHITE, [u - 0.17, 3.08, u + 0.17, 3.22], [LIONS - 0.02, 22.85]);
    }
    // The boards in the gable, and the fan over the door.
    let f = p.facing(3.05);
    for i in 0..13 {
        let y = 24.55 + 0.17 * i as f32;
        let half = (26.75 - y) / 0.963;
        if half > 0.12 {
            slab(s, WHITE, f, [-0.7 - half, -0.7 + half], [y, y + 0.1], [0.0, 0.05]);
        }
    }
    slab(s, WHITE, f, [-0.74, -0.66], [24.5, 26.7], [0.0, 0.06]);
    let f = p.facing(3.2);
    let rim = arch(-0.65, 0.5, 22.2, 0.5, 14);
    prism(s, C(0x34414a), f, &rim, [-0.02, 0.022]);
    for i in 1..6 {
        let a = i as f32 * std::f32::consts::PI / 6.0;
        bar(
            s,
            WHITE,
            f,
            [-0.65, 22.2],
            [-0.65 + 0.48 * a.cos(), 22.2 + 0.46 * a.sin()],
            0.025,
            [0.0, 0.035],
        );
    }
    for u in [-1.92, 0.62] {
        slab(s, BLACK, f, [u - 0.07, u + 0.07], [21.95, 22.2], [0.0, 0.12]);
    }
    slab(s, C(0x4f3a22), f, [-2.75, -2.25], [21.3, 21.75], [0.0, 0.03]);
}

fn geico_porch(s: &mut Scene) {
    let p = site(2);
    // Low arches between the columns, at the front and at both sides, under a white beam.
    let beam_y = [22.4, 22.88];
    for (f, ends) in [
        (p.facing(-2.24), [[-2.75, 0.05], [0.35, 3.55], [3.85, 6.65]].to_vec()),
        (p.left(-3.04), vec![[-1.8, 1.95]]),
        (p.right(6.94), vec![[-1.95, 1.8]]),
    ] {
        for [a, b] in ends {
            let count = 12;
            for i in 0..count {
                let (x, w) = (a + (b - a) * i as f32 / count as f32, (b - a) / count as f32);
                let t = (x + w / 2.0 - (a + b) / 2.0) / ((b - a) / 2.0);
                slab(s, WHITE, f, [x, x + w], [22.4 - 0.34 * t * t, 22.42], [-0.26, 0.0]);
            }
        }
    }
    cube_on(s, p, WHITE, [-3.05, -2.25, 6.95, -1.95], beam_y);
    for u in [[-3.05, -2.75], [6.65, 6.95]] {
        cube_on(s, p, WHITE, [u[0], -1.95, u[1], 1.97], beam_y);
    }
    p.level(
        s,
        WHITE,
        &[[-2.9, -2.1], [6.8, -2.1], [6.8, 1.95], [-2.9, 1.95]],
        22.6,
        false,
    );
    // The round window, and the arch over the door.
    let f = p.facing(-2.25);
    disc(s, C(0x3a444c), f, [1.95, 23.7], 0.42, 0.02);
    ring(s, BLACK, f, [1.95, 23.7], 0.4, 0.5, [0.0, 0.06]);
    for a in [0.0f32, 0.785, 1.571, 2.356] {
        bar(
            s,
            BLACK,
            f,
            [1.95 - 0.4 * a.cos(), 23.7 - 0.4 * a.sin()],
            [1.95 + 0.4 * a.cos(), 23.7 + 0.4 * a.sin()],
            0.03,
            [0.0, 0.04],
        );
    }
    let f = p.facing(1.95);
    prism(s, WHITE, f, &arch(1.9, 0.56, 21.5, 0.48, 14), [-0.01, 0.024]);
    // Black shutters at the front.
    for (v, list) in [
        (2.5, &[-17.4, -14.9, -11.2, -8.4, 12.6, 15.0, 18.4, 21.0][..]),
        (1.95, &[-5.0, -1.4, 5.2, 8.6]),
    ] {
        for &u in list {
            shutters(s, p.facing(v), C(0x232527), u, 0.52, [20.3, 21.7]);
        }
    }
    // The roof and the slab of the patio behind, and an awning over the north door.
    let slope = [
        [10.1, 19.4, 16.95],
        [-6.1, 19.4, 16.95],
        [-6.1, 19.9, 14.41],
        [10.1, 19.9, 14.41],
    ];
    p.slope(s, [C(0xd8d8d2), WHITE], &slope);
    cube_on(s, p, WHITE, [-6.1, 16.5, 10.1, 16.7], [19.12, 19.34]);
    p.slope(
        s,
        [C(0xc9cac6), WHITE],
        &[
            [24.3, 21.7, 7.7],
            [24.3, 21.7, 9.5],
            [22.82, 22.15, 9.5],
            [22.82, 22.15, 7.7],
        ],
    );
    // The bricks of the chimneys, and boards with gaps in the gables.
    for (u, v, top) in [(2.7, 11.2, 27.0), (-4.2, 9.9, 26.2), (8.8, 10.0, 26.2)] {
        p.chimney(
            s,
            BROWN,
            [u, v],
            if top > 26.5 { [0.55, 0.4] } else { [0.35, 0.3] },
            [24.0, top],
        );
    }
    for (f, turn) in [(p.left(-19.2), -1.0f32), (p.right(22.8), 1.0)] {
        louvre(s, f, 8.33 * turn, 24.1, 1.0);
    }
    for u in [-17.6, -14.0, -10.0, -5.0, 0.0, 6.0, 10.0, 14.0, 17.0, 20.6] {
        drum(
            s,
            C(0x6a665f),
            p.at(u, 11.6).to_array(),
            (23.6, 0.05),
            (24.4, 0.05),
            8,
            0.0,
        );
    }
}

/// Boards with gaps in a gable, narrower to the top.
fn louvre(s: &mut Scene, f: Face, u: f32, y: f32, tall: f32) {
    for i in 0..6 {
        let t = i as f32 / 6.0;
        let half = tall * 1.3 * (1.0 - t);
        slab(
            s,
            WHITE,
            f,
            [u - half, u + half],
            [y + tall * t, y + tall * t + tall * 0.12],
            [0.0, 0.05],
        );
    }
}

fn shutters(s: &mut Scene, f: Face, ink: Ink, u: f32, out: f32, [low, high]: [f32; 2]) {
    for x in [u - out - 0.36, u + out] {
        slab(s, ink, f, [x, x + 0.36], [low, high], [0.0, 0.035]);
        for i in 0..8 {
            let y = low + 0.08 + (high - low - 0.16) * i as f32 / 8.0;
            slab(s, ink, f, [x + 0.05, x + 0.31], [y, y + 0.04], [0.035, 0.05]);
        }
    }
}

fn baldwin_front(s: &mut Scene) {
    let p = site(3);
    let f = p.facing(-5.9);
    // White boards under and beside the wide windows, and white shutters at the others.
    for u in [[-6.35, -2.62], [-1.38, 2.35]] {
        slab(s, WHITE, f, u, [BALDWIN + 0.02, BALDWIN + 0.7], [0.0, 0.02]);
        for i in 0..3 {
            let a = u[0] + 0.25 + 1.15 * i as f32;
            slab(
                s,
                C(0xd9d7ce),
                f,
                [a, a + 0.95],
                [BALDWIN + 0.14, BALDWIN + 0.58],
                [0.02, 0.032],
            );
        }
    }
    for u in [-9.9, 4.6] {
        shutters(s, f, WHITE, u, 0.58, [BALDWIN + 0.86, BALDWIN + 2.09]);
    }
    cube_on(s, p, WHITE, [-6.7, -7.2, 2.65, -7.0], [20.85, 21.02]);
    p.level(
        s,
        WHITE,
        &[[-6.7, -7.1], [2.65, -7.1], [2.65, -5.9], [-6.7, -5.9]],
        20.93,
        false,
    );
    let g = p.facing(-7.2);
    disc(s, C(0xb9b7ae), g, [-2.03, 21.75], 0.26, 0.012);
    ring(s, WHITE, g, [-2.03, 21.75], 0.26, 0.32, [0.0, 0.04]);
    // The carport: a beam, and a ceiling.
    cube_on(s, p, WHITE, [6.62, -5.95, 10.4, -5.75], [20.78, 20.97]);
    cube_on(s, p, WHITE, [10.2, -5.75, 10.4, -2.2], [20.78, 20.97]);
    p.level(
        s,
        WHITE,
        &[[6.6, -6.2], [10.5, -6.2], [10.5, -2.2], [6.6, -2.2]],
        20.9,
        false,
    );
    // The addition: grey footing.
    for (f, u) in [
        (p.left(-12.5), [-13.2, -5.2]),
        (p.behind(13.2), [-3.9, 12.5]),
        (p.right(3.9), [5.2, 13.2]),
    ] {
        slab(s, GREY, f, u, [15.9, BALDWIN - 0.16], [-0.01, 0.02]);
    }
    for run in HOUSES[3]
        .runs
        .iter()
        .filter(|r| r.sides[0].floor.is_none() && matches!(r.sides[0].wall, C(0xe9e9e4)))
    {
        for i in 0..16 {
            let y = BALDWIN - 0.14 + 0.15 * i as f32;
            let taken = run
                .holes
                .iter()
                .filter(|h| h.y[0] - 0.1 < y && y < h.y[1] + 0.1)
                .map(|h| [h.at[0] - 0.08, h.at[1] + 0.08]);
            for u in runs::spans([0.02, run.length() - 0.02], taken) {
                slab(s, C(0xcfcfc8), run.front(), u, [y, y + 0.012], [0.0, 0.006]);
            }
        }
    }
    for (u, v) in [
        (-8.6, -0.6),
        (-3.8, -0.8),
        (-4.0, 1.0),
        (-1.4, -0.6),
        (-9.0, 9.2),
        (-4.9, 9.2),
        (-0.6, 9.2),
    ] {
        drum(
            s,
            C(0x8d8a84),
            p.at(u, v).to_array(),
            (22.0, 0.1),
            (23.15, 0.1),
            10,
            0.0,
        );
    }
}

fn long_ones(s: &mut Scene) {
    // Anderson Cottage: a white front in the porch, the chimney, two louvred dormers, and the roof over the back porch.
    let p = site(4);
    let f = p.facing(1.6);
    for u in [[-5.25, -4.6], [-3.4, -2.1], [-0.9, -0.35]] {
        slab(s, WHITE, f, u, [ANDERSON, 19.5], [0.0, 0.02]);
        let mut x = u[0] + 0.05;
        while x < u[1] - 0.05 {
            slab(s, C(0xd8d6cd), f, [x, x + 0.04], [ANDERSON, 19.5], [0.02, 0.034]);
            x += 0.3;
        }
    }
    slab(s, WHITE, f, [-5.25, -0.35], [19.2, 19.6], [0.0, 0.022]);
    cube_on(s, p, WHITE, [-5.3, -0.6, -0.3, -0.36], [19.45, 19.7]);
    p.level(
        s,
        WHITE,
        &[[-5.3, -0.5], [-0.3, -0.5], [-0.3, 1.6], [-5.3, 1.6]],
        19.56,
        false,
    );
    p.chimney(s, BRICK, [3.4, 9.4], [0.42, 0.42], [21.0, 24.2]);
    for u in [-6.9, 1.1] {
        cube_on(s, p, C(0x8d8a82), [u - 0.5, 8.6, u + 0.5, 11.2], [20.9, 22.3]);
        louvre(s, p.behind(11.2), -u, 21.2, 0.5);
        for (a, b) in [(u - 0.7, u), (u + 0.7, u)] {
            p.slope(
                s,
                [C(0x5d564f), WHITE],
                &[[a, 22.2, 8.2], [a, 22.2, 11.45], [b, 22.6, 11.45], [b, 22.6, 7.9]],
            );
        }
    }
    p.slope(
        s,
        [C(0xb9c4c8), C(0xcfd6d6)],
        &[
            [-19.2, 19.42, 13.95],
            [-24.4, 19.42, 13.95],
            [-24.4, 19.6, 11.22],
            [-19.2, 19.6, 11.22],
        ],
    );
    let deck = map::ground(p.at(-21.5, 12.5));
    cube_on(s, p, DECK, [-23.9, 11.22, -18.85, 13.9], [deck - 0.5, deck + 0.08]);
    // The small roof over the back door, on two posts.
    p.slope(
        s,
        [C(0x5d564f), WHITE],
        &[
            [9.0, 19.45, 15.9],
            [4.7, 19.45, 15.9],
            [5.6, 20.1, 13.8],
            [8.1, 20.1, 13.8],
        ],
    );
    // McCommon Cottage: pilasters at the entrance, the roof of the back porch, and the machines on its roof.
    let p = site(5);
    let f = p.facing(-2.5);
    for u in [[8.95, 9.75], [12.05, 12.85]] {
        slab(s, WHITE, f, u, [MCCOMMON - 0.2, 22.0], [0.0, 0.03]);
    }
    slab(s, WHITE, f, [8.95, 12.85], [MCCOMMON + 2.25, 22.0], [0.0, 0.032]);
    p.level(
        s,
        WHITE,
        &[[8.9, -3.2], [12.9, -3.2], [12.9, -2.5], [8.9, -2.5]],
        22.0,
        false,
    );
    p.slope(
        s,
        [C(0x5d564f), WHITE],
        &[
            [13.0, 21.75, 12.05],
            [8.8, 21.75, 12.05],
            [8.8, 22.2, 10.3],
            [13.0, 22.2, 10.3],
        ],
    );
    for (u, v) in [(-8.4, 6.0), (6.3, 6.0)] {
        cube_on(s, p, C(0xb9bab6), [u - 0.9, v - 0.6, u + 0.9, v + 0.6], [23.5, 24.7]);
        disc(s, BLACK, p.behind(v + 0.6), [-u, 24.3], 0.28, 0.02);
    }
    p.chimney(s, BRICK, [8.0, 6.2], [0.3, 0.3], [23.4, 24.8]);
    for (f, u, y) in [(p.left(-20.9), -3.35, 22.7), (p.right(21.2), 3.6, 22.6)] {
        louvre(s, f, u, y, 0.6);
    }
    let a = site(4);
    for (f, u) in [(a.left(-18.8), -7.52), (a.right(13.9), 7.52)] {
        louvre(s, f, u, 21.6, 0.45);
    }
}
