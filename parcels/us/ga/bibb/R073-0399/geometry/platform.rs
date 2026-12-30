//! The passage under the tracks, which the station's builders called the subway, and the six stairs from it to the platforms.
//!
//! Its line, width and stairs are from the plan of 1917. Pale marble walls, the flat ceiling with deep beams, the two flat
//! arches from the concourse with TO TRAINS over them, and the glazed steel screens before the stairs with the numbers of the
//! gates are seen in photos of the time. How high it is, is worked out from the ground at the tracks: see `yard.rs`.

use super::{
    concourse,
    yard::{PLATFORM_AT, PLATFORMS, TRACKS_AT},
    *,
};

/// The back of the main block, and of the trucking platform.
pub(super) const DOOR_X: f32 = 597.0;
pub(super) const BEHIND: f32 = 612.7;
/// The doorway from the hall to the concourse: width and height.
pub(super) const DOORWAY: (f32, f32) = (3.6, 2.6);
/// The passage, from the concourse's wall to just past the last platform.
pub(super) const PASSAGE: [f32; 4] = [concourse::EAST, 143.8, 646.8, 154.7];
/// How far its floor lies under the hall's, and over which stretch of x it slopes down to that.
const DOWN: f32 = 0.6;
const SLOPE: [f32; 2] = [concourse::EAST, 614.6];
/// The underside of the slab that carries the tracks.
const CEILING: f32 = TRACKS_AT - 0.35;
/// The row of piers that parts it into a wide way and a narrow one.
const PIERS_Z: f32 = 150.9;
/// The stairs: half their width, and how far they run from the passage, to the north and to the south.
const STAIR_HALF: f32 = 1.45;
const RUNS: [[f32; 2]; 2] = [[135.3, 143.7], [154.8, 163.6]];
/// The door in the screen before each stair.
const GATE: (f32, f32) = (1.3, 2.2);
/// The doors, by platform, north and south. The first two had other places in an older model.
const GATES: [[&str; 2]; 3] = [
    ["station-platform-north", "station-platform-south"],
    ["station-gate-2-north", "station-gate-2-south"],
    ["station-gate-3-north", "station-gate-3-south"],
];
const LABELS: [&str; 3] = ["Door to platform 1", "Door to platform 2", "Door to platform 3"];
const NAMES: [&str; 3] = [
    "GATE 1  TRACK 1 AND 2",
    "GATE 2  TRACK 3 AND 4",
    "GATE 3  TRACK 5 AND 6",
];

/// The height of the passage's floor.
pub(super) fn low() -> f32 {
    floor() - DOWN
}

/// The openings of the two stairs in the platform whose middle is at `x`.
pub(super) fn stairs(x: f32) -> [[f32; 4]; 2] {
    RUNS.map(|[z0, z1]| [x - STAIR_HALF, z0, x + STAIR_HALF, z1])
}

fn all_stairs() -> impl Iterator<Item = (usize, usize, [f32; 4])> {
    PLATFORMS
        .into_iter()
        .enumerate()
        .flat_map(|(i, x)| stairs(x).into_iter().enumerate().map(move |(k, plan)| (i, k, plan)))
}

pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut cellars = vec![(outline(PASSAGE), low())];
    // Each stair's goes on through the wall beside the passage. Otherwise the ground of the yard, over 3 m higher, is in its doorway.
    cellars.extend(all_stairs().map(|(_, k, plan)| {
        let [x0, z0, x1, z1] = plan;
        let [from, to] = doorway(k);
        (outline([x0, z0.min(from), x1, z1.max(to)]), low())
    }));
    cellars
}

/// Where the wall between the passage and a stair to the north (0) or to the south (1) is along z.
pub(super) fn doorway(k: usize) -> [f32; 2] {
    if k == 0 {
        [RUNS[0][1], PASSAGE[1]]
    } else {
        [PASSAGE[3], RUNS[1][0]]
    }
}

fn piers() -> impl Iterator<Item = [f32; 4]> {
    [612.0, 625.0, 637.6]
        .into_iter()
        .map(|x| [x - 0.35, PIERS_Z - 0.35, x + 0.35, PIERS_Z + 0.35])
}

/// Benches along the walls between the stairs.
fn benches() -> Vec<[f32; 4]> {
    [[622.4, 627.4], [635.1, 640.1]]
        .into_iter()
        .flat_map(|[a, b]| {
            [
                [a, PASSAGE[1] + 0.05, b, PASSAGE[1] + 0.6],
                [a, PASSAGE[3] - 0.6, b, PASSAGE[3] - 0.05],
            ]
        })
        .collect()
}

