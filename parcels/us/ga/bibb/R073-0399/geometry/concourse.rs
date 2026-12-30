//! The concourse behind the station, level with its hall: as long as the building, under a pale vault on steel trusses, with the
//! way to the trains in its east wall and a ramp up to the tracks at each end. Beside it, up at the tracks, the trucking
//! platform for the luggage carts, under a lean-to roof. Above it is the room seen through the half-round window.
//!
//! Its size and the ramps are from the plan of 1917 (Railway Age Gazette, 30 March 1917), and how it looked from photos of 1916
//! and 1917. How high the vault is, is a guess that keeps under the measured roof.

use crate::city::world::masonry::Face;

use super::{
    mezzanine,
    plan::*,
    platform::{BEHIND, DOOR_X, PASSAGE},
    yard::TRACKS_AT,
    *,
};

/// The concourse, inside its walls.
const WEST: f32 = BLOCK[2];
pub(super) const EAST: f32 = 607.6;
const NORTH: f32 = 104.4;
const SOUTH: f32 = 194.1;
/// How thick its east and end walls are.
const WALL: f32 = 0.4;
/// The ramps up to the tracks: over which stretch of x, and where each reaches the top.
const RAMP: [f32; 2] = [604.5, EAST];
const HEADS: [f32; 2] = [66.5, 225.9];
/// The ends of the wings, where the ramps and the trucking platform come out into the open.
const OUT: [f32; 2] = [58.1, 234.0];
/// The height of the roof over all this, and of the ceiling under it beside the vault.
const ROOF: f32 = 7.2;
const UNDER: f32 = 7.1;
/// Where the vault starts and how high it rises, and the tops of the piers and of the brick between them.
const SPRING: f32 = 4.7;
const RISE: f32 = 2.2;
const PIER: f32 = 2.4;
const BRICK: f32 = 3.1;
/// How many bays the trusses part it into.
const BAYS: usize = 16;
/// The glazed opening over the doors to the hall: half its width, its foot and its top above the floor.
pub(super) const OPENING: f32 = 4.6;
pub(super) const OPENING_TOP: f32 = 6.6;
const OPENING_FOOT: f32 = 3.0;
/// The doors from the Colored waiting room: the middle of each along z.
pub(super) const TRAIN_DOORS: [f32; 3] = [136.0, 137.35, 138.7];
pub(super) const TRAIN_DOOR: (f32, f32) = (1.15, 2.5);
/// The room behind the half-round window reaches this far east, and each side of the middle.
const REAR: (f32, f32) = (600.5, 9.9);
/// The doorways into it from the gallery, as distances from the middle, and their width.
pub(super) const REAR_DOORS: (f32, f32) = (6.6, 1.5);

/// What the board says: some of the trains of the timetable of 16 December 1949, of which a copy hangs in the station.
const BOARD: [[&str; 2]; 8] = [
    ["107 SAVANNAH 11:30 AM", "107 ATLANTA 11:35 AM"],
    ["2 ATLANTA 11:50 AM", "2 SAVANNAH 12:05 PM"],
    ["1 SAVANNAH 12:45 PM", "1 ATLANTA 1:00 PM"],
    ["1 CINCINNATI 1:10 PM", "1 JACKSONVILLE 1:20 PM"],
    ["17 VIDALIA 2:55 PM", "17 CHICAGO 3:30 PM"],
    ["2 JACKSONVILLE 4:10 PM", "2 CINCINNATI 4:25 PM"],
    ["31 AUGUSTA 5:00 PM", "26 ATLANTA 5:15 PM"],
    ["108 ATLANTA 8:05 PM", "108 SAVANNAH 8:10 PM"],
];

/// The foot of the glass over the doors, above the hall's floor.
pub(super) fn level() -> f32 {
    OPENING_FOOT
}

