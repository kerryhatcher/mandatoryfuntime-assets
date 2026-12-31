// Adapted from mandatoryfuntime 4efa165, copyright 2026 Kerry Hatcher (MIT).
#![allow(dead_code)]
//! Washington Memorial Library, Macon: the white marble library of 1923 at the corner, its wing of 1959, and the large
//! block of 1979 that has the entrance now. The rooms are here too. No plan of them was found: how they join and what is in
//! them comes from the owner's photos of December 2026, and the exact place of the inner walls is judged from those.
//!
//! Places are in the building's own axes: `u` runs from College Street towards the parking lot, and `v` away from
//! Washington Avenue. What they were measured from is in `docs/research/washington-memorial-library.md`,
//! and the inside in `notes/washington-memorial-library.md` in the research cache.

mod atrium;
mod banners;
mod children;
mod cornerstone;
mod furniture;
mod grounds;
mod rooms;
mod shell;

use crate::{
    civic::{Door, Frame, Model},
    masonry::Front,
    *,
};
pub(super) const FRAME: Frame = Frame {
    origin: Vec2::ZERO,
    u: Vec2::new(0.964_095, -0.265_556),
    v: Vec2::new(0.265_556, 0.964_095),
};

/// The floors. The first two are on the site plan; the third is judged from the windows.
const FIRST: f32 = 34.35;
const SECOND: f32 = 37.8;
const THIRD: f32 = 41.9;
/// Where the walls end, below the lowest ground.
const FOOT: f32 = 32.5;
const BLOCK: &[[f32; 2]] = &[
    [-944.1, 227.0],
    [-924.1, 227.0],
    [-924.1, 267.2],
    [-957.7, 267.2],
    [-957.7, 246.5],
    [-949.8, 246.5],
    [-949.8, 230.4],
    [-944.1, 230.4],
];
const BLOCK_ROOF: f32 = 46.7;
const BLOCK_TOP: f32 = 47.8;
const MACHINES: [f32; 4] = [-950.4, 239.0, -933.0, 249.4];
/// The library of 1923, with the projection of its front, and the low porch before that.
const OLD: &[[f32; 2]] = &[
    [-976.7, 225.9],
    [-969.0, 225.9],
    [-969.0, 222.9],
    [-956.8, 222.9],
    [-956.8, 225.9],
    [-949.0, 225.9],
    [-949.0, 240.4],
    [-976.7, 240.4],
];
const PORCH: [f32; 4] = [-967.8, 220.2, -957.9, 222.9];
const PORCH_TOP: f32 = 36.4;
const OLD_ROOF: f32 = 45.24;
const OLD_TOP: f32 = 45.9;
const WING: [f32; 4] = [-976.1, 240.4, -957.7, 251.2];
const WING_ROOF: f32 = 42.26;
const WING_TOP: f32 = 43.6;
const CARPORT: [f32; 4] = [-973.6, 251.2, -957.7, 254.35];
/// The roof over the ramp to the back doors.
const RAMP: [f32; 4] = [-960.2, 254.35, -957.7, 264.2];
const CANOPY: [f32; 4] = [-924.1, 229.9, -916.7, 238.5];
const CANOPY_TOP: f32 = 39.35;
/// Where the canopy's walls start, over the drive.
const CLEAR: f32 = 37.75;
/// The middles of the bays, from the site plan. The block of 1979 on the parking lot, on Washington Avenue and on the south side.
const EAST_BAYS: [f32; 5] = [258.6, 252.8, 247.05, 241.3, DOOR];
const NORTH_BAYS: [f32; 3] = [-929.1, -934.2, -939.2];
const SOUTH_BAYS: [f32; 4] = [-953.1, -945.2, -937.4, -929.0];
/// The library of 1923 on College Street and on Washington Avenue, and the wing of 1959.
const COLLEGE_BAYS: [f32; 3] = [228.2, 232.6, 237.1];
const FLANK_BAYS: [f32; 4] = [-974.5, -970.6, -955.1, -951.3];
const WING_BAYS: [f32; 2] = [242.8, 247.55];
/// The middle of the old front, and the main door in the shade of the canopy.
const OLD_DOOR: f32 = -962.9;
const DOOR: f32 = 233.7;
/// How wide the glass wall with the main doors is, and the middle of the back doors.
const ENTRANCE: f32 = 4.83;
const BACK_DOORS: f32 = -958.75;
/// The arches along each side of the reading room, and the ways from the wing to the stacks under it.
const READING_BAYS: [f32; 7] = [-974.5, -970.6, -966.4, OLD_DOOR, -959.4, -955.1, -951.3];
const STACK_WAYS: [f32; 2] = [-965.6, -972.6];
/// The way from the reading room's east end past the recess, towards Teens.
const READING_EAST: f32 = 235.0;
/// The ground floor's windows are three together, this wide.
const TRIPLE: f32 = 2.32;

