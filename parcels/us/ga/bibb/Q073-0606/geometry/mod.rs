// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
#![allow(dead_code)]
//! The post office at College Street and Washington Avenue, Macon, opened in the 1960s: a brick block of four storeys
//! behind six white columns, with a workroom and a loading dock at its back. A player can go into the two
//! public rooms on its south side, which the owner described. No plan or photo of any room was found.
//!
//! Places are in the building's own axes: `u` runs towards College Street and `v` towards Washington Avenue. What they
//! were measured from is in `docs/research/college-street-post-office.md`.

mod garage;
mod grounds;
mod inside;
mod portico;

use crate::{
    civic::{Frame, Model},
    masonry::Front,
    *,
};
pub(super) const FRAME: Frame = Frame {
    origin: Vec2::ZERO,
    u: Vec2::new(0.963_63, -0.267_238),
    v: Vec2::new(0.267_238, 0.963_63),
};

/// Where the old sorting case of The Lost Letter stands, at the lobby's east wall, and the way it faces.
pub fn case_place() -> (Vec3, Vec2) {
    let p = FRAME.at(inside::LOBBY[2] - 0.12, 161.5);
    (Vec3::new(p.x, inside::FLOOR, p.y), -FRAME.u)
}

/// The middle of the doors to the lobby, on the map, and the place before them that is so far aside.
pub fn lobby_doors(aside: f32) -> [Vec2; 2] {
    let (door, wall) = (SOUTH_DOORS[1], inside::LOBBY[3]);
    [FRAME.at(door, wall), FRAME.at(door + aside, wall + 2.6)]
}

/// Where the walls end, below the lowest ground.
const FOOT: f32 = 29.0;
/// The main block, its wall on College Street and the back of the space behind the columns.
const MAIN: [f32; 4] = [-1026.6, 81.6, FRONT, 153.8];
const FRONT: f32 = -1004.4;
const RECESS: f32 = -1007.6;
/// The front is 15 equal bays: four with windows at each end, and seven between the columns.
const BAY: f32 = (MAIN[3] - MAIN[1]) / 15.0;
/// The ends of the row of columns.
const LOGGIA: [f32; 2] = [MAIN[1] + 4.0 * BAY, MAIN[1] + 11.0 * BAY];
/// The top of the stone storey, the foot of the entablature, and the roof.
const STONE_TOP: f32 = 38.9;
const LINTEL: f32 = 50.2;
const ROOF: f32 = 51.74;
const ATTIC: [f32; 4] = [-1023.2, 100.5, -1007.2, 134.9];
/// The part of the attic that is open to the sky, with the cooling tower in it.
const WELL: [f32; 4] = [-1021.8, 126.3, -1008.6, 133.5];
const ATTIC_ROOF: f32 = 56.36;
const CUPOLA: [f32; 4] = [-1017.7, 115.3, -1012.9, 120.3];
const LOW: [f32; 4] = [-1071.9, 66.9, -1023.7, 166.3];
const WORKROOM: [f32; 4] = [-1068.0, 76.3, -1031.6, 151.5];
const LINK: [f32; 4] = [-1033.1, 105.9, -1026.5, 129.5];
const NORTH_WING: [f32; 4] = [-1024.7, 68.4, -1005.5, 81.7];
const SOUTH_WING: [f32; 4] = [-1025.1, 153.7, -1005.9, 166.8];
const DOCK: [f32; 4] = [-1082.3, 68.8, -1070.7, 167.0];
const DOCK_END: [f32; 4] = [-1079.7, 167.0, -1070.7, 177.0];
/// The feet and tops of the three rows of sash windows.
const ROWS: [(f32, f32); 3] = [(39.5, 41.45), (43.35, 45.3), (47.2, 49.15)];
/// The two doors on the south side.
const SOUTH_DOORS: [f32; 2] = [-1054.3, -1016.1];
/// The upper windows in the south end of the wing, and the windows in the ends of the main block.
const WING_WINDOWS: [f32; 5] = [-1021.95, -1018.65, -1015.35, -1012.05, -1008.75];
const END_WINDOWS: [f32; 5] = [-1024.1, -1020.0, -1015.9, -1011.8, -1007.7];

