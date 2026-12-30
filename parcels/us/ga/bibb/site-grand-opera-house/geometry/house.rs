//! The public rooms: the lobbies and their stairs, the auditorium with its two balconies and boxes, and the
//! proscenium.

use super::*;
use crate::city::world::kit::Slab;

/// The back of the first balcony, and of the second.
pub(super) const BALCONY_BACK: f32 = STAGE + 6.4;
pub(super) const GALLERY_BACK: f32 = 9.45;
/// The inner faces of the auditorium's side walls, and the back face of the auditorium.
const SIDES: [f32; 2] = [XC - 13.6, XC + 13.6];
const REAR: f32 = -74.9;
/// The floor in front of the first row, at the foot of the rake.
pub(super) const FRONT_FLOOR: f32 = -2.6;
const CEILING: f32 = 12.7;
/// Where both balconies' fronts end, which is where the boxes begin.
const BALCONY_ENDS: f32 = -91.3;
/// The floors of the three tiers of boxes.
const BOXES: [f32; 3] = [-1.95, 1.85, 5.65];

/// A balcony: the front of its middle, the depth, rise and number of its rows, and the height of the first.
struct Balcony {
    front: f32,
    deep: f32,
    rise: f32,
    rows: usize,
    low: f32,
    seated: usize,
}

const BALCONIES: [Balcony; 2] = [
    Balcony {
        front: -87.4,
        deep: 0.95,
        rise: 0.25,
        rows: 13,
        low: 1.85,
        seated: 12,
    },
    Balcony {
        front: -86.5,
        deep: 0.85,
        rise: (GALLERY_BACK - 5.65) / 9.0,
        rows: 10,
        low: 5.65,
        seated: 9,
    },
];

impl Balcony {
    /// Where its front is, which curves towards the stage at the sides.
    fn edge(&self, x: f32) -> f32 {
        self.front + (BALCONY_ENDS - self.front) * ((x - XC) / 10.6).powi(2).min(1.0)
    }

    fn height(&self, row: usize) -> f32 {
        self.low + self.rise * row.min(self.rows - 1) as f32
    }

    /// The height of the floor here.
    fn floor_at(&self, x: f32, z: f32) -> f32 {
        self.height(((z - self.edge(x)) / self.deep).max(0.0) as usize)
    }

    /// The xs at which its curves are cut into straight pieces.
    fn cuts() -> Vec<f32> {
        let mut xs = vec![SIDES[0]];
        xs.extend((0..=14).map(|i| XC - 10.6 + 21.2 * i as f32 / 14.0));
        xs.push(SIDES[1]);
        xs
    }
}

/// The height of the raked floor of the orchestra.
pub(super) fn orchestra(z: f32) -> f32 {
    FRONT_FLOOR + (STAGE - FRONT_FLOOR) * ((z + 96.0) / 16.0).clamp(0.0, 1.0)
}

fn slab(m: &mut Model, r: [f32; 4], y: f32, top: Mat) {
    m.floor(rect(r), y, 0.3, top, Mat::Cream);
}

pub(super) fn build(m: &mut Model, unseen: &mut Model) {
    lobbies(m);
    stair(m);
    gallery_stair(m);
    auditorium(m, unseen);
    lamps(m);
}