/// What is left solid of the two wings beside the ramps.
pub(super) fn wing_solids() -> [[f32; 4]; 2] {
    [
        [596.5, OUT[0], RAMP[0] - 0.2, NORTH - WALL],
        [596.5, SOUTH + WALL, RAMP[0] - 0.2, OUT[1]],
    ]
}

fn ramps() -> [[f32; 4]; 2] {
    [[RAMP[0], HEADS[0], RAMP[1], NORTH], [RAMP[0], SOUTH, RAMP[1], HEADS[1]]]
}

/// How high the ground at the tracks is above the hall's floor.
fn climb() -> f32 {
    TRACKS_AT - floor()
}

pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut cellars = vec![(outline([WEST, NORTH, EAST, SOUTH]), floor())];
    cellars.extend(ramps().map(|plan| (outline(plan), floor())));
    cellars
}

/// The middles of the trusses along z. The first and last stand against the end walls.
fn trusses() -> impl Iterator<Item = f32> {
    (0..=BAYS).map(|i| NORTH + 0.3 + (SOUTH - NORTH - 0.6) * i as f32 / BAYS as f32)
}

/// Whether a stretch of the building's side is taken by doors.
fn at_doors(z: f32) -> bool {
    (z - MIDDLE).abs() < 5.4 || (z - TRAIN_DOORS[1]).abs() < 2.6 || !(BLOCK[1] + 0.8..BLOCK[3] - 0.8).contains(&z)
}

/// The stone piers under the trusses, on both sides. None stands before a door or in the way to the trains.
fn piers() -> Vec<[f32; 4]> {
    let mut piers = Vec::new();
    for z in trusses() {
        if !at_doors(z) {
            piers.push([WEST, z - 0.35, WEST + 0.55, z + 0.35]);
        }
        if z < PASSAGE[1] - 0.4 || z > PASSAGE[3] + 0.4 {
            piers.push([EAST - 0.55, z - 0.35, EAST, z + 0.35]);
        }
    }
    // Where the ramps begin, the row at that side stops.
    piers.retain(|p| p[0] < WEST + 0.1 || p[1] > NORTH + 0.5 && p[3] < SOUTH - 0.5);
    piers
}

/// Benches in the bays on the building's side.
fn benches() -> Vec<[f32; 4]> {
    let at: Vec<f32> = trusses().collect();
    at.windows(2)
        .filter(|w| !w.iter().any(|z| at_doors(*z)))
        .map(|w| [WEST + 0.06, w[0] + 0.6, WEST + 0.62, w[1] - 0.6])
        .collect()
}

/// The walls round the concourse and along the ramps: plan, foot and top above the hall's floor.
fn sides() -> Vec<Block> {
    let mut sides = Vec::new();
    // Towards the tracks, with the way into the passage under a beam.
    let way = [((PASSAGE[1] + PASSAGE[3]) / 2.0, PASSAGE[3] - PASSAGE[1], -3.0, 2.7)];
    for (from, to, low, high) in pierced((NORTH - WALL, SOUTH + WALL), (-1.0, ROOF), &way) {
        sides.push(([EAST, from, EAST + WALL, to], low, high));
    }
    // Past the ends of the main block, before the wings.
    sides.push(([596.5, NORTH - WALL, WEST, BLOCK[1]], -1.0, ROOF));
    sides.push(([596.5, BLOCK[3], WEST, SOUTH + WALL], -1.0, ROOF));
    // The ends, as far as the ramps.
    for z in [NORTH - WALL, SOUTH] {
        sides.push(([WEST, z, RAMP[0], z + WALL], -1.0, ROOF));
    }
    sides
}

/// The low walls beside the ramps, with a rail on them where one can stand beside.
fn parapets() -> [[f32; 4]; 2] {
    [
        [EAST, HEADS[0], EAST + 0.12, NORTH - WALL],
        [EAST, SOUTH + WALL, EAST + 0.12, HEADS[1]],
    ]
}

/// The posts of the lean-to over the trucking platform, at the tracks.
fn posts() -> impl Iterator<Item = f32> {
    (0..=28).map(|i| 66.4 + i as f32 * 5.9)
}

