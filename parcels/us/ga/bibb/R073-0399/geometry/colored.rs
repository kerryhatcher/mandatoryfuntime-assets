//! The north end: the pavilion lettered COLORED WAITING ROOM, the entrance that Black passengers were made to use until the early 1960s,
//! and the covered way behind it, which slopes down to the door of that room. The room itself is in `north.rs`.
//!
//! The pavilion's front and its words are from photos, and so are the walls of the covered way. That it led between the main and the express
//! building to the waiting room is from the plan of 1917. The brick stair that a photo of today shows in it is not on that plan, and left out.

use crate::city::world::masonry::Face;

use super::{plan::*, *};

/// The middle of the pavilion along z, and its front.
pub(super) const Z: f32 = 108.35;
pub(super) const X: f32 = 573.0;
/// The covered way inside: west, north, east and south faces of its walls.
pub(super) const PASSAGE: [f32; 4] = [573.5, 104.95, 592.0, 111.75];
/// Where the outside of its walls ends in the east.
pub(super) const EAST: f32 = PASSAGE[2] + 0.25;

/// Half the width of the arch, and where it springs, above the floor here.
const ARCH: f32 = 1.7;
const SPRING: f32 = 4.1;
/// The heights of the ceiling, and of the pavilion's parapet.
pub(super) const CEILING: f32 = 7.0;
pub(super) const TOP: f32 = 8.4;

/// The words cut in the stone.
const NAME: [&str; 2] = ["COLORED", "WAITING ROOM"];
/// The bronze plaque beside the door, as it reads.
const PLAQUE: [&str; 13] = [
    "MACON TERMINAL STATION",
    "DURING THE ERA OF SEGREGATION",
    "WHEN THIS TERMINAL STATION WAS",
    "BUILT (1916), THE NEGRO PEOPLE",
    "WERE REQUIRED, UNDER THE",
    "JIM CROW LAWS THAT GOVERNED",
    "THE MAJORITY OF SOUTHERN STATES,",
    "TO ENTER THROUGH THIS ENTRYWAY",
    "TO THE \"COLORED WAITING ROOM\"",
    "IN ORDER TO BOARD A TRAIN.",
    "THESE LAWS WERE ENFORCED UNTIL",
    "THE EARLY 1960'S.",
    "",
];

/// The floor here: the height of the ground at the door, which is higher than at the front door.
pub(super) fn base() -> f32 {
    map::ground(Vec2::new(X - 1.0, Z))
}

pub(super) fn cellars() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(outline([X, 104.7, EAST, 112.0]), floor())]
}

pub(super) fn doors() -> Vec<Door> {
    let c = base();
    let leaf = |id, z: f32, along| Door {
        id,
        label: "Door under the words COLORED WAITING ROOM",
        hinge: Vec3::new(X + 0.25, c + 0.01, z),
        along,
        into: Vec2::X,
        width: 1.1,
        height: 2.45,
        mat: Mat::Ivy,
        panes: 1,
        open: false,
    };
    vec![
        leaf("station-colored-left", Z - 1.1, Vec2::Y),
        leaf("station-colored-right", Z + 1.1, Vec2::NEG_Y),
    ]
}

impl Scene {
    /// The pavilion from the street: its stone front, its roof and the words. It is also seen from afar, and then
    /// the arch is not cut through it.
    pub(super) fn station_colored_front(&mut self, open: bool) {
        let c = base();
        let face = Face::west(X, Z, c);
        // The front wall, round the arch.
        for (from, to, low, high) in pierced(
            (104.7, 112.0),
            (-1.0, TOP),
            &[(Z, 2.0 * ARCH, -3.0, SPRING)].map(|h| if open { h } else { (h.0, 0.0, 0.0, 0.0) }),
        ) {
            // The arch's own part is drawn by the spandrels.
            if open && low >= SPRING - 0.01 && (from + to) / 2.0 > Z - ARCH && (from + to) / 2.0 < Z + ARCH {
                self.fill(Mat::Putty, [X, from, X + 0.5, to], c + SPRING + ARCH, c + high);
            } else {
                self.fill(Mat::Putty, [X, from, X + 0.5, to], c + low, c + high);
            }
        }
        if open {
            for (x, out) in [(X, Vec3::NEG_X), (X + 0.5, Vec3::X)] {
                for i in 0..20 {
                    let [a, b] = [i, i + 1].map(|i| -ARCH * (i as f32 * PI / 20.0).cos());
                    let rim = |v: f32| SPRING + (ARCH * ARCH - v * v).max(0.0).sqrt();
                    let p = |v: f32, y: f32| Vec3::new(x, c + y, Z + v);
                    self.mat(Mat::Putty).quad(
                        [p(a, rim(a)), p(b, rim(b)), p(b, SPRING + ARCH), p(a, SPRING + ARCH)],
                        out,
                    );
                }
            }
        }
        // Roof and coping.
        self.mat(Mat::Roof)
            .sheet(&outline([X, 104.7, EAST, 112.0]), c + 7.6, true);
        for plan in [[X + 0.4, 104.7, EAST, 104.95], [PASSAGE[2], 104.95, EAST, 112.0]] {
            self.fill(Mat::Putty, plan, c + CEILING, c + TOP);
        }
        self.on_face(Mat::Trim, face, 0.0, (TOP - 0.25, TOP), 7.5, -0.1, 0.25);
        // The two pilasters, their capitals and the cornice over them.
        for side in [-2.6, 2.6] {
            self.on_face(Mat::Stone, face, side, (0.0, 0.5), 1.0, 0.0, 0.22);
            self.on_face(Mat::Putty, face, side, (0.5, 5.9), 0.8, 0.0, 0.15);
            self.on_face(Mat::Trim, face, side, (5.9, 6.2), 0.95, 0.0, 0.25);
        }
        self.on_face(Mat::Trim, face, 0.0, (6.25, 6.55), 6.4, 0.0, 0.35);
        self.arch_band(Mat::Trim, face, 0.0, SPRING, ARCH, 0.4, 0.12);
        self.on_face(Mat::Trim, face, 0.0, (SPRING + ARCH + 0.1, 6.25), 0.45, 0.0, 0.2);
        for (line, y) in NAME.into_iter().zip([7.55, 7.0]) {
            self.letters(Mat::Charcoal, line, face.at(0.0, y, 0.03), face.right, face.out, 0.065);
        }
        if !open {
            self.on_face(Mat::Glass, face, 0.0, (0.0, SPRING), 2.0 * ARCH, 0.0, 0.03);
            self.lunette(Mat::Glass, face, 0.0, SPRING, ARCH, 0.02);
        }
    }