/// The ends of the ramp up to the dock, and the height of the dock.
const RAMP: [f32; 2] = [64.0, 70.0];
const DOCK_FLOOR: f32 = 33.15;
/// The posts of the rail along the ramp's open side.
const RAIL: [f32; 4] = [65.52, 67.0, 68.5, 69.97];

/// The height of the ramp at a place along it.
fn ramp(v: f32) -> f32 {
    let low = map::ground(FRAME.at(-1073.6, RAMP[0]));
    low + (DOCK_FLOOR - low) * (v - RAMP[0]) / (RAMP[1] - RAMP[0])
}

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    m.lights = inside::lights();
    let rect = |r: [f32; 4]| FRAME.rect(r);
    let (brick, white, grey) = (Mat::RedBrick, Mat::Trim, Mat::TowerWall);

    // The public rooms are in the south end of the low part, and in the wing beside it.
    m.solid(
        brick,
        rect([LOW[0], LOW[1], LOW[2], inside::NORTH]),
        FOOT,
        39.12,
    );
    m.solid(
        brick,
        rect([LOW[0], inside::NORTH, LOW[2], LOW[3]]),
        inside::CEILING,
        39.12,
    );
    m.show(grey, rect(LOW), 39.12, 39.15);
    // Two white bands, and a grey coping over them.
    m.course(white, &rect(LOW), 0.06, 0.2, 38.33, 38.66);
    m.course(white, &rect(LOW), 0.06, 0.2, 38.88, 39.1);
    m.course(Mat::PaintGrey, &rect(LOW), 0.09, 0.36, 39.1, 39.38);
    m.mass(brick, grey, white, rect(WORKROOM), 39.0, 40.73, 41.0);
    m.mass(brick, grey, white, rect(LINK), 39.0, 42.86, 43.1);
    for wing in [NORTH_WING, SOUTH_WING] {
        let south = wing == SOUTH_WING;
        m.mass(
            brick,
            grey,
            white,
            rect(wing),
            if south { inside::CEILING } else { FOOT },
            42.63,
            43.1,
        );
        m.course(white, &rect(wing), 0.12, 0.2, 38.36, 38.7);
        m.course(white, &rect(wing), 0.16, 0.2, 42.0, 42.6);
    }

    let [a, b, c, d] = SOUTH_WING;
    m.solid(
        brick,
        rect([a, b, c, inside::LOBBY[1]]),
        FOOT,
        inside::CEILING,
    );
    m.solid(
        brick,
        rect([inside::LOBBY[2], inside::LOBBY[1], c, d]),
        FOOT,
        inside::CEILING,
    );

    // The main block, with the space behind the columns left open.
    let [u0, v0, u1, v1] = MAIN;
    m.solid(brick, rect([u0, v0, RECESS, v1]), FOOT, ROOF);
    m.solid(brick, rect([RECESS, v0, u1, LOGGIA[0]]), FOOT, ROOF);
    m.solid(brick, rect([RECESS, LOGGIA[1], u1, v1]), FOOT, ROOF);
    m.solid(
        white,
        rect([RECESS, LOGGIA[0], u1, LOGGIA[1]]),
        LINTEL,
        ROOF,
    );
    m.show(grey, rect(MAIN), ROOF, ROOF + 0.03);
    m.course(white, &rect(MAIN), 0.22, 0.3, LINTEL, 51.3);
    m.course(white, &rect(MAIN), 0.6, 1.0, 51.3, 52.25);
    for i in 0..6 {
        let v = LOGGIA[0] + (i + 1) as f32 * BAY;
        m.solid(
            white,
            rect([u1 - 1.3, v - 0.55, u1, v + 0.55]),
            FOOT,
            LINTEL,
        );
        m.show(
            white,
            rect([u1 - 1.45, v - 0.7, u1 + 0.15, v + 0.7]),
            LINTEL - 0.5,
            LINTEL,
        );
    }
    m.solid(
        white,
        rect([RECESS, LOGGIA[0], u1 - 1.0, LOGGIA[1]]),
        STONE_TOP - 0.25,
        STONE_TOP,
    );
    m.floor(
        rect([RECESS, LOGGIA[0], u1, LOGGIA[1]]),
        34.1,
        0.4,
        Mat::Concrete,
        Mat::Concrete,
    );

    // The attic, in one part under its roof and thin walls round the open well.
    let [a0, b0, a1, b1] = ATTIC;
    let [w0, x0, w1, x1] = WELL;
    m.solid(brick, rect([a0, b0, a1, x0]), ROOF, ATTIC_ROOF);
    m.show(grey, rect([a0, b0, a1, x0]), ATTIC_ROOF, ATTIC_ROOF + 0.03);
    for wall in [[a0, x0, w0, b1], [w1, x0, a1, b1], [w0, x1, w1, b1]] {
        m.solid(brick, rect(wall), ROOF, 57.0);
    }
    m.course(white, &rect(ATTIC), 0.3, 0.7, 56.3, 57.5);
    for (u, v) in [(a0, b0), (a1, b0), (a1, b1), (a0, b1)] {
        m.show(
            white,
            rect([u - 0.35, v - 0.35, u + 0.35, v + 0.35]),
            57.5,
            58.1,
        );
    }
    m.show(
        Mat::PaintGrey,
        rect([-1018.7, 127.4, -1014.9, 133.0]),
        ROOF,
        57.2,
    );

    let [c0, d0, c1, d1] = CUPOLA;
    m.show(white, rect(CUPOLA), ATTIC_ROOF, 58.0);
    m.show(
        white,
        rect([c0 + 0.45, d0 + 0.45, c1 - 0.45, d1 - 0.45]),
        58.0,
        62.7,
    );
    m.show(
        white,
        rect([c0 + 0.2, d0 + 0.2, c1 - 0.2, d1 - 0.2]),
        62.7,
        63.3,
    );
    m.show(white, rect(CUPOLA), 63.3, 63.9);
    for (u, v) in [0.3, 1.75, 3.2, 4.5].into_iter().flat_map(|a| {
        [
            (c0 + a, d0 + 0.3),
            (c0 + a, d1 - 0.3),
            (c0 + 0.3, d0 + a),
            (c1 - 0.3, d0 + a),
        ]
    }) {
        m.show(
            white,
            rect([u - 0.22, v - 0.22, u + 0.22, v + 0.22]),
            63.9,
            64.25,
        );
    }

    // Machines on the roofs, by the lidar: the aerial photo leans by some 5 m up there.
    const MACHINES: [[f32; 3]; 10] = [
        [-1018.1, 91.5, ROOF],
        [-1012.4, 91.4, ROOF],
        [-1015.3, 97.0, ROOF],
        [-1034.2, 120.0, 40.73],
        [-1035.0, 124.4, 40.73],
        [-1064.2, 89.4, 40.73],
        [-1064.6, 123.4, 40.73],
        [-1062.7, 146.9, 40.73],
        [-1042.4, 146.4, 40.73],
        [-1034.9, 140.9, 40.73],
    ];
    for [u, v, y] in MACHINES {
        m.show(
            Mat::PaintGrey,
            rect([u - 0.75, v - 1.0, u + 0.75, v + 1.0]),
            y,
            y + 1.4,
        );
    }

    // The loading dock.
    for plan in [DOCK, DOCK_END] {
        m.solid(white, rect(plan), 36.8, 37.22);
        m.show(Mat::Roof, rect(plan), 37.22, 37.26);
    }
    for i in 0..13 {
        m.solid(
            Mat::Steel,
            rect([
                -1081.8,
                69.4 + i as f32 * 8.0,
                -1081.5,
                69.7 + i as f32 * 8.0,
            ]),
            FOOT,
            36.8,
        );
    }
    m.solid(
        Mat::Concrete,
        rect([-1075.4, 70.0, -1071.9, 160.0]),
        FOOT,
        33.1,
    );
    m.floor(
        rect([-1075.4, 70.0, -1071.9, 160.0]),
        33.15,
        0.05,
        Mat::Concrete,
        Mat::Concrete,
    );
    let (foot, head) = (FRAME.at(-1073.6, RAMP[0]), FRAME.at(-1073.6, RAMP[1]));
    let low = ramp(RAMP[0]);
    m.ramp(
        foot,
        head,
        3.4,
        low,
        DOCK_FLOOR,
        0.3,
        Mat::Concrete,
        Mat::Concrete,
    );
    // The posts of the rail beside it.
    for v in RAIL {
        m.solid(
            Mat::Steel,
            rect([-1075.36, v - 0.03, -1075.29, v + 0.03]),
            low - 0.1,
            ramp(v) + 0.9,
        );
    }
    // The brick end of the dock, between a foot and a beam of concrete, with a pier at its corner.
    m.solid(
        Mat::Concrete,
        rect([-1071.92, 166.3, -1071.38, 176.5]),
        FOOT,
        33.6,
    );
    m.solid(brick, rect([-1071.9, 166.3, -1071.4, 176.5]), 33.6, 36.2);
    m.solid(
        Mat::Concrete,
        rect([-1071.92, 166.3, -1071.38, 176.5]),
        36.2,
        36.8,
    );
    m.solid(
        Mat::Concrete,
        rect([-1072.0, 176.5, -1071.3, 177.0]),
        FOOT,
        36.8,
    );

    portico::build(&mut m);
    inside::build(&mut m);
    grounds::build(&mut m);
    m
});

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let parts = [
        (LOW, 39.35),
        (WORKROOM, 41.0),
        (LINK, 43.1),
        (NORTH_WING, 43.1),
        (SOUTH_WING, 43.1),
        (MAIN, 52.25),
        (ATTIC, 57.5),
        (CUPOLA, 63.9),
        (DOCK, 37.26),
        (DOCK_END, 37.26),
    ];
    parts.map(|(plan, top)| (FRAME.rect(plan), top)).to_vec()
}