pub(super) fn doors() -> Vec<Door> {
    let ids = [
        "station-colored-train-1",
        "station-colored-train-2",
        "station-colored-train-3",
    ];
    ids.into_iter()
        .zip(TRAIN_DOORS)
        .map(|(id, z)| Door {
            id,
            label: "Door to the trains",
            hinge: Vec3::new(DOOR_X + 0.2, floor() + 0.01, z - TRAIN_DOOR.0 / 2.0),
            along: Vec2::Y,
            into: Vec2::X,
            width: TRAIN_DOOR.0,
            height: TRAIN_DOOR.1 - 0.03,
            mat: Mat::OakFloor,
            panes: 1,
            open: false,
        })
        .collect()
}

impl Scene {
    pub(super) fn station_concourse(&mut self) {
        let f = floor();
        // Red concrete, in squares of two feet.
        self.mat(Mat::Terracotta)
            .sheet(&outline([WEST, NORTH, EAST, SOUTH]), f, true);
        for i in 1..17 {
            let x = WEST + i as f32 * 0.6;
            self.mat(Mat::Buff)
                .sheet(&outline([x - 0.008, NORTH, x + 0.008, SOUTH]), f + 0.003, true);
        }
        for i in 1..149 {
            let z = NORTH + i as f32 * 0.6;
            self.mat(Mat::Buff)
                .sheet(&outline([WEST, z - 0.008, EAST, z + 0.008]), f + 0.003, true);
        }
        for (plan, low, high) in sides() {
            self.fill(Mat::Putty, plan, f + low.max(-0.1), f + high);
        }
        self.station_concourse_sides();
        self.station_trusses();
        self.station_ramps();
        self.station_trucking_platform();
        self.station_rear_room();
    }