fn lobbies(m: &mut Model) {
    let [s, top] = [STAGE, STAGE + 4.5];
    // The floors, from First Street across: the reception room, the ticket lobby, and the rooms beyond it.
    slab(m, [-77.0, -65.5, XC - 4.0, -54.7], s, Mat::Maroon);
    slab(m, [-73.4, -74.9, XC - 9.0, -65.5], s, Mat::OakFloor);
    slab(m, [-77.0, -66.0, -73.4, -65.5], s, Mat::OakFloor);
    slab(m, [XC - 4.0, -65.5, XC + 4.0, -54.7], s, Mat::Putty);
    slab(m, [XC + 4.0, -65.5, -46.0, -54.7], s, Mat::Maroon);
    slab(m, [XC - 9.0, -74.9, XC + 9.0, -65.5], s, Mat::Putty);
    slab(m, [XC + 9.0, -74.9, -46.0, -65.5], s, Mat::Stone);
    // The ticket lobby's sides: a door to each reception room, and the box office's window.
    let door = [-62.4, -60.8, s, s + 2.4];
    along_z(m, Mat::Cream, XC - 4.0, (-65.5, -55.2), 0.2, (s, top), &[door]);
    along_z(
        m,
        Mat::Cream,
        XC + 4.0,
        (-65.5, -55.2),
        0.2,
        (s, top),
        &[door, [-58.5, -57.3, s + 1.0, s + 2.2]],
    );
    m.solid(
        Mat::ClearGlass,
        rect([XC + 3.98, -58.5, XC + 4.02, -57.3]),
        s + 1.0,
        s + 2.2,
    );
    m.solid(Mat::Gold, rect([XC + 3.75, -58.6, XC + 3.9, -57.2]), s + 0.95, s + 1.02);
    along_x(m, Mat::Cream, -59.5, (XC + 4.0, XC + 6.4), 0.15, (s, top), &[]);
    along_z(
        m,
        Mat::Cream,
        XC + 6.4,
        (-59.5, -55.2),
        0.15,
        (s, top),
        &[[-57.6, -56.4, s, s + 2.3]],
    );
    m.solid(Mat::OakFloor, rect([XC + 4.15, -58.4, XC + 4.8, -57.4]), s, s + 0.95);
    // Across the front block: the arch into the inner lobby.
    along_x(
        m,
        Mat::Cream,
        -65.5,
        (-77.0, -46.0),
        0.25,
        (s, top),
        &[[XC - 3.2, XC + 3.2, s, s + 3.6]],
    );
    // The inner lobby's sides, with the restrooms beyond one.
    along_z(m, Mat::Cream, XC - 9.0, (-74.6, -65.5), 0.2, (s, BALCONY_BACK), &[]);
    let restroom = |z: f32| [z, z + 1.1, s, s + 2.2];
    along_z(
        m,
        Mat::Cream,
        XC + 9.1,
        (-74.6, -65.5),
        0.2,
        (s, BALCONY_BACK),
        &[restroom(-73.4), restroom(-68.9)],
    );
    along_x(m, Mat::Cream, -70.5, (XC + 9.2, -46.0), 0.2, (s, s + 3.2), &[]);
    for z in [-74.0, -66.6] {
        m.solid(Mat::Stone, rect([-49.6, z - 0.3, -46.1, z + 0.3]), s, s + 0.85);
    }
    // Ceilings.
    for r in [
        [-77.0, -65.5, XC - 4.0, -55.2],
        [XC + 4.0, -65.5, -46.0, -55.2],
        [-73.4, -74.6, XC - 9.0, -65.5],
        [XC + 9.2, -74.6, -46.0, -65.5],
    ] {
        m.show(Mat::Trim, rect(r), top - 0.1, top);
    }
    // The reception room: white columns, a wooden wainscot, its bar and standing tables.
    for x in [XC - 11.5, XC - 7.5] {
        m.solid(Mat::Trim, rect([x - 0.25, -60.6, x + 0.25, -60.1]), s, top);
    }
    for r in [
        [-77.0, -65.35, -76.9, -55.2],
        [-77.0, -65.38, XC - 4.1, -65.3],
        [XC - 4.15, -60.8, XC - 4.1, -55.2],
    ] {
        m.show(Mat::OakFloor, rect(r), s, s + 1.5);
    }
    m.solid(Mat::OakFloor, rect([-75.2, -64.2, -70.0, -63.6]), s, s + 1.1);
    m.show(Mat::Metal, rect([-75.3, -64.3, -69.9, -63.5]), s + 1.1, s + 1.16);
    m.show(Mat::OakFloor, rect([-76.9, -65.3, -68.0, -65.2]), s + 1.5, s + 3.4);
    // The Encore Room, with a smaller bar.
    m.show(Mat::OakFloor, rect([-46.1, -65.3, -46.0, -55.2]), s, s + 1.5);
    m.solid(Mat::OakFloor, rect([-49.6, -64.4, -47.4, -63.8]), s, s + 1.1);
    for (x, z) in [
        (XC - 13.0, -57.8),
        (XC - 9.5, -58.2),
        (XC - 9.0, -62.8),
        (XC + 9.0, -62.0),
        (XC + 12.5, -58.5),
    ] {
        m.solid(Mat::DarkCloth, rect([x - 0.3, z - 0.3, x + 0.3, z + 0.3]), s, s + 1.1);
    }
}