/// The middle of a bay of the front, counted from the north.
fn bay(i: usize) -> f32 {
    MAIN[1] + (i as f32 + 0.5) * BAY
}

fn contents(s: &mut Scene) {
    MODEL.draw(s);
    for up in [0.45, 0.88] {
        let end = |v: f32| {
            let p = FRAME.at(-1075.325, v);
            Vec3::new(p.x, ramp(v) + up, p.y)
        };
        let (a, b) = (end(RAIL[0]), end(RAIL[3]));
        let along = (b - a).normalize();
        s.mat(Mat::Steel).tilted_block(
            (a + b) / 2.0,
            along,
            (Vec3::Y - along * along.y).normalize(),
            Vec3::new(a.distance(b), 0.06, 0.05),
        );
    }
    let window = |s: &mut Scene, front: Front, along: f32, heights: (f32, f32)| {
        s.sash(
            front,
            along,
            heights,
            1.25,
            (4, 4),
            Mat::PaintGrey,
            Mat::Trim,
        )
    };

    // College Street, outside the columns: brick piers with white caps between the windows, on a stone storey.
    let front = Front::at_u(&FRAME, FRONT, true);
    for (i, end) in [[0, 4], [11, 15]]
        .into_iter()
        .flat_map(|end| (end[0]..end[1]).map(move |i| (i, end)))
    {
        for heights in ROWS {
            window(s, front, bay(i), heights);
        }
        if i > end[0] {
            let edge = bay(i) - BAY / 2.0;
            s.on_front(
                Mat::RedBrick,
                front,
                edge,
                (STONE_TOP, LINTEL - 0.45),
                0.9,
                0.0,
                0.14,
            );
            s.on_front(
                Mat::Trim,
                front,
                edge,
                (LINTEL - 0.45, LINTEL),
                1.15,
                0.0,
                0.26,
            );
        }
        s.on_front(Mat::Stone, front, bay(i), (FOOT, STONE_TOP), BAY, 0.0, 0.12);
        s.on_front(Mat::Glass, front, bay(i), (35.0, 37.8), 0.8, 0.12, 0.04);
    }
    for middle in [(MAIN[1] + LOGGIA[0]) / 2.0, (MAIN[3] + LOGGIA[1]) / 2.0] {
        s.on_front(
            Mat::Trim,
            front,
            middle,
            (STONE_TOP, STONE_TOP + 0.3),
            4.0 * BAY,
            0.0,
            0.2,
        );
    }

    // Behind the columns.
    let back = Front::at_u(&FRAME, RECESS, true);
    s.on_front(
        Mat::Stone,
        back,
        (LOGGIA[0] + LOGGIA[1]) / 2.0,
        (FOOT, STONE_TOP - 0.25),
        7.0 * BAY,
        0.0,
        0.08,
    );
    for i in 4..11 {
        let v = bay(i);
        if i > 4 {
            s.on_front(
                Mat::RedBrick,
                back,
                v - BAY / 2.0,
                (STONE_TOP, LINTEL - 0.5),
                1.0,
                0.0,
                0.2,
            );
            s.on_front(
                Mat::Trim,
                back,
                v - BAY / 2.0,
                (LINTEL - 0.5, LINTEL),
                1.25,
                0.0,
                0.32,
            );
        }
        // The photo shows windows in the northern bays only.
        if i < 8 {
            for heights in ROWS {
                window(s, back, v, heights);
            }
            let rail = |s: &mut Scene, along: f32, heights: (f32, f32), wide: f32| {
                s.on_front(Mat::Metal, back, along, heights, wide, 1.9, 0.05)
            };
            rail(s, v, (39.8, 39.87), 2.4);
            for k in 0..9 {
                rail(s, v - 1.2 + k as f32 * 0.3, (STONE_TOP, 39.8), 0.04);
            }
        }
        match i {
            4 | 6 | 8 => {
                s.on_front(Mat::Charcoal, back, v, (34.1, 36.9), 2.2, 0.08, 0.06);
                s.glazing(
                    back.face,
                    back.aside(v),
                    (34.2, 36.8),
                    2.0,
                    (2, 2),
                    Mat::Metal,
                );
                for side in [-0.5, 0.5] {
                    s.on_front(Mat::Glass, back, v + side, (34.2, 36.7), 0.86, 0.14, 0.03);
                }
            }
            5 | 7 => s.on_front(Mat::Glass, back, v, (35.0, 37.4), 0.8, 0.08, 0.04),
            _ => {}
        }
    }

    // The ends and the back of the main block, above the low roofs.
    for v in [MAIN[1], MAIN[3]] {
        let end = Front::at_v(&FRAME, v, v == MAIN[3]);
        for u in END_WINDOWS {
            for heights in [ROWS[1], ROWS[2]] {
                window(s, end, u, heights);
            }
        }
        for pair in END_WINDOWS.windows(2) {
            pier(s, end, (pair[0] + pair[1]) / 2.0, 43.2);
        }
    }
    let west = Front::at_u(&FRAME, MAIN[0], false);
    for (i, heights) in (0..15).flat_map(|i| [ROWS[1], ROWS[2]].map(|row| (i, row))) {
        window(s, west, bay(i), heights);
    }
    for i in 1..15 {
        pier(s, west, bay(i) - BAY / 2.0, 41.2);
    }

    // The attic and the cupola.
    let attic = [
        (Front::at_u(&FRAME, ATTIC[2], true), 1, 3, true),
        (Front::at_u(&FRAME, ATTIC[0], false), 1, 3, true),
        (Front::at_v(&FRAME, ATTIC[1], false), 0, 2, false),
        (Front::at_v(&FRAME, ATTIC[3], true), 0, 2, false),
    ];
    for (front, low, high, long) in attic {
        let count = if long { 7 } else { 3 };
        for i in 0..count {
            window(
                s,
                front,
                ATTIC[low] + (i as f32 + 0.5) * (ATTIC[high] - ATTIC[low]) / count as f32,
                (53.0, 54.8),
            );
        }
    }
    let [c0, d0, c1, d1] = CUPOLA;
    let (across, along) = ((c0 + c1) / 2.0, (d0 + d1) / 2.0);
    for (front, middle) in [
        (Front::at_u(&FRAME, c1 - 0.45, true), along),
        (Front::at_u(&FRAME, c0 + 0.45, false), along),
        (Front::at_v(&FRAME, d0 + 0.45, false), across),
        (Front::at_v(&FRAME, d1 - 0.45, true), across),
    ] {
        s.on_front(Mat::Charcoal, front, middle, (59.0, 61.9), 1.5, 0.0, 0.04);
        for side in [-1.45, 1.45] {
            s.on_front(
                Mat::Trim,
                front,
                middle + side,
                (58.0, 62.7),
                0.5,
                0.0,
                0.15,
            );
        }
    }

    // The wings, and the long low wall of the workroom.
    for wing in [NORTH_WING, SOUTH_WING] {
        let south = wing == SOUTH_WING;
        for heights in [(34.7, 36.9), (39.9, 41.6)] {
            for i in 0..4 {
                window(
                    s,
                    Front::at_u(&FRAME, wing[2], true),
                    wing[1] + (i as f32 + 0.5) * (wing[3] - wing[1]) / 4.0,
                    heights,
                );
            }
            for i in 0..5 {
                let u = if south {
                    WING_WINDOWS[i]
                } else {
                    wing[0] + (i as f32 + 0.5) * (wing[2] - wing[0]) / 5.0
                };
                // The south wall of the ground storey has real windows: see `inside`.
                if heights.0 > 38.0 || !south {
                    window(
                        s,
                        Front::at_v(&FRAME, if south { wing[3] } else { wing[1] }, south),
                        u,
                        heights,
                    );
                }
            }
        }
    }
    // East of the lobby there is one more window below, and one looks west over the low roof.
    window(
        s,
        Front::at_v(&FRAME, SOUTH_WING[3], true),
        -1008.9,
        inside::GLASS,
    );
    window(
        s,
        Front::at_u(&FRAME, SOUTH_WING[0], false),
        164.4,
        (39.9, 41.6),
    );
    words(s);
    let north = Front::at_v(&FRAME, LOW[1], false);
    for i in 0..17 {
        window(s, north, -1068.8 + i as f32 * 2.65, (34.7, 36.9));
    }
    for (door, wall) in SOUTH_DOORS.into_iter().zip([LOW[3], SOUTH_WING[3]]) {
        let front = Front::at_v(&FRAME, wall, true);
        for side in [-1.05, 1.05] {
            s.on_front(
                Mat::Trim,
                front,
                door + side,
                (inside::FLOOR, inside::FLOOR + 2.55),
                0.2,
                0.0,
                0.1,
            );
        }
        s.on_front(
            Mat::Trim,
            front,
            door,
            (inside::FLOOR + 2.4, inside::FLOOR + 2.65),
            2.3,
            0.0,
            0.1,
        );
        s.glazing(
            front.face,
            front.aside(door),
            (inside::FLOOR + 2.65, portico::BEAM - 0.05),
            2.1,
            (2, 1),
            Mat::PaintGrey,
        );
    }
    portico::draw(s);
    inside::frames(s);
    s.indoors(inside::draw);

    let dock = Front::at_u(&FRAME, LOW[0], false);
    for i in 0..11 {
        let v = 74.0 + i as f32 * 8.2;
        s.on_front(Mat::PaintGrey, dock, v, (33.15, 36.3), 2.8, 0.0, 0.08);
        for k in 1..5 {
            s.on_front(
                Mat::Charcoal,
                dock,
                v,
                (33.15 + k as f32 * 0.63, 33.18 + k as f32 * 0.63),
                2.8,
                0.08,
                0.02,
            );
        }
    }
    dish(s, FRAME.at(-1012.2, 160.0));
    for v in [129.0, 131.6] {
        s.shaft(
            Mat::Charcoal,
            FRAME.at(-1016.8, v),
            (57.2, 57.6),
            (1.1, 1.1),
        );
    }
    grounds::draw(s);
}