    /// Brick between stone piers and a long strip of glass above it on the side of the tracks, stone bays with benches on
    /// the other, and the words over the way to the trains.
    fn station_concourse_sides(&mut self) {
        let f = floor();
        let at: Vec<f32> = trusses().collect();
        for w in at.windows(2) {
            let (a, b) = (w[0] + 0.35, w[1] - 0.35);
            let middle = (a + b) / 2.0;
            let foot = if middle > PASSAGE[1] - 2.0 && middle < PASSAGE[3] + 2.0 {
                3.4
            } else {
                0.0
            };
            if foot == 0.0 {
                self.fill(Mat::TanBrick, [EAST - 0.06, a, EAST, b], f, f + BRICK);
                self.fill(Mat::Stone, [EAST - 0.12, a, EAST, b], f + BRICK, f + BRICK + 0.12);
            }
            self.fill(Mat::Glass, [EAST - 0.05, a, EAST, b], f + BRICK + 0.4, f + SPRING - 0.1);
            for i in 0..=6 {
                let z = a + (b - a) * i as f32 / 6.0;
                self.fill(
                    Mat::Ivy,
                    [EAST - 0.09, z - 0.03, EAST, z + 0.03],
                    f + BRICK + 0.4,
                    f + SPRING - 0.1,
                );
            }
        }
        for [a, b, c, d] in piers() {
            self.fill(Mat::Stone, [a, b, c, d], f, f + PIER);
            self.fill(
                Mat::Trim,
                [a - 0.04, b - 0.04, c + 0.04, d + 0.04],
                f + PIER,
                f + PIER + 0.12,
            );
        }
        for [a, b, c, d] in benches() {
            self.fill(Mat::OakFloor, [a, b, c, d], f + 0.38, f + 0.46);
            self.fill(Mat::OakFloor, [a, b, a + 0.06, d], f + 0.46, f + 1.0);
            for z in [b, (b + d) / 2.0 - 0.05, d - 0.1] {
                self.fill(Mat::OakFloor, [a, z, c - 0.05, z + 0.1], f, f + 0.38);
            }
            // A tall window over it, and a frame for the timetables beside that.
            let z = (b + d) / 2.0;
            self.fill(Mat::Trim, [WEST, z - 1.3, WEST + 0.05, z + 1.3], f + 1.7, f + 4.5);
            self.fill(
                Mat::Glass,
                [WEST + 0.05, z - 1.15, WEST + 0.06, z + 1.15],
                f + 1.85,
                f + 4.35,
            );
            for i in -1..=1 {
                self.fill(
                    Mat::Ivy,
                    [
                        WEST + 0.05,
                        z + i as f32 * 0.58 - 0.03,
                        WEST + 0.09,
                        z + i as f32 * 0.58 + 0.03,
                    ],
                    f + 1.85,
                    f + 4.35,
                );
            }
        }
        // The way to the trains: a beam on a pier makes two flat arches of it, a wide one and a narrow one.
        let face = Vec3::NEG_X;
        self.letters(
            Mat::Charcoal,
            "TO TRAINS",
            Vec3::new(EAST - 0.02, f + 3.0, MIDDLE),
            Vec3::Y.cross(face),
            face,
            0.05,
        );
        for z in [PASSAGE[1], PASSAGE[3]] {
            self.fill(Mat::Stone, [EAST - 0.08, z - 0.3, EAST, z + 0.3], f, f + 2.7);
        }
        // The panes over the doors to the hall, seen from both sides.
        let x = DOOR_X + 0.25;
        self.fill(
            Mat::ClearGlass,
            [x - 0.01, MIDDLE - OPENING, x + 0.01, MIDDLE + OPENING],
            f + OPENING_FOOT,
            f + OPENING_TOP,
        );
        for i in 0..=8 {
            let z = MIDDLE - OPENING + i as f32 * OPENING / 4.0;
            let half = if i % 4 == 0 { 0.07 } else { 0.03 };
            self.fill(
                Mat::Ivy,
                [
                    x - 0.05,
                    z.max(MIDDLE - OPENING + half) - half,
                    x + 0.05,
                    z.min(MIDDLE + OPENING - half) + half,
                ],
                f + OPENING_FOOT,
                f + OPENING_TOP,
            );
        }
        for i in 1..4 {
            let y = f + OPENING_FOOT + i as f32 * (OPENING_TOP - OPENING_FOOT) / 4.0;
            self.fill(
                Mat::Ivy,
                [x - 0.04, MIDDLE - OPENING, x + 0.04, MIDDLE + OPENING],
                y - 0.03,
                y + 0.03,
            );
        }
        // The board of trains, black with white letters, beside the way to them.
        let z = 157.9;
        self.fill(
            Mat::Charcoal,
            [EAST - 0.14, z - 1.6, EAST - 0.06, z + 1.6],
            f + 1.2,
            f + 2.9,
        );
        let right = Vec3::Y.cross(face);
        for (aside, words) in [(-0.8, "ARRIVING TRAINS"), (0.8, "DEPARTING TRAINS")] {
            self.letters(
                Mat::WhitePaint,
                words,
                Vec3::new(EAST - 0.145, f + 2.75, z) + right * aside,
                right,
                face,
                0.013,
            );
        }
        for (i, line) in BOARD.iter().enumerate() {
            for (aside, words) in [(-0.8, line[0]), (0.8, line[1])] {
                self.letters(
                    Mat::WhitePaint,
                    words,
                    Vec3::new(EAST - 0.145, f + 2.52 - i as f32 * 0.16, z) + right * aside,
                    right,
                    face,
                    0.009,
                );
            }
        }
    }