/// The stair from the inner lobby up to the first balcony: two flights and a landing.
fn stair(m: &mut Model) {
    let (s, half, up) = (STAGE, STAGE + 3.2, BALCONY_BACK);
    let [low, high] = [-73.75, -72.05];
    let [a, b, c] = [XC - 3.8, XC - 2.0, XC + 6.0];
    flight(m, Vec2::new(c, low), Vec2::new(b, low), 1.7, (s, half), Mat::Maroon);
    flight(m, Vec2::new(b, high), Vec2::new(c, high), 1.7, (half, up), Mat::Maroon);
    slab(m, [a, -74.9, b, -71.2], half, Mat::Maroon);
    slab(m, [c, -74.9, XC + 8.0, -71.2], up, Mat::Maroon);
    let metal = Mat::Metal;
    rail(m, metal, Vec2::new(c, -72.97), Vec2::new(b, -72.97), s, half);
    rail(m, metal, Vec2::new(b, -72.83), Vec2::new(c, -72.83), half, up);
    rail(m, metal, Vec2::new(b, -71.2), Vec2::new(c, -71.2), half, up);
    rail(m, metal, Vec2::new(a, -71.2), Vec2::new(b, -71.2), half, half);
    rail(m, metal, Vec2::new(a, -74.6), Vec2::new(a, -71.2), half, half);
    rail(m, metal, Vec2::new(c, -74.6), Vec2::new(c, -72.9), up, up);
    rail(m, metal, Vec2::new(c, -71.2), Vec2::new(XC + 8.0, -71.2), up, up);
    rail(m, metal, Vec2::new(XC + 8.0, -74.6), Vec2::new(XC + 8.0, -71.2), up, up);
    m.show(Mat::Cream, rect([XC - 9.0, -74.6, XC + 9.0, -65.5]), up + 3.0, up + 3.1);
}

/// The way up to the second balcony, which had a door of its own: nothing inside led to it. No source read says
/// where it was or how it ran, so all of this is a guess.
fn gallery_stair(m: &mut Model) {
    let step = (GALLERY_BACK - outside::GALLERY_DOOR) / 4.0;
    let level = |i: usize| outside::GALLERY_DOOR + step * i as f32;
    let [west, east] = [-76.1, -74.3];
    let [north, south] = [-73.2, -67.4];
    slab(m, [-77.5, -74.6, -73.4, -66.0], level(0), Mat::BrownShingle);
    for i in 0..4 {
        let (x, from, to) = if i % 2 == 0 {
            (west, north, south)
        } else {
            (east, south, north)
        };
        flight(
            m,
            Vec2::new(x, from),
            Vec2::new(x, to),
            1.75,
            (level(i), level(i + 1)),
            Mat::BrownShingle,
        );
        let landing = if i % 2 == 0 {
            [-77.0, south, -73.4, -66.0]
        } else {
            [-77.0, -74.9, -73.4, north]
        };
        slab(m, landing, level(i + 1), Mat::BrownShingle);
    }
    let board = Mat::BrownShingle;
    m.solid(board, rect([-75.25, north, -75.15, south]), level(0), level(4) + 1.1);
    along_z(
        m,
        board,
        -73.3,
        (-74.6, -66.0),
        0.2,
        (level(0) - 0.3, level(4) + 2.6),
        &[],
    );
    along_x(
        m,
        board,
        -65.9,
        (-77.0, -73.2),
        0.2,
        (level(0) - 0.3, level(4) + 2.6),
        &[],
    );
    m.show(
        Mat::BrownShingle,
        rect([-77.0, -74.6, -73.4, -66.0]),
        level(4) + 2.6,
        level(4) + 2.7,
    );
}

/// The front of the pit, which curves out into the orchestra.
const PIT_EDGE: [[f32; 2]; 4] = [
    [XC - 5.5, -97.6],
    [XC - 2.5, -96.6],
    [XC + 2.5, -96.6],
    [XC + 5.5, -97.6],
];