/// A flat pier of brick between two windows, from `foot` up to its white cap under the entablature.
fn pier(s: &mut Scene, front: Front, along: f32, foot: f32) {
    s.on_front(
        Mat::RedBrick,
        front,
        along,
        (foot, LINTEL - 0.65),
        0.9,
        0.0,
        0.14,
    );
    s.on_front(
        Mat::Trim,
        front,
        along,
        (LINTEL - 0.65, LINTEL),
        1.15,
        0.0,
        0.26,
    );
}

/// The words on the south wall with the banner under them, and the pipes from the roofs.
fn words(s: &mut Scene) {
    let (low, wing) = (
        Front::at_v(&FRAME, LOW[3], true),
        Front::at_v(&FRAME, SOUTH_WING[3], true),
    );
    let mut write = |mat: Mat, text: &str, u: f32, y: f32, out: f32, pixel: f32| {
        s.letters(
            mat,
            text,
            low.face.at(low.aside(u), y, out),
            low.face.right,
            low.face.out,
            pixel,
        )
    };
    write(
        Mat::WhitePaint,
        "UNITED STATES",
        -1035.1,
        36.75,
        0.04,
        0.056,
    );
    write(Mat::WhitePaint, "POST OFFICE", -1035.1, 36.15, 0.04, 0.056);
    write(Mat::Charcoal, "PASSPORTS", -1035.5, 35.6, 0.05, 0.028);
    write(Mat::Charcoal, "APPLY HERE", -1035.5, 35.3, 0.05, 0.026);
    s.on_front(Mat::WhitePaint, low, -1035.1, (34.95, 35.9), 2.6, 0.0, 0.03);
    s.on_front(Mat::Navy, low, -1034.2, (35.0, 35.85), 0.7, 0.03, 0.01);
    s.on_front(Mat::RedCloth, low, -1035.55, (35.0, 35.08), 1.6, 0.03, 0.01);
    s.on_front(Mat::Charcoal, low, -1057.4, (32.6, 38.33), 0.11, 0.0, 0.1);
    s.on_front(Mat::Charcoal, wing, -1019.1, (32.8, 38.36), 0.11, 0.0, 0.1);
}

