//! First Presbyterian Church's fellowship hall of 1994, on the courtyard's south side. The map has it as a
//! building of its own, so it is a model of its own. It is drawn with the church's shapes and colours.

use crate::city::{
    world::{art::Shape, parcel::*, parcels::first_presbyterian_church::draw::*},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "682 Mulberry St",
    evidence: &[
        Evidence {
            what: "Outline",
            known: Known::Seen,
            from: "OpenStreetMap way 1283524266",
        },
        Evidence {
            what: "Heights of the eaves and roof",
            known: Known::Measured,
            from: "USGS lidar survey",
        },
        Evidence {
            what: "The two arches into a porch, the triple windows over them, corbels and colour",
            known: Known::Seen,
            from: "Photos on fpcmacon.org, 2024 and 2025",
        },
        Evidence {
            what: "Steps and porch floor, the south-west doors and their awning roof, the round window and roof colour",
            known: Known::Seen,
            from: "The church architect's renderings, which may differ from what was built",
        },
        Evidence {
            what: "The porch's depth and doors, every side but the north, and the low strip along the west",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-78.0, 47.0),
    open_ground: false,

    doors: Vec::new,

    cellars: Vec::new,
    tops,

    contents: Scene::fpc_hall,
    ground: |_, _| {},
};

/// The front with the arches, the way in at the south-west corner, and the back of the porch.
const FRONT: f32 = 27.7;
const WEST_DOOR: f32 = 31.3;
const PORCH_BACK: f32 = 29.7;
/// The middles of the two arches, and their width.
const ARCHES: [f32; 2] = [-93.7, -87.6];
const WIDE: f32 = 3.8;
const PORCH_FLOOR: f32 = 0.8;

/// The height of the courtyard in front of the hall, above the church's datum.
fn base() -> f32 {
    map::ground(Vec2::new(-91.0, 28.0)) - datum()
}

/// Its parts behind the porch, with the height of each.
const PARTS: [([f32; 4], f32); 4] = [
    ([-106.3, -100.7, 31.3, 60.8], 8.5),
    ([-100.7, -96.7, 33.6, 60.7], 10.5),
    ([-96.7, -84.6, 34.0, 60.6], 12.0),
    ([-84.6, -68.4, 33.3, 60.5], 12.0),
];
/// The front part that holds the porch, between the porch's back and the flat roof.
const PROJECTION: [f32; 4] = [-96.7, -84.6, PORCH_BACK, 34.0];
/// The solid wall between and beside the arches.
const PIERS: [[f32; 2]; 3] = [[-96.7, -95.6], [-91.8, -89.5], [-85.7, -84.6]];

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    let mut tops: Vec<_> = PARTS
        .iter()
        .map(|&(rect, top)| (plan(rect), datum() + base() + top))
        .collect();
    tops.push((plan([-96.7, -84.6, FRONT, 34.0]), datum() + base() + 12.0));
    tops
}

impl Scene {
    fn fpc_hall(&mut self) {
        self.go_to([-90.0, 40.0]);
        self.fpc_hall_shell();
        self.fpc_hall_front();
        self.fpc_hall_west();
        // Plain windows on the sides that were not seen.
        for x in [-103.0, -96.0, -89.0, -82.0, -75.0] {
            let z = if x < -100.7 { 60.8 } else { 60.7 };
            for y in [base() + 1.2, base() + 4.8] {
                self.fpc_sash(Face::South(z), x, [y, y + 1.6], 1.1, [3, 3]);
            }
        }
        for z in [37.0, 43.0, 49.0, 55.0] {
            self.fpc_sash(Face::East(-68.4), z, [base() + 5.0, base() + 6.8], 1.1, [3, 3]);
        }
    }