fn auditorium(m: &mut Model, unseen: &mut Model) {
    let [west, east] = SIDES;
    let s = STAGE;
    // The floor: level at the back and in front of the first row, raked between, and the pit.
    slab(m, [west, -80.0, east, REAR], s, Mat::Maroon);
    m.ramp(
        Vec2::new(XC, -96.0),
        Vec2::new(XC, -80.0),
        east - west,
        FRONT_FLOOR,
        s,
        0.3,
        Mat::Maroon,
        Mat::Cream,
    );
    let mut front = vec![[west, -98.9], [XC - 5.5, -98.9]];
    front.extend(PIT_EDGE);
    front.extend([[XC + 5.5, -98.9], [east, -98.9], [east, -96.0], [west, -96.0]]);
    m.floor(front, FRONT_FLOOR, 0.3, Mat::Maroon, Mat::Cream);
    slab(m, [XC - 5.5, -98.9, XC + 5.5, -96.6], PIT, Mat::Charcoal);
    let mut edge = vec![[XC - 5.5, -98.9]];
    edge.extend(PIT_EDGE);
    edge.push([XC + 5.5, -98.9]);
    for pair in edge.windows(2) {
        let (a, b) = (Vec2::from(pair[0]), Vec2::from(pair[1]));
        m.solid(Mat::Cream, Model::band(a, b, 0.14), PIT - 0.3, FRONT_FLOOR + 0.95);
        m.show(
            Mat::OakFloor,
            Model::band(a, b, 0.22),
            FRONT_FLOOR + 0.95,
            FRONT_FLOOR + 1.02,
        );
    }
    // The walls: painted over the brick, with a dark dado.
    for (x, inward) in [(west, 0.03), (east, -0.03)] {
        m.show(
            Mat::Coral,
            rect([x.min(x + inward), -98.9, x.max(x + inward), REAR]),
            FRONT_FLOOR,
            CEILING,
        );
        m.show(
            Mat::Teal,
            rect([x.min(x + 2.0 * inward), -91.0, x.max(x + 2.0 * inward), -80.0]),
            orchestra(-91.0),
            orchestra(-91.0) + 1.1,
        );
    }
    // The back of the orchestra, with its four doorways and the sound desk between the middle two.
    let way = |dx: f32, wide: f32| [XC + dx - wide / 2.0, XC + dx + wide / 2.0, s, s + 2.4];
    let ways = [way(-11.0, 1.5), way(-4.0, 1.3), way(4.0, 1.3), way(11.0, 1.5)];
    along_x(m, Mat::Coral, -78.6, (west, east), 0.2, (s, s + 3.4), &ways);
    for [a, b, ..] in ways {
        for x in [a - 0.08, b + 0.08] {
            m.show(Mat::Teal, rect([x - 0.08, -78.76, x + 0.08, -78.44]), s, s + 2.55);
        }
        m.show(Mat::Teal, rect([a - 0.16, -78.76, b + 0.16, -78.44]), s + 2.4, s + 2.55);
    }
    m.solid(
        Mat::OakFloor,
        rect([XC - 2.2, -79.4, XC + 2.2, -78.75]),
        s - 0.1,
        s + 1.05,
    );
    orchestra_seats(m, unseen);
    for (i, balcony) in BALCONIES.iter().enumerate() {
        build_balcony(m, unseen, balcony, i);
    }
    // The booth at the back of the second balcony, with its windows.
    let top = GALLERY_BACK;
    m.solid(
        Mat::Maroon,
        rect([XC - 3.6, -78.6, XC + 3.6, -76.2]),
        top - 0.9,
        top + 2.7,
    );
    for x in [-2.6, -0.9, 0.8, 2.5] {
        m.show(
            Mat::Glass,
            rect([XC + x - 0.65, -78.65, XC + x + 0.65, -78.6]),
            top + 1.1,
            top + 2.2,
        );
    }
    boxes(m);
    proscenium(m);
    m.show(
        Mat::BrownShingle,
        rect([west, -91.2, east, REAR]),
        CEILING,
        CEILING + 0.2,
    );
}

/// A row of seats from `x0` to `x1`, facing the stage, on a floor at `y`.
fn seat_row(
    m: &mut Model,
    unseen: &mut Model,
    y: impl Fn(f32) -> f32,
    z: impl Fn(f32) -> f32,
    (x0, x1): (f32, f32),
    bench: bool,
) {
    let seats = ((x1 - x0) / 0.53).round().max(1.0) as usize;
    let at = |i: usize| x0 + (x1 - x0) * i as f32 / seats as f32;
    // A row is in the way as a whole, so it is only walked round or along.
    for i in (0..seats).step_by(3) {
        let (a, b) = (at(i), at((i + 3).min(seats)));
        let floor = y((a + b) / 2.0);
        unseen.solid(
            Mat::Metal,
            Model::band(Vec2::new(a, z(a)), Vec2::new(b, z(b)), 0.2),
            floor,
            floor + 0.45,
        );
    }
    for i in 0..seats {
        let (a, b) = (at(i) + 0.03, at(i + 1) - 0.03);
        let (p, q) = (Vec2::new(a, z(a)), Vec2::new(b, z(b)));
        let floor = y((a + b) / 2.0);
        let aside = (q - p).normalize().perp();
        let aside = if aside.y < 0.0 { -aside } else { aside };
        let (seat, back) = if bench {
            (Mat::Pine, Mat::Pine)
        } else {
            (Mat::Maroon, Mat::Plum)
        };
        let (grow, seat_high) = if bench { (0.03, 0.42) } else { (0.0, 0.45) };
        let (p, q) = (p - (q - p).normalize() * grow, q + (q - p).normalize() * grow);
        m.show(
            seat,
            Model::band(p - aside * 0.05, q - aside * 0.05, 0.34),
            floor + seat_high - 0.08,
            floor + seat_high,
        );
        m.show(
            back,
            Model::band(p + aside * 0.15, q + aside * 0.15, 0.08),
            floor + seat_high - 0.05,
            floor + if bench { 0.85 } else { 0.95 },
        );
        if !bench {
            m.show(
                Mat::Metal,
                Model::band(p, p + (q - p) * 0.08, 0.34),
                floor,
                floor + 0.62,
            );
        }
    }
}