    /// The pale vault, and the steel trusses that carry it on lattice posts.
    fn station_trusses(&mut self) {
        let f = floor();
        let middle = (WEST + EAST) / 2.0;
        let half = (EAST - WEST) / 2.0;
        let over = |turn: f32, inset: f32, z: f32| {
            Vec3::new(
                middle - (half - inset) * turn.cos(),
                f + SPRING + (RISE - inset) * turn.sin(),
                z,
            )
        };
        const PARTS: usize = 12;
        let turn = |i: usize| i as f32 * PI / PARTS as f32;
        for i in 0..PARTS {
            let (a, b) = (turn(i), turn(i + 1));
            let out = -Vec3::new(-((a + b) / 2.0).cos() * RISE, ((a + b) / 2.0).sin() * half, 0.0).normalize();
            self.mat(Mat::Cream).quad(
                [
                    over(a, 0.0, NORTH),
                    over(b, 0.0, NORTH),
                    over(b, 0.0, SOUTH),
                    over(a, 0.0, SOUTH),
                ],
                out,
            );
        }
        // The half-round fields at the ends.
        for (z, out) in [(NORTH + 0.01, Vec3::Z), (SOUTH - 0.01, Vec3::NEG_Z)] {
            for i in 0..PARTS {
                self.mat(Mat::Cream).triangle(
                    [
                        Vec3::new(middle, f + SPRING, z),
                        over(turn(i), 0.0, z),
                        over(turn(i + 1), 0.0, z),
                    ],
                    out,
                );
            }
        }
        for z in trusses() {
            let (outer, inner) = (0.05, 0.42);
            for i in 0..PARTS {
                let (a, b) = (turn(i), turn(i + 1));
                self.rod(Mat::Metal, over(a, outer, z), over(b, outer, z), 0.07);
                self.rod(Mat::Metal, over(a, inner, z), over(b, inner, z), 0.07);
                let (p, q) = if i % 2 == 0 { (outer, inner) } else { (inner, outer) };
                self.rod(Mat::Metal, over(a, p, z), over(b, q, z), 0.035);
            }
            // The lattice posts on the piers.
            for (x, way) in [(WEST, 1.0), (EAST, -1.0)] {
                let foot = if piers()
                    .iter()
                    .any(|p| p[1] < z && p[3] > z && (p[0] < middle) == (x < middle))
                {
                    PIER + 0.12
                } else {
                    3.5
                };
                let p = |aside: f32, y: f32| Vec3::new(x + way * aside, f + y, z);
                for aside in [0.08, 0.42] {
                    self.rod(Mat::Metal, p(aside, foot), p(aside, SPRING), 0.07);
                }
                let steps = ((SPRING - foot) / 0.4) as usize;
                for k in 0..steps {
                    let (a, b) = if k % 2 == 0 { (0.08, 0.42) } else { (0.42, 0.08) };
                    let y = |k: usize| foot + (SPRING - foot) * k as f32 / steps as f32;
                    self.rod(Mat::Metal, p(a, y(k)), p(b, y(k + 1)), 0.035);
                }
            }
        }
        // Lanterns on rods down the middle, one in every other bay.
        for z in trusses().skip(1).step_by(2) {
            let z = z + (SOUTH - NORTH) / BAYS as f32 / 2.0;
            self.rod(
                Mat::Metal,
                Vec3::new(middle, f + 5.1, z),
                Vec3::new(middle, f + SPRING + RISE, z),
                0.03,
            );
            self.mat(Mat::Metal)
                .tuft(Vec3::new(middle, f + 5.05, z), Vec3::new(0.26, 0.1, 0.26));
            self.mat(Mat::SignGlow)
                .tuft(Vec3::new(middle, f + 4.9, z), Vec3::new(0.22, 0.2, 0.22));
        }
    }

