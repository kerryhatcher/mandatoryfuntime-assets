//! The brick house at High Place behind St. Joseph's rectory: two to three storeys under a grey hip roof with a
//! flat middle, and a lower wing to the east.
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
    address: "",
    evidence: &[
        Evidence {
            what: "Plan and the heights of the roofs",
            known: Known::Measured,
            from: "OpenStreetMap way 170561968 and the lidar survey",
        },
        Evidence {
            what: "Red brick, grey hip roof, white windows and brick chimneys",
            known: Known::Seen,
            from: "Distant photos on Wikimedia Commons and in the NRHP form",
        },
        Evidence {
            what: "Number and places of the windows, the door and the chimneys",
            known: Known::Guess,
            from: "",
        },
    ],
    detail: Some(&DETAIL),
    ..Parcel::EMPTY
};

static DETAIL: Detail = Detail {
    at: Vec2::new(-402.0, 410.0),
    open_ground: false,

    doors: Vec::new,

    cellars: Vec::new,
    tops,

    contents: Scene::stj_high_place_house,
    ground: |_, _| {},
};

const MAIN: [f32; 4] = [-409.3, -394.1, 403.8, 417.1];
const WING: [f32; 4] = [-394.1, -390.1, 412.1, 416.9];

fn outline([x0, x1, z0, z1]: [f32; 4]) -> Vec<[f32; 2]> {
    vec![[x0, z0], [x1, z0], [x1, z1], [x0, z1]]
}

fn tops() -> Vec<(Vec<[f32; 2]>, f32)> {
    vec![(outline(MAIN), 36.4), (outline(WING), 30.0)]
}

impl Scene {
    fn stj_high_place_shell(&mut self) {
        let [x0, x1, z0, z1] = MAIN;
        cube(self, M(Mat::RedBrick), [x0, x1], [21.0, 33.0], [z0, z1]);
        hip(self, C(0x5e6066), MAIN, (33.0, 36.4), [4.2, 4.2]);
        let [x0, x1, z0, z1] = WING;
        cube(self, M(Mat::RedBrick), [x0, x1], [21.0, 30.0], [z0, z1]);
        cube(self, C(0x38383c), [x0, x1 + 0.2], [30.0, 30.2], [z0 - 0.2, z1 + 0.2]);
    }

    fn stj_high_place_house(&mut self) {
        let s = self;
        s.go_to([-402.0, 410.0]);
        s.stj_high_place_shell();
        let [x0, x1, z0, z1] = MAIN;
        for (f, half) in [
            (
                Face::new(Vec3::new(x0, 0.0, (z0 + z1) / 2.0), Vec3::NEG_X),
                (z1 - z0) / 2.0,
            ),
            (Face::new(Vec3::new(x1, 0.0, (z0 + z1) / 2.0), Vec3::X), (z1 - z0) / 2.0),
            (
                Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z0), Vec3::NEG_Z),
                (x1 - x0) / 2.0,
            ),
            (Face::new(Vec3::new((x0 + x1) / 2.0, 0.0, z1), Vec3::Z), (x1 - x0) / 2.0),
        ] {
            for v in [26.0, 29.6] {
                sashes(
                    s,
                    f,
                    &[-0.68 * half, -0.23 * half, 0.23 * half, 0.68 * half],
                    v,
                    1.1,
                    2.0,
                );
            }
        }
        let front = Face::new(Vec3::new(x0, 0.0, 410.4), Vec3::NEG_X);
        let y = map::ground(Vec2::new(x0 - 0.5, 410.4));
        slab(s, MARBLE, front, [-0.75, 0.75], [y - 0.2, y + 2.7], [0.0, 0.14]);
        panel(s, WOOD, front, [-0.55, 0.55], [y, y + 2.45], 0.16);
        for [x, z] in [[-406.0, 407.0], [-397.5, 414.0]] {
            cube(
                s,
                M(Mat::RedBrick),
                [x - 0.45, x + 0.45],
                [33.0, 37.8],
                [z - 0.4, z + 0.4],
            );
        }
        s.go_to([0.0, 0.0]);
    }
}
