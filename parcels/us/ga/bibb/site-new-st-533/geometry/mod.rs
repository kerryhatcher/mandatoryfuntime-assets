//! 533 New Street, behind St. Joseph's: a white clapboard house on a high brick base, with a porch to the street.
//!
//! Heights are the block's own, as on the ground.

use super::st_joseph_church::shapes::{
    Ink::{C, M},
    *,
};
use crate::city::{
    world::parcel::{Detail, Evidence, Known, Parcel},
    *,
};

pub static PARCEL: Parcel = Parcel {
    address: "533 New St",
    evidence: &[
        Evidence {
            what: "Plan and the heights of the eaves and ridge",
            known: Known::Measured,
            from: "OpenStreetMap way 170561579 and the lidar survey",
        },
        Evidence {
            what: "Clapboard, hip roof, brick base, porch, chimneys and steps",
            known: Known::Seen,
            from: "Walton Building photo on Wikimedia Commons, September 2021",
        },
        Evidence {
            what: "Windows, columns, and the three faces that the photo does not show",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-358.0, 410.0),
    open_ground: false,

    doors: Vec::new,

    cellars: Vec::new,
    tops,

    contents: Scene::new_st_533,
    ground: |_, _| {},
};

/// The house, and the porch on its New Street side.
const HOUSE: [f32; 4] = [-366.6, -352.2, 403.7, 416.8];
const PORCH: f32 = -349.7;
/// The top of the brick base, the eaves and the ridge.
const BASE: f32 = 21.9;
const EAVES: f32 = 25.2;
const RIDGE: f32 = 28.4;

fn solids() -> Vec<Vec<[f32; 2]>> {
    vec![vec![
        [HOUSE[0], HOUSE[2]],
        [PORCH, HOUSE[2]],
        [PORCH, HOUSE[3]],
        [HOUSE[0], HOUSE[3]],
    ]]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(solids().remove(0), RIDGE)]
}

impl Scene {
    fn new_st_533_shell(&mut self) {
        let [x0, x1, z0, z1] = HOUSE;
        cube(self, M(Mat::RedBrick), [x0, x1], [17.0, BASE], [z0, z1]);
        cube(self, C(0xe4e2da), [x0, x1], [BASE, EAVES], [z0, z1]);
        hip(self, C(0x6c6e73), [x0, PORCH, z0, z1], (EAVES, RIDGE), [6.0, 6.4]);
    }

    fn new_st_533(&mut self) {
        let s = self;
        s.go_to([-358.0, 410.0]);
        s.new_st_533_shell();
        let [x0, x1, z0, z1] = HOUSE;
        let faces = [
            (Face::new(Vec3::new(x1, 0.0, (z0 + z1) / 2.0), Vec3::X), (z1 - z0) / 2.0),
            (
                Face::new(Vec3::new(x0, 0.0, (z0 + z1) / 2.0), Vec3::NEG_X),
                (z1 - z0) / 2.0,
            ),
            (
                Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z),
                (x1 - x0) / 2.0,
            ),
            (Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z1), Vec3::Z), (x1 - x0) / 2.0),
        ];
        for (f, half) in faces {
            // The lines of the boards.
            let mut v = BASE + 0.22;
            while v < EAVES - 0.3 {
                panel(s, C(0xc4c2ba), f, [-half, half], [v, v + 0.025], 0.01);
                v += 0.22;
            }
            for u in [-0.62, -0.2, 0.2, 0.62] {
                sash(s, f, u * half, BASE + 0.8, 1.0, 1.9);
                sash(s, f, u * half, BASE - 1.5, 0.9, 0.8);
            }
        }
        // The porch: a floor on the base, square white columns, a black rail and a flat head.
        cube(s, M(Mat::RedBrick), [x1, PORCH], [17.0, BASE - 0.15], [z0, z1]);
        cube(s, M(Mat::WhitePaint), [x1, PORCH], [BASE - 0.15, BASE], [z0, z1]);
        cube(
            s,
            M(Mat::WhitePaint),
            [x1, PORCH + 0.2],
            [EAVES - 0.45, EAVES - 0.1],
            [z0, z1],
        );
        for i in 0..5 {
            let z = z0 + 0.2 + (z1 - z0 - 0.4) * i as f32 / 4.0;
            cube(
                s,
                M(Mat::WhitePaint),
                [PORCH - 0.28, PORCH - 0.04],
                [BASE, EAVES - 0.4],
                [z - 0.12, z + 0.12],
            );
        }
        cube(
            s,
            IRON,
            [PORCH - 0.18, PORCH - 0.13],
            [BASE + 0.85, BASE + 0.9],
            [z0, z1],
        );
        let mut z = z0 + 0.2;
        while z < z1 {
            cube(
                s,
                IRON,
                [PORCH - 0.17, PORCH - 0.14],
                [BASE, BASE + 0.85],
                [z - 0.015, z + 0.015],
            );
            z += 0.2;
        }
        let door = Face::new(Vec3::new(x1, 0.0, 411.0), Vec3::X);
        slab(s, WOOD, door, [-0.55, 0.55], [BASE, BASE + 2.3], [0.0, 0.08]);
        // Brick steps down to New Street.
        let foot = map::ground(Vec2::new(-346.5, 411.0));
        let count = ((BASE - foot) / 0.18).ceil() as usize;
        for i in 0..count {
            let x = PORCH + 0.3 * i as f32;
            cube(
                s,
                M(Mat::RedBrick),
                [x, x + 0.3],
                [17.0, BASE - (i + 1) as f32 * 0.18],
                [410.2, 411.8],
            );
        }
        for x in [-362.0, -356.0] {
            cube(
                s,
                M(Mat::RedBrick),
                [x - 0.4, x + 0.4],
                [EAVES, RIDGE + 1.2],
                [409.6, 410.4],
            );
        }
        s.go_to([0.0, 0.0]);
    }
}
