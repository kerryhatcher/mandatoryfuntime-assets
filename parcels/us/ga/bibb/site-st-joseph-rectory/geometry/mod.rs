//! The rectory of St. Joseph's, west of the church: red brick on a base of grey granite, under dark slates, with
//! gables between two turrets to High Place and to Poplar Street.
//!
//! Heights are the block's own, as on the ground.

use std::f32::consts::{PI, TAU};

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::city::{
    world::parcel::{Detail, Evidence, Known, Parcel},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "St. Joseph's rectory, Poplar Street",
    evidence: &[
        Evidence {
            what: "Plan, the roof's height and the eaves",
            known: Known::Measured,
            from: "OpenStreetMap way 170561484, the county's aerial photo and lidar survey",
        },
        Evidence {
            what: "Granite base, gables, turrets, arched porch, sash windows and chimney",
            known: Known::Seen,
            from: "Photos on Wikimedia Commons, UNF Digital Commons and the NRHP form",
        },
        Evidence {
            what: "Number and places of the windows, sizes of the gables and porches",
            known: Known::Guess,
            from: "",
        },
        Evidence {
            what: "The north and west faces, seen only in part",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-392.0, 368.0),
    open_ground: false,

    doors: Vec::new,

    cellars: Vec::new,
    tops,

    contents: Scene::stj_rectory,
    ground: |_, _| {},
};

/// The house: `[x0, x1, z0, z1]`, and the one-storey porch along its north side.
const HOUSE: [f32; 4] = [-399.4, -384.7, 360.5, 375.8];
const PORCH: [f32; 4] = [-399.2, -386.0, 357.2, 360.5];
/// The top of the granite base, the eaves and the roof's deck.
const BASE: f32 = 25.4;
const EAVES: f32 = 32.2;
const DECK: f32 = 35.7;

fn outline([x0, x1, z0, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(outline(HOUSE), DECK), (outline(PORCH), 27.6)]
}

/// A gable bay between two octagonal turrets with stone spirelets.
fn gable_bay(s: &mut Scene, f: Face) {
    prism(
        s,
        BRICK,
        f,
        &[[-2.6, 18.0], [2.6, 18.0], [2.6, EAVES], [0.0, 36.0], [-2.6, EAVES]],
        [-0.6, 0.35],
    );
    for side in [-1.0, 1.0] {
        bar(s, RUBBLE, f, [side * 2.7, EAVES - 0.1], [0.0, 36.15], 0.22, [0.0, 0.5]);
        let p = f.p(side * 2.85, 0.0, 0.35);
        drum(s, BRICK, [p.x, p.z], (18.0, 0.45), (EAVES + 1.0, 0.45), 8, PI / 8.0);
        drum(
            s,
            RUBBLE,
            [p.x, p.z],
            (EAVES + 0.9, 0.58),
            (EAVES + 1.2, 0.58),
            8,
            PI / 8.0,
        );
        pinnacle(s, RUBBLE, Vec3::new(p.x, EAVES + 1.2, p.z), 0.45, 2.2);
    }
    slab(s, RUBBLE, f, [-0.12, 0.12], [36.0, 36.6], [0.1, 0.4]);
    // A six-lobed round window, and two small round-headed ones over it.
    disc(s, PANE, f, [0.0, 32.3], 0.7, 0.37);
    ring(s, MARBLE, f, [0.0, 32.3], 0.68, 0.84, [0.35, 0.45]);
    for i in 0..6 {
        let way = Vec2::from_angle(i as f32 * TAU / 6.0) * 0.38;
        ring(s, LEAD, f, [way.x, 32.3 + way.y], 0.18, 0.23, [0.37, 0.4]);
    }
    for u in [-0.35, 0.35] {
        let head = arch(u, 0.22, 34.0, 0.22, 6);
        let mut window = vec![[u - 0.22, 33.45], [u + 0.22, 33.45]];
        window.extend(head.iter().rev().copied());
        poly(s, PANE, f, &window, 0.37);
        band(s, MARBLE, f, &head, &arch(u, 0.33, 34.0, 0.33, 6), [0.35, 0.44]);
    }
    for v in [26.0, 29.2] {
        sashes(s, f.moved(0.0, 0.0, 0.35), &[-1.2, 1.2], v, 1.0, 1.9);
    }
}

impl Scene {
    fn stj_rectory_shell(&mut self) {
        let [x0, x1, z0, z1] = HOUSE;
        cube(
            self,
            RUBBLE,
            [x0 - 0.08, x1 + 0.08],
            [20.0, BASE],
            [z0 - 0.08, z1 + 0.08],
        );
        cube(self, BRICK, [x0, x1], [BASE, EAVES], [z0, z1]);
        hip(self, C(0x45464c), HOUSE, (EAVES, DECK), [3.6, 4.4]);
        let [x0, x1, z0, z1] = PORCH;
        cube(self, BRICK, [x0, x1], [20.0, 27.3], [z0, z1]);
        cube(self, C(0x38383c), [x0 - 0.15, x1 + 0.15], [27.3, 27.6], [z0 - 0.15, z1]);
    }

    fn stj_rectory(&mut self) {
        let s = self;
        s.go_to([-392.0, 368.0]);
        s.stj_rectory_shell();
        let [x0, x1, z0, z1] = HOUSE;
        let middle = (z0 + z1) / 2.0;
        let west = Face::new(Vec3::new(x0, 0.0, middle), Vec3::NEG_X);
        let east = Face::new(Vec3::new(x1, 0.0, middle), Vec3::X);
        let north = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z);
        let south = Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z1), Vec3::Z);
        gable_bay(s, west);
        gable_bay(s, north);
        for v in [26.0, 29.2] {
            sashes(s, west, &[-6.0, -4.4, 4.4, 6.0], v, 1.0, 1.9);
            sashes(s, north, &[-5.6, 5.6], v.max(28.0), 1.0, 1.9);
            sashes(s, east, &[-6.0, -3.6, 0.0, 3.6, 6.0], v, 1.0, 1.9);
        }
        for v in [23.6, 26.2, 29.2] {
            sashes(s, south, &[-5.6, -2.8, 0.0, 2.8, 5.6], v, 1.0, 1.8);
        }
        // White windows in the base, with louvred shutters on the church's side.
        sashes(s, west, &[-5.2, 0.0, 5.2], 23.9, 1.0, 1.1);
        for u in [-5.0, -2.0, 4.6] {
            sash(s, east, u, 23.7, 1.0, 1.3);
            for k in [-0.85, 0.85] {
                slab(
                    s,
                    M(Mat::WhitePaint),
                    east,
                    [u + k - 0.22, u + k + 0.22],
                    [23.7, 25.0],
                    [0.08, 0.13],
                );
            }
        }
        // Stone lines at the base and under the eaves.
        for f in [west, east, north, south] {
            let half = if f.out.x.abs() > 0.5 {
                (z1 - z0) / 2.0
            } else {
                (x1 - x0) / 2.0
            };
            slab(s, RUBBLE, f, [-half, half], [BASE - 0.12, BASE + 0.12], [0.0, 0.12]);
        }
        // The arched openings of the porch, with light and brick voussoirs, and its brick steps.
        let porch = Face::new(Vec3::new(-392.6, 0.0, PORCH[2]), Vec3::NEG_Z);
        for u in [4.6, 2.0, -0.6] {
            let spring = 25.8;
            let head = circle(u, spring, 0.9, PI, 0.0, 12);
            let mut opening = vec![[u - 0.9, 23.6], [u + 0.9, 23.6]];
            opening.extend(head.iter().rev().copied());
            poly(s, C(0x16120e), porch, &opening, 0.02);
            for i in 0..11 {
                let (a, b) = (PI * i as f32 / 11.0, PI * (i + 1) as f32 / 11.0);
                let paint = if i % 2 == 0 { C(0xd9cdb0) } else { SHADE };
                band(
                    s,
                    paint,
                    porch,
                    &circle(u, spring, 0.9, a, b, 2),
                    &circle(u, spring, 1.2, a, b, 2),
                    [0.0, 0.08],
                );
            }
        }
        // AC units on the porch roof.
        for x in [-396.0, -390.0] {
            cube(s, M(Mat::Steel), [x - 0.6, x + 0.6], [27.6, 28.4], [358.0, 359.4]);
        }
        for i in 0..6 {
            let y = 23.5 - i as f32 * 0.18;
            let z = PORCH[2] - 0.32 * (i + 1) as f32;
            cube(s, M(Mat::RedBrick), [-389.4, -386.6], [20.0, y], [z, z + 0.32]);
        }
        // The small white-roofed porch and steps facing the church.
        let y = map::ground(Vec2::new(-383.6, 368.0));
        cube(s, M(Mat::WhitePaint), [x1, -383.0], [y + 2.9, y + 3.1], [366.8, 369.2]);
        for z in [367.0, 369.0] {
            cube(
                s,
                M(Mat::WhitePaint),
                [-383.2, -383.05],
                [y - 0.2, y + 2.9],
                [z - 0.07, z + 0.07],
            );
        }
        slab(s, WOOD, east, [-0.55, 0.55], [y, y + 2.3], [0.0, 0.08]);
        // The chimney off the south end.
        cube(s, BRICK, [-392.7, -391.3], [20.0, 37.6], [z1, z1 + 0.9]);
        cube(s, SHADE, [-392.85, -391.15], [37.6, 37.9], [z1 - 0.15, z1 + 1.05]);
        s.go_to([0.0, 0.0]);
    }
}