/// The satellite dish on the south wing: a shallow bowl on a post, which looks up to the south.
fn dish(s: &mut Scene, at: Vec2) {
    s.shaft(Mat::Steel, at, (42.6, 45.0), (0.25, 0.2));
    let way = (Vec3::new(FRAME.v.x, 0.0, FRAME.v.y) + Vec3::Y).normalize();
    let side = way.cross(Vec3::Y).normalize();
    let above = side.cross(way);
    let middle = Vec3::new(at.x, 45.1, at.y);
    let rim = |i: usize, radius: f32, ahead: f32| {
        let (sin, cos) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
        middle + (side * cos + above * sin) * radius + way * ahead
    };
    for i in 0..16 {
        let inner = [middle, rim(i, 1.5, 0.27), rim(i + 1, 1.5, 0.27)];
        let outer = [
            rim(i, 1.5, 0.27),
            rim(i + 1, 1.5, 0.27),
            rim(i + 1, 2.7, 0.88),
            rim(i, 2.7, 0.88),
        ];
        for facing in [way, -way] {
            s.mat(Mat::PaintGrey).triangle(inner, facing);
            s.mat(Mat::PaintGrey).quad(outer, facing);
        }
    }
}
pub fn collect(s: &mut Scene) {
    s.group("usps");
    contents(s);
    s.gameplay.civic(&MODEL, inside::doors());
    s.tops = tops();
    s.cuts = inside::cellars();
    s.group("usps-paths");
    grounds::paint(s, IVec2::ZERO);
    garage::collect(s);
}