    /// The glazing and green frames in the arch, the lanterns, the plaque and the covered way.
    pub(super) fn station_colored(&mut self) {
        let c = base();
        let face = Face::west(X, Z, c);
        // The arch: a fanlight, a canopy, two panes over the doors and a light each side of them.
        self.lunette(Mat::ClearGlass, face, 0.0, SPRING, ARCH, -0.2);
        for i in 1..4 {
            let (s, k) = (i as f32 * PI / 4.0).sin_cos();
            self.bar(
                Mat::Ivy,
                face,
                (k * ARCH * 0.999, SPRING + s * ARCH),
                (k * ARCH * 0.999, SPRING),
                -0.2,
                0.07,
            );
        }
        self.arch_band(Mat::Ivy, face, 0.0, SPRING, ARCH - 0.1, 0.1, 0.0);
        self.on_face(Mat::ClearGlass, face, 0.0, (2.5, SPRING), 2.0 * ARCH, -0.2, 0.02);
        for side in [-1.0, 1.0] {
            self.on_face(Mat::ClearGlass, face, side * 1.4, (0.0, 2.5), 0.6, -0.2, 0.02);
            for at in [1.1, ARCH - 0.04] {
                self.on_face(Mat::Ivy, face, side * at, (0.0, SPRING), 0.08, -0.22, 0.08);
            }
        }
        for y in [2.55, SPRING - 0.05] {
            self.on_face(Mat::Ivy, face, 0.0, (y - 0.06, y + 0.06), 2.0 * ARCH, -0.22, 0.1);
        }
        self.on_face(Mat::Ivy, face, 0.0, (2.6, SPRING), 0.08, -0.22, 0.08);
        self.on_face(
            Mat::Ivy,
            face,
            0.0,
            (SPRING, SPRING + 0.25),
            2.0 * ARCH + 0.3,
            0.0,
            0.55,
        );
        for side in [-1.0, 1.0] {
            // A black wall lantern on each pilaster.
            let at = side * 2.6;
            self.on_face(Mat::Metal, face, at, (2.9, 3.0), 0.12, 0.15, 0.3);
            self.on_face(Mat::LitGlass, face, at, (3.0, 3.5), 0.25, 0.3, 0.25);
            self.on_face(Mat::Metal, face, at, (3.5, 3.62), 0.4, 0.22, 0.4);
            self.on_face(Mat::Metal, face, at, (2.6, 2.95), 0.08, 0.15, 0.08);
        }
        // The plaque, on the right of the door.
        self.on_face(Mat::Gold, face, 2.6, (1.45, 2.2), 0.86, 0.15, 0.02);
        self.on_face(Mat::Bark, face, 2.6, (1.48, 2.17), 0.8, 0.17, 0.01);
        for (i, line) in PLAQUE.into_iter().enumerate() {
            self.letters(
                Mat::Gold,
                line,
                face.at(2.6, 2.12 - i as f32 * 0.05, 0.182),
                face.right,
                face.out,
                0.004,
            );
        }
    }

    /// A rail from one foot to the other, with rings between it and the floor.
    pub(super) fn station_balustrade(&mut self, from: Vec3, to: Vec3) {
        let long = from.distance(to);
        let along = (to - from) / long;
        self.rod(Mat::Metal, from + Vec3::Y * 1.05, to + Vec3::Y * 1.05, 0.09);
        self.rod(Mat::Metal, from + Vec3::Y * 0.2, to + Vec3::Y * 0.2, 0.05);
        let count = (long / 0.44).floor() as usize;
        for i in 0..count {
            let foot = from + along * (i as f32 + 0.5) * long / count as f32;
            let centre = foot + Vec3::Y * 0.65;
            let flat = Vec3::new(along.x, 0.0, along.z).normalize_or(Vec3::X);
            let ring = |j: usize| {
                let (sin, cos) = (j as f32 * PI / 6.0).sin_cos();
                centre + flat * cos * 0.18 + Vec3::Y * sin * 0.18
            };
            for j in 0..12 {
                self.rod(Mat::Metal, ring(j), ring(j + 1), 0.03);
            }
            self.rod(Mat::Metal, foot, foot + along * 0.2 + Vec3::Y * 1.05, 0.03);
        }
    }
}