/// The long walls, with the openings of the gates, and the end: plan, foot and top.
fn sides() -> Vec<([f32; 4], f32, f32)> {
    let [x0, z0, x1, z1] = PASSAGE;
    let gates = PLATFORMS.map(|x| (x, GATE.0, low() - 3.0, low() + GATE.1));
    let mut sides = Vec::new();
    for (a, b) in [(z0 - 0.1, z0), (z1, z1 + 0.1)] {
        sides.extend(
            plan::pierced((x0 + 0.4, x1), (low() - 0.4, CEILING), &gates)
                .into_iter()
                .map(|(from, to, low, high)| ([from, a, to, b], low, high)),
        );
    }
    sides.push(([x1, z0, x1 + 0.2, z1], low() - 0.4, CEILING));
    sides
}

pub(super) fn doors() -> Vec<Door> {
    let f = floor();
    let mut doors = Vec::from(
        [("station-trains-north", -1.0), ("station-trains-south", 1.0)].map(|(id, side)| Door {
            id,
            label: "Door to the concourse",
            hinge: Vec3::new(DOOR_X + 0.2, f + 0.01, MIDDLE + side * DOORWAY.0 / 2.0),
            along: Vec2::new(0.0, -side),
            into: Vec2::X,
            width: DOORWAY.0 / 2.0,
            height: DOORWAY.1 - 0.03,
            mat: Mat::OakFloor,
            panes: 2,
            open: false,
        }),
    );
    // They open into the passage, away from the steps.
    doors.extend(all_stairs().map(|(i, k, [x0, _, x1, _])| Door {
        id: GATES[i][k],
        label: LABELS[i],
        hinge: Vec3::new(
            (x0 + x1 - GATE.0) / 2.0,
            low() + 0.01,
            if k == 0 { PASSAGE[1] + 0.01 } else { PASSAGE[3] - 0.01 },
        ),
        along: Vec2::X,
        into: if k == 0 { Vec2::Y } else { Vec2::NEG_Y },
        width: GATE.0,
        height: GATE.1 - 0.03,
        mat: Mat::Ivy,
        panes: 2,
        open: false,
    }));
    doors
}

impl Scene {
    pub(super) fn station_passage(&mut self) {
        let [x0, z0, x1, z1] = PASSAGE;
        let (f, low) = (floor(), low());
        // Red concrete in large squares, as in the concourse.
        let point = |x: f32, z: f32| {
            Vec3::new(
                x,
                f - DOWN * ((x - SLOPE[0]) / (SLOPE[1] - SLOPE[0])).clamp(0.0, 1.0),
                z,
            )
        };
        self.mat(Mat::Terracotta).quad(
            [
                point(SLOPE[0], z0),
                point(SLOPE[1], z0),
                point(SLOPE[1], z1),
                point(SLOPE[0], z1),
            ],
            Vec3::Y,
        );
        self.mat(Mat::Terracotta)
            .sheet(&outline([SLOPE[1], z0, x1, z1]), low, true);
        self.mat(Mat::Trim).sheet(&outline([x0, z0, x1, z1]), CEILING, false);
        for i in 0..12 {
            let x = 609.8 + i as f32 * 3.2;
            self.fill(Mat::Trim, [x - 0.2, z0, x + 0.2, z1], CEILING - 0.3, CEILING);
        }
        for (plan, low, high) in sides() {
            self.fill(Mat::Putty, plan, low, high);
        }
        for [a, b, c, d] in piers() {
            self.fill(Mat::Putty, [a, b, c, d], low - 0.1, CEILING - 0.3);
        }
        for [a, b, c, d] in benches() {
            self.fill(Mat::Pine, [a, b, c, d], low + 0.4, low + 0.47);
            let back = if b < MIDDLE { b } else { d - 0.06 };
            self.fill(Mat::Pine, [a, back, c, back + 0.06], low + 0.47, low + 1.0);
            for x in [a, (a + c) / 2.0 - 0.05, c - 0.1] {
                self.fill(Mat::OakFloor, [x, b, x + 0.1, d], low, low + 0.4);
            }
            // A framed timetable over it.
            let (wall, out) = if b < MIDDLE { (z0, 1.0) } else { (z1, -1.0) };
            let plate = |proud: f32| {
                if out > 0.0 {
                    [wall, wall + proud]
                } else {
                    [wall - proud, wall]
                }
            };
            for (mat, half, low_, high, proud) in [
                (Mat::OakFloor, 0.7, 1.25, 2.2, 0.04),
                (Mat::Trim, 0.62, 1.33, 2.12, 0.05),
            ] {
                let [p, q] = plate(proud);
                self.fill(
                    mat,
                    [(a + c) / 2.0 - half, p, (a + c) / 2.0 + half, q],
                    low + low_,
                    low + high,
                );
            }
        }
        for (i, k, plan) in all_stairs() {
            self.station_gate(i, k, plan);
        }
        for x in [612.0, 618.5, 625.0, 631.2, 638.0, 644.1] {
            self.mat(Mat::SignGlow)
                .tuft(Vec3::new(x, CEILING - 0.4, 147.5), Vec3::new(0.3, 0.14, 0.3));
        }
    }