/// Rows A to T of the seating chart, which has no I. Each is three blocks, between two aisles.
fn orchestra_seats(m: &mut Model, unseen: &mut Model) {
    const SIDE: [usize; 19] = [6, 6, 7, 8, 8, 9, 10, 11, 11, 12, 12, 13, 13, 13, 11, 10, 10, 10, 9];
    for (row, &count) in SIDE.iter().enumerate() {
        let z = move |x: f32| -95.35 + 0.87 * row as f32 - 0.012 * (x - XC).powi(2);
        let y = move |x: f32| orchestra(z(x));
        let middle = if row < 16 { 2.9 } else { 0.55 };
        seat_row(m, unseen, y, z, (XC - middle, XC + middle), false);
        let far = 3.9 + 0.53 * count as f32;
        seat_row(m, unseen, y, z, (XC - far, XC - 3.9), false);
        seat_row(m, unseen, y, z, (XC + 3.9, XC + far), false);
    }
}

fn build_balcony(m: &mut Model, unseen: &mut Model, b: &Balcony, tier: usize) {
    let cuts = Balcony::cuts();
    let under = if tier == 0 { Mat::Cream } else { Mat::Maroon };
    let carpet = if tier == 0 { Mat::Maroon } else { Mat::BrownShingle };
    for row in 0..b.rows {
        for pair in cuts.windows(2) {
            let [x0, x1] = [pair[0], pair[1]];
            let edge = |x: f32, row: usize| (b.edge(x) + b.deep * row as f32).min(REAR);
            let (far0, far1) = if row + 1 == b.rows {
                (REAR, REAR)
            } else {
                (edge(x0, row + 1), edge(x1, row + 1))
            };
            let plan = vec![[x0, edge(x0, row)], [x1, edge(x1, row)], [x1, far1], [x0, far0]];
            let at = Vec3::new(x0, b.height(row), edge(x0, row));
            m.slabs.push(Slab {
                plan,
                at,
                slope: Vec2::ZERO,
                thick: b.rise + 0.15,
                top: carpet,
                under,
            });
        }
    }
    for row in 0..b.seated {
        let z = move |x: f32| b.edge(x) + b.deep * row as f32 + 0.55;
        let y = move |_: f32| b.height(row);
        let bench = tier == 1;
        if !(bench && row >= 7) {
            seat_row(m, unseen, y, z, (XC - 2.9, XC + 2.9), bench);
        }
        seat_row(m, unseen, y, z, (XC - 10.2, XC - 3.9), bench);
        seat_row(m, unseen, y, z, (XC + 3.9, XC + 10.2), bench);
    }
    // The curved front, with its frieze and rail.
    for pair in cuts[1..cuts.len() - 1].windows(2) {
        let (a, c) = (
            Vec2::new(pair[0], b.edge(pair[0]) - 0.1),
            Vec2::new(pair[1], b.edge(pair[1]) - 0.1),
        );
        front_panel(m, a, c, b.low);
    }
    // Thin columns to what is above, with gilded capitals.
    // Clear of the aisles.
    for dx in [-9.8, -2.75, 2.75, 9.8] {
        let x: f32 = XC + dx;
        let z = b.edge(x) + 3.3;
        let (low, high) = if tier == 0 {
            (orchestra(z), b.floor_at(x, z) - b.rise - 0.15)
        } else {
            (BALCONIES[0].floor_at(x, z), b.floor_at(x, z) - b.rise - 0.15)
        };
        m.solid(Mat::Cream, rect([x - 0.08, z - 0.08, x + 0.08, z + 0.08]), low, high);
        m.show(Mat::Gold, rect([x - 0.2, z - 0.2, x + 0.2, z + 0.2]), high - 0.35, high);
    }
    // In the second balcony, boarded walls.
    if tier == 1 {
        for (x, inward) in [(SIDES[0], 0.06), (SIDES[1], -0.06)] {
            m.show(
                Mat::BrownShingle,
                rect([x.min(x + inward), -90.0, x.max(x + inward), REAR]),
                7.0,
                GALLERY_BACK + 1.4,
            );
        }
    }
}