    fn fpc_hall_shell(&mut self) {
        for (rect, top) in PARTS {
            let top = base() + top;
            self.fpc_shell_box(STUCCO, &plan(rect), top);
            self.fpc_box(DARK, [rect[0], rect[1]], [top - 0.05, top + 0.1], [rect[2], rect[3]]);
        }
        let [x0, x1, z0, z1] = PROJECTION;
        // The front part: sides, the wall over the arches, and its roof rising to the flat one behind.
        let (eave, top) = (base() + 8.5, base() + 12.0);
        self.fpc_shell_box(STUCCO, &plan([x0, x1, z0, z1]), eave);
        let low = base() - 2.0;
        for face in [Face::West(x0), Face::East(x1)] {
            self.fpc_slab(STUCCO, face, [FRONT, PORCH_BACK], [low, eave], 0.0);
            self.fpc_poly(STUCCO, face, &[[FRONT, eave], [34.0, eave], [34.0, top]], 0.0);
        }
        let front = Face::North(FRONT);
        for [a, b] in PIERS {
            self.fpc_slab(STUCCO, front, [a, b], [low, base() + 4.3], 0.0);
        }
        // Over each arch, up to the sill line.
        let spring = base() + 4.3 - WIDE / 2.0;
        for x in ARCHES {
            for i in 0..16 {
                let p = |i: usize| {
                    let (sin, cos) = (PI * i as f32 / 16.0).sin_cos();
                    [x - WIDE / 2.0 * cos, spring + WIDE / 2.0 * sin]
                };
                let (l, r) = (p(i), p(i + 1));
                self.fpc_poly(STUCCO, front, &[l, r, [r[0], base() + 4.3], [l[0], base() + 4.3]], 0.0);
            }
        }
        self.fpc_slab(STUCCO, front, [x0, x1], [base() + 4.3, eave], 0.0);
        let roof = [
            at(x0 - 0.2, eave, FRONT - 0.3),
            at(x1 + 0.2, eave, FRONT - 0.3),
            at(x1 + 0.2, top + 0.1, 34.0),
            at(x0 - 0.2, top + 0.1, 34.0),
        ];
        let up = Vec3::new(0.0, 6.3, -3.6).normalize();
        self.fpc_quad(HALL_ROOF, roof, up);
        self.fpc_quad(TRIM, roof.map(|p| p - Vec3::Y * 0.12), -up);
        self.fpc_beam(
            DARK,
            at(x0 - 0.2, eave - 0.05, FRONT - 0.3),
            at(x1 + 0.2, eave - 0.05, FRONT - 0.3),
            0.22,
        );
    }

    fn fpc_hall_front(&mut self) {
        let base = base();
        let [x0, x1] = [-96.7, -84.6];
        let front = Face::North(FRONT);
        // The porch: its floor, steps, ceiling, and the doors at its back.
        self.fpc_box(GRANITE, [x0, x1], [base - 0.4, base + PORCH_FLOOR], [FRONT, PORCH_BACK]);
        for i in 0..5 {
            let z = FRONT - 0.44 * i as f32;
            self.fpc_box(
                GRANITE,
                [x0, x1],
                [base - 0.4, base + PORCH_FLOOR - 0.16 * i as f32],
                [z - 0.44, z],
            );
        }
        self.fpc_box(TRIM, [x0, x1], [base + 4.3, base + 4.36], [FRONT + 0.02, PORCH_BACK]);
        let back = Face::North(PORCH_BACK);
        self.fpc_slab(SHADE, back, [x0, x1], [base + PORCH_FLOOR, base + 4.3], 0.01);
        for x in ARCHES {
            self.fpc_slab(TRIM, back, [x - 1.15, x + 1.15], [base + PORCH_FLOOR, base + 3.5], 0.03);
            for side in [-0.52, 0.52] {
                self.fpc_slab(
                    DOOR,
                    back,
                    [x + side - 0.48, x + side + 0.48],
                    [base + PORCH_FLOOR, base + 3.35],
                    0.05,
                );
                self.fpc_slab(
                    GLASS,
                    back,
                    [x + side - 0.25, x + side + 0.25],
                    [base + 2.0, base + 3.0],
                    0.06,
                );
            }
            self.fpc_ring(
                TRIM,
                front,
                [x, base + 4.3 - WIDE / 2.0],
                [WIDE / 2.0, 0.22],
                [0.0, PI],
                0.05,
            );
        }
        // The black rails on the steps.
        for x in [x0 + 0.2, -92.9, -88.4, x1 - 0.2] {
            self.fpc_beam(
                IRON,
                at(x, base + 0.95, FRONT - 2.2),
                at(x, base + PORCH_FLOOR + 0.95, FRONT),
                0.06,
            );
            for (z, y) in [(FRONT - 2.1, 0.0), (FRONT - 0.1, PORCH_FLOOR)] {
                self.fpc_beam(IRON, at(x, base + y, z), at(x, base + y + 0.97, z), 0.05);
            }
        }
        // The sill line, the triple window over each arch, and the lantern between.
        self.fpc_slab(TRIM, front, [x0, x1], [base + 4.9, base + 5.1], 0.14);
        for x in ARCHES {
            self.fpc_round_window(front, x, [base + 5.2, base + 8.0], 1.3);
            for side in [-1.2, 1.2] {
                self.fpc_round_window(front, x + side, [base + 5.2, base + 7.2], 0.8);
            }
            self.fpc_ring(TRIM, front, [x, base + 7.35], [0.2, 0.06], [0.0, 2.0 * PI], 0.09);
        }
        self.fpc_box(IRON, [-90.75, -90.55], [base + 3.6, base + 4.0], [FRONT - 0.2, FRONT]);
        self.mat(Mat::SignGlow).block(
            at(-90.65, base + 3.8, FRONT - 0.22),
            Vec3::X,
            Vec3::new(0.14, 0.28, 0.06),
        );
        for x in [x0 + 0.35, -90.65, x1 - 0.35] {
            self.fpc_slab(STUCCO, front, [x - 0.35, x + 0.35], [base, base + 8.4], 0.12);
        }
        self.fpc_corbels(SHADE, front, [x0 + 0.8, base + 8.3], [-91.1, base + 8.3]);
        self.fpc_corbels(SHADE, front, [-90.2, base + 8.3], [x1 - 0.8, base + 8.3]);
    }