static MODEL: LazyLock<Model> = LazyLock::new(|| {
    let mut m = Model::default();
    let rect = |r: [f32; 4]| FRAME.rect(r);
    let (white, tar) = (Mat::Trim, Mat::Dirt);

    shell::build(&mut m);
    rooms::build(&mut m);
    atrium::build(&mut m);
    m.indoors(furniture::build);
    m.indoors(children::build);
    m.light(FRAME.at(-920.5, 234.2), 37.4, 60_000.0, 12.0);
    m.solid(white, rect(MACHINES), BLOCK_ROOF, 50.0);
    let [a, b, c, d] = MACHINES;
    m.show(
        Mat::Roof,
        rect([a - 0.3, b - 0.3, c + 0.3, d + 0.3]),
        50.0,
        50.15,
    );
    for u in [-944.4, -939.1] {
        m.show(
            Mat::PaintGrey,
            rect([u - 1.35, 257.0, u + 1.35, 261.0]),
            47.3,
            49.9,
        );
        m.show(
            Mat::Steel,
            rect([u - 1.5, 257.2, u + 1.5, 257.5]),
            BLOCK_ROOF,
            47.3,
        );
        m.show(
            Mat::Steel,
            rect([u - 1.5, 260.5, u + 1.5, 260.8]),
            BLOCK_ROOF,
            47.3,
        );
    }

    m.solid(white, rect(PORCH), FOOT, PORCH_TOP);
    m.show(tar, rect(PORCH), PORCH_TOP, PORCH_TOP + 0.03);
    // A brick shaft and a white hood on the old roof.
    m.show(
        Mat::RedBrick,
        rect([-965.2, 224.3, -962.5, 225.6]),
        OLD_ROOF,
        OLD_ROOF + 0.9,
    );
    m.show(
        white,
        rect([-960.2, 225.2, -959.0, 226.3]),
        OLD_ROOF,
        OLD_ROOF + 0.6,
    );
    // The iron balcony before the old front's door.
    let [low, high] = [SECOND, SECOND + 1.0];
    let (a, b, out) = (OLD_DOOR - 1.3, OLD_DOOR + 1.3, 222.9 - 0.75);
    m.solid(
        white,
        rect([a - 0.1, out - 0.1, b + 0.1, 222.9]),
        low - 0.25,
        low - 0.02,
    );
    for plan in [
        [a, out, b, out + 0.04],
        [a, out, a + 0.04, 222.9],
        [b - 0.04, out, b, 222.9],
    ] {
        m.solid(Mat::Metal, rect(plan), high - 0.05, high);
        m.solid(Mat::Metal, rect(plan), low + 0.08, low + 0.12);
    }
    for i in 0..=20 {
        let u = a + 0.02 + (b - a - 0.04) * i as f32 / 20.0;
        m.solid(
            Mat::Metal,
            rect([u - 0.012, out, u + 0.012, out + 0.03]),
            low,
            high,
        );
    }

    // The canopy over the drive: walls round a flat roof, on two square piers and the building.
    let [u0, v0, u1, v1] = CANOPY;
    m.solid(white, rect(CANOPY), CLEAR, 38.57);
    m.show(tar, rect(CANOPY), 38.57, 38.6);
    m.course(white, &rect(CANOPY), 0.0, 0.35, 38.5, CANOPY_TOP);
    m.course(
        white,
        &rect(CANOPY),
        0.16,
        0.3,
        CANOPY_TOP - 0.2,
        CANOPY_TOP + 0.02,
    );
    m.course(white, &rect(CANOPY), 0.08, 0.2, CLEAR, CLEAR + 0.15);
    for v in [v0 + 0.45, v1 - 0.45] {
        for (wide, low, high) in [
            (0.44, FOOT, CLEAR),
            (0.51, FOOT, 35.35),
            (0.48, 37.14, 37.47),
            (0.55, 37.47, CLEAR),
        ] {
            m.solid(
                white,
                rect([u1 - 0.45 - wide, v - wide, u1 - 0.45 + wide, v + wide]),
                low,
                high,
            );
        }
        m.solid(white, rect([u0, v - 0.44, u0 + 0.5, v + 0.44]), FOOT, CLEAR);
    }
    // The blue boxes for books.
    for v in [232.4, 235.4] {
        let ground = map::ground(FRAME.at(-917.0, v));
        m.solid(
            Mat::BlueCloth,
            rect([-917.6, v - 0.45, -916.6, v + 0.45]),
            ground - 0.1,
            ground + 1.35,
        );
        m.show(
            Mat::Charcoal,
            rect([-917.65, v - 0.3, -917.6, v + 0.3]),
            ground + 0.95,
            ground + 1.15,
        );
    }

    // The carport behind the west wing, and the roof over the ramp beside it.
    m.solid(Mat::Roof, rect(CARPORT), 37.95, 38.17);
    m.solid(Mat::Roof, rect(RAMP), 37.95, 38.22);
    for (u, v) in [
        (-973.4, 254.2),
        (-968.4, 254.2),
        (-963.4, 254.2),
        (-960.05, 254.2),
        (-960.05, 259.2),
        (-960.05, 264.05),
    ] {
        m.solid(
            Mat::Steel,
            rect([u - 0.08, v - 0.08, u + 0.08, v + 0.08]),
            FOOT,
            37.95,
        );
    }
    grounds::build(&mut m);
    m
});

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![
        (FRAME.outline(BLOCK), BLOCK_TOP),
        (FRAME.rect(MACHINES), 50.15),
        (FRAME.outline(OLD), OLD_TOP),
        (FRAME.rect(WING), WING_TOP),
        (FRAME.rect(PORCH), PORCH_TOP),
        (FRAME.rect(CARPORT), 38.17),
        (FRAME.rect(RAMP), 38.22),
        (FRAME.rect(CANOPY), CANOPY_TOP),
    ]
}