/// A piece of the front of a balcony or a box, whose floor is at `y`: cream, with a gilded frieze and a rail.
fn front_panel(m: &mut Model, a: Vec2, b: Vec2, y: f32) {
    m.solid(Mat::Cream, Model::band(a, b, 0.14), y - 0.6, y + 0.8);
    m.show(Mat::Gold, Model::band(a, b, 0.19), y - 0.3, y + 0.35);
    m.show(Mat::Cream, Model::band(a, b, 0.25), y - 0.65, y - 0.55);
    m.show(Mat::Gold, Model::band(a, b, 0.07), y + 0.95, y + 1.0);
    let middle = a.lerp(b, 0.5);
    m.show(
        Mat::Gold,
        rect([middle.x - 0.03, middle.y - 0.03, middle.x + 0.03, middle.y + 0.03]),
        y + 0.8,
        y + 0.95,
    );
}

/// The corners of the front of the boxes on one side.
fn box_line(side: f32) -> [Vec2; 3] {
    [
        Vec2::new(XC + side * 10.6, BALCONY_ENDS),
        Vec2::new(XC + side * 6.5, -97.8),
        Vec2::new(XC + side * 6.5, -98.9),
    ]
}

/// Three tiers of paired boxes each side of the stage.
fn boxes(m: &mut Model) {
    for side in [-1.0, 1.0] {
        let [a, b, c] = box_line(side);
        let wall = XC + side * 13.6;
        let plan = vec![[wall, a.y], a.into(), b.into(), c.into(), [wall, c.y]];
        for (tier, &y) in BOXES.iter().enumerate() {
            let under = if tier == 0 { Mat::OakFloor } else { Mat::Cream };
            m.floor(plan.clone(), y, 0.3, Mat::Maroon, under);
            let mid = a.lerp(b, 0.5);
            front_panel(m, a, mid, y);
            front_panel(m, mid, b, y);
            front_panel(m, b, c, y);
            if tier == 0 {
                m.show(Mat::Cream, Model::band(a, b, 0.12), FRONT_FLOOR - 0.1, y - 0.6);
            }
            // The crimson hangings at the back, and six chairs, three in each box.
            m.show(
                Mat::RedCloth,
                rect([wall.min(wall - side * 0.1), -97.4, wall.max(wall - side * 0.1), -93.0]),
                y + 1.9,
                y + 2.7,
            );
            for i in 0..4 {
                let at = a.lerp(b, 0.2 + 0.2 * i as f32) + Vec2::new(side * 1.1, 0.4);
                m.show(
                    Mat::Gold,
                    rect([at.x - 0.2, at.y - 0.2, at.x + 0.2, at.y + 0.2]),
                    y + 0.4,
                    y + 0.48,
                );
                m.show(
                    Mat::Gold,
                    rect([at.x + side * 0.16, at.y - 0.2, at.x + side * 0.2, at.y + 0.2]),
                    y + 0.48,
                    y + 0.95,
                );
            }
        }
        for at in [a, a.lerp(b, 0.5), b] {
            m.solid(
                Mat::Cream,
                rect([at.x - 0.1, at.y - 0.1, at.x + 0.1, at.y + 0.1]),
                BOXES[0] + 0.8,
                8.9,
            );
            for &y in &BOXES {
                m.show(
                    Mat::Gold,
                    rect([at.x - 0.18, at.y - 0.18, at.x + 0.18, at.y + 0.18]),
                    y + 2.75,
                    y + 3.0,
                );
            }
        }
        // The cornice over the top tier.
        for (p, q) in [(a, b), (b, c)] {
            m.show(Mat::Cream, Model::band(p, q, 0.55), 8.9, 9.3);
            m.show(Mat::Gold, Model::band(p, q, 0.65), 9.3, 9.45);
        }
    }
}