    /// The plain wall to the west, with its blind arch and round window, and the doors at the corner.
    fn fpc_hall_west(&mut self) {
        let base = base();
        let recess = Face::North(33.6);
        self.fpc_arch(TRIM, recess, -98.7, 1.9, [base + 1.0, base + 7.0], 0.04);
        self.fpc_arch(SHADE, recess, -98.7, 1.66, [base + 1.1, base + 6.9], 0.05);
        self.fpc_corbels(SHADE, recess, [-100.2, base + 8.4], [-97.2, base + 8.4]);
        let round = [
            Shape::Ellipse(0xece8da, [50.0, 50.0], [50.0, 50.0], 0.0),
            Shape::Ellipse(0x182030, [50.0, 50.0], [38.0, 38.0], 0.0),
            Shape::rect(0xece8da, [46.0, 12.0, 54.0, 88.0]),
            Shape::rect(0xece8da, [12.0, 46.0, 88.0, 54.0]),
        ];
        self.fpc_picture(recess, [-98.2, base + 9.9], 0.03, [100.0, 100.0], 4.0, &round);
        let face = Face::North(WEST_DOOR);
        let x = -102.75;
        self.fpc_box(GRANITE, [x - 1.85, x + 1.85], [base - 0.4, base], [29.0, WEST_DOOR]);
        for i in 0..5 {
            let z = WEST_DOOR - 0.46 * i as f32;
            self.fpc_box(
                GRANITE,
                [x - 1.85, x + 1.85],
                [base - 0.4, base + PORCH_FLOOR - 0.16 * i as f32],
                [z - 0.46, z],
            );
        }
        self.fpc_slab(
            TRIM,
            face,
            [x - 1.25, x + 1.25],
            [base + PORCH_FLOOR, base + 3.55],
            0.05,
        );
        for side in [-0.57, 0.57] {
            self.fpc_slab(
                DOOR,
                face,
                [x + side - 0.52, x + side + 0.52],
                [base + PORCH_FLOOR, base + 3.4],
                0.07,
            );
            self.fpc_slab(
                GLASS,
                face,
                [x + side - 0.28, x + side + 0.28],
                [base + 2.1, base + 3.1],
                0.08,
            );
        }
        for side in [-1.8, 1.8] {
            self.fpc_beam(
                IRON,
                at(x + side, base + 0.95, 29.1),
                at(x + side, base + PORCH_FLOOR + 0.95, WEST_DOOR),
                0.06,
            );
        }
        // Its curved roof of dark green.
        for i in 0..8 {
            let p = |i: usize| {
                let t = i as f32 / 8.0;
                (base + 3.8 + 1.3 * (1.0 - t).powi(2), WEST_DOOR - 1.5 * t)
            };
            let ((y0, z0), (y1, z1)) = (p(i), p(i + 1));
            let slope = [
                at(x - 2.1, y0, z0),
                at(x + 2.1, y0, z0),
                at(x + 2.1, y1, z1),
                at(x - 2.1, y1, z1),
            ];
            let up = Vec3::new(0.0, z0 - z1, y1 - y0).normalize();
            let up = if up.y < 0.0 { -up } else { up };
            self.fpc_quad(0x2c4438, slope, up);
            self.fpc_quad(TRIM, slope.map(|p| p - Vec3::Y * 0.08), -up);
        }
        self.fpc_box(
            DARK,
            [x - 2.1, x + 2.1],
            [base + 3.65, base + 3.85],
            [WEST_DOOR - 1.56, WEST_DOOR - 1.44],
        );
    }
}