    /// The ramps in their open cuts: white walls, rails of pipe, and lamps down the middle.
    fn station_ramps(&mut self) {
        let f = floor();
        let up = f + climb();
        for (k, plan) in ramps().into_iter().enumerate() {
            let [x0, z0, x1, z1] = plan;
            let (a, b) = if k == 0 { (up, f) } else { (f, up) };
            self.mat(Mat::Concrete).quad(
                [
                    Vec3::new(x0, a, z0),
                    Vec3::new(x1, a, z0),
                    Vec3::new(x1, b, z1),
                    Vec3::new(x0, b, z1),
                ],
                Vec3::Y,
            );
            // The wing's own wall beside it.
            let [from, to] = [[OUT[0], NORTH - WALL], [SOUTH + WALL, OUT[1]]][k];
            self.fill(Mat::Trim, [x0 - 0.2, from, x0, to], f - 0.1, f + UNDER);
            for z in (0..5).map(|i| z0 + 4.0 + i as f32 * 7.5) {
                let x = (x0 + x1) / 2.0;
                self.rod(Mat::Metal, Vec3::new(x, f + 6.1, z), Vec3::new(x, f + UNDER, z), 0.03);
                self.mat(Mat::SignGlow)
                    .tuft(Vec3::new(x, f + 6.0, z), Vec3::new(0.26, 0.12, 0.26));
            }
        }
        for plan in parapets() {
            self.fill(Mat::Trim, plan, f - 0.1, up + 0.1);
            let x = (plan[0] + plan[2]) / 2.0;
            for y in [0.55, 1.05] {
                self.rod(
                    Mat::Metal,
                    Vec3::new(x, up + y, plan[1]),
                    Vec3::new(x, up + y, plan[3]),
                    0.06,
                );
            }
            let count = ((plan[3] - plan[1]) / 2.0) as usize;
            for i in 0..=count {
                let z = plan[1] + (plan[3] - plan[1]) * i as f32 / count as f32;
                self.rod(Mat::Metal, Vec3::new(x, up + 0.05, z), Vec3::new(x, up + 1.05, z), 0.05);
            }
        }
    }

    /// The trucking platform, level with the tracks, and the arches of steel that carry its roof beside track 1.
    fn station_trucking_platform(&mut self) {
        let f = floor();
        let up = f + climb();
        for (from, to) in [(OUT[0], PASSAGE[1]), (PASSAGE[3], OUT[1])] {
            self.mat(Mat::Concrete)
                .sheet(&outline([EAST + 0.12, from, BEHIND, to]), up + 0.012, true);
        }
        self.fill(
            Mat::Concrete,
            [EAST + WALL, PASSAGE[1], BEHIND, PASSAGE[3]],
            up - 0.3,
            up + 0.012,
        );
        // Painted brick on the building's back, with green doors that stay shut and arched windows between them.
        self.fill(
            Mat::TanBrick,
            [EAST + WALL, NORTH - WALL, EAST + WALL + 0.03, SOUTH + WALL],
            up,
            f + UNDER,
        );
        let face = Face::east(EAST + WALL + 0.03, MIDDLE, up);
        for i in 0..14 {
            let aside = (i as f32 - 6.5) * 6.2;
            if i % 5 == 2 {
                self.on_face(Mat::Ivy, face, aside, (0.0, 2.6), 1.9, 0.0, 0.05);
                self.on_face(Mat::Glass, face, aside, (1.4, 2.4), 1.4, 0.05, 0.01);
            } else {
                self.glazing(face, aside, (0.9, 2.5), 1.6, (3, 3), Mat::Ivy);
            }
        }
        let at: Vec<f32> = posts().collect();
        let x = BEHIND - 0.23;
        for (i, &z) in at.iter().enumerate() {
            self.fill(Mat::Metal, [x - 0.12, z - 0.12, x + 0.12, z + 0.12], up, f + UNDER);
            // A curved bracket back to the roof, and a round arch to the next post.
            let bend = |k: usize| {
                let (sin, cos) = (k as f32 * PI / 8.0).sin_cos();
                Vec3::new(x - 1.6 * (1.0 - cos), up + 2.4 + (UNDER - climb() - 2.45) * sin, z)
            };
            for k in 0..4 {
                self.rod(Mat::Metal, bend(k), bend(k + 1), 0.08);
            }
            let Some(&next) = at.get(i + 1) else { continue };
            let (middle, half) = ((z + next) / 2.0, (next - z) / 2.0 - 0.12);
            let rim = |k: usize| {
                let (sin, cos) = (k as f32 * PI / 10.0).sin_cos();
                Vec3::new(x, up + 2.5 + 1.6 * sin, middle - half * cos)
            };
            for k in 0..10 {
                self.rod(Mat::Metal, rim(k), rim(k + 1), 0.08);
            }
            // Lattice in the corners over it.
            for side in [-1.0, 1.0] {
                for (a, b) in [(0.98, 0.62), (0.98, 0.8)] {
                    let foot = Vec3::new(x, up + 2.5 + 1.6 * (1.0_f32 - b * b).sqrt(), middle + side * half * b);
                    self.rod(
                        Mat::Metal,
                        foot,
                        Vec3::new(x, f + UNDER, middle + side * half * a),
                        0.035,
                    );
                }
            }
        }
        self.fill(
            Mat::Charcoal,
            [x - 0.14, at[0], x + 0.14, at[at.len() - 1]],
            f + UNDER - 0.25,
            f + UNDER,
        );
        // The boards under the roof, over the ramps and this platform.
        for plan in [
            [RAMP[0], OUT[0], EAST, NORTH - WALL],
            [RAMP[0], SOUTH + WALL, EAST, OUT[1]],
            [EAST, 66.0, BEHIND, 229.0],
        ] {
            self.mat(Mat::Bark).sheet(&outline(plan), f + UNDER, false);
        }
        // Lamps under it.
        for z in posts().step_by(3) {
            self.mat(Mat::SignGlow)
                .tuft(Vec3::new(610.2, f + UNDER - 0.12, z), Vec3::new(0.24, 0.1, 0.24));
        }
    }