fn proscenium(m: &mut Model) {
    let [west, east] = SIDES;
    let (s, half, head) = (STAGE, 5.715, STAGE + 10.06);
    // The arch, and under the boxes a door to each wing, and one from the basement into the pit.
    let wing = |x: f32| [x - 0.6, x + 0.6, s - 0.4, s + 2.2];
    let openings = [
        [XC - half, XC + half, s, head],
        wing(XC - 8.9),
        wing(XC + 8.9),
        [-66.9, -65.7, PIT, STAGE - 0.3],
    ];
    along_x(m, Mat::Coral, -99.15, (west, east), 0.5, (BASEMENT, 14.7), &openings);
    for side in [-1.0, 1.0] {
        let x = XC + side * (half + 0.45);
        // A tall cream pilaster on a dark base, with a gilded medallion.
        m.show(Mat::Cream, rect([x - 0.35, -98.95, x + 0.35, -98.65]), s, head + 0.3);
        m.show(Mat::OakFloor, rect([x - 0.42, -98.95, x + 0.42, -98.58]), s, s + 1.4);
        m.show(Mat::Gold, rect([x - 0.3, -98.66, x + 0.3, -98.6]), s + 7.0, s + 7.6);
        m.show(
            Mat::Gold,
            rect([x - 0.45, -98.95, x + 0.45, -98.55]),
            head + 0.3,
            head + 0.65,
        );
        // The main curtain, drawn back.
        let edge = XC + side * half;
        m.show(
            Mat::RedCloth,
            rect([edge.min(edge - side * 0.8), -99.9, edge.max(edge - side * 0.8), -99.75]),
            s,
            head,
        );
    }
    m.show(
        Mat::Gold,
        rect([XC - half - 0.2, -98.92, XC + half + 0.2, -98.7]),
        head,
        head + 0.25,
    );
    m.show(
        Mat::Cream,
        rect([XC - half - 1.0, -98.95, XC + half + 1.0, -98.75]),
        head + 0.65,
        head + 1.0,
    );
    m.show(
        Mat::RedCloth,
        rect([XC - half, -99.7, XC + half, -99.55]),
        head - 1.2,
        head,
    );
    for i in 0..12 {
        let x = XC - half + 2.0 * half * (i as f32 + 0.5) / 12.0;
        m.show(
            Mat::Maroon,
            rect([x - 0.3, -99.55, x + 0.3, -99.5]),
            head - 1.6,
            head - 1.0,
        );
    }
}

fn lamps(m: &mut Model) {
    let mut light = |x: f32, y: f32, z: f32, lumens: f32, reach: f32| m.light(Vec2::new(x, z), y, lumens, reach);
    let low = STAGE + 3.6;
    // Lobbies and their rooms.
    light(XC, low, -58.5, 50_000.0, 8.0);
    light(XC, low, -63.5, 50_000.0, 8.0);
    light(XC - 2.0, low, -68.5, 70_000.0, 9.0);
    light(XC + 5.0, BALCONY_BACK + 2.4, -72.0, 40_000.0, 8.0);
    light(-73.0, low, -59.0, 60_000.0, 9.0);
    light(-68.0, low, -62.0, 60_000.0, 9.0);
    light(-51.0, low, -61.0, 60_000.0, 9.0);
    light(XC + 5.2, low - 0.8, -57.0, 15_000.0, 4.0);
    light(-48.5, low - 1.0, -68.0, 30_000.0, 6.0);
    light(-48.5, low - 1.0, -72.5, 30_000.0, 6.0);
    light(-75.2, 0.8, -70.5, 30_000.0, 7.0);
    light(-75.2, 8.0, -70.5, 30_000.0, 8.0);
    // Under the balconies, over the orchestra and the boxes, and up among the balconies.
    light(XC - 7.0, 1.0, -77.5, 30_000.0, 9.0);
    light(XC + 7.0, 1.0, -77.5, 30_000.0, 9.0);
    light(XC - 6.0, 1.0, -84.0, 30_000.0, 9.0);
    light(XC + 6.0, 1.0, -84.0, 30_000.0, 9.0);
    light(XC, 8.0, -92.0, 250_000.0, 20.0);
    light(XC, 11.4, -86.0, 120_000.0, 14.0);
    light(XC - 11.0, 1.0, -95.0, 25_000.0, 7.0);
    light(XC + 11.0, 1.0, -95.0, 25_000.0, 7.0);
    light(XC - 7.0, 7.4, -79.0, 40_000.0, 9.0);
    light(XC + 7.0, 7.4, -79.0, 40_000.0, 9.0);
    light(XC, 12.0, -76.0, 25_000.0, 9.0);
}