    /// A stair to a platform: the glazed screen before it, its steps, its pale walls, and the rail round its opening.
    fn station_gate(&mut self, i: usize, k: usize, [x0, z0, x1, z1]: [f32; 4]) {
        let low = low();
        let x = (x0 + x1) / 2.0;
        let (wall, out) = if k == 0 { (PASSAGE[1], 1.0) } else { (PASSAGE[3], -1.0) };
        let slab = |a: f32, b: f32| {
            [
                (wall + out * a).min(wall + out * b),
                (wall + out * a).max(wall + out * b),
            ]
        };
        // The screen, drawn on the wall: dark steel round panes, beside the door and over it.
        let [p, q] = slab(0.0, 0.04);
        let half = GATE.0 / 2.0;
        for (a, b, foot, head) in [
            (x - 1.4, x - half, 0.0, 2.3),
            (x + half, x + 1.4, 0.0, 2.3),
            (x - 1.4, x + 1.4, 2.2, 2.68),
        ] {
            self.fill(Mat::Ivy, [a, p, b, q], low + foot, low + head);
        }
        let [g, h] = slab(0.04, 0.05);
        for (a, b, foot, head) in [
            (x - 1.32, x - half - 0.08, 0.5, 2.1),
            (x + half + 0.08, x + 1.32, 0.5, 2.1),
            (x - 1.32, x - 0.48, 2.28, 2.6),
            (x - 0.4, x + 0.4, 2.28, 2.6),
            (x + 0.48, x + 1.32, 2.28, 2.6),
        ] {
            self.fill(Mat::Glass, [a, g, b, h], low + foot, low + head);
        }
        // The band with the number of the gate, across the ceiling.
        let [a, b] = slab(0.5, 0.62);
        self.fill(Mat::Trim, [x - 1.5, a, x + 1.5, b], CEILING - 0.42, CEILING - 0.001);
        let facing = Vec3::Z * out;
        self.letters(
            Mat::Charcoal,
            NAMES[i],
            Vec3::new(x, CEILING - 0.21, wall + out * 0.63),
            Vec3::Y.cross(facing),
            facing,
            0.022,
        );

        const STEPS: usize = 22;
        let (tread, rise) = ((z1 - z0) / STEPS as f32, (PLATFORM_AT - low) / STEPS as f32);
        for step in 0..STEPS {
            // From the foot: that is at the south end of a stair that goes up to the north.
            let a = if k == 0 {
                z1 - (step + 1) as f32 * tread
            } else {
                z0 + step as f32 * tread
            };
            let y = low + (step as f32 + 0.5) * rise;
            self.fill(Mat::Concrete, [x0, a, x1, a + tread], y - 0.4, y + 0.04);
        }
        let end = if k == 0 { z1 } else { z0 };
        for (a, b) in [(x0 - 0.1, x0), (x1, x1 + 0.1)] {
            self.fill(Mat::Putty, [a, z0, b, z1], low - 0.2, PLATFORM_AT + 0.1);
            let rail = (a + b) / 2.0;
            self.station_balustrade(
                Vec3::new(rail, PLATFORM_AT + 0.05, z0),
                Vec3::new(rail, PLATFORM_AT + 0.05, z1),
            );
        }
        self.station_balustrade(
            Vec3::new(x0, PLATFORM_AT + 0.05, end),
            Vec3::new(x1, PLATFORM_AT + 0.05, end),
        );
        // A handrail up one side.
        let (foot, head) = if k == 0 { (z1, z0) } else { (z0, z1) };
        self.rod(
            Mat::Metal,
            Vec3::new(x0 + 0.08, low + 0.95, foot),
            Vec3::new(x0 + 0.08, PLATFORM_AT + 0.95, head),
            0.05,
        );
        // The sill in the doorway, between the floor of the passage and the first step.
        let [a, b] = doorway(k);
        self.mat(Mat::Terracotta)
            .sheet(&outline([x - half, a, x + half, b]), low, true);
        // The wall over the screen, under the end of the opening.
        let [a, b] = if k == 0 { [z1, z1 + 0.1] } else { [z0 - 0.1, z0] };
        self.fill(Mat::Putty, [x0, a, x1, b], CEILING, TRACKS_AT);
    }
}