    /// The room that shows through the half-round window, with a window of its own behind.
    fn station_rear_room(&mut self) {
        let f = floor();
        let (x, half) = REAR;
        let [y, top] = [f + mezzanine::LEVEL, f + mezzanine::LEVEL + 3.1];
        let [z0, z1] = [MIDDLE - half, MIDDLE + half];
        self.fill(Mat::OakFloor, [DOOR_X, z0, x, z1], y - 0.25, y);
        self.mat(Mat::Trim).sheet(&outline([DOOR_X, z0, x, z1]), top, false);
        for plan in [
            [x, z0 - 0.2, x + 0.2, z1 + 0.2],
            [597.5, z0 - 0.2, x, z0],
            [597.5, z1, x, z1 + 0.2],
        ] {
            self.fill(Mat::Cream, plan, y - 0.25, top);
        }
        let face = Face::between(vec2(x - 0.02, MIDDLE - 1.0), vec2(x - 0.02, MIDDLE + 1.0), y);
        self.lunette(Mat::LitWindow, face, 0.0, 1.0, 2.0, 0.02);
        self.arch_band(Mat::Trim, face, 0.0, 1.0, 2.0, 0.25, 0.08);
        for v in [-1.0, 0.0, 1.0] {
            self.on_face(Mat::Metal, face, v, (1.0, 2.7), 0.07, 0.02, 0.05);
        }
        self.mat(Mat::SignGlow)
            .tuft(Vec3::new(598.8, top - 0.1, MIDDLE), Vec3::new(0.3, 0.1, 0.3));
    }

    /// Its roof, which stands above that of the concourse, as seen from outside.
    pub(super) fn station_rear_roof(&mut self) {
        let f = floor();
        let (x, half) = REAR;
        let plan = [597.5, MIDDLE - half - 0.2, x + 0.22, MIDDLE + half + 0.2];
        for side in [
            [x + 0.2, plan[1], x + 0.22, plan[3]],
            [plan[0], plan[1], plan[2], plan[1] + 0.02],
            [plan[0], plan[3] - 0.02, plan[2], plan[3]],
        ] {
            self.fill(Mat::Putty, side, f + 7.2, f + 12.1);
        }
        self.mat(Mat::Roof).sheet(&outline(plan), f + 12.1, true);
    }
}