pub(super) fn draw(s: &mut Scene) {
    let st = STAGE;
    // Bulbs under the balconies and boxes.
    for b in &BALCONIES {
        for i in 0..22 {
            let x = XC - 10.4 + 20.8 * i as f32 / 21.0;
            s.mat(Mat::SignGlow)
                .lantern(Vec3::new(x, b.low - 0.72, b.edge(x) - 0.15), 0.05);
        }
    }
    for side in [-1.0, 1.0] {
        let [a, b, _] = box_line(side);
        for &y in &BOXES[1..] {
            for i in 0..8 {
                let at = a.lerp(b, (i as f32 + 0.5) / 8.0);
                s.mat(Mat::SignGlow)
                    .lantern(Vec3::new(at.x - side * 0.15, y - 0.72, at.y), 0.05);
            }
            s.mat(Mat::LitGlass)
                .lantern(Vec3::new(XC + side * 10.6, y + 2.4, -95.5), 0.2);
        }
    }
    // The ring of lamps in the ceiling, and two smaller ones by the booth.
    for (x, y, z, radius) in [
        (XC, CEILING - 0.15, -86.0, 1.4),
        (XC - 5.0, CEILING - 0.6, -77.0, 0.75),
        (XC + 5.0, CEILING - 0.6, -77.0, 0.75),
    ] {
        for i in 0..24 {
            let turn = Vec2::from_angle(i as f32 * PI / 12.0) * radius;
            s.mat(Mat::SignGlow).lantern(Vec3::new(x + turn.x, y, z + turn.y), 0.07);
            let next = Vec2::from_angle((i + 1) as f32 * PI / 12.0) * radius * 0.85;
            let here = turn * 0.85;
            s.mat(Mat::Copper).triangle(
                [
                    Vec3::new(x, y + 0.05, z),
                    Vec3::new(x + here.x, y + 0.08, z + here.y),
                    Vec3::new(x + next.x, y + 0.08, z + next.y),
                ],
                Vec3::NEG_Y,
            );
        }
    }
    // The ceiling comes down in an arch to the proscenium.
    let [west, east] = SIDES;
    let arch = |i: usize| {
        let t = i as f32 / 8.0;
        Vec2::new(-91.2 - 7.7 * t, CEILING - 2.6 * t * t)
    };
    for i in 0..8 {
        let (a, b) = (arch(i), arch(i + 1));
        let corners = [
            Vec3::new(west, a.y, a.x),
            Vec3::new(east, a.y, a.x),
            Vec3::new(east, b.y, b.x),
            Vec3::new(west, b.y, b.x),
        ];
        let mat = if i == 0 || i == 7 { Mat::Gold } else { Mat::Maroon };
        s.mat(mat).quad(corners, Vec3::NEG_Y);
    }
    // The ticket lobby's vault, with gilded bands, and the arched head over its doors.
    let vault = |i: usize| {
        let (sin, cos) = (i as f32 * PI / 12.0).sin_cos();
        Vec2::new(XC - 3.9 * cos, st + 3.3 + 1.5 * sin)
    };
    for i in 0..12 {
        let (a, b) = (vault(i), vault(i + 1));
        let inward = Vec3::new(XC - (a.x + b.x) / 2.0, -1.0, 0.0).normalize();
        let strip = |s: &mut Scene, mat, z0: f32, z1: f32, drop: f32| {
            let corners = [
                Vec3::new(a.x, a.y - drop, z0),
                Vec3::new(b.x, b.y - drop, z0),
                Vec3::new(b.x, b.y - drop, z1),
                Vec3::new(a.x, a.y - drop, z1),
            ];
            s.mat(mat).quad(corners, inward);
        };
        strip(s, Mat::Cream, -65.4, -55.2, 0.0);
        for z in [-65.3, -60.6, -55.5] {
            strip(s, Mat::Gold, z, z + 0.25, 0.02);
        }
        // The walls above the spring of the vault, at each end of it.
        for (z, out) in [(-55.25, Vec3::NEG_Z), (-65.35, Vec3::Z)] {
            s.mat(Mat::Trim).quad(
                [
                    Vec3::new(a.x, a.y, z),
                    Vec3::new(b.x, b.y, z),
                    Vec3::new(b.x, st + 3.3, z),
                    Vec3::new(a.x, st + 3.3, z),
                ],
                out,
            );
        }
    }
    // Veins in the marble floor.
    for i in 0..9 {
        let z = -73.6 + 2.2 * i as f32;
        if z < -55.2 {
            s.mat(Mat::Stone)
                .sheet(&rect([XC - 3.9, z, XC + 3.9, z + 0.07]), st + 0.006, true);
        }
    }
    for x in [-2.6, -1.3, 0.0, 1.3, 2.6] {
        s.mat(Mat::Stone)
            .sheet(&rect([XC + x, -71.0, XC + x + 0.07, -55.2]), st + 0.008, true);
    }
    // Chandeliers.
    for (x, y, z) in [
        (XC, st + 3.9, -58.0),
        (XC, st + 3.9, -62.5),
        (XC, st + 3.6, -68.0),
        (-72.5, st + 3.5, -59.0),
        (-68.5, st + 3.5, -59.0),
        (-51.0, st + 3.5, -60.0),
    ] {
        s.mat(Mat::Gold)
            .block(Vec3::new(x, y + 0.45, z), Vec3::X, Vec3::new(0.05, 0.6, 0.05));
        for i in 0..8 {
            let turn = Vec2::from_angle(i as f32 * PI / 4.0) * 0.45;
            s.mat(Mat::LitGlass).lantern(Vec3::new(x + turn.x, y, z + turn.y), 0.07);
        }
        s.mat(Mat::SignGlow).lantern(Vec3::new(x, y - 0.1, z), 0.13);
    }
}