/// A bay of the block of 1979 over its ground floor: an arched window over a square one, in a shallow frame.
fn bay(s: &mut Scene, front: Front, along: f32) {
    for side in [-1.0, 1.0] {
        s.on_front(
            Mat::Trim,
            front,
            along + side * 1.27,
            (37.78, 43.6),
            0.2,
            0.0,
            0.08,
        );
    }
    s.arch_band(
        Mat::Trim,
        front.face,
        front.aside(along),
        43.6,
        1.17,
        0.2,
        0.08,
    );
    s.on_front(Mat::Trim, front, along, (41.45, 42.7), 2.0, 0.0, 0.04);
    s.on_front(Mat::Trim, front, along, (37.93, 38.7), 2.05, 0.0, 0.04);
}

/// A tall arched window of the old library, over a panel in three parts.
fn old_bay(s: &mut Scene, front: Front, along: f32) {
    for (aside, wide) in [(0.0, 1.1), (-0.85, 0.4), (0.85, 0.4)] {
        s.on_front(
            Mat::Trim,
            front,
            along + aside,
            (38.1, 38.85),
            wide,
            0.0,
            0.07,
        );
    }
}

fn contents(s: &mut Scene) {
    MODEL.draw(s);
    let (east, north, south) = (
        Front::at_u(&FRAME, -924.1, true),
        Front::at_v(&FRAME, 227.0, false),
        Front::at_v(&FRAME, 267.2, true),
    );
    shell::draw(s);
    s.indoors(furniture::draw);
    atrium::draw(s);
    s.indoors(children::draw);
    for (front, bays) in [
        (east, &EAST_BAYS[..]),
        (north, &NORTH_BAYS[..]),
        (south, &SOUTH_BAYS[..]),
    ] {
        for &along in bays {
            bay(s, front, along);
        }
    }
    banners::draw(s, east);
    // The book window's door, between two lights.
    s.on_front(
        Mat::Charcoal,
        north,
        NORTH_BAYS[2],
        (34.3, 37.1),
        1.0,
        0.0,
        0.1,
    );
    s.on_front(
        Mat::Glass,
        north,
        NORTH_BAYS[2],
        (34.6, 36.6),
        0.75,
        0.1,
        0.03,
    );
    for side in [-0.8, 0.8] {
        s.sash(
            north,
            NORTH_BAYS[2] + side,
            (35.36, 37.1),
            0.5,
            (1, 1),
            Mat::Charcoal,
            Mat::Trim,
        );
    }

    let sign = |s: &mut Scene, front: Front, along: f32| {
        s.letters(
            Mat::Charcoal,
            "WASHINGTON MEMORIAL LIBRARY",
            front.face.at(front.aside(along), 38.5, 0.03),
            front.face.right,
            front.face.out,
            0.036,
        )
    };
    sign(
        s,
        Front::at_u(&FRAME, CANOPY[2], true),
        (CANOPY[1] + CANOPY[3]) / 2.0,
    );
    sign(
        s,
        Front::at_v(&FRAME, CANOPY[1], false),
        (CANOPY[0] + CANOPY[2]) / 2.0,
    );

    // Louvres and the vent of the machine room.
    let louvres = Front::at_u(&FRAME, MACHINES[2], true);
    for i in 0..3 {
        let v = 242.6 + i as f32 * 1.55;
        s.on_front(Mat::Putty, louvres, v, (47.6, 49.4), 1.4, 0.0, 0.06);
        for k in 0..6 {
            s.on_front(
                Mat::Olive,
                louvres,
                v,
                (47.75 + k as f32 * 0.28, 47.82 + k as f32 * 0.28),
                1.3,
                0.06,
                0.03,
            );
        }
    }
    s.shaft(
        Mat::Steel,
        FRAME.at(-936.6, 243.4),
        (50.1, 51.5),
        (0.35, 0.35),
    );
    s.shaft(
        Mat::Steel,
        FRAME.at(-936.6, 243.4),
        (51.5, 51.9),
        (0.6, 0.45),
    );

    // The library of 1923, along College Street and either side of its old front.
    let college = Front::at_u(&FRAME, -976.7, false);
    for v in COLLEGE_BAYS {
        old_bay(s, college, v);
    }
    // The frame round the middle of the ground floor, at the end of the walk from College Street.
    for side in [-1.35, 1.35] {
        s.on_front(
            Mat::Trim,
            college,
            COLLEGE_BAYS[1] + side,
            (FOOT, 37.2),
            0.4,
            0.0,
            0.26,
        );
    }
    s.on_front(
        Mat::Trim,
        college,
        COLLEGE_BAYS[1],
        (37.14, 37.78),
        3.2,
        0.0,
        0.34,
    );
    s.on_front(
        Mat::Trim,
        college,
        COLLEGE_BAYS[1],
        (37.78, 37.92),
        3.5,
        0.0,
        0.46,
    );
    let flank = Front::at_v(&FRAME, 225.9, false);
    for u in FLANK_BAYS {
        old_bay(s, flank, u);
    }
    old_bay(s, Front::at_u(&FRAME, -949.0, true), 228.2);
    cornerstone::draw(s);

    // The old front over its porch: four half columns with scrolls, and a broken pediment over the middle.
    let front = Front::at_v(&FRAME, 222.9, false);
    for aside in [-5.1, -2.2, 2.2, 5.1] {
        let u = OLD_DOOR + aside;
        s.on_front(Mat::Trim, front, u, (37.78, 42.25), 0.58, 0.0, 0.3);
        s.on_front(Mat::Trim, front, u, (42.25, 42.6), 0.8, 0.0, 0.38);
        s.on_front(Mat::Trim, front, u, (37.78, 38.1), 0.8, 0.0, 0.38);
        for side in [-0.32, 0.32] {
            s.arch_band(
                Mat::Trim,
                front.face,
                front.aside(u) + side,
                42.35,
                0.05,
                0.1,
                0.42,
            );
        }
    }
    s.on_front(Mat::Trim, front, OLD_DOOR, (42.6, 42.85), 11.6, 0.0, 0.4);
    let frieze = |s: &mut Scene, front: Front, along: f32, out: f32, text: &str| {
        s.letters(
            Mat::Charcoal,
            text,
            front.face.at(front.aside(along), 43.2, out),
            front.face.right,
            front.face.out,
            0.045,
        )
    };
    frieze(s, front, OLD_DOOR, 0.02, "WASHINGTON.MEMORIAL.LIBRARY");
    frieze(
        s,
        flank,
        (FLANK_BAYS[0] + FLANK_BAYS[1]) / 2.0,
        0.02,
        "LITERATURE",
    );
    frieze(
        s,
        flank,
        (FLANK_BAYS[2] + FLANK_BAYS[3]) / 2.0,
        0.02,
        "SCIENCE",
    );
    for side in [-1.0, 1.0] {
        s.on_front(
            Mat::Trim,
            front,
            OLD_DOOR + side * 1.05,
            (37.9, 41.4),
            0.3,
            0.0,
            0.16,
        );
        let aside = front.aside(OLD_DOOR);
        s.bar(
            Mat::Trim,
            front.face,
            (aside + side * 1.5, 41.6),
            (aside + side * 0.45, 42.15),
            0.12,
            0.16,
        );
        s.on_front(
            Mat::Trim,
            front,
            OLD_DOOR + side * 0.42,
            (42.05, 42.25),
            0.2,
            0.0,
            0.2,
        );
    }
    s.on_front(Mat::Trim, front, OLD_DOOR, (41.42, 41.62), 3.0, 0.0, 0.24);
    // The coat of arms, as a plain shield.
    s.on_front(Mat::Trim, front, OLD_DOOR, (41.8, 42.3), 0.42, 0.0, 0.14);
    s.lunette(
        Mat::Trim,
        front.face,
        front.aside(OLD_DOOR),
        42.3,
        0.21,
        0.14,
    );
    s.letters(
        Mat::Charcoal,
        "1180",
        front.face.at(front.aside(OLD_DOOR), 41.52, 0.25),
        front.face.right,
        front.face.out,
        0.016,
    );
    // A panel over the window in each side of the projection, and a door under the one towards the parking lot.
    let (west_side, east_side) = (
        Front::at_u(&FRAME, -969.0, false),
        Front::at_u(&FRAME, -956.8, true),
    );
    for side in [west_side, east_side] {
        s.on_front(Mat::Trim, side, 224.4, (42.1, 42.9), 1.25, 0.0, 0.06);
    }
    s.on_front(
        Mat::Charcoal,
        east_side,
        224.4,
        (34.0, 36.9),
        1.25,
        0.0,
        0.13,
    );

    // The staff's own door in the block, beside the back doors.
    s.on_front(
        Mat::PaintGrey,
        Front::at_u(&FRAME, -957.7, false),
        252.1,
        (34.0, 36.7),
        1.0,
        0.0,
        0.1,
    );
    grounds::draw(s);
}
pub fn collect(s: &mut Scene) {
    s.group("library");
    contents(s);
    s.gameplay.civic(&MODEL, rooms::doors());
    s.tops = tops();
    s.cuts = rooms::cellars();
    s.group("library-paths");
    grounds::paint(s, IVec2::ZERO);
}
